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


if __name__ == "__main__":
    unittest.main()
