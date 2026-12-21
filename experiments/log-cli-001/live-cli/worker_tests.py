"""Private worker checks. Independent literals/oracle; no host log processing."""
import argparse
import errno
import hashlib
import json
import os
import random
import re
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

import linux_supervisor
import launcher_tests

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import oracle
from contract_model import error_result, parse_args
import acceptance_cli

parser = argparse.ArgumentParser()
parser.add_argument("--worker", type=Path, required=True)
parser.add_argument("--evidence", type=Path, required=True)
parser.add_argument("--case", action="append", default=[])
args = parser.parse_args()
worker = args.worker.resolve()
evidence = args.evidence.resolve()
evidence.mkdir(parents=True, exist_ok=False)
repo = Path(__file__).resolve().parents[3]
bindings = {}
sources = [worker, Path(__file__).resolve(), Path(linux_supervisor.__file__).resolve(),
           repo / "crates/anvl-host/examples/anvl-log-worker.rs",
           repo / "examples/log-analysis/controller_source.rs",
           repo / "examples/log-analysis/shared/shared.anvl",
           repo / "examples/csv-to-jsonl/controller_source.rs",
           repo / "examples/csv-to-jsonl/fields.anvl",
           repo / "examples/csv-to-jsonl/application.anvl",
           repo / "experiments/log-cli-001/csv_fixtures.py",
           repo / "experiments/log-cli-001/live-cli/anvl_csv.py",
           repo / "experiments/log-cli-001/live-cli/csv_tests.py",
           repo / "crates/anvl-host/Cargo.toml", repo / "Cargo.lock",
           repo / "experiments/log-cli-001/oracle.py", repo / "experiments/log-cli-001/contract_model.py",
           repo / "experiments/log-cli-001/live-cli/worker-batch.json"]
sources += list((repo / "crates/anvl-host/examples/support").glob("log_cli_*.rs"))
sources += list((repo / "examples/log-analysis").glob("*.anvl"))
sources += [path for path in (repo / "crates").rglob("*")
            if path.is_file() and path.suffix in (".rs", ".toml")]
sources += [path for path in (repo / "spec").rglob("*") if path.is_file()]
sources += [repo / "Cargo.toml", repo / "rust-toolchain.toml"]
sources += [repo / "experiments/log-cli-001/live-cli" / name for name in
            ("charge-attribution-batch.json", "growth-profile-2.json", "stage-profile-batch.json",
             "inout-return-batch.json", "blocked-io-batch.json", "stream-error-batch.json",
             "launcher-batch.json", "setup-diagnostics-batch.json", "anvl_log.py", "launcher_tests.py",
             "acceptance-cli-batch.json", "acceptance_cli.py",
             "owner-approval-query-and-profiling.json", "inout-stage-followup-batch.json",
             "full-line-capacity-batch.json", "capacity-experiment-batch.json",
             "full-line-capacity-results.json")]
sources += [repo / "experiments/log-cli-001/live-cli/performance-pass-batch.json"]
sources += [repo / "experiments/log-cli-001/live-cli/performance-pass-test-refinement.json"]
sources += [repo / "experiments/log-cli-001/live-cli/key-span-plan.json"]
sources += [repo / "experiments/log-cli-001/live-cli/phase-cost-plan.json"]
sources += [repo / "experiments/log-cli-001/live-cli/span-index-plan.json"]
sources += [repo / "experiments/log-cli-001/live-cli/stream-growth-plan.json"]
sources += [repo / "experiments/log-cli-001/live-cli/traversal-plan.json"]
sources += [repo / "experiments/log-cli-001/live-cli/ownership-plan.json"]
sources += [repo / "experiments/log-cli-001/live-cli/qualification-part14-plan.json",
            repo / "experiments/log-cli-001/live-cli/test_acceptance_cli.py"]
if "distinct-group-ceiling" in args.case:
    sources += [repo / "experiments/log-cli-001/live-cli/ceiling-part15-plan.json",
                repo / "target/qualification-part14/candidate/worker.rs"]
    assert hashlib.sha256(worker.read_bytes()).hexdigest() == "ece62c4935ceee9a33ee5c7796783d01d6fd4dc5af1bba10b54fc8bbfdc444cd"
    assert hashlib.sha256(sources[-1].read_bytes()).hexdigest() == "ab04f56517e0c4224d2d263de1ce0dd88b6f078cbc71a938605c54dd69a07d92"
sources += [repo / "experiments/log-cli-001/live-cli/phase-cost-compiler-plan.json"]
sources += list((repo / "crates/anvl-host/examples").glob("anvl-log-stage-probe.rs"))
sources += [repo / "experiments/log-cli-001/test_oracle.py"]
sources += [repo / "experiments/log-cli-001/live-cli" / name for name in
            ("windows-launcher-batch.json", "windows-supervisor.cs", "windows_supervisor.py",
             "windows-launcher.ps1", "windows-launcher.tests.ps1", "windows-launcher-probe.py",
             "windows-acceptance-batch.json")]
for index, path in enumerate(sorted(set(sources))):
    archive = f"{index}-{path.name}"
    shutil.copyfile(path, evidence / archive)
    bindings[str(path)] = {"sha256": hashlib.sha256(path.read_bytes()).hexdigest(), "archive": archive}
cases = []
MEMORY = 1073741824
DEADLINE = 60000


def case(name, body):
    if args.case and name not in args.case:
        return
    started = time.monotonic()
    try:
        detail = body()
        cases.append({"name": name, "passed": True, "detail": detail,
                      "elapsed_ms": round((time.monotonic() - started) * 1000)})
        print("PASS", name, flush=True)
    except Exception as error:
        cases.append({"name": name, "passed": False, "error": repr(error),
                      "elapsed_ms": round((time.monotonic() - started) * 1000)})
        print("FAIL", name, repr(error), flush=True)


