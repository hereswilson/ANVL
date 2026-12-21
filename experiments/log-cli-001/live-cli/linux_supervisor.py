"""Private LOG resource supervisor; a process report is not ANVL completion."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import uuid

CGROUP_ROOT = Path("/sys/fs/cgroup")
CONTROL_SECONDS = 1.0
SETUP_SECONDS = 3.0
CLEANUP_SECONDS = 3.0
FIELDS = ("LoadState", "ActiveState", "SubState", "MainPID", "ExecMainPID", "ExecMainCode",
          "ExecMainStatus", "Result", "ControlGroup", "CPUUsageNSec")


def properties(unit):
    result = subprocess.run(["systemctl", "--user", "show", unit, "-p", ",".join(FIELDS)],
                            capture_output=True, text=True, timeout=CONTROL_SECONDS, check=False)
    if len(result.stdout) > 16384 or len(result.stderr) > 16384:
        raise RuntimeError("oversize systemd control reply")
    values = dict(line.split("=", 1) for line in result.stdout.splitlines() if "=" in line)
    if result.returncode and values.get("LoadState") != "not-found":
        raise RuntimeError("systemd control unavailable")
    return values


def group_path(relative, unit):
    if not relative.startswith("/") or ".." in Path(relative).parts or Path(relative).name != unit:
        raise RuntimeError("unexpected unit cgroup")
    return CGROUP_ROOT / relative.lstrip("/")


def populated(group):
    if group is None:
        return None
    try:
        fields = dict(line.split() for line in (group / "cgroup.events").read_text().splitlines())
    except FileNotFoundError:
        return False  # The kernel cannot remove a cgroup with live processes.
    return fields["populated"] != "0"


def stop_and_reap(unit, process, group):
    failure = None
    try:
        # Stop the service, not merely its client. Native deadlines remain active
        # even if our control connection subsequently fails.
        subprocess.run(["systemctl", "--user", "stop", "--no-block", unit],
                       capture_output=True, timeout=CONTROL_SECONDS, check=False)
        end = time.monotonic() + CLEANUP_SECONDS
        while True:
            state = properties(unit)
            if state.get("ControlGroup"):
                group = group_path(state["ControlGroup"], unit)
            absent = state.get("LoadState") == "not-found"
            inactive = absent or state.get("ActiveState") in ("inactive", "failed")
            empty = populated(group) is False or (group is None and absent)
            # Not-found before the launch request is processed is not reaping.
            if inactive and empty and process.poll() is not None:
                break
            if time.monotonic() >= end:
                raise RuntimeError("whole-cgroup reaping unconfirmed")
            time.sleep(0.01)
    except (OSError, RuntimeError, subprocess.TimeoutExpired) as error:
        failure = error
        try:
            subprocess.run(["systemctl", "--user", "kill", "--kill-whom=all", "--signal=KILL", unit],
                           capture_output=True, timeout=CONTROL_SECONDS, check=False)
        except (OSError, subprocess.TimeoutExpired):
            pass  # Still reap the client and confirm the group below.
    finally:
        try:
            process.wait(timeout=CONTROL_SECONDS)
        except subprocess.TimeoutExpired as error:
            failure = failure or error
            process.kill()
            process.wait(timeout=CONTROL_SECONDS)
    if failure is not None:
        # Also cancel a launch/stop request which raced the failed query/client.
        try:
            subprocess.run(["systemctl", "--user", "stop", "--no-block", unit],
                           capture_output=True, timeout=CONTROL_SECONDS, check=False)
        except (OSError, subprocess.TimeoutExpired):
            pass
        end = time.monotonic() + CLEANUP_SECONDS
        confirmed = False
        while time.monotonic() < end:
            if group is not None and populated(group) is False:
                confirmed = True
                break
            try:
                state = properties(unit)
                if state.get("ControlGroup"):
                    group = group_path(state["ControlGroup"], unit)
                if state.get("LoadState") == "not-found":
                    confirmed = True
                    break
            except (OSError, RuntimeError, subprocess.TimeoutExpired):
                pass
            time.sleep(0.01)
        # Original failure is retained; cleanup cannot turn it into success.
        raise RuntimeError(f"supervision failed; client reaped; group_empty={confirmed}") from failure
    subprocess.run(["systemctl", "--user", "reset-failed", unit],
                   capture_output=True, timeout=CONTROL_SECONDS, check=False)
    return group


def run(executable, arguments, stdin, stdout, stderr, *, memory_bytes, deadline_ms, tasks_max,
        same_directory=False):
    if sys.platform != "linux" or not (CGROUP_ROOT / "cgroup.controllers").is_file():
        raise RuntimeError("cgroup v2 unavailable")
    if type(same_directory) is not bool:
        raise ValueError("same_directory must be boolean")
    if not Path(executable).is_absolute() or any(type(value) is not int or value <= 0
                                               for value in (memory_bytes, deadline_ms, tasks_max)):
        raise ValueError("absolute executable and explicit positive limits required")
    if any(not isinstance(value, str) or "\0" in value for value in [executable, *arguments]):
        raise ValueError("invalid worker arguments")
    if sum(len(value) for value in [executable, *arguments]) > 65536:
        raise ValueError("worker arguments too large")
    for stream in (stdin, stdout, stderr):
        fd = stream if isinstance(stream, int) else stream.fileno()
        if fd < 0:
            raise ValueError("selected stream is closed")
        os.fstat(fd)

    with tempfile.TemporaryDirectory(prefix="anvl-log-") as directory:
        return run_unit(executable, arguments, stdin, stdout, stderr, memory_bytes, deadline_ms,
                        tasks_max, Path(directory) / "stop.json", same_directory)


def run_unit(executable, arguments, stdin, stdout, stderr, memory_bytes, deadline_ms, tasks_max, receipt,
             same_directory=False):
    unit = "anvl-log-" + uuid.uuid4().hex + ".service"
    # systemd command syntax, not a shell: quote each token, escape specifiers,
    # and ':' disables environment expansion for this fixed trusted hook.
    hook = ":" + " ".join(json.dumps(value, ensure_ascii=False).replace("%", "%%") for value in
                         [sys.executable, "-I", str(Path(__file__).resolve()), "--peak", unit, str(receipt)])
    policy = ["Type=exec", "RemainAfterExit=no", "Restart=no", "MemoryAccounting=yes",
              f"MemoryMax={memory_bytes}", "MemorySwapMax=0", f"TasksMax={tasks_max}",
              f"RuntimeMaxSec={deadline_ms}ms", "RuntimeRandomizedExtraSec=0",
              "TimeoutStartSec=2s", "TimeoutStopSec=250ms", "KillMode=control-group",
              "KillSignal=SIGTERM", "FinalKillSignal=SIGKILL", "SendSIGKILL=yes",
              "OOMPolicy=kill", "NoNewPrivileges=yes", "ExecStopPost=" + hook]
    command = ["systemd-run", "--user", "--no-ask-password", "--quiet", "--pipe", "--wait",
               "--expand-environment=no", "--unit=" + unit]
    if same_directory:
        command.append("--same-dir")
    for property_value in policy:
        command += ["--property=" + property_value]
    command += ["--", sys.executable, "-I", str(Path(__file__).resolve()), "--guard", unit,
                str(memory_bytes), str(tasks_max), executable, *arguments]
    started = time.monotonic()
    # --quiet leaves errors enabled. Suppress only the client's native logging;
    # keep the exact worker descriptors, including its contained diagnostics.
    process = subprocess.Popen(command, stdin=stdin, stdout=stdout, stderr=stderr, close_fds=True,
                               env=dict(os.environ, SYSTEMD_LOG_TARGET="null"))
    group = None
    peak = None
    peak_source = "unavailable"
    state = {}
    forced_deadline = False
    try:
        while True:
            state = properties(unit)
            if state.get("ControlGroup"):
                group = group_path(state["ControlGroup"], unit)
            if process.poll() is not None:
                break
            if time.monotonic() > started + SETUP_SECONDS + deadline_ms / 1000:
                forced_deadline = True
                break
            time.sleep(0.01)
        terminal = state.copy()  # Cleanup must not overwrite OOM/timeout evidence.
        stopped = None
        try:
            with receipt.open("rb") as stream:
                data = stream.read(4097)
            if len(data) > 4096:
                raise ValueError("oversize hook report")
            stopped = json.loads(data)
            group = group_path(stopped["cgroup"], unit)
            if type(stopped["peak"]) is not int or stopped["peak"] <= 0:
                raise ValueError("invalid peak")
        except (OSError, ValueError, KeyError, TypeError):
            stopped = None
        if stopped is not None:
            peak = stopped["peak"]
            peak_source = "cgroup.memory.peak_stop_post"
        if terminal.get("LoadState") == "not-found" and stopped is None:
            raise RuntimeError("contained service outcome unavailable")
    finally:
        group = stop_and_reap(unit, process, group)
    # The hook's main outcome is distinct from systemd-run/hook success.
    main_code = int(terminal.get("ExecMainCode", "0"))
    main_status = int(terminal.get("ExecMainStatus", "0"))
    final_result = terminal.get("Result") if terminal.get("LoadState") != "not-found" else None
    main_result = None
    if stopped is not None:
        import signal
        main_code = {"exited": 1, "killed": 2, "dumped": 3}.get(stopped.get("exit_code"), 0)
        status = stopped.get("exit_status", "")
        main_status = int(status) if status.isdecimal() else int(getattr(signal, "SIG" + status, 0))
        main_result = stopped.get("service_result")
    final_result = final_result or main_result
    if process.returncode != 0 and final_result == "success":
        final_result = "client-failure"
    return {
        "unit": unit, "cgroup_path": str(group) if group else None,
        "main_pid": int(terminal.get("ExecMainPID", "0")) or None,
        "main_code": main_code, "main_status": main_status,
        "main_result": main_result,
        "unit_result": "supervisor-deadline" if forced_deadline else final_result,
        "deadline_exceeded": forced_deadline or final_result == "timeout" or main_result == "timeout",
        "client_status": process.returncode,
        "peak_memory_bytes": peak, "peak_source": peak_source,
        "reaped": True, "elapsed_ms": round((time.monotonic() - started) * 1000)
    }


def record_peak(unit, receipt):
    # ExecStopPost runs before service teardown (not RemainAfterExit's prune).
    # Control commands may occupy a control subgroup: read the SERVICE parent.
    try:
        relative = Path("/proc/self/cgroup").read_text().strip().split("0::", 1)[1]
        path = Path(relative)
        if path.name == "control":
            path = path.parent
        group = group_path(str(path), unit)
        record = {"cgroup": str(path), "peak": int((group / "memory.peak").read_text()),
                  "service_result": os.environ.get("SERVICE_RESULT", ""),
                  "exit_code": os.environ.get("EXIT_CODE", ""),
                  "exit_status": os.environ.get("EXIT_STATUS", "")}
        data = json.dumps(record).encode()
        if len(data) > 4096:
            raise ValueError("oversize peak report")
        with open(receipt, "xb") as stream:
            stream.write(data)
    except (OSError, ValueError, IndexError, RuntimeError):
        raise SystemExit(126)  # Never contaminate application stdout/stderr.


def exec_contained(unit, memory_bytes, tasks_max, executable, arguments):
    # Trusted startup, not an ANVL API. The application has not opened/read input.
    # No sandbox claim: the native worker still has the caller's OS user authority.
    try:
        lines = Path("/proc/self/cgroup").read_text().splitlines()
        if len(lines) != 1 or not lines[0].startswith("0::"):
            raise RuntimeError("not unified cgroup")
        group = group_path(lines[0][3:], unit)
        expected = {"memory.max": str(memory_bytes), "memory.swap.max": "0",
                    "pids.max": str(tasks_max), "memory.oom.group": "1"}
        if any((group / name).read_text().strip() != value for name, value in expected.items()):
            raise RuntimeError("enforcement unavailable")
    except (OSError, ValueError, RuntimeError):
        os.write(2, b"containment admission failed\n")
        raise SystemExit(125)
    os.execve(executable, [executable, *arguments], {})


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "--peak":
        record_peak(sys.argv[2], sys.argv[3])
        raise SystemExit(0)
    if len(sys.argv) < 6 or sys.argv[1] != "--guard":
        raise SystemExit(125)
    exec_contained(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5], sys.argv[6:])
