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

    @contextlib.contextmanager
    def rattle_module(self):
        with tempfile.TemporaryDirectory() as folder, patch.dict(bench.os.environ, RATTLE_ROOT=folder), \
             patch.object(sys, "platform", "linux"), patch.object(bench.platform, "machine", return_value="x86_64"), \
             patch.object(bench.shutil, "which", side_effect=lambda name: "bazel" if name == "bazel" else None):
            root = Path(folder)
            for name in ("MODULE.bazel", "bazel/rules.bzl", "build/rattle"):
                path = root / name
                path.parent.mkdir(exist_ok=True)
                path.touch(mode=0o755)
            yield root

    def test_rattle_missing_tools_skip_or_fail_before_timing(self):
        args = ("run", "--kernels", "fib", "--size", "small", "--repeat", "1",
                "--toolchains", "python,rattle-proved")
        with self.rattle_module() as root:
            with self.assertRaisesRegex(SystemExit, "outside RATTLE_ROOT"):
                self.invoke("--work", str(root), *args)
            self.measure.assert_not_called()
            with patch.object(bench.shutil, "which", return_value=None):
                self.invoke(*args, answers=["6765"])
                self.assertIn("bazel", self.output.getvalue())
                self.assertEqual(self.save.call_args.args[1]["skipped_toolchains"], ["rattle-proved"])
            with patch.dict(bench.os.environ, RATTLE_ROOT=str(root / "missing")), \
                 self.assertRaisesRegex(SystemExit, "missing toolchains: rattle-proved"):
                self.invoke("--require-all", *args)
            self.measure.assert_not_called()

    def test_rattle_proved_reuses_rust_sources_and_checks_each_build(self):
        with self.rattle_module() as root, tempfile.TemporaryDirectory() as work:
            args = ("--work", work, "--require-all")
            run = (*args, "run", "--kernels", "fib", "--size", "small", "--repeat", "1",
                   "--toolchains", "rattle-proved")
            self.invoke(*run, answers=["", "6765"])
            build, launch = self.measure.call_args_list
            directory = build.kwargs["cwd"]
            self.assertEqual(directory, Path(work) / "rattle-proved")
            self.assertEqual((directory / ".bazelversion").read_text().strip(), "9.3.1")
            self.assertEqual(build.args[0][0], "bazel")
            self.assertIn("--nofetch", build.args[0])
            label = build.args[0][-1]
            self.assertRegex(label, r"^//[\w-]+:program$")
            package = label[2:-len(":program")]
            self.assertEqual(launch.args[0], [str(directory / "bazel-bin" / package / "program")])
            rule = (directory / package / "BUILD.bazel").read_text()
            self.assertIn("proved = True", rule)
            self.assertIn("fallback = False", rule)
            self.assertIn("@rattle//library/std", rule)
            self.assertIn(json.dumps(str(root.resolve())), (directory / "MODULE.bazel").read_text())
            source = (directory / package / "src/main.rs").read_text().split("\n", 1)[1]
            template = (bench.HERE / "kernels/fib/fib.rs").read_text()
            self.assertEqual(source, template.replace("{{N}}", "20"))
            self.assertEqual(self.save.call_args.args[1]["time_targets"], [])
            self.invoke(*run, answers=["", "6765"])
            retry, _ = self.measure.call_args_list
            self.assertEqual(retry.kwargs["cwd"], directory)
            self.assertNotEqual(retry.args[0][-1], label)
            pair = (*args, "compile", "--functions", "2", "--toolchains", "rattle-proved")
            with patch.object(bench, "build_and_check", wraps=bench.build_and_check) as compile_one:
                self.invoke(*pair, answers=["", "30784", "", "52060"])
            first, clean_run, second, edit_run = self.measure.call_args_list
            self.assertEqual(first.kwargs["cwd"], directory)
            self.assertEqual(first.kwargs["cwd"], second.kwargs["cwd"])
            self.assertEqual(first.args[0], second.args[0])
            self.assertEqual(self.save.call_args.args[1]["time_targets"], [])
            clean, edit = compile_one.call_args_list
            self.assertEqual(clean.args[3], edit.args[3])
            self.assertEqual(clean.args[3].parent, directory)
            self.assertEqual(first.args[0][-1], f"//{clean.args[3].name}:program")
            self.assertEqual(clean_run.args[0], [str(directory / "bazel-bin" / clean.args[3].name / "program")])
            self.assertEqual(edit_run.args[0], clean_run.args[0])
            self.assertIn("acc * 31 + 1", clean.args[2])
            self.assertEqual(edit.args[2], clean.args[2].replace("acc * 31 + 1", "acc * 37 + 1"))
            with self.assertRaisesRegex(SystemExit, "benchmark failed"):
                self.invoke(*pair, answers=["", "30784", "", "30784"])
            self.assertIn("expected '52060'", self.save.call_args.args[1]["results"][0]["detail"])
            self.assertEqual(self.measure.call_args_list[0].kwargs["cwd"], directory)
            self.assertNotEqual(self.measure.call_args_list[0].args[0][-1], first.args[0][-1])
            with self.rattle_module(), self.assertRaisesRegex(SystemExit, "different --work"):
                self.invoke(*run)
            self.measure.assert_not_called()
            self.assertIn(json.dumps(str(root.resolve())), (directory / "MODULE.bazel").read_text())

    def test_rattle_refuses_existing_unrelated_workspace(self):
        with self.rattle_module(), tempfile.TemporaryDirectory() as work:
            directory = Path(work) / "rattle-proved"
            directory.mkdir()
            module = directory / "MODULE.bazel"
            module.write_text('module(name = "other")')
            with self.assertRaisesRegex(SystemExit, "different --work"):
                self.invoke("--work", work, "compile", "--functions", "2", "--toolchains", "rattle-proved")
            self.measure.assert_not_called()
            self.assertEqual(module.read_text(), 'module(name = "other")')
            self.assertEqual(list(directory.iterdir()), [module])

    def test_rattle_failed_proof_does_not_launch_stale_program(self):
        def failed(command, timeout, *, cwd):
            out = cwd / "bazel-bin" / command[-1][2:-len(":program")]
            out.mkdir(parents=True)
            (out / "program").write_text("stale")
            return 1, "", "proof failed", 1, None

        with self.rattle_module(), tempfile.TemporaryDirectory() as work, \
             patch.object(bench, "measure", side_effect=failed) as measure, patch.object(bench, "save") as save, \
             patch.object(sys, "argv", ["bench.py", "--work", work, "run", "--kernels", "fib",
                                        "--toolchains", "rattle-proved"]), contextlib.redirect_stdout(io.StringIO()), \
             self.assertRaisesRegex(SystemExit, "benchmark failed"):
            bench.main()
        measure.assert_called_once()
        self.assertEqual(save.call_args.args[1]["results"][0]["detail"], "build failed: proof failed")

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

        def measure(command, timeout, *, cwd=None):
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

    def test_compile_medians_use_verified_pairs_and_exclude_clean_execution(self):
        with patch.object(bench.shutil, "which", return_value="compiler"):
            self.invoke("compile", "--functions", "2", "--repeat", "3", "--toolchains", "go-dev",
                        answers=["", "30784", "", "52060"] * 3,
                        seconds=[4, 77, 1, 9, 8, 88, 5, 2, 2, 99, 9, 1])
        report = self.save.call_args.args[1]
        row, = report["results"]
        phases = ("clean_build_s", "rebuild_s", "post_edit_run_s", "edit_to_result_s")
        self.assertEqual(self.measure.call_count, 12)
        self.assertEqual(report["repeat"], 3)
        self.assertEqual([[sample[k] for k in phases] for sample in row["samples"]],
                         [[4, 1, 9, 10], [8, 5, 2, 7], [2, 9, 1, 10]])
        # median(10, 7, 10) = 10, while median(rebuild) + median(run) = 7.
        self.assertEqual([row[k] for k in phases], [4, 5, 2, 10])
        self.assertEqual([(t["metric"], t["peer_s"]) for t in report["time_targets"]],
                         [("clean_build_s", 4), ("rebuild_s", 5)])
        self.assertIn("edit to result", self.output.getvalue())
        self.assertIn("median", self.output.getvalue())

    def test_compile_rotates_and_keeps_pair_paths_and_stamps_isolated(self):
        with tempfile.TemporaryDirectory() as folder, patch.object(bench.shutil, "which", return_value="compiler"), \
             patch.object(bench, "build_and_check", wraps=bench.build_and_check) as build:
            marker = Path(folder) / "go-dev/compile-2/keep"
            marker.parent.mkdir(parents=True)
            marker.write_text("prior work")
            self.invoke("--work", folder, "--anvl", "cli", "compile", "--functions", "2", "--repeat", "3",
                        "--toolchains", "go-dev,rust-dev,anvl-dev", answers=["", "30784", "", "52060"] * 9)
            self.assertTrue(marker.is_file())
            calls = [call.args for call in build.call_args_list]
            self.assertEqual([args[0]["language"] for args in calls[::2]],
                             ["go", "rs", "anvl", "rs", "anvl", "go", "anvl", "go", "rs"])
            for clean, edit in zip(calls[::2], calls[1::2]):
                self.assertTrue(clean[3].is_relative_to(folder))
                self.assertEqual(clean[3], edit[3])
                self.assertEqual(sum(a != b for a, b in zip(clean[2].splitlines(), edit[2].splitlines(), strict=True)), 1)
                self.assertEqual(clean[2].splitlines()[0], edit[2].splitlines()[0])
            self.assertEqual(len({args[3] for args in calls}), 9)
            for lang in ("go", "rs", "anvl"):
                self.assertEqual(len({a[2].splitlines()[0] for a in calls if a[0]["language"] == lang}), 3)

    def test_later_stale_compile_pair_disqualifies_peer_and_keeps_next_trial(self):
        answers = ["", "30784", "", "52060"] * 3
        answers[7] = "30784"
        with patch.object(bench.shutil, "which", return_value="compiler"), \
             self.assertRaisesRegex(SystemExit, "benchmark failed"):
            self.invoke("compile", "--functions", "2", "--repeat", "3", "--toolchains", "rust-dev",
                        answers=answers)
        report = self.save.call_args.args[1]
        row, = report["results"]
        self.assertEqual([s["ok"] for s in row["samples"]], [True, False, True])
        self.assertIn("wrong answer: got '30784', expected '52060'", row["samples"][1]["detail"])
        self.assertIn("wrong answer", row["detail"])
        self.assertIsNone(row["samples"][1]["edit_to_result_s"])
        self.assertFalse(row["ok"])
        self.assertIsNone(row["clean_build_s"])
        self.assertIsNone(row["edit_to_result_s"])
        self.assertEqual(report["time_targets"], [])

    def test_failed_clean_build_skips_edit_but_not_next_pair(self):
        replies = [(1, "", "compiler error", 7, None), (0, "", "", 2, None),
                   (0, "30784", "", 3, None), (0, "", "", 4, None), (0, "52060", "", 5, None)]
        with tempfile.TemporaryDirectory() as folder, patch.object(bench, "measure", side_effect=replies), \
             patch.object(bench, "save") as save, contextlib.redirect_stdout(io.StringIO()), \
             self.assertRaisesRegex(SystemExit, "benchmark failed"):
            options = SimpleNamespace(toolchains="anvl-dev", functions=2, work=Path(folder), repeat=2,
                                      scaling_check=False, require_all=True, timeout=10)
            config = json.loads((bench.HERE / "bench.json").read_text(encoding="utf-8"))
            bench.command_compile(options, config, Path("anvl"))
        failed, good = save.call_args.args[1]["results"][0]["samples"]
        self.assertIn("build failed: compiler error", failed["detail"])
        self.assertEqual(failed["clean_build_s"], 7)
        self.assertIsNone(failed["rebuild_s"])
        self.assertEqual(good["edit_to_result_s"], 9)

    def test_compile_non_executables_have_no_build_or_edit_totals(self):
        self.invoke("--anvl", "cli", "compile", "--functions", "2", "--toolchains", "python,anvl-interp",
                    answers=["30784", "52060", "", "30784", "", "52060"], seconds=[1, 2, 3, 4, 5, 6])
        report = self.save.call_args.args[1]
        self.assertEqual(report["repeat"], 1)
        self.assertEqual(self.measure.call_count, 6)
        python, interp = report["results"]
        for row in (python, interp):
            sample, = row["samples"]
            self.assertTrue(sample["ok"])
            for key in ("clean_build_s", "rebuild_s", "post_edit_run_s", "edit_to_result_s"):
                self.assertIsNone(row[key])
                self.assertIsNone(sample[key])
        self.assertEqual((interp["clean_check_s"], interp["recheck_s"]), (3, 5))
        self.assertEqual(report["time_targets"], [])

    def test_repeat_defaults_and_compile_zero(self):
        with self.assertRaisesRegex(SystemExit, "--repeat"):
            self.invoke("compile", "--repeat", "0", "--toolchains", "python")
        self.invoke("run", "--size", "small", "--kernels", "fib", "--toolchains", "python", answers=["6765"] * 5)
        self.assertEqual(self.measure.call_count, 5)
        with patch.object(bench, "generate", return_value="module main; fn main() {}"):
            self.invoke("--anvl", "cli", "compile", "--scaling-check", answers=["checked: main"] * 12)
        self.assertEqual(self.measure.call_count, 12)  # Two warm-ups plus five interleaved pairs.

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
