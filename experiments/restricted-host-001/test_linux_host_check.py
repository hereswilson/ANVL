"""Pipe-reader regressions; no systemd unit, namespace or guest is started."""

import importlib.util
import io
import json
import os
import pathlib
import subprocess
import sys
import time
import unittest
import uuid
from unittest import mock

spec = importlib.util.spec_from_file_location(
    "linux_host_check", pathlib.Path(__file__).with_name("linux-host-check.py")
)
host = importlib.util.module_from_spec(spec)
spec.loader.exec_module(host)
CONTAINMENT = "--containment" in sys.argv
if CONTAINMENT:
    sys.argv.remove("--containment")


class ReaderTests(unittest.TestCase):
    def preflight_fixture(self, command, request, before_release=None):
        process = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                   stderr=subprocess.PIPE, env={})
        try:
            if before_release is None:
                return host.capture_preflight(process, command, request)
            return host.capture_preflight(process, command, request, before_release=lambda: before_release(process))
        finally:
            if process.poll() is None:
                process.kill()
                process.wait(timeout=1)
            for stream in (process.stdin, process.stdout, process.stderr):
                stream.close()

    def worker(self, code):
        process = subprocess.Popen(
            [sys.executable, "-c", code], stdout=subprocess.PIPE, text=True
        )
        self.addCleanup(process.stdout.close)
        self.addCleanup(process.wait)
        self.addCleanup(lambda: process.kill() if process.poll() is None else None)
        return process

    def test_partial_line_keeps_its_deadline(self):
        process = self.worker("import os,time; os.write(1,b'{'); time.sleep(0.8)")
        started = time.monotonic()
        with self.assertRaises(TimeoutError):
            host.read_line(process, started + 0.2)
        self.assertLess(time.monotonic() - started, 0.7)

    def test_burst_lines_are_not_hidden_by_text_read_ahead(self):
        process = self.worker("import os,time; os.write(1,b'one\\ntwo\\n'); time.sleep(0.8)")
        self.assertEqual(host.read_line(process, time.monotonic() + 0.4), "one\n")
        self.assertEqual(host.read_line(process, time.monotonic() + 0.4), "two\n")

    def test_output_one_over_cap_is_refused(self):
        process = self.worker("import os; os.write(1,b'x'*65536+b'\\n')")
        with self.assertRaisesRegex(RuntimeError, "resource_exhausted: output"):
            host.read_line(process, time.monotonic() + 1)

    def test_exact_cap_accepts_utf8(self):
        text = "é" * 32767 + "x\n"
        process = self.worker("import os; os.write(1,('é'*32767+'x\\n').encode())")
        self.assertEqual(host.read_line(process, time.monotonic() + 1), text)

    def test_bad_utf8_is_protocol_failure(self):
        process = self.worker("import os; os.write(1,b'\\xff\\n')")
        with self.assertRaisesRegex(RuntimeError, "protocol_violation"):
            host.read_line(process, time.monotonic() + 1)

    def test_session_remainder_is_enforced(self):
        process = self.worker("import os; os.write(1,b'a\\nbb\\n')")
        self.assertEqual(host.read_line(process, time.monotonic() + 1, 4), "a\n")
        with self.assertRaisesRegex(RuntimeError, "resource_exhausted: output"):
            host.read_line(process, time.monotonic() + 1, 2)

    def test_truncated_line_is_protocol_failure(self):
        process = self.worker("import os; os.write(1,b'{}')")
        with self.assertRaisesRegex(RuntimeError, "protocol_violation"):
            host.read_line(process, time.monotonic() + 1)

    def test_empty_eof_is_worker_closure(self):
        process = self.worker("pass")
        with self.assertRaisesRegex(RuntimeError, "closed before final"):
            host.read_line(process, time.monotonic() + 1)

    def test_request_collection_is_bounded_before_guest_start(self):
        incoming = io.BytesIO(b"x" * (3 * 1024 * 1024) + b"\n")
        with mock.patch.object(host.sys, "argv", ["fixture", "/bin/true", "--probe"]), \
                mock.patch.object(host.sys, "stdin", io.TextIOWrapper(incoming)), \
                mock.patch.object(host.shutil, "which", return_value="fixture"), \
                mock.patch.object(host.subprocess, "Popen") as launch:
            with self.assertRaisesRegex(SystemExit, "bounded newline-terminated request"):
                host.main()
            self.assertEqual(incoming.tell(), 2 * 1024 * 1024 + 1)
            launch.assert_not_called()

    def test_preflight_is_not_launched_outside_the_sealed_policy(self):
        class LaunchObserved(Exception):
            pass

        def inspect(command, **kwargs):
            self.assertEqual(command[0], "systemd-run")
            for required in ("MemoryMax=268435456", "MemorySwapMax=0", "CPUQuota=100%",
                             "TasksMax=2", "--unshare-all", "--clearenv", "--ro-bind"):
                self.assertIn(required, command)
            self.assertEqual(command[-2:], ["/worker", "--preflight-measured"])
            raise LaunchObserved

        incoming = io.BytesIO(b'{"invocation_id":"preflight-boundary"}\n')
        with mock.patch.object(host.sys, "argv", ["fixture", "/bin/true"]), \
                mock.patch.object(host.sys, "stdin", io.TextIOWrapper(incoming)), \
                mock.patch.object(host.shutil, "which", return_value="fixture"), \
                mock.patch.object(host.subprocess, "Popen", side_effect=inspect):
            with self.assertRaises(LaunchObserved):
                host.main()

    def test_preflight_exact_shared_output_cap(self):
        code = "import sys; sys.stdin.buffer.readline(); sys.stderr.buffer.write(b'e'*32768); sys.stdout.buffer.write(b'x'*32767+b'\\n')"
        result = self.preflight_fixture([sys.executable, "-c", code], "{}\n")
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.stdout, "x" * 32767 + "\n")
        self.assertEqual(result.stderr, "e" * 32768)

    def test_preflight_one_over_shared_output_cap(self):
        code = "import sys,time; sys.stdin.buffer.readline(); sys.stderr.buffer.write(b'e'*32768); sys.stdout.buffer.write(b'x'*32768+b'\\n'); sys.stdout.buffer.flush(); time.sleep(5)"
        with self.assertRaisesRegex(RuntimeError, "resource_exhausted: preflight output"):
            self.preflight_fixture([sys.executable, "-c", code], "{}\n")

    def test_preflight_write_backpressure_has_a_deadline(self):
        with mock.patch.object(host, "SETUP_SECONDS", 0.2):
            started = time.monotonic()
            with self.assertRaises(subprocess.TimeoutExpired):
                self.preflight_fixture([sys.executable, "-c", "import time; time.sleep(5)"], "x" * 100000 + "\n")
            self.assertLess(time.monotonic() - started, 1.5)

    def test_preflight_closed_pipes_do_not_hide_live_process(self):
        code = "import os,time; os.close(0); os.close(1); os.close(2); time.sleep(5)"
        with mock.patch.object(host, "SETUP_SECONDS", 0.2):
            with self.assertRaises(subprocess.TimeoutExpired):
                self.preflight_fixture([sys.executable, "-c", code], "{}\n")

    def test_preflight_rejection_keeps_exit_and_utf8_output(self):
        code = "import sys; sys.stdin.buffer.readline(); print('é'); sys.exit(2)"
        result = self.preflight_fixture([sys.executable, "-c", code], "{}\n")
        self.assertEqual((result.returncode, result.stdout, result.stderr), (2, "é\n", ""))

    def test_preflight_record_requires_newline(self):
        code = "import sys; sys.stdin.buffer.readline(); sys.stdout.write('{}')"
        with self.assertRaisesRegex(RuntimeError, "protocol_violation: preflight framing"):
            self.preflight_fixture([sys.executable, "-c", code], "{}\n")

    def test_preflight_measurement_happens_before_eof_release(self):
        observed = []

        def measure(process):
            self.assertIsNone(process.poll())
            self.assertFalse(process.stdin.closed)
            observed.append("measured")

        code = "import sys; sys.stdin.buffer.readline(); print('{}',flush=True); assert sys.stdin.buffer.read()==b''; sys.stderr.write('released')"
        result = self.preflight_fixture([sys.executable, "-c", code], "{}\n", measure)
        self.assertEqual((result.returncode, result.stdout, result.stderr), (0, "{}\n", "released"))
        self.assertEqual(observed, ["measured"])

    def test_preflight_measurement_failure_reaps_the_waiting_process(self):
        observed = []

        def measure(process):
            observed.append(process)
            raise RuntimeError("memory.peak unavailable")

        code = "import sys; sys.stdin.buffer.readline(); print('{}',flush=True); sys.stdin.buffer.read()"
        with self.assertRaisesRegex(RuntimeError, "memory.peak unavailable"):
            self.preflight_fixture([sys.executable, "-c", code], "{}\n", measure)
        self.assertEqual(len(observed), 1)
        self.assertIsNotNone(observed[0].poll())

    def test_preflight_missing_measurement_frame_keeps_its_deadline(self):
        callback = mock.Mock()
        code = "import sys; sys.stdin.buffer.readline(); sys.stdout.write('{'); sys.stdout.flush(); sys.stdin.buffer.read()"
        with mock.patch.object(host, "SETUP_SECONDS", 0.2):
            with self.assertRaises(subprocess.TimeoutExpired):
                self.preflight_fixture([sys.executable, "-c", code], "{}\n", callback)
        callback.assert_not_called()

    def test_admission_peak_uses_the_live_kernel_counter_not_systemd_cache(self):
        state = {"ActiveState": "active", "MainPID": "42", "ControlGroup": "/fixture", "MemoryPeak": "1740800"}
        with mock.patch.object(host, "properties", return_value=state), \
                mock.patch("builtins.open", return_value=io.BytesIO(b"7495680\n")) as opened:
            self.assertEqual(host.read_admission_peak("fixture.service"), 7495680)
            opened.assert_called_once_with("/sys/fs/cgroup/fixture/memory.peak", "rb")

    def test_missing_or_invalid_kernel_peak_has_no_cached_fallback(self):
        state = {"ActiveState": "active", "MainPID": "42", "ControlGroup": "/fixture", "MemoryPeak": "1740800"}
        with mock.patch.object(host, "properties", return_value=state):
            with mock.patch("builtins.open", side_effect=FileNotFoundError):
                with self.assertRaises(FileNotFoundError):
                    host.read_admission_peak("fixture.service")
            for data in (b"0\n", b"not set\n", b"-1\n", b"123", b"9" * 129 + b"\n"):
                with self.subTest(data=data), mock.patch("builtins.open", return_value=io.BytesIO(data)):
                    with self.assertRaisesRegex(RuntimeError, "memory.peak"):
                        host.read_admission_peak("fixture.service")
        for state in ({"ActiveState": "inactive", "MainPID": "0", "ControlGroup": "/fixture"},
                      {"ActiveState": "active", "MainPID": "42", "ControlGroup": ""}):
            with mock.patch.object(host, "properties", return_value=state), mock.patch("builtins.open") as opened:
                with self.assertRaisesRegex(RuntimeError, "measurement boundary"):
                    host.read_admission_peak("fixture.service")
                opened.assert_not_called()


