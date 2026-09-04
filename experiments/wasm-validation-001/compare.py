"""Bounded test orchestration; not a production host or a new semantic model."""
import hashlib
import json
import pathlib
import subprocess
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from semantics.independent.m1f_model import observe  # noqa: E402


def decode(row, encoded):
    encoded = int(encoded)
    if 0 <= encoded <= 255:
        if row['type'] == 'bool':
            if encoded > 1:
                raise ValueError('invalid bool')
            return {'return': {'kind': 'bool', 'value': bool(encoded)}}
        return {'return': {'kind': 'unsigned', 'width': 'u8', 'value': encoded}}
    site = (encoded >> 32) - 1
    if not 0 <= site < len(row['sites']):
        raise ValueError('invalid panic site')
    info = row['sites'][site]
    payload = {'Overflow': 1, 'DivideByZero': 2}[info['payload']]
    if encoded != ((site + 1) << 32) | payload:
        raise ValueError('invalid panic encoding')
    return {'panic': info}


def differs(row, encoded):
    try:
        return decode(row, encoded) != row['expected']['outcome']
    except ValueError:
        return True


def main():
    directory, runtime, mode = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), sys.argv[3]
    rows = json.loads((directory / 'semantic-campaign.json').read_text())
    assert len(rows) == 296
    start = time.monotonic()
    # Node's whole-process timeout also bounds an accidentally looping wrong-code
    # control. Hostile accepted byte mutations are validated, NEVER instantiated.
    result = subprocess.run(['node', str(pathlib.Path(__file__).with_name('execute.cjs')), str(directory)],
                            check=True, capture_output=True, text=True, timeout=30)
    node = json.loads(result.stdout)
    assert len(node['rows']) == len(rows) and node['validated_mutations'] == 60
    assert node['node'] == 'v22.20.0' and node['v8'] == '12.4.254.21-node.33'
    observations, reductions = [], []
    for row, actual in zip(rows, node['rows']):
        assert row['id'] == actual['id']
        independent = observe(row['program'])
        if independent['outcome'] and 'panic' in independent['outcome']:
            info = independent['outcome']['panic']
            info['node_ordinal'] = row['ordinal_map'][info['node_ordinal']]
        assert independent == row['expected'], ('independent-model', row['id'], independent, row['expected'])
        assert actual['encoded'] == row['encoded'] and not differs(row, actual['encoded']), ('V8', row['id'])
        module = directory / 'current.wasm'
        module.write_bytes(bytes(row['wasm']))
        if mode == 'linux':
            def linux_path(value):
                text = value.resolve().as_posix()
                assert text.startswith('C:/')
                return '/mnt/c/' + text[3:]
            command = ['C:/Windows/System32/wsl.exe', '-d', 'Ubuntu', '--exec', linux_path(runtime)]
            argument = linux_path(module)
        else:
            command, argument = [str(runtime)], str(module)
        command += ['run', '-W', 'fuel=1000000,timeout=1s', '--invoke', 'anvl_observe_v1', argument]
        execution = subprocess.run(command, check=True, capture_output=True, text=True, timeout=15)
        encoded = execution.stdout.strip()
        assert encoded == row['encoded'] and not differs(row, encoded), ('Wasmtime', row['id'], encoded)
        if row['mutation']:
            assert differs(row, actual['mutated']), ('undetected-wrong-code', row['id'])
            # Actual engine output, not mutation labels, decides interestingness.
            observations.append((row, actual['mutated']))
    for kind in ['literal', 'overflow', 'branch', 'panic-site']:
        candidates = [(row, encoded) for row, encoded in observations if row['mutation'] == kind]
        def reduce(order):
            interesting = [row for row, encoded in order if differs(row, encoded)]
            return min(interesting, key=lambda row: (len(row['source']), row['source']))
        shortest = reduce(candidates)
        assert shortest == reduce(reversed(candidates))
        assert shortest['id'] == kind + '-0' and len(candidates) == 8
        reductions.append({'mutation': kind, 'initial_bytes': max(len(row['source']) for row, _ in candidates),
                           'minimal_bytes': len(shortest['source']), 'retained_case': shortest['id']})
    report = {'status': 'passed', 'mode': mode, 'cases': len(rows), 'independent_model_agreements': len(rows),
              'wasmtime_agreements': len(rows), 'v8_agreements': len(rows), 'wrong_code_controls_detected': len(observations),
              'validated_mutations': node['validated_mutations'], 'node': node['node'], 'v8': node['v8'],
              'corpus_sha256': hashlib.sha256((directory / 'semantic-campaign.json').read_bytes()).hexdigest(),
              'reductions': reductions, 'elapsed_seconds': round(time.monotonic() - start, 3)}
    print(json.dumps(report, sort_keys=True))


if __name__ == '__main__':
    main()
