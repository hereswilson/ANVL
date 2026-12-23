"""Real systemd/cgroup checks with literal byte and OS-state oracles."""
if not __debug__:
    raise SystemExit("CLI boundary checks require enabled assertions")

import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time

parser = argparse.ArgumentParser()
parser.add_argument("--evidence", type=Path, required=True)
parser.add_argument("--supervisor", type=Path, default=Path(__file__).with_name("linux_supervisor.py"))
parser.add_argument("--case", action="append", default=[])
args = parser.parse_args()
evidence = args.evidence.resolve()
evidence.mkdir(parents=True, exist_ok=False)
source = args.supervisor.resolve()
probe = Path(__file__).with_name("linux_supervisor_probe.py").resolve()
spec = importlib.util.spec_from_file_location("linux_supervisor", source)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
bindings = {}
for path in (source, Path(__file__).resolve(), probe, Path(sys.executable).resolve()):
    bindings[str(path)] = hashlib.sha256(path.read_bytes()).hexdigest()
    if path.suffix == ".py":
        shutil.copyfile(path, evidence / path.name)
cases = []


def run(name, arguments, memory=268435456, deadline=5000, blocking=None, tasks=1):
    pipe = os.pipe() if blocking else None
    input_path = evidence / (name + ".input")
    input_path.write_bytes(b"\x00A\xff\n")
    out_path, err_path = evidence / (name + ".stdout"), evidence / (name + ".stderr")
    try:
        with input_path.open("rb") as inp, out_path.open("xb") as out, err_path.open("xb") as err:
            report = module.run(sys.executable, ["-I", str(probe), *arguments],
                                pipe[0] if blocking == "read" else inp,
                                pipe[1] if blocking == "write" else out, err,
                                memory_bytes=memory, deadline_ms=deadline, tasks_max=tasks)
    finally:
        if pipe:
            for fd in pipe:
                os.close(fd)
    assert report["reaped"] and report["peak_source"] == "cgroup.memory.peak_parent", report
    # Unit removal is a separate observation, not just the launcher's return code.
    state = subprocess.run(["systemctl", "--user", "show", report["unit"], "-p", "LoadState"],
                           capture_output=True, text=True, timeout=3, check=False)
    assert state.stdout.strip() == "LoadState=not-found", state
    if report.get("cgroup_path"):
        group = Path(report["cgroup_path"])
        assert not group.exists() or "populated 0" in (group / "cgroup.events").read_text()
    return report, out_path.read_bytes(), err_path.read_bytes()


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


def stdio():
    report, out, err = run("stdio", ["stdio"])
    assert report["main_status"] == 0 and report["unit_result"] == "success", report
    assert not report["deadline_exceeded"], report
    assert out == b"OUT\x00\xff:\x00A\xff\n" and err == b"ERR\x00\xfe", (out, err)
    return report


def arguments():
    expected = ["", "has space", 'a"b', "tail\\", "$HOME", "${USER}", "$$", "é😀"]
    report, out, err = run("arguments", ["arguments", *expected])
    assert report["main_status"] == 0 and not report["deadline_exceeded"], report
    assert json.loads(out) == expected and not err, (out, err)
    return report


def limits():
    report, out, err = run("limits", ["limits"], memory=67108864, tasks=2)
    value = json.loads(out)
    assert {key: value[key] for key in ("memory.max", "memory.swap.max", "pids.max", "memory.oom.group")} == {
        "memory.max": "67108864", "memory.swap.max": "0", "pids.max": "2", "memory.oom.group": "1"}, value
    assert not Path(f"/proc/{value['pid']}").exists(), value
    assert report["main_status"] == 0 and not err, report
    return report


def peak():
    # Check the real transient systemd argv path, not only direct hook execution.
    from unittest.mock import patch
    scratch = evidence / """peak 'space' "quoted" %s $name"""
    scratch.mkdir()
    with patch.object(module.tempfile, "tempdir", str(scratch)):
        report, out, err = run("peak", ["allocate", "134217728"])
    assert report["unit_result"] == "success" and report["main_status"] == 0, report
    assert out == b"allocated-and-freed" and err == b"before-allocation", (out, err)
    assert report["peak_source"] == "cgroup.memory.peak_parent", report
    assert report["peak_memory_bytes"] >= 134217728, report
    return report


