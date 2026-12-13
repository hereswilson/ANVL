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


def result(out="42\n", err="", code=0):
    return subprocess.CompletedProcess([], code, out.encode(), err.encode())


class ChangeTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        root = Path(directory.name)
        self.before, self.after = root / "main.anvl", root / "edited.anvl"
        self.before.write_text("module main; fn main() -> u8 { 42_u8 }", encoding="utf-8")
        self.after.write_text("module main; fn main() -> u8 !{panic} { 6_u8 * 7_u8 }", encoding="utf-8")
        self.manifest = root / "expected.json"
        self.case = {"file": self.before.name, "args": [], "expect": {"kind": "value", "value": "42"}}

    def verify(self, responses, *flags, cases=None, status=0):
        self.manifest.write_text(json.dumps([self.case] if cases is None else cases), encoding="utf-8")
        argv = ["run.py", __file__, "--verify-change", str(self.before), str(self.after), *flags]
        output = io.StringIO()
        with patch.object(sys, "argv", argv), contextlib.redirect_stdout(output), \
             patch.object(runner.subprocess, "run", side_effect=responses) as execute:
            self.assertEqual(runner.main(), status, output.getvalue())
        self.calls = [call.args[0] for call in execute.call_args_list]
        return json.loads(output.getvalue())

    def test_explicit_change_and_unchanged_case_use_independent_answers(self):
        changed = dict(self.case, args=["--input", "literal"], expect_after={"kind": "value", "value": "43"})
        cases = [dict(self.case, file="other.anvl"), self.case, changed, dict(self.case, provisional=True)]
        report = self.verify([result(), result(), result(), result("43\n")], cases=cases)
        self.assertEqual(report["verified_cases"], 2)
        self.assertEqual(report["provisional_skipped"], 1)
        self.assertNotEqual(report["sha256"]["before"], report["sha256"]["after"])
        self.assertGreaterEqual(report["verification_seconds"], 0)
        self.assertEqual(self.calls[-1][-3:], ["--", "--input", "literal"])
        stale = self.verify([result(), result()], cases=[changed], status=1)
        self.assertEqual(stale["verified_cases"], 0)
        self.assertEqual(stale["cases"][0]["after"]["expected"], changed["expect_after"])

    def test_wrong_baseline_broken_candidate_and_text_whitespace_are_failures(self):
        bad = result("", "anvl: source admission failed: edit.anvl:2:10: T3003: bad type\n", 1)
        for first, last, side in [(result("41\n"), result(), "before"), (result(), bad, "after"),
                                  (result(), result("42 \n"), "after")]:
            with self.subTest(side=side):
                report = self.verify([first, last], status=1)
                self.assertEqual(report["cases"][0][side]["status"], "failed")

    def test_cli_receives_both_distinct_sources_and_explicit_options(self):
        contents = []

        def read(command, **kwargs):
            contents.append(Path(command[2]).read_bytes())
            self.assertEqual(command[1], "run")
            self.assertIn("--std", command)
            self.assertLess(command.index("--compare-lowered"), command.index("--"))
            return result(err="lowered: matched\n")

        self.verify(read, "--compare-lowered", "--std")
        self.assertEqual(contents, [self.before.read_bytes(), self.after.read_bytes()])

    def test_panic_and_rejection_must_match_the_requested_reason(self):
        self.case.update(expect={"kind": "reject", "value": "2:10: T3003"},
                         expect_after={"kind": "panic", "value": "Overflow"})
        reject = result("", "anvl: source admission failed: file:2:10: T3003: type\n", 1)
        panic = result("", "anvl: program panicked: Overflow\n", 1)
        self.verify([reject, panic])
        self.verify([reject, result("", "anvl: program panicked: ZeroDivision\n", 1)], status=1)
        self.verify([result("", "anvl: source admission failed: file:2:11: T3003: type\n", 1), panic], status=1)

    def test_no_vacuous_or_ambiguous_success(self):
        for cases in [[], [dict(self.case, file="other.anvl")], [dict(self.case, provisional=True)],
                      [dict(self.case, provisional="false")], [dict(self.case, args="--std")],
                      [dict(self.case, expect_after={"kind": "value"})]]:
            with self.subTest(cases=cases):
                report = self.verify([], cases=cases, status=2)
                self.assertEqual(report["status"], "incomplete")
                self.assertFalse(self.calls)
        self.after.write_bytes(self.before.read_bytes())
        self.verify([], status=2)

    def test_source_or_oracle_changed_during_verification(self):
        for path in (self.after, self.manifest):
            def edit(*args, **kwargs):
                path.write_bytes(path.read_bytes() + b" ")
                return result()
            with self.subTest(path=path):
                report = self.verify(edit, status=2)
                self.assertIn("changed", report["error"])

    def test_requested_comparisons_must_finish_on_both_sides(self):
        for engine in ("lowered", "native"):
            matched = result(err=f"{engine}: matched\n")
            for error in ["", f"{engine}: unsupported: array\n", f"{engine} comparison failed: mismatch\n"]:
                with self.subTest(engine=engine, error=error):
                    self.verify([matched, result(err=error)], f"--compare-{engine}", status=2)
            self.verify([matched, matched], f"--compare-{engine}")
        self.verify([result(), result(), result(), result(err="other\n")], "--compare-workers", status=2)
        timeout = self.verify([result(), subprocess.TimeoutExpired("run", 1)], status=2)
        self.assertIn("case 1 after timed out", timeout["error"])
        self.case["expect"] = {"kind": "reject", "value": "T3003"}
        self.verify([], "--compare-native", status=2)


if __name__ == "__main__":
    unittest.main()