def run(name, data=b"", options=(), selected="-", memory=MEMORY, deadline=DEADLINE,
        stdout_fd=None, stderr_fd=None):
    input_path = evidence / (name + ".input")
    input_path.write_bytes(data)
    stdin_path = input_path
    if selected == "file":
        stdin_path = evidence / (name + ".stdin-decoy")
        stdin_path.write_bytes(b"\xffNOT THE SELECTED FILE\n")
    receipt = evidence / (name + ".worker.json")
    with stdin_path.open("rb") as inp, (evidence / (name + ".stdout")).open("xb") as out, \
            (evidence / (name + ".stderr")).open("xb") as err:
        arguments = ["--receipt", str(receipt), *options, "--",
                     str(input_path) if selected == "file" else str(selected)]
        if sys.platform == "win32":
            assert worker == repo / "target/release/examples/anvl-log-worker.exe", "Windows helper uses fixed worker"
            assert (memory, deadline, stdout_fd, stderr_fd) == (MEMORY, DEADLINE, None, None), "no Windows diagnostic overrides"
            scratch = evidence / (name + "-supervision")
            scratch.mkdir()
            # Existing supervisor inherits this isolated child's redirected files.
            # Zero here means helper return only, never ANVL completion.
            result = subprocess.run([sys.executable, "-B", "-c",
                                     "import sys; from pathlib import Path; import windows_supervisor; "
                                     "windows_supervisor.run(sys.argv[2:], Path(sys.argv[1]))",
                                     str(scratch), *arguments], stdin=inp, stdout=out, stderr=err,
                                    cwd=Path(__file__).parent, timeout=90)
            assert result.returncode == 0, "Windows diagnostic supervision did not return"
            report = json.loads((scratch / "native.json").read_bytes())
        else:
            report = linux_supervisor.run(str(worker), arguments,
                                          inp, out if stdout_fd is None else stdout_fd,
                                          err if stderr_fd is None else stderr_fd, memory_bytes=memory,
                                          deadline_ms=deadline, tasks_max=1)
    (evidence / (name + ".supervisor.json")).write_text(json.dumps(report, indent=2) + "\n")
    if sys.platform == "win32":
        assert report["Reaped"] is True, report
    else:
        assert report["reaped"], report
        group = Path(report["cgroup_path"]) if report.get("cgroup_path") else None
        assert group is not None and (not group.exists() or "populated 0" in (group / "cgroup.events").read_text())
    result = None
    if receipt.exists() and receipt.stat().st_size:
        with receipt.open("rb") as stream:
            raw = stream.read(16385)
        assert len(raw) <= 16384, "oversize worker report"
        result = json.loads(raw)
    return report, result, (evidence / (name + ".stdout")).read_bytes(), (evidence / (name + ".stderr")).read_bytes()


def windows_diagnostic_control():
    report, result, out, err = run("windows-diagnostic-control")
    assert report["ExitCode"] == 0 and report["DeadlineExceeded"] is False, report
    assert result["state"] == "complete" and result["validated_return"] == result["exit_code"] == 0, result
    assert result["stdout_flushed"] is True and result["boundary_failure"] is None and result["adapter_failure"] is None
    assert out == b'{"groups":[]}\n' and err == b"", (out, err)
    return {"supervisor": report, "worker": result}


def bypass():
    # A FIFO with no peer would hang if trusted startup reached selected opening.
    receipt = evidence / "bypass.worker.json"
    # WSL's Windows-backed checkout does not support mkfifo; use native scratch.
    with tempfile.TemporaryDirectory(prefix="anvl-log-bypass-") as scratch:
        fifo = Path(scratch) / "input.fifo"
        os.mkfifo(fifo)
        for flags in [[], ["--contained"]]:
            result = subprocess.run([str(worker), "--receipt", str(receipt), *flags, "--", str(fifo)],
                                    capture_output=True, timeout=3,
                                    env={"ANVL_CONTAINED": "1", "ANVL_MEMORY_LIMIT": str(MEMORY)})
            assert result.returncode == 125 and result.stdout == b"" and result.stderr == b"", result
            assert not receipt.exists()
    return {"bare_and_forged_rejected": True, "selected_fifo_not_opened": True}


def empty():
    report, result, out, err = run("empty")
    assert report["main_status"] == 0 and report["main_code"] == 1 and report["unit_result"] == "success", report
    assert report["client_status"] == 0 and not report["deadline_exceeded"]
    assert result is not None and result["state"] == "complete" and result["exit_code"] == 0, result
    assert result["validated_return"] == 0 and result["stdout_flushed"] is True, result
    assert result["boundary_failure"] is None and result["adapter_failure"] is None, result
    assert out == b'{"groups":[]}\n' and err == b"", (out, err)
    assert result["stdout_bytes"] == len(out) and result["stderr_bytes"] == 0
    assert report["peak_memory_bytes"] is not None
    return {"supervisor": report, "worker": result}


def wrong_cap():
    report, result, out, err = run("wrong-cap", memory=MEMORY // 2,
                                  selected=evidence / "must-not-open")
    assert report["main_status"] == 125 and result is None and out == b"" and err == b"", (report, result, out, err)
    return report


def application(name, data, options=(), selected="-", expected=None):
    _, style, settings = parse_args([*options, "--", "-"])
    try:
        want = (0, oracle.render(oracle.analyze(data, **settings), human=style == "table"), b"")
    except oracle.LogError as error:
        code, diagnostic = error_result(error)
        want = (code, b"", diagnostic)
    if expected is not None:
        assert want == expected, "independent oracle disagrees with literal"
    report, result, out, err = run(name, data, options, selected)
    native_code = report["ExitCode"] if sys.platform == "win32" else report["main_status"]
    assert (native_code, out, err) == want, (report, result, out, err, want)
    if sys.platform == "win32":
        assert report["DeadlineExceeded"] is False and report["Reaped"] is True, report
        assert report["PeakJobCommitBytes"] > 0 and report["PeakProcessCommitBytes"] > 0, report
    else:
        assert report["main_code"] == 1 and not report["deadline_exceeded"], report
        assert report["client_status"] == want[0] and report["unit_result"] == ("success" if want[0] == 0 else "exit-code")
    assert result is not None and result["state"] == "complete" and result["validated_return"] == want[0], result
    assert result["exit_code"] == want[0] and result["boundary_failure"] is None and result["adapter_failure"] is None
    assert result["stdout_bytes"] == len(out) and result["stderr_bytes"] == len(err)
    assert want[0] != 0 or result["stdout_flushed"] is True
    assert result["host_attempts"] == result["host_responses"] == result["dispatched_calls"], result
    return {"supervisor": report, "worker": result, "independent_expected_exit": want[0]}


