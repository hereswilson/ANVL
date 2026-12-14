import io
from pathlib import Path
import subprocess
import unittest
from unittest.mock import patch

import kernels


class KernelTests(unittest.TestCase):
    def setUp(self):
        self.out, self.err = io.StringIO(), io.StringIO()
        redirects = patch.multiple("sys", stdout=self.out, stderr=self.err)
        redirects.start()
        self.addCleanup(redirects.stop)

    @patch("kernels.invoke")
    def test_one_source_two_modes_and_alternating_order_after_warmup(self, invoke):
        builds, launches = [], []

        def record(command, timeout, expected=None):
            if expected is None:
                source = command[2].read_text()
                self.assertIn("}; 1000]", source)
                self.assertNotIn("{{", source)
                builds.append(command)
            else:
                self.assertEqual(command[1:], ["1000", "300"])
                self.assertEqual((timeout, expected), (3, b"19930944\n"))
                launches.append(command[0])
            # A slow warmup must not change any reported percentile.
            return 90_000_000 if len(launches) <= 2 else 1_500_000

        invoke.side_effect = record
        kernels.main(["--anvl", "new", "--size", "medium", "--kernels", "particles",
                      "--samples", "2", "--timeout", "3", "--baseline-opt", "none"])
        self.assertEqual(len(builds), 2)
        for command, mode in zip(builds, ["speed", "none"]):
            self.assertEqual(command[:-1], [Path("new").resolve(), "build", builds[0][2],
                                           "--native", "--release", "--native-opt", mode, "-o"])
        a, b = (cmd[-1] for cmd in builds)
        self.assertNotEqual(a, b)
        self.assertEqual(launches, [a, b, a, b, b, a])
        self.assertEqual(self.out.getvalue().count("1.500"), 6)

    @patch("kernels.subprocess.Popen")
    def test_late_checksum_error_invalidates_entire_build(self, popen):
        child = popen.return_value.__enter__.return_value
        child.returncode = 0
        ok = (b"183814216638065\n", b"")
        child.communicate.side_effect = [(b"", b"")] * 2 + [ok] * 4 + [
            (b"183814216638066\n", b""), ok]
        with self.assertRaises(SystemExit) as caught:
            kernels.main(["--anvl", "new", "--baseline", "old", "--samples", "2",
                          "--kernels", "heapsort"])
        self.assertEqual(caught.exception.code, 1)
        self.assertEqual(popen.call_args_list[1].args[0][0], Path("old").resolve())
        self.assertIn("183814216638066", self.err.getvalue())
        self.assertIn("baseline", self.err.getvalue())
        self.assertNotIn("baseline", self.out.getvalue())
        self.assertIn("current", self.out.getvalue())

    @patch("kernels.invoke")
    def test_full_kernels_use_full_sizes_and_independent_checksums(self, invoke):
        def record(command, timeout, expected=None):
            if expected is None:
                source = command[2].read_text()
                if command[2].stem == "particles":
                    self.assertIn("}; 10000]", source)
                else:
                    self.assertIn("[u64; 2000000]", source)
            else:
                sizes = ["10000", "10000"] if command[0].name.startswith("particles-") else ["2000000"]
                self.assertEqual(command[1:], sizes)
            return 1_000_000
        invoke.side_effect = record
        kernels.main(["--anvl", "current", "--kernels", "heapsort", "particles",
                      "--size", "full", "--samples", "1"])
        self.assertEqual([c.args[2] for c in invoke.call_args_list if len(c.args) == 3],
                         [b"1075380295998932447\n"] * 2 + [b"199404978\n"] * 2)

    @patch("kernels.invoke")
    def test_timeout_keeps_unaffected_measurements_and_fails_run(self, invoke):
        invoke.side_effect = [0, 0, 1, subprocess.TimeoutExpired("old", 2), 2, 3]
        with self.assertRaises(SystemExit) as caught:
            kernels.main(["--anvl", "new", "--baseline", "old", "--timeout", "2",
                          "--samples", "2", "--kernels", "particles"])
        self.assertEqual(caught.exception.code, 1)
        self.assertIn("timed out", self.err.getvalue())
        self.assertIn("142782", self.out.getvalue())
        self.assertNotIn("baseline", self.out.getvalue())

    @patch("kernels.subprocess.Popen")
    def test_rejects_failed_build_stderr_and_nonzero_exit(self, popen):
        child = popen.return_value.__enter__.return_value
        for expected, code, stderr in [(None, 1, b"compiler failed"), (b"7\n", 0, b"noise"),
                                       (b"7\n", 1, b"")]:
            with self.subTest(code=code, stderr=stderr):
                child.returncode = code
                child.communicate.return_value = (b"7\n", stderr)
                with self.assertRaises(RuntimeError):
                    kernels.invoke(["binary"], 1, expected)

    @patch("kernels.os")
    @patch("kernels.signal")
    @patch("kernels.subprocess.Popen")
    def test_linux_timeout_terminates_only_the_new_process_group(self, popen, signals, os):
        os.name = "posix"
        child = popen.return_value.__enter__.return_value
        child.pid = 137
        child.communicate.side_effect = subprocess.TimeoutExpired("launcher", 2)
        with self.assertRaises(subprocess.TimeoutExpired):
            kernels.invoke(["launcher"], 2, b"7\n")
        self.assertTrue(popen.call_args.kwargs["start_new_session"])
        child.communicate.assert_called_once_with(timeout=2)
        os.killpg.assert_called_once_with(137, signals.SIGKILL)

    def test_rejects_invalid_settings(self):
        for option in [["--timeout", "nan"], ["--timeout", "0"], ["--samples", "0"],
                       ["--kernels", "unknown"], ["--size", "unknown"]]:
            with self.subTest(option=option), self.assertRaises(SystemExit) as caught:
                kernels.main(["--anvl", "current", *option])
            self.assertEqual(caught.exception.code, 2)


if __name__ == "__main__":
    unittest.main()
