"""Compare one bound WIT document to one actual Component interface."""
import hashlib
import importlib.util
import json
import pathlib
import subprocess
import sys


def load_canonicalizer():
    path = pathlib.Path(__file__).with_name('check-wit.py')
    spec = importlib.util.spec_from_file_location('anvl_check_wit', path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.canonical_interface


def main():
    tool = pathlib.Path(sys.argv[1])
    expected_hash = sys.argv[2]
    directory = pathlib.Path(sys.argv[3])
    assert hashlib.sha256(tool.read_bytes()).hexdigest() == expected_hash, 'wasm-tools pin mismatch'
    canonicalize = load_canonicalizer()

    def parse(data):
        assert len(data) <= 1_048_576
        result = subprocess.run(
            [str(tool), 'component', 'wit', '--json'],
            input=data,
            capture_output=True,
            timeout=15,
        )
        assert result.returncode == 0, result.stderr.decode('utf8')
        return canonicalize(json.loads(result.stdout))

    actual = parse((directory / 'payload').read_bytes())
    expected = parse((directory / 'wit').read_bytes())
    assert actual == expected, 'bound WIT does not describe the actual Component'
    debug = json.loads((directory / 'debug').read_bytes())
    profile = json.loads((directory / 'profile').read_bytes())
    assert actual['world']['exports'] == [debug['export_name']]
    expected_imports = ['anvl:test/trace@0.1.0'] if profile['capabilities'] else []
    assert actual['world']['imports'] == expected_imports
    print(json.dumps({
        'status': 'component-and-wit-equivalent',
        'export': debug['export_name'],
        'imports': expected_imports,
        'execution_authorized': False,
    }, sort_keys=True))


if __name__ == '__main__':
    main()
