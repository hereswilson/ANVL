from __future__ import annotations

import hashlib
import importlib.util
import json
import os
import pathlib
import re
import shutil
import subprocess
import tempfile
import unittest
from contextlib import nullcontext
from unittest import mock


ROOT = pathlib.Path(__file__).resolve().parent
LEAN = ROOT / "lean"
MODEL = LEAN / "Anvl" / "MechanizedAssurance.lean"
TOOLCHAIN = "leanprover/lean4:v4.33.1"
MUTATIONS = {
    "M01_panic_runs_ensures": ("| .panicked => false", "| .panicked => true"),
    "M02_panic_skips_inout_commit": ("| .panicked => true", "| .panicked => false"),
    "M03_panic_cleanup_forward": ("completed.reverse", "completed"),
    "M04_panic_cleanup_duplicate": ("completed.reverse", "completed.reverse ++ completed.reverse"),
    "M05_resource_abort_skips_inout_commit": ("| .resourceAbort => true", "| .resourceAbort => false"),
    "M06_host_mismatch_advances_cursor": ("def cursorAfterMismatch (cursor : Nat) : Nat := cursor", "def cursorAfterMismatch (cursor : Nat) : Nat := cursor + 1"),
    "M07_capacity_overflow_allocates": ("allocationRequested := false", "allocationRequested := true"),
    "M08_return_skips_ensures": ("| .returned => true", "| .returned => false"),
}


def command(name: str) -> str:
    found = shutil.which(name)
    if found:
        return found
    suffix = ".exe" if os.name == "nt" else ""
    fallback = pathlib.Path.home() / ".elan" / "bin" / f"{name}{suffix}"
    return str(fallback)


def run_lean(*arguments: str, cwd: pathlib.Path = LEAN) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [command("lake"), "env", "lean", *arguments],
        cwd=cwd,
        encoding="utf-8",
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        timeout=180,
        check=False,
    )


def run_lake(*arguments: str, cwd: pathlib.Path = LEAN) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [command("lake"), *arguments],
        cwd=cwd,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        timeout=180,
        check=False,
    )


def probe_module():
    spec = importlib.util.spec_from_file_location("mechanized_assurance_probe", ROOT / "probe.py")
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def canonical_abstract_rows() -> list[str]:
    probe = probe_module()
    rows = []
    for case in probe.cases():
        observed = probe.observe(case)
        live = ",".join(case["live"]) or "-"
        cleanup = "null" if observed["cleanup"] is None else (",".join(observed["cleanup"]) or "-")
        rows.append("|".join((
            case["outcome"], str(int(case["wrote_inout"])), live,
            str(int(case["host_match"])), str(int(case["capacity_overflow"])),
            str(int(observed["ensures_ran"])), str(observed["inout_output"]), cleanup,
            str(observed["host_cursor"]), str(observed["allocation_requests"]),
        )))
    return rows


def check_model(binary: pathlib.Path, name: str, source: str) -> subprocess.CompletedProcess[str]:
    # The frozen module imports only Std. Each call gets a fresh file and Lean process.
    with tempfile.TemporaryDirectory() as directory:
        path = pathlib.Path(directory) / f"{name}.lean"
        path.write_text(source, encoding="utf-8")
        return subprocess.run(
            [str(binary), "--json", str(path)], cwd=directory, encoding="utf-8",
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=180, check=False,
        )


# Only the proof sites of the frozen model may discharge a negative control.
RFL = "tactic 'rfl' failed"
MISMATCH = ("type mismatch", "application type mismatch")
PROOF_SITES = {
    "M01": ((83,), "tactic 'contradiction' failed"),  # ensures_iff_normal_result
    "M08": ((79,), MISMATCH),
    "M02": ((100,), RFL), "M05": ((100,), RFL),  # complete_outcomes_commit_active_inout
    "M03": ((107,), MISMATCH), "M04": ((107,), MISMATCH),  # panic_cleanup_reverse_exactly_once
    "M06": ((128,), RFL),  # host_mismatch_preserves_cursor
    "M07": ((152, 154), "unsolved goals"),  # capacity_overflow_precedes_allocation
}