def file_report():
    return application("file-report",
        b'{"service":"z","level":"info","duration_ms":7}\r\n'
        b'{"service":"a","level":"warn","duration_ms":2}', selected="file",
        expected=(0, b'{"groups":[{"service":"a","count":1,"duration_sum_ms":2,"duration_max_ms":2},'
        b'{"service":"z","count":1,"duration_sum_ms":7,"duration_max_ms":7}]}\n', b""))


def table_filter():
    return application("table-filter",
        '{"service":"é","level":"warn","duration_ms":2}\n'
        '{"service":"é","level":"info","duration_ms":8}\n'
        '{"service":"z","level":"error","duration_ms":7}\n'.encode(),
        ["--format", "table", "--service", "é", "--min-level", "warn"],
        expected=(0, b'service\tcount\tduration_sum_ms\tduration_max_ms\n"\\u00e9"\t1\t2\t2\n', b""))


def long_filter():
    options = ["--service", "x" * 257]
    good = application("long-filter", ('{"service":"' + "x" * 256 + '","level":"info","duration_ms":1}\n').encode(), options,
                       expected=(0, b'{"groups":[]}\n', b""))
    bad = application("long-filter-invalid", b'{"service":"x","level":"info"}\n', options,
                      expected=(2, b"", b"anvl-log: record line=1\n"))
    return {"no_match":good, "validation_still_applies":bad}


def errors_before_open():
    with tempfile.TemporaryDirectory(prefix="anvl-log-invocation-") as scratch:
        fifo = Path(scratch) / "input.fifo"
        os.mkfifo(fifo)
        report, result, out, err = run("invalid-invocation", options=["--max-depth", "0"], selected=fifo, deadline=2000)
        assert report["main_status"] == 3 and not report["deadline_exceeded"] and out == b"" and err == b"anvl-log: invocation line=0\n", (report, result, out, err)
        assert result["state"] == "invocation"
    report, result, out, err = run("missing-input", selected=evidence / "PRIVATE-missing-input")
    assert report["main_status"] == 4 and out == b"" and err == b"anvl-log: io line=0\n", (report, result, out, err)
    assert result["state"] == "input_open_failed"
    return {"invalid_invocation_before_fifo_open": True, "missing_input_redacted": True}


def blocked_open():
    with tempfile.TemporaryDirectory(prefix="anvl-log-blocked-") as scratch:
        fifo = Path(scratch) / "input.fifo"
        os.mkfifo(fifo)
        report, result, out, err = run("blocked-open", selected=fifo, deadline=750)
        assert report["deadline_exceeded"] and report["unit_result"] == "timeout", report
        assert report["main_code"] == 2 and report["main_status"] in (9, 15), report
        assert result is None and out == b"" and err == b"", (result, out, err)
        assert report["elapsed_ms"] < 5000, report
        return report


def stream_failure(kind):
    def check(values, code, diagnostic, calls, stdout_accepted=0):
        report, result, out, err = values
        assert report["main_code"] == 1 and report["main_status"] == code, values
        assert report["unit_result"] == "exit-code" and report["client_status"] == code, report
        assert not report["deadline_exceeded"] and out == b"" and err == diagnostic, values
        assert result is not None and result["state"] == "complete", result
        assert result["exit_code"] == result["validated_return"] == code, result
        assert result["boundary_failure"] is None and result["adapter_failure"] is None, result
        assert result["stdout_flushed"] is False and result["stdout_bytes"] == stdout_accepted, result
        assert result["stderr_bytes"] == len(diagnostic), result
        assert result["host_attempts"] == result["host_responses"] == result["dispatched_calls"] == calls, result
        return {"supervisor": report, "worker": result, "fixture": kind}

    if kind == "read-directory":
        with tempfile.TemporaryDirectory(prefix="anvl-log-read-error-") as scratch:
            fd = os.open(scratch, os.O_RDONLY)
            try:
                try:
                    os.read(fd, 1)
                except OSError as error:
                    assert error.errno == errno.EISDIR, error
                else:
                    raise AssertionError("directory fixture unexpectedly readable")
            finally:
                os.close(fd)
            return check(run(kind, selected=scratch), 4, b"anvl-log: io line=0\n", 3)

    assert kind in ("broken-stdout", "broken-stderr")
    read_fd, write_fd = os.pipe()
    os.close(read_fd)
    try:
        try:
            os.write(write_fd, b"fixture")
        except OSError as error:
            assert error.errno == errno.EPIPE, error
        else:
            raise AssertionError("closed-reader fixture unexpectedly writable")
        if kind == "broken-stdout":
            # Empty JSON is header then newline-bearing closing chunk. Rust's
            # stdout accepts the header into its buffer, not into the closed pipe.
            # End, accepted header, failed suffix, stderr write, stderr flush.
            return check(run(kind, stdout_fd=write_fd), 4, b"anvl-log: io line=0\n", 5,
                         stdout_accepted=len(b'{"groups":['))
        # Encoding error is original; failure to report it must not replace it.
        return check(run(kind, b"\xff\n", stderr_fd=write_fd), 2, b"", 2)
    finally:
        os.close(write_fd)


