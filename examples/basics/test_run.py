import contextlib
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("basics_run", Path(__file__).with_name("run.py"))
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)


class WorkerComparisonTests(unittest.TestCase):
    def run_comparison(self, second_stderr):
        with tempfile.TemporaryDirectory() as directory:
            corpus = Path(directory)
            (corpus / "expected.json").write_text(json.dumps([
                {"file": "case.anvl", "args": [], "expect": {"kind": "value", "value": "66"}}
            ]), encoding="utf-8")
            argv = ["run.py", __file__, "--dir", directory, "--compare-workers"]
            outputs = [subprocess.CompletedProcess([], 0, b"66\n", b""),
                       subprocess.CompletedProcess([], 0, b"66\n", second_stderr)]
            with patch.object(sys, "argv", argv), patch.object(runner.subprocess, "run", side_effect=outputs) as execute:
                with contextlib.redirect_stdout(io.StringIO()):
                    status = runner.main()
                self.assertEqual(execute.call_args_list[0].args[0][-2:], ["--workers", "1"])
                self.assertGreater(int(execute.call_args_list[1].args[0][-1]), 1)
                return status

    def test_equal_native_bytes_pass_the_existing_expectation(self):
        self.assertEqual(self.run_comparison(b""), 0)

    def test_stderr_mismatch_fails_even_when_both_values_pass(self):
        self.assertEqual(self.run_comparison(b"different\r\n"), 2)


class LoweredComparisonTests(unittest.TestCase):
    def run_case(self, stderr, provisional=False, mode="lowered"):
        with tempfile.TemporaryDirectory() as directory:
            corpus = Path(directory)
            (corpus / "expected.json").write_text(json.dumps([
                {"file": "case.anvl", "args": [], "expect": {"kind": "value", "value": "66"},
                 "provisional": provisional}
            ]), encoding="utf-8")
            argv = ["run.py", __file__, "--dir", directory, f"--compare-{mode}"]
            output = io.StringIO()
            with patch.object(sys, "argv", argv), patch.object(runner.subprocess, "run",
                    return_value=subprocess.CompletedProcess([], 0, "66\n", stderr)) as execute:
                with contextlib.redirect_stdout(output):
                    status = runner.main()
                self.assertIn(f"--compare-{mode}", execute.call_args.args[0])
            return status, output.getvalue()

    def test_matching_and_unsupported_are_distinct_coverage(self):
        status, output = self.run_case("lowered: matched\n")
        self.assertEqual(status, 0)
        self.assertIn("1 of 1 executable probes lowered and matching", output)
        status, output = self.run_case("lowered: unsupported: array\n")
        self.assertEqual(status, 0)
        self.assertIn("0 of 1 executable probes lowered and matching", output)

    def test_provisional_differential_mismatch_is_always_fatal(self):
        status, _ = self.run_case("anvl: lowered comparison failed: observations differ\n", True)
        self.assertEqual(status, 2)

    def test_native_matching_and_unsupported_are_distinct_coverage(self):
        status, output = self.run_case("native: matched\n", mode="native")
        self.assertEqual(status, 0)
        self.assertIn("1 of 1 executable probes native and matching", output)
        status, output = self.run_case("native: unsupported: array\n", mode="native")
        self.assertEqual(status, 0)
        self.assertIn("0 of 1 executable probes native and matching", output)

    def test_provisional_native_mismatch_is_always_fatal(self):
        status, _ = self.run_case("anvl: native comparison failed: observations differ\n", True, "native")
        self.assertEqual(status, 2)


if __name__ == "__main__":
    unittest.main()
