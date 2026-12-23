"""Private LOG resource supervisor; a process report is not ANVL completion."""
import os
import sys
import time

if __name__ != "__main__":  # The isolated pre-exec guard needs none of these.
    from pathlib import Path
    from contextlib import contextmanager
    import re
    import subprocess
    import tempfile
    import uuid

    CGROUP_ROOT = Path("/sys/fs/cgroup")
CONTROL_SECONDS = 1.0
SETUP_SECONDS = 3.0
CLEANUP_SECONDS = 3.0
FIELDS = ("Id", "Transient", "InvocationID", "LoadState", "ActiveState", "SubState",
          "MainPID", "ControlPID", "ExecMainPID", "ExecMainCode", "ExecMainStatus", "Result",
          "ControlGroup", "Slice", "BindsTo", "After", "CollectMode")


def unique_fields(pairs):
    fields = {}
    for key, value in pairs:
        if key in fields:
            raise ValueError("duplicate field")
        fields[key] = value
    return fields


def status_number(text, maximum=255):
    if not isinstance(text, str) or not text.isascii() or not text.isdecimal():
        raise ValueError("invalid status")
    value = int(text)
    if value > maximum:
        raise ValueError("invalid status")
    return value


def _startup_left(end):
    left = end - time.monotonic()
    if not 0 < left <= SETUP_SECONDS:
        raise TimeoutError("guard startup deadline")
    return left


def wait_for_pin(unit, ready, setup_end):
    """Guard only, after publishing guard.ready and before execve."""
    original = os.lstat(os.path.join(os.path.dirname(ready), "guard.pending"))
    ack = os.path.join(os.path.dirname(ready), unit + ".ack")
    while True:
        _startup_left(setup_end)
        try:
            observed = os.lstat(ack)
        except FileNotFoundError:
            time.sleep(min(0.005, _startup_left(setup_end)))
            continue
        if not os.path.samestat(original, observed):
            raise RuntimeError("wrong guard acknowledgement")
        _startup_left(setup_end)
        return


if __name__ != "__main__":
    @contextmanager
    def _manager(setup_end):
        """One private user bus, with bounded authentication and method calls."""
        import ctypes as c

        end = min(setup_end, time.monotonic() + CONTROL_SECONDS)
        lib = c.CDLL("libsystemd.so.0")
        ptr, string = c.c_void_p, c.c_char_p
        bus = ptr()

        def bind(fn, result, *args):
            fn.restype = result
            fn.argtypes = args
            return fn

        connect = bind(lib.sd_bus_open_user, c.c_int, c.POINTER(ptr))
        close = bind(lib.sd_bus_close_unref, ptr, ptr)
        connected = bind(lib.sd_bus_is_ready, c.c_int, ptr)
        process = bind(lib.sd_bus_process, c.c_int, ptr, c.POINTER(ptr))
        wait = bind(lib.sd_bus_wait, c.c_int, ptr, c.c_uint64)
        timeout = bind(lib.sd_bus_set_method_call_timeout, c.c_int, ptr, c.c_uint64)
        method = bind(lib.sd_bus_call_method, c.c_int, ptr, string, string, string,
                      string, ptr, c.POINTER(ptr), string)

        def check(rc, op):
            if rc < 0:
                raise OSError(-rc, op)
            return rc

        def remaining():
            us = int((end - time.monotonic()) * 1_000_000)
            if us <= 0:
                raise TimeoutError("user bus deadline")
            return us

        def call(op, signature, *args):
            nonlocal end
            if op == b"UnrefUnit":
                end = time.monotonic() + CONTROL_SECONDS
            check(timeout(bus, remaining()), "set method timeout")
            rc = method(bus, b"org.freedesktop.systemd1", b"/org/freedesktop/systemd1",
                        b"org.freedesktop.systemd1.Manager", op, None, None, signature, *args)
            if check(rc, op.decode("ascii")) != 1:
                raise RuntimeError("missing method reply")

        remaining()
        try:
            check(connect(c.byref(bus)), "open user bus")
            if not bus:
                raise RuntimeError("missing private bus")
            # The synchronous method timeout starts *after* bus authentication.
            while not check(connected(bus), "bus readiness"):
                remaining()
                if not check(process(bus, None), "bus process"):
                    check(wait(bus, remaining()), "bus wait")
            yield call, remaining
        finally:
            if bus:
                close(bus)

    @contextmanager
    def pin_service(unit, ready, setup_end):
        """Call the yielded function only after validating the live identities."""
        from ctypes import c_char_p

        if not re.fullmatch(r"anvl-log-[0-9a-f]{32}\.service", unit):
            raise ValueError("invalid service pin")
        name = c_char_p(unit.encode("ascii"))

        def acknowledge():
            nonlocal armed
            if not armed:
                raise RuntimeError("guard release outside pin")
            armed = False
            _startup_left(setup_end)
            # Exclusive atomic link in this launch's private directory.
            os.link(ready, ready.with_name(unit + ".ack"))

        with _manager(setup_end) as (call, remaining):
            call(b"RefUnit", b"s", name)
            try:
                remaining()
                armed = True
                yield acknowledge
            finally:
                armed = False
                call(b"UnrefUnit", b"s", name)
                remaining()


