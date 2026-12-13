import io
import subprocess
import unittest
from unittest.mock import patch

import compare


class TimingTests(unittest.TestCase):
    @patch("sys.stdout", new_callable=io.StringIO)
    @patch("sys.stderr", new_callable=io.StringIO)
    @patch("compare.measure")
    def test_every_shared_case_must_win_before_rounding(self, measure, err, out):
        def timings(commands, expected, samples):
            times = {"current": [400_000, 600_000], "baseline": [1, 1]}
            if "bawk" in commands:
                times["bawk"] = [600_000, 600_000]
                if commands["bawk"][-1].name == "words-4096.txt":
                    times["bawk"][0] -= 1  # 99,999.5 ns lead
            return times

        measure.side_effect = timings
        args = ["compare", "--bawk", "bawk", "--baseline", "old", "--samples", "2"]
        with patch("sys.argv", args + ["--require-bawk-lead"]):
            with self.assertRaises(SystemExit) as failure:
                compare.main()
        self.assertEqual(failure.exception.code, 1)
        self.assertEqual(err.getvalue().count("PASS"), 3)
        self.assertIn("4096 B: MISS", err.getvalue())
        self.assertIn("division", out.getvalue())
        with patch("sys.argv", args):
            compare.main()  # Reporting without enforcement remains usable.

    @patch("sys.stdout", new_callable=io.StringIO)
    @patch("sys.stderr", new_callable=io.StringIO)
    @patch("compare.measure")
    def test_exact_lead_passes_all_four_cases(self, measure, err, out):
        measure.side_effect = lambda commands, *_: {
            tool: [600_000 if tool == "bawk" else 500_000] for tool in commands
        }
        with patch("sys.argv", ["compare", "--bawk", "bawk", "--require-bawk-lead"]):
            compare.main()
        self.assertEqual(err.getvalue().count("PASS"), 4)
        self.assertNotIn("MISS", err.getvalue())
        self.assertIn("0.500", out.getvalue())

    @patch("sys.stderr", new_callable=io.StringIO)
    def test_cannot_claim_a_win_without_bawk(self, err):
        with patch("sys.argv", ["compare", "--require-bawk-lead"]):
            with self.assertRaises(SystemExit) as failure:
                compare.main()
        self.assertEqual(failure.exception.code, 2)
        self.assertIn("requires --bawk", err.getvalue())

    @patch("compare.subprocess.run")
    def test_rejects_bad_exit_or_output_even_after_a_good_warmup(self, run):
        for failure in [(1, b"9\n", b""), (0, b"8\n", b""), (0, b"9\n", b"warning")]:
            with self.subTest(failure=failure):
                run.side_effect = [
                    subprocess.CompletedProcess([], 0, b"9\n", b""),
                    subprocess.CompletedProcess([], *failure),
                ]
                with self.assertRaises(SystemExit):
                    compare.measure({"calc": ["anvl-calc"]}, b"9\n", 1)

    @patch("compare.subprocess.run")
    def test_each_tool_runs_first_and_last_and_warmup_is_excluded(self, run):
        run.return_value = subprocess.CompletedProcess([], 0, b"9\n", b"")
        tools = {"a": ["a"], "b": ["b"], "c": ["c"]}
        timings = compare.measure(tools, b"9\n", 3)
        self.assertEqual([len(times) for times in timings.values()], [3, 3, 3])
        order = "".join(call.args[0][0] for call in run.call_args_list)
        self.assertEqual(order, "abc" "abc" "bca" "cab")


if __name__ == "__main__":
    unittest.main()
