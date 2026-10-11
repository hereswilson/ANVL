"""Bounded prototype runner/checker. No production/profile changes or winner adoption."""
import argparse
import csv
import hashlib
import itertools
import json
from pathlib import Path
import shutil
import statistics
import subprocess
import sys

LENGTHS = (16, 256, 4096, 65536)
WORKLOADS = ("read1", "read32", "write_read32")
FIELDS = ("length", "block", "order", "mask", "ns", "requested_bytes", "peak_extra_bytes",
          "resident_payload_bytes", "logical_bytes", "logical_elements", "checksum")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def check(rows):
    expected = set(itertools.product(("hot", "cold"), LENGTHS, WORKLOADS, range(1, 8), range(8)))
    seen = set()
    blocks = {}
    for row in rows:
        key = tuple(row[k] for k in ("phase", "length", "workload", "block", "mask"))
        require(key in expected and key not in seen, "unexpected/duplicate cell")
        seen.add(key)
        n = row["length"]
        reads = 1 if row["workload"] == "read1" else 32
        # Independent integer oracle; mutation reads immediately see each written byte.
        checksum = (sum(7 * i % 251 for i in range(reads)) if row["workload"] == "write_read32"
                    else sum((17 * i % n) % 251 for i in range(reads)))
        require(row["checksum"] == checksum, "wrong literal checksum")
        require(row["logical_bytes"] == reads * n and row["logical_elements"] == reads * (n + 1), "wrong logical work")
        require(row["resident_payload_bytes"] == n * (1 if row["mask"] & 4 else 96), "wrong frozen x64 layout")
        # Coarse clocks can report0 for tiny packed reads: censored, not zero cost.
        require(row["ns"] >= 0 and row["requested_bytes"] >= 0 and row["peak_extra_bytes"] >= 0, "invalid measurement")
        require(0 <= row["order"] < 8, "wrong order")
        blocks.setdefault(key[:-1], []).append(row["order"])
    require(seen == expected, "incomplete factorial")
    require(all(sorted(order) == list(range(8)) for order in blocks.values()), "incomplete order block")


