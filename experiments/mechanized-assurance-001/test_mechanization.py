from __future__ import annotations

import importlib.util
import itertools
import json
import os
import pathlib
import shutil
import subprocess
import tempfile
import unittest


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
        text=True,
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

    def test_02_all_72_abstract_states_match_byte_for_byte(self) -> None:
        result = run_lean("--run", "Crosscheck.lean")
        self.assertEqual(result.returncode, 0, result.stdout)
        actual = [line[2:] for line in result.stdout.splitlines() if line.startswith("A|")]
        self.assertEqual(actual, canonical_abstract_rows())

    def test_03_all_frozen_mutations_are_rejected(self) -> None:
        source = MODEL.read_text(encoding="utf-8")
        for identifier, (before, after) in MUTATIONS.items():
            with self.subTest(identifier=identifier), tempfile.TemporaryDirectory() as directory:
                target = pathlib.Path(directory) / "lean"
                shutil.copytree(LEAN, target)
                mutated = source.replace(before, after, 1)
                self.assertNotEqual(source, mutated, f"mutation anchor missing: {identifier}")
                (target / "Anvl" / "MechanizedAssurance.lean").write_text(mutated, encoding="utf-8")
                result = run_lean("Anvl/MechanizedAssurance.lean", cwd=target)
                self.assertNotEqual(result.returncode, 0, f"mutation survived: {identifier}\n{result.stdout}")

    def test_04_selected_m1f_correspondence_is_explicit(self) -> None:
        mapping = json.loads((ROOT / "correspondence.json").read_text(encoding="utf-8"))
        self.assertEqual(mapping["schema"], "anvl-mechanized-correspondence/1")
        self.assertEqual({row["theorem"] for row in mapping["rows"]}, {f"T{index:02}" for index in range(1, 8)})
        self.assertTrue(all(row["python"] == row["source_rust"] == row["ssa_rust"] == row["lean"] for row in mapping["rows"]))
        self.assertTrue(all(row["omitted_concrete_fields"] for row in mapping["rows"]))
        result = run_lean("--run", "Crosscheck.lean")
        self.assertEqual(result.returncode, 0, result.stdout)
        actual = dict(line[2:].split("|", 1) for line in result.stdout.splitlines() if line.startswith("S|"))
        expected = {row["theorem"]: row["lean"] for row in mapping["rows"]}
        self.assertEqual(actual, expected)


if __name__ == "__main__":
    unittest.main()
