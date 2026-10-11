#!/usr/bin/env python3
"""Run one ANVL worker inside the approved Ubuntu containment boundary."""

from __future__ import annotations

import argparse
from collections.abc import Callable
import json
import os
import select
import shutil
import subprocess
import sys
import time
import uuid

MAX_OUTPUT = 64 * 1024
SETUP_SECONDS = 5.0
RUN_SECONDS = 1.0


def emit_report(
    report: dict[str, object], invocation_id: str, engine: str | None,
    execution: object, public: bool,
) -> None:
    if public:
        report = {
            "schema": "anvl-restricted-host-result/0.1",
            "invocation_id": invocation_id,
            "class": report["final_class"],
            "engine": engine,
            "worker_started": report["worker_started"],
            "effect_prefix": report["effect_prefix"],
            "execution": execution,
            "operational": {
                "platform": "ubuntu",
                "contained": bool(report["namespaces"] and report["cgroup"]),
                "elapsed_ms": report["elapsed_ms"],
                "peak_worker_memory_bytes": report["peak_cgroup_memory_bytes"],
                "cpu_ns": report["cpu_ns"],
            },
        }
    print(json.dumps(report, separators=(",", ":"), sort_keys=True))


def read_line(process: subprocess.Popen[str], deadline: float, max_bytes: int = MAX_OUTPUT) -> str:
    line = bytearray()
    # shortcut: one-byte reads avoid buffered-line/deadline races, batch only if measured cost warrants it.
    while True:
        remaining = deadline - time.monotonic()
        if remaining <= 0 or not select.select([process.stdout], [], [], remaining)[0]:
            raise TimeoutError("contained worker deadline exceeded")
        byte = os.read(process.stdout.fileno(), 1)  # type: ignore[union-attr]
        if not byte:
            if line:
                raise RuntimeError("protocol_violation: truncated record")
            raise RuntimeError("contained worker closed before final")
        if len(line) >= max_bytes:
            raise RuntimeError("resource_exhausted: output")
        line.extend(byte)
        if byte == b"\n":
            try:
                return line.decode("utf-8")
            except UnicodeDecodeError as error:
                raise RuntimeError("protocol_violation: invalid utf8") from error


def capture_preflight(process: subprocess.Popen[bytes], command: list[str], request_line: str,
                      deadline: float | None = None,
                      before_release: Callable[[], None] | None = None) -> subprocess.CompletedProcess[str]:
    if deadline is None:
        deadline = time.monotonic() + SETUP_SECONDS
    pending = memoryview(request_line.encode("utf-8"))
    outputs = {process.stdout: bytearray(), process.stderr: bytearray()}
    total = 0
    try:
        for stream in (process.stdin, process.stdout, process.stderr):
            os.set_blocking(stream.fileno(), False)
        active = list(outputs)
        while pending or active:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                raise subprocess.TimeoutExpired(command, SETUP_SECONDS)
            readable, writable, _ = select.select(active, [process.stdin] if pending else [], [], remaining)
            if writable:
                try:
                    written = os.write(process.stdin.fileno(), pending[:4096])
                    pending = pending[written:]
                except BrokenPipeError:
                    if before_release is not None:
                        raise RuntimeError("protocol_violation: preflight closed input before measurement")
                    pending = pending[len(pending):]
                if not pending and before_release is None:
                    process.stdin.close()
            for stream in readable:
                data = os.read(stream.fileno(), min(4096, MAX_OUTPUT - total + 1))
                if not data:
                    active.remove(stream)
                    continue
                total += len(data)
                if total > MAX_OUTPUT:
                    raise RuntimeError("resource_exhausted: preflight output")
                outputs[stream].extend(data)
            if before_release is not None and not pending and b"\n" in outputs[process.stdout]:
                before_release()
                before_release = None
                process.stdin.close()
        if before_release is not None:
            raise RuntimeError("protocol_violation: preflight missing measurement frame")
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise subprocess.TimeoutExpired(command, SETUP_SECONDS)
        exit_code = process.wait(timeout=remaining)
        stdout = outputs[process.stdout].decode("utf-8")
        if not stdout.endswith("\n"):
            raise RuntimeError("protocol_violation: preflight framing")
        return subprocess.CompletedProcess(command, exit_code, stdout,
            outputs[process.stderr].decode("utf-8"))
    finally:
        try:
            if process.poll() is None:
                process.kill()
                process.wait(timeout=RUN_SECONDS)
        finally:
            for stream in (process.stdin, process.stdout, process.stderr):
                stream.close()