def require_proof_failure(identifier: str, result: subprocess.CompletedProcess[str]) -> None:
    lines = result.stdout.splitlines()
    if result.returncode != 1 or not lines or len(set(lines)) != len(lines):
        raise AssertionError(f"{identifier}: expected proof rejection, got exit {result.returncode}\n{result.stdout}")
    for line in lines:
        try:
            error = json.loads(line)
            path = pathlib.Path(error["fileName"].replace("\\", "/"))
            expected = pathlib.Path(result.args[-1])
            sites, prefix = PROOF_SITES[identifier[:3]]
            valid = (error["severity"] == "error" and expected.name == f"{identifier[:3]}.lean"
                     and path in (expected, pathlib.Path(expected.name))
                     and type(error["pos"]["line"]) is int and error["pos"]["line"] in sites
                     and error["data"].lower().replace("`", "'").startswith(prefix))
        except (ValueError, KeyError, TypeError, AttributeError, IndexError):
            valid = False
        if not valid:
            raise AssertionError(f"{identifier}: unexpected Lean diagnostic\n{result.stdout}")


class MechanizationTests(unittest.TestCase):
    def test_01_model_kernel_checks_without_escape_hatches(self) -> None:
        self.assertEqual((LEAN / "lean-toolchain").read_text(encoding="utf-8").strip(), TOOLCHAIN)
        source = MODEL.read_text(encoding="utf-8")
        lowered = source.lower()
        for forbidden in ("axiom ", "sorry", "admit", "native_decide", "implemented_by"):
            self.assertNotIn(forbidden, lowered)
        result = run_lake("build", "Anvl")
        self.assertEqual(result.returncode, 0, result.stdout)
        axioms = run_lean("AxiomCheck.lean")
        self.assertEqual(axioms.returncode, 0, axioms.stdout)
        self.assertEqual(axioms.stdout.count("does not depend on any axioms"), 7, axioms.stdout)
        self.assertNotIn("depends on axioms:", axioms.stdout)
        targets = json.loads((ROOT / "preregistration.json").read_text(encoding="utf-8"))["theorem_targets"]
        names = re.findall(r"\bAnvl\.MechanizedAssurance\.(\w+)['\x60]? does not depend on any axioms", axioms.stdout)
        self.assertEqual(len(set(names)), 7, axioms.stdout)
        self.assertCountEqual(names, [target["name"] for target in targets])

    def test_02_all_72_abstract_states_match_byte_for_byte(self) -> None:
        result = run_lean("--run", "Crosscheck.lean")
        self.assertEqual(result.returncode, 0, result.stdout)
        mapping = json.loads((ROOT / "correspondence.json").read_text(encoding="utf-8"))
        self.assertEqual(mapping["schema"], "anvl-mechanized-correspondence/1")
        rows = mapping["rows"]
        self.assertEqual([row["theorem"] for row in rows], [f"T{i:02}" for i in range(1, 8)])
        self.assertTrue(all(row["python"] == row["source_rust"] == row["ssa_rust"] == row["lean"] for row in rows))
        self.assertTrue(all(row["omitted_concrete_fields"] for row in rows))
        abstract = canonical_abstract_rows()
        self.assertEqual(len(abstract), 72)
        expected = ["A|" + row for row in abstract] + [f"S|{row['theorem']}|{row['lean']}" for row in rows]
        self.assertEqual(result.stdout, "\n".join(expected) + "\n")
        frozen = json.loads((ROOT / "mechanization-results.json").read_text(encoding="utf-8"))
        self.assertEqual(hashlib.sha256(result.stdout.encode()).hexdigest(), frozen["crosschecks"]["canonical_sha256"])

    def test_03_all_frozen_mutations_are_rejected(self) -> None:
        source = MODEL.read_text(encoding="utf-8")
        controls = json.loads((ROOT / "preregistration.json").read_text(encoding="utf-8"))["negative_controls"]
        self.assertEqual(len(controls), 8)
        self.assertEqual(list(MUTATIONS), controls)
        self.assertEqual((LEAN / "lean-toolchain").read_text(encoding="utf-8").strip(), TOOLCHAIN)
        resolved = run_lean("--print-prefix")
        self.assertEqual(resolved.returncode, 0, resolved.stdout)
        self.assertEqual(len(resolved.stdout.splitlines()), 1, resolved.stdout)
        prefix = pathlib.Path(resolved.stdout.strip())
        self.assertTrue(prefix.is_absolute(), resolved.stdout)
        binary = prefix / "bin" / ("lean.exe" if os.name == "nt" else "lean")
        baseline = check_model(binary, "Baseline", source)
        self.assertEqual(baseline.returncode, 0, baseline.stdout)
        self.assertEqual(baseline.stdout.strip(), "", "unexpected baseline diagnostics")
        for identifier, (before, after) in MUTATIONS.items():
            with self.subTest(identifier=identifier):
                mutated = source.replace(before, after, 1)
                self.assertNotEqual(source, mutated, f"mutation anchor missing: {identifier}")
                require_proof_failure(identifier, check_model(binary, identifier[:3], mutated))


