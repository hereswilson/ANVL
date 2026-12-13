"""Check and time complete ANVL compute commands, including process startup and I/O."""

import argparse
import hashlib
from pathlib import Path
import statistics
import tempfile

from compare import measure
from session import installed


# bddicken/languages, levenshtein/levenshtein-words.txt, original LF bytes.
WORDS_SHA256 = "d56994d755a1c7f7e89a6a35994c58b448ea664e822fb8c81b30d7a7a34967cb"


def cases(folder, words):
    if words is not None:
        try:
            with words.open("rb") as source:
                data = source.read(9758 + 1)
        except OSError as error:
            raise SystemExit(f"Cannot read word list: {error}") from error
        if hashlib.sha256(data).hexdigest() != WORDS_SHA256:
            raise SystemExit(f"{words}: expected word list SHA-256 {WORDS_SHA256}")
        # Time both builds on a private copy of the exact bytes we checked.
        full = folder / "full.txt"
        full.write_bytes(data)

    yield "fib-30", "anvl-fib", ["--", "30"], b"832040\n"
    yield "sieve-10k", "anvl-sieve", ["--", "2"], b"1229\n"

    # Disjoint letters between a common prefix and suffix. Each of the i
    # earlier words needs 32+i substitutions and insertions in total.
    path = folder / "generated.txt"
    path.write_bytes(b"".join(b"prefix" + bytes([65 + i]) * (32 + i) + b"!\n"
                              for i in range(16)))
    answer = sum(i * (32 + i) for i in range(16))
    yield "lev-16", "anvl-levenshtein", ["--unwrap", "--input", path], f"{answer}\n".encode()

    # Empty word, unequal lengths, shared letters, one multibyte scalar,
    # and no final LF. Six distances are 6, 7, 1, 3, 6, 7.
    mixed = folder / "mixed.txt"
    mixed.write_bytes("\nkitten\nsitting\n🙂".encode())
    yield "lev-unicode", "anvl-levenshtein", ["--unwrap", "--input", mixed], b"30\n"
    if words is not None:
        yield "lev-72", "anvl-levenshtein", ["--unwrap", "--input", full], b"554324\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, default=Path(__file__).resolve().parent)
    parser.add_argument("--session-pin", help="install first using this trusted SHA-256 of SHA256SUMS")
    parser.add_argument("--baseline", type=Path, help="directory with prior compute binaries")
    parser.add_argument("--words", type=Path, help="also time the pinned bddicken word list")
    parser.add_argument("--samples", type=int, default=6)
    args = parser.parse_args()
    if args.samples < 1:
        parser.error("--samples must be positive")
    print(f"{args.samples} whole commands per case after one warmup. Times include startup.")
    print("       case     build  median ms     p95 ms     p99 ms")
    tools = ["anvl-fib", "anvl-sieve", "anvl-levenshtein"]
    with installed(args.bin_dir.resolve(), args.session_pin, tools) as apps, tempfile.TemporaryDirectory() as directory:
        for label, tool, argv, expected in cases(Path(directory), args.words):
            commands = {"current": [apps[tool], *argv]}
            if args.baseline:
                commands["baseline"] = [args.baseline.resolve() / tool, *argv]
            for build, times in measure(commands, expected, args.samples, timeout=120).items():
                ordered = sorted(t / 1e6 for t in times)
                median = statistics.median(ordered)
                p95, p99 = (ordered[(p * len(times) - 1) // 100] for p in (95, 99))
                print(f"{label:>11} {build:>9} {median:10.3f} {p95:10.3f} {p99:10.3f}", flush=True)


if __name__ == "__main__":
    main()
