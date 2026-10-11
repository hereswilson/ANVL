"""Focused launcher checks, run and archived by worker_tests.py."""
if not __debug__:
    raise SystemExit("CLI boundary checks require enabled assertions")

from copy import deepcopy
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

import anvl_log


def completion_contract():
    report = {"main_code": 1, "main_status": 0, "client_status": 0,
              "main_result": "success", "unit_result": "success", "reaped": True,
              "deadline_exceeded": False, "peak_memory_bytes": 140_000_000,
              "peak_source": "cgroup.memory.peak_stop_post"}
    receipt = {"state": "complete", "exit_code": 0, "validated_return": 0,
               "diagnostic_memory_bytes": 1_073_741_824, "stdout_flushed": True,
               "stdout_bytes": 14, "stderr_bytes": 0, "adapter_failure": None,
               "boundary_failure": None, "host_attempts": 4, "host_responses": 4,
               "dispatched_calls": 4}
    accepted = 0
    for code in (0, 2, 4, 5):
        r, w = deepcopy(report), deepcopy(receipt)
        r.update(main_status=code, client_status=code,
                 main_result="exit-code" if code else "success",
                 unit_result="exit-code" if code else "success")
        w.update(exit_code=code, validated_return=code, stdout_flushed=code == 0)
        assert anvl_log.completion(r, w) == code, (code, r, w)
        accepted += 1
    for state, code in (("invocation", 3), ("input_open_failed", 4)):
        r = dict(report, main_status=code, client_status=code,
                 main_result="exit-code", unit_result="exit-code")
        for written in (True, False):
            w = {"state": state, "exit_code": code, "diagnostic_written": written,
                 "diagnostic_memory_bytes": 1_073_741_824}
            assert anvl_log.completion(r, w) == code, (r, w)
            accepted += 1
    rejected = 0
    mutations = [
        (0, "main_code", 2), (0, "main_code", True), (0, "main_status", False),
        (0, "client_status", 3), (0, "client_status", False),
        (0, "main_result", "timeout"), (0, "unit_result", "client-failure"),
        (0, "reaped", False), (0, "reaped", 1), (0, "deadline_exceeded", True),
        (0, "deadline_exceeded", 0), (0, "peak_memory_bytes", 0),
        (0, "peak_memory_bytes", True), (0, "peak_source", "unavailable"),
        (1, "state", "stopped"), (1, "exit_code", False),
        (1, "validated_return", False), (1, "validated_return", 2),
        (1, "stdout_flushed", False), (1, "stdout_flushed", 1),
        (1, "adapter_failure", "OutputByteLimit"), (1, "boundary_failure", {}),
        (1, "stdout_bytes", -1), (1, "stdout_bytes", True),
        (1, "stderr_bytes", 1_048_576), (1, "host_responses", 3),
        (1, "dispatched_calls", True), (1, "diagnostic_memory_bytes", 512),
    ]
    for side, key, value in mutations:
        pair = [deepcopy(report), deepcopy(receipt)]
        pair[side][key] = value
        assert anvl_log.completion(*pair) == 125, ("accepted malformed outcome", side, key, value)
        rejected += 1
    for side, source in enumerate((report, receipt)):
        for key in source:
            pair = [deepcopy(report), deepcopy(receipt)]
            del pair[side][key]
            assert anvl_log.completion(*pair) == 125, ("accepted missing field", side, key)
            rejected += 1
    for bad in (None, [], "", 0):
        assert anvl_log.completion(bad, receipt) == anvl_log.completion(report, bad) == 125
        rejected += 2
    # Kernel enforcement is distinct from whether a sampled peak fits a limit.
    assert anvl_log.completion(dict(report, peak_memory_bytes=1_073_741_825), receipt) == 0
    return {"valid_outcomes": accepted + 1, "rejected_outcomes": rejected}


