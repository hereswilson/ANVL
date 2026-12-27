import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import parse_decimal as task


class DecimalTests(unittest.TestCase):
    def test_frozen_workload(self):
        rows = task.BATCH.split(b"\n")
        self.assertEqual(rows.pop(), b"")
        self.assertEqual((len(task.BATCH), len(rows)), (65536, 12288))
        self.assertTrue(all(row.isdigit() and int(row) < 2**64 for row in rows))
        self.assertEqual(sum(map(int, rows)), 8821379117056)
        for name, raw, count, total in task.ACCEPT:
            with self.subTest(name=name):
                self.assertTrue(raw.endswith(b"\n"))
                numbers = list(map(int, raw[:-1].split(b"\n")))
                self.assertEqual((len(numbers), sum(numbers)), (count, total))
        self.assertEqual(task.EXPECTED, "Totals { count: 12288, sum: 8821379117056 }\n")

    def test_exact_rejections(self):
        self.assertEqual(len(task.ACCEPT), 4)
        cases = {data: error for _, data, error in task.REJECT}
        self.assertEqual(len(cases), 10)
        self.assertEqual(cases[b""], "Empty")
        self.assertEqual(cases[b"7\n4"], "MissingLf(3)")
        self.assertEqual(cases[b"18446744073709551616\n"], "Overflow(19)")
        self.assertEqual(cases[b"18446744073709551615\n1\n"], "SumOverflow(22)")
        self.assertEqual(cases[b"1\n\x00\n"], "Malformed(2)")
        self.assertEqual(cases[task.BATCH[:-1] + b"x"], "Malformed(65535)")

    def test_wrong_diagnostic_timeout_and_partial_answer_fail(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "input"
            path.write_bytes(b"18446744073709551616\n")
            expected = (1, "", "anvl: DecimalError::Overflow(19)\n")
            with patch.object(task.bench, "measure", return_value=(*expected, 0.1, None)):
                self.assertEqual(task.check("tool", path, "range", expected), 0.1)
            for code, out, err in [(0, "", "anvl: DecimalError::Overflow(19)\n"),
                                   (1, "", "anvl: program panicked: Overflow\n"),
                                   (1, "", "anvl: DecimalError::Overflow(18)\n"),
                                   (1, "0\n", "anvl: DecimalError::Overflow(19)\n"),
                                   (-9, "", "timed out")]:
                reply = (code, out, err, 0.1, None)
                with self.subTest(err=err), patch.object(task.bench, "measure", return_value=reply):
                    with self.assertRaisesRegex(ValueError, "range"):
                        task.check("tool", path, "range", expected)

    def test_every_repeat_checks_the_actual_file_and_answer(self):
        seen = []

        def launch(command, timeout):
            self.assertEqual(command[:3], ["tool", "--unwrap", "--input"])
            seen.append(Path(command[3]).read_bytes())
            answer = "Totals { count: 12288, sum: 8821379117056 }\n"
            if len(seen) == 3:
                answer = "Totals { count: 12287, sum: 8821379117056 }\n"
            return 0, answer, "", 0.125, None

        with tempfile.TemporaryDirectory() as folder, patch.object(task.bench, "measure", launch):
            with self.assertRaisesRegex(ValueError, "repeat 2"):
                task.batch("tool", Path(folder) / "input", 3)
        self.assertEqual(seen, [task.BATCH] * 3)


if __name__ == "__main__":
    unittest.main()