class BridgeControls(unittest.TestCase):
    def test_axiom_reports_cover_each_theorem(self) -> None:
        test = MechanizationTests().test_01_model_kernel_checks_without_escape_hatches
        names = [line.split()[-1] for line in (LEAN / "AxiomCheck.lean").read_text(encoding="utf-8").splitlines()
                 if line.startswith("#print axioms ")]
        for duplicate in (False, True):
            reports = names if not duplicate else names[:-1] + [names[0]]
            text = "".join(f"'{name}' does not depend on any axioms\n" for name in reports)
            with (self.subTest(duplicate=duplicate),
                  mock.patch(__name__ + ".run_lake", return_value=subprocess.CompletedProcess([], 0, "")),
                  mock.patch(__name__ + ".run_lean", return_value=subprocess.CompletedProcess([], 0, text))):
                with self.assertRaises(AssertionError) if duplicate else nullcontext():
                    test()

    def test_distinct_mutation_inputs(self) -> None:
        # Two pairs share theorem diagnostics. Check their edits independently.
        original = MODEL.read_text(encoding="utf-8").splitlines()
        expected = [(73, "panicked => true"), (95, "panicked => false"), (102, ":= completed"),
                    (102, ":= completed.reverse ++ completed.reverse"), (96, "resourceAbort => false"),
                    (109, ":= cursor + 1"), (145, "allocationRequested := true, responseConsumed := false }"),
                    (72, "returned => false")]
        prefix = subprocess.CompletedProcess([], 0, str(LEAN))
        with (mock.patch(__name__ + ".run_lean", return_value=prefix) as resolve,
              mock.patch(__name__ + ".check_model") as check):
            check.side_effect = [subprocess.CompletedProcess([], 0, "")] + [
                subprocess.CompletedProcess(["lean", "--json", f"M{i:02}.lean"], 1, json.dumps({
                    "severity": "error", "fileName": f"M{i:02}.lean", "pos": {"line": line}, "data": message,
                })) for i, (line, message) in enumerate([
                    (83, "Tactic 'contradiction' failed"), (100, "Tactic 'rfl' failed"),
                    (107, "Type mismatch"), (107, "Application type mismatch"),
                    (100, "Tactic 'rfl' failed"), (128, "Tactic 'rfl' failed"),
                    (152, "unsolved goals"), (79, "Type mismatch")], 1)]
            MechanizationTests().test_03_all_frozen_mutations_are_rejected()
        resolve.assert_called_once_with("--print-prefix")
        self.assertEqual(check.call_count, 9)
        self.assertEqual(check.call_args_list[0].args[-1].splitlines(), original)
        for i, (line, suffix) in enumerate(expected, 1):
            binary, name, source = check.call_args_list[i].args
            self.assertEqual(binary, LEAN / "bin" / ("lean.exe" if os.name == "nt" else "lean"))
            self.assertEqual(name, f"M{i:02}")
            changes = [n for n, (old, new) in enumerate(zip(original, source.splitlines(), strict=True), 1)
                       if old != new]
            self.assertEqual(changes, [line])
            self.assertTrue(source.splitlines()[line - 1].endswith(suffix), name)

    def test_infrastructure_failure_is_not_a_kill(self) -> None:
        # Exercise the real mutation test with no tool launches or filesystem writes.
        bad = subprocess.CompletedProcess([], 1, "lake: toolchain unavailable")
        clean = subprocess.CompletedProcess([], 0, "")
        test = MechanizationTests().test_03_all_frozen_mutations_are_rejected
        for baseline in (bad, clean):
            with (self.subTest(baseline=baseline.returncode),
                  mock.patch(__name__ + ".run_lean", return_value=subprocess.CompletedProcess([], 0, str(LEAN))),
                  mock.patch(__name__ + ".check_model", side_effect=[baseline] + [bad] * 8) as invoke):
                with self.assertRaises(AssertionError):
                    test()
                self.assertEqual(invoke.call_count, 1 if baseline is bad else 2)

    def test_only_intended_proof_rejections_count(self) -> None:
        issue = dict(fileName="M02.lean", severity="error",
                     pos={"line": 100}, data="Tactic 'rfl' failed")
        diagnostic = json.dumps(issue)
        args = ["lean", "--json", "M02.lean"]
        require_proof_failure("M02", subprocess.CompletedProcess(args, 1, diagnostic))
        with self.assertRaises(AssertionError):
            require_proof_failure("M05", subprocess.CompletedProcess(args, 1, diagnostic))
        for code, message in [
            (1, diagnostic + "\n" + diagnostic),
            (0, diagnostic), (2, diagnostic), (1, ""), (1, "lake: failed"),
            (1, json.dumps(dict(issue, pos={"line": 128}))),
            (1, json.dumps(dict(issue, fileName="Anvl/Other.lean"))),
            (1, json.dumps(dict(issue, fileName="M05.lean"))),
            (1, json.dumps(dict(issue, fileName="Other/M02.lean"))),
            (1, json.dumps(dict(issue, data="unexpected token"))),
            (1, json.dumps(dict(issue, data="Tactic 'contradiction' failed"))),
            (1, diagnostic + "\n" + json.dumps(dict(issue, data="unknown module"))),
        ]:
            with self.subTest(message=message, code=code), self.assertRaises(AssertionError):
                require_proof_failure("M02", subprocess.CompletedProcess(args, code, message))

    def test_crosscheck_exit_and_inventory(self) -> None:
        rows = json.loads((ROOT / "correspondence.json").read_text(encoding="utf-8"))["rows"]
        output = "".join(f"A|{row}\n" for row in canonical_abstract_rows())
        output += "".join(f"S|{row['theorem']}|{row['lean']}\n" for row in rows)
        frozen = json.loads((ROOT / "mechanization-results.json").read_text(encoding="utf-8"))
        self.assertEqual(hashlib.sha256(output.encode()).hexdigest(), frozen["crosschecks"]["canonical_sha256"])
        test = MechanizationTests().test_02_all_72_abstract_states_match_byte_for_byte
        for status, data in [(0, output), (1, output), (0, output.rsplit("S|", 1)[0]), (0, output + "\n")]:
            with (self.subTest(status=status, size=len(data)),
                  mock.patch(__name__ + ".run_lean", return_value=subprocess.CompletedProcess([], status, data)) as run):
                with self.assertRaises(AssertionError) if status or data != output else nullcontext():
                    test()
                run.assert_called_once_with("--run", "Crosscheck.lean")


if __name__ == "__main__":
    unittest.main(defaultTest=[
        "MechanizationTests.test_01_model_kernel_checks_without_escape_hatches",
        "MechanizationTests.test_02_all_72_abstract_states_match_byte_for_byte",
        "MechanizationTests.test_03_all_frozen_mutations_are_rejected",
        "BridgeControls",
    ])
