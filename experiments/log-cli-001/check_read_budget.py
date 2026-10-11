"""LOG-003 read-allocation comparison; timing is observational, never gated."""
import csv
import itertools
import json
import pathlib
import statistics
import sys

def cells(path):
    lines = pathlib.Path(path).read_text(encoding="utf-8-sig").splitlines()
    start = next(i for i, line in enumerate(lines) if line.startswith("engine,width,"))
    data = [lines[start], *(line for line in lines[start + 1:] if line.startswith(("reference,", "ssa,")))]
    rows = list(csv.DictReader(data))
    expected = set(itertools.product(("reference", "ssa"), ("32", "64"), ("16", "65536"), ("1", "32"), range(1, 6)))
    seen = set()
    groups = {}
    for row in rows:
        key = tuple(row[name] for name in ("engine", "width", "length", "reads"))
        sample = (*key, int(row["sample"]))
        if sample in seen:
            raise ValueError("duplicate sample")
        seen.add(sample)
        groups.setdefault(key, []).append(row)
    if seen != expected:
        raise ValueError("incomplete or unexpected matrix")
    return groups

def compare(before_path, after_path):
    before, after = cells(before_path), cells(after_path)
    report = []
    for key, old in before.items():
        new = after[key]
        metric = lambda rows, name: statistics.median(int(row[name]) for row in rows)
        old_bytes, new_bytes = metric(old, "requested_bytes"), metric(new, "requested_bytes")
        if old_bytes <= 0 or new_bytes <= 0 or new_bytes > old_bytes * 1.10:
            raise ValueError(f"allocation regression: {key}")
        if key[0] == "reference" and key[2:] == ("65536", "32") and any(int(row["requested_bytes"]) >= 150_000_000 for row in new):
            raise ValueError(f"frozen read-copy ceiling: {key}")
        for name in ("transitions", "value_elements", "value_bytes"):
            if {row[name] for row in old} != {row[name] for row in new}:
                raise ValueError(f"logical accounting changed: {key} {name}")
        report.append(dict(zip(("engine", "width", "length", "reads"), key)) | {
            "before_bytes": old_bytes, "after_bytes": new_bytes,
            "before_peak": metric(old, "peak_extra_bytes"), "after_peak": metric(new, "peak_extra_bytes"),
            "before_ns": metric(old, "ns"), "after_ns": metric(new, "ns"),
        })
    return report

if __name__ == "__main__":
    print(json.dumps(compare(*sys.argv[1:3]), indent=2))
