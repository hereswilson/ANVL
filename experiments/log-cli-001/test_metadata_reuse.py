"""Reject a no-op and corrupt measured receipts, not just a matching final value."""
import pathlib
import tempfile
import unittest
from check_metadata_reuse import check

HERE = pathlib.Path(__file__).resolve().parent / "metadata-reuse-evidence"
BASE = HERE / "allocation-before-windows.csv"
AFTER = HERE / "allocation-initial-green.csv"


class MetadataReuse(unittest.TestCase):
    def test_no_op_fails_and_implemented_candidate_passes(self):
        with self.assertRaisesRegex(ValueError, "metadata-reuse ceiling"):
            check(BASE, BASE)
        self.assertEqual(len(check(BASE, AFTER)), 16)

    def test_single_sample_peak_charge_and_traffic_faults_are_rejected(self):
        lines = AFTER.read_text(encoding="utf-8-sig").splitlines()
        index = next(i for i, line in enumerate(lines) if line.startswith("reference,64,65536,32,1,"))
        for field in (6, 7, 8):
            changed = lines.copy()
            row = changed[index].split(",")
            row[field] = str(int(row[field]) + 1_000_000_000)
            changed[index] = ",".join(row)
            with self.subTest(field=field), tempfile.TemporaryDirectory() as temporary:
                path = pathlib.Path(temporary) / "fault.csv"
                path.write_text("\n".join(changed), encoding="utf-8")
                with self.assertRaises(ValueError):
                    check(BASE, path)


if __name__ == "__main__":
    unittest.main()