def blocked_io(channel):
    import fcntl

    assert channel in (0, 1, 2)
    name = f"blocked-fd-{channel}"
    receipt = evidence / (name + ".worker.json")
    read_fd, write_fd = os.pipe()
    original_properties = linux_supervisor.properties
    witness = {"channel": channel, "observed": None, "observation_error": None}
    filled = 0
    drained = bytearray()
    try:
        witness["pipe"] = os.readlink(f"/proc/self/fd/{read_fd}")
        capacity = fcntl.fcntl(write_fd, fcntl.F_GETPIPE_SZ)
        assert 0 < capacity <= 1_048_576, "unexpected fixture pipe capacity"
        if channel != 0:
            os.set_blocking(write_fd, False)
            for piece in (b"\xa5" * 4096, b"\xa5"):
                while True:
                    try:
                        filled += os.write(write_fd, piece)
                        assert filled <= capacity
                    except BlockingIOError:
                        break
            assert filled == capacity
            os.set_blocking(write_fd, True)
        witness.update(capacity=capacity, prefilled=filled)

        def observe(unit):
            state = original_properties(unit)
            pid = int(state.get("MainPID", "0"))
            if pid and witness["observed"] is None:
                process = Path(f"/proc/{pid}")
                try:
                    if process.joinpath("exe").resolve() == worker and \
                            os.readlink(process / f"fd/{channel}") == witness["pipe"]:
                        wait = process.joinpath("wchan").read_text().strip()
                        expected = ("pipe_read", "anon_pipe_read") if channel == 0 else ("pipe_write", "anon_pipe_write")
                        if wait in expected:
                            witness["observed"] = {"pid": pid, "wait_channel": wait,
                                                   "worker_executable_matched": True,
                                                   "selected_pipe_matched": True}
                except OSError as error:
                    witness["observation_error"] = str(error)[:240]
            return state  # Observation must not change supervisor control state.

        linux_supervisor.properties = observe
        with (evidence / (name + ".input")).open("w+b") as inp, \
                (evidence / (name + ".stdout")).open("xb") as out, \
                (evidence / (name + ".stderr")).open("xb") as err:
            options = ["--max-depth", "0"] if channel == 2 else []
            report = linux_supervisor.run(str(worker), ["--receipt", str(receipt), *options, "--", "-"],
                read_fd if channel == 0 else inp, write_fd if channel == 1 else out,
                write_fd if channel == 2 else err, memory_bytes=MEMORY, deadline_ms=5000, tasks_max=1)
        (evidence / (name + ".supervisor.json")).write_text(json.dumps(report, indent=2) + "\n")
        assert report["reaped"]
        group = Path(report["cgroup_path"]) if report.get("cgroup_path") else None
        assert group is not None and (not group.exists() or "populated 0" in (group / "cgroup.events").read_text())
        state = subprocess.run(["systemctl", "--user", "show", report["unit"], "-p", "LoadState"],
                               capture_output=True, text=True, timeout=3, check=False)
        assert state.stdout.strip() == "LoadState=not-found", state
        # Test-side drain only after supervision returns; never unblock the worker.
        if write_fd is not None:
            os.close(write_fd)
            write_fd = None
        os.set_blocking(read_fd, False)
        while True:
            try:
                part = os.read(read_fd, 4096)
            except BlockingIOError as error:
                raise AssertionError("pipe writer survived confirmed reaping") from error
            if not part:
                break
            drained.extend(part)
            assert len(drained) <= capacity, "worker unexpectedly wrote to the full pipe"
        witness["retained_pipe_bytes"] = len(drained)
        assert drained == b"\xa5" * filled
    finally:
        linux_supervisor.properties = original_properties
        os.close(read_fd)
        if write_fd is not None:
            os.close(write_fd)
        (evidence / (name + ".witness.json")).write_text(json.dumps(witness, indent=2) + "\n")
    assert witness["observed"] is not None, ("actual worker did not reach observed pipe wait", witness, report)
    assert report["deadline_exceeded"] and report["unit_result"] == "timeout", report
    assert report["main_code"] == 2 and report["main_status"] in (9, 15), report
    assert report["elapsed_ms"] < 10000, report
    assert receipt.exists() and receipt.stat().st_size == 0, "interrupted worker claimed completion"
    assert (evidence / (name + ".stdout")).read_bytes() == b""
    assert (evidence / (name + ".stderr")).read_bytes() == b""
    return {"supervisor": report, "fixture": witness}


def key_span_delivery(require_gain=False, primary_only=False):
    # Independent literals plus the existing oracle, then the real CLI on the
    # same bytes. Worker metrics do not pretend to be launcher timing.
    assert sys.platform == "linux"
    assert worker == repo / "target/release/examples/anvl-log-worker"
    ordinary = b'{"service":"api","level":"info","duration_ms":1}\n'
    required = b'"service":"api","level":"info","duration_ms":1}\n'
    fixtures = [
        ("ordinary", ordinary * 4, 4),
        ("long-value", b'{"ignored":["' + b'x' * 128 + b'"],' + required, 1),
        ("single", ordinary, 1),
        ("deep", b'{"ignored":' + b'[' * 8 + b']' * 8 + b',' + required, 1),
    ]
    rows = []
    for name, data, count in (fixtures[:2] if primary_only else fixtures):
        output = ('{"groups":[{"service":"api","count":' + str(count)
                  + ',"duration_sum_ms":' + str(count) + ',"duration_max_ms":1}]}\n').encode()
        expected = (0, output, b'')
        row = application('key-span-' + name, data, expected=expected)
        started = time.monotonic_ns()
        result = subprocess.run([sys.executable, '-B', str(repo / 'experiments/log-cli-001/live-cli/anvl_log.py'),
                                 '--', '-'], input=data, capture_output=True, timeout=90)
        elapsed = time.monotonic_ns() - started
        (evidence / (name + '.cli.stdout')).write_bytes(result.stdout)
        (evidence / (name + '.cli.stderr')).write_bytes(result.stderr)
        assert (result.returncode, result.stdout, result.stderr) == expected, (name, result)
        row.update(name=name, cli_elapsed_ns=elapsed, cli_exit=result.returncode,
                   input_sha256=hashlib.sha256(data).hexdigest())
        rows.append(row)
        # Frozen baseline160526797/124320449, <=90% per preregistered plan.
        # These are completed reference-application counters, not SSA estimates.
        ceilings = {'ordinary': 144474117, 'long-value': 111888404}
        if require_gain and name in ceilings:
            assert row['worker']['metrics']['value_elements'] <= ceilings[name], (
                'key-span-work-gain', name, row['worker']['metrics']['value_elements'], ceilings[name])
    return rows


