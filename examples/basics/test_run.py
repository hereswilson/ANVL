import contextlib
import importlib.util
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("basics_run", Path(__file__).with_name("run.py"))
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)


class ExpectationTests(unittest.TestCase):
    def test_values_preserve_whitespace_and_require_one_cli_newline(self):
        for value in ("", " hello\t", "a\r\nb", "hello\n"):
            case = {"expect": {"kind": "value", "value": value}}
            with self.subTest(value=value):
                self.assertTrue(runner.check(case, value + "\n", "", 0))
                self.assertFalse(runner.check(case, value + "\n", "", 1))
        case = {"expect": {"kind": "value", "value": "hello"}}
        for stdout in ("hello", " hello\n", "hello \n", "hello\r\n", "hello\n\n"):
            with self.subTest(stdout=stdout):
                self.assertFalse(runner.check(case, stdout, "", 0))

    def test_provisional_only_reports_results_without_settled_success(self):
        case = {"file": "case.anvl", "args": [], "provisional": True,
                "expect": {"kind": "value", "value": "hello"}}
        with tempfile.TemporaryDirectory() as directory:
            (Path(directory) / "expected.json").write_text(json.dumps([case]), encoding="utf-8")
            output = io.StringIO()
            with patch.object(sys, "argv", ["run.py", __file__, "--dir", directory, "--compare-workers"]), \
                 patch.object(subprocess, "run", return_value=subprocess.CompletedProcess(
                     [], 0, b"hello\n", b"ssa: matched\n")), contextlib.redirect_stdout(output):
                status = runner.main()
            self.assertIn("PROV-PASS", output.getvalue())
            self.assertEqual(status, 2)
            self.assertIn("no settled cases", output.getvalue())
            self.assertNotIn("0 of 0 settled cases pass", output.getvalue())

    def test_ordinary_run_does_not_translate_crlf_into_the_cli_newline(self):
        case = {"file": "case.anvl", "args": [], "expect": {"kind": "value", "value": "hello"}}

        def run(command, **options):
            if options.get("text"):
                return subprocess.CompletedProcess(command, 0, "hello\n", "")
            return subprocess.CompletedProcess(command, 0, b"hello\r\n", b"")

        with tempfile.TemporaryDirectory() as directory:
            (Path(directory) / "expected.json").write_text(json.dumps([case]), encoding="utf-8")
            with patch.object(sys, "argv", ["run.py", __file__, "--dir", directory]), \
                 patch.object(subprocess, "run", side_effect=run), contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(runner.main(), 1)

    def test_rejection_must_match_the_diagnostic_code_and_requested_location(self):
        case = {"expect": {"kind": "reject", "value": "7:20: T3003"}}
        error = r"anvl: source admission failed: C:\work\T3003.anvl:7:20: T3003: conversion"
        self.assertTrue(runner.check(case, "", error, 1))
        self.assertFalse(runner.check(case, "", error.replace(":7:", ":17:"), 1))
        case["expect"]["value"] = "T3003"
        self.assertTrue(runner.check(case, "", error, 1))
        self.assertFalse(runner.check(case, "", error.replace(" T3003:", " P1102:"), 1))
        self.assertFalse(runner.check(case, "", error.replace(" T3003:", " T30030:"), 1))
        self.assertFalse(runner.check(case, "", error.replace(" T3003:", " P1102: see x:1:2: T3003:"), 1))
        self.assertFalse(runner.check(case, "", error, 101))
        self.assertFalse(runner.check(case, "42\n", error, 1))

    def test_provisional_rejection_text_comes_from_the_message(self):
        case = {"expect": {"kind": "reject", "value": "cycle"}, "provisional": True}
        error = "anvl: source admission failed: cycle.anvl:3:6: T3001: type mismatch"
        self.assertFalse(runner.check(case, "", error, 1))
        self.assertTrue(runner.check(case, "", error.replace("type mismatch", "alias cycle"), 1))
        case["expect"]["value"] = "O400"
        self.assertTrue(runner.check(case, "", error.replace("T3001", "O4005"), 1))
        self.assertFalse(runner.check(case, "", error + " (O4005)", 1))

    def test_panic_must_be_an_anvl_outcome(self):
        case = {"expect": {"kind": "panic", "value": "Overflow"}}
        error = "lowered: matched\nanvl: program panicked: Overflow in foo\n"
        self.assertTrue(runner.check(case, "", error, 1))
        self.assertFalse(runner.check(case, "", error.replace("Overflow", "OverflowOther"), 1))
        self.assertFalse(runner.check(case, "", "thread 'main' panicked: Overflow", 101))
        self.assertFalse(runner.check(case, "42\n", error, 1))

    def test_self_hosted_counts_the_programs_that_anvl_built(self):
        answers = {
            "built.anvl": (0, b"7\n", b"self-hosted: built by the compiler written in ANVL\n"),
            "other.anvl": (0, b"7\n", b"self-hosted: the compiler written in ANVL cannot build this program yet\n"),
            "wrong.anvl": (1, b"", b"anvl: source admission failed: wrong.anvl:1:1: T3001: types differ\n"),
        }
        cases = [{"file": file, "args": ["3"], "expect": {"kind": kind, "value": value}}
                 for file, kind, value in (("built.anvl", "value", "7"), ("other.anvl", "value", "7"),
                                           ("wrong.anvl", "reject", "T3001"))]

        def run(command, **_):
            self.assertEqual(command[-3:], ["--native", "--self-hosted", "3"])
            return subprocess.CompletedProcess(command, *answers[Path(command[2]).name])

        with tempfile.TemporaryDirectory() as directory:
            (Path(directory) / "expected.json").write_text(json.dumps(cases), encoding="utf-8")
            command, output = ["run.py", __file__, "--dir", directory, "--self-hosted"], io.StringIO()
            with patch.object(sys, "argv", command), patch.object(subprocess, "run", side_effect=run), \
                 contextlib.redirect_stdout(output):
                self.assertEqual(runner.main(), 0)
            self.assertIn("1 of 2 executable probes built by the compiler written in ANVL", output.getvalue())
            with patch.object(sys, "argv", [*command, "--compare-ssa"]), \
                 contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                runner.main()

    def test_empty_corpus_is_a_setup_error(self):
        with tempfile.TemporaryDirectory() as directory:
            (Path(directory) / "expected.json").write_text("[]", encoding="utf-8")
            with patch.object(sys, "argv", ["run.py", __file__, "--dir", directory]), \
                 contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(runner.main(), 2)


