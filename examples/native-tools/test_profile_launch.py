from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import profile_launch as profile


class ProfileTests(unittest.TestCase):
    def test_traced_boundary_time_excludes_failed_and_unrelated_calls(self):
        counts = profile.summarize_trace([
            'execve("/wc", [], []) = 0 <0.000200>',
            'prctl(PR_SET_NO_NEW_PRIVS, 1) = 0 <0.003000>',
            'prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, {}) = -1 EINVAL <0.900000>',
            'prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, {}) = 0 <0.018500>',
            'seccomp(SECCOMP_SET_MODE_FILTER, 0, {}) = 0 <0.000125>',
            'pread64(3</memfd:anvl-wc>(deleted), "", 96, 100) = 96 <0.000033>',
        ], "/memfd:anvl-wc", "/input")
        self.assertEqual(counts["seccomp_install_us"], [18500, 125])
        self.assertEqual(counts["image_read_bytes"], 96)

    @patch("profile_launch.checked_run", return_value=1_000_000)
    def test_three_way_comparison_uses_all_orders(self, run):
        commands = {x: [x] for x in "abc"}
        profile.measure({"empty": (commands, b"ok")}, 6, lambda: (0, 0, 0, 0))
        order = "".join(call.args[0][0] for call in run.call_args_list)
        self.assertEqual(order[:3], "abc")
        self.assertCountEqual([order[i:i + 3] for i in range(3, len(order), 3)],
                              ["abc", "acb", "bac", "bca", "cab", "cba"])

    @patch("compare.subprocess.run")
    def test_before_worker_requires_the_specific_usage_error(self, run):
        usage = b"anvl: standalone options are --input, --unwrap and -- before literal arguments\n"
        with tempfile.TemporaryDirectory() as folder:
            cases = profile.commands({"anvl": Path("new"), "baseline": Path("old"),
                                      "bawk": Path("bawk")}, Path(folder), True)
            commands, expected = cases["before_worker"]
            self.assertEqual(commands, {"anvl": [Path("new"), "--unknown"],
                                        "baseline": [Path("old"), "--unknown"]})
            run.return_value = subprocess.CompletedProcess([], 1, b"", usage)
            profile.checked_run(commands["anvl"], expected)
            for outcome in [(0, b"", usage), (1, b"42", usage), (1, b"", b"corrupt\n"),
                            (1, b"", usage + b"warning"), (0, b"", b"")]:
                run.return_value = subprocess.CompletedProcess([], *outcome)
                with self.assertRaises(SystemExit):
                    profile.checked_run(commands["anvl"], expected)
            self.assertNotIn("before_worker", profile.commands({"anvl": Path("new")}, Path(folder), False))

    def test_shapes_hold_bytes_and_words_constant(self):
        with tempfile.TemporaryDirectory() as directory:
            cases = list(profile.fixtures(Path(directory)))
            self.assertEqual([row[0] for row in cases], ["empty", "short", "long"])
            for (_, path, expected), lines in zip(cases, [0, 8192, 1]):
                data = path.read_bytes()
                self.assertEqual(data.count(b"\n"), lines)
                self.assertTrue(not data or data.endswith(b"\n"))
                self.assertEqual(len(data), 65536 if lines else 0)
                self.assertEqual(len(data.split()), 16384 if lines else 0)
                self.assertEqual(expected, (
                    f"Counts {{ bytes: {len(data)}, scalars: {len(data.decode('ascii'))}, "
                    f"words: {len(data.split())} }}\n"
                ).encode())

    def test_count_only_completed_work_by_descriptor_across_threads(self):
        lines = [
            'execve("/wc", [...], 0x123) = 0',
            'clone3({flags=CLONE_VM|CLONE_THREAD}, 88) = -1 ENOSYS (Function not implemented)',
            'clone(child_stack=0, flags=CLONE_VM|CLONE_THREAD) = 7',
            'clone3({flags=CLONE_VM|CLONE_VFORK}, 88) = 8',
            'execve("/tmp/a/program.exe", [...], 0x123) = 0',
            'pread64(3</lib/libc.so>, ""..., 784, 64) = 784',
            'pread64(3</wc>, ""..., 64, 0) = 32',
            'pread64(3</wc>, ""..., 64, 32) = 5',
            'read(3</tmp/input>, ""..., 16) = 12',
            'read(3</tmp/input>, "", 16) = 0',
            'read(3</tmp/input>, 0x123, 16) = -1 EINTR (Interrupted system call)',
            'write(4</tmp/a/program.exe>, ""..., 40) = 37',
            'write(1<pipe:[2]>, ""..., 54) = 54',
            'sendto(3<UNIX-STREAM:[2->4]>, ""..., 25, 0, NULL, 0) = 25',
            'recvfrom(0<UNIX-STREAM:[4->2]>, ""..., 25, 0, NULL, NULL) = 25',
        ]
        counts = profile.summarize_trace(lines, "/wc", "/tmp/input")
        self.assertEqual(counts["execs"], 2)
        self.assertEqual(counts["threads"], 1)
        self.assertEqual(counts["image_read_bytes"], 37)
        self.assertEqual(counts["worker_write_bytes"], 37)
        self.assertEqual(counts["input_reads"], 1)
        self.assertEqual(counts["input_read_bytes"], 12)
        self.assertEqual(counts["socket_send_bytes"], 25)

    def test_read_only_private_copies_keep_their_path_after_unlink(self):
        counts = profile.summarize_trace([
            'execve("/portable/wc", [], []) = 0',
            'pread64(3</portable/wc>(deleted), ""..., 65536, 0) = 65536',
            'pread64(3</portable/wc>(deleted), ""..., 65536, 65536) = 17',
            'pread64(3</other/wc>(deleted), ""..., 64, 0) = 64',
            'pread64(3</portable/wc>(deleted), ""..., 64, 0) = -1 EIO',
        ], "/portable/wc", "/input")
        self.assertEqual(counts["image_read_bytes"], 65553)

    def test_socket_sends_count_partial_transfers_and_exclude_retries(self):
        counts = profile.summarize_trace([
            'execve("/wc", [], []) = 0',
            'sendto(0, ""..., 68, 0, NULL, 0) = 12',
            'sendto(0, ""..., 56, 0, NULL, 0) = -1 EINTR',
            'sendmsg(0, {...}, 0) = 56',
            'sendto(0, "", 0, 0, NULL, 0) = 0',
            'recvfrom(3, ""..., 68, 0, NULL, NULL) = 68',
        ], "/wc", "/input")
        self.assertEqual(counts["socket_sends"], 2)
        self.assertEqual(counts["socket_send_bytes"], 68)

    def test_rejects_missing_trace_and_no_successful_exec(self):
        for lines in [[], ['execve("/wc", [], []) = -1 ENOENT (No such file)']]:
            with self.assertRaisesRegex(ValueError, "successful exec"):
                profile.summarize_trace(lines, "/wc", "/tmp/input")

    def test_cpu_and_faults_are_child_deltas_per_launch(self):
        snapshots = iter([(3, 8, 100, 2), (3.125, 8.25, 103, 3),
                          (3.125, 8.25, 103, 3), (3.5, 8.25, 108, 3)])
        with patch("profile_launch.checked_run", return_value=1_500_000):
            data = profile.measure({"empty": ({"x": ["x"]}, b"ok")}, 2,
                                   lambda: next(snapshots))["empty"]["x"]
        self.assertEqual(data["mean_user_ms"], 250)
        self.assertEqual(data["mean_system_ms"], 125)
        self.assertEqual(data["median_minor_faults"], 4)
        self.assertEqual(data["total_major_faults"], 1)

    @patch("profile_launch.checked_run")
    def test_tracing_and_warmups_are_excluded_from_timings(self, run):
        run.side_effect = [50_000_000] * 2 + [1_000_000, 2_000_000, 4_000_000, 3_000_000]
        commands = {"a": ["anvl"], "b": ["bawk"]}
        measurements = profile.measure({"empty": (commands, b"ok")}, 2, lambda: (0, 0, 0, 0))
        self.assertEqual([call.args[0][0] for call in run.call_args_list],
                         ["anvl", "bawk", "anvl", "bawk", "bawk", "anvl"])
        self.assertEqual(measurements["empty"]["a"]["median_ms"], 2)
        self.assertEqual(measurements["empty"]["b"]["median_ms"], 3)
        self.assertEqual(measurements["empty"]["b"]["p95_ms"], 4)


if __name__ == "__main__":
    unittest.main()
