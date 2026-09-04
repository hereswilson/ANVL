"""Fail-first domain/accounting checks; synthetic records are not run evidence."""
import copy

from exhaustive import batches, check_coverage

rows = list(batches())
assert [len(row) for row in rows] == [4096] * 16, "all sixteen bounded batches required"
flat = [tuple(pair) for row in rows for pair in row]
assert flat == [(left, right) for left in range(256) for right in range(256)]
assert len(set(flat)) == 65536
cells = [{"operator": op, "width": width, "route": route, "level": level, "batches": 16, "observations": 65536,
          "expected_sha256": "a" * 64, "actual_sha256": "a" * 64}
         for op in ("add", "subtract", "multiply", "divide", "remainder")
         for width in (32, 64) for route in ("N01", "N02", "N03") for level in (0, 2)]
good = {"status": "passed", "cells": cells, "unique_source_inputs": 655360, "native_evaluations": 3932160}
check_coverage(good)
for fault in ("missing", "duplicate", "count", "hash", "batches", "status", "total"):
    bad = copy.deepcopy(good)
    if fault == "missing": bad["cells"].pop()
    elif fault == "duplicate": bad["cells"][-1] = bad["cells"][0]
    elif fault == "count": bad["cells"][0]["observations"] = 65535
    elif fault == "hash": bad["cells"][0]["actual_sha256"] = "b" * 64
    elif fault == "batches": bad["cells"][0]["batches"] = 15
    elif fault == "status": bad["status"] = "timeout"
    else: bad["native_evaluations"] -= 1
    try: check_coverage(bad)
    except ValueError: pass
    else: raise AssertionError(f"escaped coverage mutation: {fault}")
print("P02 domain/accounting: all 65536 ordered pairs and seven incomplete/tampered record controls pass; no native execution claimed by this unit check.")
