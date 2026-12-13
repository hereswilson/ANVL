import io
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import compute


def distance(x, y):
    # Unit-cost edit distance using a full table for each word pair.
    table = [list(range(len(y) + 1))]
    for i, a in enumerate(x, 1):
        row = [i]
        for j, b in enumerate(y, 1):
            row.append(min(table[-1][j] + 1, row[-1] + 1,
                           table[-1][j - 1] + (a != b)))
        table.append(row)
    return table[-1][-1]


class ComputeTests(unittest.TestCase):
    def test_default_inputs_and_independent_answers(self):
        with tempfile.TemporaryDirectory() as tmp:
            cases = {label: (tool, args, expected) for label, tool, args, expected
                     in compute.cases(Path(tmp), None)}
            self.assertEqual(cases["fib-30"], ("anvl-fib", ["--", "30"], b"832040\n"))
            self.assertEqual(cases["sieve-10k"], ("anvl-sieve", ["--", "2"], b"1229\n"))
            for label, count in [("lev-16", 16), ("lev-unicode", 4)]:
                tool, argv, result = cases[label]
                self.assertEqual(tool, "anvl-levenshtein")
                self.assertEqual(argv[:2], ["--unwrap", "--input"])
                words = argv[2].read_bytes().decode().splitlines()
                self.assertEqual(len(words), count)
                self.assertEqual(len(set(words)), count)
                total = sum(distance(x, y) for i, x in enumerate(words) for y in words[:i])
                self.assertEqual(result, f"{total}\n".encode())

    def test_unpinned_external_words_are_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "wrong.txt"
            with self.assertRaisesRegex(SystemExit, "Cannot read word list"):
                list(compute.cases(Path(tmp), path))
            path.write_bytes(b"x" * 9758)
            with self.assertRaisesRegex(SystemExit, "SHA-256"):
                list(compute.cases(Path(tmp), path))

    @patch("sys.stdout", new_callable=io.StringIO)
    @patch("compare.subprocess.run")
    def test_both_builds_must_match_after_warmup(self, run, out):
        run.side_effect = [subprocess.CompletedProcess([], 0, b"832040\n", b"")] * 3 + [
            subprocess.CompletedProcess([], 0, b"832041\n", b"")
        ]
        with patch("sys.argv", ["compute", "--samples", "2", "--baseline", "prior"]):
            with self.assertRaisesRegex(SystemExit, "832041"):
                compute.main()
        self.assertEqual(run.call_args.args[0][0], Path("prior").resolve() / "anvl-fib")
        self.assertEqual([call.kwargs["timeout"] for call in run.call_args_list], [120] * 4)


if __name__ == "__main__":
    unittest.main()