FIXED_RECORD = b'{"service":"api","level":"info","duration_ms":1}\n'
SPACED_RECORD = b'{"service":"api","level":"info","duration_ms":1 }\n'
FIXED_REPORTS = {
    16: b'{"groups":[{"service":"api","count":16,"duration_sum_ms":16,"duration_max_ms":1}]}\n',
    64: b'{"groups":[{"service":"api","count":64,"duration_sum_ms":64,"duration_max_ms":1}]}\n',
    128: b'{"groups":[{"service":"api","count":128,"duration_sum_ms":128,"duration_max_ms":1}]}\n',
    192: b'{"groups":[{"service":"api","count":192,"duration_sum_ms":192,"duration_max_ms":1}]}\n',
    256: launcher_tests.ESCAPED_KEY_REPORT_256,
}


def check_bounded_receipt(result):
    expected = {"cost_policy": "ElementChargeV2", "transitions": 16_000_000,
                "value_elements": 768_000_000, "value_bytes": 1_073_741_824}
    limits = result["work_limits"]
    assert limits == expected and all(type(limits[k]) is type(v) for k, v in expected.items()), result
    for key in ("transitions", "value_elements", "value_bytes"):
        used = result["metrics"][key]
        assert type(used) is int and 0 < used <= expected[key], result
    ceiling = result["output_byte_ceiling"]
    assert type(ceiling) is int and ceiling == 8_388_608, result
    sizes = (result["stdout_bytes"], result["stderr_bytes"])
    assert all(type(size) is int and size >= 0 for size in sizes) and sum(sizes) <= ceiling, result


def fixed_capacity_growth(count=16, *, record=FIXED_RECORD, suffix=""):
    # Same one group and capacities; increasing records must not imply retained
    # transcript growth. A current diagnostic budget failure remains a failure,
    # not permission to raise it or claim streaming qualification.
    name = f"{count}-records{suffix}"
    row = application(name, record * count, expected=(0, FIXED_REPORTS[count], b""))
    check_bounded_receipt(row["worker"])
    return row


def bounded_exhaustion():
    data = launcher_tests.EXHAUSTION_INPUT
    assert oracle.render(oracle.analyze(data)) == launcher_tests.EXHAUSTION_REPORT
    report, result, out, err = run("bounded-exhaustion", data)
    if sys.platform == "win32":
        assert report["ExitCode"] == 125 and report["DeadlineExceeded"] is False, report
    else:
        assert report["main_code"] == 1 and report["main_status"] == 125, report
        assert report["unit_result"] == "exit-code" and report["client_status"] == 125, report
        assert report["deadline_exceeded"] is False, report
    assert (out, err) == (b"", b""), (out, err)
    assert result is not None and result["state"] == "stopped" and result["exit_code"] == 125, result
    check_bounded_receipt(result)
    assert result["limit"] == "ValueElements" and result["invalid"] is None, result
    assert result["validated_return"] is None and result["stdout_flushed"] is False, result
    assert result["adapter_failure"] is None and result["boundary_failure"] is None, result
    assert result["stdout_bytes"] == result["stderr_bytes"] == 0, result
    return {"supervisor": report, "worker": result}


def fixed_capacity_delivery(count):
    row = fixed_capacity_growth(count)
    data = (evidence / f"{count}-records.input").read_bytes()
    expected = FIXED_REPORTS[count]
    started = time.monotonic_ns()
    result = subprocess.run([sys.executable, '-B', str(repo / 'experiments/log-cli-001/live-cli/anvl_log.py'),
                             '--', '-'], input=data, capture_output=True, timeout=90)
    elapsed = time.monotonic_ns() - started
    (evidence / f'{count}-records.cli.stdout').write_bytes(result.stdout)
    (evidence / f'{count}-records.cli.stderr').write_bytes(result.stderr)
    assert (result.returncode, result.stdout, result.stderr) == (0, expected, b''), result
    row.update(records=count, input_bytes=len(data), input_sha256=hashlib.sha256(data).hexdigest(),
               cli_elapsed_ns=elapsed, cli_exit=result.returncode)
    return row


def distinct_group_delivery(count):
    data, expected = acceptance_cli.distinct_groups(count)
    name = f"distinct-groups-{count}"
    if count == 4096:
        # Keep distinct_group_ceiling's historical evidence paths separate.
        name = "distinct-group-delivery-4096"
    row = group_delivery(name, data, expected, bounded=count == 4096)
    row.update(records=count, groups=count, insertion="reverse")
    return row


def shuffled_group_delivery():
    data, expected = acceptance_cli.distinct_groups(4096)
    rows = data.splitlines(keepends=True)
    assert len(rows) == 4096

    # Vary insertion order, not the work of framing records across 4 KiB reads.
    def splits(records):
        offset = 0
        for i, record in enumerate(records):
            end = offset + len(record)
            if offset // 4096 != (end - 1) // 4096:
                yield i, (offset, record)
            offset = end

    fixed = dict(splits(rows))
    assert len(fixed) == 50
    mixed = rows.copy()
    rng = random.Random(42)
    for width in (51, 50):
        indices = [i for i, row in enumerate(rows) if len(row) == width and i not in fixed]
        batch = [rows[i] for i in indices]
        rng.shuffle(batch)
        for i, row in zip(indices, batch):
            mixed[i] = row
    assert dict(splits(mixed)) == fixed
    data = b"".join(mixed)
    assert hashlib.sha256(data).hexdigest() == "ee025dfaf63803f34b0751a28d2e979ecccacad8e7e9583fdf077df180302497"
    row = group_delivery("shuffled-group-delivery-4096", data, expected, bounded=True)
    row.update(records=4096, groups=4096, insertion="shuffled")
    return row