def wrong_unit_peak():
    from unittest.mock import patch
    real = module.verify_parent
    seen = []

    def mismatch(root, fd, lease, nonce, tasks, phase, state):
        seen.append(phase)
        if phase == "final":
            nonce = "0" * 32
        return real(root, fd, lease, nonce, tasks, phase, state)

    with patch.object(module, "verify_parent", mismatch):
        try:
            run("wrong-unit", ["stdio"])
        except RuntimeError as error:
            assert "stale unit identity" in str(error) and "group_empty=True" in str(error), error
        else:
            raise AssertionError("accepted wrong generation")
    assert seen == ["new", "live", "final"]
    assert (evidence / "wrong-unit.stdout").read_bytes() == b"OUT\x00\xff:\x00A\xff\n"
    return seen


def oom():
    report, out, err = run("oom", ["allocate", "134217728"], memory=67108864)
    assert report["unit_result"] == "oom-kill" and report["main_status"] != 0, report
    assert out == b"" and err == b"before-allocation", (out, err)
    return report


def blocked(mode):
    report, _, err = run("blocked-" + mode, [mode], deadline=750, blocking=mode)
    assert report["deadline_exceeded"] and report["unit_result"] == "timeout", report
    assert err == ("before-" + mode).encode(), err
    assert report["elapsed_ms"] < 7000, report
    return report


def descendants():
    report, out, err = run("descendant", ["descendant"], tasks=2)
    child = int(out)
    assert not Path(f"/proc/{child}").exists(), (child, report)
    assert report["main_status"] == 0 and not err, report
    return report


def unrelated_fd():
    with (evidence / "sentinel").open("xb") as sentinel:
        os.set_inheritable(sentinel.fileno(), True)
        report, out, err = run("fd", ["fd", str(sentinel.fileno())])
    assert (evidence / "sentinel").read_bytes() == b"", "unrelated fd leaked"
    assert out == b"excluded" and not err and report["main_status"] == 0, (report, out, err)
    return report


def control_failure(known_group=True, marker=True):
    original_show, original_popen = module._show, subprocess.Popen
    original_guard = module.guard_group
    observed, launched = {}, []

    def capture_launch(command, *positional, **keywords):
        child = original_popen(command, *positional, **keywords)
        if command[0] == "systemd-run" and "--scope" not in command:
            launched.append(child)
        return child

    def fail_after_start(unit, *args):
        if not unit.endswith(".service"):
            return original_show(unit, *args)
        if not known_group:
            observed.update(unit=unit)
            raise RuntimeError("injected control-query failure before observation")
        if observed:
            raise RuntimeError("injected control-query failure")
        states = original_show(unit, *args)
        state = states[0]
        if state.get("ControlGroup") and int(state.get("ExecMainPID", "0")):
            observed.update(unit=unit, group=module.group_path(state["ControlGroup"], unit))
        return states

    pipe = os.pipe()
    prefix = "control" if known_group else ("control-early" if marker else "control-no-marker")
    try:
        if not marker:
            module.guard_group = lambda ready, unit, known: None  # No guard observation either.
        module._show, subprocess.Popen = fail_after_start, capture_launch
        with (evidence / (prefix + ".stdout")).open("xb") as out, (evidence / (prefix + ".stderr")).open("xb") as err:
            try:
                module.run(sys.executable, ["-I", str(probe), "read"], pipe[0], out, err,
                           memory_bytes=67108864, deadline_ms=5000, tasks_max=1)
            except RuntimeError as error:
                failure = str(error)
            else:
                raise AssertionError("control failure became success")
        assert observed and len(launched) == 1
        assert launched[0].returncode is not None, "supervisor returned without reaping client"
        if not marker:
            assert "group_empty=False" in failure, "unavailable control claimed confirmed cleanup"
        elif not known_group:
            assert "group_empty=True" in failure, "guard identity did not confirm reaping"
        assert "injected control-query failure" in failure
        assert original_show(observed["unit"])[0]["LoadState"] == "not-found"
        if known_group:
            assert not observed["group"].exists()
            assert (evidence / (prefix + ".stderr")).read_bytes() == b"before-read"
        return {"injected": "control query after startup" if known_group else "before any group observation",
                "client_reaped": True, "independently_observed_group_empty": True,
                "reported_failure": failure}
    finally:
        module.guard_group = original_guard
        module._show, subprocess.Popen = original_show, original_popen
        for fd in pipe:
            os.close(fd)
        # Test cleanup remains active when the deliberately broken candidate fails.
        if observed:
            subprocess.run(["systemctl", "--user", "stop", observed["unit"]],
                           capture_output=True, timeout=5, check=False)
            subprocess.run(["systemctl", "--user", "reset-failed", observed["unit"]],
                           capture_output=True, timeout=1, check=False)
        for child in launched:
            child.wait(timeout=5)


