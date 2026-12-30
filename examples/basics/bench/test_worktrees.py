"""Controls for the disposable worktree benchmark."""
from contextlib import chdir
import os
from pathlib import Path
import tempfile
import threading
import unittest
from unittest.mock import Mock, patch

import worktrees as w


class Worktrees(unittest.TestCase):
    def test_scale_cases_have_independent_answers(self):
        for width in (1, 2, 4, 8, 16):
            cases = w.inputs("rs", 32, width)
            self.assertEqual([n for _, n in cases],
                             [15268864 + i * 21276 for i in range(width + 1)])
        for width, count in ((0, 32), (3, 32), (17, 32), (4, 4)):
            with self.assertRaises(ValueError):
                w.inputs("anvl", count, width)
        with patch.object(w, "fixture", return_value=(b"x", 1)):
            with self.assertRaisesRegex(ValueError, "duplicate"):
                w.inputs("rs", 32, 2)

    def test_throughput_uses_overlapping_wall_not_sum(self):
        metrics = w.metrics(2_000_000_000, [{"checked_ns": 1_500_000_000},
                                            {"checked_ns": 1_800_000_000}])
        self.assertEqual(metrics["verified_per_minute"], 60)
        self.assertEqual(metrics["worst_worker_ns"], 1_800_000_000)
        with self.assertRaises(ValueError):
            w.metrics(0, [])

    def test_resources_exclude_prior_cpu_and_sum_simultaneous_rss(self):
        old, child, recycled = (1, 10), (2, 10), (2, 12)
        meter = w.Resources()
        self.assertEqual(meter.report()["status"], "unavailable")
        meter.observe({old: (20, 500)}, baseline=True)
        meter.observe({old: (21, 50), child: (2, 80)})
        meter.observe({old: (22, 100), recycled: (1, 5)})
        stats = meter.report()
        self.assertEqual(stats["peak_sum_rss_bytes"], 130)
        self.assertEqual(stats["cpu_seconds"], 5)

    def test_strict_forge_is_pinned_and_failure_stops_launch(self):
        with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, clear=False):
            os.environ.pop("FORGE_BACKEND", None)
            root = Path(tmp).resolve()
            forge = root / "bin" / "forge"
            forge.parent.mkdir()
            forge.touch()
            (root / "backend").mkdir()
            trees = [root / "seeded" / str(i) for i in range(4)]
            for tree in trees:
                tree.mkdir(parents=True)
            other = root / "cold" / "0"
            stores = [w.rust_env(t, forge)["FORGE_STORE"] for t in trees + [other]]
            self.assertEqual(len(set(stores[:4])), 1)
            self.assertNotEqual(stores[0], stores[4])
            self.assertTrue(Path(stores[0]).is_relative_to(root / "seeded"))
            argv = ["worktrees.py", "--smoke", "--tool", "forge", "--forge", "bin/forge"]
            calls = [Mock(stdout=b"forge 0.2.0\ncargo 1.99.0\n"),
                     Mock(stdout=b"rustc 1.99.0\n"), RuntimeError("compile failed")]
            with patch("sys.argv", argv), chdir(root), \
                    patch.object(w, "checkouts", return_value=trees), patch.object(w, "emit"), \
                    patch.object(w, "command", side_effect=calls) as invoke:
                with self.assertRaisesRegex(RuntimeError, "compile failed"):
                    w.main()
            version, rustc, build = [c.args for c in invoke.call_args_list]
            self.assertEqual(version[0], [str(forge), "+1.99.0", "--version"])
            self.assertEqual(rustc[0], ["rustc", "-Vv"])
            self.assertEqual(build[0], [str(forge), "+1.99.0", "build", "--locked",
                                        "--offline", "-j1", "--no-llvm-fallback"])
            for _, _, env in (version, rustc, build):
                self.assertEqual(env["FORGE_OFFLINE"], "1")
                self.assertEqual(env["RUSTUP_TOOLCHAIN"], "1.99.0")
                self.assertEqual(env["FORGE_STORE"], stores[0])
                self.assertEqual(env["FORGE_BACKEND"], str(root / "backend"))

    def test_distinct_edits_and_stale_answers(self):
        # For 32 helpers no remainder wraps: 496 * 30784, delta 21276*i.
        for lang in ("rs", "anvl"):
            cases = [w.fixture(lang, 32, i) for i in [None, 1, 2, 3, 4, 5]]
            self.assertEqual(len({src for src, _ in cases}), 6)
            self.assertEqual([n for _, n in cases],
                             [15268864, 15290140, 15311416, 15332692, 15353968, 15375244])
        w.check_output(b"15290140\n", 15290140)
        for wrong in (b"15268864\n", b"15311416\n", b"15290140\n0\n"):
            with self.assertRaises(ValueError):
                w.check_output(wrong, 15290140)

    def test_build_failure_never_runs_previous_image(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            output = root / "old"
            output.write_bytes(b"stale")
            build = Mock(side_effect=RuntimeError("build failed"))
            launch = Mock()
            worker = w.Worker(root / "main.rs", output, build, launch)
            with patch.object(w, "metrics") as metrics:
                with self.assertRaisesRegex(RuntimeError, "build failed"):
                    w.batch([worker], [(b"bad", 1)])
                metrics.assert_not_called()
            build.assert_called_once()
            launch.assert_not_called()
            self.assertEqual(output.read_bytes(), b"stale")

    def test_four_real_worktrees_overlap_without_aliasing(self):
        gate = threading.Barrier(4, timeout=5)
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp).resolve()
            with patch.dict(os.environ, GIT_DIR=str(base / "sentinel"),
                            GIT_INDEX_FILE=str(base / "index"), GIT_WORK_TREE=str(base)):
                trees = w.checkouts(base)
            self.assertEqual(len(set(trees)), 4)
            self.assertTrue(all((t / ".git").is_file() for t in trees))
            self.assertFalse((base / "sentinel").exists())
            self.assertFalse((base / "index").exists())

            def build():
                gate.wait()
                return {}

            workers = [w.Worker(t / "main.rs", w.rust_output(t), build,
                                lambda src, n: {"answer": n}) for t in trees]
            self.assertEqual(len({worker.output.parent for worker in workers}), 4)
            inputs = [(bytes([i]), i) for i in range(4)]
            result = w.batch(workers, inputs)
            self.assertEqual([s["answer"] for s in result["samples"]], list(range(4)))
            self.assertEqual([worker.source.read_bytes() for worker in workers],
                             [bytes([i]) for i in range(4)])
            with self.assertRaises(ValueError):
                w.batch([workers[0]] * 4, inputs)
