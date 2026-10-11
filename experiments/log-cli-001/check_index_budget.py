"""Deterministic allocation regression gate; timings are deliberately excluded."""
import csv
import itertools
import statistics
import sys

def require(condition, detail):
    if not condition:
        raise ValueError(detail)

def cells(path):
    groups = {}
    seen = set()
    with open(path, newline="", encoding="utf-8-sig") as source:
        for row in csv.DictReader(source):
            key = tuple(row[k] for k in ("engine", "length", "writes", "snapshots"))
            sample = (*key, int(row["sample"]))
            require(sample not in seen, "duplicate sample")
            seen.add(sample)
            requested = int(row["requested_bytes"])
            require(requested > 0, "nonpositive allocation count")
            groups.setdefault(key, []).append(requested)
    require(seen == set(itertools.product(("reference", "ssa"), ("16", "256", "4096"), ("1", "64"), ("0", "4"), range(1, 8))), "incomplete or unexpected sample matrix")
    return {key: statistics.median(values) for key, values in groups.items()}

baseline, candidate = map(cells, sys.argv[1:3])
regression = sys.argv[3:] == ["--regression"]
large_ratio = 1.10 if regression else float(sys.argv[3]) if len(sys.argv) >= 4 else 0.25
require(regression or 0 < large_ratio < 1, "invalid reduction ratio")
require(baseline.keys() == candidate.keys(), "cell mismatch")
for key, before in baseline.items():
    ceiling = large_ratio if key[0] == "ssa" and key[1:3] == ("4096", "64") else 1.10
    require(candidate[key] <= before * ceiling, (key, before, candidate[key], ceiling))
print("Allocation regression gate passed: <=10% growth in every frozen cell." if regression else f"Allocation gate passed: >={100 * (1 - large_ratio):g}% reduction for large repeated SSA writes; <=10% regression elsewhere.")
if regression or len(sys.argv) == 5:
    reference_ratio = 2.0 if regression else float(sys.argv[4])
    require(reference_ratio > 0, "invalid reference ratio")
    for snapshots in ("0", "4"):
        key = ("ssa", "4096", "64", snapshots)
        reference = candidate[("reference", *key[1:])]
        require(candidate[key] <= reference * reference_ratio, (key, candidate[key], reference, reference_ratio))
    print(f"Large repeated SSA writes also stay within {reference_ratio:g}x reference allocation traffic.")