def windows_completion_contract():
    report = {"ProcessId": 123, "ExitCode": 0, "DeadlineExceeded": False,
              "Reaped": True, "PeakJobCommitBytes": 140_000_000,
              "PeakProcessCommitBytes": 130_000_000, "ElapsedMilliseconds": 25}
    receipt = {"state": "complete", "exit_code": 0, "validated_return": 0,
               "diagnostic_memory_bytes": 1_073_741_824, "stdout_flushed": True,
               "stdout_bytes": 14, "stderr_bytes": 0, "adapter_failure": None,
               "boundary_failure": None, "host_attempts": 4, "host_responses": 4,
               "dispatched_calls": 4}
    def complete(native, worker):
        return anvl_log.completion(native, worker, backend="windows")
    for code in (0, 2, 4, 5):
        assert complete(dict(report, ExitCode=code),
                        dict(receipt, exit_code=code, validated_return=code, stdout_flushed=code == 0)) == code
    for state, code in (("invocation", 3), ("input_open_failed", 4)):
        assert complete(dict(report, ExitCode=code),
                        {"state": state, "exit_code": code, "diagnostic_written": False,
                         "diagnostic_memory_bytes": 1_073_741_824}) == code
    rejected = 0
    for key, value in (("ProcessId", 0), ("ProcessId", True), ("ProcessId", -1),
                       ("ExitCode", False), ("ExitCode", 125), ("ExitCode", 2),
                       ("DeadlineExceeded", True), ("DeadlineExceeded", 0),
                       ("Reaped", False), ("Reaped", 1), ("PeakJobCommitBytes", 0),
                       ("PeakProcessCommitBytes", True), ("ElapsedMilliseconds", -1)):
        assert complete(dict(report, **{key: value}), receipt) == 125, (key, value)
        rejected += 1
    for key in report:
        altered = dict(report)
        del altered[key]
        assert complete(altered, receipt) == 125, key
        rejected += 1
    for key, value in (("stdout_flushed", False), ("validated_return", False),
                       ("state", "stopped"), ("boundary_failure", {}),
                       ("adapter_failure", "OutputByteLimit"), ("host_responses", 3)):
        assert complete(report, dict(receipt, **{key: value})) == 125, (key, value)
        rejected += 1
    return {"valid_outcomes": 6, "rejected_outcomes": rejected}


def receipt_contract():
    with tempfile.TemporaryDirectory(prefix="anvl-launcher-receipts-") as scratch:
        path = Path(scratch) / "receipt.json"
        path.write_bytes(b'{"state":"complete","exit_code":0}')
        assert anvl_log.read_receipt(path) == {"state": "complete", "exit_code": 0}
        rejected = 0
        malformed = [b"", b"[]", b"null", b"\xff", b"{}garbage",
                     b'{"exit_code":4,"exit_code":0}', b'{"value":NaN}',
                     b'{"value":Infinity}', b'{"value":-Infinity}',
                     b" " * 16385, b"[" * 2000 + b"]" * 2000]
        for raw in malformed:
            path.write_bytes(raw)
            try:
                anvl_log.read_receipt(path)
            except (OSError, ValueError, RecursionError):
                rejected += 1
            else:
                raise AssertionError(("accepted malformed receipt", raw[:40]))
        path.unlink()
        invalid_entries = [path, Path(scratch)]
        target = Path(scratch)
        if os.name != "nt":
            target = Path(scratch) / "fifo"
            os.mkfifo(target)
            invalid_entries.append(target)
        link = Path(scratch) / "link"
        reparse_created = False
        try:
            link.symlink_to(target, target_is_directory=os.name == "nt")
            invalid_entries.append(link)
            reparse_created = True
        except OSError:
            if os.name != "nt":
                raise
        for invalid in invalid_entries:
            try:
                anvl_log.read_receipt(invalid)
            except (OSError, ValueError):
                rejected += 1
            else:
                raise AssertionError(("accepted missing/nonregular receipt", str(invalid)))
        return {"valid_receipts": 1, "rejected_receipts": rejected,
                "symlink_or_reparse_fixture_created": reparse_created}


def windows_completion_fault_control():
    before = windows_completion_contract()
    original = anvl_log.completion
    try:
        # Deliberate call-boundary fault: falsely attest a flush. The unchanged
        # independent negative must reject precisely that behavior, not setup.
        def ignored_flush(report, receipt, **options):
            return original(report, dict(receipt, stdout_flushed=True), **options)
        anvl_log.completion = ignored_flush
        try:
            windows_completion_contract()
        except AssertionError as error:
            assert error.args == (("stdout_flushed", False),), error.args
        else:
            raise AssertionError("ignored-flush fault survived")
    finally:
        anvl_log.completion = original
    assert windows_completion_contract() == before
    return {"ignored_flush_fault_caught": True, "restored_positive": before,
            "scope": "In-memory call-boundary fault, not a production-source mutation"}


