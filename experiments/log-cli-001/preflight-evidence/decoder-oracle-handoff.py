"""Read-only next-slice probe; expectations are literals, not parser-generated."""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from oracle import analyze, LogError

cases = [
    (r'{"x":"\ud800","x":0}', 'json'),
    (r'{"x":"\ud800","later":"\x41"}', 'json'),
    (r'{"\ud800":1,"\uD800":2}', 'json'),
    (r'{"\ud800":1}', 'unicode'),
    (r'{"\ud83d\ude00":1,"😀":2}', 'json'),
    (r'{"service":"\ud83d\ude00","level":"info","duration_ms":0}', 'ok'),
]
for source, expected in cases:
    try:
        analyze(source.encode('utf-8'))
        actual = 'ok'
    except LogError as failure:
        actual = failure.category
    print(json.dumps(dict(source=source, expected=expected, observed=actual),
                     ensure_ascii=True))
    if actual != expected:
        raise SystemExit('frozen oracle contradicts literal expectation')
