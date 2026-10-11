"""Run after builds/gates stop; source-comparison-plan.md defines the scope."""
import hashlib
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import sys
import time


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def execute(arguments):
    started = time.perf_counter_ns()
    result = subprocess.run(arguments, capture_output=True, timeout=30,
                            creationflags=subprocess.CREATE_NO_WINDOW if os.name == "nt" else 0)
    elapsed = time.perf_counter_ns() - started
    assert result.returncode == 0, (arguments, result.returncode, result.stderr)
    assert not result.stderr, result.stderr
    return elapsed, result.stdout.decode().strip()


if __name__ == "__main__":
    repo = Path(__file__).resolve().parents[2]
    cli, packager = [Path(value).resolve(strict=True) for value in sys.argv[1:3]]
    output = Path(sys.argv[3]).resolve()
    assert output.is_relative_to(repo / "target"), "Output must be beneath repository target"
    output.mkdir()  # Refuse reuse; preserve every earlier capture.
    baseline = repo / "examples/telemetry-validation/validator.anvl"
    compact = output / "compact.anvl"
    compact.write_bytes(b" ".join(baseline.read_bytes().split()))
    assert compact.stat().st_size == 348
    sources = {"baseline": baseline, "compact": compact,
               "inline": repo / "experiments/delivery-closure-001/telemetry-inline.anvl"}
    artifacts, samples = {}, []
    for name, source in sources.items():
        directory = output / name
        execute([str(packager), "component", str(source), str(directory),
                 "--admission-budget", "100000,10000,128"])
        artifacts[name] = {"source_bytes": source.stat().st_size, "source_sha256": digest(source),
                           "directory": str(directory)}
        for role in ("semantic_core", "payload"):
            artifacts[name][role] = {"bytes": (directory / role).stat().st_size,
                                     "sha256": digest(directory / role)}
    assert artifacts["baseline"]["semantic_core"] == artifacts["compact"]["semantic_core"]
    # Component export names bind entry identity, which includes source provenance.
    assert artifacts["baseline"]["payload"]["bytes"] == artifacts["compact"]["payload"]["bytes"]
    for command, expected, arguments in (("check", "checked: main", []),
                                         ("run", "0", ["42", "10", "100", "true", "true"])):
        for repetition in range(6):  # One warmup, then five interleaved repetitions.
            for name, source in sources.items():
                elapsed, stdout = execute([str(cli), command, str(source), *arguments])
                assert stdout == expected, (name, command, stdout)
                if repetition:
                    samples.append({"candidate": name, "command": command,
                                    "repetition": repetition, "wall_ns": elapsed})
    summary = {}
    for name in sources:
        summary[name] = {}
        for command in ("check", "run"):
            values = [row["wall_ns"] for row in samples
                      if row["candidate"] == name and row["command"] == command]
            assert len(values) == 5
            summary[name][command] = {"median_ns": statistics.median(values),
                                       "minimum_ns": min(values), "maximum_ns": max(values)}
    print(json.dumps({"platform": platform.platform(), "python": sys.version,
                      "cli_sha256": digest(cli), "packager_sha256": digest(packager),
                      "script_sha256": digest(Path(__file__)), "artifacts": artifacts,
                      "samples": samples, "summary": summary,
                      "scope": "Parent-observed process wall time including startup, source read and compilation; run also executes reference and SSA. Not isolated guest execution or a performance ranking.",
                      "token_counts": None}, indent=2))
