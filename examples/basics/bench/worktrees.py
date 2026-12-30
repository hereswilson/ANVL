"""Build and check generated programs in disposable, independent Git worktrees."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack, contextmanager, nullcontext
from dataclasses import dataclass
import os
from pathlib import Path
import platform
import runpy
import shutil
import subprocess
import tempfile
from threading import Barrier, Event, Thread
from time import perf_counter_ns as clock
import tomllib

HERE = Path(__file__).resolve().parent
bench = runpy.run_path(str(HERE / "bench.py"))
session = runpy.run_path(str(HERE / "session.py"))
digest, emit = session["digest"], session["emit"]
EXE = ".exe" if os.name == "nt" else ""
COUNT = 4
WIDTHS = (1, 2, 4, 8, 16)


def fixture(lang, n, edit):
    source = bench["generate"](lang, n, edit).encode()
    value = bench["function_value"]
    answer = sum(value(i, 37 if edit == i else 31) for i in range(n))
    return source, answer


def inputs(lang, n, width):
    if width is not None and width not in WIDTHS:
        raise ValueError("unsupported scale")
    edits = (5, 1, 2, 3, 4) if width is None else range(1, width + 1)
    if n <= max(edits):
        raise ValueError("need more helpers than distinct edits")
    cases = [fixture(lang, n, i) for i in (None, *edits)]
    if len({answer for _, answer in cases}) != len(cases):
        raise ValueError("duplicate expected answers")
    return cases


def check_output(out, answer):
    if out != f"{answer}\n".encode():
        raise ValueError(f"expected {answer}, received {out[:100]!r}")


def command(args, cwd, env):
    result = subprocess.run(args, cwd=cwd, env=env, stdin=subprocess.DEVNULL,
                            capture_output=True, timeout=120)
    if result.returncode:
        raise RuntimeError(f"{args} in {cwd.name}: exit {result.returncode}: {result.stderr[-1500:]!r}")
    return result


def checkouts(root, count=COUNT):
    # No inherited Git overrides, template hooks, global config or existing repository.
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith("GIT_")}
    env.update(GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull)
    repo = root / "repo"
    repo.mkdir(parents=True)
    command(["git", "init", "--template=", "-q"], repo, env)
    trees = []
    for i in range(count):
        path = root / f"worker{i}"
        command(["git", "worktree", "add", "--orphan", "-b", path.name, str(path)], repo, env)
        trees.append(path)
    return trees


@dataclass
class Worker:
    source: Path
    output: Path
    build: object
    launch: object

    def measure(self, case):
        src, answer = case
        started = clock()
        info = self.build()  # Failure is terminal even when an earlier image still exists.
        built = clock()
        result = self.launch(src, answer)
        if result["answer"] != answer:
            raise ValueError("wrong worker result")
        done = clock()
        return dict(worker=self.source.parent.name, output=str(self.output), source_sha=digest(src),
                    build_ns=built-started, run_ns=done-built, checked_ns=done-started,
                    output_bytes=result.get("package_bytes"), **info, **result)


def metrics(elapsed, samples):
    if not samples or elapsed <= 0:
        raise ValueError("no measured batch")
    return dict(verified_per_minute=len(samples) * 60_000_000_000 / elapsed,
                worst_worker_ns=max(s["checked_ns"] for s in samples))


class Resources:
    def __init__(self):
        self.last = {}
        self.cpu = self.peak = self.samples = self.missed = 0

    def observe(self, snapshot, baseline=False):
        if snapshot and not baseline:
            self.samples += 1
            self.peak = max(self.peak, sum(rss for _, rss in snapshot.values()))
            for key, (cpu, _) in snapshot.items():
                self.cpu += max(0, cpu - self.last.get(key, 0))
        self.last.update({key: cpu for key, (cpu, _) in snapshot.items()})

    def report(self):
        if not self.samples:
            return dict(status="unavailable")
        return dict(status="sampled", samples=self.samples, missed_reads=self.missed,
                    peak_sum_rss_bytes=self.peak, cpu_seconds=self.cpu)

    @contextmanager
    def sample(self):
        try:
            import psutil
        except ImportError:
            yield
            return
        runner = psutil.Process()
        stop = Event()

        def read():
            snapshot = {}
            for child in runner.children(recursive=True):
                try:
                    times = child.cpu_times()
                    snapshot[child.pid, child.create_time()] = (
                        times.user + times.system, child.memory_info().rss)
                except (psutil.Error, OSError):
                    self.missed += 1
            return snapshot

        def poll():
            while not stop.wait(0.02):
                try:
                    self.observe(read())
                except (psutil.Error, OSError):
                    self.missed += 1

        try:
            self.observe(read(), baseline=True)
        except (psutil.Error, OSError):
            self.missed += 1
        if self.missed:  # Missing baseline could charge a resident's earlier CPU.
            yield
            return
        thread = Thread(target=poll)
        thread.start()
        try:
            yield
        finally:
            stop.set()
            thread.join()


def batch(workers, cases, resources=False):
    if len({w.output.resolve() for w in workers}) != len(workers):
        raise ValueError("aliased worker outputs")
    for worker, (src, _) in zip(workers, cases, strict=True):
        path = worker.source
        if not path.exists() or path.read_bytes() != src:  # don't touch a no-op
            path.write_bytes(src)
        assert path.read_bytes() == src
    gate = Barrier(len(workers) + 1, timeout=30)

    def run(worker, case):
        gate.wait()
        return worker.measure(case)

    with ThreadPoolExecutor(max_workers=len(workers)) as pool:
        jobs = [pool.submit(run, w, case) for w, case in zip(workers, cases)]
        meter = Resources() if resources else None
        with meter.sample() if meter else nullcontext():
            start = clock()
            gate.wait()
            samples = [job.result() for job in jobs]
            elapsed = clock() - start
    return dict(wall_ns=elapsed, samples=samples, **metrics(elapsed, samples),
                resources=meter.report() if meter else None)


def anvl_worker(tree, exe, cli, stack):
    src = tree / "main.anvl"
    output = tree / ("app" + EXE)
    args = [str(exe), "build", src.name, "--native", "--native-opt", "none", "-o", output.name]
    spawn, request = stack.enter_context(session["resident"](args, False, tree))
    emit(event="session", worktree=str(tree), spawn_ns=spawn)

    def build():
        assert not os.path.lexists(output)
        ns, row = request(b"run\n")
        if row["mode"] != "build" or row["status"] != "pass" or row["error"] is not None:
            raise RuntimeError(row)
        return dict(request_ns=ns, response=row)

    def launch(source, answer):
        return session["run_parent"](output, cli, source, answer)

    return Worker(src, output, build, launch)


def rust_output(tree):
    return tree / "target" / "debug" / ("trial" + EXE)


MANIFEST = """[workspace]
[package]
name = "trial"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "trial"
path = "main.rs"

