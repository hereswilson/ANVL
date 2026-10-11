"""B10 bounded diagnostic attribution for the already approved Lean mutations."""
from __future__ import annotations
import argparse
import hashlib
import importlib.util
import json
import pathlib
import subprocess
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
MODEL = ROOT / "experiments/mechanized-assurance-001/lean/Anvl/MechanizedAssurance.lean"
MUTATOR = ROOT / "experiments/mechanized-assurance-001/test_mechanization.py"
MODEL_HASH = "98a9ccf5b49fa1c1ee34e2ff1c5c5d0509632592552bd9afda9bef061e033245"
LEAN_HASH = "af49bacfabaa1fea71332ca0feae0fa1a60912219d5902291adc79f905bffb8d"
THEOREMS = [
    "ensures_iff_normal_result",
    "complete_outcomes_commit_active_inout",
    "panic_cleanup_reverse_exactly_once",
    "panic_cleanup_reverse_exactly_once",
    "complete_outcomes_commit_active_inout",
    "host_mismatch_preserves_cursor",
    "capacity_overflow_precedes_allocation",
    "ensures_iff_normal_result",
]

def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()

def proof_failure(exit_code: int, output: str, interval: tuple[int, int]) -> bool:
    if exit_code != 1 or not output.strip():
        return False
    for line in output.splitlines():
        try:
            row = json.loads(line)
            number = row["pos"]["line"]
            data = row["data"]
            if (row["severity"] != "error" or row["fileName"] != "<stdin>"
                    or type(number) is not int or not interval[0] <= number < interval[1]
                    or not isinstance(data, str)):
                return False
            if not (data.startswith("unsolved goals") or data.startswith("Type mismatch")
                    or data.startswith("Application type mismatch")
                    or (data.startswith("Tactic `") and "` failed" in data)):
                return False
        except (ValueError, TypeError, KeyError):
            return False
    return True

def bound_failure(exit_code: int, output: str, interval: tuple[int, int],
                  candidate: bytes, expected: bytes) -> bool:
    return candidate == expected and proof_failure(exit_code, output, interval)

def message(data="unsolved goals", line=12, severity="error"):
    return json.dumps({"severity": severity, "data": data, "pos": {"line": line, "column": 0},
                       "fileName": "<stdin>"})

class ClassificationTests(unittest.TestCase):
    def test_intended_proof_failure(self):
        for text in ("unsolved goals\nx : Nat\n⊢ False", "Tactic `rfl` failed", "Type mismatch", "Application type mismatch: The argument\n  rfl"):
            self.assertTrue(proof_failure(1, message(text), (10, 20)))

    def test_setup_syntax_empty_mixed_or_success_are_not_kills(self):
        for code, output in [
            (1, ""), (1, "missing executable"), (0, message()), (2, message()),
            (1, message("unknown module prefix 'Missing'")),
            (1, message("unexpected token")),
            (1, message() + "\n" + message("unknown module prefix 'Missing'", 1)),
            (1, message() + "\nnot json"),
            (1, message(severity="warning")),
        ]:
            self.assertFalse(proof_failure(code, output, (10, 20)), (code, output))

    def test_wrong_theorem_and_malformed_message_are_not_kills(self):
        for output in (message(line=9), message(line=20), "{}", "[]",
                       message().replace('"<stdin>"', '"other.lean"'),
                       message().replace('"line": 12', '"line": true')):
            self.assertFalse(proof_failure(1, output, (10, 20)), output)

    def test_binding_keeps_attribution_separate(self):
        output = message()
        self.assertTrue(proof_failure(1, output, (10, 20)))
        self.assertTrue(bound_failure(1, output, (10, 20), b"expected", b"expected"))
        self.assertFalse(bound_failure(1, output, (10, 20), b"changed", b"expected"))

def interval_for(source: str, theorem: str) -> tuple[int, int]:
    lines = source.splitlines()
    start = next(i for i, line in enumerate(lines, 1) if line.startswith("theorem " + theorem + " "))
    end = next((i for i in range(start + 1, len(lines) + 1)
                if lines[i-1].startswith(("def ", "theorem ", "inductive ", "structure ", "end "))), len(lines)+1)
    return start, end

def run_campaign(lean: pathlib.Path):
    model = MODEL.read_bytes()
    if (digest(model) != MODEL_HASH or digest(lean.read_bytes()) != LEAN_HASH
            or digest(MUTATOR.read_bytes()) != "2d152ed0eced08d6e40f33c17f13333d9f03268b6cfea0ff81ffb87afd6ca1d0"):
        raise ValueError("unreviewed model/tool")
    version = subprocess.run([str(lean), "--version"], capture_output=True, text=True, timeout=60, check=True)
    if "4.33.1" not in version.stdout or "819816b2e0a3bf405af45ae5c7af2491d8f5bee6" not in version.stdout:
        raise ValueError("wrong tool version")
    spec = importlib.util.spec_from_file_location("frozen_mutations", MUTATOR)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    source = model.decode("utf-8")
    candidates = [("baseline", source, (0, 0), False)]
    for (name, (before, after)), theorem in zip(module.MUTATIONS.items(), THEOREMS, strict=True):
        if before not in source:
            raise ValueError("missing mutation anchor")
        candidates.append((name, source.replace(before, after, 1), interval_for(source, theorem), True))
    candidates.extend([
        ("bad_import", source.replace("import Std", "import B10MissingModule", 1), (10, 20), False),
        ("bad_syntax", source + "\ndef :=\n", (10, 20), False),
    ])
    print("TOOL " + version.stdout.strip())
    for name, text, interval, expected in candidates:
        result = subprocess.run([str(lean), "--stdin", "--json", "-M512"], input=text, text=True,
                                encoding="utf-8", capture_output=True, timeout=60, check=False)
        output = result.stdout + result.stderr
        if len(output.encode("utf-8")) > 131072:
            raise ValueError("output bound")
        a = result.returncode != 0
        b = proof_failure(result.returncode, output, interval)
        c = bound_failure(result.returncode, output, interval, text.encode(), text.encode())
        print(json.dumps({"id": name, "exit": result.returncode, "interval": interval,
                          "candidate_sha256": digest(text.encode()), "A": a, "B": b, "C": c,
                          "stdout": result.stdout, "stderr": result.stderr}, ensure_ascii=True), flush=True)
        if name == "baseline":
            assert result.returncode == 0 and not output.strip(), "baseline must compile cleanly"
        assert b == c == expected, name
        if expected:
            changed = text.encode() + b"\n-- changed attribution\n"
            assert not bound_failure(result.returncode, output, interval, changed, text.encode())
    print("PASS: baseline, eight attributed proof failures, two rejected setup failures; changed-source attribution rejected for all eight.")
    assert digest(MODEL.read_bytes()) == MODEL_HASH

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--run", type=pathlib.Path)
    args = parser.parse_args()
    if args.run:
        run_campaign(args.run)
    else:
        unittest.main(argv=[__file__])
