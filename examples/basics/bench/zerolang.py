"""Offline Zerolang core/find_byte@0.0.0 contract checks. Runs only the supplied ANVL executable."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import time

# vercel-labs/zerolang 523dc7471ff62e69ec4bed3e393d6028bac86627, tests/public.json
PUBLIC_SHA256 = "e155728281f6622e5896599d87b611a7e4d495b47945ae8997bd266b9af2ec2d"


def vector(name, buf, offset, length, needle):
    if not (0 <= len(buf) <= 4096 and 0 <= offset <= offset + length <= len(buf) and 0 <= needle <= 255):
        raise ValueError(f"{name}: outside the valid byte-search domain")
    first = buf[offset:offset + length].find(bytes([needle]))
    return name, (offset, length, needle, *buf), length if first < 0 else first


def public(path):
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != PUBLIC_SHA256:
        raise ValueError("expected the pinned Zerolang tests/public.json SHA-256")
    rows = json.loads(data)["cases"]
    if len(rows) != 10:
        raise ValueError("expected ten public cases")
    for row in rows:
        case = vector(row["name"], bytes.fromhex(row["buf_hex"]), row["buf_offset"], row["len"], row["needle"])
        if case[-1] != row["expected_rax"]:
            raise ValueError(f"{case[0]}: public answer disagrees with bytes.find")
        yield case


def holdouts():
    yield vector("empty", b"", 0, 0, 0)
    yield vector("empty-at-end", b"\xff", 1, 0, 255)
    yield vector("first-nul", b"\x00\xff\x00", 0, 3, 0)
    yield vector("relative-first", b"\x80\x00\xff\x80\x80", 1, 4, 128)
    for n in (15, 16, 17, 31, 32, 33, 63, 64, 65):
        # Matches before the span and one byte beyond it must be ignored.
        span = b"x" * (n - 1) + (b"x" if n % 16 == 0 else b"\x00")
        yield vector(f"span-{n}", b"\x00!" + span + b"!\x00", 2, n, 0)


def check(exe, case, timed=False):
    name, fields, expected = case
    if timed:
        start = time.perf_counter_ns()
    # One text argument carries offset, length, needle and every backing byte.
    text = "".join(chr(256 + value) for value in fields)
    try:
        result = subprocess.run([str(exe), "--", text],
                                stdin=subprocess.DEVNULL, capture_output=True, timeout=30)
    except subprocess.TimeoutExpired:
        raise ValueError(f"{name}: ANVL timed out") from None
    if timed:
        elapsed = time.perf_counter_ns() - start
    if (result.returncode, result.stdout, result.stderr) != (0, f"{expected}\n".encode(), b""):
        raise ValueError(f"{name}: expected {expected} with LF and empty stderr, got exit {result.returncode}, "
                         f"stdout {result.stdout[:120]!r}, stderr {result.stderr[:120]!r}")
    if timed:
        return elapsed


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--anvl-exe", required=True, type=Path, help="already-built ANVL find_byte program")
    parser.add_argument("--public", type=Path, help="local pinned tests/public.json")
    parser.add_argument("--repeat", type=int, help="additional whole launches per 4096-byte case")
    args = parser.parse_args()
    if args.repeat is not None and args.repeat < 1:
        parser.error("--repeat must be positive")
    exe = args.anvl_exe.resolve(strict=True)
    official = list(public(args.public)) if args.public else []
    if not official:
        print("Public cases skipped. Supply --public to check the ten pinned cases.")
    buf = (bytes(range(255)) * 17)[:4096]
    full = [vector("4096-miss", buf, 0, 4096, 255),
            vector("4096-last", buf[:-1] + b"\xff", 0, 4096, 255)]
    valid = [*holdouts(), vector("max-offset", buf, 4096, 0, 0), *full]
    # Invalid fields bypass the valid-domain oracle. Only the adapter uses 4097.
    invalid = [
        ("past-end", (1, 3, 98, *b"abc"), 4097),
        ("invalid-scalar", (0, 2, 0, 0, 256), 4097),
        ("truncated-header", (0, 0), 4097),
        ("needle-too-large", (0, 1, 256, 0), 4097),
        ("offset-past-end", (2, 0, 0, 0), 4097),
        ("oversized-backing", (0, 1, 0, *bytes(4097)), 4097),
        ("below-header-base", (-1, 0, 0), 4097),
        ("length-too-large", (0, 4098, 0, 0), 4097),
    ]
    for case in official + valid + invalid:
        check(exe, case)
    print(f"ANVL passed {len(valid)} holdouts, {len(invalid)} rejection controls and {len(official)} public cases.")
    if args.repeat:
        for case in full:
            samples = [check(exe, case, timed=True) for _ in range(args.repeat)]
            print(f"{case[0]} ANVL whole launch including byte transport (ns) {samples}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as error:
        raise SystemExit(str(error)) from None