def command(repo, evidence, scenario):
    script = repo / "experiments/log-cli-001/live-cli/anvl_log.py"
    arguments, data = ["--", "-"], b""
    caller = evidence
    environment = None
    expected = (0, b'{"groups":[]}\n', b"")
    if scenario in ("file", "relative"):
        if scenario == "relative":
            caller = evidence / "caller %n dir"
            caller.mkdir()
        selected = caller / "selected log.jsonl"
        selected.write_bytes(b'{"service":"a b","level":"info","duration_ms":7}\n')
        arguments = ["--service", "a b", "--", selected.name if scenario == "relative" else str(selected)]
        data = b"\xffnot selected\n"
        expected = (0, b'{"groups":[{"service":"a b","count":1,"duration_sum_ms":7,"duration_max_ms":7}]}\n', b"")
    elif scenario == "encoding":
        data = b"\xff\n"
        expected = (2, b"", b"anvl-log: encoding line=1\n")
    elif scenario == "invocation":
        arguments = ["--max-depth", "0", "--", str(evidence / "missing-private-input")]
        expected = (3, b"", b"anvl-log: invocation line=0\n")
    elif scenario == "invalid-utf8-argument":
        arguments = (["--service", "\udcff", "--", "-"] if os.name == "nt"
                     else [b"--service", b"\xff", b"--", b"-"])
        expected = (3, b"", b"anvl-log: invocation line=0\n")
    elif scenario == "unicode-quoting":
        arguments = ["--service", 'café "x" \\', "--", "-"]
        data = b'{"service":"caf\xc3\xa9 \\"x\\" \\\\","level":"info","duration_ms":7}\n'
        expected = (0, b'{"groups":[{"service":"caf\xc3\xa9 \\"x\\" \\\\","count":1,"duration_sum_ms":7,"duration_max_ms":7}]}\n', b"")
    elif scenario == "open":
        arguments = ["--", str(evidence / "missing-private-input")]
        expected = (4, b"", b"anvl-log: io line=0\n")
    elif scenario == "budget":
        data = b'{"service":"api","level":"info","duration_ms":1}\n' * 16
        expected = (125, b"", b"")  # Existing failure must not become CLI success.
    elif scenario == "unsupported":
        assert sys.platform not in ("linux", "win32")
        expected = (125, b"", b"")
    elif scenario == "closed-stdin":
        expected = (125, b"", b"")
    elif scenario == "unavailable-backend":
        environment = dict(os.environ, PATH=str(evidence / "no-supervisor-tools"))
        expected = (125, b"", b"")
    elif scenario == "unavailable-bus":
        environment = dict(os.environ, DBUS_SESSION_BUS_ADDRESS="unix:path=/anvl-test-no-such-session-bus",
                           SYSTEMD_LOG_TARGET="console")
        expected = (125, b"", b"")
    else:
        assert scenario == "empty"
    argv = [sys.executable, "-B", str(script), *arguments]
    if scenario == "closed-stdin":
        if os.name == "nt":
            # Windows exec-wrapper status is not the launched CLI's status.
            # Inject the closed descriptor in the actual launcher process.
            argv = [sys.executable, "-B", "-c",
                    "import os,sys,runpy; from pathlib import Path; "
                    "p=sys.argv[1]; sys.path.insert(0,str(Path(p).parent)); "
                    "sys.argv=sys.argv[1:]; os.close(0); runpy.run_path(p,run_name='__main__')",
                    str(script), *arguments]
        else:
            argv = [sys.executable, "-c",
                    "import os,sys; os.close(0); os.execv(sys.executable,[sys.executable,'-B',*sys.argv[1:]])",
                    str(script), *arguments]
    result = subprocess.run(argv, input=data, capture_output=True, timeout=90, cwd=caller, env=environment)
    prefix = evidence / ("launcher-" + scenario)
    prefix.with_suffix(".stdout").write_bytes(result.stdout)
    prefix.with_suffix(".stderr").write_bytes(result.stderr)
    detail = {"argv": [os.fsdecode(value) for value in argv], "cwd": str(caller),
              "exit_code": result.returncode, "expected_exit": expected[0],
              "stdout_bytes": len(result.stdout), "stderr_bytes": len(result.stderr)}
    prefix.with_suffix(".json").write_text(json.dumps(detail, indent=2) + "\n")
    assert (result.returncode, result.stdout, result.stderr) == expected, (detail, result.stdout, result.stderr)
    return detail


