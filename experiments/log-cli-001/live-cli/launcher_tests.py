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


BOUNDED = {"cost_policy": "ElementChargeV2", "transitions": 16_000_000,
           "value_elements": 768_000_000, "value_bytes": 1_073_741_824}
DEVELOPMENT = {"cost_policy": "ElementChargeV2", "transitions": 1_000_000_000,
               "value_elements": 1_000_000_000, "value_bytes": 2_000_000_000}
WORK = {"transitions": 25_000, "value_elements": 10_000_000, "value_bytes": 12_000_000}

ESCAPED_KEY_RECORD = b'{"servic\\u0065":"api","level":"info","duration_ms": 1}\n'
FLAT_192 = {
    "bounded-192-before-digit": b'{"service":"api","level":"info","duration_ms": 1}\n',
    "bounded-192-reordered": b'{"level":"info","service":"api","duration_ms": 1}\n',
    "bounded-192-service-duration-level": b'{"service":"api","duration_ms": 1,"level":"info"}\n',
    "bounded-192-level-duration-service": b'{"level":"info","duration_ms": 1,"service":"api"}\n',
    "bounded-192-duration-service-level": b'{"duration_ms": 1,"service":"api","level":"info"}\n',
    "bounded-192-duration-level-service": b'{"duration_ms": 1,"level":"info","service":"api"}\n',
    "bounded-192-extra": b'{"service":"api","level":"info","duration_ms": 1,"x":0}\n',
    "bounded-192-metadata": b'{"service":"api","level":"info","duration_ms": 1,"region":27}\n',
    "bounded-192-shard": b'{"service":"api","level":"info","duration_ms": 1,"shard":27}\n',
    "bounded-192-escaped-key": ESCAPED_KEY_RECORD,
    "bounded-192-initial-escape": b'{"\\u0073ervice":"api","level":"info","duration_ms": 1}\n',
}
DEVELOPMENT_192 = ("development-192", "development-192-end-space", "development-192-before-digit",
                   "development-192-reordered", "development-192-escaped-key", "development-192-initial-escape")
ESCAPED_KEY_REPORT_256 = b'{"groups":[{"service":"api","count":256,"duration_sum_ms":256,"duration_max_ms":1}]}\n'
# An escaped NUL in the service requires full string validation and ownership.
EXHAUSTION_RECORD = b'{"servic\\u0065":"api\\u0000","level":"info","duration_ms": 1}\n'
EXHAUSTION_ROWS = 256
EXHAUSTION_INPUT = EXHAUSTION_RECORD * EXHAUSTION_ROWS
EXHAUSTION_REPORT = b'{"groups":[{"service":"api\\u0000","count":256,"duration_sum_ms":256,"duration_max_ms":1}]}\n'


def with_calls(worker, count):
    return dict(worker, host_attempts=count, host_responses=count, dispatched_calls=count)


