"""Integration tests for single-use prewarmed Linux workers."""

import hashlib
import os
from pathlib import Path
import select
import struct
import subprocess
import tempfile
import unittest

from session import installed
from test_batch import frames


RESERVE = b"\xff" * 4
READY = b"\0" * 4
ENV = {"PATH": "/no-toolchain", "LC_ALL": "C"}


@unittest.skipUnless(os.environ.get("ANVL_NATIVE_TOOLS"), "requires a freshly built Linux archive")
class PrewarmedWorkers(unittest.TestCase):
    def commands(self, name):
        folder = Path(os.environ["ANVL_NATIVE_TOOLS"]).resolve()
        pin = hashlib.sha256((folder / "SHA256SUMS").read_bytes()).hexdigest()
        for digest in (None, pin):
            with installed(folder, digest, [name]) as apps:
                yield [apps[name], "--batch", "--prewarm"]

    def test_ready_before_payload_and_reply_before_next_reservation(self):
        for cmd in self.commands("anvl-calc"):
            with subprocess.Popen([*cmd, "--unwrap"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=subprocess.PIPE, env=ENV) as proc:
                try:
                    for message, expected in [(RESERVE, READY), (frames(b"3*7"), frames(b"21\n")),
                                              (RESERVE, READY), (frames(b"2+4"), frames(b"6\n"))]:
                        proc.stdin.write(message)
                        proc.stdin.flush()
                        reply = b""
                        while len(reply) < len(expected):
                            self.assertTrue(select.select([proc.stdout], [], [], 10)[0], "no reply")
                            chunk = os.read(proc.stdout.fileno(), 64)
                            self.assertTrue(chunk, "unexpected EOF")
                            reply += chunk
                        self.assertEqual(reply, expected)
                    out, err = proc.communicate(timeout=10)
                    self.assertEqual((proc.returncode, out, err), (0, b"", b""))
                finally:
                    if proc.poll() is None:
                        proc.kill()

    def test_invalid_or_incomplete_request_stops_without_a_result(self):
        for cmd in self.commands("anvl-wc"):
            for data, reply, reason in [
                (RESERVE[:3], b"", b"truncated"),
                (frames(b"x"), b"", b"reservation"),
                (RESERVE, READY, b"truncated"),
                (RESERVE + frames(b"xy")[:-1], READY, b"truncated"),
                (RESERVE + struct.pack("<I", 65537), READY, b"65536"),
                (RESERVE + frames(b"\xff") + RESERVE + frames(b"next"), READY, b"valid UTF-8"),
            ]:
                with self.subTest(data=data):
                    result = subprocess.run(cmd, input=data, capture_output=True, timeout=15, env=ENV)
                    self.assertEqual((result.returncode, result.stdout), (1, reply))
                    self.assertIn(reason, result.stderr)

    @staticmethod
    def trace(cmd, data, fault=None):
        with tempfile.TemporaryDirectory() as tmp:
            tracer = [os.environ["ANVL_NATIVE_STRACE"], "-ff", "-qq", "-s", "0",
                      "-e", "trace=execve,chdir,prctl,sendto,recvfrom", "-o", str(Path(tmp) / "log")]
            if fault:
                tracer += ["-e", f"inject=prctl:error=EPERM:when={fault}"]
            result = subprocess.run([*tracer, "--", *cmd], input=data, capture_output=True,
                                    timeout=15, env=ENV)
            logs = [text for p in Path(tmp).glob("log.*")
                    if "execve(" in (text := p.read_text(errors="replace"))]
            return result, logs

    @unittest.skipUnless(os.environ.get("ANVL_NATIVE_STRACE"), "requires Linux strace")
    def test_exactly_one_sandbox_per_reservation_and_none_on_eof(self):
        for cmd in self.commands("anvl-wc"):
            for n in (0, 2):
                result, logs = self.trace(cmd, (RESERVE + frames(b"x")) * n)
                reply = READY + frames(b"Counts { bytes: 1, scalars: 1, words: 1 }\n")
                self.assertEqual((result.returncode, result.stdout, result.stderr), (0, reply * n, b""))
                workers = [log for log in logs if "PR_SET_SECCOMP" in log]
                self.assertEqual((len(workers), len(logs)), (n, n + 1))
                dirs = {line.split('"')[1] for worker in workers for line in worker.splitlines()
                        if line.startswith('chdir("') and line.endswith("= 0")}
                self.assertEqual(len(dirs), n)
                for worker in workers:
                    self.assertRegex(worker, r"PR_SET_SECCOMP, SECCOMP_MODE_FILTER,.* = 0\n")
                    self.assertLess(worker.index("PR_SET_SECCOMP"), worker.index("sendto("))
                    self.assertLess(worker.index("sendto("), worker.index("recvfrom("))

    @unittest.skipUnless(os.environ.get("ANVL_NATIVE_STRACE"), "requires Linux strace")
    def test_sandbox_failure_never_advertises_readiness_or_retries(self):
        for cmd in self.commands("anvl-wc"):
            for i, op in enumerate(("PR_SET_NO_NEW_PRIVS", "PR_SET_SECCOMP"), 1):
                with self.subTest(operation=op):
                    result, logs = self.trace(cmd, (RESERVE + frames(b"x")) * 2, fault=i)
                    self.assertEqual((result.returncode, result.stdout), (1, b""))
                    self.assertIn(b"native execution failed", result.stderr)
                    self.assertEqual(len(logs), 2)
                    worker, = [log for log in logs if "PR_SET_NO_NEW_PRIVS" in log]
                    self.assertRegex(worker, rf"{op},.* = -1 EPERM.*INJECTED")
                    self.assertNotIn("recvfrom(", worker)
