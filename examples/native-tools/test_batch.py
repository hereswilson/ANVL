import hashlib
import io
import os
from pathlib import Path
import select
import struct
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import batch
from session import installed


class BatchMeasurements(unittest.TestCase):
    @patch("sys.stdout", new_callable=io.StringIO)
    @patch("batch.launch")
    def test_eight_shared_cases_rotate_sizes_and_exclude_warmup(self, launch, out):
        counts = []

        def elapsed(exe, path, expected, size):
            counts.append(size)
            self.assertIn(exe.name, ("anvl-wc", "anvl-search"))
            self.assertTrue(path.is_file())
            return 90_000_000 if len(counts) % 6 in (1, 2) else 2_000_000 * size

        launch.side_effect = elapsed
        batch.main(["--samples", "2", "--batch-size", "1", "16"])
        self.assertEqual(counts, [1, 16, 1, 16, 16, 1] * 8)
        self.assertEqual(out.getvalue().count("2.000"), 32)
        self.assertIn("sparse-64k", out.getvalue())
        self.assertIn("varied", out.getvalue())

    @patch("batch.subprocess.run")
    def test_exact_frames_and_exit_are_required(self, run):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "case"
            path.write_bytes(b"fn ")
            answer = b"\x02\0\0\0" + b"1\n"
            run.return_value = subprocess.CompletedProcess([], 0, answer * 2, b"")
            batch.launch("tool", path, b"1\n", 2)
            self.assertEqual(run.call_args.args[0], ["tool", "--batch"])
            self.assertEqual(run.call_args.kwargs["input"], b"\x03\0\0\0fn " * 2)
            self.assertGreater(run.call_args.kwargs["timeout"], 0)
            for code, stdout, stderr in [(1, answer * 2, b""), (0, answer * 2, b"noise"),
                                         (0, answer, b""), (0, answer * 2 + b"x", b""),
                                         (0, answer + b"\x02\0\0\0" + b"2\n", b"")]:
                run.return_value = subprocess.CompletedProcess([], code, stdout, stderr)
                with self.assertRaises(SystemExit):
                    batch.launch("tool", path, b"1\n", 2)

    @patch("sys.stderr", new_callable=io.StringIO)
    def test_positive_samples_and_bounded_batches(self, err):
        for args in [["--samples", "0"], ["--batch-size", "0"], ["--batch-size", "9999999"]]:
            with self.subTest(args=args), self.assertRaises(SystemExit) as e:
                batch.main(args)
            self.assertEqual(e.exception.code, 2)


def frames(*bodies):
    return b"".join(struct.pack("<I", len(body)) + body for body in bodies)


@unittest.skipUnless(os.environ.get("ANVL_NATIVE_TOOLS"), "requires a freshly built Linux archive")
class BatchLaunchers(unittest.TestCase):
    def test_portable_and_sealed_launchers(self):
        folder = Path(os.environ["ANVL_NATIVE_TOOLS"]).resolve()
        # Only this integration test trusts its own fresh build's manifest.
        pin = hashlib.sha256((folder / "SHA256SUMS").read_bytes()).hexdigest()
        for mode, digest in [("portable", None), ("sealed", pin)]:
            with self.subTest(mode=mode), installed(
                    folder, digest, ["anvl-wc", "anvl-calc", "anvl-fib"]) as tools:
                self.check_launchers(tools)

    def check_launchers(self, tools):
        def run(name, data, *flags):
            return subprocess.run([tools["anvl-" + name], "--batch", *flags], input=data,
                                  capture_output=True, timeout=15,
                                  env={"PATH": "/no-toolchain", "LC_ALL": "C"})

        empty = run("wc", b"")
        self.assertEqual((empty.returncode, empty.stdout, empty.stderr), (0, b"", b""))
        result = run("wc", frames(b"", "é 🙂".encode(), b"x" * 65536, b"a\nb\t"))
        expected = frames(b"Counts { bytes: 0, scalars: 0, words: 0 }\n",
                          b"Counts { bytes: 7, scalars: 3, words: 2 }\n",
                          b"Counts { bytes: 65536, scalars: 65536, words: 1 }\n",
                          b"Counts { bytes: 4, scalars: 4, words: 2 }\n")
        self.assertEqual((result.returncode, result.stdout, result.stderr), (0, expected, b""))
        for data, reason in [(b"\x00", b"truncated batch frame"),
                             (b"\x03\x00\x00\x00xy", b"truncated batch frame"),
                             (struct.pack("<I", 65537), b"batch input exceeds 65536 bytes"),
                             (frames(b"\xff", b"next"), b"batch input must be valid UTF-8")]:
            with self.subTest(reason=reason):
                failed = run("wc", frames(b"x") + data)
                self.assertEqual((failed.returncode, failed.stdout),
                                 (1, frames(b"Counts { bytes: 1, scalars: 1, words: 1 }\n")))
                self.assertIn(reason, failed.stderr)
        for flags in [("--unknown",), ("--batch",), ("--input", "x"), ("--unwrap", "extra")]:
            rejected = run("wc", b"", *flags)
            self.assertEqual((rejected.returncode, rejected.stdout), (1, b""))
            self.assertIn(b"standalone options", rejected.stderr)
        wrong = run("fib", b"")
        self.assertEqual((wrong.returncode, wrong.stdout), (1, b""))
        self.assertIn(b"batch requires one read-only text parameter", wrong.stderr)
        # Clients can wait for one response before sending another request.
        with subprocess.Popen([tools["anvl-calc"], "--batch", "--unwrap"],
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                              env={"PATH": "/no-toolchain", "LC_ALL": "C"}) as proc:
            try:
                proc.stdin.write(frames(b"3*7"))
                proc.stdin.flush()
                received = b""
                while len(received) < 7:
                    self.assertTrue(select.select([proc.stdout], [], [], 10)[0], "reply needs EOF")
                    chunk = os.read(proc.stdout.fileno(), 8)
                    self.assertTrue(chunk, "unexpected EOF")
                    received += chunk
                self.assertEqual(received, frames(b"21\n"))
                out, err = proc.communicate(frames(b"2+4"), timeout=15)
                self.assertEqual((proc.returncode, out, err), (0, frames(b"6\n"), b""))
            finally:
                if proc.poll() is None:
                    proc.kill()
        calc = run("calc", frames(b"12+3*(4-1)", b"7/0", b"6+4"), "--unwrap")
        self.assertEqual((calc.returncode, calc.stdout), (1, frames(b"21\n")))
        self.assertIn(b"DivideByZero", calc.stderr)
