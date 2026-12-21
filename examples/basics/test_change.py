import contextlib
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("basics_run", Path(__file__).with_name("run.py"))
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)


def result(out="42\n", err="ssa: matched\n", code=0):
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

    def test_change_requires_ssa_proof_even_without_other_comparisons(self):
        report = self.verify([result(), result(err="")], status=2)
        self.assertIn("ssa", report["error"])
        for command in self.calls:
            self.assertLess(command.index("--compare-ssa"), command.index("--"))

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
            return result(err="ssa: matched\nlowered: matched\n")

        self.verify(read, "--compare-lowered", "--std")
        self.assertEqual(contents, [self.before.read_bytes(), self.after.read_bytes()])

    def test_panic_and_rejection_must_match_the_requested_reason(self):
        self.case.update(expect={"kind": "reject", "value": "2:10: T3003"},
                         expect_after={"kind": "panic", "value": "Overflow"})
        reject = result("", "anvl: source admission failed: file:2:10: T3003: type\n", 1)
        panic = result("", "ssa: matched\nanvl: program panicked: Overflow\n", 1)
        self.verify([reject, panic])
        self.verify([reject, result("", "ssa: matched\nanvl: program panicked: ZeroDivision\n", 1)], status=1)
        self.verify([reject, result("", "anvl: program panicked: Overflow\n", 1)], status=2)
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

    def test_llvm_change_verifies_both_versions_with_the_selected_backend(self):
        case = dict(self.case, args=["--llvm"])
        matched = result(err="ssa: matched\nnative: matched\n")
        self.verify([matched, matched], "--compare-native", "--llvm", cases=[case])
        self.assertEqual(len(self.calls), 2)
        for command in self.calls:
            marker = command.index("--")
            self.assertIn("--llvm", command[:marker])
            self.assertEqual(command[marker + 1:], ["--llvm"])

    def test_requested_comparisons_must_finish_on_both_sides(self):
        for engine in ("lowered", "native"):
            matched = result(err=f"ssa: matched\n{engine}: matched\n")
            for error in ["", f"{engine}: unsupported: array\n", f"{engine} comparison failed: mismatch\n"]:
                with self.subTest(engine=engine, error=error):
                    self.verify([matched, result(err="ssa: matched\n" + error)], f"--compare-{engine}", status=2)
            self.verify([matched, matched], f"--compare-{engine}")
        self.verify([result(), result(), result(), result(err="other\n")], "--compare-workers", status=2)
        timeout = self.verify([result(), subprocess.TimeoutExpired("run", 1)], status=2)
        self.assertIn("case 1 after timed out", timeout["error"])
        self.case["expect"] = {"kind": "reject", "value": "T3003"}
        self.verify([], "--compare-native", status=2)

    def test_jobs_overlap_and_keep_case_order_and_independent_answers(self):
        for jobs in (2, 4):
            with self.subTest(jobs=jobs):
                barrier = threading.Barrier(jobs, timeout=5)
                after_started = threading.Event()

                def answer(command, **kwargs):
                    side = Path(command[2]).stem
                    barrier.wait()
                    if side == "after":
                        after_started.set()
                    elif not after_started.wait(5):
                        self.fail("the other side never started")
                    return result(command[-1] + "-" + side + "\n", "ssa: matched\nlowered: matched\n")

                cases = [dict(self.case, args=[s], expect={"kind": "value", "value": s + "-before"},
                              expect_after={"kind": "value", "value": s + "-after"})
                         for s in ("--input", "second")]
                cases.insert(1, dict(self.case, provisional=True))
                report = self.verify(answer, "--jobs", str(jobs), "--compare-lowered", cases=cases)
                self.assertEqual([row["case"] for row in report["cases"]], [1, 3])
                self.assertEqual(report["verified_cases"], 2)
                self.assertEqual(len(self.calls), 4)

    def test_jobs_stop_on_incomplete_pair_and_report_the_failing_side(self):
        def timeout(command, **kwargs):
            if Path(command[2]).stem == "after":
                raise subprocess.TimeoutExpired("run", 1)
            return result()

        report = self.verify(timeout, "--jobs", "2", cases=[self.case] * 3, status=2)
        self.assertIn("case 1 after timed out", report["error"])
        self.assertEqual(len(self.calls), 2)
        self.assertEqual(report["verified_cases"], 0)

    def test_jobs_still_require_worker_agreement_and_stable_inputs(self):
        def mismatch(command, **kwargs):
            return result(err="different\n" if "--workers" in command and
                          command[command.index("--workers") + 1] == "1" else "")

        report = self.verify(mismatch, "--jobs", "2", "--compare-workers", status=2)
        self.assertIn("case 1 before failed to complete. worker", report["error"])

        def edit(command, **kwargs):
            if Path(command[2]).stem == "after":
                self.manifest.write_bytes(b"[]")
            return result()

        report = self.verify(edit, "--jobs", "2", status=2)
        self.assertIn("manifest changed", report["error"])

    def test_worker_start_failure_is_an_incomplete_check(self):
        with patch("concurrent.futures.ThreadPoolExecutor.map", side_effect=RuntimeError("can't start new thread")):
            report = self.verify([], "--jobs", "2", status=2)
        self.assertEqual(report["status"], "incomplete")
        self.assertIn("can't start new thread", report["error"])
        self.assertFalse(self.calls)

    def test_jobs_are_bounded_and_only_apply_to_change_verification(self):
        for args in (["--jobs", "1"], ["--verify-change", "a", "b", "--jobs", "8"]):
            with self.subTest(args=args), patch.object(sys, "argv", ["run.py", *args]), \
                 contextlib.redirect_stderr(io.StringIO()) as err, self.assertRaises(SystemExit) as error:
                runner.main()
            self.assertEqual(error.exception.code, 2)
            self.assertIn("--jobs", err.getvalue())


if __name__ == "__main__":
    unittest.main()
