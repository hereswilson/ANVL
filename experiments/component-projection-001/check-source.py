"""Project input identities only; reuse the unchanged independent execution model."""
import hashlib
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from semantics.independent.m1f_model import observe  # noqa: E402


def projected(row, mutant=None):
    result = observe(row['program'], mutant)
    if result['outcome'] and 'panic' in result['outcome']:
        info = result['outcome']['panic']
        info['node_ordinal'] = row['ordinal_maps'][info['definition']][info['node_ordinal']]
    return result


def main():
    corpus = pathlib.Path(sys.argv[1])
    rows = json.loads(corpus.read_bytes())
    assert len(rows) == 1036 and len({row['id'] for row in rows}) == len(rows)
    killed = []
    for row in rows:
        assert projected(row) == row['expected'], row['id']
        if row['id'] in {'panic-32-10', 'panic-64-10'}:
            assert projected(row, 'U09') != row['expected'], 'panic copyback mutation escaped'
            killed.append(row['id'])
    assert len(killed) == 2
    boundary = []
    if len(sys.argv) > 2:
        boundary = json.loads(pathlib.Path(sys.argv[2]).read_bytes())
        expected_ids = {f'arguments-{count}-{width}-{panic}' for count in (16, 17, 128)
                        for width in (32, 64) for panic in ('false', 'true')}
        assert len(boundary) == 12 and {row['id'] for row in boundary} == expected_ids
        for row in boundary:
            assert projected(row) == row['expected'], row['id']
    print(json.dumps({'status': 'passed', 'actual_source_cases': len(rows),
                      'canonical_boundary_cases': len(boundary),
                      'independent_agreements': len(rows), 'panic_copyback_mutant_detected': killed,
                      'corpus_sha256': hashlib.sha256(corpus.read_bytes()).hexdigest()}, sort_keys=True))


if __name__ == '__main__':
    main()
