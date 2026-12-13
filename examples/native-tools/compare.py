"""Check and time complete Linux launches of ANVL's three native tools."""

import argparse
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile
import time
from session import installed

TARGET_NS = 100_000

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


def checked_run(command, expected, timeout=15):
    return checked_outcome(command, 0, expected, b"", timeout)


def checked_outcome(command, status, stdout, stderr, timeout=15):
    start = time.perf_counter_ns()
    try:
        result = subprocess.run(command, capture_output=True, timeout=timeout,
                                env={"LC_ALL": "C", "PATH": "/no-toolchain"})
    except (OSError, subprocess.TimeoutExpired) as error:
        raise SystemExit(f"Cannot run {command[0]}: {error}") from error
    elapsed = time.perf_counter_ns() - start
    if (result.returncode, result.stdout, result.stderr) != (status, stdout, stderr):
        raise SystemExit(f"{command} expected exit {status}, stdout={stdout!r}, "
                         f"stderr={stderr!r}, got exit {result.returncode}, "
                         f"stdout={result.stdout!r}, stderr={result.stderr!r}")
    return elapsed


def launch_order(commands, i):
    keys = list(commands)
    offset = i % len(keys)
    order = keys[offset:] + keys[:offset]
    if len(keys) == 3 and (i // 3) % 2:
        order.reverse()
    return order


def measure(commands, expected, samples, timeout=15):
    for command in commands.values():
        checked_run(command, expected, timeout)
    timings = {key: [] for key in commands}
    for i in range(samples):
        for key in launch_order(commands, i):
            timings[key].append(checked_run(commands[key], expected, timeout))
    return timings


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, default=Path(__file__).resolve().parent)
    parser.add_argument("--session-pin", help="install first using this trusted SHA-256 of SHA256SUMS")
    parser.add_argument("--baseline", type=Path, help="directory with prior builds of all three tools")
    parser.add_argument("--bawk", type=Path, help="optional trusted bawk executable for word counts")
    parser.add_argument("--require-bawk-lead", action="store_true",
                        help="fail unless each shared median beats bawk by at least 0.100 ms")
    parser.add_argument("--samples", type=int, default=42)
    args = parser.parse_args()
    if args.samples < 1:
        parser.error("--samples must be positive")
    if args.require_bawk_lead and not args.bawk:
        parser.error("--require-bawk-lead requires --bawk")

    print(f"{args.samples} launches per case after one warmup. Times include startup.")
    print("      tool        case     build  median ms     p95 ms")
    leads = {}
    tools = ["anvl-wc", "anvl-stats", "anvl-calc"]
    with installed(args.bin_dir.resolve(), args.session_pin, tools) as apps, tempfile.TemporaryDirectory() as directory:
        for case, tool, argv, expected in cases(Path(directory)):
            commands = {"current": [apps[tool], *argv]}
            if args.baseline:
                commands["baseline"] = [args.baseline.resolve() / tool, *argv]
            if args.bawk and tool == "anvl-wc":
                commands["bawk"] = [args.bawk.resolve(), AWK, argv[-1]]
            timings = measure(commands, expected, args.samples)
            if "bawk" in timings:
                leads[case] = statistics.median(timings["bawk"]) - statistics.median(timings["current"])
            for build, times in timings.items():
                median = statistics.median(times) / 1_000_000
                p95 = sorted(times)[(95 * len(times) - 1) // 100] / 1_000_000
                print(f"{tool:>10} {case:>11} {build:>9} {median:10.3f} {p95:10.3f}", flush=True)
    if args.bawk:
        print(f"ANVL median lead over bawk (target >= {TARGET_NS / 1_000_000:.3f} ms)", file=sys.stderr)
        for case, lead in leads.items():
            verdict = "PASS" if lead >= TARGET_NS else "MISS"
            print(f"  {case}: {verdict} {lead / 1_000_000:+.7f} ms", file=sys.stderr)
        if args.require_bawk_lead and (not leads or min(leads.values()) < TARGET_NS):
            raise SystemExit(1)


if __name__ == "__main__":
    main()