def properties(unit):
    state = _show(unit)[0]
    require(state.get("LoadState") == "loaded", "pinned service not loaded")
    return state


def _show(unit, parent=None, timeout=CONTROL_SECONDS):
    # Only batch evidence from one phase. Never reuse a live sample after wait().
    units = (unit, parent) if parent else (unit,)
    fields = (*FIELDS, "TasksMax") if unit.endswith(".scope") else FIELDS
    result = subprocess.run(["systemctl", "--user", "show", *units, "-p", ",".join(fields)],
                            capture_output=True, text=True, timeout=timeout, check=False)
    if len(result.stdout) > 16384 or len(result.stderr) > 16384:
        raise RuntimeError("oversize systemd control reply")
    try:
        records = tuple(unique_fields(line.split("=", 1) for line in block.splitlines())
                        for block in result.stdout.removesuffix("\n").split("\n\n"))
    except ValueError as error:
        raise RuntimeError("invalid systemd evidence") from error
    missing = not parent and records[0].get("LoadState") == "not-found"
    if result.stderr or (result.returncode != 0 and not (missing and result.returncode == 4)):
        raise RuntimeError("systemd control unavailable")
    require(tuple(r.get("Id") for r in records) == units and unit != parent,
            "invalid systemd unit batch")
    if not missing:
        for name, record in zip(units, records):
            expected = set(fields)
            if not name.endswith(".service"):
                expected.difference_update(("MainPID", "ControlPID", "ExecMainPID",
                                            "ExecMainCode", "ExecMainStatus"))
            if name.endswith(".slice"):
                expected.remove("Result")
            require(record.keys() == expected, "invalid systemd fields")
    return records


def group_path(relative, unit, known=None):
    if not relative.startswith("/") or ".." in relative.split("/") or os.path.basename(relative) != unit:
        raise RuntimeError("unexpected unit cgroup")
    if __name__ == "__main__":
        return os.path.join("/sys/fs/cgroup", relative.lstrip("/"))
    group = CGROUP_ROOT / relative.lstrip("/")
    if known is not None and group != known:
        raise RuntimeError("inconsistent unit cgroup")
    return group


def guard_group(ready, unit, known):
    try:
        with ready.open("rb") as stream:
            data = stream.read(4097)
    except FileNotFoundError:
        return None
    if data != ("/" + known.relative_to(CGROUP_ROOT).as_posix()).encode("ascii"):
        raise RuntimeError("invalid guard cgroup")
    return group_path(data.decode("ascii"), unit, known)


def require(condition, reason):
    if not condition:
        raise RuntimeError(reason)


def verify_unit(state, unit, lease, generation=None):
    nonce = state.get("InvocationID", "")
    require(state.get("Id") == unit and state.get("LoadState") == "loaded"
            and state.get("Transient") == "yes" and re.fullmatch("[0-9a-f]{32}", nonce)
            and nonce != "0" * 32 and generation in (None, nonce)
            and lease in state.get("BindsTo", "").split() and lease in state.get("After", "").split(),
            "stale unit identity")
    return nonce


