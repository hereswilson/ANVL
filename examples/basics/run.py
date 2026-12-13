"""Run the ANVL basics corpus and compare each program with its expected answer.

Usage (from anywhere):
    python run.py [path-to-anvl-binary] [--dir programs] [--timeout SECONDS] [--compare-workers] [--compare-lowered] [--compare-native [--llvm]]

--dir picks a corpus folder (default: this folder, the feature probes;
"programs" holds the small real programs). The default binary is
../../target/debug/anvl(.exe), built with:
    cargo build --locked -p anvl-elaborate --features cli --bin anvl

Rules:
- value:  exit code 0 and stdout equals the expected value
- panic:  exit 1, no stdout and an ANVL panic with the expected payload or variant
- reject: exit 1, no stdout and the expected admission diagnostic and location if specified
Provisional cases (unsettled syntax or display format) are reported separately
and never count as passes or failures of the language.
"""
import argparse
import json
import os
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
BUDGET = "1000000,100000,256"


def default_binary() -> Path:
    exe = "anvl.exe" if sys.platform == "win32" else "anvl"
    return HERE.parent.parent / "target" / "debug" / exe


def check(case: dict, stdout: str, stderr: str, code: int) -> bool:
    kind, value = case["expect"]["kind"], case["expect"]["value"]
    if kind == "value":
        return code == 0 and stdout.strip() == value
    if code != 1 or stdout or not stderr:
        return False
    # Profiling and engine comparison messages can precede the CLI's final error.
    error = stderr.splitlines()[-1]
    if kind == "panic":
        return re.fullmatch(r"anvl: program panicked: " + re.escape(value)
                            + r"(?: \{.*\})?(?: in .+)?", error) is not None
    if kind == "reject":
        if value == "argument admission failed":
            return error.startswith("anvl: argument admission failed: ")
        match = re.fullmatch(r"anvl: source admission failed: .+?:(\d+:\d+): ([A-Z]+\d+): (.*)", error)
        if not match:
            return False
        position, diagnostic, message = match.groups()
        if value in (diagnostic, f"{position}: {diagnostic}"):
            return True
        # Some provisional probes specify a diagnostic family or a phrase.
        if not case.get("provisional"):
            return False
        if re.fullmatch(r"[A-Z]+\d{1,3}", value):
            return diagnostic.startswith(value)
        return value.islower() and value in message
    raise ValueError(f"unknown expectation kind: {kind}")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", nargs="?", type=Path, default=default_binary())
    parser.add_argument("--dir", type=Path, default=HERE, help="corpus folder containing expected.json")
    parser.add_argument("--timeout", type=float, default=120.0, help="seconds per program")
    parser.add_argument("--compare-workers", action="store_true",
                        help="require byte-identical exit status, stdout and stderr with 1 and N workers")
    parser.add_argument("--compare-lowered", action="store_true",
                        help="compare the supported shared-lowering subset with SSA and report executable coverage")
    parser.add_argument("--compare-native", action="store_true",
                        help="compare opt-in native speed/none runs with SSA and report executable coverage")
    parser.add_argument("--llvm", action="store_true",
                        help="select the experimental hosted LLVM backend for --compare-native")
    options = parser.parse_args()
    if options.llvm and not options.compare_native:
        parser.error("--llvm requires --compare-native")
    if not options.binary.exists():
        print(f"anvl binary not found: {options.binary}")
        return 2

    corpus = options.dir if options.dir.is_absolute() else (Path.cwd() / options.dir)
    if not (corpus / "expected.json").exists():
        corpus = HERE / options.dir
    cases = json.loads((corpus / "expected.json").read_text(encoding="utf-8"))
    if not cases:
        print(f"empty corpus: {corpus}")
        return 2
    passed_by_kind: Counter = Counter()
    failures = timeouts = provisional = 0
    lowered_matches = native_matches = executable = 0
    for case in cases:
        command = [str(options.binary), "run", str(corpus / case["file"]),
                   "--admission-budget", BUDGET]
        if options.compare_lowered:
            command.append("--compare-lowered")
        if options.compare_native:
            command.append("--compare-native")
        if options.llvm:
            command.append("--llvm")
        command.extend(case["args"])
        if case["expect"]["kind"] in ("value", "panic"):
            executable += 1
        try:
            if options.compare_workers:
                workers = max(2, getattr(os, "process_cpu_count", os.cpu_count)() or 1)
                serial = subprocess.run([*command, "--workers", "1"], capture_output=True, timeout=options.timeout)
                parallel = subprocess.run([*command, "--workers", str(workers)], capture_output=True, timeout=options.timeout)
                if (serial.returncode, serial.stdout, serial.stderr) != (parallel.returncode, parallel.stdout, parallel.stderr):
                    print(f"WORKER-MISMATCH {case['file']}: exit status, stdout or stderr differs")
                    return 2
                result = subprocess.CompletedProcess(command, serial.returncode,
                                                     serial.stdout.decode("utf-8"), serial.stderr.decode("utf-8"))
            else:
                result = subprocess.run(command, capture_output=True, text=True, timeout=options.timeout)
        except subprocess.TimeoutExpired:
            outcome, detail = "TIMEOUT", f"no result after {options.timeout:g}s"
            ok = False
        else:
            combined = (result.stdout + result.stderr).strip()
            if options.compare_lowered and "lowered comparison failed:" in result.stderr:
                print(f"LOWERED-MISMATCH {case['file']}: {result.stderr.strip()}")
                return 2
            if options.compare_native and "native comparison failed:" in result.stderr:
                print(f"NATIVE-MISMATCH {case['file']}: {result.stderr.strip()}")
                return 2
            if (options.compare_lowered and case["expect"]["kind"] in ("value", "panic")
                    and "lowered: matched" in result.stderr.splitlines()):
                lowered_matches += 1
            if (options.compare_native and case["expect"]["kind"] in ("value", "panic")
                    and "native: matched" in result.stderr.splitlines()):
                native_matches += 1
            ok = check(case, result.stdout, result.stderr, result.returncode)
            if options.llvm and case["expect"]["kind"] in ("value", "panic"):
                ok = ok and "native: matched" in result.stderr.splitlines()
            outcome = "PASS" if ok else "FAIL"
            detail = "" if ok else (combined.splitlines()[0][:110] if combined else "(no output)") + f" [exit {result.returncode}]"
        if case.get("provisional"):
            provisional += 1
            outcome = f"PROV-{outcome}"
        elif ok:
            passed_by_kind[case["expect"]["kind"]] += 1
        elif outcome == "TIMEOUT":
            timeouts += 1
        else:
            failures += 1
        print(f"{outcome:<13} {case['file']}" + (f"  {detail}" if detail else ""))

    settled = len(cases) - provisional
    passed = sum(passed_by_kind.values())
    print(f"\n{passed} of {settled} settled cases pass "
          f"({passed_by_kind['value']} values, {passed_by_kind['panic']} panics, {passed_by_kind['reject']} rejections); "
          f"{failures} fail, {timeouts} timed out; {provisional} provisional reported separately")
    if options.compare_lowered:
        print(f"{lowered_matches} of {executable} executable probes lowered and matching "
              "(settled and provisional; rejection probes excluded)")
    if options.compare_native:
        print(f"{native_matches} of {executable} executable probes native and matching "
              "(settled and provisional; rejection probes excluded)")
    return 0 if passed == settled else 1


if __name__ == "__main__":
    sys.exit(main())
