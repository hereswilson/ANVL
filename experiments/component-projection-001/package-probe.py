"""Bounded packaging experiment; generated outputs live only under target/."""
import hashlib
import json
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
tool = ROOT / 'target/m2-gate/tools/wasm-tools/wasm-tools-1.258.0-x86_64-windows/wasm-tools.exe'
assert hashlib.sha256(tool.read_bytes()).hexdigest() == 'c04da4981b66aa92f56d71a5f033f86265273b42f27724fb5a3c3638306fe991'
rows = json.loads(pathlib.Path(sys.argv[1]).read_bytes())
row = next(row for row in rows if row['id'] == 'nested-32-0')
semantic = bytes(row['core']['wasm'])
assert len(semantic) <= 1048576
directory = pathlib.Path(tempfile.mkdtemp(prefix='m2-packaging-probe-', dir=ROOT / 'target'))
core = directory / 'semantic.wasm'
core.write_bytes(semantic)


def run(*args):
    return subprocess.run([str(tool), *map(str, args)], capture_output=True, timeout=15, check=False)


embedded = directory / 'embedded.wasm'
result = run('component', 'embed', HERE / 'package-probe.wit', HERE / 'package-probe.wat', '--world', 'probe', '-o', embedded)
assert result.returncode == 0, result.stderr.decode()
attempts = []
for index in range(2):
    output = directory / f'candidate-a-{index}.wasm'
    result = run('component', 'new', embedded, '--adapt', f'semantic={core}', '-o', output)
    attempt = {'exit_code': result.returncode, 'stderr': result.stderr.decode('utf8')}
    if result.returncode == 0:
        content = output.read_bytes()
        attempt.update(bytes=len(content), sha256=hashlib.sha256(content).hexdigest(),
                       exact_core_occurrences=content.count(semantic),
                       independently_valid=run('validate', output).returncode == 0)
    attempts.append(attempt)
assert attempts[0] == attempts[1], 'nondeterministic packaging result'
print(json.dumps({'candidate': 'A', 'input_semantic_sha256': hashlib.sha256(semantic).hexdigest(),
                  'protocol_sha256': hashlib.sha256((HERE / 'packaging-protocol.json').read_bytes()).hexdigest(),
                  'attempts': attempts, 'retained_directory': str(directory),
                  'limitation': 'No guest execution or complete-observation claim; exact nested identity must be independently confirmed if packaging succeeds.'}, sort_keys=True))