def csv_completion_contract(report, receipt, backend):
    # Exercise the same supervisor evidence on both routes. Only CSV carries a tag.
    csv = dict(receipt, application="csv", stdout_bytes=len(b'{"name":"api","value":2}\n'))
    assert anvl_log.completion(report, csv, backend=backend) == 125, (backend, "CSV as log")
    # Isolate the tag check with a byte count that also fits a LOG table header.
    assert anvl_log.completion(report, dict(csv, stdout_bytes=46), backend=backend) == 125
    assert anvl_log.completion(report, csv, backend=backend, csv=True) == 0, (backend, "CSV")
    assert anvl_log.completion(report, dict(csv, stdout_bytes=0), backend=backend, csv=True) == 0, (
        backend, "header only")
    # Header data, EOF, flush, and one write only for the nonempty report.
    for size, minimum in ((0, 3), (csv["stdout_bytes"], 4)):
        sample = dict(csv, stdout_bytes=size)
        for count in range(minimum):
            assert anvl_log.completion(report, with_calls(sample, count), backend=backend, csv=True) == 125, (
                backend, "CSV", size, count)
        assert anvl_log.completion(report, with_calls(sample, minimum), backend=backend, csv=True) == 0
    for code in (2, 4, 5):
        native = (dict(report, ExitCode=code) if backend == "windows" else
                  dict(report, main_status=code, client_status=code,
                       main_result="exit-code", unit_result="exit-code"))
        # Lower bounds only: read, diagnostic attempt (even if it fails), and
        # separate writes for any stdout prefix. No guaranteed flush on error.
        for stdout, stderr, minimum in ((0, 24, 2), (0, 0, 2), (1, 0, 3), (4097, 1, 4)):
            error = dict(csv, exit_code=code, validated_return=code, stdout_flushed=False,
                         stdout_bytes=stdout, stderr_bytes=stderr)
            for calls, expected in ((minimum, code), (minimum - 1, 125)):
                actual = anvl_log.completion(native, with_calls(error, calls), backend=backend, csv=True)
                assert actual == expected, (backend, code, stdout, stderr, calls, expected, actual)
        if code == 4:
            unopened = dict(application="csv", state="input_open_failed", exit_code=4,
                            diagnostic_written=False, diagnostic_memory_bytes=1_073_741_824,
                            work_limits=BOUNDED, output_byte_ceiling=8_388_608)
            assert anvl_log.completion(native, unopened, backend=backend, csv=True) == 4
    for label, worker, dev in (
            ("log as CSV", receipt, False),
            ("wrong tag", dict(csv, application="log"), False),
            ("development limits", dict(csv, work_limits=DEVELOPMENT), False),
            ("development CSV", dict(csv, work_limits=DEVELOPMENT), True),
            ("unflushed CSV", dict(csv, stdout_flushed=False), False)):
        assert anvl_log.completion(report, worker, backend=backend, csv=True, development=dev) == 125, (
            backend, label)


def profile_contract(report, receipt, backend):
    accepted = rejected = 0
    for dev, profile in ((False, BOUNDED), (True, DEVELOPMENT)):
        worker = dict(receipt, work_limits=profile)
        # Five mandatory calls, 2048 further stdout chunks and one stderr chunk.
        # One more stderr byte still fits that write but exceeds the byte ceiling.
        exact = with_calls(dict(worker, stdout_bytes=8_388_607, stderr_bytes=1), 2054)
        assert anvl_log.completion(report, exact, backend=backend, development=dev) == 0
        accepted += 1
        # Synthetic counts probe lower bounds only. A partial stdout chunk cannot carry stderr.
        for stdout, stderr, calls, expected in (
                (14, 0, 3, 125), (14, 0, 4, 0),  # separate JSON opening and closing writes
                (0, 0, 0, 125), (0, 0, 4, 125),
                (13, 0, 8, 125), (15, 0, 8, 125), (45, 0, 8, 125),
                (46, 0, 0, 125), (46, 0, 1, 125), (46, 0, 2, 125), (46, 0, 3, 0),
                (47, 0, 8, 125), (55, 0, 8, 125), (56, 0, 4, 125), (56, 0, 5, 0),
                (85, 0, 8, 0), (5753, 0, 9, 0), (285_733, 0, 128, 0),
                (1648, 0, 5, 0), (1649, 0, 5, 125), (1649, 0, 6, 0),
                (5744, 0, 5, 125), (5744, 0, 6, 0), (5745, 0, 6, 125), (5745, 0, 7, 0),
                (5743, 1, 6, 125), (5743, 1, 7, 0),
                (16_384, 0, 4, 125), (12_288, 4096, 4, 125),
                (16_384, 0, 6, 125), (12_288, 4096, 6, 125),
                (16_385, 0, 6, 125), (16_383, 1, 6, 125),
                (16_384, 0, 8, 125), (16_384, 0, 9, 0),
                (12_288, 4096, 8, 125), (12_288, 4096, 9, 0),
                (12_288, 4097, 9, 125), (12_288, 4097, 10, 0),
                (8_388_607, 2, 2052, 125), (8_388_607, 1, 2052, 125), (8_388_607, 1, 2053, 125)):
            sample = with_calls(dict(worker, stdout_bytes=stdout, stderr_bytes=stderr), calls)
            actual = anvl_log.completion(report, sample, backend=backend, development=dev)
            assert actual == expected, (backend, dev, stdout, stderr, calls, expected, actual)
            if expected == 0:
                accepted += 1
            else:
                rejected += 1
        faults = [
            dict(worker, host_responses=3), dict(worker, dispatched_calls=4.0),
            dict(worker, stdout_bytes=None), dict(worker, stderr_bytes=-1),
            dict(exact, stderr_bytes=2), dict(worker, stdout_flushed=False),
            dict(worker, state="stopped"), dict(worker, adapter_failure="OutputByteLimit"),
            dict(worker, work_limits=dict(profile, cost_policy="Legacy")),
            dict(worker, work_limits=dict(profile, transitions=1_000_000)),
            dict(worker, work_limits=dict(profile, value_elements=256_000_000)),
            dict(worker, work_limits=dict(profile, transitions=3_000_000)),
            dict(worker, work_limits=dict(profile, value_elements=640_000_000)),
            dict(worker, work_limits=dict(BOUNDED, transitions=3_000_000, value_elements=640_000_000)),
            dict(worker, work_limits=BOUNDED if dev else DEVELOPMENT),
        ]
        for key in ("work_limits", "output_byte_ceiling", "stdout_bytes", "stderr_bytes",
                    "host_attempts", "host_responses", "dispatched_calls"):
            missing = dict(worker)
            del missing[key]
            faults.append(missing)
        for value in (1_048_576, 8_388_607, 8_388_609, 8_388_608.0, True):
            faults.append(dict(worker, output_byte_ceiling=value))
        for key in profile:
            missing = dict(profile)
            del missing[key]
            faults.append(dict(worker, work_limits=missing))
        for key in WORK:
            for value in (profile[key] + 1, float(profile[key]), True):
                faults.append(dict(worker, work_limits=dict(profile, **{key: value})))
        for bad in faults:
            assert anvl_log.completion(report, bad, backend=backend, development=dev) == 125, (backend, dev, bad)
            rejected += 1
    # Keep the existing log profile counts separate from the CSV controls.
    csv_completion_contract(report, receipt, backend)
    return accepted, rejected


