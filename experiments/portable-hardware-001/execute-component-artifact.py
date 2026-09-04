#!/usr/bin/env python3
import hashlib
import json
import pathlib
import platform
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
COMPONENT = ROOT / 'experiments/component-projection-001'
sys.path.insert(0, str(COMPONENT))
import native_runtime  # noqa: E402

machine = platform.machine()
if machine == 'aarch64':
    native_runtime.NATIVE['linux'] = (
        'linux-aarch64/_libwasmtime.so',
        '6a113cb547f181577eddd0ecc81588ad3306c747b8ba3880d5593f37d8697a74',
    )
elif machine not in ('x86_64', 'AMD64'):
    raise SystemExit(f'unsupported machine: {machine}')

from component_runtime import ComponentInvocation  # noqa: E402

directory, output = map(pathlib.Path, sys.argv[1:])
payload = (directory / 'payload').read_bytes()
assert len(payload) <= 1_048_576
debug = json.loads((directory / 'debug').read_bytes())
engine = native_runtime.engine(component=True)
invocation = ComponentInvocation(engine, {'wasm': payload, 'export_name': debug['export_name']}, [])
try:
    result = invocation.invoke([])
    assert set(vars(result)) == {'outcome'} and result.outcome == 42
finally:
    invocation.close()
    engine.close()
observation = {
    'schema': 'anvl-m1f-observation/1', 'status': 'complete',
    'outcome': {'return': {'kind': 'unsigned', 'width': 'u8', 'value': 42}},
    'host_events': [], 'allocation_events': [], 'inout_outputs': [],
}
canonical = json.dumps(observation, separators=(',', ':'), sort_keys=True).encode()
record = {
    'schema': 'anvl-portable-component-execution/1', 'status': 'passed',
    'payload_sha256': 'sha256:' + hashlib.sha256(payload).hexdigest(),
    'observation_sha256': 'sha256:' + hashlib.sha256(canonical).hexdigest(),
    'wasmtime': '48.0.1', 'machine': machine,
}
output.write_text(json.dumps(record, separators=(',', ':'), sort_keys=True), encoding='utf-8')
