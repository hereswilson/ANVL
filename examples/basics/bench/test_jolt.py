"""Offline checks only. Never run a compiler or a generated executable."""
import contextlib
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import jolt


class JoltTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.compiler = Path(tmp.name).resolve() / "trusted compiler"
        self.compiler.write_bytes(b"compiler")
        self.version = b"jolt 0.3.0 self-hosted (macOS arm64)\n"
        self.launches = []
        self.builds = 0
        self.fault = None
        self.fault_at = 3

    def run_fake(self, cmd, *, cwd, stdin, capture_output, timeout):
        self.assertEqual(stdin, subprocess.DEVNULL)
        self.assertTrue(capture_output)
        self.assertGreater(timeout, 0)
        exe = Path(cwd) / "fib"
        if cmd[1] == "--version":
            self.assertEqual(Path(cmd[0]), self.compiler)
            return subprocess.CompletedProcess(cmd, 0, self.version, b"")
        if cmd[1] == "build":
            self.assertEqual(Path(cmd[0]), self.compiler)
            self.assertEqual(Path(cmd[2]).name, "fib.jt")
            self.assertEqual(cmd[3:], ["-o", str(exe)])
            self.assertFalse(exe.exists())
            self.builds += 1
            exe.write_bytes(b"native")
            return subprocess.CompletedProcess(cmd, 0, b"", b"")
        self.assertEqual(Path(cmd[0]), self.exe if self.launches else exe)
        self.exe = exe
        self.launches.append(cmd[1:])
        answer = {"20": b"6765\n", "30": b"832040\n", "40": b"102334155\n"}[cmd[1]]
        result = (0, answer, b"")
        if len(self.launches) == self.fault_at and self.fault:
            result = self.fault
        return subprocess.CompletedProcess(cmd, *result)

    def invoke(self, system="Darwin", size="full"):
        buf = io.StringIO()
        host = SimpleNamespace(sysname=system, machine="arm64", release="test")
        with (patch.object(jolt.os, "uname", create=True, return_value=host),
              patch.object(jolt.os, "access", return_value=True),
              patch.object(jolt.subprocess, "run", side_effect=self.run_fake) as run,
              patch.object(jolt.time, "perf_counter_ns", side_effect=[0, 50, 100, 110, 200, 207, 300, 305]),
              contextlib.redirect_stdout(buf)):
            code = jolt.main(["--jolt", str(self.compiler), "--size", size, "--repeat", "2"])
        return code, json.loads(buf.getvalue()), run.call_count

    def test_one_build_first_and_two_repeats_then_different_argument(self):
        code, row, calls = self.invoke()
        self.assertEqual((code, row["status"], calls, self.builds), (0, "ok", 6, 1))
        self.assertEqual(self.launches, [["40"], ["40"], ["40"], ["20"]])
        self.assertEqual((row["build_ns"], row["first_ns"], row["repeat_ns"]), (50, 10, [7, 5]))
        self.assertEqual(row["native_bytes"], 6)
        self.assertFalse(self.exe.parent.exists())

    def test_reject_wrong_last_repeat(self):
        self.fault = (0, b"102334154\n", b"")
        code, row, _ = self.invoke()
        self.assertEqual((code, row["status"], row["phase"]), (1, "failed", "repeat-2"))
        self.assertIn("output", row["reason"])

    def test_constant_answer_fails_other_size(self):
        self.fault_at = 4
        self.fault = (0, b"6765\n", b"")
        code, row, _ = self.invoke(size="small")
        self.assertEqual(self.launches, [["20"], ["20"], ["20"], ["30"]])
        self.assertEqual((code, row["phase"]), (1, "control"))

    def test_first_launch_requires_exact_streams_and_exit(self):
        self.fault_at = 1
        for bad in [(0, b"832040", b""), (0, b"832040\n", b"!"), (1, b"832040\n", b"")]:
            with self.subTest(bad=bad):
                self.launches.clear()
                self.fault = bad
                code, row, calls = self.invoke(size="medium")
                self.assertEqual((code, row["phase"], calls), (1, "first", 3))

    def test_relative_compiler_never_uses_path(self):
        self.compiler = Path("jolt")
        code, row, calls = self.invoke()
        self.assertEqual((code, row["status"], calls), (2, "unavailable", 0))
        self.assertIn("absolute", row["reason"])

    def test_wrong_compiler_before_build(self):
        self.version = b"jolt 0.3.0 C bootstrap (macOS arm64)\n"
        code, row, calls = self.invoke()
        self.assertEqual((code, row["status"], calls), (2, "unavailable", 1))
        self.assertIn("version", row["reason"])

    def test_wrong_host_never_launches(self):
        code, row, calls = self.invoke(system="Linux")
        self.assertEqual((code, row["status"], calls), (2, "unavailable", 0))
        self.assertIn("Darwin", row["reason"])


if __name__ == "__main__":
    unittest.main()