def group_delivery(name, data, expected, *, bounded):
    # Worker receives a selected file and poisoned stdin, proving input selection.
    row = application(name, data, selected="file", expected=expected)
    if bounded:
        check_bounded_receipt(row["worker"])
    started = time.monotonic_ns()
    result = subprocess.run([sys.executable, '-B', str(repo / 'experiments/log-cli-001/live-cli/anvl_log.py'),
                             '--', str(evidence / (name + '.input'))],
                            input=b'\xffNOT THE SELECTED FILE\n', capture_output=True, timeout=90)
    elapsed = time.monotonic_ns() - started
    (evidence / (name + '.cli.stdout')).write_bytes(result.stdout)
    (evidence / (name + '.cli.stderr')).write_bytes(result.stderr)
    assert (result.returncode, result.stdout, result.stderr) == expected, result
    row.update(input_bytes=len(data), input_sha256=hashlib.sha256(data).hexdigest(),
               cli_elapsed_ns=elapsed, cli_exit=result.returncode)
    return row


def group_edge_vectors():
    data, (_, report, _) = acceptance_cli.distinct_groups(4096)
    # At capacity, g1000 still has its original 1 ms sample.
    once = b'{"service":"g1000","count":1,"duration_sum_ms":1,"duration_max_ms":1}'
    twice = b'{"service":"g1000","count":2,"duration_sum_ms":10,"duration_max_ms":9}'
    assert report.count(once) == 1
    yield "duplicate-4097", data + b'{"service":"g1000","level":"info","duration_ms":9}\n', (
        0, report.replace(once, twice, 1), b"")
    yield "group-limit-4097", data + b'{"service":"g4096","level":"info","duration_ms":1}\n', (
        5, b"", b"anvl-log: group_limit line=4097\n")


def group_edges_4097():
    rows = {name: group_delivery(name, data, expected, bounded=True)
            for name, data, expected in group_edge_vectors()}
    assert set(rows) == {"duplicate-4097", "group-limit-4097"}
    return rows


def compact_mixed_vectors():
    # 81 lines of 50 bytes plus 33 extra digits put the next service at 4095.
    data = b"".join(
        ('{"service":"g%03d","level":"info","duration_ms":%d}\n' % (i, 10 if i < 33 else 1)).encode()
        for i in ((40 * j) % 81 for j in range(81)))
    assert len(data) == 4083
    data += (b'{"service":"\xc3\xa9","level":"info","duration_ms":2}\n'
             b'{"service":"\\u00e9","level":"info","duration_ms":7}\n'
             b'{"service":"g040","level":"info","duration_ms":4294967295}')
    assert data[4095:4097] == b"\xc3\xa9" and not data.endswith(b"\n")

    # Sorted answer by range, independent of insertion and aggregation.
    groups = [(f"g{i:03d}", 1, 10, 10) for i in range(33)]
    groups.extend((f"g{i:03d}", 1, 1, 1) for i in range(33, 81))
    groups[40] = ("g040", 2, 4294967296, 4294967295)
    objects = [
        '{"service":"%s","count":%d,"duration_sum_ms":%d,"duration_max_ms":%d}' % group
        for group in groups]
    objects.append('{"service":"\u00e9","count":2,"duration_sum_ms":9,"duration_max_ms":7}')
    report = ('{"groups":[' + ','.join(objects) + ']}\n').encode()
    table = 'service\tcount\tduration_sum_ms\tduration_max_ms\n'
    table += ''.join('"%s"\t%d\t%d\t%d\n' % group for group in groups)
    table += '"\\u00e9"\t2\t9\t7\n'
    yield "json", data, (), (0, report, b"")
    yield "table", data, ("--format", "table"), (0, table.encode("ascii"), b"")

    first = b'{"service":"a","level":"warn","duration_ms":3}\n'
    prefixes = (b'{"service":"ab","level":"error","duration_ms":5}\n' + first +
                b'{"service":"abc","level":"info","duration_ms":0}\n'
                b'{"service":"a","level":"debug","duration_ms":99}\n'
                b'{"service":"ab","level":"warn","duration_ms":8}\n'
                b'{"service":"a","level":"error","duration_ms":11}\n')
    expected = (b'{"groups":[{"service":"a","count":3,"duration_sum_ms":113,"duration_max_ms":99},'
                b'{"service":"ab","count":2,"duration_sum_ms":13,"duration_max_ms":8},'
                b'{"service":"abc","count":1,"duration_sum_ms":0,"duration_max_ms":0}]}\n')
    yield "prefix", prefixes, (), (0, expected, b"")
    options = ("--service", "a", "--min-level", "warn")
    selected = b'{"groups":[{"service":"a","count":2,"duration_sum_ms":14,"duration_max_ms":11}]}\n'
    yield "filter", prefixes, options, (0, selected, b"")

    # A filtered-out row must still fail before any pending report is emitted.
    bad = first + b'{"service":"ab","level":"debug","duration_ms":'
    syntax = (2, b"", b"anvl-log: json line=2\n")
    yield "leading-zero", bad + b'01}\n', options, syntax
    yield "overflow", bad + b'4294967296}\n', options, (2, b"", b"anvl-log: record line=2\n")
    yield "duplicate", bad + b'3,"durati\\u006fn_ms":7}\n', options, syntax
    limits = ("--max-service-bytes", "1", "--min-level", "warn")
    yield "service-limit", bad + b'1}\n', limits, (5, b"", b"anvl-log: service_limit line=2\n")


def compact_mixed():
    rows = {}
    for suffix, data, options, expected in compact_mixed_vectors():
        row = application("compact-mixed-" + suffix, data, options=options, expected=expected)
        check_bounded_receipt(row["worker"])
        rows[suffix] = row
    assert set(rows) == {"json", "table", "prefix", "filter", "leading-zero", "overflow", "duplicate",
                         "service-limit"}
    return rows


def distinct_group_ceiling():
    data, expected = acceptance_cli.distinct_groups(4096)
    (evidence / "distinct-groups-4096.expected.stdout").write_bytes(expected[1])
    return application("distinct-groups-4096", data, selected="file", expected=expected)


