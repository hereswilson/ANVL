"""Real typed Component values/panics/inout and host effects, not packed-word comparison."""
import hashlib
import json
import pathlib
import statistics
import sys
import time

from component_runtime import ComponentInvocation, observation
from native_runtime import engine, wasmtime
from trace_host import CAPABILITY, HostFailure

rows = [row for path in sys.argv[1:] for row in json.loads(pathlib.Path(path).read_bytes()) if 'component' in row]
assert len(rows) == 1032 and len({row['id'] for row in rows}) == len(rows)
unique_artifacts = {hashlib.sha256(bytes(row['component']['wasm'])).hexdigest(): row for row in rows}
component_bytes = [len(row['component']['wasm']) for row in unique_artifacts.values()]
adapter_bytes = [len(row['component']['adapter']) for row in unique_artifacts.values()]
guest_pages = sorted({row['component']['resources']['memory_pages'] for row in rows})
assert guest_pages == [1]
native = engine(component=True)
instances = {}
compiled_ms = []
invoke_us = []
fuels = []
completed = rejected = 0
mutations = {'runtime_invalid_abi': 0, 'observation_invalid_abi': 0, 'complete_but_wrong': 0}
try:
    for sequence in [rows, list(reversed(rows))]:
        for row in sequence:
            digest = hashlib.sha256(bytes(row['component']['wasm'])).hexdigest()
            if digest not in instances:
                before = time.perf_counter_ns()
                instances[digest] = ComponentInvocation(native, row['component'], [CAPABILITY] if row.get('fixture_kind') else [])
                compiled_ms.append((time.perf_counter_ns() - before) / 1e6)
            invocation = instances[digest]
            before = time.perf_counter_ns()
            try:
                result = invocation.invoke([argument['value'] for argument in row['program']['arguments']])
            except HostFailure as failure:
                assert row['core']['encoded'] is None and str(failure) == 'host requests exhausted', row['id']
                assert invocation.host.events() == row['expected']['host_events'][:128]
                assert len(invocation.host.events()) == 128
                rejected += 1
                # Runtime failure is not a language panic or a rollback promise.
                # Discard the failed Component instance instead of assuming recovery.
                invocation.close()
                del instances[digest]
                continue
            invoke_us.append((time.perf_counter_ns() - before) / 1e3)
            fuels.append(1_000_000 - invocation.store.get_fuel())
            assert observation(row, invocation, result) == row['expected'], row['id']
            completed += 1
    assert completed == 2062 and rejected == 2
    for sequence in [rows, list(reversed(rows))]:
        for row in sequence:
            for mutant in row['component'].get('mutants', []):
                invocation = ComponentInvocation(native, dict(row['component'], wasm=mutant['wasm']),
                                                 [CAPABILITY] if row.get('fixture_kind') else [])
                try:
                    arguments = [argument['value'] for argument in row['program']['arguments']]
                    try:
                        result = invocation.invoke(arguments)
                    except wasmtime().WasmtimeError:
                        assert mutant['failure'] == 'invalid-abi', (row['id'], mutant['name'])
                        mutations['runtime_invalid_abi'] += 1
                        continue
                    assert mutant['failure'] == 'mismatch', 'malformed canonical value escaped'
                    try:
                        actual = observation(row, invocation, result)
                    except HostFailure:
                        assert mutant['name'] in ('definition', 'owner')
                        mutations['observation_invalid_abi'] += 1
                        continue
                    assert actual != row['expected'], (row['id'], mutant['name'])
                    if mutant['name'] == 'host-omission':
                        assert actual['host_events'] == [] and row['expected']['host_events']
                        assert dict(actual, host_events=row['expected']['host_events']) == row['expected']
                    if mutant['name'] == 'wrong-update':
                        assert dict(actual, inout_outputs=row['expected']['inout_outputs']) == row['expected']
                    mutations['complete_but_wrong'] += 1
                finally:
                    invocation.close()
    assert mutations == {'runtime_invalid_abi': 6, 'observation_invalid_abi': 4, 'complete_but_wrong': 10}, mutations
    print(json.dumps({'status': 'passed', 'native_platform': sys.platform, 'native_wasmtime': '48.0.1',
                      'typed_cases': len(rows), 'completed_full_observations': completed,
                      'host_request_rejections': rejected, 'packed_outcome_used_for_comparison': False,
                      'typed_mutations_detected': mutations,
                      'compile_and_instantiate_ms': {'median': statistics.median(compiled_ms), 'max': max(compiled_ms)},
                      'invoke_with_timer_us': {'median': statistics.median(invoke_us), 'max': max(invoke_us)},
                      'fuel_used': {'median': statistics.median(fuels), 'max': max(fuels)},
                      'component_bytes': {'min': min(component_bytes), 'median': statistics.median(component_bytes), 'max': max(component_bytes)},
                      'adapter_bytes': {'min': min(adapter_bytes), 'median': statistics.median(adapter_bytes), 'max': max(adapter_bytes)},
                      'guest_memory_pages': guest_pages,
                      'limitations': ['total native process memory/containment remains M2-005 work',
                                      'local bounded measurements, not performance superiority claims']}, sort_keys=True))
finally:
    for invocation in instances.values():
        invocation.close()
    native.close()