def linux_terminal_contract(receipt):
    from unittest.mock import Mock, patch
    sup = anvl_log.linux_supervisor
    unit, lease = "anvl-log-a.service", "anvl-leasea.scope"
    live = dict(MainPID="712", Slice="app-anvla.slice", InvocationID="b" * 32)
    good = dict(Id=unit, InvocationID=live["InvocationID"], LoadState="loaded", Transient="yes",
                Slice=live["Slice"], After=lease, BindsTo=lease, MainPID="0", ControlPID="0",
                ExecMainCode="1", ExecMainPID="712", ExecMainStatus="0", Result="success",
                ActiveState="inactive", SubState="dead", ControlGroup="")

    def reject(message, function, *args):
        try:
            function(*args)
        except (RuntimeError, ValueError, subprocess.TimeoutExpired) as error:
            assert message in str(error), (message, error)
        else:
            raise AssertionError(("accepted bad evidence", args))

    def outcome(state, client=0):
        return sup.terminal_outcome(state, unit, lease, live, client)

    def complete(state, client, worker):
        report = dict(outcome(state, client), reaped=True, peak_memory_bytes=701,
                      peak_source="cgroup.memory.peak_parent")
        return anvl_log.completion(report, worker)

    assert complete(good, 0, receipt) == 0
    for code in (2, 3):
        state = dict(good, ActiveState="failed", SubState="failed", Result="exit-code",
                     ExecMainStatus=str(code))
        worker = dict(receipt, exit_code=code, validated_return=code, stdout_flushed=False)
        if code == 3:
            worker.update(state="invocation", diagnostic_written=True)
        assert complete(state, code, worker) == code
        assert complete(state, 0, worker) == 125
        reject("invalid terminal", outcome, dict(state, Result="success"), code)
        reject("invalid terminal", outcome, dict(state, ControlGroup="/remaining"), code)
    for key, value in (("Id", "wrong"), ("LoadState", "not-found"), ("Transient", "no"),
                       ("InvocationID", "c" * 32), ("BindsTo", ""), ("After", "elsewhere")):
        reject("stale unit", outcome, dict(good, **{key: value}))
    for key, value in (("ExecMainPID", "713"), ("Slice", "other"), ("MainPID", "712"),
                       ("ControlPID", "14"), ("ActiveState", "active"), ("SubState", "stop-post"),
                       ("ExecMainCode", "0"), ("ControlGroup", "/remaining")):
        reject("invalid terminal", outcome, dict(good, **{key: value}))
    for value in ("", "bad", "TERM", "٠", "+0", "256", False, 0, None):
        reject("invalid status", outcome, dict(good, ExecMainStatus=value))
    reject("invalid terminal", outcome, good, False)
    assert complete(good, 1, receipt) == 125
    assert complete(dict(good, ExecMainStatus="2"), 0, receipt) == 125
    for result, signum in (("success", 15), ("signal", 15), ("timeout", 9), ("oom-kill", 9)):
        state = dict(good, Result=result, ExecMainCode="2", ExecMainStatus=str(signum))
        if result != "success":
            state.update(ActiveState="failed", SubState="failed")
        report = outcome(state)
        assert report["unit_result"] == ("client-failure" if result == "success" else result)
        assert report["deadline_exceeded"] == (result == "timeout")
        assert complete(state, 0, receipt) == 125

    # Exactly two fresh records, not two copies of either unit or an old pair.
    parent = live["Slice"]
    service = dict(good, CollectMode="inactive-or-failed")
    group_state = dict(Id=parent, InvocationID="f" * 32, Transient="yes", LoadState="loaded",
                       ActiveState="active", SubState="active", Slice="app.slice", After=lease,
                       BindsTo=lease, CollectMode="inactive", ControlGroup="/app.slice/" + parent)

    def block(state):
        return "".join(f"{k}={v}\n" for k, v in state.items())

    a, b = block(service), block(group_state)
    response = Mock(returncode=0, stderr="", stdout=a + "\n" + b)
    with patch.object(subprocess, "run", return_value=response) as query:
        assert sup._show(unit, parent) == (service, group_state)
        query.assert_called_once()
        assert query.call_args.args[0][3:5] == [unit, parent]
        for text in (a, a + "\n" + a, a + "\n" + b + "\n" + b,
                     a + "Id=" + unit + "\n\n" + b, a + "\n" + b.replace(parent, "old.slice"),
                     a + "\n" + b.replace("Transient=yes\n", ""), a + "\n" + b + "Other=1\n"):
            response.stdout = text
            reject("invalid systemd", sup._show, unit, parent)
        response.stdout = block(dict(service, InvocationID="a" * 32)) + "\n" + b
        stale, current = sup._show(unit, parent)
        reject("stale unit", outcome, stale)
        reject("stale unit", sup.verify_unit, current, parent, lease, "e" * 32)

    # Absence is observable after cleanup, never while the service is pinned.
    absent = dict(Id=unit, LoadState="not-found")
    missing = block(absent)
    with patch.object(subprocess, "run", return_value=Mock(returncode=0, stderr="")) as query:
        reply = query.return_value
        reply.stdout = a
        assert sup.properties(unit) == service
        reply.stdout = missing
        for reply.returncode in (0, 4):
            assert sup._show(unit) == (absent,)
        reply.returncode = -9
        reject("control unavailable", sup._show, unit)
        reply.returncode, reply.stderr = 4, "failed"
        reject("control unavailable", sup._show, unit)

    for code, text, reason in ((-9, missing, "control unavailable"),
                               (4, missing, "not loaded"), (0, missing, "not loaded"),
                               (0, block(dict(service, LoadState="error")), "not loaded")):
        client = Mock(returncode=0)
        client.poll.return_value = 0
        client.wait.side_effect = [subprocess.TimeoutExpired("client", .25), 0]
        replies = [Mock(returncode=code, stderr="", stdout=text),
                   Mock(returncode=0, stderr="", stdout=a + "\n" + b)]
        with (patch.object(subprocess, "run", side_effect=replies) as query,
              patch.object(sup.time, "monotonic", return_value=0)):
            reject(reason, sup.wait_terminal, client, unit, parent, 1)
            query.assert_called_once()
            client.wait.assert_called_once_with(timeout=.25)

    # A live sample cannot replace the mandatory post-wait observation.
    process = Mock(returncode=0)
    process.poll.return_value = 0
    process.wait.side_effect = [subprocess.TimeoutExpired("client", .25), 0]
    with (patch.object(sup, "properties", return_value={"Result": "timeout"}) as show,
          patch.object(sup, "_show", return_value=(good, group_state)) as fresh,
          patch.object(sup.time, "monotonic", return_value=0)):
        assert sup.wait_terminal(process, unit, parent, 1) == (good, group_state, 0)
        show.assert_called_once_with(unit)
        fresh.assert_called_once_with(unit, parent)
        assert process.wait.call_args.kwargs["timeout"] == .25
        reject("deadline", sup.wait_terminal, process, unit, parent, 0)
    process.wait.side_effect = None
    for waited in (False, 2):
        process.wait.return_value = waited
        reject("inconsistent client", sup.wait_terminal, process, unit, parent, time.monotonic() + 1)
    process.wait.return_value = 0
    with patch.object(sup, "_show", side_effect=subprocess.TimeoutExpired("show", 1)):
        reject("show", sup.wait_terminal, process, unit, parent, time.monotonic() + 1)
    with patch.object(subprocess, "run", return_value=Mock(returncode=0, stderr="",
                                                          stdout="Result=success\nResult=success\n")):
        reject("invalid systemd", sup.properties, unit)
    group = sup.CGROUP_ROOT / "app.slice" / live["Slice"] / unit
    path = "/" + group.relative_to(sup.CGROUP_ROOT).as_posix()
    with tempfile.TemporaryDirectory() as directory:
        ready = Path(directory) / "guard.ready"
        assert sup.guard_group(ready, unit, group) is None
        for bad in (path + "/control", "/other/" + unit, path + "x", path[1:], "/../" + unit):
            ready.write_bytes(bad.encode())
            reject("invalid guard", sup.guard_group, ready, unit, group)
        ready.write_bytes(path.encode())
        assert sup.guard_group(ready, unit, group) == group
        pending = ready.with_name("guard.pending")
        pending.write_bytes(path.encode())
        ack = ready.with_name(unit + ".ack")
        ack.write_bytes(path.encode())
        reject("wrong guard acknowledgement", sup.wait_for_pin, unit, ready, time.monotonic() + 1)


