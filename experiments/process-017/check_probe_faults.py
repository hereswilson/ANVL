"""Check the actual mutation-inventory test against in-memory inventory faults.

No production/frozen file is edited. A missing import or test error is not a kill.
This qualifies inventory sensitivity, not compiler or theorem correctness.
"""
import importlib.util
import pathlib
import unittest
from unittest.mock import patch


path = pathlib.Path(__file__).resolve().parents[1] / "mechanized-assurance-001/test_probe.py"
spec = importlib.util.spec_from_file_location("probe_tests", path)
tests = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tests)


def run_test():
    result = unittest.TestResult()
    tests.BoundedProbeTests("test_every_preregistered_mutant_is_killed").run(result)
    if result.testsRun != 1 or result.errors:
        raise RuntimeError(f"invalid control execution: {result.errors}")
    return len(result.failures)


if run_test() != 0:
    raise SystemExit("unmodified positive control failed")
original = tests.PROBE.MUTANTS
survivors = []
for name, inventory in (
    ("empty_inventory", ()),
    ("missing_first_mutant", original[1:]),
    ("duplicate_first_mutant", (*original, original[0])),
):
    with patch.object(tests.PROBE, "MUTANTS", inventory):
        detected = run_test() == 1
    print(f"{name}: {'detected' if detected else 'SURVIVED'}")
    if not detected:
        survivors.append(name)
if survivors:
    raise SystemExit(f"inventory faults survived: {survivors}")
print("Positive control and all 3 inventory-fault controls passed.")
