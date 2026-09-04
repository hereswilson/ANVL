"""Compare actual graph inputs with the unchanged independent Python semantics."""
import hashlib
import json
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2]))
from semantics.independent.m1f_model import observe  # noqa: E402

corpus = pathlib.Path(sys.argv[1])
rows = json.loads(corpus.read_bytes())
assert len(rows) == 1028 and len({row['id'] for row in rows}) == 1028
killed = 0
for row in rows:
    assert row['fixture_kind'] == 'semantic-graph-SSA-not-source-host-syntax'
    result = observe(row['program'])
    if result['outcome'] and 'panic' in result['outcome']:
        info = result['outcome']['panic']
        info['node_ordinal'] = row['ordinal_maps'][info['definition']][info['node_ordinal']]
    assert result == row['expected'], row['id']
    assert len(result['host_events']) > 0
    if row['id'] in {'host-nested-panic-32-42', 'host-nested-panic-64-42'}:
        mutant = observe(row['program'], 'U09')
        assert mutant['inout_outputs'] != result['inout_outputs'], 'panic copyback mutation escaped'
        killed += 1
assert killed == 2
print(json.dumps({'status': 'passed', 'host_graph_cases': len(rows), 'independent_agreements': len(rows),
                  'panic_copyback_mutations_detected': killed,
                  'corpus_sha256': hashlib.sha256(corpus.read_bytes()).hexdigest()}, sort_keys=True))
