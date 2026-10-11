import pathlib
import tempfile
import unittest
from unittest import mock

from task_closure import check


class ClosureTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = pathlib.Path(self.directory.name)
        (self.root / "output.txt").write_text("evidence", encoding="utf8")
        self.tasks = [{"id": "A", "status": "complete", "depends_on": [],
                       "required_outputs": ["output.txt"]}]

    def test_valid(self):
        check(self.root, self.tasks)

    def test_linked_outputs_are_rejected(self):
        link = self.root / "linked.txt"
        try:
            link.symlink_to(self.root / "output.txt")
        except OSError as error:
            self.skipTest(f"Host cannot create symlink fixture: {error}")
        for name in ("linked.txt", "linked*.txt"):
            with self.subTest(name=name), self.assertRaises(ValueError):
                check(self.root, [dict(self.tasks[0], required_outputs=[name])])

    def test_outputs(self):
        for path in ("missing", "../output.txt", "/output.txt", "C:/output.txt",
                     "**", "no-match-*.txt", "./output.txt"):
            with self.subTest(path=path), self.assertRaises(ValueError):
                check(self.root, [dict(self.tasks[0], required_outputs=[path])])

    def test_dependency_errors(self):
        variants = [
            [dict(self.tasks[0], depends_on=["missing"])],
            [dict(self.tasks[0], depends_on=["A"])],
            [*self.tasks, self.tasks[0]],
            [dict(self.tasks[0], depends_on=["B"]), {"id": "B", "status": "planned", "depends_on": []}],
            [dict(self.tasks[0], status="planned", depends_on=["B"]), {"id": "B", "status": "planned", "depends_on": ["A"]}],
        ]
        for tasks in variants:
            with self.subTest(tasks=tasks), self.assertRaises(ValueError):
                check(self.root, tasks)

    def test_glob_and_directory(self):
        folder = self.root / "files"
        folder.mkdir()
        (folder / "one.txt").write_text("one", encoding="utf8")
        for path in ("files/", "files/**", "files/*.txt"):
            check(self.root, [dict(self.tasks[0], required_outputs=[path])])

    def test_future_release_is_not_completion(self):
        task = {"id": "RELEASE-001", "status": "in_progress", "depends_on": ["M7-GATE", "ADOPT0"]}
        check(self.root, [task])
        with self.assertRaises(ValueError):
            check(self.root, [dict(task, status="complete")])
        with self.assertRaises(ValueError):
            check(self.root, [dict(task, id="OTHER")])

    def test_recursive_output_is_walked_once(self):
        directory = self.root / "files/one/two"
        directory.mkdir(parents=True)
        (directory / "result.txt").write_text("result", encoding="utf8")
        walks = []
        original = pathlib.Path.rglob
        def walk(path, pattern):
            walks.append(path)
            return original(path, pattern)
        with mock.patch.object(pathlib.Path, "rglob", walk):
            check(self.root, [dict(self.tasks[0], required_outputs=["files/**"])])
        self.assertEqual(len(walks), 1)

    def test_rename_is_scoped_and_requires_rename_task(self):
        file = self.root / "crates/anvl-spec/src/lib.rs"
        file.parent.mkdir(parents=True)
        file.write_text("crate", encoding="utf8")
        old = {"id": "M0-002", "status": "complete", "depends_on": [], "required_outputs": ["crates/ansl-spec/src/lib.rs"]}
        with self.assertRaises(ValueError):
            check(self.root, [old])
        rename = {"id": "NAME-001", "status": "complete", "depends_on": [], "required_outputs": ["output.txt"]}
        check(self.root, [old, rename])
        with self.assertRaises(ValueError):
            check(self.root, [dict(old, id="OTHER"), rename])


if __name__ == "__main__":
    unittest.main()
