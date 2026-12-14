"""Compare packaged text scans with independent whole-input Python answers."""

import io
import os
from pathlib import Path
import random
import re
import struct
import subprocess
import unittest


def samples():
    yield b""
    yield b"fn \rfn \vfn \ffn \0fn \n\nffn \r\nFN \nf\nn \nfn"
    yield "fn\u00a0x\u2003y\te\u0301\u2028fn \n水🙂".encode()
    # Low scalar bytes resemble the literal, space and LF after truncation.
    yield "\u0166\u016e\u0120\nfn \u010afn \nx\u0120y".encode()
    for width in (16, 32, 64):
        for n in (width - 1, width, width + 1):
            yield b"x" * n
            yield b" " * n
            yield b"x" * (n - 3) + b"fn "
            yield b"x" * (n - 1) + b"\tword\r\nfn \n"
            yield b" " * (n - 1) + "🙂fn \0 é".encode()
        # Split the literal after f or fn. A second hit in the same line
        # must not be counted, even if the separating run spans a block.
        for prefix in (width - 2, width - 1):
            yield b"x" * prefix + b"fn " + b"x" * width + b"fn \nfn "
        yield b"fn " + b"x" * (width - 4) + b"\nfn "
    yield b"x" * 65532 + b"fn "
    yield b"x" * 65533 + b"fn "
    yield b"fn \n" * 16384
    yield ("🙂" * 16383 + " fn ").encode()
    rng = random.Random(0xA17)
    for extra in ("", "é水🙂\u00a0\u2028"):
        alphabet = " fnf\0\t\r\n\v\fxyz" + extra
        for _ in range(20):
            yield "".join(rng.choices(alphabet, k=rng.randrange(100, 4096))).encode()


def counts(data):
    # Python's default whitespace splitting also treats VT and FF as breaks.
    words = len(re.findall(rb"[^ \t\r\n]+", data))
    return f"Counts {{ bytes: {len(data)}, scalars: {len(data.decode())}, words: {words} }}\n".encode()


def hits(data):
    matches = sum(b"fn " in line for line in data.split(b"\n"))
    return f"{matches}\n".encode()


@unittest.skipUnless(os.environ.get("ANVL_NATIVE_TOOLS"), "requires a freshly built Linux archive")
class ScanTests(unittest.TestCase):
    def check(self, tool, oracle):
        exe = Path(os.environ["ANVL_NATIVE_TOOLS"]).resolve() / tool
        cases = list(samples())
        requests = b"".join(struct.pack("<I", len(data)) + data for data in cases)
        result = subprocess.run([exe, "--batch"], input=requests, capture_output=True,
                                timeout=30, env={"LC_ALL": "C", "PATH": "/no-toolchain"})
        self.assertEqual((result.returncode, result.stderr), (0, b""))
        replies = io.BytesIO(result.stdout)
        for i, data in enumerate(cases):
            expected = oracle(data)
            frame = struct.pack("<I", len(expected)) + expected
            self.assertEqual(replies.read(len(frame)), frame, f"case {i}, {len(data)} bytes")
        self.assertEqual(replies.read(), b"")

    def test_words(self):
        self.check("anvl-wc", counts)

    def test_matching_lines(self):
        self.check("anvl-search", hits)
