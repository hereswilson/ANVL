"""Full-observation native Core experiment; not typed Component completion."""
import hashlib
import json
import pathlib
import statistics
import struct
import sys
import time

from native_runtime import CoreInvocation, NATIVE, engine, wasmtime
from trace_host import CAPABILITY, HostFailure

WT = wasmtime()


def observed(row, invocation, encoded):
    entry = next(definition for definition in row['program']['definitions'] if definition['id'] == row['program']['entry'])
    def scalar(value, ty):
        if ty == 'bool' and value in (0, 1):
            return {'kind': 'bool', 'value': bool(value)}
        if ty == 'u8' and 0 <= value <= 255:
            return {'kind': 'unsigned', 'width': 'u8', 'value': value}
        raise HostFailure('invalid scalar observation')
    if 0 <= encoded <= 255:
        outcome = {'return': scalar(encoded, entry['result_type'])}
    else:
        site = (encoded >> 32) - 1
        if not 0 <= site < len(row['core']['sites']):
            raise HostFailure('invalid panic identity')
        info = row['core']['sites'][site]
        if encoded != ((site + 1) << 32) | {'Overflow': 1, 'DivideByZero': 2}[info['payload']]:
            raise HostFailure('invalid panic payload')
        outcome = {'panic': info}
    types = [parameter['type'] for parameter in entry['parameters'] if parameter['mode'] == 'inout']
    if len(types) != row['core']['inout_count']:
        raise HostFailure('invalid inout arity')
    start = row['core']['inout_offset']
    data = invocation.memory.read(invocation.store, start, start + len(types) * 8)
    updates = [scalar(struct.unpack_from('<q', data, i * 8)[0], ty) for i, ty in enumerate(types)]
    return {'schema': 'anvl-m1f-observation/1', 'id': row['id'], 'status': 'complete',
            'outcome': outcome, 'limit': None, 'invalid': None,
            'host_events': invocation.host.events() if invocation.host else [],
            'allocation_events': [], 'inout_outputs': updates}


def main():
    rows = [row for path in sys.argv[1:] for row in json.loads(pathlib.Path(path).read_bytes()) if 'core' in row]
    assert rows and len({row['id'] for row in rows}) == len(rows)
    native_engine = engine()
    instances = {}
    compiled_ms = []
    runtime_us = []
    fuels = []
    mutations = {'store': 0, 'host_omission': 0}
    invalid_mutant_abi = 0
    injected_failures = 0
    completed = rejected = 0
    try:
        for sequence in [rows, list(reversed(rows))]:
            for row in sequence:
                source = bytes(row['core']['wasm'])
                digest = hashlib.sha256(source).hexdigest()
                if digest not in instances:
                    before = time.perf_counter_ns()
                    grants = [CAPABILITY] if row.get('fixture_kind') else []
                    instances[digest] = CoreInvocation(native_engine, source, grants)
                    compiled_ms.append((time.perf_counter_ns() - before) / 1e6)
                invocation = instances[digest]
                invocation.memory.write(invocation.store, bytearray([0xa5]) * 65536)
                arguments = [int(argument['value']) for argument in row['program']['arguments']]
                before = time.perf_counter_ns()
                try:
                    encoded = invocation.invoke(arguments)
                except HostFailure as failure:
                    assert row['core']['encoded'] is None and str(failure) == 'host requests exhausted', row['id']
                    assert invocation.host.events() == row['expected']['host_events'][:128], row['id']
                    assert len(invocation.host.events()) == 128
                    rejected += 1
                    continue
                runtime_us.append((time.perf_counter_ns() - before) / 1e3)
                fuels.append(1_000_000 - invocation.store.get_fuel())
                assert str(encoded) == row['core']['encoded'], row['id']
                actual = observed(row, invocation, encoded)
                assert actual == row['expected'], row['id']
                completed += 1
                if row['id'] == 'host-normal-32-42':
                    for fault in ['return-negative', 'return-wide', 'revoke', 'cancel', 'deadline']:
                        faulty = CoreInvocation(native_engine, source, [CAPABILITY])
                        original_echo = faulty.host.echo
                        def fault_echo(value):
                            result = original_echo(value)
                            if fault.startswith('return-'):
                                return -1 if fault == 'return-negative' else 256
                            if fault == 'deadline':
                                faulty.host.deadline = 0
                            else:
                                getattr(faulty, fault)()
                            return result
                        faulty.host.echo = fault_echo
                        try:
                            try:
                                faulty.invoke(arguments)
                            except (WT.Trap, HostFailure):
                                assert faulty.host.events() == actual['host_events'][:1]
                                injected_failures += 1
                            else:
                                raise AssertionError('runtime fault became an ANVL result')
                        finally:
                            faulty.close()
                for key, family in [('mutated', 'store'), ('mutated_host', 'host_omission')]:
                    if key in row['core']:
                        mutant = CoreInvocation(native_engine, bytes(row['core'][key]), [CAPABILITY] if invocation.host else [])
                        try:
                            mutant.memory.write(mutant.store, bytearray([0xa5]) * 65536)
                            encoded_mutant = mutant.invoke(arguments)
                            try:
                                wrong = observed(row, mutant, encoded_mutant)
                            except HostFailure as failure:
                                assert family == 'store' and str(failure) == 'invalid scalar observation'
                                invalid_mutant_abi += 1
                            else:
                                assert wrong != actual, (row['id'], family)
                                if family == 'host_omission':
                                    assert wrong['outcome'] == actual['outcome'] and wrong['inout_outputs'] == actual['inout_outputs']
                                    assert wrong['host_events'] == [] and len(actual['host_events']) == 3
                            mutations[family] += 1
                        finally:
                            mutant.close()
                if arguments:
                    for invalid in [-1, 256 if row['program']['arguments'][0]['type'] == 'u8' else 2]:
                        try:
                            invocation.invoke([invalid] + arguments[1:])
                        except WT.Trap:
                            assert not invocation.host or invocation.host.events() == []
                        else:
                            raise AssertionError('invalid entry scalar accepted')
        assert completed + rejected == 2 * len(rows)
        print(json.dumps({'status': 'passed', 'native_platform': sys.platform, 'native_wasmtime': '48.0.1',
                          'python_binding': '48.0.0', 'native_library_sha256': NATIVE[sys.platform][1],
                          'cases': len(rows), 'completed_full_observations': completed,
                          'host_request_rejections': rejected, 'mutations_detected': mutations,
                          'invalid_abi_store_mutants': invalid_mutant_abi,
                          'injected_host_boundary_failures': injected_failures,
                          'distinct_semantic_modules': len(instances), 'fixed_guest_bytes_per_module': 65536,
                          'compile_and_instantiate_ms': {'median': statistics.median(compiled_ms), 'max': max(compiled_ms)},
                          'invoke_with_timer_us': {'median': statistics.median(runtime_us), 'max': max(runtime_us)},
                          'fuel_used': {'median': statistics.median(fuels), 'max': max(fuels)},
                          'limitations': ['Core-only execution, no Component admission', 'guest memory is not process RSS',
                                          'local bounded measurements, not comparative performance claims']}, sort_keys=True))
    finally:
        for invocation in instances.values():
            invocation.close()
        native_engine.close()


if __name__ == '__main__':
    main()
