"""Fail-closed allocation-budget regression tests, including optimized Python."""
import csv
import pathlib
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent
BASE = ROOT / "index-compact-windows.csv"


class BudgetTests(unittest.TestCase):
    def run_gate(self, candidate):
        return subprocess.run([sys.executable, "-O", str(ROOT / "check_index_budget.py"),
                               str(BASE), str(candidate), "--regression"], capture_output=True)

    def test_current_baseline_passes(self):
        self.assertEqual(self.run_gate(BASE).returncode, 0)

    def test_rejects_regression_missing_duplicate_and_negative(self):
        with BASE.open(encoding="utf-8-sig", newline="") as source:
            reader = csv.DictReader(source)
            fields, rows = reader.fieldnames, list(reader)
        variants = [rows[:-1], rows + [rows[0]]]
        for amount in ("999999999", "-1"):
            variants.append([dict(row, requested_bytes=amount) if row["engine"] == "ssa"
                             else row for row in rows])
        with tempfile.TemporaryDirectory() as directory:
            path = pathlib.Path(directory) / "candidate.csv"
            for variant in variants:
                with self.subTest(variant=variants.index(variant)):
                    with path.open("w", newline="") as output:
                        writer = csv.DictWriter(output, fields)
                        writer.writeheader()
                        writer.writerows(variant)
                    self.assertNotEqual(self.run_gate(path).returncode, 0)


if __name__ == "__main__":
    unittest.main()
