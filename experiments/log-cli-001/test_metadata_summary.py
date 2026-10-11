"""Small independent corruption controls for the measurement reconciliation."""
import unittest
from summarize_metadata import matrix, validate_utf8


class MetadataSummary(unittest.TestCase):
    def test_matrix_rejects_missing_duplicate_and_unexpected_cells(self):
        header = "engine,sample,ns"
        expected = {("reference", "1"), ("ssa", "1")}
        good = header + "\nreference,1,5\nssa,1,7\n"
        self.assertEqual(len(matrix(good, header, ("engine", "sample"), expected)), 2)
        for bad in (good.replace("ssa,1,7\n", ""), good + "reference,1,5\n", good.replace("ssa,1", "ssa,2")):
            with self.assertRaises(ValueError):
                matrix(bad, header, ("engine", "sample"), expected)

    def test_frozen_accounting_rejects_undercharging(self):
        literal = {"engine": "reference", "work": "32", "transitions": "2390", "value_elements": "2164500"}
        validate_utf8(literal)
        for field in ("transitions", "value_elements"):
            with self.assertRaisesRegex(ValueError, "accounting"):
                validate_utf8(literal | {field: str(int(literal[field]) - 1)})


if __name__ == "__main__":
    unittest.main()
