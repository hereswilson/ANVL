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
    def test_timeout_stops_worker_holding_the_output_pipe(self):
        with tempfile.TemporaryDirectory() as folder:
            marker = Path(folder) / "worker"
            worker = ("import sys, time, pathlib; p = pathlib.Path(sys.argv[1]); "
                      "p.write_text('started'); time.sleep(3); p.write_text('finished')")
            launcher = "import subprocess, sys; subprocess.run([sys.executable, '-c', *sys.argv[1:]])"
            code, _, error, _, _ = bench.measure(
                [sys.executable, "-c", launcher, worker, str(marker)], 1)
            self.assertEqual(code, -9)
            self.assertIn("timed out", error)
            self.assertEqual(marker.read_text(), "started")

    def invoke(self, *args, answers=(), seconds=None):
        # Exercise the real selection, generator, answer checks and reporting
        # without invoking a compiler or depending on the installed toolchains.
        seconds = seconds or [0.1] * len(answers)
        responses = [(0, answer + "\n", "", elapsed, None)
                     for answer, elapsed in zip(answers, seconds, strict=True)]
        self.output = io.StringIO()
        with tempfile.TemporaryDirectory() as folder, \
             patch.object(sys, "argv", ["bench.py", "--work", folder, *args]), \
             patch.object(bench, "measure", side_effect=responses) as measure, \
             patch.object(bench, "save") as save, contextlib.redirect_stdout(self.output):
            self.measure = measure
            self.save = save
            bench.main()

    def test_native_build_flags_and_runtime_inputs(self):
        with patch.object(bench.shutil, "which", return_value="compiler"):
            self.invoke("--anvl", "cli", "run", "--size", "small", "--kernels", "particles",
                        "--repeat", "1", "--toolchains", "anvl-interp,anvl-dev,anvl-release,go-release,c-release,python,anvl-compact",
                        answers=["", "142782"] * 5 + ["142782", "", "142782"])
        commands = [call.args[0] for call in self.measure.call_args_list]
        self.assertEqual(commands[1], ["cli", "run", commands[0][2], "10", "100"])
        for index, flags in [(2, ["--native", "--native-opt", "none"]),
                             (4, ["--native", "--llvm", "--native-opt", "speed"]),
                             (11, ["--native", "--llvm", "--release", "--native-opt", "speed"])]:
            build = commands[index]
            self.assertEqual(build[:2], ["cli", "build"])
            self.assertEqual(build[3:-1], [*flags, "-o"])
            self.assertEqual(commands[index + 1], [build[-1], "10", "100"])
        self.assertEqual(commands[7], [commands[6][-2], "10", "100"])
        self.assertEqual(commands[9], [commands[8][-2]])
        self.assertEqual(len(commands[10]), 2)

    def test_native_rebuild_keeps_source_path_and_uses_new_executable(self):
        self.invoke("--anvl", "cli", "compile", "--functions", "2", "--toolchains", "anvl-release",
                    answers=["", "30784", "", "52060"])
        clean, run, rebuild, rerun = [call.args[0] for call in self.measure.call_args_list]
        self.assertEqual(clean[:-1], rebuild[:-1])
        self.assertNotEqual(clean[-1], rebuild[-1])
        self.assertEqual(run, [clean[-1]])
        self.assertEqual(rerun, [rebuild[-1]])

    def test_warmups_are_checked_but_excluded_from_the_samples(self):
        args = ("--anvl", "cli", "run", "--size", "small", "--kernels", "fib",
                "--warmup", "1", "--repeat", "2", "--toolchains", "anvl-release")
        self.invoke(*args, answers=["", "6765", "6765", "6765"], seconds=[5, 19, 3, 1])
        row = self.save.call_args.args[1]["results"][0]
        self.assertEqual(row["args"], ["20"])
        self.assertEqual(row["samples_s"], [3, 1])
        self.assertEqual(row["run_s"], 2)
        with self.assertRaisesRegex(SystemExit, "benchmark failed"):
            self.invoke(*args, answers=["", "6766", "6765", "6765"])
        self.assertIn("wrong answer", self.save.call_args.args[1]["results"][0]["detail"])
        with self.assertRaisesRegex(SystemExit, "--warmup"):
            self.invoke("run", "--warmup", "-1")

    def test_incomplete_toolchain_or_baseline_has_no_geometric_mean(self):
        for baseline in ("python", "anvl-interp"):
            with self.subTest(baseline=baseline), self.assertRaisesRegex(SystemExit, "benchmark failed"):
                self.invoke("--anvl", "cli", "run", "--size", "small", "--kernels", "fib,sieve",
                            "--toolchains", "python,anvl-interp", "--baseline", baseline, "--repeat", "1",
                            answers=["6765", "", "6765", "168", "", "167"])
            report = self.output.getvalue()
            self.assertIn("incomplete", report)
            self.assertNotIn("over 1 kernel", report)
            self.assertEqual(report.count("over 2 kernel"), 1 if baseline == "python" else 0)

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
                                      scaling_check=False, require_all=True, timeout=10)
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

    def test_require_all_rejects_partial_selections_before_running(self):
        for args in [("run", "--toolchains", "python,missing"),
                     ("compile", "--toolchains", "python,missing"),
                     ("run", "--toolchains", "python", "--kernels", "fib,missing")]:
            with self.subTest(args=args), self.assertRaisesRegex(SystemExit, "missing"):
                self.invoke("--require-all", *args)
            self.measure.assert_not_called()

    def test_duplicate_tools_cannot_supply_extra_samples(self):
        with self.assertRaisesRegex(SystemExit, "duplicate"):
            self.invoke("run", "--toolchains", "python,python")
        self.measure.assert_not_called()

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