@unittest.skipUnless(shutil.which("pwsh"), "requires PowerShell 7")
class LocalCheckTests(unittest.TestCase):
    @contextlib.contextmanager
    def wrapper(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "scripts").mkdir()
            (root / "tools").mkdir()
            shutil.copy(Path(__file__).resolve().parents[2] / "scripts/check.ps1", root / "scripts")
            shutil.copy(Path(__file__).resolve().parents[2] / "tools/affected.py", root / "tools")
            (root / "tools/progress.ps1").write_text("param([switch]$Verify) Write-Host 'direct progress'")
            (root / "tools/supply-chain-check.ps1").write_text("""
                param([switch]$AuditOnly)
                if (-not $AuditOnly -or $args.Count) { throw 'expected only -AuditOnly' }
                Write-Host 'fixture audit'
                if ($failAudit) { throw 'fixture advisory' }
            """)
            (root / "spec").mkdir()
            (root / "spec/spec-graph.json").write_text("{}")
            (root / "tools/bindgen.ps1").write_text("param([switch]$Verify) exit 37")
            yield root

    def test_advisory_failure_blocks_even_reuse_before_cargo_but_not_edits(self):
        command = """
            $ErrorActionPreference = 'Stop'
            function cargo {
                Write-Host "cargo $args"
                $global:LASTEXITCODE = 0
                'test result: ok. 1 passed; 0 failed; 0 ignored;'
            }
            $failAudit = $true
            & ./scripts/check.ps1 -Level Edit -Test cli -Plan
            & ./scripts/check.ps1 -Level Edit -Test cli
            foreach ($options in @(@{Level='Commit'}, @{ReuseSlowTests=$true}, @{Level='Milestone'})) {
                try { & ./scripts/check.ps1 @options }
                catch {
                    if ($_.Exception.Message -ne 'fixture advisory') { throw }
                    Write-Host 'blocked'
                    continue
                }
                throw 'continued after failed audit'
            }
        """
        with self.wrapper() as root:
            result = subprocess.run(["pwsh", "-NoProfile", "-NonInteractive", "-Command", command],
                                    cwd=root, env={**os.environ, "CI": ""}, capture_output=True, text=True, timeout=30)
        self.assertEqual(result.returncode, 0, result)
        events = [line for line in result.stdout.splitlines()
                  if line.startswith(("cargo ", "fixture audit", "blocked", "direct progress"))]
        self.assertEqual(events, ["cargo test --locked --workspace --features anvl-elaborate/cli --test cli"]
                         + ["fixture audit", "blocked"] * 3, result)

    def affected_graph(self, root):
        spec = importlib.util.spec_from_file_location("affected", Path(__file__).resolve().parents[2] / "tools/affected.py")
        affected = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(affected)

        def package(name, deps=()):
            folder = root / "crates" / name
            (folder / "tests").mkdir(parents=True)
            (folder / "tests/same.rs").touch()
            return {"id": name, "name": name, "manifest_path": str(folder / "Cargo.toml"),
                    "dependencies": [{"path": str(root / "crates" / dep), "kind": kind,
                                      "rename": "alias", "optional": True} for dep, kind in deps],
                    "targets": [{"kind": ["test"], "name": "same", "src_path": str(folder / "tests/same.rs")}]}
        packages = [package("base"), package("anvl-elaborate", [("base", None), ("bridge", "dev")]),
                    package("bridge", [("anvl-elaborate", "build")]), package("runner", [("bridge", None)]),
                    package("unrelated"), package("anvl-native"), package("anvl-ssa")]
        packages[3]["targets"] = [{"kind": ["bin"], "name": "runner", "src_path": str(root / "crates/runner/src/main.rs")}]
        return affected, {"packages": packages, "workspace_members": [p["id"] for p in packages], "workspace_root": str(root)}

    def test_affected_automatic_paths_and_reverse_dependencies(self):
        with tempfile.TemporaryDirectory() as directory:
            affected, data = self.affected_graph(Path(directory))

            def git(args, **kwargs):
                if "diff" in args:
                    self.assertTrue({"--no-renames", "-z", "--name-only"} <= set(args))
                    if "--cached" in args:
                        self.assertIn("HEAD", args)
                        return b"crates/base/src/old file.rs\0crates/base/src/staged.rs\0"
                    # A working copy can undo a staged edit, hiding it in a net diff.
                    if "HEAD" in args:
                        return b"crates/base/src/staged.rs\0crates/bridge/src/new.rs\0"
                    return b"crates/base/src/old file.rs\0crates/bridge/src/new.rs\0"
                if "--others" in args:
                    self.assertTrue({"-z", "--exclude-standard"} <= set(args))
                    return b"crates/unrelated/tests/same.rs\0crates/base/tests/same.rs\0"
                return b""
            with patch.object(affected.subprocess, "check_output", git):
                result = affected.plan(data, [])
            self.assertEqual(result["paths"], ["crates/base/src/old file.rs", "crates/base/src/staged.rs",
                                               "crates/base/tests/same.rs",
                                               "crates/bridge/src/new.rs", "crates/unrelated/tests/same.rs"])
            self.assertEqual(result["commands"], [
                ["-p", "anvl-elaborate", "-p", "base", "-p", "bridge", "-p", "runner", "--all-targets",
                 "--features", "anvl-elaborate/cli"], ["-p", "unrelated", "--test", "same"]])
            with patch.object(affected.subprocess, "check_output", return_value=b""), self.assertRaises(ValueError):
                affected.plan(data, [])
            with patch.object(affected.subprocess, "check_output", side_effect=[b"", b"unmerged\0"]), \
                    self.assertRaisesRegex(ValueError, "unresolved"):
                affected.plan(data, [])
            self.assertEqual(affected.plan(data, ["crates/base/tests/same.rs", "crates/unrelated/tests/same.rs"])["commands"],
                             [["-p", "base", "--test", "same"], ["-p", "unrelated", "--test", "same"]])
            edits = {"crates/base/tests/same.rs", "crates/base-other/tests/same.rs", "Cargo.toml"}
            with patch.object(affected, "changed_paths", return_value=edits):
                self.assertEqual(affected.plan(data, ["crates/base"]),
                                 {"paths": ["crates/base/tests/same.rs"], "commands": [["-p", "base", "--test", "same"]]})
                with self.assertRaisesRegex(ValueError, "no changes"):
                    affected.plan(data, ["crates/runner"])
                with self.assertRaisesRegex(ValueError, "Cargo.toml"):
                    affected.plan(data, [])
                edits.add("crates/runner/src/main.rs")
                self.assertEqual(affected.plan(data, ["crates/runner"])["commands"], [["-p", "runner", "--all-targets"]])
            for path in ("Cargo.toml", "crates/base/Cargo.toml", "crates/base/src/../tests/same.rs",
                         "/crates/base/tests/same.rs", "crates/base/src/missing.rs", "README.md", "--help"):
                with self.subTest(path=path), patch.object(affected, "changed_paths", return_value=set()), self.assertRaises(ValueError):
                    affected.plan(data, ["crates/base/tests/same.rs", path])

    def test_affected_shared_adapter_examples_and_native_feature(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            affected, data = self.affected_graph(root)
            packages = {p["name"]: p for p in data["packages"]}
            for package, name in (("anvl-ssa", "m1f_adapter"), ("anvl-ssa", "independent_semantics"),
                                  ("anvl-elaborate", "testing_cli")):
                source = root / "crates" / package / "tests" / (name + ".rs")
                source.touch()
                packages[package]["targets"].append({"kind": ["test"], "name": name, "src_path": str(source)})
            for path, command in [
                ("crates/anvl-ssa/tests/m1f_adapter.rs", ["-p", "anvl-ssa", "--all-targets"]),
                ("crates/anvl-native/tests/same.rs", ["-p", "anvl-native", "--test", "same", "--features", "anvl-native/native-dev"]),
            ]:
                with self.subTest(path=path):
                    self.assertEqual(affected.plan(data, [path])["commands"], [command])
            if os.name == "nt":
                self.assertEqual(affected.plan(data, ["crates/anvl-ssa/tests/M1F_adapter.rs"])["commands"],
                                 [["-p", "anvl-ssa", "--all-targets"]])
            (root / "examples/testing").mkdir(parents=True)
            for name in ("pages_test", "byte_property", "bank_model"):
                path = f"examples/testing/{name}.anvl"
                (root / path).touch()
                with self.subTest(path=path):
                    self.assertEqual(affected.plan(data, [path])["commands"],
                                     [["-p", "anvl-elaborate", "--test", "testing_cli", "--features", "anvl-elaborate/cli"]])
            (root / "examples/testing/other.anvl").touch()
            with self.assertRaisesRegex(ValueError, "unknown or ambiguous"):
                affected.plan(data, ["examples/testing/other.anvl"])

    def test_affected_edit_plan_and_failure(self):
        command = """
            $ErrorActionPreference = 'Stop'
            function cargo {
                Write-Host "cargo $args"
                $global:LASTEXITCODE = 0
                if ($args[0] -eq 'metadata') { Get-Content metadata.json -Raw; return }
                $global:LASTEXITCODE = 101
            }
            & ./scripts/check.ps1 -Level Edit -ChangedPath crates/anvl-elaborate/tests/same.rs,crates/base/tests/same.rs -Plan
            if ($LASTEXITCODE -ne 0 -or (Test-Path target)) { throw 'plan executed tests' }
            & ./scripts/check.ps1 -Level Edit -ChangedPath crates/base/tests/support/util.rs
            exit $LASTEXITCODE
        """
        with self.wrapper() as root:
            _, graph = self.affected_graph(root)
            (root / "metadata.json").write_text(json.dumps(graph))
            (root / "crates/base/tests/support").mkdir()
            (root / "crates/base/tests/support/util.rs").touch()
            result = subprocess.run(["pwsh", "-NoProfile", "-NonInteractive", "-Command", command],
                                    cwd=root, env={**os.environ, "CI": ""}, capture_output=True, text=True, timeout=30)
            self.assertEqual(result.returncode, 101, result)
            self.assertTrue((root / "target/slow-tests.generation").is_file())
        metadata = "cargo metadata --locked --offline --no-deps --format-version 1"
        self.assertEqual([line for line in result.stdout.splitlines() if line.startswith("cargo ")],
                         [metadata, metadata, "cargo test --locked -p base --all-targets"], result)
        self.assertIn("cargo test --locked -p anvl-elaborate --test same --features anvl-elaborate/cli", result.stdout)
        self.assertIn("cargo test --locked -p base --test same", result.stdout)
        self.assertIn("crates/base/tests/same.rs", result.stdout)

    def test_edit_application_targets_without_cli(self):
        command = """
            $ErrorActionPreference = 'Stop'
            function cargo {
                Write-Host "cargo $args"
                $global:LASTEXITCODE = $code
                "test result: ok. 1 passed; 0 failed; 0 ignored"
            }
            $code = 0
            & ./scripts/check.ps1 -Level Edit -Test log_application -Case escaped_keys_fit_bounded_256
            & ./scripts/check.ps1 -Level Edit -Test log003_kernel
            & ./scripts/check.ps1 -Level Edit -Test log003_kernel -Case processing::empty_and_filtered_w32
            & ./scripts/check.ps1 -Level Edit -Test log003_kernel -BothWidths
            $code = 101
            & ./scripts/check.ps1 -Level Edit -Test csv_application
            if ($LASTEXITCODE -ne 101 -or $env:ANVL_EDIT_W64) { throw 'lost failure or leaked marker' }
            $code = 0
            & ./scripts/check.ps1 -Level Edit -Test csv_application -BothEngines
            & ./scripts/check.ps1 -Level Edit -Test csv_application -BothWidths
            & ./scripts/check.ps1 -Level Edit -Test log_application -BothEngines -BothWidths
            if ($env:ANVL_EDIT_W64) { throw 'leaked engine selection' }
        """
        with self.wrapper() as root:
            result = subprocess.run(["pwsh", "-NoProfile", "-NonInteractive", "-Command", command],
                                    cwd=root, env={**os.environ, "CI": ""},
                                    capture_output=True, text=True, timeout=30)
        self.assertEqual(result.returncode, 0, result)
        fast = 'cargo test --locked --config env.ANVL_EDIT_W64="reference" -p anvl-elaborate --test '
        self.assertIn("W64 reference only", result.stdout)
        self.assertIn("W64 both engines", result.stdout)
        self.assertEqual([line for line in result.stdout.splitlines() if line.startswith("cargo ")], [
            fast + "log_application -- escaped_keys_fit_bounded_256 --exact",
            "cargo test --locked -p anvl-elaborate --test log003_kernel -- --skip _w32",
            "cargo test --locked -p anvl-elaborate --test log003_kernel -- processing::empty_and_filtered_w32 --exact",
            "cargo test --locked -p anvl-elaborate --test log003_kernel",
            fast + "csv_application",
            'cargo test --locked --config env.ANVL_EDIT_W64="both" -p anvl-elaborate --test csv_application',
            "cargo test --locked -p anvl-elaborate --test csv_application",
            "cargo test --locked -p anvl-elaborate --test log_application",
        ], result)

    def test_edit_width_plans_stay_focused(self):
        with self.wrapper() as root:
            _, graph = self.affected_graph(root)
            path = "crates/anvl-elaborate/tests/csv_application.rs"
            (root / path).touch()
            graph["packages"][1]["targets"].append(
                {"kind": ["test"], "name": "csv_application", "src_path": str(root / path)})
            (root / "metadata.json").write_text(json.dumps(graph))
            command = """
                $ErrorActionPreference = 'Stop'
                function cargo {
                    if ($args[0] -ne 'metadata') { throw 'plan executed tests' }
                    $global:LASTEXITCODE = 0
                    Get-Content metadata.json -Raw
                }
                $csv = 'crates/anvl-elaborate/tests/csv_application.rs'
                & ./scripts/check.ps1 -Level Edit -Plan -ChangedPath $csv
                & ./scripts/check.ps1 -Level Edit -Plan -ChangedPath $csv,crates/unrelated/tests/same.rs
            """
            result = subprocess.run(["pwsh", "-NoProfile", "-NonInteractive", "-Command", command],
                                    cwd=root, env={**os.environ, "CI": ""}, capture_output=True, text=True, timeout=30)
        self.assertEqual(result.returncode, 0, result)
        plans = [line for line in result.stdout.splitlines() if "cargo test" in line]
        self.assertEqual(len(plans), 3)
        self.assertIn('env.ANVL_EDIT_W64="reference" -p anvl-elaborate --test csv_application', plans[0])
        self.assertNotIn("--features", plans[0])
        self.assertNotIn("ANVL_EDIT_W64", " ".join(plans[1:]))
        self.assertIn("anvl-elaborate/cli", plans[1])

    def test_edit_selection_and_commit_build_failure(self):
        command = """
            $ErrorActionPreference = 'Stop'
            function cargo {
                Write-Host "cargo $args"
                $global:LASTEXITCODE = 0
                if ($args[0] -eq 'build') { $global:LASTEXITCODE = 101 }
                if ($args[0] -eq 'test' -and $args -notcontains '--all-targets') {
                    $global:LASTEXITCODE = $code
                    "test result: ok. $passed passed; 0 failed; $ignored ignored; 0 measured; 0 filtered out"
                }
            }
            $code = $ignored = 0
            $passed = 1
            & ./scripts/check.ps1 -Level Edit -Test cli
            Write-Host "exit $LASTEXITCODE"
            & ./scripts/check.ps1 -Level Edit -Package anvl-type -Case tests::ok
            Write-Host "exit $LASTEXITCODE"
            $passed = 0
            & ./scripts/check.ps1 -Level Edit -Test cli -Case missing
            Write-Host "exit $LASTEXITCODE"
            $ignored = 1
            & ./scripts/check.ps1 -Level Edit -Test cli
            Write-Host "exit $LASTEXITCODE"
            $passed = 1
            $code = 101
            & ./scripts/check.ps1 -Level Edit -Test cli
            Write-Host "exit $LASTEXITCODE"
            foreach ($options in @(@{Level='Commit'}, @{Level='Commit'; ReuseSlowTests=$true})) {
                & ./scripts/check.ps1 @options
                Write-Host "exit $LASTEXITCODE"
            }
            exit 0
        """
        with self.wrapper() as root:
            result = subprocess.run(["pwsh", "-NoProfile", "-NonInteractive", "-Command", command],
                                    cwd=root, env={**os.environ, "CI": ""},
                                    capture_output=True, text=True, timeout=30)
        calls = [line for line in result.stdout.splitlines() if line.startswith(("cargo ", "exit "))]
        cli = "cargo test --locked --workspace --features anvl-elaborate/cli --test cli"
        self.assertEqual(calls[:10], [
            cli, "exit 0", "cargo test --locked --lib -p anvl-type -- tests::ok --exact", "exit 0",
            cli + " -- missing --exact", "exit 1", cli, "exit 1", cli, "exit 101",
        ], result)
        steps = ["preflight" if "--no-run" in line else line.split()[1] for line in calls[10:]]
        fresh = ["fmt", "clippy", "test", "build", "101"]
        opt_in = ["fmt", "clippy", "preflight", "test", "build", "101"]
        self.assertEqual(steps, fresh + opt_in, result)
        order = [line.split()[1] for line in result.stdout.splitlines()
                 if line.startswith(("fixture audit", "cargo fmt "))]
        self.assertEqual(order, ["audit", "fmt", "audit", "fmt"], result)
        self.assertEqual(result.returncode, 0, result)

    def test_invalid_levels_and_selectors_fail_before_cargo(self):
        command = """
            $ErrorActionPreference = 'Stop'
            function cargo { Write-Host 'unexpected cargo'; $global:LASTEXITCODE = 97 }
            foreach ($options in @(
                @{Level='Edit'; Case='alone'}, @{Level='Edit'; Test='cli'; Package='anvl-type'},
                @{Level='Edit'; ChangedPath='x'; Test='cli'}, @{Plan=$true}, @{ChangedPath='x'},
                @{Level='Edit'; Test='*'}, @{Level='Edit'; Package='--all'},
                @{Level='Edit'; Test='cli'; Case=''}, @{Level='Edit'; Test='cli'; Case='--ignored'},
                @{Level='Edit'; Test='cli'; Assure=$true}, @{Level='Edit'; Test='cli'; ReuseSlowTests=$true},
                @{Level='Milestone'; ReuseSlowTests=$true}, @{Level='Commit'; Case='x'},
                @{Level='Milestone'; BothWidths=$true}, @{Level='Commit'; BothWidths=$true},
                @{Level='Milestone'; BothEngines=$true}, @{Level='Commit'; BothEngines=$true},
                @{Level='Unknown'}, @{Unknown=$true}, @{Test='cli'}
            )) {
                try { & ./scripts/check.ps1 @options } catch { continue }
                throw "accepted invalid arguments $($options.Keys)"
            }
            $env:ANVL_EDIT_W64 = 'reference'
            foreach ($level in 'Commit','Milestone') {
                try { & ./scripts/check.ps1 -Level $level } catch { continue }
                throw 'accepted inherited marker'
            }
            $env:ANVL_EDIT_W64 = $null
            $env:CI = 'true'
            try { & ./scripts/check.ps1 -Level Edit -Test cli } catch { exit 0 }
            throw 'CI accepted Edit'
        """
        with self.wrapper() as root:
            result = subprocess.run(["pwsh", "-NoProfile", "-NonInteractive", "-Command", command],
                                    cwd=root, env={**os.environ, "CI": ""},
                                    capture_output=True, text=True, timeout=30)
        self.assertNotIn("unexpected cargo", result.stdout, result)
        self.assertEqual(result.returncode, 0, result)

    def test_a_failed_test_invalidates_previous_slow_passes(self):
        command = """
            $ErrorActionPreference = 'Stop'
            function python { $global:LASTEXITCODE = 0; '1 of 1 settled cases pass (fixture)' }
            function python3 { python }
            function cargo {
                $global:LASTEXITCODE = 0
                if ($args[0] -eq 'build') {
                    '{"reason":"compiler-artifact","target":{"name":"anvl","kind":["bin"]},"executable":"stub"}'
                }
                if ($args[0] -ne 'test') { return }
                $full = $args -contains '--all-targets'
                if ($args -contains '--no-run') {
                    $names = if ($full) { 'array_access', 'other' }
                             elseif ($fault -eq 'mismatch') { 'wrong' } else { 'other' }
                    if ($fault -eq 'duplicate') { $names += 'array_access' }
                    foreach ($name in $names) {
                        @{profile=@{test=$true}; target=@{kind=@('test'); name=$name}
                          executable=(Join-Path $env:CARGO_TARGET_DIR $name)} | ConvertTo-Json -Compress
                    }
                    return
                }
                $runsSlow = $full -or $args -contains 'array_access'
                if ($runsSlow -and $fault) { $global:LASTEXITCODE = 101 }
                Write-Host "slow=$runsSlow code=$global:LASTEXITCODE"
            }
            $primary = (New-Item -ItemType Directory primary).FullName
            Set-Content (Join-Path $primary array_access) 'unchanged binary'
            $env:CARGO_TARGET_DIR = $primary
            & ./scripts/check.ps1 -Level Milestone
            if ($LASTEXITCODE -ne 37) { throw 'did not reach bindgen' }
            & ./scripts/check.ps1 -ReuseSlowTests
            & ./scripts/check.ps1 -Assure
            if ($LASTEXITCODE -ne 37) { throw 'alias did not reach bindgen' }
            $env:CI = 'true'
            & ./scripts/check.ps1 -Level Commit -ReuseSlowTests
            $env:CI = ''
            Set-Content -LiteralPath target/slow-tests.generation -Value 'invalid'
            & ./scripts/check.ps1 -Level Commit -ReuseSlowTests
            foreach ($scenario in 'fresh','edit','mismatch','duplicate','milestone') {
                & ./scripts/check.ps1 -Level Commit -ReuseSlowTests
                $fault = $scenario
                if ($scenario -in 'fresh','edit') {
                    $env:CARGO_TARGET_DIR = (New-Item -ItemType Directory $scenario).FullName
                    if ($scenario -eq 'fresh') { & ./scripts/check.ps1 }
                    else { & ./scripts/check.ps1 -Level Edit -Test array_access -Case bad }
                    $env:CARGO_TARGET_DIR = $primary
                } elseif ($scenario -eq 'milestone') { & ./scripts/check.ps1 -Level Milestone }
                else { & ./scripts/check.ps1 -Level Commit -ReuseSlowTests }
                if ($LASTEXITCODE -ne 101) { throw "missed $scenario failure" }
                $fault = 'still failing'
                & ./scripts/check.ps1 -Level Commit -ReuseSlowTests
                Write-Host "retry=$LASTEXITCODE"
                $fault = $null
                & ./scripts/check.ps1 -Level Commit -ReuseSlowTests
            }
            exit $LASTEXITCODE
        """
        with self.wrapper() as root:
            result = subprocess.run(["pwsh", "-NoProfile", "-NonInteractive", "-Command", command],
                                    cwd=root, env={**os.environ, "CI": ""},
                                    capture_output=True, text=True, timeout=30)
        self.assertEqual(result.returncode, 0, result)
        events = [line for line in result.stdout.splitlines() if line.startswith(("slow=", "retry="))]
        # Milestone primes the alias. A repeated milestone, CI and a damaged marker force fresh runs.
        self.assertEqual(events, ["slow=True code=0", "slow=False code=0"] + 3 * ["slow=True code=0"] + 5 * [
            "slow=False code=0", "slow=True code=101", "slow=True code=101", "retry=101", "slow=True code=0",
        ], result)

    def test_both_corpora_contribute_to_the_exit_status(self):
        # Run the real wrapper and runner. Stand in for Cargo and the ANVL
        # executable so these tests never recursively build the workspace.
        with self.wrapper() as root:
            basics = root / "examples/basics"
            programs = basics / "programs"
            programs.mkdir(parents=True)
            shutil.copy(runner.__file__, basics)
            (root / "target").mkdir()
            (root / "target/slow-tests.generation").write_text("damaged")
            (root / "run").write_text(
                "import sys\nif '--compare-ssa' not in sys.argv: sys.exit(2)\n"
                "print('ssa: matched', file=sys.stderr)\nsys.stdout.buffer.write(b'42\\n')")
            command = """
                function cargo {
                    Write-Host "cargo $args"
                    $global:LASTEXITCODE = 0
                    if ($args[0] -eq 'build') {
                        @{ reason='compiler-artifact'; executable=$env:TEST_PYTHON
                           target=@{name='anvl'; kind=@('bin')} } | ConvertTo-Json -Compress
                    }
                }
                & ./scripts/check.ps1 OPTIONS
                exit $LASTEXITCODE
            """
            for options, ci, first, second, provisional, expected in [
                ("", "", "41", "42", False, 1), ("", "", "42", "41", False, 1),
                ("", "", "41", "42", True, 0), ("", "", "42", "42", False, 0),
                ("-Level Commit -ReuseSlowTests", "true", "42", "42", False, 0),
                ("-Level Milestone", "", "42", "42", False, 37),
                ("-Assure", "true", "41", "42", False, 1),
            ]:
                with self.subTest(options=options, ci=ci, first=first, second=second, provisional=provisional):
                    for folder, value in [(basics, first), (programs, second)]:
                        cases = [{
                            "file": "case.anvl", "args": [], "provisional": provisional and folder == basics,
                            "expect": {"kind": "value", "value": value},
                        }]
                        if cases[0]["provisional"]:
                            cases.append({"file": "settled.anvl", "args": [], "expect": {"kind": "value", "value": "42"}})
                        (folder / "expected.json").write_text(json.dumps(cases))
                    result = subprocess.run(["pwsh", "-NoProfile", "-NonInteractive", "-Command",
                                             command.replace("OPTIONS", options)],
                                            cwd=root, env={**os.environ, "TEST_PYTHON": sys.executable, "CI": ci},
                                            capture_output=True, text=True, timeout=30)
                    milestone = options in ("-Level Milestone", "-Assure")
                    self.assertEqual(result.stdout.count("--no-run"), int(milestone and not ci), result)
                    self.assertEqual(result.stdout.count("direct progress"), int(not milestone), result)
                    calls = [line for line in result.stdout.splitlines() if line.startswith("cargo ") and "--no-run" not in line]
                    self.assertEqual([line.split()[1] for line in calls],
                                     ["metadata"] * milestone + ["fmt", "clippy", "test", "build"], result)
                    self.assertIn("cargo test --workspace --locked --features anvl-elaborate/cli --all-targets", calls, result)
                    self.assertEqual(result.stdout.count("Shared checks elapsed"), 1, result)
                    self.assertEqual(result.stdout.count("cargo build "), 1, result)
                    self.assertEqual("cargo metadata" in result.stdout, milestone, result)
                    self.assertEqual(result.stdout.count("settled cases pass"), 2, result)
                    self.assertEqual(result.stdout.count("PROV-FAIL"), int(provisional), result)
                    self.assertEqual(result.stdout.count("PASS "), int(first == "42") + int(second == "42") + int(provisional), result)
                    self.assertEqual(result.returncode, expected, result)


class WorkerComparisonTests(unittest.TestCase):
    def run_comparison(self, second_stderr, first_stderr=b"ssa: matched\n"):
        with tempfile.TemporaryDirectory() as directory:
            corpus = Path(directory)
            (corpus / "expected.json").write_text(json.dumps([
                {"file": "case.anvl", "args": [], "expect": {"kind": "value", "value": "66"}}
            ]), encoding="utf-8")
            argv = ["run.py", __file__, "--dir", directory, "--compare-workers"]
            outputs = [subprocess.CompletedProcess([], 0, b"66\n", first_stderr),
                       subprocess.CompletedProcess([], 0, b"66\n", second_stderr)]
            with patch.object(sys, "argv", argv), patch.object(runner.subprocess, "run", side_effect=outputs) as execute:
                with contextlib.redirect_stdout(io.StringIO()):
                    status = runner.main()
                self.assertEqual(execute.call_args_list[0].args[0][-2:], ["--workers", "1"])
                for call in execute.call_args_list:
                    self.assertIn("--compare-ssa", call.args[0])
                self.assertGreater(int(execute.call_args_list[1].args[0][-1]), 1)
                return status

    def test_equal_native_bytes_pass_the_existing_expectation(self):
        self.assertEqual(self.run_comparison(b"ssa: matched\n"), 0)
        self.assertEqual(self.run_comparison(b"", b""), 1)

    def test_stderr_mismatch_fails_even_when_both_values_pass(self):
        self.assertEqual(self.run_comparison(b"different\r\n"), 2)


class LoweredComparisonTests(unittest.TestCase):
    def run_case(self, stderr, provisional=False, mode="lowered", timeout=False, panic=False):
        with tempfile.TemporaryDirectory() as directory:
            corpus = Path(directory)
            cases = [
                {"file": "case.anvl", "args": [],
                 "expect": {"kind": "panic", "value": "Overflow"} if panic else {"kind": "value", "value": "66"},
                 "provisional": provisional}
            ]
            results = [subprocess.TimeoutExpired("anvl", 120) if timeout else
                       subprocess.CompletedProcess([], int(panic), b"" if panic else b"66\n", stderr.encode())]
            if provisional:
                cases.append({"file": "settled.anvl", "args": [], "expect": {"kind": "value", "value": "42"}})
                results.append(subprocess.CompletedProcess([], 0, b"42\n", f"{mode}: matched\n".encode()))
            (corpus / "expected.json").write_text(json.dumps(cases), encoding="utf-8")
            argv = ["run.py", __file__, "--dir", directory, f"--compare-{mode}"]
            output = io.StringIO()
            with patch.object(sys, "argv", argv), patch.object(runner.subprocess, "run", side_effect=results) as execute:
                with contextlib.redirect_stdout(output):
                    status = runner.main()
                self.assertIn(f"--compare-{mode}", execute.call_args.args[0])
            return status, output.getvalue()

    def test_ssa_requires_exact_proof_for_values_and_panics(self):
        for panic in (False, True):
            diagnostic = "anvl: program panicked: Overflow\n" if panic else ""
            for proof, expected in [("", 1), ("not ssa: matched\n", 1), ("ssa: matched\n", 0)]:
                status, _ = self.run_case(proof + diagnostic, mode="ssa", panic=panic)
                self.assertEqual(status, expected)
        status, output = self.run_case("", provisional=True, mode="ssa")
        self.assertEqual(status, 0)
        self.assertIn("PROV-FAIL", output)
        status, _ = self.run_case("anvl: reference and checked SSA execution disagree\n", True, "ssa")
        self.assertEqual(status, 2)

    def test_only_settled_timeouts_fail_the_scoreboard(self):
        status, output = self.run_case("", timeout=True)
        self.assertEqual(status, 1)
        self.assertIn("1 timed out", output)
        status, output = self.run_case("", provisional=True, timeout=True)
        self.assertEqual(status, 0)
        self.assertIn("PROV-TIMEOUT", output)

    def test_matching_and_unsupported_are_distinct_coverage(self):
        status, output = self.run_case("lowered: matched\n")
        self.assertEqual(status, 0)
        self.assertIn("1 of 1 executable probes lowered and matching", output)
        status, output = self.run_case("lowered: unsupported: array\n")
        self.assertEqual(status, 0)
        self.assertIn("0 of 1 executable probes lowered and matching", output)

    def test_provisional_differential_mismatch_is_always_fatal(self):
        status, _ = self.run_case("anvl: lowered comparison failed: observations differ\n", True)
        self.assertEqual(status, 2)

    def test_native_matching_and_unsupported_are_distinct_coverage(self):
        status, output = self.run_case("native: matched\n", mode="native")
        self.assertEqual(status, 0)
        self.assertIn("1 of 1 executable probes native and matching", output)
        status, output = self.run_case("native: unsupported: array\n", mode="native")
        self.assertEqual(status, 0)
        self.assertIn("0 of 1 executable probes native and matching", output)

    def test_provisional_native_mismatch_is_always_fatal(self):
        status, _ = self.run_case("anvl: native comparison failed: observations differ\n", True, "native")
        self.assertEqual(status, 2)


if __name__ == "__main__":
    unittest.main()