def failed_evidence():
    from unittest.mock import patch
    real = module._show
    seen = []

    def damaged(unit, *args):
        states = real(unit, *args)
        if not unit.endswith(".service"):
            return states
        state = states[0]
        if state["MainPID"] == "0":
            assert state["ExecMainCode"] == "1" and state["ExecMainStatus"] == "0"
            seen.append(unit)
            del state["ExecMainPID"]
        return states

    with patch.object(module, "_show", damaged):
        try:
            run("bad-post", ["stdio"])
        except RuntimeError as error:
            assert "invalid terminal evidence" in str(error) and "group_empty=True" in str(error), error
        else:
            raise AssertionError("accepted missing terminal PID")
    assert (evidence / "bad-post.stdout").read_bytes() == b"OUT\x00\xff:\x00A\xff\n"
    assert (evidence / "bad-post.stderr").read_bytes() == b"ERR\x00\xfe"
    assert len(seen) == 1 and real(seen[0])[0]["LoadState"] == "not-found"
    return seen


def termination(signal):
    report, out, err = run("terminated" if signal else "two", ["term" if signal else "two"])
    assert out == err == b""
    observed = tuple(report[k] for k in ("main_code", "main_status", "client_status", "unit_result"))
    assert observed == ((2, 15, 0, "client-failure") if signal else (1, 2, 2, "exit-code")), report
    return report


def owner_loss():
    import select
    import signal
    import tempfile
    # Only the disposable parent is killed. No controller survives to stop the service.
    with tempfile.TemporaryDirectory(dir=evidence) as scratch:
        read, write = os.pipe()
        block, keep = os.pipe()
        child = os.fork()
        if not child:
            try:
                os.close(read)
                module.tempfile.tempdir = scratch
                wait = module.wait_terminal

                def announce(process, unit, parent, end):
                    state = module.properties(unit)
                    os.write(write, f"{unit} {state['MainPID']} {process.pid}".encode())
                    return wait(process, unit, parent, end)

                module.wait_terminal = announce
                with (evidence / "lost.stderr").open("xb") as err:
                    module.run(sys.executable, ["-I", str(probe), "read"], block, err, err,
                               memory_bytes=67108864, deadline_ms=5000, tasks_max=1)
            finally:
                os._exit(125)
        os.close(write)
        try:
            assert select.select([read], [], [], 3)[0]
            unit, worker, client = os.read(read, 512).decode().split()
            end = time.monotonic() + 1
            while (evidence / "lost.stderr").read_bytes() != b"before-read":
                assert time.monotonic() < end, "worker never ran"
                time.sleep(.005)
        finally:
            os.close(read)
            os.kill(child, signal.SIGKILL)
            assert os.waitpid(child, 0)[1] == signal.SIGKILL
        token = unit.removeprefix("anvl-log-").removesuffix(".service")
        lease, parent = "anvl-lease" + token + ".scope", "app-anvl" + token + ".slice"
        end = time.monotonic() + 3
        while Path("/proc", worker).exists() or Path("/proc", client).exists():
            assert time.monotonic() < end, "launcher death leaked tasks"
            time.sleep(.01)
        check = subprocess.run(["systemctl", "--user", "list-units", "--all", "--no-legend",
                                "--plain", "--no-pager", unit, lease, parent], timeout=1,
                               capture_output=True, check=True)
        assert not check.stdout.strip() and not check.stderr, check
        os.close(block)
        os.close(keep)
        return [unit, lease, parent]