def setup_full_stderr(repo, evidence):
    import fcntl
    import signal
    read_fd, write_fd = os.pipe()
    process = None
    blocked_clients = set()
    last_observation = {}
    unavailable_samples = 0
    capacity = fcntl.fcntl(write_fd, fcntl.F_GETPIPE_SZ)
    filler = b"x" * capacity
    started = time.monotonic()
    try:
        os.set_blocking(write_fd, False)
        assert os.write(write_fd, filler) == capacity
        try:
            os.write(write_fd, b"!")
        except BlockingIOError:
            pass
        else:
            raise AssertionError("stderr fixture is not full")
        os.set_blocking(write_fd, True)
        pipe_link = os.readlink(f"/proc/self/fd/{write_fd}")
        environment = dict(os.environ, DBUS_SESSION_BUS_ADDRESS="unix:path=/anvl-test-no-such-session-bus",
                           SYSTEMD_LOG_TARGET="console")
        process = subprocess.Popen([sys.executable, "-B", str(repo / "experiments/log-cli-001/live-cli/anvl_log.py"),
                                    "--", "-"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                   stderr=write_fd, env=environment, start_new_session=True)
        while process.poll() is None:
            if time.monotonic() - started > 15:
                raise AssertionError("setup failure did not terminate")
            children = Path(f"/proc/{process.pid}/task/{process.pid}/children")
            try:
                child_ids = children.read_text().split()
                last_observation = {"launcher_pid":process.pid,
                                    "launcher_wait":Path(f"/proc/{process.pid}/wchan").read_text().strip(),
                                    "children":[]}
                for pid in child_ids:
                    child = Path("/proc") / pid
                    executable = (child / "exe").resolve().name
                    waiting = (child / "wchan").read_text().strip()
                    same_pipe = os.readlink(child / "fd/2") == pipe_link
                    last_observation["children"].append({"pid":int(pid), "exe":executable,
                                                         "wait":waiting, "same_stderr":same_pipe})
                    if executable == "systemd-run" and same_pipe and waiting == "anon_pipe_write":
                        blocked_clients.add(int(pid))
            except (FileNotFoundError, PermissionError):
                unavailable_samples += 1  # A child can exit/exec between reads.
            assert not blocked_clients, ("native setup logger blocked on application pipe", sorted(blocked_clients))
            time.sleep(0.01)
        output = process.communicate(timeout=1)[0]
        os.close(write_fd)
        write_fd = -1
        os.set_blocking(read_fd, False)
        drained = bytearray()
        while True:
            chunk = os.read(read_fd, capacity)
            if not chunk:
                break  # EOF independently proves no writer still holds this pipe.
            drained.extend(chunk)
        detail = {"exit_code":process.returncode, "stdout_bytes":len(output),
                  "pipe_capacity":capacity, "drained_bytes":len(drained), "eof":True,
                  "blocked_clients":sorted(blocked_clients),
                  "elapsed_ms":round((time.monotonic() - started) * 1000)}
        (evidence / "setup-full-stderr.json").write_text(json.dumps(detail, indent=2) + "\n")
        assert process.returncode == 125 and output == b"" and drained == filler, detail
        assert not blocked_clients, detail
        return detail
    finally:
        try:
            if process is not None:
                try:
                    os.killpg(process.pid, signal.SIGKILL)  # This fixture's private session only.
                except ProcessLookupError:
                    pass  # Successful EOF normally means the group is already gone.
                process.wait(timeout=3)
        finally:
            if process is not None:
                process.stdout.close()
            if write_fd >= 0:
                os.close(write_fd)
            os.close(read_fd)
        # Evidence I/O must not prevent process/descriptor cleanup, including
        # when the launcher exited but a failed descendant retained its pipes.
        (evidence / "setup-full-stderr-observation.json").write_text(json.dumps({
            "last":last_observation, "blocked_clients":sorted(blocked_clients),
            "unavailable_samples":unavailable_samples,
            "elapsed_ms":round((time.monotonic() - started) * 1000)}, indent=2) + "\n")