def summarize(rows):
    check(rows)
    cells = []
    effects = []
    for phase, n, workload in itertools.product(("hot", "cold"), LENGTHS, WORKLOADS):
        group = [r for r in rows if (r["phase"], r["length"], r["workload"]) == (phase, n, workload)]
        for mask in range(8):
            samples = [r for r in group if r["mask"] == mask]
            allocations = {(r["requested_bytes"], r["peak_extra_bytes"], r["resident_payload_bytes"]) for r in samples}
            require(len(allocations) == 1, "allocation counts vary; investigate")
            requested, peak, resident = allocations.pop()
            times = [r["ns"] for r in samples]
            cells.append(dict(phase=phase, length=n, workload=workload, mask=mask,
                              median_ns=statistics.median(times), min_ns=min(times), max_ns=max(times), zero_duration_samples=times.count(0),
                              requested_bytes=requested, peak_extra_bytes=peak, resident_payload_bytes=resident))
        for term in range(1, 8):
            contrasts = []
            allocation_contrasts = []
            for block in range(1, 8):
                block_rows = [r for r in group if r["block"] == block]
                def sign(mask):
                    return (-1) ** sum(1 for bit in (1, 2, 4) if term & bit and not mask & bit)
                # Standard factorial effect: positive-product mean minus negative-product mean.
                contrasts.append(sum(sign(r["mask"]) * r["ns"] for r in block_rows) / 4)
                allocation_contrasts.append(sum(sign(r["mask"]) * r["requested_bytes"] for r in block_rows) / 4)
            effects.append(dict(phase=phase, length=n, workload=workload, term=term,
                                median_contrast_ns=statistics.median(contrasts), min_contrast_ns=min(contrasts),
                                max_contrast_ns=max(contrasts), requested_bytes_contrast=statistics.median(allocation_contrasts)))
    return dict(cells=cells, effects=effects, timing_limit="Zero samples are below clock resolution, not zero cost. Do not rank sub-microsecond cells precisely; contrasts are screening, not confidence intervals.")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--cargo", default="cargo")
    parser.add_argument("--evidence", type=Path, required=True)
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[3]
    root = args.evidence.resolve()
    host = "windows" if sys.platform == "win32" else "linux"
    dest = root / host
    dest.mkdir(parents=True, exist_ok=False)
    archive = root / "inputs"
    archive.mkdir(exist_ok=True)
    paths = [p for p in (repo / "crates").rglob("*") if p.suffix in (".rs", ".toml")]
    paths += [p for p in (repo / "spec").rglob("*") if p.is_file()]
    paths += [repo / n for n in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml",
                                 "experiments/log-cli-001/live-cli/buffer-ablation-plan.json")]
    paths += [Path(__file__).resolve()]
    sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
    inputs = {}
    for i, path in enumerate(sorted(set(paths), key=lambda p: p.relative_to(repo).as_posix())):
        name = path.relative_to(repo).as_posix()
        digest = sha(path)
        saved = f"{i}-{path.name}"
        if (archive / saved).exists() and sha(archive / saved) != digest:
            saved = f"{digest}-{path.name}"
        if (archive / saved).exists():
            require(sha(archive / saved) == digest, f"changed common input:{name}")
        else:
            shutil.copyfile(path, archive / saved)
        inputs[name] = dict(sha256=digest, archive=saved)
    (dest / "inputs.json").write_text(json.dumps(inputs, indent=2) + "\n")
    commands = []
    def run(log, argv):
        done = subprocess.run(argv, cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=180)
        (dest / log).write_bytes(done.stdout)
        commands.append(dict(argv=argv, exit_code=done.returncode, log=log, sha256=sha(dest / log)))
        (dest / "commands.json").write_text(json.dumps(commands, indent=2) + "\n")
        print(log, "exit", done.returncode, flush=True)
        if done.returncode:
            print(done.stdout.decode(errors="replace"))
            raise RuntimeError("command failed; preserved log, stop batch")
        return done.stdout
    def build(kind):
        argv = [args.cargo, kind, "--release", "--locked", "--offline", "-p", "anvl-elaborate", "--example", "ablate_buffer_metadata", "--message-format=json"]
        if kind == "test":
            argv += ["--no-run"]
        output = run(kind + ".log", argv)
        binaries = []
        for line in output.splitlines():
            try:
                record = json.loads(line)
            except ValueError:
                continue
            if record.get("reason") == "compiler-artifact" and record.get("executable") and record["target"]["name"] == "ablate_buffer_metadata":
                binaries.append(Path(record["executable"]))
        require(len(binaries) == 1, "ambiguous executable")
        binary = dest / (kind + (".exe" if host == "windows" else ""))
        shutil.copy2(binaries[0], binary)
        return binary
    test = build("test")
    run("tests.log", [str(test), "--include-ignored", "--nocapture", "--test-threads=1"])
    run("clippy.log", [args.cargo, "clippy", "--release", "--locked", "--offline", "-p", "anvl-elaborate", "--example", "ablate_buffer_metadata", "--no-deps", "--", "-D", "warnings"])
    binary = build("build")
    raw = run("samples.csv", [str(binary)])
    rows = [{**row, **{key: int(row[key]) for key in FIELDS}} for row in csv.DictReader(raw.decode().splitlines())]
    summary = summarize(rows)
    bad_checksum = [dict(row) for row in rows]
    bad_checksum[0]["checksum"] += 1
    for fault in (rows[:-1], bad_checksum):
        try:
            check(fault)
        except ValueError:
            continue
        raise AssertionError("checker accepted fault")
    for name, binding in inputs.items():
        require(sha(repo / name) == binding["sha256"], f"source changed during run:{name}")
    (dest / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    receipt = dict(scope="Private buffer prototype; not production ANVL speedup or storage adoption",
                   host=host, inputs=inputs, commands=commands, binary_sha256=sha(binary), test_binary_sha256=sha(test),
                   summary_sha256=sha(dest / "summary.json"), samples=len(rows), cells=len(summary["cells"]),
                   checker_faults=["missing factorial cell", "wrong literal checksum"])
    (dest / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps({"samples": len(rows), "cells": len(summary["cells"]), "large_read32": [r for r in summary["cells"] if r["length"] == 65536 and r["workload"] == "read32"]}, indent=2))


if __name__ == "__main__":
    main()
