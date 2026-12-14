"""Linux integration checks for compiler-proven, single-process text scans."""

import hashlib
import os
from pathlib import Path
import re
import struct
import subprocess
import tempfile
import unittest

from session import installed, split
from test_scans import counts, hits, samples


TOOLS = os.environ.get("ANVL_SINGLE_PROCESS_TOOLS")
TRACER = os.environ.get("ANVL_NATIVE_STRACE")
ENV = {"LC_ALL": "C", "PATH": "/no-toolchain"}
SCANS = {"anvl-wc": counts, "anvl-search": hits}


@unittest.skipUnless(TOOLS and TRACER, "requires a single-process Linux archive and strace")
class SingleProcessScans(unittest.TestCase):
    def commands(self):
        folder = Path(TOOLS).resolve()
        pin = hashlib.sha256((folder / "SHA256SUMS").read_bytes()).hexdigest()
        for digest in (None, pin):
            with installed(folder, digest, [*SCANS, "anvl-calc"]) as apps:
                yield apps

    def trace(self, command, workers=0, data=b""):
        with tempfile.TemporaryDirectory() as folder:
            prefix = Path(folder) / "trace"
            tracer = [TRACER, "-ff", "-qq", "-s", "0", "-o", prefix,
                      "-e", "trace=execve,execveat,fork,vfork,clone,clone3,prctl,prlimit64"]
            result = subprocess.run([*tracer, "--", *command], input=data,
                                    capture_output=True, env=ENV, timeout=15)
            lines = [line for log in prefix.parent.glob("trace.*")
                     for line in log.read_text(errors="replace").splitlines()]
        execs = [s for s in lines if re.match(r"execve(at)?\(.* = 0$", s)]
        # Portable digest verification may spawn threads. Also detect fork
        # without exec, which would otherwise look like a single process.
        children = [s for s in lines if "CLONE_THREAD" not in s
                    and re.match(r"(v?fork|clone3?)\(.* = [1-9]\d*$", s)]
        self.assertEqual(len(execs), 1 + workers, (execs, result.stderr))
        self.assertEqual(len(children), workers, children)
        if workers:
            for operation in ("PR_SET_NO_NEW_PRIVS", "PR_SET_SECCOMP"):
                self.assertEqual(sum(operation in s and s.endswith("= 0") for s in lines),
                                 workers, lines)
        elif result.returncode == 0:
            self.assertTrue(any("PR_SET_NO_NEW_PRIVS" in s and s.endswith("= 0") for s in lines))
            for limit in ("CPU", "AS", "STACK", "NOFILE"):
                self.assertTrue(any(f"RLIMIT_{limit}, {{" in s and s.endswith("= 0")
                                    for s in lines), lines)
        return result

    def check_success(self, result, expected):
        self.assertEqual((result.returncode, result.stdout, result.stderr), (0, expected, b""))

    def test_fresh_scans_use_one_process_and_match_independent_oracles(self):
        for apps in self.commands():
            with tempfile.TemporaryDirectory() as folder:
                source = Path(folder) / "input"
                for name, oracle in SCANS.items():
                    cmd = [apps[name], "--input", source]
                    for data in samples():
                        source.write_bytes(data)
                        result = subprocess.run(cmd, capture_output=True, env=ENV, timeout=15)
                        self.check_success(result, oracle(data))
                    for data in (b"", b"fn \n" * 16384, ("🙂" * 16383 + " fn ").encode()):
                        source.write_bytes(data)
                        self.check_success(self.trace(cmd), oracle(data))
                    for data, reason in [(b"x" * 65537, b"65536"), (b"\xff", b"valid UTF-8")]:
                        source.write_bytes(data)
                        rejected = self.trace(cmd)
                        self.assertEqual((rejected.returncode, rejected.stdout), (1, b""))
                        self.assertIn(reason, rejected.stderr)

    def test_unproved_code_and_batch_requests_keep_sandboxed_workers(self):
        for apps in self.commands():
            self.check_success(self.trace([apps["anvl-calc"], "--unwrap", "--", "3*7"], 1),
                               b"21\n")
            payload = struct.pack("<I", 3) + b"fn "
            for flags, reservation, ready in [([], b"", b""), (["--prewarm"], b"\xff"*4, bytes(4))]:
                result = self.trace([apps["anvl-search"], "--batch", *flags], 2,
                                    (reservation + payload) * 2)
                self.check_success(result, (ready + struct.pack("<I", 2) + b"1\n") * 2)

    def test_portable_verifies_even_unused_worker_before_returning_a_scan(self):
        image = (Path(TOOLS) / "anvl-wc").read_bytes()
        payload, worker, footer = split(image)
        with tempfile.TemporaryDirectory() as folder:
            app = Path(folder) / "wc"
            for offset in (len(payload) + len(worker) + len(footer), len(worker) + len(footer)):
                changed = bytearray(image)
                changed[-offset] ^= 1
                app.write_bytes(changed)
                app.chmod(0o700)
                result = self.trace([app, "--", "hello"])
                self.assertEqual((result.returncode, result.stdout), (1, b""))
                self.assertIn(b"standalone admission failed", result.stderr)