def completion_contract():
    report = {"main_code": 1, "main_status": 0, "client_status": 0,
              "main_result": "success", "unit_result": "success", "reaped": True,
              "deadline_exceeded": False, "peak_memory_bytes": 140_000_000,
              "peak_source": "cgroup.memory.peak_parent"}
    receipt = {"state": "complete", "exit_code": 0, "validated_return": 0,
               "diagnostic_memory_bytes": 1_073_741_824, "stdout_flushed": True,
               "stdout_bytes": 14, "stderr_bytes": 0, "adapter_failure": None,
               "boundary_failure": None, "host_attempts": 4, "host_responses": 4,
               "dispatched_calls": 4, "work_limits": BOUNDED, "metrics": WORK,
               "output_byte_ceiling": 8_388_608}
    assert anvl_log.completion(dict(report, peak_source="cgroup.memory.peak_stop_post"), receipt) == 125
    assert anvl_log.completion(report, receipt) == 0
    linux_terminal_contract(receipt)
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
                 "diagnostic_memory_bytes": 1_073_741_824, "work_limits": BOUNDED,
                 "output_byte_ceiling": 8_388_608}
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
        (1, "stderr_bytes", 8_388_608), (1, "host_responses", 3),
        (1, "dispatched_calls", True), (1, "diagnostic_memory_bytes", 512),
        (1, "work_limits", DEVELOPMENT), (1, "work_limits", dict(BOUNDED, cost_policy="Legacy")),
        (1, "work_limits", dict(BOUNDED, transitions=16_000_000.0)),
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
    assert anvl_log.completion(report, receipt, development=True) == 125
    for dev, profile in ((False, BOUNDED), (True, DEVELOPMENT)):
        worker = dict(receipt, work_limits=profile)
        assert anvl_log.completion(report, worker, development=dev) == 0
        accepted += 1
        for key in WORK:
            limit = profile[key]
            exact = dict(WORK, **{key: limit})
            assert anvl_log.completion(report, dict(worker, metrics=exact), development=dev) == 0
            accepted += 1
            missing = dict(WORK)
            del missing[key]
            for value in (None, limit + 1, 0, -1, True, float(limit)):
                metrics = missing if value is None else dict(WORK, **{key: value})
                assert anvl_log.completion(report, dict(worker, metrics=metrics),
                                           development=dev) == 125, (dev, key, metrics)
                rejected += 1
    valid, invalid = profile_contract(report, receipt, "linux")
    return {"valid_outcomes": accepted + 1 + valid, "rejected_outcomes": rejected + 1 + invalid}


