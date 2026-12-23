"""Focused execution of actual signed Component CLI artifacts with pinned tools.

Run from a checkout containing the normal pinned Wasmtime test installation.
This is generated-byte execution evidence, not restricted-host qualification.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

# Allow the existing local harness to be found under Python isolated mode.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from component_runtime import ComponentInvocation, observation
from native_runtime import CoreInvocation, engine, wasmtime
from trace_host import HostFailure
from wasmtime.component import Bool, RecordType, ResultType, S64, U8

MIN = -(1 << 63)
MAX = (1 << 63) - 1
WIT_PINS = {
    'win32': 'c04da4981b66aa92f56d71a5f033f86265273b42f27724fb5a3c3638306fe991',
    'linux': '282e0014d38daf233cb10fb92815813b339e2b7f8b4734f6698f0176c7d99424',
}
KINDS = {'i64': S64(), 'bool': Bool(), 'u8': U8()}

PRICING = """module main;
fn valid_amount(n: i64) -> bool {
    n >= 0_i64 && n <= 99999999999_i64
}
fn quote_total(price: i64, extras: i64, fee: i64, included: bool,
               rebate: i64, eligible: bool, tax: i64, registration: i64,
               shipping: i64) -> i64 !{panic} {
    if !valid_amount(price) || !valid_amount(extras) || !valid_amount(fee)
       || !valid_amount(rebate) || !valid_amount(tax)
       || !valid_amount(registration) || !valid_amount(shipping) {
        return -1_i64;
    };
    let discount = if eligible { rebate } else { 0_i64 };
    if discount > price { return -1_i64; };
    let separate_fee = if included { 0_i64 } else { fee };
    price + extras + separate_fee + tax + registration + shipping - discount
}
fn main(price: i64, extras: i64, fee: i64, included: bool,
        rebate: i64, eligible: bool, tax: i64, registration: i64,
        shipping: i64) -> i64 !{panic} {
    quote_total(price, extras, fee, included, rebate, eligible, tax, registration, shipping)
}
"""

GUARDED = """module main;
fn adjust(a: i64, b: i64, enabled: bool) -> i64 !{panic} {
    if enabled { -((a + b) * b - a) } else { a }
}
fn main(a: i64, b: i64, enabled: bool) -> i64 !{panic} {
    adjust(a, b, enabled)
}
"""


def sha(data):
    return hashlib.sha256(data).hexdigest()


def command(argv):
    result = subprocess.run([str(arg) for arg in argv], capture_output=True, timeout=120)
    assert result.returncode == 0, (argv, result.returncode, result.stdout, result.stderr)
    return result.stdout


def build(cli, wit_tool, workspace, name, source, signed):
    src = workspace / (name + '.anvl')
    src.write_bytes(source.encode('utf-8'))
    out = workspace / name
    command([cli, 'component', src, out, '--admission-budget', '100000,10000,128'])
    payload = (out / 'payload').read_bytes()
    manifest = json.loads((out / 'manifest.json').read_bytes())
    debug = json.loads((out / 'debug').read_bytes())
    profile = json.loads((out / 'profile').read_bytes())
    version = '0.2.0' if signed else '0.1.0'
    export = debug['export_name']
    match = re.fullmatch(r'anvl:artifact-h([0-9a-f]{64})/entry@' + re.escape(version), export)
    assert match is not None, (name, export)
    wit = (out / 'wit').read_text(encoding='utf-8')
    assert wit.startswith(f'package anvl:artifact-h{match[1]}@{version};\n'), (name, wit)
    assert (out / 'source').read_bytes() == src.read_bytes()
    assert manifest['capabilities'] == profile['capabilities'] == []
    assert manifest['imports'] == profile['imports'] == []
    assert profile['wasi'] is None and profile['guest_memory_growth'] is False
    assert profile['limits'] == {
        'component_bytes': 1048576, 'core_functions': 256, 'function_locals': 4096,
        'function_operators': 100000, 'control_depth': 64, 'operand_stack': 4096,
        'memory_pages': 2, 'core_instances': 4, 'tables': 0, 'handles': 0,
        'fuel': 1000000, 'deadline_ms': 1000, 'host_requests': 0, 'host_trace_bytes': 0,
    }
    assert set(manifest['bindings']) == {
        'source', 'semantic_graph', 'core_ssa', 'target', 'profile', 'interface',
        'dependency_lock', 'compiler_configuration', 'environment', 'debug', 'provenance',
        'producer', 'semantic_core', 'wit', 'adapter', 'adapter_configuration', 'payload',
    }
    for role, binding in manifest['bindings'].items():
        assert re.fullmatch(r'[a-z_]+', role), role
        data = (out / role).read_bytes()
        assert binding == {'sha256': 'sha256:' + sha(data), 'bytes': len(data)}, role
    admission = json.loads(command([cli, 'admit-component', out]))
    assert admission == {'status': 'nested-bytes-and-resources-valid',
                         'component_bytes': len(payload), 'execution_authorized': False}, admission
    command([sys.executable, '-I', '-B', Path(__file__).with_name('check-artifact.py'),
             wit_tool, WIT_PINS[sys.platform], out])
    return {'wasm': payload, 'export_name': export}, (out / 'semantic_core').read_bytes(), match[1]


def foreign_reject(invocation, arguments, reason):
    try:
        invocation.invoke(arguments)
    except HostFailure as error:
        assert str(error) == reason, (arguments, error)
    else:
        raise AssertionError(('foreign argument accepted', arguments))


def scalar(value, kind):
    if kind == 'bool':
        return {'kind': 'bool', 'value': value}
    return {'kind': 'signed' if kind == 'i64' else 'unsigned', 'width': kind, 'value': value}


def exercise(cli, wit_tool, workspace, typed_engine, core_engine, name, source,
             params, result_type, cases, invalid=(), nested=False):
    signed = 'i64' in (*params, result_type)
    artifact, core_bytes, entry = build(cli, wit_tool, workspace, name, source, signed)
    invocation = ComponentInvocation(typed_engine, artifact, [])
    core = None
    try:
        func = invocation.run.type(invocation.store)
        assert [ty for _, ty in func.params] == [KINDS[p] for p in params], name
        assert isinstance(func.result, RecordType)
        fields = func.result.fields
        assert len(fields) == 1 and fields[0][0] == 'outcome', (name, fields)
        outcome = fields[0][1]
        assert isinstance(outcome, ResultType) and outcome.ok == KINDS[result_type], name
        if signed:
            core = CoreInvocation(core_engine, core_bytes, [])
            core_type = core.run.type(core.store)
            wt = wasmtime()
            # The private semantic Core always takes i64. The adapter widens
            # canonical bool arguments; the public types were checked above.
            assert core_type.params == [wt.ValType.i64() for _ in params], name
            assert core_type.results == [wt.ValType.i64()], name

        row = {'id': name, 'program': {'entry': entry, 'definitions': [
            {'id': entry, 'parameters': [{'mode': 'read', 'type': p} for p in params],
             'result_type': result_type}]}}
        for arguments, reason in invalid:
            foreign_reject(invocation, arguments, reason)

        # Retain the same instance through multiple panics and normal returns.
        observed_panics = {}
        for arguments, expected in cases:
            result = invocation.invoke(arguments)
            actual = observation(row, invocation, result)
            assert actual['status'] == 'complete' and actual['limit'] is None and actual['invalid'] is None
            assert actual['host_events'] == actual['allocation_events'] == actual['inout_outputs'] == []
            if isinstance(expected, str):
                assert set(actual['outcome']) == {'panic'}, (name, arguments, actual)
                panic = actual['outcome']['panic']
                assert panic['payload'] == expected, (name, arguments, actual)
                assert re.fullmatch('[0-9a-f]{64}', panic['definition'])
                assert (panic['definition'] != entry) if nested else (panic['definition'] == entry)
                assert type(panic['node_ordinal']) is int and panic['node_ordinal'] >= 0
                assert observed_panics.setdefault((tuple(arguments), expected), panic) == panic
            else:
                assert actual['outcome'] == {'return': scalar(expected, result_type)}, (name, arguments, actual)
            if core is not None:
                raw = core.invoke([int(value) if type(value) is bool else value for value in arguments])
                word = int.from_bytes(core.memory.read(core.store, 0, 8), 'little')
                if isinstance(expected, str):
                    assert word >> 32 > 0 and word & 0xffffffff == {
                        'Overflow': 1, 'DivideByZero': 2}[expected], (name, arguments, word)
                else:
                    assert raw == int(expected) and word == 0, (name, arguments, raw, word)
        print(name, version_label(signed), len(cases), 'matched', flush=True)
    finally:
        if core is not None:
            core.close()
        invocation.close()


def version_label(signed):
    return '0.2.0' if signed else '0.1.0'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--anvl', type=Path, required=True)
    parser.add_argument('--wit-tool', type=Path, required=True)
    args = parser.parse_args()
    if not __debug__:
        parser.error('assertions must remain enabled')
    cli = args.anvl.resolve(strict=True)
    wit_tool = args.wit_tool.resolve(strict=True)
    assert sha(wit_tool.read_bytes()) == WIT_PINS[sys.platform]
    pin = sha(cli.read_bytes())
    typed_engine = engine(component=True)
    core_engine = engine()
    try:
        with tempfile.TemporaryDirectory(prefix='anvl-signed-component-') as folder:
            workspace = Path(folder)

            def check(name, source, params, result, cases, **kwargs):
                exercise(cli, wit_tool, workspace, typed_engine, core_engine,
                         name, source, params, result, cases, **kwargs)

            check('identity', 'module main; fn main(a: i64) -> i64 { a }',
                  ['i64'], 'i64',
                  [([v], v) for v in (-1, 256, MIN, MAX, 4294967297, 0, -1)],
                  invalid=[([], 'wrong foreign argument arity'),
                           ([1, 2], 'wrong foreign argument arity'),
                           *[([v], 'invalid foreign i64') for v in
                             (MIN - 1, MAX + 1, True, 1.0, '1')]])
            check('signed-result', 'module main; fn main(flag: bool) -> i64 { if flag { -1_i64 } else { 4294967297_i64 } }',
                  ['bool'], 'i64', [([True], -1), ([False], 4294967297)],
                  invalid=[([1], 'invalid foreign bool')])
            check('signed-predicate', 'module main; fn main(a: i64, flag: bool) -> bool { if flag { a < 0_i64 } else { a == 0_i64 } }',
                  ['i64', 'bool'], 'bool',
                  [([MIN, True], True), ([MAX, True], False), ([0, False], True), ([-1, False], False)])

            operations = [
                ('add', '+', [([MAX, 1], 'Overflow'), ([MIN, -1], 'Overflow'), ([-7, 3], -4)]),
                ('subtract', '-', [([MIN, 1], 'Overflow'), ([MAX, -1], 'Overflow'), ([-7, 3], -10)]),
                ('multiply', '*', [([MAX, 2], 'Overflow'), ([MIN, -1], 'Overflow'), ([-7, 3], -21)]),
                ('divide', '/', [([MIN, -1], 'Overflow'), ([7, 0], 'DivideByZero'), ([-7, 3], -2), ([7, -3], -2)]),
                ('remainder', '%', [([MIN, -1], 'Overflow'), ([7, 0], 'DivideByZero'), ([-7, 3], -1), ([7, -3], 1)]),
            ]
            for name, op, cases in operations:
                check(name, f'module main; fn main(a: i64, b: i64) -> i64 !{{panic}} {{ a {op} b }}',
                      ['i64', 'i64'], 'i64', [*cases, cases[0], cases[-1]])
            check('negate', 'module main; fn main(a: i64) -> i64 !{panic} { -a }',
                  ['i64'], 'i64', [([MIN], 'Overflow'), ([7], -7), ([-7], 7), ([0], 0)])
            check('guarded', GUARDED, ['i64', 'i64', 'bool'], 'i64',
                  [([MAX, 1, False], MAX), ([MAX, 1, True], 'Overflow'),
                   ([10, -3, True], 31), ([4, 3, True], -17), ([MAX, 1, True], 'Overflow'),
                   ([MAX, 1, False], MAX)], nested=True)

            # 3,000,000 + 50,000 + 99,500 + 90,123 + 5,025 + 109,409 = 3,354,057.
            # Deduct the eligible 125,000 rebate to get 3,229,057.
            quote = [3_000_000, 50_000, 99_500, False, 125_000, True, 90_123, 5_025, 109_409]
            no_rebate = [*quote[:5], False, *quote[6:]]
            included = [*quote[:3], True, *quote[4:]]
            unknown_fee = [*included[:2], -1, *included[3:]]
            excessive_discount = [*quote[:4], 3_000_001, *quote[5:]]
            check('pricing', PRICING, ['i64', 'i64', 'i64', 'bool', 'i64', 'bool', 'i64', 'i64', 'i64'], 'i64',
                  [(quote, 3_229_057), (no_rebate, 3_354_057), (included, 3_129_557),
                   (unknown_fee, -1), (excessive_discount, -1), (quote, 3_229_057)],
                  invalid=[([*quote[:3], 1, *quote[4:]], 'invalid foreign bool'),
                           ([MAX + 1, *quote[1:]], 'invalid foreign i64')])
            check('legacy', 'module main; fn main(a: u8) -> u8 { a }',
                  ['u8'], 'u8', [([255], 255), ([0], 0)],
                  invalid=[([256], 'invalid foreign u8')])
    finally:
        core_engine.close()
        typed_engine.close()
    assert sha(cli.read_bytes()) == pin
    print('signed Component execution checks passed', pin, flush=True)


if __name__ == '__main__':
    main()