def read_admission_peak(unit: str) -> int:
    state = properties(unit)
    group = state.get("ControlGroup", "")
    if state.get("ActiveState") != "active" or not state.get("MainPID", "").isdigit() or int(state["MainPID"]) == 0 or not group.startswith("/"):
        raise RuntimeError("preflight measurement boundary is not live")
    # Read the kernel watermark before systemd v255 prunes the empty cgroup.
    with open("/sys/fs/cgroup" + group + "/memory.peak", "rb") as counter:
        value = counter.read(128)
    if not value.endswith(b"\n") or not value[:-1].isdigit() or int(value) <= 0:
        raise RuntimeError("preflight memory.peak is invalid")
    return int(value)


def run_preflight(worker: str, bwrap: str, request_line: str) -> tuple[subprocess.CompletedProcess[str], int]:
    if len(request_line.encode("utf-8")) > 2 * 1024 * 1024:
        raise RuntimeError("resource_exhausted: preflight input")
    if not request_line.endswith("\n"):
        raise RuntimeError("protocol_violation: preflight input framing")
    unit = f"anvl-admission-{os.getpid()}-{uuid.uuid4().hex[:8]}.service"
    command = contained_command(worker, bwrap, unit, "--preflight-measured")
    deadline = time.monotonic() + SETUP_SECONDS
    process = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE)
    peak = 0

    def measure() -> None:
        nonlocal peak
        peak = read_admission_peak(unit)

    try:
        result = capture_preflight(process, command, request_line, deadline, measure)
        return result, peak
    finally:
        # The direct child can exit while unit members still hold inherited pipes.
        stop = subprocess.run(["systemctl", "--user", "stop", unit],
                              capture_output=True, timeout=2)
        state = properties(unit)
        # systemd v255 only collects a transient unit after its recursive cgroup is empty.
        if state.get("LoadState") != "not-found":
            if stop.returncode != 0:
                raise RuntimeError("preflight containment cleanup failed")
            if state.get("ActiveState") not in {"inactive", "failed"} or state.get("MainPID") != "0":
                raise RuntimeError("preflight containment did not stop")
            group = state.get("ControlGroup", "")
            events = "/sys/fs/cgroup" + group + "/cgroup.events"
            if group and os.path.exists(events):
                with open(events, encoding="ascii") as status:
                    if "populated 0" not in status.read().splitlines():
                        raise RuntimeError("preflight containment remains populated")
            subprocess.run(["systemctl", "--user", "reset-failed", unit],
                           capture_output=True, timeout=2)


def contained_command(worker: str, bwrap: str, unit: str, mode: str, probe: bool = False) -> list[str]:
    return [
        "systemd-run", "--user", f"--unit={unit.removesuffix('.service')}",
        "--quiet", "--pipe", "--wait",
        "-p", "MemoryAccounting=yes", "-p", "MemoryMax=268435456",
        "-p", "MemorySwapMax=0", "-p", "CPUAccounting=yes", "-p", "CPUQuota=100%",
        # Admission needs only the reaper and parser; execution also has a control reader.
        "-p", f"TasksMax={2 if probe or mode in {'--preflight', '--preflight-measured'} else 3}",
        "-p", "RuntimeMaxSec=5s", "-p", "NoNewPrivileges=yes",
        "-p", "KillMode=control-group", "-p", "TimeoutStopSec=1s",
        "--", bwrap, "--die-with-parent", "--new-session", "--unshare-all",
        "--unshare-user", "--as-pid-1", "--disable-userns", "--assert-userns-disabled",
        "--clearenv", "--ro-bind", worker, "/worker", "--proc", "/proc",
        "--dev", "/dev", "--tmpfs", "/tmp", "--chdir", "/tmp", "/worker", mode,
    ]


