"""Validate the frozen measurement matrix and summarize raw CSV; stdlib only."""
import csv
import hashlib
import itertools
import json
import statistics
import sys
from pathlib import Path

reports = []
for argument in sys.argv[1:]:
    path = Path(argument)
    raw = path.read_bytes()
    rows = list(csv.DictReader(raw.decode("utf-8-sig").splitlines()))
    expected = set(itertools.product(("reference", "ssa"), (16, 256, 4096), (1, 64), (0, 4), range(1, 8)))
    seen = set()
    groups = {}
    for row in rows:
        key = (row["engine"], *(int(row[k]) for k in ("length", "writes", "snapshots", "sample")))
        assert key in expected and key not in seen, key
        seen.add(key)
        measurements = {k: int(row[k]) for k in ("ns", "allocation_calls", "requested_bytes", "peak_extra_requested_bytes", "retained_extra_requested_bytes")}
        assert measurements["ns"] > 0
        assert measurements["requested_bytes"] >= measurements["peak_extra_requested_bytes"] >= measurements["retained_extra_requested_bytes"] >= 0
        groups.setdefault(key[:4], []).append(measurements)
    assert seen == expected, "missing measurement cells"
    summary = []
    for key, samples in sorted(groups.items()):
        summary.append(dict(zip(("engine", "length", "writes", "snapshots"), key)) | {
            "samples": len(samples),
            "median": {k: statistics.median(s[k] for s in samples) for k in samples[0]},
            "min_ns": min(s["ns"] for s in samples),
            "max_ns": max(s["ns"] for s in samples),
        })
    reports.append({"raw_file": argument, "sha256": hashlib.sha256(raw).hexdigest(), "rows": len(rows), "summary": summary})
assert reports, "pass raw CSV paths"
print(json.dumps({"measurement": "instrumented interpreter execution; input clone included, compilation excluded; requested Rust heap bytes, not RSS", "reports": reports}, indent=2))
