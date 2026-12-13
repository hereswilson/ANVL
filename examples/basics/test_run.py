import contextlib
import importlib.util
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("basics_run", Path(__file__).with_name("run.py"))
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)


class ExpectationTests(unittest.TestCase):
    def test_rejection_must_match_the_diagnostic_code_and_requested_location(self):
        case = {"expect": {"kind": "reject", "value": "7:20: T3003"}}
        error = r"anvl: source admission failed: C:\work\T3003.anvl:7:20: T3003: conversion"
        self.assertTrue(runner.check(case, "", error, 1))
        self.assertFalse(runner.check(case, "", error.replace(":7:", ":17:"), 1))
        case["expect"]["value"] = "T3003"
        self.assertTrue(runner.check(case, "", error, 1))
        self.assertFalse(runner.check(case, "", error.replace(" T3003:", " P1102:"), 1))
        self.assertFalse(runner.check(case, "", error.replace(" T3003:", " T30030:"), 1))
        self.assertFalse(runner.check(case, "", error.replace(" T3003:", " P1102: see x:1:2: T3003:"), 1))
        self.assertFalse(runner.check(case, "", error, 101))
        self.assertFalse(runner.check(case, "42\n", error, 1))

    def test_provisional_rejection_text_comes_from_the_message(self):
        case = {"expect": {"kind": "reject", "value": "cycle"}, "provisional": True}
        error = "anvl: source admission failed: cycle.anvl:3:6: T3001: type mismatch"
        self.assertFalse(runner.check(case, "", error, 1))
        self.assertTrue(runner.check(case, "", error.replace("type mismatch", "alias cycle"), 1))
        case["expect"]["value"] = "O400"
        self.assertTrue(runner.check(case, "", error.replace("T3001", "O4005"), 1))
        self.assertFalse(runner.check(case, "", error + " (O4005)", 1))

    def test_panic_must_be_an_anvl_outcome(self):
        case = {"expect": {"kind": "panic", "value": "Overflow"}}
        error = "lowered: matched\nanvl: program panicked: Overflow in foo\n"
        self.assertTrue(runner.check(case, "", error, 1))
        self.assertFalse(runner.check(case, "", error.replace("Overflow", "OverflowOther"), 1))
        self.assertFalse(runner.check(case, "", "thread 'main' panicked: Overflow", 101))
        self.assertFalse(runner.check(case, "42\n", error, 1))

    def test_empty_corpus_is_a_setup_error(self):
        with tempfile.TemporaryDirectory() as directory:
            (Path(directory) / "expected.json").write_text("[]", encoding="utf-8")
            with patch.object(sys, "argv", ["run.py", __file__, "--dir", directory]), \
                 contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(runner.main(), 2)


@unittest.skipUnless(shutil.which("pwsh"), "requires PowerShell 7")
class LocalCheckTests(unittest.TestCase):
    def test_both_corpora_contribute_to_the_exit_status(self):
        # Run the real wrapper and runner. Stand in for Cargo and the ANVL
        # executable so these tests never recursively build the workspace.
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            basics = root / "examples/basics"
            programs = basics / "programs"
            programs.mkdir(parents=True)
            (root / "scripts").mkdir()
            (root / "tools").mkdir()
            shutil.copy(Path(__file__).resolve().parents[2] / "scripts/check.ps1", root / "scripts")
            shutil.copy(runner.__file__, basics)
            (root / "tools/progress.ps1").write_text("param([switch]$Verify)")
            (root / "run").write_text("print(42)")
            command = """
                function cargo {
                    $global:LASTEXITCODE = 0
                    if ($args[0] -eq 'build') {
                        @{ reason='compiler-artifact'; executable=$env:TEST_PYTHON
                           target=@{name='anvl'; kind=@('bin')} } | ConvertTo-Json -Compress
                    }
                }
                & ./scripts/check.ps1
                exit $LASTEXITCODE
            """
            for first, second, provisional, expected in [
                ("41", "42", False, 1), ("42", "41", False, 1),
                ("41", "42", True, 0), ("42", "42", False, 0),
            ]:
                with self.subTest(first=first, second=second, provisional=provisional):
                    for folder, value in [(basics, first), (programs, second)]:
                        (folder / "expected.json").write_text(json.dumps([{
                            "file": "case.anvl", "args": [], "provisional": provisional and folder == basics,
                            "expect": {"kind": "value", "value": value},
                        }]))
                    result = subprocess.run(["pwsh", "-NoProfile", "-NonInteractive", "-Command", command],
                                            cwd=root, env={**os.environ, "TEST_PYTHON": sys.executable},
                                            capture_output=True, text=True, timeout=30)
                    self.assertEqual(result.stdout.count("settled cases pass"), 2, result)
                    self.assertEqual(result.stdout.count("PROV-FAIL"), int(provisional), result)
                    self.assertEqual(result.stdout.count("PASS "), int(first == "42") + int(second == "42"), result)
                    self.assertEqual(result.returncode, expected, result)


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
    def run_case(self, stderr, provisional=False, mode="lowered", timeout=False):
        with tempfile.TemporaryDirectory() as directory:
            corpus = Path(directory)
            (corpus / "expected.json").write_text(json.dumps([
                {"file": "case.anvl", "args": [], "expect": {"kind": "value", "value": "66"},
                 "provisional": provisional}
            ]), encoding="utf-8")
            argv = ["run.py", __file__, "--dir", directory, f"--compare-{mode}"]
            output = io.StringIO()
            with patch.object(sys, "argv", argv), patch.object(runner.subprocess, "run",
                    side_effect=subprocess.TimeoutExpired("anvl", 120) if timeout else None,
                    return_value=subprocess.CompletedProcess([], 0, "66\n", stderr)) as execute:
                with contextlib.redirect_stdout(output):
                    status = runner.main()
                self.assertIn(f"--compare-{mode}", execute.call_args.args[0])
            return status, output.getvalue()

    def test_only_settled_timeouts_fail_the_scoreboard(self):
        status, output = self.run_case("", timeout=True)
        self.assertEqual(status, 1)
        self.assertIn("1 timed out", output)
        status, output = self.run_case("", provisional=True, timeout=True)
        self.assertEqual(status, 0)
        self.assertIn("PROV-TIMEOUT", output)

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
