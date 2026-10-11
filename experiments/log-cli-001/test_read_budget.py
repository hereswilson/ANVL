"""Negative controls for the LOG-003 allocation/accounting checker."""
import pathlib
import tempfile
import unittest

from check_read_budget import compare

HERE = pathlib.Path(__file__).resolve().parent / "read-optimization-evidence"
BASE = HERE / "baseline-windows.log"
AFTER = HERE / "isolated-windows.log"

class ReadBudget(unittest.TestCase):
    def test_current_matrix_and_original_copy_failure(self):
        self.assertEqual(len(compare(BASE, AFTER)), 16)
        with self.assertRaisesRegex(ValueError, "read-copy ceiling"):
            compare(BASE, BASE)

    def test_corrupt_receipts_are_rejected(self):
        lines = AFTER.read_text(encoding="utf-8-sig").splitlines()
        data = next(i for i, line in enumerate(lines) if line.startswith("reference,"))
        for fault in ("missing", "duplicate", "allocation", "accounting"):
            changed = lines.copy()
            if fault == "missing":
                del changed[data]
            elif fault == "duplicate":
                changed.append(changed[data])
            else:
                row = changed[data].split(",")
                field = 6 if fault == "allocation" else 8
                row[field] = str(int(row[field]) + (10**12 if fault == "allocation" else 1))
                # Allocation gate uses median: change all samples in this cell.
                if fault == "allocation":
                    prefix = ",".join(row[:4]) + ","
                    for i, line in enumerate(changed):
                        if line.startswith(prefix):
                            cells = line.split(",")
                            cells[field] = row[field]
                            changed[i] = ",".join(cells)
                else:
                    changed[data] = ",".join(row)
            with self.subTest(fault=fault), tempfile.TemporaryDirectory() as temporary:
                path = pathlib.Path(temporary) / "mutated.log"
                path.write_text("\n".join(changed), encoding="utf-8")
                with self.assertRaises(ValueError):
                    compare(BASE, path)

if __name__ == "__main__":
    unittest.main()
