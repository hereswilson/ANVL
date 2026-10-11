import copy
import hashlib
import pathlib
import tempfile
import unittest

from slice_receipt import verify, verify_tasks, task_digest


class ReceiptTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = pathlib.Path(self.temp.name)
        for name, data in (("code.rs", "code"), ("test.rs", "test"), ("red.log", "fail"), ("green.log", "pass"), ("control.log", "wrong result detected")):
            (self.root / name).write_text(data, encoding="utf8")
        def bound(name):
            return {"path": name, "sha256": hashlib.sha256((self.root / name).read_bytes()).hexdigest()}
        self.receipt = {
            "schema": "anvl-slice-receipt/1", "task_id": "A", "slice": "feature-one",
            "status": "qualified", "strategy": "tdd", "scope": "Fixture feature behavior",
            "input_patterns": ["*.rs"],
            "inputs": {name: bound(name)["sha256"] for name in ("code.rs", "test.rs")},
            "red": dict(bound("red.log"), argv=["test", "feature"], exit_code=1, expected_failure="feature absent"),
            "green": dict(bound("green.log"), argv=["test", "feature"], exit_code=0),
            "test_oracle": {
                "basis": "Hand-calculated fixture output, not the implementation's result.",
                "failure_mode": "A deliberately wrong result must be rejected by the actual assertion.",
                "control": dict(bound("control.log"), argv=["test", "fault-control"], exit_code=0),
            },
            "reviews": {key: "Fixture reviewed; see passing test output." for key in ("adversarial", "performance", "research", "security", "limitations")},
        }

    def test_valid(self):
        verify(self.root, self.receipt, "A")

    def test_oracle_review_and_bound_fault_evidence_are_required(self):
        mutations = [
            lambda r: r.pop("test_oracle"),
            lambda r: r["test_oracle"].update(basis=" "),
            lambda r: r["test_oracle"].update(failure_mode=""),
            lambda r: r["test_oracle"].pop("control"),
            lambda r: r["test_oracle"]["control"].update(exit_code=1),
            lambda r: r["test_oracle"]["control"].update(path="missing.log"),
            lambda r: r["test_oracle"]["control"].update(sha256="0" * 64),
            lambda r: r["test_oracle"]["control"].update(argv=[]),
        ]
        for index, mutate in enumerate(mutations):
            with self.subTest(control=index):
                receipt = copy.deepcopy(self.receipt)
                mutate(receipt)
                with self.assertRaises(ValueError):
                    verify(self.root, receipt, "A")
        (self.root / "control.log").write_text("tampered", encoding="utf8")
        with self.assertRaises(ValueError):
            verify(self.root, self.receipt, "A")

    def test_required_change_cannot_be_omitted(self):
        with self.assertRaises(ValueError):
            verify(self.root, self.receipt, "A", ["missing.rs"])

    def test_task_adoption_and_completion(self):
        task = {"id": "A", "status": "in_progress"}
        with self.assertRaises(ValueError):
            verify_tasks(self.root, [task], {}, {})
        pending = {"task_id": "A", "status": "pending", "reason": "Qualification not finished"}
        verify_tasks(self.root, [task], {}, {"A": pending})
        with self.assertRaises(ValueError):
            verify_tasks(self.root, [dict(task, status="complete")], {}, {"A": pending})
        verify_tasks(self.root, [dict(task, status="planned")], {}, {})
        complete = dict(task, status="complete")
        baseline = {"A": task_digest(complete)}
        verify_tasks(self.root, [complete], baseline, {})
        with self.assertRaises(ValueError):
            verify_tasks(self.root, [dict(complete, objective="changed")], baseline, {})
        verify_tasks(self.root, [complete], {}, {"A": dict(task_id="A", status="qualified", current=self.receipt)})

    def test_stale_code_and_new_inputs(self):
        (self.root / "code.rs").write_text("new", encoding="utf8")
        with self.assertRaises(ValueError):
            verify(self.root, self.receipt, "A")
        (self.root / "code.rs").write_text("code", encoding="utf8")
        (self.root / "new.rs").write_text("new", encoding="utf8")
        with self.assertRaises(ValueError):
            verify(self.root, self.receipt, "A")

    def test_missing_and_tampered_outputs(self):
        (self.root / "green.log").write_text("different", encoding="utf8")
        with self.assertRaises(ValueError):
            verify(self.root, self.receipt, "A")
        (self.root / "green.log").unlink()
        with self.assertRaises(ValueError):
            verify(self.root, self.receipt, "A")

    def test_invalid_claims(self):
        mutations = [
            lambda r: r.update(task_id="B"),
            lambda r: r.update(status="pending"),
            lambda r: r.update(input_patterns=["../*.rs"]),
            lambda r: r.update(input_patterns=[]),
            lambda r: r["inputs"].pop("test.rs"),
            lambda r: r["green"].update(exit_code=1),
            lambda r: r["red"].update(exit_code=0),
            lambda r: r["red"].update(argv=["other"]),
            lambda r: r["red"].update(expected_failure=""),
            lambda r: r["green"].update(path="../green.log"),
            lambda r: r["reviews"].update(performance=""),
        ]
        for mutate in mutations:
            with self.subTest(mutate=mutate), self.assertRaises(ValueError):
                receipt = copy.deepcopy(self.receipt)
                mutate(receipt)
                verify(self.root, receipt, "A")


if __name__ == "__main__":
    unittest.main()