def verify_parent(root, fd, lease, generation, tasks, phase, state):
    nonce = verify_unit(state, root.name, lease, generation)
    require(state.get("ActiveState") == state.get("SubState") == "active"
            and state.get("Slice") == "app.slice"
            and state.get("ControlGroup") == "/" + root.relative_to(CGROUP_ROOT).as_posix()
            and os.path.samestat(os.fstat(fd), root.lstat()), "wrong parent cgroup")

    def read(name):
        with open(os.open(name, os.O_RDONLY | os.O_NOFOLLOW, dir_fd=fd), "r") as stream:
            return stream.read(8192).strip()

    count = "1" if phase == "live" else "0"
    require(unique_fields(row.split() for row in read("cgroup.events").splitlines())["populated"] == count
            and unique_fields(row.split() for row in read("cgroup.stat").splitlines())["nr_descendants"] == count
            and read("pids.current") == count and read("pids.max") == str(tasks)
            and not read("cgroup.procs"), "unexpected slice population")
    peak = read("memory.peak")
    require(peak.isascii() and peak.isdecimal() and len(peak) <= 20
            and (peak == "0" if phase == "new" else int(peak) > 0), "invalid parent peak")
    return nonce, int(peak)


def terminal_outcome(state, unit, lease, live, client):
    verify_unit(state, unit, lease, live["InvocationID"])
    code = status_number(state.get("ExecMainCode"), 3)
    status = status_number(state.get("ExecMainStatus"))
    result = state.get("Result")
    terminal = ("inactive", "dead") if result == "success" else ("failed", "failed")
    require(code in (1, 2, 3) and (code == 1 or status > 0)
            and type(client) is int and result and state.get("Slice") == live["Slice"]
            and state.get("ExecMainPID") == live["MainPID"]
            and (state.get("ActiveState"), state.get("SubState")) == terminal
            and state.get("MainPID") == state.get("ControlPID") == "0"
            and state.get("ControlGroup") == "", "invalid terminal evidence")
    if result in ("success", "exit-code") and (
            code != 1 or status != client or (status == 0) != (result == "success")):
        result = "client-failure"
    return dict(main_pid=int(live["MainPID"]), main_code=code, main_status=status,
                main_result=state["Result"], unit_result=result, client_status=client,
                deadline_exceeded=result == "timeout")


def wait_terminal(process, unit, parent, end):
    while True:
        left = end - time.monotonic()
        require(left > 0, "supervisor deadline")
        try:
            client = process.wait(timeout=min(0.25, left))
        except subprocess.TimeoutExpired:
            properties(unit)  # A failed live query remains a supervision failure.
            continue
        require(type(client) is int and client == process.poll()
                and type(process.returncode) is int, "inconsistent client status")
        state, group = _show(unit, parent)  # Always fresh, after the client was reaped.
        require(time.monotonic() <= end, "supervisor deadline")
        return state, group, client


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
                        tasks_max, Path(directory) / "guard.ready", same_directory)


def open_lease():
    # EOF terminates this one reader on launcher loss, even before scope creation.
    return subprocess.Popen(["/bin/dash", "-c", "IFS= read -r line || exit 0; exit 125"],
                            stdin=subprocess.PIPE, stdout=subprocess.DEVNULL,
                            stderr=subprocess.DEVNULL, close_fds=True, env={})


def start_parent(reader, root, lease, tasks, setup_end, deadline_ms):
    from ctypes import c_char_p as s, c_uint32 as u, c_uint64 as t

    match = re.fullmatch(r"app-anvl([0-9a-f]{32})\.slice", root.name)
    require(match and lease == "anvl-lease" + match[1] + ".scope", "invalid lease pair")
    runtime = deadline_ms * 1000 + int((SETUP_SECONDS + CLEANUP_SECONDS) * 1_000_000)
    require(0 < runtime < 2**64 - 1 and 0 < tasks < 2**64 - 1, "invalid lease limits")
    require(reader.pid > 1 and reader.pid != os.getpid() and reader.poll() is None,
            "invalid lease reader")
    _startup_left(setup_end)
    fd = os.pidfd_open(reader.pid)
    require(type(fd) is int and fd >= 0, "invalid pidfd")
    try:
        require(fd < 2**31 and reader.poll() is None, "lost lease reader")
        name = s(lease.encode("ascii"))
        # sd_bus_message_appendv consumes unsigned array counts, uint32_t b/h and uint64_t t.
        with _manager(setup_end) as (call, remaining):
            call(b"StartTransientUnit", b"ssa(sv)a(sa(sv))",
                 s(root.name.encode("ascii")), s(b"fail"), u(4),
                 s(b"BindsTo"), s(b"as"), u(1), name,
                 s(b"After"), s(b"as"), u(1), name,
                 s(b"MemoryAccounting"), s(b"b"), u(1),
                 s(b"TasksMax"), s(b"t"), t(tasks),
                 u(1), name, u(6),
                 s(b"PIDFDs"), s(b"ah"), u(1), u(fd),
                 s(b"Slice"), s(b"s"), s(b"app.slice"),
                 s(b"RuntimeMaxUSec"), s(b"t"), t(runtime),
                 s(b"TasksMax"), s(b"t"), t(1),
                 s(b"TimeoutStopUSec"), s(b"t"), t(250000),
                 s(b"CollectMode"), s(b"s"), s(b"inactive-or-failed"))
            remaining()
    finally:
        os.close(fd)

    # A queued start job alone cannot establish membership or readiness.
    while not root.exists():
        require(reader.poll() is None, "lost lease")
        time.sleep(min(0.005, _startup_left(setup_end)))
    scope = root.parent / lease
    state, parent = _show(lease, root.name, min(CONTROL_SECONDS, _startup_left(setup_end)))
    require(state.get("Id") == lease and state.get("LoadState") == "loaded"
            and state.get("Transient") == "yes" and state.get("CollectMode") == "inactive-or-failed"
            and state.get("ActiveState") == "active" and state.get("SubState") == "running"
            and state.get("Slice") == "app.slice" and state.get("TasksMax") == "1"
            and state.get("ControlGroup") == "/" + scope.relative_to(CGROUP_ROOT).as_posix()
            and (scope / "cgroup.procs").read_text().strip() == str(reader.pid)
            and reader.poll() is None, "missing scope lease")
    _startup_left(setup_end)
    return parent


