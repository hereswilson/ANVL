"""Compare one-shot and resident decisions or direct native runs and packaged builds. Run from the repository root.

python -I -B examples/basics/bench/session.py --anvl /absolute/path/to/anvl [--smoke] [--build]
python -I -B examples/basics/bench/session.py --anvl /absolute/path/to/anvl --direct
"""
import argparse
from contextlib import contextmanager, ExitStack
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import runpy
import subprocess
import sys
import tempfile
import threading
import time

ROOT = Path.cwd()
BENCH = ROOT / "examples/basics/bench/bench.py"
ARMS = ("process", "fresh", "run", "verify")
CALLER = "caller_test.anvl"
PAGES = "pages_test.anvl"
EXTRA = "extra_test.anvl"
GOOD = b"module main;\nfn helper() -> u8 { 42_u8 }\nfn main() -> bool { helper() == 42_u8 }\n"
ALTERNATE = GOOD.replace(b"42_u8", b"43_u8")
BROKEN = GOOD.replace(b"42_u8", b"43_u8", 1)
BAD = GOOD.replace(b"42_u8", b"false", 1)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def emit(**fields):
    print(json.dumps(fields, sort_keys=True, allow_nan=False), flush=True)


def unique(pairs):
    result = dict(pairs)
    assert len(result) == len(pairs), "duplicate response field"
    return result


def reply(data):
    assert data.endswith(b"\n") and data.count(b"\n") == 1, data[:300]
    result = json.loads(data, object_pairs_hook=unique)
    assert isinstance(result, dict)
    return result


@contextmanager
def watchdog(children):
    # Keep both communicate and readline blocking. Only kill these CLI children.
    expired = threading.Event()

    def stop():
        expired.set()
        for child in children:
            if child.poll() is None:
                child.kill()

    alarm = threading.Timer(60, stop)
    alarm.start()
    try:
        yield
    finally:
        alarm.cancel()
        alarm.join()
        if expired.is_set():
            raise TimeoutError("CLI deadline exceeded")


@contextmanager
def resident(args, verify, cwd):
    with tempfile.TemporaryFile(dir=cwd) as errors:
        cmd = [*args, "--session"] + (["--verify-reuse"] if verify else [])
        start = time.perf_counter_ns()
        child = subprocess.Popen(cmd, cwd=cwd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=errors)
        spawn = time.perf_counter_ns() - start
        failed = False

        def request(command):
            nonlocal failed
            with watchdog([child]):
                start = time.perf_counter_ns()
                child.stdin.write(command)
                child.stdin.flush()
                data = child.stdout.readline(1 << 20)
                elapsed = time.perf_counter_ns() - start
            result = reply(data)
            failed |= result["status"] != "pass"
            return elapsed, result

        try:
            yield spawn, request
            with watchdog([child]):
                child.stdin.close()
                extra = child.stdout.read()
                rc = child.wait()
            errors.seek(0)
            stderr = errors.read()
            assert not extra and rc == int(failed), (rc, extra[:300], stderr[:300])
            assert stderr.splitlines() == ([b"anvl: session failed or incomplete"] if failed else []), stderr
            emit(event="eof", command=cmd[1:], exit=rc, stderr=stderr.decode())
        finally:
            if child.poll() is None:
                child.kill()
            child.wait()
            child.stdin.close()
            child.stdout.close()


