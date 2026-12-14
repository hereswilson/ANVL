"""Measure amortized Linux batch cost with a fresh isolated worker per request."""

import argparse
from pathlib import Path
import statistics
import struct
import subprocess
import tempfile
import time

import compare
import search
from session import installed


def cases(folder):
    for label, tool, argv, expected in compare.cases(folder):
        if tool == "anvl-wc":
            yield label, tool, argv[-1], expected
    for label, path, expected in search.cases(folder):
        yield label, "anvl-search", path, expected


def frame(body):
    return struct.pack("<I", len(body)) + body


def launch(exe, path, expected, size):
    reply = frame(expected) * size
    start = time.perf_counter_ns()
    try:
        # Charge one file read and one frame per request. Build the complete
        # input before launching so an idle supervisor cannot hide those costs.
        requests = b"".join(frame(path.read_bytes()) for _ in range(size))
        result = subprocess.run([exe, "--batch"], input=requests, capture_output=True,
                                timeout=30, env={"LC_ALL": "C", "PATH": "/no-toolchain"})
    except (OSError, subprocess.TimeoutExpired) as error:
        raise SystemExit(f"Cannot measure {exe} on {path.name}: {error}") from error
    elapsed = time.perf_counter_ns() - start
    if (result.returncode, result.stdout, result.stderr) != (0, reply, b""):
        raise SystemExit(f"{exe} failed on {size} × {path.name}, exit {result.returncode}, "
                         f"stdout={result.stdout[:256]!r}, stderr={result.stderr[:256]!r}")
    return elapsed


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, default=Path(__file__).resolve().parent)
    parser.add_argument("--session-pin", help="also measure sealed tools with this trusted manifest SHA-256")
    parser.add_argument("--batch-size", type=int, nargs="+", default=[1, 16],
                        help="requests per launcher, from 1 to 64 (default 1 16)")
    parser.add_argument("--samples", type=int, default=7)
    args = parser.parse_args(argv)
    if args.samples < 1 or not all(1 <= n <= 64 for n in args.batch_size):
        parser.error("use positive --samples and --batch-size values from 1 to 64")

    folder = args.bin_dir.resolve()
    tools = ["anvl-wc", "anvl-search"]
    print(f"{args.samples} batches after one warmup. Milliseconds per request averaged within "
          "each batch, including file reads, framing, launcher, workers and exit.")
    print("Session installation excluded. Use compare.py and search.py for the CLI gates.")
    print("       tool        case      mode  size  median ms     p95 ms")
    with installed(folder, args.session_pin, tools) as apps, tempfile.TemporaryDirectory() as tmp:
        for label, tool, path, expected in cases(Path(tmp)):
            modes = {"portable": folder / tool}
            if args.session_pin is not None:
                modes["sealed"] = apps[tool]
            times = {(mode, n): [] for mode in modes for n in args.batch_size}
            for i in range(-1, args.samples):
                for mode, size in compare.launch_order(times, max(0, i)):
                    ns = launch(modes[mode], path, expected, size)
                    if i >= 0:
                        times[mode, size].append(ns / size / 1e6)
            for (mode, size), values in times.items():
                median = statistics.median(values)
                p95 = sorted(values)[(95 * args.samples - 1) // 100]
                print(f"{tool:>11} {label:>11} {mode:>9} {size:5} {median:10.3f} {p95:10.3f}", flush=True)


if __name__ == "__main__":
    main()
