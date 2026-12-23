"""Replay orchestration controls; actual CLI qualification is a separate run."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import acceptance_cli


class StopOnFailure(unittest.TestCase):
    def test_empty_corpus_fails_before_launch(self):
        with tempfile.TemporaryDirectory() as directory, \
                patch.object(acceptance_cli, "collect", return_value=([], {})), \
                patch.object(acceptance_cli.subprocess, "run") as run:
            root = Path(directory)
            with self.assertRaisesRegex(RuntimeError, "empty acceptance corpus"):
                acceptance_cli.replay(root, root, Mock())
            run.assert_not_called()
            self.assertFalse((root / "acceptance-summary.json").exists())

    def test_real_corpus_retains_success_and_error_classes(self):
        vectors, _ = acceptance_cli.collect()
        self.assertGreaterEqual(len(vectors), 80)
        self.assertLessEqual({0, 2, 3, 5}, {v["expected"][0] for v in vectors})

    def test_boundary_checks_refuse_assertion_disabled_startup(self):
        for name in ("launcher_tests.py", "linux_supervisor_tests.py"):
            for optimization in ("-O", "-OO"):
                with self.subTest(script=name, optimization=optimization):
                    result = subprocess.run(
                        [sys.executable, optimization, "-B", str(Path(__file__).with_name(name))],
                        capture_output=True, timeout=5)
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn(b"CLI boundary checks require enabled assertions", result.stderr)

    def test_distinct_group_fixture_uses_lexical_order_across_width_boundary(self):
        data, expected = acceptance_cli.distinct_groups(1001)
        groups = json.loads(expected[1])["groups"]
        self.assertEqual([row["service"] for row in groups[100:103]], ["g100", "g1000", "g101"])
        self.assertEqual(len(groups), 1001)
        self.assertEqual(acceptance_cli.oracle.render(acceptance_cli.oracle.analyze(data)), expected[1])

    def test_distinct_group_fixture_has_independent_literal_order_and_values(self):
        data, expected = acceptance_cli.distinct_groups(2)
        self.assertEqual(data, b'{"service":"g001","level":"info","duration_ms":1}\n'
                              b'{"service":"g000","level":"info","duration_ms":1}\n')
        self.assertEqual(expected, (0, b'{"groups":[{"service":"g000","count":1,"duration_sum_ms":1,"duration_max_ms":1},'
                                       b'{"service":"g001","count":1,"duration_sum_ms":1,"duration_max_ms":1}]}\n', b""))
        self.assertEqual(acceptance_cli.oracle.render(acceptance_cli.oracle.analyze(data)), expected[1])

    def run_replay(self, results, diagnosis=None, *, stop=True):
        vectors = [
            {"data": b"first", "options": {}, "human": False,
             "expected": (0, b"one\n", b""), "origins": ["literal-first"]},
            {"data": b"second", "options": {}, "human": False,
             "expected": (0, b"two\n", b""), "origins": ["literal-second"]},
        ]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            diagnose = diagnosis or Mock(return_value=({"native": "observed"}, {"worker": "observed"}))
            with patch.object(acceptance_cli, "collect", return_value=(vectors, {})), \
                    patch.object(acceptance_cli.subprocess, "run", side_effect=results) as run:
                error = None
                try:
                    acceptance_cli.replay(root, root, diagnose, stop_on_failure=stop)
                except (RuntimeError, AssertionError) as caught:
                    error = caught
                receipt = json.loads((root / "acceptance-corpus.json").read_bytes())
                saved = [(root / (row["name"] + ".stdout")).read_bytes() for row in receipt["outcomes"]]
                return error, run.call_count, receipt, saved, diagnose.call_count

    def test_first_wrong_output_is_retained_and_second_case_is_not_run(self):
        error, calls, receipt, saved, diagnoses = self.run_replay([
            subprocess.CompletedProcess([], 0, b"WRONG\n", b""),
            subprocess.CompletedProcess([], 0, b"two\n", b""),
        ])
        self.assertIsInstance(error, RuntimeError)
        self.assertEqual((calls, diagnoses, len(receipt["vectors"])), (1, 1, 2))
        self.assertEqual([row["passed"] for row in receipt["outcomes"]], [False])
        self.assertEqual(saved, [b"WRONG\n"])
        self.assertEqual(receipt["outcomes"][0]["worker_diagnosis"], [{"native": "observed"}, {"worker": "observed"}])

    def test_diagnostic_failure_does_not_erase_the_original_mismatch(self):
        error, calls, receipt, saved, _ = self.run_replay(
            [subprocess.CompletedProcess([], 125, b"", b"failed")],
            Mock(side_effect=ValueError("diagnosis unavailable")))
        self.assertIsInstance(error, RuntimeError)
        self.assertEqual(calls, 1)
        self.assertEqual(receipt["outcomes"][0]["actual_exit"], 125)
        self.assertIn("diagnosis unavailable", receipt["outcomes"][0]["diagnosis_error"])
        self.assertEqual(saved, [b""])

    def test_matching_results_continue_without_diagnosis(self):
        error, calls, receipt, saved, diagnoses = self.run_replay([
            subprocess.CompletedProcess([], 0, b"one\n", b""),
            subprocess.CompletedProcess([], 0, b"two\n", b""),
        ])
        self.assertIsNone(error)
        self.assertEqual((calls, diagnoses), (2, 0))
        self.assertEqual([row["passed"] for row in receipt["outcomes"]], [True, True])
        self.assertEqual(saved, [b"one\n", b"two\n"])

    def test_legacy_replay_still_records_both_before_final_failure(self):
        error, calls, receipt, _, _ = self.run_replay([
            subprocess.CompletedProcess([], 0, b"WRONG\n", b""),
            subprocess.CompletedProcess([], 0, b"two\n", b""),
        ], stop=False)
        self.assertIsInstance(error, AssertionError)
        self.assertEqual(calls, 2)
        self.assertEqual([row["passed"] for row in receipt["outcomes"]], [False, True])


if __name__ == "__main__":
    unittest.main()
