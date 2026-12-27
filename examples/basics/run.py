"""Run the ANVL basics corpus and compare each program with its expected answer.

Usage (from anywhere):
    python run.py [path-to-anvl-binary] [--dir programs] [--timeout SECONDS] [--compare-workers] [--compare-ssa] [--compare-lowered] [--compare-native [--llvm]] [--self-hosted]
    python run.py path-to-anvl-binary --verify-change BEFORE AFTER [--dir CORPUS] [--std] [--jobs N]

For a change, BEFORE's filename selects settled cases in expected.json beside
BEFORE or in CORPUS. Each "expect" applies to both versions unless the case
supplies a separate "expect_after" for the intended change. Both use literal
"args". Requested backends must confirm agreement on every executable case.
An ordinary corpus case can add "modules", a map of module names to files.
The JSON report covers only these checks. Exit 0 means all pairs
passed, 1 means an expectation failed, and 2 means verification was incomplete.

--dir picks a corpus folder (default: this folder, the feature probes;
"programs" holds the small real programs). The default binary is
../../target/debug/anvl(.exe), built with:
    cargo build --locked -p anvl-elaborate --features cli --bin anvl

Rules:
- value:  exit code 0 and stdout equals the expected value plus one LF
- panic:  exit 1, no stdout and an ANVL panic with the expected payload or variant
- reject: exit 1, no stdout and the expected admission diagnostic and location if specified
Provisional cases (unsettled syntax or display format) are reported separately
and never count as passes or failures of the language. A corpus without
settled cases exits 2.
"""
import argparse
import hashlib
import json
import math
import os
import re
import subprocess
import sys
import tempfile
import time
from collections import Counter
from contextlib import nullcontext
from itertools import islice
from pathlib import Path

HERE = Path(__file__).resolve().parent
BUDGET = "1000000,100000,256"
BUILT_BY_ANVL = "self-hosted: built by the compiler written in ANVL"
SSA_DISAGREEMENT = "reference and checked SSA execution disagree"


def default_binary() -> Path:
    exe = "anvl.exe" if sys.platform == "win32" else "anvl"
    return HERE.parent.parent / "target" / "debug" / exe


def check(case: dict, stdout: str, stderr: str, code: int) -> bool:
    kind, value = case["expect"]["kind"], case["expect"]["value"]
    if kind == "value":
        return code == 0 and stdout == value + "\n"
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


def run_workers(command, timeout, args=()):
    workers = max(2, getattr(os, "process_cpu_count", os.cpu_count)() or 1)
    serial = subprocess.run([*command, "--workers", "1", *args], capture_output=True, timeout=timeout)
    parallel = subprocess.run([*command, "--workers", str(workers), *args], capture_output=True, timeout=timeout)
    if (serial.returncode, serial.stdout, serial.stderr) != (parallel.returncode, parallel.stdout, parallel.stderr):
        return None
    return serial


def change_cases(manifest, filename):
    cases = json.loads(manifest)
    if not isinstance(cases, list):
        raise ValueError("expected.json must contain a list of cases")
    selected, skipped = [], 0
    for index, case in enumerate(cases, start=1):
        if not isinstance(case, dict) or not isinstance(case.get("file"), str):
            raise ValueError(f"case {index} needs a filename")
        if case["file"] != filename:
            continue
        if not isinstance(case.get("provisional", False), bool):
            raise ValueError(f"case {index} needs a boolean provisional flag")
        if case.get("provisional"):
            skipped += 1
            continue
        if not isinstance(case.get("args"), list) or not all(isinstance(a, str) for a in case["args"]):
            raise ValueError(f"case {index} needs a list of literal arguments")
        before = case.get("expect")
        after = case.get("expect_after", before)
        for expected in (before, after):
            if (not isinstance(expected, dict) or expected.get("kind") not in ("value", "reject", "panic")
                    or not isinstance(expected.get("value"), str)):
                raise ValueError(f"case {index} needs an explicit expected kind and value")
        selected.append((index, case["args"], before, after))
    if not selected:
        raise ValueError(f"no settled cases for {filename}")
    return selected, skipped


