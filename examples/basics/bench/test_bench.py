import contextlib
import hashlib
import io
import json
import re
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

    def test_windows_timeout_refuses_unrelated_or_reused_child(self):
        from unittest.mock import Mock

        for fault in ("unrelated", "reused"):
            with self.subTest(fault=fault):
                process = Mock(pid=801)
                process.poll.return_value = None
                ps, api = Mock(), Mock()
                root = ps.Process.return_value
                child = Mock(pid=802)
                root.children.return_value = [child]
                child.parent.return_value = Mock() if fault == "unrelated" else root
                child.is_running.return_value = fault != "reused"
                api.OpenProcess.return_value = 91
                with patch.dict(sys.modules, psutil=ps, _winapi=api):
                    self.assertIs(bench._stop_windows_descendants(process), False)
                child.parent.assert_called_once_with()
                api.TerminateProcess.assert_not_called()
                if fault == "unrelated":
                    api.OpenProcess.assert_not_called()
                else:
                    api.OpenProcess.assert_called_once_with(1, False, 802)
                    child.is_running.assert_called_once_with()
                    api.CloseHandle.assert_called_once_with(91)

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

    def test_blood_requires_explicit_compiler_and_run_mode(self):
        run = ("run", "--kernels", "fib", "--size", "small", "--repeat", "1",
               "--toolchains", "python,blood-release")
        with patch.object(sys, "platform", "linux"), patch.object(bench.platform, "machine", return_value="x86_64"):
            self.invoke(*run, answers=["6765"])
            self.assertIn("--blood", self.output.getvalue())
            self.assertEqual(self.save.call_args.args[1]["skipped_toolchains"], ["blood-release"])
            with self.assertRaisesRegex(SystemExit, "missing toolchains: blood-release"):
                self.invoke("--require-all", "--blood", "missing", *run)
            self.measure.assert_not_called()
            with self.assertRaisesRegex(SystemExit, "run only"):
                self.invoke("compile", "--toolchains", "blood-release")
            self.measure.assert_not_called()

    def blood_run(self, size, kernel, answers, *, emit=True):
        compiler = Path(sys.executable).resolve()  # Mocked, never invoked.
        version = "blood 0.0.19 (#5e13f0cd, store vintage #c0ae8ad1)"
        replies = iter(answers)
        self.launches = []

        def observe(command, timeout, *, cwd=None, env=None):
            if command[0] != str(compiler):
                self.launches.append(command[1:])
                return 0, next(replies), "", 0.1, None
            self.assertEqual((env["BLOOD_TOOLCHAIN"], env["BLOOD_OFFLINE"]), ("local", "1"))
            if command[1:] == ["--version"]:
                return 0, version + "\n", "", 0.1, None
            self.assertEqual(command[1:-1], ["build", "--release", kernel + ".main", "-o"])
            self.assertEqual(Path(command[-1]).parent, Path(cwd))
            self.assertFalse(Path(command[-1]).exists())
            self.assertIn('caps: [.Env, .Stdio]', (Path(cwd) / "package.blood").read_text())
            source = (Path(cwd) / "main.blood").read_text(encoding="utf-8")
            self.assertRegex(source, rf"^// build \d+\nnamespace {kernel}\n")
            if emit:
                Path(command[-1]).write_bytes(b"fresh")
            return 0, "", "", 0.1, None

        with tempfile.TemporaryDirectory() as folder, \
             patch.object(sys, "platform", "linux"), patch.object(bench.platform, "machine", return_value="x86_64"), \
             patch.object(bench, "measure", side_effect=observe), patch.object(bench, "save") as save, \
             patch.object(sys, "argv", ["bench.py", "--work", folder, "--blood", str(compiler), "--require-all",
                                        "run", "--size", size, "--kernels", kernel, "--repeat", "1",
                                        "--warmup", "1", "--toolchains", "blood-release"]), \
             contextlib.redirect_stdout(io.StringIO()):
            self.save = save
            bench.main()
        report = save.call_args.args[1]
        self.assertEqual((report["progress"], report["time_targets"]), ({}, []))
        row, = report["results"]
        self.assertEqual(row["execution_class"], "ordinary-external-native")
        self.assertEqual(row["compiler"]["sha256"], hashlib.sha256(compiler.read_bytes()).hexdigest())
        self.assertEqual(row["compiler"]["version"], version)
        self.assertEqual(row["build_command"][1:4], ["build", "--release", kernel + ".main"])
        self.assertEqual(row["samples_s"], [0.1])

    def test_blood_release_uses_runtime_inputs(self):
        for size, kernel, args, answer in [
            ("small", "fib", ["20"], "6765"), ("medium", "sieve", ["1000000"], "78498"),
            ("full", "collatz", ["1000000"], "837799"), ("full", "matmul", ["600"], "4329635588"),
            ("full", "heapsort", ["2000000"], "1075380295998932447"),
            ("full", "particles", ["10000", "10000"], "199404978"),
        ]:
            with self.subTest(kernel=kernel):
                self.blood_run(size, kernel, [answer + "\n"] * 2)
                self.assertEqual(self.launches, [args, args])

    def test_blood_missing_output_and_wrong_repeat_fail(self):
        with self.assertRaisesRegex(SystemExit, "benchmark failed"):
            self.blood_run("small", "fib", [], emit=False)
        self.assertEqual(self.launches, [])
        self.assertIn("missing executable", self.save.call_args.args[1]["results"][0]["detail"])
        with self.assertRaisesRegex(SystemExit, "benchmark failed"):
            self.blood_run("small", "fib", ["6765\n", "6766\n"])
        row, = self.save.call_args.args[1]["results"]
        self.assertIn("wrong answer: got '6766', expected '6765'", row["detail"])
        self.assertFalse(row["ok"])
        self.assertIsNone(row["run_s"])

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

    def test_run_compares_only_same_execution_class(self):
        names = "rust-release,go-release,anvl-release,anvl-compact,python,anvl-interp"
        classes = ["ordinary-external-native"] * 2 + ["isolated-anvl-native"] * 2 + ["interpreter"] * 2
        for baseline, peer in [("rust-release", "go-release"), ("anvl-release", "anvl-compact"),
                               ("python", "anvl-interp")]:
            with self.subTest(baseline=baseline), patch.object(bench.shutil, "which", return_value="compiler"):
                self.invoke("--anvl", "cli", "run", "--size", "small", "--kernels", "fib", "--repeat", "1",
                            "--toolchains", names, "--baseline", baseline,
                            answers=["", "6765"] * 4 + ["6765", "", "6765"],
                            seconds=[1, 2, 1, 4, 1, 3, 1, 6, 5, 1, 10])
                console = self.output.getvalue()
                self.assertEqual(console.count("over 1 kernel(s)"), 2)
                self.assertRegex(console, rf"{peer}\s+2\.00x  over 1 kernel")
                self.assertEqual(console.count("different execution classes"), 4)
                self.assertIn("launch-through-exit", console)
                self.assertIn("planning only", console)
                for label in set(classes):
                    self.assertIn(label, console)
                report = self.save.call_args.args[1]
                self.assertEqual(report["timing_scope"], "launch-through-exit")
                self.assertEqual(report["time_targets_scope"], "planning only")
                self.assertEqual([r["execution_class"] for r in report["results"]], classes)
                self.assertEqual([r["samples_s"] for r in report["results"]], [[2], [4], [3], [6], [5], [10]])
                self.assertEqual(set(report["baseline_exclusions"]), set(names.split(",")) - {baseline, peer})

    def test_checked_rust_full_goal_survives_generic_ratio_exclusion(self):
        answers = ("102334155", "3001134", "837799", "4329635588", "1075380295998932447", "199404978")
        with patch.object(bench.shutil, "which", return_value="rustc"):
            self.invoke("--anvl", "cli", "run", "--repeat", "1", "--baseline", "rust-release-checked",
                        "--toolchains", "anvl-compact,rust-release-checked",
                        answers=[s for answer in answers for s in ("", answer, "", answer)],
                        seconds=[1, 3, 1, 2] * 6)
        goal = self.save.call_args.args[1]["progress"]["anvl-compact"]
        self.assertEqual(self.output.getvalue().count("over 6 kernel(s)"), 1)
        self.assertIn("end-to-end deployment only, unmatched isolation", self.output.getvalue())
        self.assertEqual(goal["scope"], "end-to-end deployment only")
        self.assertIs(goal["isolation_matched"], False)
        self.assertEqual(list(goal["ratios"].values()), [1.5] * 6)
        self.assertEqual(goal["status"], "above")

    def test_blood_ratios_require_explicit_baseline_and_complete_same_class(self):
        names = "rust-release-checked,go-release,blood-release,anvl-release,rust-release"

        def compare(*baseline, failed=False):
            # Blood is fastest on both kernels, but must never set planning budgets.
            rows = [dict(ok=t is not None, run_s=t, build_s=1, peak_mb=None, binary_kb=None,
                         detail="wrong answer" if t is None else "")
                    for t in (2, 4, 1, 3, 5, 2, 4, None if failed else 1, 3, 5)]
            with patch.object(sys, "platform", "linux"), patch.object(bench.platform, "machine", return_value="x86_64"), \
                 patch.object(bench.shutil, "which", return_value="compiler"), \
                 patch.object(bench, "build_and_check", side_effect=rows):
                self.invoke("--anvl", "cli", "--blood", sys.executable, "--require-all",
                            "run", "--size", "small", "--kernels", "fib,sieve", "--repeat", "1",
                            "--toolchains", names, *baseline, answers=["blood 0.0.19"])

        for baseline, peer, ratio in (("rust-release-checked", "blood-release", "0.50"),
                                      ("blood-release", "go-release", "4.00")):
            with self.subTest(baseline=baseline):
                compare("--baseline", baseline)
                self.assertRegex(self.output.getvalue(), rf"{peer}\s+{re.escape(ratio)}x  over 2 kernel")
                report = self.save.call_args.args[1]
                self.assertEqual(report["baseline_exclusions"], {"anvl-release": "different execution classes"})
                self.assertEqual([t["peer"] for t in report["time_targets"]], ["rust-release-checked"] * 2)
                with self.assertRaisesRegex(SystemExit, "benchmark failed"):
                    compare("--baseline", baseline, failed=True)
                self.assertRegex(self.output.getvalue(), rf"{peer}\s+incomplete \(1/2 comparable kernels\)")
                self.assertNotIn("over 1 kernel", self.output.getvalue())
        compare()
        self.assertIn("relative to rust-release ", self.output.getvalue())
        self.assertNotRegex(self.output.getvalue(), r"blood-release\s+\S+x  over")

    def test_rattle_has_no_generic_ratio_even_as_baseline(self):
        for baseline in ("python", "rattle-proved"):
            with self.subTest(baseline=baseline), self.rattle_module():
                self.invoke("run", "--size", "small", "--kernels", "fib", "--repeat", "1",
                            "--toolchains", "python,rattle-proved", "--baseline", baseline,
                            answers=["6765", "", "6765"])
                self.assertEqual(self.output.getvalue().count("over 1 kernel(s)"), int(baseline == "python"))
                self.assertEqual(self.save.call_args.args[1]["results"][1]["execution_class"], "rattle-excluded")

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

    def test_full_series_distinguishes_packages_and_checks_both_limits(self):
        answers, times = [], []
        for i, answer in enumerate(("102334155", "3001134", "837799", "4329635588",
                                    "1075380295998932447", "199404978")):
            answers.extend(["", answer] * 3)
            times.extend([1, 11, 1, 16 if i == 5 else 10, 1, 10])
        with patch.object(bench.shutil, "which", return_value="rustc"):
            self.invoke("--anvl", "cli", "run", "--repeat", "1", "--toolchains",
                        "anvl-release,anvl-compact,rust-release-checked", answers=answers, seconds=times)
        progress = self.save.call_args.args[1]["progress"]
        release, compact = progress["anvl-release"], progress["anvl-compact"]
        self.assertEqual(release["status"], "within")
        self.assertAlmostEqual(release["geomean"], 1.1)
        self.assertEqual(compact["status"], "above")
        self.assertAlmostEqual(compact["geomean"], 1.6 ** (1 / 6))
        self.assertEqual(compact["ratios"]["particles"], 1.6)
        self.assertEqual(compact["worst_kernel"], "particles")
        self.assertIn("worst particles 1.6", self.output.getvalue())

    def test_full_series_cannot_hide_the_worst_kernel_or_use_partial_samples(self):
        keys = ("fib", "sieve", "collatz", "matmul", "heapsort", "particles")
        rows = [dict(toolchain=tool, kernel=k, size="full", ok=True, samples_s=[10, 10], run_s=10)
                for tool in ("rust-release-checked", "anvl-release") for k in keys]
        rows[-1].update(samples_s=[15, 15], run_s=15)

        def score(data):
            return bench.run_progress(data, "anvl-release", "full", 2, "")

        self.assertEqual(score(rows)["status"], "within")  # 1.50 worst, 1.07 overall
        self.assertEqual(score([dict(r, run_s=12, samples_s=[12, 12]) if r["toolchain"] == "anvl-release"
                                else r for r in rows])["status"], "above")  # only mean misses
        for data, reason in [(rows[:-1], "particles"), (rows[:6], "anvl-release"),
                             (rows[6:], "rust-release-checked"), (rows + rows[-1:], "duplicate")]:
            with self.subTest(reason=reason):
                report = score(data)
                self.assertEqual(report["status"], "incomplete")
                self.assertIn(reason, report["reason"])
                self.assertNotIn("geomean", report)
        for selection in (keys[:-1], keys + ("fib",), keys + ("unknown",)):
            report = bench.run_progress(rows, "anvl-release", "full", 2, ",".join(selection))
            self.assertEqual(report["status"], "incomplete")
            self.assertIn("six kernels", report["reason"])
        for bad in [dict(ok=False), dict(size="small"), dict(samples_s=[15]), dict(run_s=1),
                    dict(samples_s=[0, 30]), dict(samples_s=[float("nan"), 15]),
                    dict(run_s=float("inf")), dict(run_s="15"), dict(samples_s=None)]:
            with self.subTest(bad=bad):
                self.assertEqual(score(rows[:-1] + [dict(rows[-1], **bad)])["status"], "incomplete")

    def test_skipped_checked_rust_and_wrong_answers_are_not_scores(self):
        args = ("--anvl", "cli", "run", "--repeat", "1", "--kernels", "fib",
                "--toolchains", "anvl-release,rust-release-checked")
        with patch.object(bench.shutil, "which", return_value=None):
            self.invoke(*args, answers=["", "102334155"])
        self.assertIn("missing rust-release-checked", self.save.call_args.args[1]["progress"]["anvl-release"]["reason"])
        self.assertIn("incomplete", self.output.getvalue())
        with patch.object(bench.shutil, "which", return_value="rustc"), self.assertRaises(SystemExit):
            self.invoke(*args, answers=["", "wrong", "", "102334155"])
        self.assertEqual(self.save.call_args.args[1]["progress"]["anvl-release"]["status"], "incomplete")

    def test_dev_targets_use_paired_median_and_do_not_gate(self):
        args = ("--anvl", "cli", "compile", "--functions", "1000", "--repeat", "3", "--toolchains", "anvl-dev")
        self.invoke(*args, answers=["", "496563360", "", "496201327"] * 3,
                    seconds=[1, 9, .1, .9, 1, 9, .3, .5, 1, 9, .9, .4])
        progress = self.save.call_args.args[1]["progress"]["anvl-dev"]
        self.assertEqual(progress["status"], "within")
        self.assertEqual(progress["edit_to_result_s"], 1.0)  # not .3 + .5
        row, = self.save.call_args.args[1]["results"]
        self.assertEqual(bench.edit_progress([row], 100, 3)["status"], "incomplete")
        self.assertEqual(bench.edit_progress([row], 1000, 4)["status"], "incomplete")
        row["samples"][0]["ok"] = False
        self.assertEqual(bench.edit_progress([row], 1000, 3)["status"], "incomplete")
        self.invoke("--anvl", "cli", "compile", "--toolchains", "anvl-dev",
                    answers=["", "496563360", "", "496201327"], seconds=[1, 9, .301, .2])
        self.assertEqual(self.save.call_args.args[1]["progress"]["anvl-dev"]["status"], "above")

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


