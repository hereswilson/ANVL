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
parser.add_argument("--expect-hook-failure", action="store_true")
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
    assert report["reaped"], report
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
    report, out, err = run("peak", ["allocate", "134217728"])
    assert report["unit_result"] == "success" and report["main_status"] == 0, report
    assert out == b"allocated-and-freed" and err == b"before-allocation", (out, err)
    assert report["peak_source"] == "cgroup.memory.peak_stop_post", report
    assert report["peak_memory_bytes"] >= 134217728, report
    return report


def wrong_unit_peak():
    unit = "anvl-log-" + "0" * 32 + ".service"
    membership = Path("/proc/self/cgroup").read_text()
    assert membership.startswith("0::/") and unit not in membership, membership
    receipt = evidence / "wrong-unit.json"
    result = subprocess.run([sys.executable, "-I", str(source), "--peak", unit, str(receipt)],
                            capture_output=True, timeout=5)
    assert (result.returncode, result.stdout, result.stderr) == (126, b"", b""), result
    assert not receipt.exists(), "wrong unit produced a peak receipt"
    return {"exit_code": result.returncode}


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


def control_failure(known_group=True):
    original_properties, original_popen = module.properties, subprocess.Popen
    observed, launched = {}, []

    def capture_launch(command, *positional, **keywords):
        child = original_popen(command, *positional, **keywords)
        if command[0] == "systemd-run":
            launched.append(child)
        return child

    def fail_after_start(unit):
        if not known_group:
            observed.update(unit=unit)
            raise RuntimeError("injected control-query failure before observation")
        if observed:
            raise RuntimeError("injected control-query failure")
        state = original_properties(unit)
        if state.get("ControlGroup") and int(state.get("ExecMainPID", "0")):
            observed.update(unit=unit, group=module.group_path(state["ControlGroup"], unit))
        return state

    pipe = os.pipe()
    prefix = "control" if known_group else "control-early"
    try:
        module.properties, subprocess.Popen = fail_after_start, capture_launch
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
        if not known_group:
            assert "group_empty=False" in failure, "unavailable control claimed confirmed cleanup"
        state = original_properties(observed["unit"])
        if state.get("ControlGroup"):
            assert not module.populated(module.group_path(state["ControlGroup"], observed["unit"])), state
        else:
            assert state.get("LoadState") == "not-found" or state.get("ActiveState") in ("failed", "inactive"), state
        return {"injected": "control query after startup" if known_group else "before any group observation",
                "client_reaped": True, "independently_observed_group_empty": True,
                "reported_failure": failure}
    finally:
        module.properties, subprocess.Popen = original_properties, original_popen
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


def failed_hook():
    report, out, err = run("failed-hook", ["stdio"])
    assert out == b"OUT\x00\xff:\x00A\xff\n" and err == b"ERR\x00\xfe", (out, err)
    assert report["main_code"] == 1 and report["main_status"] == 0, report
    assert report["client_status"] != 0 and report["unit_result"] != "success", report
    assert report["main_result"] == "success", report
    return report


if args.expect_hook_failure:
    case("completed_worker_failed_hook", failed_hook)
else:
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
assert cases and (not args.case or {item["name"] for item in cases} == set(args.case)), "unknown case"
for path, digest in bindings.items():
    assert hashlib.sha256(Path(path).read_bytes()).hexdigest() == digest, path
(evidence / "results.json").write_text(json.dumps({
    "schema": "anvl-log-linux-supervisor-tests/1", "inputs": bindings, "cases": cases,
    "scope": "Synthetic Linux workers, not ANVL execution, stable profile or OS sandbox certification"
}, indent=2) + "\n")
raise SystemExit(any(not item["passed"] for item in cases))
