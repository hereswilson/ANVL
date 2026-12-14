"""Build and time Linux release executables from the checkout's basics benchmarks."""

import argparse
import json
import math
import os
from pathlib import Path
import signal
import statistics
import subprocess
import sys
import tempfile
import time

from compare import launch_order


BENCH = Path(__file__).resolve().parents[1] / "basics" / "bench"
FAILURES = (OSError, RuntimeError, subprocess.TimeoutExpired)


def invoke(command, timeout, expected=None):
    # Keep worker files inside the benchmark directory even on a timeout.
    env = None if expected is None else {
        "LC_ALL": "C", "PATH": "/no-toolchain", "TMPDIR": str(Path(command[0]).parent)
    }
    start = time.perf_counter_ns()
    with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          start_new_session=True, env=env) as child:
        try:
            stdout, stderr = child.communicate(timeout=timeout)
        except (subprocess.TimeoutExpired, KeyboardInterrupt):
            # The launcher may have started a separate CPU-bound worker.
            if os.name == "posix":
                os.killpg(child.pid, signal.SIGKILL)
            else:
                child.kill()
            raise
    elapsed = time.perf_counter_ns() - start
    if child.returncode:
        raise RuntimeError(f"exit {child.returncode}, stdout={stdout!r}, stderr={stderr!r}")
    if expected is not None and (stdout != expected or stderr):
        raise RuntimeError(f"expected {expected!r}, got stdout={stdout!r}, stderr={stderr!r}")
    return elapsed


def benchmark(folder, kernel, builds, args):
    name = kernel["name"]
    source = folder / f"{name}.anvl"
    text = (BENCH / "kernels" / name / source.name).read_text(encoding="utf-8")
    sizes = kernel["sizes"][args.size]
    arguments = [arg.format(**sizes) for arg in kernel["args"]]
    for key, value in sizes.items():
        text = text.replace("{{" + key + "}}", str(value))
    source.write_text(text, encoding="utf-8")
    checksum = kernel["expected"][args.size]
    expected = f"{checksum}\n".encode()

    # Drop a failed build and all its samples. Keep checking the other builds.
    binaries = {label: folder / f"{name}-{label}" for label in builds}
    times = {}
    for label, (cli, opt) in builds.items():
        try:
            invoke([cli, "build", source, "--native", "--release",
                    "--native-opt", opt, "-o", binaries[label]], 120)
            times[label] = []
        except FAILURES as error:
            print(f"{name} {label} {opt} build failed: {error}", file=sys.stderr)

    for i in range(-1, args.samples):
        if not times:
            break
        for label in launch_order(times, max(0, i)):
            try:
                elapsed = invoke([binaries[label], *arguments], args.timeout, expected)
                if i >= 0:
                    times[label].append(elapsed / 1e6)
            except FAILURES as error:
                stage = "warmup" if i == -1 else f"run {i + 1}"
                print(f"{name} {label} {builds[label][1]} {stage} failed: {error}", file=sys.stderr)
                del times[label]
    for label, samples in times.items():
        samples.sort()
        median = statistics.median(samples)
        p95, p99 = (samples[(p * len(samples) - 1) // 100] for p in (95, 99))
        print(f"{name:>10} {label:>9} {builds[label][1]:>5} {checksum:>17} "
              f"{median:10.3f} {p95:10.3f} {p99:10.3f}", flush=True)
    return len(times) == len(builds)


def main(argv=None):
    data = json.loads((BENCH / "bench.json").read_text(encoding="utf-8"))
    kernels = {kernel["name"]: kernel for kernel in data["kernels"]}
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--anvl", type=Path, required=True, help="current ANVL compiler")
    parser.add_argument("--native-opt", choices=["speed", "none"], default="speed")
    parser.add_argument("--baseline", type=Path, help="also compare a prior compiler")
    parser.add_argument("--baseline-opt", choices=["speed", "none"],
                        help="compare this optimization mode, using --anvl if --baseline is omitted")
    parser.add_argument("--size", choices=["small", "medium", "full"], default="small")
    parser.add_argument("--kernels", nargs="+", choices=list(kernels), default=list(kernels))
    parser.add_argument("--samples", type=int, default=6)
    parser.add_argument("--timeout", type=float, default=10, help="seconds per launch")
    args = parser.parse_args(argv)
    if args.samples < 1 or args.timeout <= 0 or not math.isfinite(args.timeout):
        parser.error("--samples and --timeout must be positive and finite")
    builds = {"current": (args.anvl.resolve(), args.native_opt)}
    if args.baseline or args.baseline_opt:
        builds["baseline"] = ((args.baseline or args.anvl).resolve(),
                              args.baseline_opt or args.native_opt)
    print(f"{args.size}, {args.samples} whole commands per build after one warmup. "
          "Times include startup and exclude compilation.")
    print("    kernel     build   opt          checksum  median ms     p95 ms     p99 ms")
    with tempfile.TemporaryDirectory() as directory:
        results = [benchmark(Path(directory), kernels[name], builds, args) for name in args.kernels]
    if not results or not all(results):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