def seven_record_capacity():
    # Select the original literal-backed acceptance case; do not replace its
    # Unicode/normalization expectations with answers from the worker.
    vectors, _ = acceptance_cli.collect()
    origin = "test_oracle.OracleAcceptance.test_decoded_group_identity_has_literal_output_without_normalization"
    selected = [vector for vector in vectors if origin in vector["origins"]]
    assert len(selected) == 1
    vector = selected[0]
    assert not vector["options"] and not vector["human"]
    assert len(vector["data"]) == 361 and len(vector["data"].splitlines()) == 7
    return application("seven-record-unicode", vector["data"], expected=vector["expected"])


def full_line_capacity():
    # Accepted ceiling, not a smaller successful profile. The oracle and literal
    # expect success; resource rejection remains a failing acceptance regression.
    prefix = b'{"service":"api","level":"info","duration_ms":1,"ignored":"'
    suffix = b'"}'
    line = prefix + b'x' * (65536 - len(prefix) - len(suffix)) + suffix
    assert len(line) == 65536 and line.isascii()
    expected = b'{"groups":[{"service":"api","count":1,"duration_sum_ms":1,"duration_max_ms":1}]}\n'
    return application("full-line-65536", line + b"\n", expected=(0, expected, b""))


def charge_attribution():
    # Explicit diagnostic-only source variant, never normal CLI qualification.
    report, result, out, err = run("charge-attribution",
        b'{"service":"api","level":"info","duration_ms":1}\n' * 16)
    assert report["main_status"] == 125 and not report["deadline_exceeded"] and out == b"", report
    assert result["limit"] == "ValueElements" and result["metrics"]["value_elements"] == 255969583, result
    assert result["metrics"]["transitions"] == 234647 and result["metrics"]["value_bytes"] == 259462515
    match = re.fullmatch(rb"ANVL_DIAGNOSTIC_CHARGES (\d+) (\d+) (\d+) (\d+) (\d+) INDEX (\d+) CALL (\d+)\n", err)
    assert match, ("bounded charge probe missing or malformed", err)
    line, groups, chunk, service, other, index, call = map(int, match.groups())
    total = result["metrics"]["value_elements"]
    assert line + groups + chunk + service + other == total
    assert 0 < index + call <= total
    return {"supervisor":report, "worker":result,
            "elements_by_shape":{"line":line,"groups":groups,"chunk_or_order":chunk,"service":service,"other":other},
            "pure_index_elements":index,"shared_call_elements":call}


def measured_stages(name, data, expected, expected_work, labels):
    assert oracle.render(oracle.analyze(data)) == expected
    report, result, out, err = run(name, data)
    assert out == expected and report["main_status"] == 0 and report["main_code"] == 1, (report, result, out, err)
    assert report["client_status"] == 0 and report["unit_result"] == "success" and not report["deadline_exceeded"]
    assert result is not None and result["state"] == "complete" and result["validated_return"] == 0, result
    assert result["exit_code"] == 0 and result["stdout_flushed"] is True
    assert result["boundary_failure"] is None and result["adapter_failure"] is None
    assert result["stdout_bytes"] == len(out) and result["stderr_bytes"] == 0
    assert len(err) < 4096 and err.startswith(b"ANVL_DIAGNOSTIC_STAGES "), ("stage probe missing", err)
    # Frozen uninstrumented observations; instrumentation must not change work.
    assert tuple(result["metrics"][key] for key in ("transitions", "value_elements", "value_bytes")) == expected_work
    assert result["host_attempts"] == result["host_responses"] == result["dispatched_calls"] == 6
    stages = json.loads(err.removeprefix(b"ANVL_DIAGNOSTIC_STAGES "))
    assert stages["labels"] == labels
    assert stages["columns"] == ["elapsed_ns", "requested_bytes", "incremental_peak_bytes", "live_bytes", "live_delta_bytes"]
    assert stages["allocator_self_check"] is True and len(stages["rows"]) == len(labels)
    live = stages["initial_live_bytes"]
    for row in stages["rows"]:
        assert len(row) == 5 and all(type(value) is int for value in row)
        elapsed, requested, peak, current, delta = row
        assert elapsed > 0 and requested >= 0 and peak >= 0 and current >= 0
        assert current - live == delta and peak >= max(delta, 0)
        live = current
    assert all(stages["rows"][labels.index(label)][1] > 0 for label in ("admit", "run", "validate"))
    assert sum(row[1] for row in stages["rows"][1:labels.index("admit")]) > 0
    assert 0 < sum(row[0] for row in stages["rows"]) <= stages["envelope_ns"]
    return {"supervisor":report, "worker":result, "stages":stages}


def stage_profile(count):
    data = b'{"service":"api","level":"info","duration_ms":1}\n' * count
    expected = ('{"groups":[{"service":"api","count":' + str(count)
                + ',"duration_sum_ms":' + str(count) + ',"duration_max_ms":1}]}\n').encode()
    work = {2: (80991, 82575809, 84330353),
            16: (586803, 628232623, 637943131)}[count]
    return measured_stages(f"stages-{count}", data, expected, work,
                           ["precompile", "compile", "admit", "run", "validate", "finish"])


def stage_primary(compiler=False):
    ordinary = b'{"service":"api","level":"info","duration_ms":1}\n'
    long_value = b'{"ignored":["' + b'x' * 128 + b'"],"service":"api","level":"info","duration_ms":1}\n'
    rows = []
    labels = ["precompile", "compile", "admit", "run", "validate", "finish"]
    if compiler:
        labels[1:1] = ["parse", "resolve", "type", "semantic", "elaborate", "lower", "interface"]
    for name, data, count, work in (
        ("ordinary", ordinary * 4, 4, (153267, 160526797, 163417929)),
        ("long-value", long_value, 1, (109821, 124320449, 125588307)),
    ):
        expected = ('{"groups":[{"service":"api","count":' + str(count)
                    + ',"duration_sum_ms":' + str(count) + ',"duration_max_ms":1}]}\n').encode()
        row = measured_stages('phase-' + name, data, expected, work, labels)
        row.update(name=name, input_sha256=hashlib.sha256(data).hexdigest())
        rows.append(row)
    return rows


case("launcher-completion-contract", launcher_tests.completion_contract)
if "windows-diagnostic-control" in args.case:
    case("windows-diagnostic-control", windows_diagnostic_control)