[profile.dev]
overflow-checks = true
"""
LOCK = """version = 4

[[package]]
name = "trial"
version = "0.1.0"
"""


def rust_env(tree, forge):
    pin = tomllib.loads((HERE.parents[2] / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
    env = {k: v for k, v in os.environ.items()
           if not k.upper().startswith(("GIT_", "CARGO", "FORGE_", "RUSTC", "RUSTFLAGS"))}
    env.update(RUSTUP_TOOLCHAIN=pin, RUSTUP_AUTO_INSTALL="0", CARGO_HOME=str(tree / ".cargo-home"),
               CARGO_TARGET_DIR=str(tree / "target"), CARGO_NET_OFFLINE="true", CARGO_BUILD_JOBS="1")
    if forge:
        home = tree.parent / "forge"
        backend = os.environ.get("FORGE_BACKEND") or forge.parent.parent / "backend"
        env.update(FORGE_HOME=str(home), FORGE_STORE=str(home / "store"),
                   FORGE_BACKEND=str(Path(backend).resolve(strict=True)),
                   FORGE_OFFLINE="1", FORGE_NO_LLVM_FALLBACK="1")
    return env


def rust_worker(tree, exe, forge):
    (tree / "Cargo.toml").write_text(MANIFEST)
    (tree / "Cargo.lock").write_text(LOCK)
    output = rust_output(tree)
    env = rust_env(tree, forge)
    args = [str(exe), "build", "--locked", "--offline", "-j1"]
    if forge:
        args.insert(1, "+" + env["RUSTUP_TOOLCHAIN"])
        args.append("--no-llvm-fallback")

    def build():
        result = command(args, tree, env)
        if forge and b"forge: warning:" in result.stderr:
            raise RuntimeError(result.stderr[-1500:])
        return {}

    def launch(source, answer):
        result = command([str(output)], tree, env)
        if result.stderr:
            raise RuntimeError(result.stderr[:300])
        check_output(result.stdout, answer)
        return dict(answer=answer, package_bytes=output.stat().st_size)

    return Worker(tree / "main.rs", output, build, launch)


def trial(root, options, exe, cases, index):
    original = cases[0]
    cli = exe.read_bytes() if options.tool == "anvl" else None

    def measure(step, workers, inputs):
        result = batch(workers, inputs, options.resources)
        emit(event="batch", repeat=index, step=step, workers=len(workers), **result)

    for phase in (("scale",) if options.scale else ("seeded", "cold")):
        with ExitStack() as stack:
            trees = checkouts(root / phase, options.scale or COUNT)
            for tree in trees:
                (tree / ("main.anvl" if cli else "main.rs")).write_bytes(original[0])
            if cli:
                workers = [anvl_worker(tree, exe, cli, stack) for tree in trees]
            else:
                workers = [rust_worker(tree, exe, options.forge) for tree in trees]
                if phase != "cold":
                    env = rust_env(trees[0], options.forge)
                    pin = ["+" + env["RUSTUP_TOOLCHAIN"]] if options.forge else []
                    version = command([str(exe), *pin, "--version"], trees[0], env).stdout.decode()
                    if options.forge and not (version.startswith("forge ") and "\ncargo " in version):
                        raise ValueError("expected 0xtlt/forge with Cargo")
                    emit(event="version", tool=version.strip(),
                         rustc=command(["rustc", "-Vv"], trees[0], env).stdout.decode().strip())
            if phase == "scale":
                measure("scale-cold", workers, [original] * options.scale)
                measure("scale-edit", workers, cases[1:])
                return
            if phase == "cold":
                measure("parallel-cold", workers, [original] * COUNT)
                continue
            measure("seed", workers[:1], [original])
            measure("second-checkout", workers[1:2], [original])
            measure("same", workers[1:2], [original])
            measure("first-edit", workers[1:2], cases[1:2])
            # Restore worker 1 and warm the other two before four single-body edits.
            for worker in workers[1:]:
                measure("prime", [worker], [original])
            measure("parallel-edit", workers, cases[2:])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tool", required=True, choices=["cargo", "forge", "anvl"])
    parser.add_argument("--anvl", type=Path)
    parser.add_argument("--forge", type=Path)
    parser.add_argument("--functions", type=int, default=1000)
    parser.add_argument("--repeat", type=int, default=3)
    parser.add_argument("--scale", type=int, choices=WIDTHS)
    parser.add_argument("--resources", action="store_true")
    parser.add_argument("--smoke", action="store_true")
    opt = parser.parse_args()
    if not __debug__:
        parser.error("enable Python assertions")
    for name in ("anvl", "forge"):
        if (opt.tool == name) != bool(getattr(opt, name)):
            parser.error(f"--{name} PATH required only for --tool {name}")
    if opt.forge:
        opt.forge = opt.forge.absolute()
    exe = opt.anvl or opt.forge or shutil.which("cargo")
    if not exe or not Path(exe).is_file():
        parser.error(f"no executable for {opt.tool}")
    exe = Path(exe).absolute()  # keep rustup proxy name
    n, repeats = (32, 1) if opt.smoke else (opt.functions, opt.repeat)
    if opt.functions < 1 or opt.repeat < 1:
        parser.error("helper and repeat counts must be positive")
    lang = "anvl" if opt.anvl else "rs"
    try:
        cases = inputs(lang, n, opt.scale)
    except ValueError as error:
        parser.error(str(error))
    pin = digest(exe.read_bytes())
    emit(event="environment", platform=platform.platform(), tool=opt.tool, exe=str(exe),
         sha256=pin, functions=n, repeat=repeats, workers=opt.scale or COUNT, scale=opt.scale,
         sampling="descendants ~20ms; short processes may be missed, shared RSS counted twice"
                  if opt.resources else None,
         policy="fresh targets per worker; fresh groups per phase and round; setup excluded",
         mode="native dev session per worker" if opt.anvl else "dev checked offline -j1",
         shared="temporary Forge store per group" if opt.forge else "no shared build store")
    for index in range(1, repeats + 1):
        with tempfile.TemporaryDirectory(prefix="worktrees-") as tmp:
            trial(Path(tmp).resolve(), opt, exe, cases, index)
    assert digest(exe.read_bytes()) == pin
    emit(event="complete", repeats=repeats)


if __name__ == "__main__":
    main()