def properties(unit: str) -> dict[str, str]:
    result = subprocess.run(
        [
            "systemctl",
            "--user",
            "show",
            unit,
            "-p",
            "Result",
            "-p",
            "ExecMainStatus",
            "-p",
            "MemoryPeak",
            "-p",
            "MemoryCurrent",
            "-p",
            "CPUUsageNSec",
            "-p", "ActiveState", "-p", "MainPID", "-p", "ControlGroup", "-p", "LoadState",
        ],
        check=True,
        capture_output=True,
        text=True,
        timeout=2,
    )
    return dict(line.split("=", 1) for line in result.stdout.splitlines() if "=" in line)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("worker")
    parser.add_argument("--expected", default="success")
    parser.add_argument("--bwrap", default="bwrap")
    parser.add_argument("--probe", action="store_true")
    parser.add_argument("--public-result", action="store_true")
    parser.add_argument("--withhold-after-effect", action="store_true")
    controls = parser.add_mutually_exclusive_group()
    controls.add_argument("--revoke-after-effect", action="store_true")
    controls.add_argument("--cancel-after-effect", action="store_true")
    args = parser.parse_args()

    worker = os.path.realpath(args.worker)
    is_file = os.path.isfile(worker)
    executable = os.access(worker, os.X_OK)
    if not is_file or not executable:
        try:
            mode = oct(os.stat(worker).st_mode & 0o7777)
        except OSError:
            mode = "unavailable"
        raise SystemExit(
            "static worker is absent or not executable: "
            f"worker_arg={args.worker!r} resolved={worker!r} "
            f"is_file={is_file} executable={executable} mode={mode}"
        )
    if not shutil.which(args.bwrap) or not shutil.which("systemd-run"):
        raise SystemExit("required containment primitive is absent")

    request_bytes = sys.stdin.buffer.readline(2 * 1024 * 1024 + 1)
    if not request_bytes.endswith(b"\n") or len(request_bytes) > 2 * 1024 * 1024:
        raise SystemExit("exactly one bounded newline-terminated request is required")
    request_line = request_bytes.decode("utf-8")
    request = json.loads(request_line)
    invocation_id = request["invocation_id"]
    engine = request.get("engine")
    probe_mode = request.get("mode") if args.probe else None
    if not args.probe:
        admission, _ = run_preflight(worker, args.bwrap, request_line)
        lines = admission.stdout.splitlines()
        if len(lines) != 1:
            raise SystemExit("preflight did not emit exactly one bounded record")
        record = json.loads(lines[0])
        if set(record) != {"schema", "invocation_id", "class"} or record["schema"] != "anvl-host-preflight/0.1" or record["invocation_id"] != invocation_id:
            raise SystemExit("invalid preflight record")
        if record["class"] != "accepted":
            if record["class"] != args.expected or admission.returncode == 0:
                raise SystemExit(f"unexpected preflight rejection: {record['class']}")
            report = {
                "schema": "anvl-linux-contained-run/1", "namespaces": False, "cgroup": False,
                "worker_started": False, "exit_code": admission.returncode,
                "peak_cgroup_memory_bytes": 0, "cpu_ns": 0, "elapsed_ms": 0,
                "final_class": record["class"], "effect_prefix": [], "sandbox_probe": False,
            }
            emit_report(report, invocation_id, engine, None, args.public_result)
            return 0
        if admission.returncode != 0:
            raise SystemExit("accepted preflight returned failure")
    unit = f"anvl-m2-{os.getpid()}-{uuid.uuid4().hex[:8]}.service"
    command = contained_command(worker, args.bwrap, unit, "--sealed-worker", args.probe)
    process = subprocess.Popen(
        command,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        bufsize=1,
    )
    started = time.monotonic()
    output_bytes = 0
    records: list[dict[str, object]] = []
    peak_memory = 0
    cpu_ns = 0
    worker_pid: int | None = None
    effects = 0
    try:
        process.stdin.write(request_line)  # type: ignore[union-attr]
        process.stdin.flush()  # type: ignore[union-attr]
        line = read_line(process, started + SETUP_SECONDS)
        while True:
            output_bytes += len(line.encode())
            if output_bytes > MAX_OUTPUT:
                raise RuntimeError("resource_exhausted: output")
            try:
                record = json.loads(line)
            except json.JSONDecodeError as error:
                raise RuntimeError("protocol_violation: malformed json") from error
            if set(record) != {
                "schema", "invocation_id", "kind", "sequence", "pid",
                "value", "class", "execution",
            }:
                raise RuntimeError("protocol_violation: record shape")
            if record["schema"] != "anvl-host-worker/0.1" or record["invocation_id"] != invocation_id:
                raise RuntimeError("protocol_violation: record identity")
            records.append(record)
            if record["kind"] != "final":
                active = properties(unit)
                for key in ("MemoryPeak", "MemoryCurrent"):
                    if active.get(key, "").isdigit():
                        peak_memory = max(peak_memory, int(active[key]))
                if active.get("CPUUsageNSec", "").isdigit():
                    cpu_ns = max(cpu_ns, int(active["CPUUsageNSec"]))
            if len(records) == 1:
                if record["kind"] != "ready" or record["sequence"] != 0 or record["value"] is not None or record["class"] is not None or record["execution"] is not None or not isinstance(record["pid"], int) or record["pid"] <= 0:
                    raise RuntimeError("protocol_violation: ready record")
                worker_pid = record["pid"]
                if args.probe:
                    probe_control = {"schema": "anvl-host-control/0.1", "invocation_id": invocation_id, "kind": "continue", "sequence": 0}
                    process.stdin.write(json.dumps(probe_control, separators=(",", ":")) + "\n")  # type: ignore[union-attr]
                    process.stdin.flush()  # type: ignore[union-attr]
            elif record["pid"] != worker_pid:
                raise RuntimeError("protocol_violation: worker identity changed")
            if record["kind"] == "final":
                if record["sequence"] != effects + 1 or record["value"] is not None:
                    raise RuntimeError("protocol_violation: final sequence")
                break
            if record["kind"] == "effect":
                effects += 1
                if record["sequence"] != effects or not isinstance(record["value"], int) or not 0 <= record["value"] <= 255 or record["class"] is not None or record["execution"] is not None:
                    raise RuntimeError("protocol_violation: effect record")
                control = {
                    "schema": "anvl-host-control/0.1",
                    "invocation_id": invocation_id,
                    "kind": "revoke" if args.revoke_after_effect else "cancel" if args.cancel_after_effect else "continue",
                    "sequence": record["sequence"],
                }
                if not args.withhold_after_effect:
                    process.stdin.write(json.dumps(control, separators=(",", ":")) + "\n")  # type: ignore[union-attr]
                    process.stdin.flush()  # type: ignore[union-attr]
            elif record["kind"] != "ready":
                raise RuntimeError("protocol_violation: unknown record kind")
            line = read_line(process, time.monotonic() + RUN_SECONDS, MAX_OUTPUT - output_bytes)
        process.stdin.close()  # type: ignore[union-attr]
        try:
            exit_code = process.wait(timeout=RUN_SECONDS)
        except subprocess.TimeoutExpired as error:
            raise TimeoutError("contained worker did not terminate") from error
        if process.stdout.read(1):  # type: ignore[union-attr]
            raise RuntimeError("protocol_violation: output after final")
        final = records[-1]
        if final["class"] != args.expected:
            raise RuntimeError(f"expected {args.expected}, received {final['class']}")
        if args.expected == "success":
            execution = final["execution"]
            expected_observation = (0, [], []) if args.probe else (42, [42], [42])
            if not isinstance(execution, dict) or (execution.get("encoded"), execution.get("inout"), execution.get("trace")) != expected_observation:
                raise RuntimeError("contained execution observation mismatch")
        accounting = properties(unit)
        if accounting.get("MemoryPeak", "").isdigit():
            peak_memory = max(peak_memory, int(accounting["MemoryPeak"]))
        if accounting.get("CPUUsageNSec", "").isdigit():
            cpu_ns = max(cpu_ns, int(accounting["CPUUsageNSec"]))
        if args.expected == "success" and (exit_code != 0 or accounting.get("Result") != "success"):
            raise RuntimeError("successful worker did not have a successful cgroup result")
        report = {
            "schema": "anvl-linux-contained-run/1",
            "namespaces": True,
            "cgroup": True,
            "worker_started": True,
            "exit_code": exit_code,
            "peak_cgroup_memory_bytes": peak_memory,
            "cpu_ns": cpu_ns,
            "elapsed_ms": round((time.monotonic() - started) * 1000),
            "final_class": final["class"],
            "effect_prefix": [record["value"] for record in records if record["kind"] == "effect"],
            "sandbox_probe": args.probe,
        }
        emit_report(report, invocation_id, engine, final["execution"], args.public_result)
        return 0
    except TimeoutError:
        subprocess.run(
            ["systemctl", "--user", "kill", "--kill-whom=all", "--signal=KILL", unit],
            capture_output=True,
        )
        if process.poll() is None:
            process.kill()
        process.wait()
        if args.expected != "deadline_exceeded":
            raise
        report = {
            "schema": "anvl-linux-contained-run/1",
            "namespaces": True,
            "cgroup": True,
            "worker_started": True,
            "exit_code": process.returncode,
            "peak_cgroup_memory_bytes": peak_memory,
            "cpu_ns": cpu_ns,
            "elapsed_ms": round((time.monotonic() - started) * 1000),
            "final_class": "deadline_exceeded",
            "effect_prefix": [record["value"] for record in records if record["kind"] == "effect"],
            "sandbox_probe": args.probe,
        }
        emit_report(report, invocation_id, engine, None, args.public_result)
        return 0
    except RuntimeError as error:
        accounting = properties(unit)
        for _ in range(20):
            for key in ("MemoryPeak", "MemoryCurrent"):
                if accounting.get(key, "").isdigit():
                    peak_memory = max(peak_memory, int(accounting[key]))
            if probe_mode != "memory" or accounting.get("Result") == "oom-kill" or peak_memory >= 128 * 1024 * 1024:
                break
            time.sleep(0.01)
            accounting = properties(unit)
        subprocess.run(
            ["systemctl", "--user", "kill", "--kill-whom=all", "--signal=KILL", unit],
            capture_output=True,
        )
        if process.poll() is None:
            process.kill()
        process.wait()
        child_stderr = process.stderr.read(4096).strip() if process.stderr is not None else ""
        detected = None
        if "resource_exhausted: output" in str(error):
            detected = "resource_exhausted"
        elif "protocol_violation" in str(error) or probe_mode in {"duplicate", "truncated"}:
            detected = "protocol_violation"
        elif probe_mode == "memory" and (accounting.get("Result") == "oom-kill" or peak_memory >= 128 * 1024 * 1024):
            detected = "resource_exhausted"
        elif probe_mode in {"crash", "nonzero"}:
            detected = "worker_crash"
        if detected == args.expected:
            report = {
                "schema": "anvl-linux-contained-run/1", "namespaces": True, "cgroup": True,
                "worker_started": True,
                "exit_code": process.returncode, "peak_cgroup_memory_bytes": peak_memory, "cpu_ns": cpu_ns,
                "elapsed_ms": round((time.monotonic() - started) * 1000), "final_class": detected,
                "effect_prefix": [record["value"] for record in records if record["kind"] == "effect"],
                "sandbox_probe": True,
            }
            emit_report(report, invocation_id, engine, None, args.public_result)
            return 0
        print(
            f"supervisor classification diagnostic: mode={probe_mode} peak={peak_memory} "
            f"accounting={accounting} child_stderr={child_stderr!r}",
            file=sys.stderr,
        )
        raise
    except BaseException:
        subprocess.run(
            ["systemctl", "--user", "kill", "--kill-whom=all", "--signal=KILL", unit],
            capture_output=True,
        )
        if process.poll() is None:
            process.kill()
            process.wait()
        if process.stderr is not None:
            diagnostic = process.stderr.read(4096)
            if diagnostic:
                print(diagnostic, file=sys.stderr, end="")
        raise
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        subprocess.run(["systemctl", "--user", "reset-failed", unit], capture_output=True)


if __name__ == "__main__":
    raise SystemExit(main())
