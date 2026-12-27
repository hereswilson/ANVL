"""Check a prebuilt parse_decimal.anvl package, optionally timing full launches."""
import argparse
import hashlib
import json
from pathlib import Path
import tempfile

import bench


# Six rows, 32 bytes and a sum of 4,307,314,022 per block.
BATCH = b"0\n7\n42\n1000\n12345678\n4294967295\n" * 2048
EXPECTED = "Totals { count: 12288, sum: 8821379117056 }\n"
ACCEPT = [
    ("zero", b"0\n", 1, 0),
    ("leading zeros", b"007\n0\n35\n", 3, 42),
    ("maximum", b"18446744073709551615\n", 1, 18446744073709551615),
    ("wide sum", b"4294967296\n3\n4294967295\n", 3, 8589934594),
]
REJECT = [
    ("empty", b"", "Empty"),
    ("blank row", b"7\n\n", "Malformed(2)"),
    ("sign", b"+1\n", "Malformed(0)"),
    ("CRLF", b"1\r\n", "Malformed(1)"),
    ("NUL", b"1\n\x00\n", "Malformed(2)"),
    ("non-ASCII digit", b"7\n\xd9\xa1\n", "Malformed(2)"),
    ("unfinished row", b"7\n4", "MissingLf(3)"),
    ("range", b"18446744073709551616\n", "Overflow(19)"),
    ("sum", b"18446744073709551615\n1\n", "SumOverflow(22)"),
    ("last byte", BATCH[:-1] + b"x", "Malformed(65535)"),
]


def check(exe, path, name, expected):
    code, out, err, seconds, _ = bench.measure([str(exe), "--unwrap", "--input", str(path)], timeout=30)
    if (code, out, err) != expected:
        raise ValueError(f"{name}: expected {expected!r}, got exit {code}, "
                         f"stdout {out[:120]!r}, stderr {err[:120]!r}")
    return seconds


def batch(exe, path, repeat):
    path.write_bytes(BATCH)
    expected = (0, EXPECTED, "")
    check(exe, path, "full input", expected)
    return [check(exe, path, f"repeat {i + 1}", expected) for i in range(repeat)]


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--anvl-exe", required=True, type=Path)
    parser.add_argument("--repeat", type=int, help="additional full launches after all checks")
    args = parser.parse_args()
    if args.repeat is not None and args.repeat < 1:
        parser.error("--repeat must be positive")
    exe = args.anvl_exe.resolve(strict=True)
    digest = hashlib.sha256(exe.read_bytes()).hexdigest()
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "rows.txt"
        for name, raw, count, total in ACCEPT:
            path.write_bytes(raw)
            check(exe, path, name, (0, f"Totals {{ count: {count}, sum: {total} }}\n", ""))
        for name, raw, error in REJECT:
            path.write_bytes(raw)
            check(exe, path, name, (1, "", f"anvl: DecimalError::{error}\n"))
        samples = batch(exe, path, args.repeat or 0)
        if path.read_bytes() != BATCH or hashlib.sha256(exe.read_bytes()).hexdigest() != digest:
            raise ValueError("package or full input changed during the run")
    print(json.dumps(dict(package_sha256=digest, input_sha256=hashlib.sha256(BATCH).hexdigest(),
                          input_bytes=len(BATCH), accepted=len(ACCEPT) + 1, rejected=len(REJECT),
                          answer=EXPECTED.rstrip("\n"), whole_launch_s=samples)))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as error:
        raise SystemExit(str(error)) from None