def capture(command, cwd, *, env=None):
    with watchdog(children := []):
        start = time.perf_counter_ns()
        with subprocess.Popen(command, cwd=cwd, env=env, stdin=subprocess.DEVNULL,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
            children.append(child)
            out, err = child.communicate()
        elapsed = time.perf_counter_ns() - start
    return elapsed, child.returncode, out, err


def oneshot(args, cwd, status):
    test = args[1] == "test"
    elapsed, rc, out, err = capture([*args, "--json"] if test else args, cwd)
    assert rc == int(status != "pass"), (args, rc, out[:300], err[:300])
    if test:
        assert err.splitlines() == ([] if status == "pass" else [b"anvl: test failed or incomplete"]), err
        return elapsed, reply(out)
    assert out.splitlines() == ([b"checked: main"] if status == "pass" else []), out
    error = err.decode().rstrip("\r\n").removeprefix("anvl: ") or None
    assert (error is None) == (status == "pass"), err
    return elapsed, dict(mode="check", status=status, error=error)


def counts(row, *keys):
    for key in keys:
        assert type(row[key]) is int and row[key] >= 0, (key, row)


def validate(row, arm, mode, status, files, step, functions):
    assert (row["mode"], row["status"]) == (mode, status), row
    forced = arm == "fresh" or step in ("cold", "bypass", "repair")
    verify = arm == "verify"
    if mode in ("check", "build"):
        if status == "pass":
            assert row["error"] is None
        elif step == "collision":
            assert "output already exists" in row["error"], row
        else:
            assert re.search(r":\d+:\d+: T3001: ", row["error"]), row
        if arm != "process":
            stages = [("", "checked"), ("ssa_", "ssa_verified")]
            if mode == "build":
                assert row["frontend_reused"] is (step in ("same", "collision")), row
                stages.append(("codegen_", "codegen_compiled"))
            assert type(row["unchanged"]) is bool
            assert row["unchanged"] == (mode == "check" and step == "warm" and not forced), row
            for prefix, misses in stages:
                counts(row, misses, prefix+"reused", prefix+"compared")
                hits = row[prefix+"reused"]
                assert row[prefix+"compared"] == (hits if verify else 0), row
                if forced:
                    assert hits == 0, row
                if mode == "build" and prefix != "codegen_":
                    if row["frontend_reused"]:
                        # A whole front-end hit does no per-function work unless compared.
                        assert row[misses] == 0 and hits == (functions if verify else 0), row
                        if not verify:
                            continue
                    elif step in ("edit", "line", "type"):
                        # One edited helper. Its caller's SSA changes only on the value edit.
                        if not prefix:
                            assert (row[misses], hits) == (1, functions - 1), row
                        elif step == "type":
                            assert row[misses] == hits == 0, row
                        else:
                            assert row[misses] == (2 if step == "edit" else 0), row
                if prefix == "codegen_":
                    if step == "type":
                        assert row[misses] == hits == 0, row
                    elif step in ("same", "collision"):
                        assert row[misses] == 0 and hits == functions, row
                    elif step == "line":
                        assert row[misses] > 0, row
                if status == "pass":
                    # An exact shortcut has no per-function work to count.
                    if row["unchanged"] and not verify:
                        assert row[misses] == hits == 0, row
                    else:
                        assert row[misses] + hits == functions, row
                        if row["unchanged"]:
                            assert hits == functions, row
                        if step == "edit":
                            assert row[misses] > 0, row
                            if (functions == 1001 or mode == "build") and not forced:
                                assert hits > 0, row
        return row["error"]

    totals = ("planned", "passed", "failed", "incomplete_files")
    counts(row, *totals)
    assert [row[k] for k in totals] == [len(files), *[list(files.values()).count(s)
                                                     for s in ("pass", "fail", "incomplete")]], row
    rows = row["results"]
    assert [r["file"] for r in rows] == sorted(files), rows
    hits = 0
    for r in rows:
        expected = files[r["file"]]
        assert r["status"] == expected, r
        counts(r, "passed", "failed")
        assert (r["passed"], r["failed"]) == (int(expected == "pass"), int(expected == "fail"))
        if expected == "fail":
            assert r["witness"]["kind"] == "false", r
        if expected == "incomplete":
            assert re.search(r":\d+:\d+: T3001: ", r["error"]), r
        if arm != "process":
            assert type(r["reused"]) is bool
            if forced or expected != "pass":
                assert not r["reused"], r
            if not forced and step in ("edit", "before-break", "broken"):
                assert r["reused"] == (r["file"] == PAGES), r
            hits += r["reused"]
    if arm != "process":
        counts(row, "executed", "reused", "compared")
        assert row["reused"] == hits and row["compared"] == (hits if verify else 0), row
        assert row["executed"] == row["passed"] + row["failed"] - hits + row["compared"], row
        if step == "warm" and not forced:
            assert hits == len(files), row
    return json.dumps([{k: v for k, v in r.items() if k != "reused"} for r in rows], sort_keys=True)


def telemetry_bad(original):
    assert original.count(b"0_u8") == 1
    return original.replace(b"0_u8", b"true")


def block(exe, cwd, name, number, reps, original, edit):
    test = name == "tests"
    mode = "test" if test else "check"
    path = cwd/name if test else cwd/(name+".anvl")
    if test:
        path.mkdir(exist_ok=True)
        (path/PAGES).write_bytes((ROOT/"examples/testing"/PAGES).read_bytes())
    source = path/CALLER if test else path
    source.write_bytes(original)
    args = [str(exe), mode, path.name]
    order = ARMS if number == 1 else ARMS[::-1]
    functions = original.count(b"fn ")
    files = {PAGES: "pass", CALLER: "pass"} if test else {}

    def change(data):
        before = source.stat()
        source.write_bytes(data)
        os.utime(source, ns=(before.st_atime_ns, before.st_mtime_ns))
        assert source.stat().st_mtime_ns == before.st_mtime_ns and source.read_bytes() == data

    with ExitStack() as stack:
        sessions = {}

        def decide(step, index=0, status="pass"):
            results = {}
            for arm in order:
                spawn = None
                if arm == "process":
                    elapsed, row = oneshot(args, cwd, status)
                else:
                    if arm not in sessions:
                        spawn, sessions[arm] = stack.enter_context(resident(args, arm == "verify", cwd))
                    elapsed, row = sessions[arm](b"fresh\n" if arm == "fresh" or step == "bypass" else b"run\n")
                emit(event="decision", workload=name, block=number, repeat=index, step=step, arm=arm,
                     source_sha=digest(source.read_bytes()), spawn_ns=spawn, ns=elapsed, response=row)
                results[arm] = validate(row, arm, mode, status, files, step, functions)
            assert all(x == results["process"] for x in results.values()), results

        decide("cold")
        for i in range(1, reps+1):
            decide("warm", i)
            change(edit if i % 2 else original)
            decide("edit", i)
        if name == "generated":
            return
        if test:
            assert len(GOOD) == len(ALTERNATE) == len(BROKEN) == len(BAD)
            change(GOOD)
            decide("before-break")
            change(BROKEN)
            files[CALLER] = "fail"
            decide("broken", status="fail")
            files[CALLER] = "incomplete"
        change(BAD if test else telemetry_bad(original))
        decide("type", status="incomplete")
        change(original)
        if test:
            files[CALLER] = "pass"
        decide("repair")
        if test:
            extra = path/EXTRA
            extra.write_bytes(BROKEN)
            files[EXTRA] = "fail"
            decide("added", status="fail")
            extra.rename(cwd/f"removed-{number}.anvl")
            del files[EXTRA]
            decide("removed")
            decide("bypass")


def run_parent(output, cli, source, answer, *, env=None):
    # Only move a newly produced development package. Its parent authenticates the payload at launch.
    info = output.lstat()
    assert output.is_file() and output.resolve() == output and info.st_nlink == 1
    assert len(cli) + len(source) < info.st_size <= 256 << 20
    image = output.read_bytes()
    slot = image.index(b"ANVL.package.v3!\x01", 0, len(cli)) + 16
    assert cli[slot:slot+37] == bytes(37)
    assert image[:slot] == cli[:slot] and image[slot+37:len(cli)] == cli[slot+37:]
    assert image[len(cli):len(cli)+len(source)] == source
    with tempfile.TemporaryDirectory(dir=output.parent) as owned:
        app = Path(owned)/output.name
        assert not os.path.lexists(app)
        output.rename(app)
        elapsed, rc, out, err = capture([str(app)], output.parent, env=env)
        assert (rc, out, err) == (0, f"{answer}\n".encode(), b""), (rc, out[:300], err[:300])
    return dict(launch_ns=elapsed, package_bytes=len(image), package_sha=digest(image), answer=answer)


def build_inputs(bench, n):
    original, edited = [bench["generate"]("anvl", n, i).encode() for i in (None, n//2)]
    value = bench["function_value"]
    before = sum(value(i, 31) for i in range(n))
    after = before - value(n//2, 31) + value(n//2, 37)
    assert before != after and (n != 1000 or (before, after) == (496563360, 496201327))
    broken = edited.replace(b"acc * 37_u64 +", b"acc * false  +")
    assert broken != edited and len(original) == len(edited) == len(broken)
    return original, edited, broken, before, after


def direct(exe):
    env = dict(os.environ, CI="1")
    env.pop("ANVL_PROFILE_COMPILE", None)
    paths = (exe, Path(__file__), BENCH, ROOT/"examples/quickstart.anvl")
    cli, driver, generator, quick = (path.read_bytes() for path in paths)
    pins = tuple(map(digest, (cli, driver, generator, quick)))
    original, edit, bad, before, after = build_inputs(runpy.run_path(str(BENCH)), 1000)
    flags = ["--native", "--native-opt", "none"]
    emit(event="environment", mode="direct", cli=str(exe), cli_sha=pins[0], driver_sha=pins[1],
         benchmark_sha=pins[2], quickstart_sha=pins[3], functions=1000, python=sys.version,
         platform=platform.platform(), cpus=os.cpu_count(), CI="1", flags=flags,
         direct="one CLI invocation with supervised execution and no delivered executable",
         package="build plus fresh supervised parent launch including embedded source recheck")
    # A = direct first, B = package first. ABBA for the four edits, AB for quickstart.
    pairs = [("type", bad, None, "A"), ("generated", original, before, "A"), ("generated", edit, after, "B"),
             ("quickstart", quick, 42, "A"), ("quickstart", quick, 42, "B"),
             ("generated", original, before, "B"), ("generated", edit, after, "A")]
    with tempfile.TemporaryDirectory(prefix="anvl-direct-") as tmp:
        cwd = Path(tmp).resolve()
        source = cwd/"main.anvl"
        for i, (name, data, answer, order) in enumerate(pairs):
            source.write_bytes(data)
            output = cwd/(f"out-{i}" + (".exe" if os.name == "nt" else ""))
            for position, arm in enumerate(("run", "build")[::1 if order == "A" else -1]):
                assert not os.path.lexists(output) and source.read_bytes() == data
                command = [str(exe), arm, source.name, *flags]
                if arm == "build":
                    command.extend(["-o", output.name])
                row = dict(event="sample", id=f"{i}-{arm}", pair=i, position=position, arm=arm,
                           workload=name, source_sha=digest(data), expected=answer, status="failed",
                           direct_ns=None, build_ns=None, launch_ns=None, total_ns=None)
                try:
                    ns, rc, out, err = capture(command, cwd, env=env)
                    row.update(exit=rc, stdout_sha=digest(out), stderr_sha=digest(err))
                    row["direct_ns" if arm == "run" else "build_ns"] = ns
                    if answer is None:
                        assert rc == 1 and not out and not os.path.lexists(output)
                        assert err.splitlines() == [
                            b"anvl: source admission failed: main.anvl:5007:22: T3001: Actual type does not equal expected type."
                        ], err[:500]
                        row["diagnostic"] = err.decode().strip()
                    else:
                        assert rc == 0 and not err, (rc, err[:500])
                        if arm == "run":
                            assert out == f"{answer}\n".encode() and not os.path.lexists(output), out[:500]
                            row.update(answer=answer, total_ns=ns)
                        else:
                            assert not out, out[:500]
                            row.update(run_parent(output, cli, data, answer, env=env))
                            row["total_ns"] = ns + row["launch_ns"]
                    row["status"] = "passed"
                finally:
                    emit(**row)
    assert tuple(digest(path.read_bytes()) for path in paths) == pins, "comparison inputs changed"
    emit(event="complete", pairs=len(pairs), measured_pairs=6, rejection_pairs=1)


def builds(exe, bench, smoke):
    cli = exe.read_bytes()
    n, repeats = (33, 1) if smoke else (1000, 3)
    original, edited, broken, before, after = build_inputs(bench, n)
    emit(event="environment", mode="build", exe=str(exe), sha256=digest(cli), functions=n, repeats=repeats,
         python=sys.version, platform=platform.platform(), cpus=os.cpu_count(),
         driver_sha=digest(Path(__file__).read_bytes()), benchmark_sha=digest(BENCH.read_bytes()))
    for number in (1, 2):
        with tempfile.TemporaryDirectory(prefix="anvl-build-") as tmp, ExitStack() as stack:
            cwd = Path(tmp).resolve()
            path = cwd/"main.anvl"
            output = cwd/("app.exe" if os.name == "nt" else "app")
            args = [str(exe), "build", path.name, "--native", "--native-opt", "none", "-o", output.name]
            order = ("process", "run") if number == 1 else ("run", "process")
            sessions = {}
            one_shot = {}
            sentinel = b"occupied\n"

            def decide(step, source, answer, index=0, arms=order):
                path.write_bytes(source)
                assert path.read_bytes() == source
                status = "pass" if answer is not None else "incomplete"
                if step == "collision":
                    with output.open("xb") as f:
                        f.write(sentinel)
                    prior = output.lstat()
                errors = []
                packages = {}
                for arm in arms:
                    assert os.path.lexists(output) == (step == "collision")
                    spawn = None
                    if arm == "process":
                        elapsed, rc, out, err = capture(args, cwd)
                        assert not out and rc == int(answer is None), (rc, out[:300], err[:300])
                        row = dict(mode="build", status=status,
                                   error=err.decode().rstrip("\r\n").removeprefix("anvl: ") or None)
                    else:
                        key = "run" if arm == "fresh" else arm
                        if key not in sessions:
                            spawn, sessions[key] = stack.enter_context(resident(args, key == "verify", cwd))
                        elapsed, row = sessions[key](b"fresh\n" if arm == "fresh" else b"run\n")
                    emit(event="decision", workload="build", block=number, repeat=index, step=step, arm=arm,
                         source_sha=digest(source), spawn_ns=spawn, ns=elapsed, response=row)
                    errors.append(validate(row, arm, "build", status, {}, step, n+1))
                    if answer is not None:
                        result = run_parent(output, cli, source, answer)
                        packages[arm] = result["package_sha"]
                        emit(event="answer", block=number, repeat=index, step=step, arm=arm, build_ns=elapsed,
                             total_ns=elapsed+result["launch_ns"], **result)
                    elif step == "collision":
                        assert os.path.samestat(prior, output.lstat()) and output.read_bytes() == sentinel
                    else:
                        assert not os.path.lexists(output), "failed build left an artifact"
                assert len(set(errors)) == 1, errors
                if answer is not None:
                    if "process" in packages:
                        one_shot[source] = packages["process"]
                    assert set(packages.values()) == {one_shot[source]}, (step, packages)

            decide("cold", original, before)
            for i in range(1, repeats+1):
                decide("edit", edited if i % 2 else original, after if i % 2 else before, i)
            # Measure unchanged builds separately after both sessions have seen the edit.
            decide("cold", original, before, arms=("verify",))
            decide("edit", edited, after, arms=("verify",))
            decide("same", edited, after, arms=(*order, "verify"))
            decide("bypass", edited, after, arms=("fresh",))
            if number == 1:
                # Move the edited arithmetic and subsequent debug lines without moving byte offsets.
                marker = b"\n        acc = (acc * 37_u64"
                assert edited.count(marker) == 1
                shifted = edited.replace(marker, b"\n\n       acc = (acc * 37_u64")
                assert len(shifted) == len(edited)
                decide("line", shifted, after, arms=("process", "verify"))
            decide("type", broken, None)
            decide("repair", edited, after)
            decide("collision", edited, None)
    assert exe.read_bytes() == cli
    emit(event="complete", mode="build", blocks=2, repeats=repeats)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--anvl", type=Path, required=True)
    parser.add_argument("--smoke", action="store_true")
    parser.add_argument("--build", action="store_true", help="only compare development builds and supervised runs")
    parser.add_argument("--direct", action="store_true", help="compare direct native runs with build plus launch")
    args = parser.parse_args()
    if args.direct and (args.build or args.smoke):
        parser.error("--direct cannot be combined with --build or --smoke")
    if not __debug__ or not args.anvl.is_absolute() or not args.anvl.is_file():
        parser.error("supply an absolute CLI path and enable assertions")
    exe = args.anvl.resolve(strict=True)
    if args.direct:
        return direct(exe)
    bench = runpy.run_path(str(BENCH))
    if args.build:
        return builds(exe, bench, args.smoke)
    pin = digest(exe.read_bytes())
    generate = bench["generate"]
    n, reps = 1000, 1 if args.smoke else 3
    generated = [generate("anvl", n, i).encode() for i in (None, n//2)]
    telemetry = (ROOT/"examples/telemetry-validation/validator.anvl").read_bytes()
    assert all(source.count(b"fn ") == 1001 for source in generated)
    assert telemetry.count(b"reading >= low") == 1
    tasks = dict(generated=generated, telemetry=(telemetry, telemetry.replace(b"reading >= low", b"reading >  low")),
                 tests=(GOOD, ALTERNATE))
    emit(event="environment", exe=str(exe), sha256=pin, python=sys.version, platform=platform.platform(),
         cpus=os.cpu_count(), functions=n, repeats=reps, benchmark_sha=digest(BENCH.read_bytes()),
         pages_sha=digest((ROOT/"examples/testing"/PAGES).read_bytes()), driver_sha=digest(Path(__file__).read_bytes()))
    with tempfile.TemporaryDirectory(prefix="anvl-decisions-") as tmp:
        for number in (1, 2):
            for name in list(tasks)[::1 if number == 1 else -1]:
                original, edit = tasks[name]
                assert original != edit and len(original) == len(edit)
                block(exe, Path(tmp), name, number, reps, original, edit)
    assert digest(exe.read_bytes()) == pin
    emit(event="complete", blocks=2, repeats=reps)


if __name__ == "__main__":
    main()