if "launcher-windows-completion-contract" in args.case:
    case("launcher-windows-completion-contract", launcher_tests.windows_completion_contract)
if "launcher-windows-completion-fault" in args.case:
    case("launcher-windows-completion-fault", launcher_tests.windows_completion_fault_control)
if "launcher-acceptance-corpus" in args.case:
    case("launcher-acceptance-corpus", lambda: acceptance_cli.replay(repo, evidence, run))
if "launcher-acceptance-stop-first" in args.case:
    case("launcher-acceptance-stop-first", lambda: acceptance_cli.replay(repo, evidence, run, stop_on_failure=True))
case("launcher-receipt-contract", launcher_tests.receipt_contract)
for scenario in ("empty", "file", "relative", "encoding", "invocation", "invalid-utf8-argument",
                 "unicode-quoting", "closed-stdin", "unavailable-backend", "unavailable-bus",
                 "open", "sixteen", "budget", "development", "bounded-128", "development-128",
                 "bounded-192", "bounded-192-end-space", *launcher_tests.FLAT_192, *launcher_tests.DEVELOPMENT_192,
                 "bounded-256-escaped-key", "development-256-escaped-key", "profile-injection"):
    name = "launcher-" + scenario
    if name in args.case:
        case(name, lambda scenario=scenario: launcher_tests.command(repo, evidence, scenario))
if "launcher-unsupported" in args.case:
    case("launcher-unsupported", lambda: launcher_tests.command(repo, evidence, "unsupported"))
if "launcher-setup-full-stderr" in args.case:
    case("launcher-setup-full-stderr", lambda: launcher_tests.setup_full_stderr(repo, evidence))
case("direct-and-forged-bypass", bypass)
case("wrong-memory-cap", wrong_cap)
case("empty-stdin", empty)
if "distinct-group-ceiling" in args.case:
    case("distinct-group-ceiling", distinct_group_ceiling)
if "accounting-capacity-4096" in args.case:
    case("accounting-capacity-4096", distinct_group_ceiling)
case("file-two-records", file_report)
case("stdin-table-filter", table_filter)
case("long-filter-validates", long_filter)
case("invocation-and-open-errors", errors_before_open)
case("blocked-selected-open", blocked_open)
case("blocked-stdin-read", lambda: blocked_io(0))
case("blocked-stdout-write", lambda: blocked_io(1))
case("blocked-stderr-diagnostic", lambda: blocked_io(2))
case("read-directory-error", lambda: stream_failure("read-directory"))
case("broken-stdout-error", lambda: stream_failure("broken-stdout"))
case("broken-stderr-preserves-error", lambda: stream_failure("broken-stderr"))
case("fixed-capacity-sixteen-records", fixed_capacity_growth)
case("fixed-capacity-128-records", lambda: fixed_capacity_growth(128))
case("fixed-capacity-192-records", lambda: fixed_capacity_growth(192))
case("fixed-capacity-192-end-space",
     lambda: fixed_capacity_growth(192, record=SPACED_RECORD, suffix="-end-space"))
for scenario, record in launcher_tests.FLAT_192.items():
    suffix = scenario.removeprefix("bounded-192")
    case("fixed-capacity-192" + suffix,
         lambda record=record, suffix=suffix: fixed_capacity_growth(192, record=record, suffix=suffix))
case("fixed-capacity-256-escaped-key",
     lambda: fixed_capacity_growth(256, record=launcher_tests.ESCAPED_KEY_RECORD, suffix="-escaped-key"))
case("bounded-exhaustion", bounded_exhaustion)
for count in (16, 64, 128):
    name = f"candidate-profile-{count}"
    if name in args.case:
        case(name, lambda count=count: fixed_capacity_delivery(count))
if "key-span-delivery" in args.case:
    case("key-span-delivery", key_span_delivery)
if "key-span-gain" in args.case:
    case("key-span-gain", lambda: key_span_delivery(require_gain=True))
if "key-span-primary" in args.case:
    case("key-span-primary", lambda: key_span_delivery(primary_only=True))
if "seven-record-capacity" in args.case:
    case("seven-record-capacity", seven_record_capacity)
if "full-line-capacity" in args.case:
    case("full-line-capacity", full_line_capacity)
if "fixed-capacity-sixtyfour-records" in args.case:
    case("fixed-capacity-sixtyfour-records", lambda: fixed_capacity_growth(64))
if "diagnostic-charge-attribution" in args.case:
    case("diagnostic-charge-attribution", charge_attribution)
for count in (2, 16):
    name = f"diagnostic-stage-profile-{count}"
    if name in args.case:
        case(name, lambda count=count: stage_profile(count))
if "compact-mixed" in args.case:
    case("compact-mixed", compact_mixed)
if "group-edges-4097" in args.case:
    case("group-edges-4097", group_edges_4097)
if "shuffled-group-delivery-4096" in args.case:
    case("shuffled-group-delivery-4096", shuffled_group_delivery)
for count in (16, 64, 128, 4096):
    name = f"distinct-group-delivery-{count}"
    if name in args.case:
        case(name, lambda count=count: distinct_group_delivery(count))
if "diagnostic-stage-primary" in args.case:
    case("diagnostic-stage-primary", stage_primary)
if "diagnostic-compiler-primary" in args.case:
    case("diagnostic-compiler-primary", lambda: stage_primary(compiler=True))
assert cases and (not args.case or {item["name"] for item in cases} == set(args.case)), "unknown case"
for path, binding in bindings.items():
    assert hashlib.sha256(Path(path).read_bytes()).hexdigest() == binding["sha256"], "source changed during run"
(evidence / "results.json").write_text(json.dumps({"inputs": bindings, "cases": cases,
    "passed": sum(item["passed"] for item in cases), "failed": sum(not item["passed"] for item in cases),
    "scope": f"Private log harness on {sys.platform}; selected-case evidence only, not stable profile or LOG005 closure"}, indent=2) + "\n")
sys.exit(any(not item["passed"] for item in cases))
