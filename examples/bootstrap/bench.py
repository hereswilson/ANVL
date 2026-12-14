"""Compare Linux CLI latency on identical source files and exact outputs."""

import argparse
from pathlib import Path
import statistics
import subprocess
import tempfile
import time


def measure(command, expected):
    start = time.perf_counter_ns()
    result = subprocess.run(command, capture_output=True, check=True)
    elapsed = (time.perf_counter_ns() - start) / 1e6
    if result.stdout != expected:
        raise ValueError(f"output mismatch from {command}")
    return elapsed


def peak_rss(command, expected):
    # A child of Python can inherit its parent's high-water RSS before exec.
    # Use GNU time as the small parent on separate, untimed launches.
    with tempfile.TemporaryDirectory() as directory:
        report = Path(directory) / "rss"
        measure(["/usr/bin/time", "-o", report, "-f", "%M", *command], expected)
        return int(report.read_text(encoding="ascii"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("scan", "values", "parse"))
    parser.add_argument("sources", type=Path, nargs="+")
    parser.add_argument("--rust", required=True, type=Path)
    parser.add_argument("--native", required=True, type=Path)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--runs", type=int, default=21)
    args = parser.parse_args()
    if args.runs < 1:
        parser.error("--runs must be positive")
    for source in args.sources:
        rust = [args.rust.resolve(), args.mode, source]
        expected = subprocess.check_output(rust)
        commands = [("Rust", rust, expected),
                    ("ANVL", [args.native.resolve(), "--input", source], expected + b"\n")]
        if args.baseline:
            commands.append(("before", [args.baseline.resolve(), "--input", source],
                             expected + b"\n"))
        samples = {name: [] for name, _, _ in commands}
        # Warm each program with the memory samples, then rotate timing order.
        rss = {name: max(peak_rss(command, output) for _ in range(3))
               for name, command, output in commands}
        for _ in range(args.runs):
            for name, command, output in commands:
                samples[name].append(measure(command, output))
            commands.append(commands.pop(0))
        print(f"{args.mode} {source} ({source.stat().st_size} bytes, {args.runs} runs)")
        for name, ms in samples.items():
            p95 = sorted(ms)[(95 * len(ms) - 1) // 100]
            print(f"{name:7} median {statistics.median(ms):8.3f} ms"
                  f"   p95 {p95:8.3f} ms   peak RSS {rss[name]:7} KiB", flush=True)


if __name__ == "__main__":
    main()
