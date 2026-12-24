"""Private LOG diagnostic CLI. Development is opt-in, never a qualification run."""
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile

import linux_supervisor

MEMORY_BYTES = 1_073_741_824
OUTPUT_BYTES = 8_388_608
RECEIPT_BYTES = 16_384
# Independent expectations: reject stale workers or a different accounting mode.
BOUNDED_WORK = {"cost_policy": "ElementChargeV2", "transitions": 16_000_000,
                "value_elements": 768_000_000, "value_bytes": 1_073_741_824}
DEVELOPMENT_WORK = {"cost_policy": "ElementChargeV2", "transitions": 1_000_000_000,
                    "value_elements": 1_000_000_000, "value_bytes": 2_000_000_000}


def completion(report, receipt, *, backend="linux", development=False, csv=False):
    """Reconcile trusted native/worker evidence; never infer ANVL from OS zero."""
    if type(report) is not dict or type(receipt) is not dict:
        return 125
    try:
        # The original log receipt has no application tag. CSV must positively identify itself.
        if csv:
            if development or receipt.get("application") != "csv":
                return 125
        elif "application" in receipt:
            return 125
        limits = receipt["work_limits"]
        expected = DEVELOPMENT_WORK if development else BOUNDED_WORK
        if limits != expected or any(type(limits[k]) is not type(v) for k, v in expected.items()):
            return 125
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
                    or report["peak_source"] != "cgroup.memory.peak_parent":
                return 125
        else:
            return 125
        for record, key, expected in ((receipt, "exit_code", code),
                                      (receipt, "output_byte_ceiling", OUTPUT_BYTES),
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
        # Completing this fixed application always constructs nonempty buffers.
        # Check reported work against the requested limits, not just the profile label.
        metrics = receipt["metrics"]
        for key in ("transitions", "value_elements", "value_bytes"):
            used = metrics[key]
            if type(used) is not int or not 0 < used <= limits[key]:
                return 125
        accepted = [receipt["stdout_bytes"], receipt["stderr_bytes"]]
        calls = [receipt[key] for key in ("host_attempts", "host_responses", "dispatched_calls")]
        if any(type(value) is not int or value < 0 for value in accepted + calls) \
                or sum(accepted) > OUTPUT_BYTES or len(set(calls)) != 1:
            return 125
        # Each write_chunk targets one channel and accepts at most 4096 bytes.
        stdout, stderr = accepted
        minimum_calls = (stderr + 4095) // 4096
        if csv and code != 0:
            # CSV main reads at least once. csv_diagnostic attempts a write
            # even if stderr accepts nothing; only a successful write is flushed.
            minimum_calls = 1 + max(1, minimum_calls)
        if code == 0 and not csv:
            # render_batch writes edges separately. Empty JSON has two writes,
            # an empty table just one. Both need EOF and a stdout flush.
            if stdout == 14:
                minimum_calls += 4
            elif stdout == 46:
                minimum_calls += 3
            elif stdout < 56:  # Shortest table row is b'"a"\t1\t0\t0\n'.
                return 125
            else:
                # Data, EOF, flush, header and first row. A table row has a quoted
                # key, three u64 fields, tabs and LF. JSON also writes a closing edge.
                first_row_max = 2 + 6 * 256 + 3 * 20 + 4
                remaining = max(0, stdout - 46 - first_row_max)
                minimum_calls += 5 + (remaining + 4095) // 4096
        else:
            minimum_calls += (stdout + 4095) // 4096
            if code == 0:  # CSV header data, EOF and stdout flush.
                minimum_calls += 3
        if minimum_calls > receipt["dispatched_calls"]:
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


def main(arguments=None, *, development=False):
    return _launch(arguments, development=development, csv=False)


def _launch(arguments, *, development, csv):
    if csv and development:
        return 125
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
            mode = "--development-receipt" if development else "--receipt"
            if csv:
                mode = "--csv-receipt"
            worker_args = [mode, str(receipt), *arguments]
            if sys.platform == "win32":
                import windows_supervisor
                report = read_receipt(windows_supervisor.run(worker_args, Path(scratch)))
                return completion(report, read_receipt(receipt), backend="windows", development=development, csv=csv)
            report = linux_supervisor.run(str(worker), worker_args,
                                          0, 1, 2, memory_bytes=MEMORY_BYTES, deadline_ms=60_000,
                                          tasks_max=1, same_directory=True)
            return completion(report, read_receipt(receipt), development=development, csv=csv)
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