def close_lease(reader, process, root, lease, unit):
    end = time.monotonic() + CLEANUP_SECONDS
    reader.stdin.close()  # systemd stops the bound service and slice, including descendants
    failed = False
    for child in (reader, process):
        if child is not None:
            try:
                child.wait(timeout=CONTROL_SECONDS)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait(timeout=CONTROL_SECONDS)
                failed = True
    while root.exists() or (root.parent / lease).exists():
        require(time.monotonic() < end, "cleanup deadline")
        time.sleep(0.01)
    result = subprocess.run(["systemctl", "--user", "list-units", "--all", "--plain",
                             "--no-legend", "--no-pager", unit, root.name, lease],
                            capture_output=True, timeout=CONTROL_SECONDS)
    require(not result.returncode and not result.stdout.strip() and not result.stderr
            and time.monotonic() <= end, "transient cleanup unconfirmed")
    require(reader.returncode == 0 and not failed, f"lease failed: {reader.returncode}")


def run_unit(executable, arguments, stdin, stdout, stderr, memory_bytes, deadline_ms, tasks_max, ready,
             same_directory=False):
    token = uuid.uuid4().hex
    unit = "anvl-log-" + token + ".service"
    lease = "anvl-lease" + token + ".scope"
    uid = os.getuid()
    root = CGROUP_ROOT / f"user.slice/user-{uid}.slice/user@{uid}.service/app.slice/app-anvl{token}.slice"
    group = root / unit
    started = time.monotonic()
    setup_end = started + SETUP_SECONDS
    end = setup_end + deadline_ms / 1000
    require(not root.exists() and not (root.parent / lease).exists(), "reused cgroup")
    policy = ["Type=exec", "RemainAfterExit=no", "Restart=no", "MemoryAccounting=yes",
              f"MemoryMax={memory_bytes}", "MemorySwapMax=0", f"TasksMax={tasks_max}",
              f"RuntimeMaxSec={deadline_ms}ms", "RuntimeRandomizedExtraSec=0",
              "TimeoutStartSec=2s", "TimeoutStopSec=250ms", "KillMode=control-group",
              "KillSignal=SIGTERM", "FinalKillSignal=SIGKILL", "SendSIGKILL=yes",
              "OOMPolicy=kill", "NoNewPrivileges=yes", "BindsTo=" + lease, "After=" + lease]
    command = ["systemd-run", "--user", "--no-ask-password", "--quiet", "--pipe", "--wait",
               "--collect", "--slice=" + root.name, "--expand-environment=no", "--unit=" + unit]
    if same_directory:
        command.append("--same-dir")
    for property_value in policy:
        command += ["--property=" + property_value]
    command += ["--", sys.executable, "-I", "-S", str(Path(__file__).resolve()), "--guard", unit,
                str(memory_bytes), str(tasks_max), str(ready), str(setup_end), executable, *arguments]
    process = fd = marker = None
    reader = open_lease()
    try:
        parent = start_parent(reader, root, lease, tasks_max, setup_end, deadline_ms)
        fd = os.open(root, os.O_DIRECTORY | os.O_RDONLY | os.O_NOFOLLOW)
        generation, _ = verify_parent(root, fd, lease, None, tasks_max, "new", parent)
        _startup_left(setup_end)
        require(reader.poll() is None, "lost lease")
        env = {k: os.environ[k] for k in ("PATH", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS",
                                           "HOME", "LANG", "LC_ALL", "LC_CTYPE") if k in os.environ}
        process = subprocess.Popen(command, stdin=stdin, stdout=stdout, stderr=stderr, close_fds=True,
                                   env=dict(env, SYSTEMD_LOG_TARGET="null"))
        while not ready.exists():
            require(process.poll() is None, "guard exited before admission")
            time.sleep(min(0.005, _startup_left(setup_end)))
        marker = guard_group(ready, unit, group)
        with pin_service(unit, ready, setup_end) as acknowledge:
            live, parent = _show(unit, root.name)
            verify_unit(live, unit, lease)
            require(marker == group and live.get("Slice") == root.name
                    and live.get("ControlGroup") == "/" + group.relative_to(CGROUP_ROOT).as_posix()
                    and live.get("CollectMode") == "inactive-or-failed"
                    and live.get("ActiveState") == "active" and live.get("SubState") == "running"
                    and status_number(live.get("MainPID"), 2**31 - 1) > 0
                    and live["MainPID"] == live.get("ExecMainPID") == (group / "cgroup.procs").read_text().strip(),
                    "guard identity unavailable")
            verify_parent(root, fd, lease, generation, tasks_max, "live", parent)
            require(reader.poll() is None, "lost lease")
            acknowledge()
            state, parent, client = wait_terminal(process, unit, root.name, end)
            outcome = terminal_outcome(state, unit, lease, live, client)
            _, peak = verify_parent(root, fd, lease, generation, tasks_max, "final", parent)
            require(not group.exists() and reader.poll() is None and time.monotonic() <= end,
                    "incomplete terminal observation")
    except BaseException as error:
        # Cleanup never supplies missing worker evidence.
        try:
            close_lease(reader, process, root, lease, unit)
        except Exception as cleanup:
            raise RuntimeError(f"supervision failed: {error}; cleanup failed: {cleanup}") from cleanup
        if not isinstance(error, Exception):
            raise
        raise RuntimeError(f"supervision failed: {error}; group_empty={marker == group}") from error
    else:
        close_lease(reader, process, root, lease, unit)
    finally:
        if fd is not None:
            os.close(fd)
    return dict(unit=unit, cgroup_path=str(group), **outcome, peak_memory_bytes=peak,
                peak_source="cgroup.memory.peak_parent", reaped=True,
                elapsed_ms=round((time.monotonic() - started) * 1000))


