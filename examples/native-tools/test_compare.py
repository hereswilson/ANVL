import subprocess
import unittest
from unittest.mock import patch

import compare


class TimingTests(unittest.TestCase):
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
