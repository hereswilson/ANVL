import io
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import search


class SearchTests(unittest.TestCase):
    def test_fixture_sizes_and_matching_line_counts(self):
        with tempfile.TemporaryDirectory() as tmp:
            fixtures = {label: (len(path.read_bytes()), expected)
                        for label, path, expected in search.cases(Path(tmp))}
            self.assertEqual(fixtures, {
                "mixed-4k": (4096, b"256\n"),
                "unicode-4k": (4096, b"256\n"),
                "dense-64k": (65536, b"8192\n"),
                "sparse-64k": (65536, b"2\n"),
            })

    @patch("sys.stderr", new_callable=io.StringIO)
    def test_gate_requires_bgrep(self, err):
        with patch("sys.argv", ["search", "--require-bgrep-lead"]):
            with self.assertRaises(SystemExit) as failure:
                search.main()
        self.assertEqual(failure.exception.code, 2)
        self.assertIn("requires --bgrep", err.getvalue())

    @patch("sys.stdout", new_callable=io.StringIO)
    @patch("sys.stderr", new_callable=io.StringIO)
    @patch("search.measure")
    def test_each_shared_case_must_beat_target_before_rounding(self, measure, err, out):
        def timings(commands, expected, samples):
            file = commands["current"][-1]
            self.assertEqual(commands["baseline"][-2:], ["--input", file])
            self.assertEqual(commands["bgrep"][1:], ["-c", "-F", "fn ", file])
            times = {"current": [400000, 600000], "baseline": [1, 1], "bgrep": [600000, 600000]}
            if expected == b"2\n":
                times["bgrep"][0] -= 1
            return times

        measure.side_effect = timings
        argv = ["search", "--baseline", "old", "--bgrep", "bgrep", "--samples", "2"]
        with patch("sys.argv", argv + ["--require-bgrep-lead"]):
            with self.assertRaises(SystemExit) as failure:
                search.main()
        self.assertEqual(failure.exception.code, 1)
        self.assertEqual(err.getvalue().count("PASS"), 3)
        self.assertIn("sparse-64k: MISS", err.getvalue())
        with patch("sys.argv", argv):
            search.main()


if __name__ == "__main__":
    unittest.main()