@unittest.skipUnless(CONTAINMENT, "use --containment for local namespace/cgroup checks")
class ContainmentTests(unittest.TestCase):
    repo = pathlib.Path(__file__).resolve().parents[2]
    worker = str(repo / "target/linux-static/x86_64-unknown-linux-gnu/release/anvl-host")
    probe = str(repo / "target/linux-static/x86_64-unknown-linux-gnu/release/anvl-host-probe")
    generator = str(repo / "target/debug/examples/request")

    def request(self, scenario="echo"):
        return subprocess.check_output([self.generator, "wasmi", "linux-admission", scenario],
                                       text=True, timeout=5)

    def probe_request(self, mode):
        return json.dumps({"schema": "anvl-sandbox-probe/1", "invocation_id": "admission-probe",
            "deny_path": str(self.repo / "Cargo.toml"), "environment": "linux-controlled", "mode": mode}) + "\n"

    def test_valid_normal_and_maximum_admission(self):
        for scenario in ("echo", "max"):
            with self.subTest(scenario=scenario):
                request = self.request(scenario)
                if scenario == "max":
                    import base64
                    self.assertEqual(len(base64.b64decode(json.loads(request)["module_base64"])), 1048576)
                started = time.monotonic()
                result, peak = host.run_preflight(self.worker, "bwrap", request)
                self.assertEqual((result.returncode, json.loads(result.stdout)["class"]), (0, "accepted"))
                self.assertGreater(peak, 0)
                self.assertLess(peak, 134217728)
                self.assertLess(time.monotonic() - started, 7)
                print(f"Linux {scenario} admission-completion kernel peak: {peak} bytes")

    def test_exact_rejections_and_no_guest_execution(self):
        original = json.loads(self.request())
        for expected in ("protocol_violation", "capability_denied", "capability_revoked"):
            request = json.loads(json.dumps(original))
            if expected == "protocol_violation":
                request["module_base64"] = "AA=="
            elif expected == "capability_denied":
                request["grant"]["action"] = "wrong"
            else:
                request["revocations"] = [{"lineage": request["grant"]["lineage"], "through_generation": 1}]
            result, peak = host.run_preflight(self.worker, "bwrap", json.dumps(request) + "\n")
            self.assertGreater(peak, 0)
            self.assertEqual(result.returncode, 2)
            self.assertEqual(json.loads(result.stdout), {"schema": "anvl-host-preflight/0.1",
                "invocation_id": "linux-admission", "class": expected})

    def test_native_escape_probe_before_execution(self):
        result, peak = host.run_preflight(self.probe, "bwrap", self.probe_request("escape"))
        self.assertGreater(peak, 0)
        self.assertEqual((result.returncode, json.loads(result.stdout)["class"]), (0, "accepted"))

    def test_missing_namespace_or_cgroup_has_no_fallback(self):
        with self.assertRaises((RuntimeError, subprocess.CalledProcessError)):
            host.run_preflight(self.worker, "/anvl-missing-bwrap", self.request())
        with mock.patch.dict(os.environ, {"DBUS_SESSION_BUS_ADDRESS": "unix:path=/anvl-missing-bus"}):
            with self.assertRaises((RuntimeError, subprocess.CalledProcessError)):
                host.run_preflight(self.worker, "bwrap", self.request())

    def test_missing_peak_fails_closed_and_stops_the_whole_boundary(self):
        with mock.patch.object(host, "read_admission_peak", side_effect=FileNotFoundError), \
                mock.patch.object(host, "contained_command", wraps=host.contained_command) as launch:
            with self.assertRaises(FileNotFoundError):
                host.run_preflight(self.worker, "bwrap", self.request())
        unit = launch.call_args.args[2]
        state = host.properties(unit)
        if state["LoadState"] != "not-found":
            self.assertIn(state["ActiveState"], ("inactive", "failed"))
            self.assertEqual(state["MainPID"], "0")
            events = pathlib.Path("/sys/fs/cgroup" + state["ControlGroup"] + "/cgroup.events")
            if state["ControlGroup"] and events.exists():
                self.assertIn("populated 0", events.read_text().splitlines())

    def test_native_output_cpu_setup_and_crash_faults(self):
        for mode in ("output", "cpu", "setup", "crash", "truncated"):
            with self.subTest(mode=mode):
                started = time.monotonic()
                with self.assertRaises((RuntimeError, subprocess.TimeoutExpired)):
                    host.run_preflight(self.probe, "bwrap", self.probe_request(mode))
                self.assertLess(time.monotonic() - started, 8)

    def test_memory_pressure_is_bounded_by_the_cgroup(self):
        unit = f"anvl-admission-test-{uuid.uuid4().hex[:8]}.service"
        command = host.contained_command(self.probe, "bwrap", unit, "--preflight")
        command.remove("--quiet")  # Keep the service manager's own final accounting.
        result = subprocess.run(command, input=self.probe_request("memory"),
                                text=True, capture_output=True, timeout=7)
        try:
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("oom-kill", result.stderr)
            state = host.properties(unit)
            self.assertIn(state["ActiveState"], ("inactive", "failed"))
            self.assertEqual(state["MainPID"], "0")
        finally:
            subprocess.run(["systemctl", "--user", "stop", unit], capture_output=True, timeout=2)
            subprocess.run(["systemctl", "--user", "reset-failed", unit], capture_output=True, timeout=2)
        print("Linux protected memory fault:", result.stderr.strip())


if __name__ == "__main__":
    unittest.main()