def windows_completion_contract():
    report = {"ProcessId": 123, "ExitCode": 0, "DeadlineExceeded": False,
              "Reaped": True, "PeakJobCommitBytes": 140_000_000,
              "PeakProcessCommitBytes": 130_000_000, "ElapsedMilliseconds": 25}
    receipt = {"state": "complete", "exit_code": 0, "validated_return": 0,
               "diagnostic_memory_bytes": 1_073_741_824, "stdout_flushed": True,
               "stdout_bytes": 14, "stderr_bytes": 0, "adapter_failure": None,
               "boundary_failure": None, "host_attempts": 4, "host_responses": 4,
               "dispatched_calls": 4, "work_limits": BOUNDED, "metrics": WORK,
               "output_byte_ceiling": 8_388_608}
    def complete(native, worker):
        return anvl_log.completion(native, worker, backend="windows")
    for code in (0, 2, 4, 5):
        assert complete(dict(report, ExitCode=code),
                        dict(receipt, exit_code=code, validated_return=code, stdout_flushed=code == 0)) == code
    for state, code in (("invocation", 3), ("input_open_failed", 4)):
        assert complete(dict(report, ExitCode=code),
                        {"state": state, "exit_code": code, "diagnostic_written": False,
                         "diagnostic_memory_bytes": 1_073_741_824, "work_limits": BOUNDED,
                         "output_byte_ceiling": 8_388_608}) == code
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
                       ("adapter_failure", "OutputByteLimit"), ("host_responses", 3),
                       ("work_limits", DEVELOPMENT), ("work_limits", dict(BOUNDED, value_bytes=1)),
                       ("metrics", None), ("metrics", dict(WORK, value_elements=768_000_001))):
        assert complete(report, dict(receipt, **{key: value})) == 125, (key, value)
        rejected += 1
    valid, invalid = profile_contract(report, receipt, "windows")
    return {"valid_outcomes": 6 + valid, "rejected_outcomes": rejected + invalid}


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
    elif scenario == "sixteen":
        data = b'{"service":"api","level":"info","duration_ms":1}\n' * 16
        expected = (0, b'{"groups":[{"service":"api","count":16,"duration_sum_ms":16,"duration_max_ms":1}]}\n', b"")
    elif scenario in ("bounded-128", "development-128"):
        data = b'{"service":"api","level":"info","duration_ms":1}\n' * 128
        expected = (0, b'{"groups":[{"service":"api","count":128,"duration_sum_ms":128,"duration_max_ms":1}]}\n', b"")
    elif scenario in ("bounded-256-escaped-key", "development-256-escaped-key"):
        data = ESCAPED_KEY_RECORD * 256
        expected = (0, ESCAPED_KEY_REPORT_256, b"")
    elif scenario in ("budget", "development"):
        # Only the paired bounded-exhaustion receipt identifies the cause of exit 125.
        assert sys.platform in ("linux", "win32")
        data = EXHAUSTION_INPUT
        expected = (125, b"", b"") if scenario == "budget" else (0, EXHAUSTION_REPORT, b"")
    elif scenario in FLAT_192 or scenario in ("bounded-192", "bounded-192-end-space", *DEVELOPMENT_192):
        if scenario in ("bounded-192-end-space", "development-192-end-space"):
            data = b'{"service":"api","level":"info","duration_ms":1 }\n' * 192
        elif scenario in ("bounded-192", "development-192"):
            data = b'{"service":"api","level":"info","duration_ms":1}\n' * 192
        else:
            data = FLAT_192[scenario.replace("development-", "bounded-", 1)] * 192
        report = b'{"groups":[{"service":"api","count":192,"duration_sum_ms":192,"duration_max_ms":1}]}\n'
        expected = (0, report, b"")
    elif scenario == "profile-injection":
        arguments = ["--development-receipt", "--", "-"]
        expected = (3, b"", b"anvl-log: invocation line=0\n")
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
    if scenario in ("development", "development-128", *DEVELOPMENT_192, "development-256-escaped-key"):
        argv = [sys.executable, "-B", "-c",
                "import sys; sys.path.insert(0,sys.argv.pop(1)); import anvl_log; "
                "sys.exit(anvl_log.main(development=True))", str(script.parent), *arguments]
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