def run_change_case(options, engines, source, args, expected):
    command = [str(options.binary.resolve()), "run", str(source), "--admission-budget", BUDGET]
    command.extend(f"--compare-{name}" for name in engines)
    if options.llvm:
        command.append("--llvm")
    if options.std:
        command.append("--std")
    # A program argument resembling an ANVL flag must remain data.
    literal = ["--", *args]
    if options.compare_workers:
        result = run_workers(command, options.timeout, literal)
        if result is None:
            raise ValueError("worker exit status, stdout or stderr differs")
    else:
        result = subprocess.run([*command, *literal], capture_output=True, timeout=options.timeout)
    stdout, stderr = result.stdout.decode("utf-8"), result.stderr.decode("utf-8")
    if SSA_DISAGREEMENT in stderr:
        raise ValueError(SSA_DISAGREEMENT)
    # An unexpected early rejection is a failed expectation, not a missing execution.
    rejected = (result.returncode == 1 and not stdout and stderr and
                stderr.splitlines()[-1].startswith(("anvl: source admission failed:", "anvl: argument admission failed:")))
    for engine in engines:
        if engine == "ssa" and rejected:
            continue
        if (f"{engine} comparison failed:" in stderr
                or (expected["kind"] != "reject" and f"{engine}: matched" not in stderr.splitlines())):
            raise ValueError(f"{engine} comparison unavailable or failed. {stderr[-240:]}")
    if check({"expect": expected}, stdout, stderr, result.returncode):
        return {"status": "passed", "kind": expected["kind"]}
    return {"status": "failed", "expected": expected, "exit": result.returncode,
            "stdout": stdout[:240], "stderr": stderr[-240:]}


def run_change_cases(options, engines, sources, cases, rows):
    jobs = options.jobs or 1
    tasks = ((index, side, args, expected)
             for index, args, original, candidate in cases
             for side, expected in (("before", original), ("after", candidate)))

    def run(task):
        _, side, args, expected = task
        return run_change_case(options, engines, sources[side], args, expected)

    # Bound outstanding work too. Consume each batch in manifest order so
    # a faster failure cannot hide an earlier error or reorder the report.
    executor = nullcontext()
    if jobs > 1:
        from concurrent.futures import ThreadPoolExecutor
        executor = ThreadPoolExecutor(max_workers=jobs)
    with executor as pool:
        while batch := list(islice(tasks, jobs)):
            try:
                results = pool.map(run, batch) if pool else map(run, batch)
            except RuntimeError as error:
                raise ValueError(f"could not start verification jobs. {error}") from error
            for index, side, _, _ in batch:
                if side == "before":
                    rows.append({"case": index})
                try:
                    rows[-1][side] = next(results)
                except subprocess.TimeoutExpired as error:
                    raise ValueError(f"case {index} {side} timed out after {options.timeout:g}s") from error
                except ValueError as error:
                    raise ValueError(f"case {index} {side} failed to complete. {error}") from error


