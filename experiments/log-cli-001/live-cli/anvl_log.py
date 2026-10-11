"""Private LOG diagnostic CLI: original limits, not a qualified stable profile."""
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile

import linux_supervisor

MEMORY_BYTES = 1_073_741_824
OUTPUT_BYTES = 1_048_576
RECEIPT_BYTES = 16_384


def completion(report, receipt, *, backend="linux"):
    """Reconcile trusted native/worker evidence; never infer ANVL from OS zero."""
    if type(report) is not dict or type(receipt) is not dict:
        return 125
    try:
        code = report["ExitCode"] if backend == "windows" else report["main_status"]
        if type(code) is not int or code not in (0, 2, 3, 4, 5):
            return 125
        if backend == "windows":
            if report["Reaped"] is not True or report["DeadlineExceeded"] is not False:
                return 125
            for key in ("ProcessId", "PeakJobCommitBytes", "PeakProcessCommitBytes"):
                if type(report[key]) is not int or report[key] <= 0:
                    return 125
            if type(report["ElapsedMilliseconds"]) is not int or report["ElapsedMilliseconds"] < 0:
                return 125
        elif backend == "linux":
            normal = "success" if code == 0 else "exit-code"
            for key, expected in (("main_code", 1), ("client_status", code)):
                if type(report[key]) is not int or report[key] != expected:
                    return 125
            if report["main_result"] != normal or report["unit_result"] != normal \
                    or report["reaped"] is not True or report["deadline_exceeded"] is not False:
                return 125
            if type(report["peak_memory_bytes"]) is not int or report["peak_memory_bytes"] <= 0 \
                    or report["peak_source"] != "cgroup.memory.peak_stop_post":
                return 125
        else:
            return 125
        for record, key, expected in ((receipt, "exit_code", code),
                                      (receipt, "diagnostic_memory_bytes", MEMORY_BYTES)):
            if type(record[key]) is not int or record[key] != expected:
                return 125
        if receipt["state"] in ("invocation", "input_open_failed"):
            expected = 3 if receipt["state"] == "invocation" else 4
            return code if code == expected and type(receipt["diagnostic_written"]) is bool else 125
        if receipt["state"] != "complete" or code == 3 \
                or type(receipt["validated_return"]) is not int or receipt["validated_return"] != code \
                or receipt["adapter_failure"] is not None or receipt["boundary_failure"] is not None:
            return 125
        if type(receipt["stdout_flushed"]) is not bool or (code == 0 and not receipt["stdout_flushed"]):
            return 125
        accepted = [receipt["stdout_bytes"], receipt["stderr_bytes"]]
        calls = [receipt[key] for key in ("host_attempts", "host_responses", "dispatched_calls")]
        if any(type(value) is not int or value < 0 for value in accepted + calls) \
                or sum(accepted) > OUTPUT_BYTES or len(set(calls)) != 1:
            return 125
        return code
    except (KeyError, TypeError, ValueError):
        return 125


def _unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate receipt field")
        result[key] = value
    return result


def _nonfinite(value):
    raise ValueError("nonfinite receipt value")


def read_receipt(path):
    # Fresh private scratch, read after reaping; no concurrent same-user attacker
    # isolation claim. Reject special entries before opening on Windows, where
    # POSIX no-follow/nonblocking flags are unavailable.
    before = None
    if os.name == "nt":
        before = os.lstat(path)
        if not stat.S_ISREG(before.st_mode) or before.st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT:
            raise ValueError("nonregular or reparse receipt")
        flags = os.O_RDONLY | os.O_BINARY | os.O_NOINHERIT
    else:
        flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
    fd = os.open(path, flags)
    try:
        opened = os.fstat(fd)
        if not stat.S_ISREG(opened.st_mode) or (before is not None and
                (before.st_dev, before.st_ino) != (opened.st_dev, opened.st_ino)):
            raise ValueError("nonregular receipt")
        with os.fdopen(fd, "rb", closefd=False) as stream:
            raw = stream.read(RECEIPT_BYTES + 1)
    finally:
        os.close(fd)
    if not raw or len(raw) > RECEIPT_BYTES:
        raise ValueError("missing or oversized receipt")
    value = json.loads(raw.decode("utf-8"), object_pairs_hook=_unique, parse_constant=_nonfinite)
    if type(value) is not dict:
        raise ValueError("nonobject receipt")
    return value


def main(arguments=None):
    if sys.platform not in ("linux", "win32"):
        return 125  # No unsupported/uncontained fallback.
    worker = Path(__file__).resolve().parents[3] / "target/release/examples/anvl-log-worker"
    arguments = list(sys.argv[1:] if arguments is None else arguments)
    # D-Bus cannot carry surrogateescaped argv bytes. They already violate the
    # invocation contract: let the contained worker render its existing error.
    try:
        for argument in arguments:
            argument.encode("utf-8")
            if "\0" in argument:
                raise UnicodeError("NUL argument")
    except UnicodeError:
        arguments = []
    try:
        with tempfile.TemporaryDirectory(prefix="anvl-log-launcher-") as scratch:
            receipt = Path(scratch) / "worker.json"
            if sys.platform == "win32":
                import windows_supervisor
                report = read_receipt(windows_supervisor.run(
                    ["--receipt", str(receipt), *arguments], Path(scratch)))
                return completion(report, read_receipt(receipt), backend="windows")
            report = linux_supervisor.run(str(worker), ["--receipt", str(receipt), *arguments],
                                          0, 1, 2, memory_bytes=MEMORY_BYTES, deadline_ms=60_000,
                                          tasks_max=1, same_directory=True)
            return completion(report, read_receipt(receipt))
    except (OSError, ValueError, RuntimeError, RecursionError, subprocess.TimeoutExpired):
        # Do not write an outer diagnostic: inherited output could block outside
        # containment. The worker owns contracted redacted application errors.
        return 125


if __name__ == "__main__":
    try:
        code = main()
    except KeyboardInterrupt:
        code = 125  # No outer traceback on potentially blocked application stderr.
    sys.exit(code)
