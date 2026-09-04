"""Independently parse the complete WIT and decode actual Component interfaces.

Parser-assigned arena indices and the synthetic root world name are not identity.
Retain qualified names, named type owners, field order, types and import closure.
This checks interface equivalence, not nested code admission or execution permits.
"""
import hashlib
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]


def canonical_interface(document):
    def identity(index):
        interface = document['interfaces'][index]
        package = document['packages'][interface['package']]['name']
        name, separator, version = package.partition('@')
        return name + '/' + interface['name'] + (separator + version if separator else '')

    def ty(value):
        if value is None or isinstance(value, str):
            return value
        assert type(value) is int
        definition = document['types'][value]
        kind = definition['kind']
        if 'record' in kind:
            shape = {'record': [(field['name'], ty(field['type'])) for field in kind['record']['fields']]}
        elif 'result' in kind:
            shape = {'result': {key: ty(value) for key, value in kind['result'].items()}}
        elif 'enum' in kind:
            shape = {'enum': [case['name'] for case in kind['enum']['cases']]}
        else:
            raise AssertionError(f'unsupported WIT type: {kind}')
        owner = definition['owner']
        return {'name': definition['name'], 'owner': identity(owner['interface']) if owner else None, 'shape': shape}

    interfaces = {}
    for index, interface in enumerate(document['interfaces']):
        name = identity(index)
        assert name not in interfaces, 'qualified WIT interface collision'
        functions = {}
        for name_, function in interface['functions'].items():
            assert function['kind'] == 'freestanding' and function['name'] == name_
            functions[name_] = {'params': [(p['name'], ty(p['type'])) for p in function['params']],
                                'result': ty(function['result'])}
        interfaces[name] = {'types': {name_: ty(value) for name_, value in interface['types'].items()},
                            'functions': functions}
    assert len(document['worlds']) == 1
    world = document['worlds'][0]
    closure = {}
    for direction in ('imports', 'exports'):
        assert all(set(item) == {'interface'} for item in world[direction].values())
        closure[direction] = sorted(identity(item['interface']['id']) for item in world[direction].values())
    return {'interfaces': interfaces, 'world': closure}


def main():
    tool = pathlib.Path(sys.argv[1])
    expected_hash = sys.argv[2]
    assert hashlib.sha256(tool.read_bytes()).hexdigest() == expected_hash, 'wasm-tools pin mismatch'

    def parse(data):
        assert len(data) <= 1_048_576
        # Omit INPUT for stdin. This pinned command treats literal '-' as a path.
        result = subprocess.run([str(tool), 'component', 'wit', '--json'], input=data,
                                capture_output=True, timeout=15)
        assert result.returncode == 0, result.stderr.decode('utf8')
        return canonical_interface(json.loads(result.stdout))

    rows = [row for path in sys.argv[3:] for row in json.loads(pathlib.Path(path).read_bytes()) if 'component' in row]
    checked = {}
    mutations = 0
    host_seen = False
    for row in rows:
        artifact = row['component']
        key = (hashlib.sha256(bytes(artifact['wasm'])).hexdigest(), artifact['wit'])
        if key in checked:
            continue
        actual = parse(bytes(artifact['wasm']))
        expected = parse(artifact['wit'].encode('utf8'))
        assert actual == expected, row['id']
        assert expected['world']['exports'] == [artifact['export_name']]
        if row.get('fixture_kind'):
            assert expected['world']['imports'] == ['anvl:test/trace@0.1.0']
            host_seen = True
        else:
            assert expected['world']['imports'] == []
        # Valid but wrong field types/identity/enum order must not compare equal.
        for before, after in [('ordinal: u32', 'ordinal: u64'), ('a: u64', 'a: u32'),
                              ('overflow, divide-by-zero', 'divide-by-zero, overflow'),
                              ('/entry@0.1.0', '/changed@0.1.0')]:
            if before == '/entry@0.1.0':
                mutant = artifact['wit'].replace('interface entry', 'interface changed').replace('export entry;', 'export changed;')
            else:
                assert before in artifact['wit']
                mutant = artifact['wit'].replace(before, after)
            assert parse(mutant.encode('utf8')) != actual, 'WIT mismatch escaped'
            mutations += 1
        checked[key] = row['id']
    assert host_seen and len(checked) == 17, 'incomplete typed interface corpus'
    print(json.dumps({'status': 'passed', 'distinct_component_wit_pairs': len(checked),
                      'valid_wit_mismatches_detected': mutations, 'complete_dependency_closure': True,
                      'native_platform': sys.platform, 'wasm_tools_sha256': expected_hash}, sort_keys=True))


if __name__ == '__main__':
    main()