def verify_change(options):
    started = time.perf_counter()
    before, after = options.verify_change
    engines = ["ssa"] + [name for name in ("lowered", "native") if getattr(options, f"compare_{name}")]
    report = {"status": "incomplete", "file": before.name, "verified_cases": 0, "cases": [],
              "compare_workers": options.compare_workers, "compare_engines": engines, "std": options.std}
    try:
        if options.binary is None:
            raise ValueError("pass the freshly built ANVL binary for change verification")
        if not math.isfinite(options.timeout) or options.timeout <= 0:
            raise ValueError("timeout must be finite and positive")
        paths = {"before": before, "after": after, "binary": options.binary,
                 "manifest": (options.dir or before.parent) / "expected.json"}
        inputs = {name: path.read_bytes() for name, path in paths.items()}
        if inputs["before"] == inputs["after"]:
            raise ValueError("identical sources, no change to verify")
        report["sha256"] = {name: hashlib.sha256(data).hexdigest() for name, data in inputs.items()}
        cases, report["provisional_skipped"] = change_cases(inputs["manifest"], before.name)
        if (options.compare_ssa or options.compare_lowered or options.compare_native) and all(
                exp["kind"] == "reject" for _, _, a, b in cases for exp in (a, b)):
            raise ValueError("no executable cases for requested engine comparison")
        with tempfile.TemporaryDirectory() as folder:
            sources = {side: Path(folder) / f"{side}.anvl" for side in ("before", "after")}
            for side, path in sources.items():
                path.write_bytes(inputs[side])
            run_change_cases(options, engines, sources, cases, report["cases"])
        for name, path in paths.items():
            if path.read_bytes() != inputs[name]:
                raise ValueError(f"{name} changed during verification")
        report["verified_cases"] = sum(row["before"]["status"] == row["after"]["status"] == "passed"
                                       for row in report["cases"])
        report["status"] = "passed" if report["verified_cases"] == len(cases) else "failed"
    except (ValueError, OSError, OverflowError) as error:
        report["error"] = str(error)
    report["verification_seconds"] = time.perf_counter() - started
    print(json.dumps(report))
    return {"passed": 0, "failed": 1, "incomplete": 2}[report["status"]]


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", nargs="?", type=Path)
    parser.add_argument("--dir", type=Path, help="corpus folder containing expected.json")
    parser.add_argument("--verify-change", nargs=2, metavar=("BEFORE", "AFTER"), type=Path,
                        help="check both sources against settled cases for BEFORE, using expect_after for intentional changes")
    parser.add_argument("--std", action="store_true", help="include ANVL collection helpers for both versions")
    parser.add_argument("--jobs", type=int, choices=(1, 2, 4),
                        help="maximum concurrent before/after runs for --verify-change (default: 1)")
    parser.add_argument("--timeout", type=float, default=120.0, help="seconds per program")
    parser.add_argument("--compare-workers", action="store_true",
                        help="require byte-identical exit status, stdout and stderr with 1 and N workers")
    parser.add_argument("--compare-ssa", action="store_true",
                        help="require reference and SSA agreement (automatic for --verify-change and --compare-workers)")
    parser.add_argument("--compare-lowered", action="store_true",
                        help="compare the supported shared-lowering subset with SSA and report executable coverage")
    parser.add_argument("--compare-native", action="store_true",
                        help="compare opt-in native speed/none runs with SSA and report executable coverage")
    parser.add_argument("--llvm", action="store_true",
                        help="select the experimental hosted LLVM backend for --compare-native")
    parser.add_argument("--self-hosted", action="store_true",
                        help="let the compiler written in ANVL build each program, and report for how many it could")
    options = parser.parse_args()
    if options.self_hosted and (options.verify_change or options.compare_workers or options.compare_ssa
                                or options.compare_lowered or options.compare_native):
        parser.error("--self-hosted runs on its own, without a comparison")
    if options.llvm and not options.compare_native:
        parser.error("--llvm requires --compare-native")
    if options.verify_change:
        return verify_change(options)
    if options.compare_workers:
        options.compare_ssa = True
    if options.std:
        parser.error("--std requires --verify-change")
    if options.jobs is not None:
        parser.error("--jobs requires --verify-change")
    options.binary = options.binary or default_binary()
    options.dir = options.dir or HERE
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
    lowered_matches = native_matches = built_by_anvl = executable = 0
    for case in cases:
        command = [str(options.binary), "run", str(corpus / case["file"]),
                   "--admission-budget", BUDGET]
        if options.compare_ssa:
            command.append("--compare-ssa")
        if options.compare_lowered:
            command.append("--compare-lowered")
        if options.compare_native:
            command.append("--compare-native")
        if options.llvm:
            command.append("--llvm")
        if options.self_hosted:
            command.extend(["--native", "--self-hosted"])
        for name, file in case.get("modules", {}).items():
            command.extend(["--module", f"{name}={corpus / file}"])
        command.extend(case["args"])
        if case["expect"]["kind"] in ("value", "panic"):
            executable += 1
        try:
            if options.compare_workers:
                raw = run_workers(command, options.timeout)
                if raw is None:
                    print(f"WORKER-MISMATCH {case['file']}: exit status, stdout or stderr differs")
                    return 2
            else:
                raw = subprocess.run(command, capture_output=True, timeout=options.timeout)
            # Text mode would normalize CRLF even inside the returned value.
            result = subprocess.CompletedProcess(command, raw.returncode,
                                                 raw.stdout.decode("utf-8"), raw.stderr.decode("utf-8"))
        except subprocess.TimeoutExpired:
            outcome, detail = "TIMEOUT", f"no result after {options.timeout:g}s"
            ok = False
        else:
            combined = (result.stdout + result.stderr).strip()
            if SSA_DISAGREEMENT in result.stderr:
                print(f"SSA-MISMATCH {case['file']}: {result.stderr.strip()}")
                return 2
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
            if case["expect"]["kind"] in ("value", "panic") and BUILT_BY_ANVL in result.stderr.splitlines():
                built_by_anvl += 1
            ok = check(case, result.stdout, result.stderr, result.returncode)
            if not ok and result.returncode == 0 and case["expect"]["kind"] == "value":
                combined = f"expected {case['expect']['value']!r} + LF, got {result.stdout!r}"
            if options.compare_ssa and case["expect"]["kind"] in ("value", "panic") and ok:
                if "ssa: matched" not in result.stderr.splitlines():
                    ok = False
                    combined = "missing ssa: matched"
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
    if settled:
        print(f"\n{passed} of {settled} settled cases pass "
              f"({passed_by_kind['value']} values, {passed_by_kind['panic']} panics, {passed_by_kind['reject']} rejections); "
              f"{failures} fail, {timeouts} timed out; {provisional} provisional reported separately")
        status = 0 if passed == settled else 1
    else:
        print(f"\nScoreboard incomplete. Found no settled cases in {corpus} and reported {provisional} provisional.")
        status = 2
    if options.compare_lowered:
        print(f"{lowered_matches} of {executable} executable probes lowered and matching "
              "(settled and provisional; rejection probes excluded)")
    if options.compare_native:
        print(f"{native_matches} of {executable} executable probes native and matching "
              "(settled and provisional; rejection probes excluded)")
    if options.self_hosted:
        print(f"{built_by_anvl} of {executable} executable probes built by the compiler written in ANVL "
              "(settled and provisional; Rust built the others)")
    return status


if __name__ == "__main__":
    sys.exit(main())
