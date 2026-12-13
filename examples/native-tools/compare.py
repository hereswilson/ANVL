"""Check and time complete Linux launches of ANVL's three native tools."""

import argparse
from pathlib import Path
import statistics
import subprocess
import tempfile
import time

# Only the generated word-count fixtures are compared with awk. They use
# ASCII, space/tab field separators, and LF after every record.
AWK = (r'{ b += length($0) + 1; w += NF } '
       r'END { printf "Counts { bytes: %d, scalars: %d, words: %d }\n", b, b, w }')


def cases(folder):
    for size in (0, 4096, 65536):
        path = folder / f"words-{size}.txt"
        path.write_bytes(b"one two\n" * (size // 8))
        expected = f"Counts {{ bytes: {size}, scalars: {size}, words: {size // 4} }}\n"
        yield f"{size} B", "anvl-wc", ["--input", path], expected.encode()
    path = folder / "varied.txt"
    path.write_bytes(b" a\tbc  d \n\n" * 5000)
    expected = b"Counts { bytes: 55000, scalars: 55000, words: 15000 }\n"
    yield "varied", "anvl-wc", ["--input", path], expected

    # Each group of four sums to 47. Both encodings fit the 4096-byte limit.
    rows = [b"12", b"-7", b"0", b"42"] * 256
    stats = b"Stats { count: 1024, min: -7, max: 42, sum: 12032 }\n"
    for ext, data in [
        ("csv", b"\r\n".join(rows) + b"\r\n"),
        ("json", b"[" + b",".join(rows) + b"]"),
    ]:
        path = folder / f"values.{ext}"
        path.write_bytes(data)
        yield ext, "anvl-stats", ["--unwrap", "--input", path], stats

    yield "precedence", "anvl-calc", ["--unwrap", "--", "12+3*(4-1)"], b"21\n"
    yield "division", "anvl-calc", ["--unwrap", "--", "-17/3 + 2*7"], b"9\n"


def checked_run(command, expected):
    start = time.perf_counter_ns()
    try:
        result = subprocess.run(command, capture_output=True, timeout=15,
                                env={"LC_ALL": "C", "PATH": "/no-toolchain"})
    except (OSError, subprocess.TimeoutExpired) as error:
        raise SystemExit(f"Cannot run {command[0]}: {error}") from error
    ms = (time.perf_counter_ns() - start) / 1_000_000
    if result.returncode or result.stdout != expected or result.stderr:
        raise SystemExit(f"{command} expected {expected!r}, got exit {result.returncode}, "
                         f"stdout={result.stdout!r}, stderr={result.stderr!r}")
    return ms


def measure(commands, expected, samples):
    for command in commands.values():
        checked_run(command, expected)
    timings = {key: [] for key in commands}
    keys = list(commands)
    for i in range(samples):
        offset = i % len(keys)
        order = keys[offset:] + keys[:offset]
        if len(keys) == 3 and (i // 3) % 2:
            order.reverse()
        for key in order:
            timings[key].append(checked_run(commands[key], expected))
    return timings


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, default=Path(__file__).resolve().parent)
    parser.add_argument("--baseline", type=Path, help="directory with prior builds of all three tools")
    parser.add_argument("--bawk", type=Path, help="optional trusted bawk executable for word counts")
    parser.add_argument("--samples", type=int, default=42)
    args = parser.parse_args()
    if args.samples < 1:
        parser.error("--samples must be positive")

    print(f"{args.samples} launches per case after one warmup. Times include startup.")
    print("      tool        case     build  median ms     p95 ms")
    with tempfile.TemporaryDirectory() as directory:
        for case, tool, argv, expected in cases(Path(directory)):
            commands = {"current": [args.bin_dir.resolve() / tool, *argv]}
            if args.baseline:
                commands["baseline"] = [args.baseline.resolve() / tool, *argv]
            if args.bawk and tool == "anvl-wc":
                commands["bawk"] = [args.bawk.resolve(), AWK, argv[-1]]
            for build, times in measure(commands, expected, args.samples).items():
                median = statistics.median(times)
                p95 = sorted(times)[(95 * len(times) - 1) // 100]
                print(f"{tool:>10} {case:>11} {build:>9} {median:10.3f} {p95:10.3f}", flush=True)


if __name__ == "__main__":
    main()