class CompilerTests(unittest.TestCase):
    def test_explicit_compiler_required(self):
        with patch.object(sys, "argv", ["bench.py", "compiler"]), patch.object(bench, "measure") as measure:
            with self.assertRaisesRegex(SystemExit, "--anvl"):
                bench.main()
            measure.assert_not_called()

    def test_quickstart_accepts_crlf_and_rejects_same_width_source_change(self):
        lf = (bench.HERE.parents[1] / "quickstart.anvl").read_text(encoding="ascii").encode("ascii")
        self.assertEqual(bench.quickstart_input(lf.replace(b"\n", b"\r\n")), lf)
        with self.assertRaisesRegex(SystemExit, "quickstart input changed"):
            bench.quickstart_input(lf.replace(b"base", b"cost"))

    def test_verified_phases_and_no_partial_score(self):
        # Independent fixture for this ASCII example, using the specification's spellings.
        program = (bench.HERE.parents[1] / "quickstart.anvl").read_text(encoding="ascii")
        spec = json.loads((bench.HERE.parents[2] / "spec/lexical.json").read_text(encoding="utf-8"))
        kinds = {t["spelling"]: t["kind"] for t in spec["tokens"] if "spelling" in t}
        records = []
        for part in re.findall(r" +|\n|->|\w+|.", program):
            if part.isspace():
                label = "trivia line_break" if part == "\n" else "trivia horizontal_whitespace"
            else:
                label = "token " + kinds.get(part, "integer_literal" if part[0].isdigit() else "identifier")
            records.append(f"{label} {len(part)}\n")
        scan = "".join(records) + "token eof 0\n"
        plain = "token kw_let 3\ntrivia horizontal_whitespace 1\ntoken identifier 1\ntoken eof 0\n"
        edited = plain.replace("token eof", "token question 1\ntoken eof")
        cli = str(Path(__file__).resolve())  # Exists, never executed.
        for mode, fault in (("anvl-dev", ""), ("anvl-compact", ""), ("anvl-release", ""),
                            ("anvl-interp", ""), ("anvl-interp", "stale"), ("anvl-compact", "warning"),
                            ("anvl-interp", "reason"), ("anvl-interp", "lowered"),
                            ("anvl-interp", "width"), ("anvl-release", "keyword"),
                            ("anvl-dev", "missing"), ("anvl-dev", "recovery"), ("anvl-dev", "bom")):
            sources, builds, answers = [], [], iter([plain, scan, "error L1003 0 3\n", edited, plain])

            def measure(command, timeout):
                if command[:2] == [cli, "check"]:
                    self.assertIn("--std", command)
                    path = Path(command[2])
                    sources.append((path, path.read_bytes()))
                    if len(sources) == 3:
                        self.assertIn(b"let = 1_u32;", sources[-1][1])
                        line = sources[-1][1].split(b"let = 1_u32;")[0].count(b"\n") + 1
                        code = "T3001" if fault == "reason" else "P1101"
                        return 1, "", f"anvl: source admission failed: {path}:{line}:9: {code}: Expected a name or `_`, found `=`.\n", 9, None
                    return 0, "checked: main\n", "generic copies: vec_get: 0\n", 2, None
                if command[:2] == [cli, "build"]:
                    self.assertIn("--std", command)
                    self.assertIn("--native", command)
                    self.assertEqual("--llvm" in command, mode in ("anvl-release", "anvl-compact"))
                    self.assertEqual("--release" in command, mode == "anvl-compact")
                    exe = Path(command[command.index("-o") + 1])
                    self.assertFalse(exe.exists())
                    builds.append(exe)
                    if fault != "missing":
                        exe.write_bytes(b"fixture")
                    return 0, "", "", 3, None
                if mode != "anvl-interp":
                    self.assertEqual(Path(command[0]), builds[-1])
                else:
                    self.assertEqual(command[:2], [cli, "run"])
                    self.assertIn("--compare-lowered", command)
                answer = next(answers)
                malformed = answer.startswith("error")
                small = b"\xef\xbb\xbfx" if malformed else b"let x"
                self.assertEqual(Path(command[-1]).read_bytes(), program.encode("ascii") if answer == scan else small)
                if answer == scan and fault == "keyword":
                    answer = answer.replace("kw_true 4", "identifier 4")
                if answer == scan and fault == "width":
                    answer = answer.replace("whitespace 4", "whitespace 3", 1).replace("whitespace 1", "whitespace 2", 1)
                if (fault == "stale" and answer == edited) or (fault == "bom" and malformed):
                    answer = plain
                if fault == "recovery" and len(sources) == 4:
                    answer = edited
                err = "" if mode == "anvl-compact" else "generic copies: vec_get: 0\n"
                if mode == "anvl-interp" and fault != "lowered":
                    err += "lowered: matched\n"
                if fault == "warning":
                    err += "warning: unexpected fallback\n"
                return 0, answer, err, 7 if answer == scan else 5, None

            with self.subTest(mode=mode, fault=fault), tempfile.TemporaryDirectory() as work, \
                 patch.object(bench, "measure", side_effect=measure), patch.object(bench, "save") as save, \
                 patch.object(sys, "argv", ["bench.py", "--anvl", cli, "--work", work,
                                           "compiler", "--toolchain", mode, "--repeat", "1"]):
                if fault:
                    phase = {"reason": "invalid_check", "stale": "edit_run", "bom": "bom_run",
                             "keyword": "quickstart_run", "width": "quickstart_run",
                             "missing": "baseline: missing executable", "lowered": "baseline_run",
                             "warning": "baseline_run", "recovery": "recovery_run"}[fault]
                    with self.assertRaisesRegex(SystemExit, "compiler trial 1 " + phase):
                        bench.main()
                    save.assert_not_called()
                    continue
                bench.main()
                self.assertEqual(len(sources), 4)
                self.assertEqual(len({p for p, _ in sources}), 1)
                self.assertIn(b'text::concat(src, "?")', sources[1][1])
                self.assertNotEqual(sources[0], sources[1])
                self.assertEqual(sources[0], sources[3])
                self.assertEqual(len(set(builds)), 0 if mode == "anvl-interp" else 3)
                kind, report = save.call_args.args
                self.assertEqual(kind, "compiler")
                self.assertEqual(save.call_args.kwargs["folder"], Path(work) / "results")
                medians = report["medians_s"]
                self.assertEqual(report["quickstart_sha256"], hashlib.sha256(program.encode("ascii")).hexdigest())
                self.assertEqual(medians["quickstart_run"], 7)
                self.assertEqual(medians["edit_check"], 2)
                self.assertEqual(medians["edit_run"], 5)
                if mode != "anvl-interp":
                    self.assertEqual(medians["edit_build"], 3)
                else:
                    self.assertNotIn("edit_build", medians)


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
