"""Measure whole commands counting lines containing the fixed literal 'fn '."""

import argparse
from pathlib import Path
import statistics
import sys
import tempfile

from compare import TARGET_NS, measure
from session import installed


def cases(folder):
    # Every file has a hit, so both commands must return zero. The sparse
    # matches cross the 32 KiB boundary and end exactly at EOF without LF.
    for label, data in [
        ("mixed-4k", b"fn a fn b\nffn x\r\nfn\n \nf\nn \n\nFn \n" * 128),
        ("unicode-4k", "éfn 🙂\nλfn\t\n".encode() * 256),
        ("dense-64k", b"fn a fn b\nffn x\n" * 4096),
        ("sparse-64k", b"x" * 32767 + b"fn \n" + b" " * 32762 + b"fn "),
    ]:
        path = folder / f"{label}.txt"
        path.write_bytes(data)
        matches = sum(b"fn " in line for line in data.split(b"\n"))
        yield label, path, f"{matches}\n".encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, default=Path(__file__).resolve().parent)
    parser.add_argument("--session-pin", help="install first using this trusted SHA-256 of SHA256SUMS")
    parser.add_argument("--baseline", type=Path, help="directory with a prior anvl-search")
    parser.add_argument("--bgrep", type=Path, help="trusted bgrep executable")
    parser.add_argument("--require-bgrep-lead", action="store_true",
                        help="fail unless each ANVL median beats bgrep by at least 0.100 ms")
    parser.add_argument("--samples", type=int, default=42)
    args = parser.parse_args()
    if args.samples < 1:
        parser.error("--samples must be positive")
    if args.require_bgrep_lead and not args.bgrep:
        parser.error("--require-bgrep-lead requires --bgrep")

    print(f"{args.samples} launches per case after one warmup. Times include startup.")
    print("       case     build  median ms     p95 ms")
    leads = {}
    tool = "anvl-search"
    with installed(args.bin_dir.resolve(), args.session_pin, [tool]) as apps, tempfile.TemporaryDirectory() as tmp:
        for label, path, expected in cases(Path(tmp)):
            commands = {"current": [apps[tool], "--input", path]}
            if args.baseline:
                commands["baseline"] = [args.baseline.resolve() / tool, "--input", path]
            if args.bgrep:
                commands["bgrep"] = [args.bgrep.resolve(), "-c", "-F", "fn ", path]
            timings = measure(commands, expected, args.samples)
            if args.bgrep:
                leads[label] = statistics.median(timings["bgrep"]) - statistics.median(timings["current"])
            for build, times in timings.items():
                median = statistics.median(times) / 1e6
                p95 = sorted(times)[(95 * len(times) - 1) // 100] / 1e6
                print(f"{label:>11} {build:>9} {median:10.3f} {p95:10.3f}", flush=True)
    if args.bgrep:
        print(f"ANVL median lead over bgrep (target >= {TARGET_NS / 1e6:.3f} ms)", file=sys.stderr)
        for case, lead in leads.items():
            verdict = "PASS" if lead >= TARGET_NS else "MISS"
            print(f"  {case}: {verdict} {lead / 1e6:+.7f} ms", file=sys.stderr)
        if args.require_bgrep_lead and (not leads or min(leads.values()) < TARGET_NS):
            raise SystemExit(1)


if __name__ == "__main__":
    main()