def parent_controls():
    from unittest.mock import patch
    parent = evidence / "controlled.slice"
    parent.mkdir()
    state = dict(Id=parent.name, Transient="yes", InvocationID="a" * 32, LoadState="loaded",
                 ActiveState="active", SubState="active", Slice="app.slice", BindsTo="lease",
                 After="lease", ControlGroup="/" + parent.name)
    files = {"cgroup.events": "populated 0", "cgroup.stat": "nr_descendants 0",
             "pids.current": "0", "pids.max": "1", "cgroup.procs": "", "memory.peak": "7733"}
    for name, value in files.items():
        (parent / name).write_text(value)
    fd = os.open(parent, os.O_DIRECTORY)
    other = os.open(evidence, os.O_DIRECTORY)
    try:
        with patch.object(module, "CGROUP_ROOT", evidence):
            def verify(phase, handle=fd):
                return module.verify_parent(parent, handle, "lease", "a" * 32, 1, phase, state)

            assert verify("final")[1] == 7733
            for name, value, phase, reason in (
                    ("memory.peak", "7733", "new", "invalid parent peak"),
                    ("memory.peak", "0", "final", "invalid parent peak"),
                    ("memory.peak", "-1", "final", "invalid parent peak"),
                    ("cgroup.stat", "nr_descendants 1", "final", "unexpected slice population"),
                    ("cgroup.events", "populated 1", "final", "unexpected slice population"),
                    ("cgroup.procs", "701", "final", "unexpected slice population"),
                    ("pids.current", "1", "final", "unexpected slice population"),
                    ("pids.max", "2", "final", "unexpected slice population"),
                    ("pids.max", "1", "final", "wrong parent cgroup")):
                (parent / name).write_text(value)
                try:
                    verify(phase, other if reason == "wrong parent cgroup" else fd)
                except RuntimeError as error:
                    assert str(error) == reason, error
                else:
                    raise AssertionError((name, value, phase))
                (parent / name).write_text(files[name])
    finally:
        os.close(fd)
        os.close(other)
    return "fresh, complete and same directory required"


def lease_not_ready(missing=False):
    from unittest.mock import patch
    real = module._show
    seen = []

    def inactive(unit, root, timeout):
        state, parent = real(unit, root, timeout)
        assert unit.endswith(".scope") and state["ActiveState"] == "active", state
        seen.append(unit)
        return dict(state, ActiveState="inactive"), parent

    name = "no-pidfd" if missing else "no-lease"
    fault = (patch.object(os, "pidfd_open", side_effect=OSError("missing PIDFD")) if missing
             else patch.object(module, "_show", inactive))
    with fault, patch.object(subprocess, "Popen", wraps=subprocess.Popen) as launch:
        try:
            run(name, ["stdio"])
        except RuntimeError as error:
            reason = "missing PIDFD" if missing else "missing scope lease"
            assert reason in str(error) and "group_empty=False" in str(error), error
        else:
            raise AssertionError("started worker after lease failure")
    assert not any(c.args[0][0] == "systemd-run" for c in launch.call_args_list)
    assert not (evidence / (name + ".stdout")).read_bytes()
    assert not (evidence / (name + ".stderr")).read_bytes()
    if missing:
        assert not seen
    else:
        lease, = seen
        token = lease.removeprefix("anvl-lease").removesuffix(".scope")
        parent = "app-anvl" + token + ".slice"
        result = subprocess.run(["systemctl", "--user", "list-units", "--all", "--plain",
                                 "--no-legend", "--no-pager", lease, parent, "anvl-log-" + token + ".service"],
                                capture_output=True, timeout=1, check=True)
        assert not result.stdout.strip() and not result.stderr
    return "rejected before admission"


case("missing_pidfd", lambda: lease_not_ready(True))
case("lease_not_ready", lease_not_ready)
case("parent_controls", parent_controls)
case("abrupt_launcher_loss", owner_loss)
case("completed_worker_missing_evidence", failed_evidence)
case("sigterm_is_not_success", lambda: termination(True))
case("worker_exit_two", lambda: termination(False))
case("distinct_binary_stdio", stdio)
case("literal_argv_without_expansion", arguments)
case("actual_cgroup_limits", limits)
case("allocate_free_immediate_exit_peak", peak)
case("wrong_unit_peak", wrong_unit_peak)
case("oom_whole_group_cleanup", oom)
case("blocked_read_ignores_term", lambda: blocked("read"))
case("blocked_write_ignores_term", lambda: blocked("write"))
case("zero_exit_does_not_leave_descendant", descendants)
case("unrelated_fd_is_not_inherited", unrelated_fd)
case("control_failure_still_reaps", control_failure)
case("early_control_failure_still_reaps", lambda: control_failure(False))
case("unobserved_group_stays_unconfirmed", lambda: control_failure(False, False))
assert cases and (not args.case or {item["name"] for item in cases} == set(args.case)), "unknown case"
for path, digest in bindings.items():
    assert hashlib.sha256(Path(path).read_bytes()).hexdigest() == digest, path
(evidence / "results.json").write_text(json.dumps({
    "schema": "anvl-log-linux-supervisor-tests/1", "inputs": bindings, "cases": cases,
    "scope": "Synthetic Linux workers, not ANVL execution, stable profile or OS sandbox certification"
}, indent=2) + "\n")
raise SystemExit(any(not item["passed"] for item in cases))
