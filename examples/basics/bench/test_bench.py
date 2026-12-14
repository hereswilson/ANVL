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
        self.assertEqual(self.save.call_args.args[1]["time_targets"], [])

    def test_run_target_is_per_kernel_and_keeps_missing_peers_visible(self):
        self.invoke("run", "--size", "small", "--kernels", "fib", "--repeat", "1",
                    "--toolchains", "missing,python", answers=["6765"])
        report = self.save.call_args.args[1]
        self.assertEqual(report["skipped_toolchains"], ["missing"])
        self.assertEqual(report["speedup_goal"], 10)
        self.assertEqual(report["time_targets"], [
            {"metric": "run_s", "kernel": "fib", "peer": "python", "peer_s": 0.1, "target_s": 0.01},
        ])

    def test_fastest_correct_peer_can_differ_by_workload_and_phase(self):
        config = json.loads((bench.HERE / "bench.json").read_text(encoding="utf-8"))
        rows = [
            dict(toolchain=name, ok=ok, clean_build_s=clean, rebuild_s=edited)
            for name, ok, clean, edited in [
                ("anvl-interp", True, 0.01, 0.01), ("anvl-native", True, 0.05, 0.04),
                ("go-dev", True, 2, 3), ("rust-dev", True, 4, 1),
                ("python", True, None, None), ("c-dev", False, 0.1, 0.1),
            ]
        ]
        goals = bench.time_targets("compile", rows, config)
        self.assertEqual([(g["metric"], g["peer"], g["target_s"]) for g in goals],
                         [("clean_build_s", "go-dev", 0.2), ("rebuild_s", "rust-dev", 0.1)])
        self.assertEqual(bench.time_targets("compile", rows[:2], config), [])
        runs = [
            dict(toolchain=name, ok=True, kernel=kernel, run_s=seconds)
            for name, kernel, seconds in [("go-dev", "fib", 5), ("rust-dev", "fib", 2),
                                          ("go-dev", "sieve", 1), ("rust-dev", "sieve", 4)]
        ]
        goals = bench.time_targets("run", runs, config)
        self.assertEqual([(g["kernel"], g["peer"], g["target_s"]) for g in goals],
                         [("fib", "rust-dev", 0.2), ("sieve", "go-dev", 0.1)])

    def test_native_rebuild_uses_new_output_and_checks_edited_answer(self):
        sources, outputs = [], []

        def measure(command, timeout):
            if "build" in command:
                sources.append(Path(command[2]))
                out = Path(command[command.index("-o") + 1])
                self.assertFalse(out.exists())
                out.write_text(sources[-1].read_text(encoding="utf-8"), encoding="utf-8")
                outputs.append(out)
                return 0, "", "", 0.2, None
            self.assertEqual(command, [str(outputs[-1])])
            self.assertTrue(outputs[-1].is_file())
            return 0, "30784" if len(outputs) == 1 else "52060", "", 0.05, None

        with patch.object(sys, "platform", "linux"), patch.object(bench.platform, "machine", return_value="x86_64"), \
             tempfile.TemporaryDirectory() as folder, patch.object(bench, "measure", side_effect=measure), \
             patch.object(bench, "save") as save, contextlib.redirect_stdout(io.StringIO()):
            options = SimpleNamespace(toolchains="anvl-native", functions=2, work=Path(folder),
                                      scaling_check=False, timeout=10)
            config = json.loads((bench.HERE / "bench.json").read_text(encoding="utf-8"))
            bench.command_compile(options, config, Path("anvl"))
            self.assertEqual(sources[0], sources[1])
            self.assertNotEqual(outputs[0], outputs[1])
            self.assertEqual(save.call_args.args[1]["time_targets"], [])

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
