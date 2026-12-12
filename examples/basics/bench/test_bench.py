import contextlib
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

import bench
import reference


class BenchmarkTests(unittest.TestCase):
    def invoke(self, *args, answers=()):
        # Exercise the real selection, generator, answer checks and reporting
        # without invoking a compiler or depending on the installed toolchains.
        responses = [(0, answer + "\n", "", 0.1, None) for answer in answers]
        with tempfile.TemporaryDirectory() as folder, \
             patch.object(sys, "argv", ["bench.py", "--work", folder, *args]), \
             patch.object(bench, "measure", side_effect=responses), \
             patch.object(bench, "save") as save, contextlib.redirect_stdout(io.StringIO()):
            self.save = save
            bench.main()

    def test_one_bad_repeat_fails_and_preserves_the_wrong_answer(self):
        args = ("run", "--size", "small", "--kernels", "fib", "--repeat", "2",
                "--toolchains", "missing,python")
        self.invoke(*args, answers=["6765", "6765"])
        self.assertEqual([row["toolchain"] for row in self.save.call_args.args[1]["results"]], ["python"])
        with self.assertRaisesRegex(SystemExit, "benchmark failed"):
            self.invoke(*args, answers=["6765", "6766"])
        self.assertIn("wrong answer: got '6766', expected '6765'", self.save.call_args.args[1]["results"][0]["detail"])

    def test_stale_rebuild_fails(self):
        args = ("compile", "--functions", "2", "--toolchains", "python")
        # f0 contributes 0. f1 gives 1 + m + m^2 + m^3 for m = 31 then 37.
        self.invoke(*args, answers=["30784", "52060"])
        with self.assertRaisesRegex(SystemExit, "benchmark failed"):
            self.invoke(*args, answers=["30784", "30784"])
        self.assertIn("wrong answer: got '30784', expected '52060'", self.save.call_args.args[1]["results"][0]["detail"])

    def test_rebuild_can_reduce_the_sum_after_modular_reduction(self):
        # 30784 * sum(0..39) - 7 * 1000003. The edit replaces 615680 by 41197.
        self.invoke("compile", "--functions", "40", "--toolchains", "python", answers=["17011499", "16437016"])

    def test_empty_selections_are_not_success(self):
        for args in [("run", "--kernels", "missing", "--toolchains", "python"),
                     ("run", "--toolchains", "missing"), ("compile", "--toolchains", "missing")]:
            with self.subTest(args=args), self.assertRaisesRegex(SystemExit, "no benchmarks ran"):
                self.invoke(*args)

    def test_reject_unobservable_edits_and_empty_samples(self):
        for count in ["-1", "0", "1"]:
            with self.subTest(count=count), self.assertRaisesRegex(SystemExit, "--functions"):
                self.invoke("compile", "--functions", count, "--toolchains", "python", answers=["0", "0"])
        for args in [("run",), ("compile", "--scaling-check")]:
            with self.subTest(args=args), self.assertRaisesRegex(SystemExit, "--repeat"):
                self.invoke(*args, "--repeat", "0", "--toolchains", "python")

    def test_particle_reference_matches_recorded_answers(self):
        config = json.loads((bench.HERE / "bench.json").read_text(encoding="utf-8"))
        kernel = next(k for k in config["kernels"] if k["name"] == "particles")
        for size in ("small", "medium", "full"):
            with self.subTest(size=size):
                self.assertEqual(str(reference.particles(**kernel["sizes"][size])), kernel["expected"][size])


class ScalingCheckTests(unittest.TestCase):
    def test_component_wall_time_is_reported_without_a_gate_and_build_failures_fail(self):
        with tempfile.TemporaryDirectory() as folder:
            options = SimpleNamespace(work=Path(folder), repeat=3, timeout=1)
            for large in [10.5, 10.51, 20.0]:
                def measure(command, timeout):
                    seconds = 1.0 if command[-1].endswith("functions-1000.anvl") else large
                    return 0, "checked: main\n", "", seconds, 1024
                with patch.object(bench, "measure", side_effect=measure), \
                     patch.object(bench, "generate", return_value="module main; fn main() {}"), \
                     patch.object(bench, "save") as save:
                    bench.command_scaling(options, Path("anvl"))
                    self.assertIsNone(save.call_args.args[1]["wall_time_gate"])
                    self.assertEqual(save.call_args.args[1]["component_instruction_maximum_ratio"], 10.5)
                    self.assertEqual(save.call_args.args[1]["ratio"], large)
            with patch.object(bench, "measure", return_value=(1, "", "compile failed", 1.0, None)), \
                 patch.object(bench, "generate", return_value="module main; fn main() {}"):
                with self.assertRaisesRegex(SystemExit, "compile failed"):
                    bench.command_scaling(options, Path("anvl"))