def exec_contained(unit, memory_bytes, tasks_max, ready, setup_end, executable, arguments):
    # Trusted startup, not an ANVL API. The application has not opened/read input.
    # No sandbox claim: the native worker still has the caller's OS user authority.
    try:
        with open("/proc/self/cgroup") as stream:
            lines = stream.read().splitlines()
        if len(lines) != 1 or not lines[0].startswith("0::"):
            raise RuntimeError("not unified cgroup")
        group = group_path(lines[0][3:], unit)
        expected = {"memory.max": str(memory_bytes), "memory.swap.max": "0",
                    "pids.max": str(tasks_max), "memory.oom.group": "1"}
        for name, value in expected.items():
            with open(os.path.join(group, name)) as stream:
                if stream.read().strip() != value:
                    raise RuntimeError("enforcement unavailable")
        # Publish the validated identity atomically, never a partial path.
        pending = os.path.join(os.path.dirname(ready), "guard.pending")
        with open(pending, "xb") as stream:
            stream.write(lines[0][3:].encode("ascii"))
        os.link(pending, ready)
        wait_for_pin(unit, ready, setup_end)
    except (OSError, ValueError, RuntimeError):
        os.write(2, b"containment admission failed\n")
        raise SystemExit(125)
    os.execve(executable, [executable, *arguments], {})


if __name__ == "__main__":
    if len(sys.argv) < 8 or sys.argv[1] != "--guard":
        raise SystemExit(125)
    exec_contained(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5],
                   float(sys.argv[6]), sys.argv[7], sys.argv[8:])
