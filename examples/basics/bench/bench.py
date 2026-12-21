"""ANVL benchmark runner: the same programs in ANVL, C, Rust, Zig, Go and Python.

Two commands:

  python bench.py run      [--size small|medium|full] [--toolchains a,b] [--kernels x,y] [--warmup 0] [--repeat 5]
      Builds each kernel with each toolchain, checks the answer, and reports
      build time, run time (median of --repeat runs), peak memory and binary
      size, plus each toolchain's speed relative to --baseline (rust-release).

  python bench.py compile  [--functions 1000] [--toolchains a,b] [--repeat 1]
      Generates a program of N small functions (about 10 lines each) in each
      language, times a clean build, then edits one function and times the
      rebuild. Checks both answers and reports the median paired rebuild
      plus execution time for toolchains that produce an executable.

Toolchains are defined in bench.json. ANVL commands use {anvl}, found with
--anvl or in this checkout's target/{release,debug}/anvl(.exe).
On Linux x86-64, include anvl-native in --toolchains for executable builds.
Time targets use the fastest successful peer in this invocation. They are
planning numbers only. Verified implementation time requires a separate study.
Results are also written to bench/results/ as JSON so runs can be compared.

Peak memory covers only the launched process, excluding child workers.
Linux uses /proc and Windows needs `pip install psutil`. Unavailable on macOS.
"""
import argparse
import contextlib
import json
import math
import os
import platform
import shutil
import signal
import statistics
import subprocess
import sys
import tempfile
import threading
import time
from datetime import datetime
from pathlib import Path

HERE = Path(__file__).resolve().parent
EXE = ".exe" if os.name == "nt" else ""
EXTENSIONS = {"anvl": ".anvl", "rs": ".rs", "go": ".go", "c": ".c", "zig": ".zig", "py": ".py"}
COMMENT = {"py": "#"}  # every other language uses //
COMPILERS = {"rs": "rustc", "go": "go", "c": "clang", "zig": "zig"}


# ---------------------------------------------------------------- utilities

def find_anvl(explicit):
    if explicit:
        return Path(explicit)
    for profile in ("release", "debug"):
        candidate = HERE.parents[2] / "target" / profile / f"anvl{EXE}"
        if candidate.exists():
            return candidate
    return None


def stamp_line(language, stamp):
    return f"{COMMENT.get(language, '//')} build {stamp}\n"


def instantiate(template, params, stamp, language):
    text = template
    for key, value in params.items():
        text = text.replace("{{" + key + "}}", str(value))
    # A unique comment forces a real rebuild (Go and Zig otherwise reuse their caches).
    return stamp_line(language, stamp) + text


def fill(command, **values):
    return [part.format(**values) for part in command]


def measure(command, timeout, *, cwd=None):
    """Run a command; return (exit code, stdout, stderr, seconds, peak bytes or None)."""
    try:
        return _measure(command, timeout, cwd)
    except OSError as error:
        return (-1, "", f"could not start {command[0]}: {error}", 0.0, None)


def _peak_reader(pid, command):
    """Return a function reading the process's peak memory so far, or None if unsupported."""
    if sys.platform.startswith("linux"):
        status, cmdline = f"/proc/{pid}/status", f"/proc/{pid}/cmdline"
        expected = list(command)

        def read():
            # Until exec finishes, the child is still a copy of this Python process;
            # only count readings once its command line is the one we launched.
            if Path(cmdline).read_text(errors="replace").split("\0")[:len(expected)] != expected:
                return None
            for line in Path(status).read_text().splitlines():
                if line.startswith("VmHWM:"):
                    return int(line.split()[1]) * 1024
            return None
        return read
    if os.name == "nt":
        try:
            import psutil
            process = psutil.Process(pid)
            return lambda: process.memory_info().peak_wset
        except Exception:
            return None
    return None


def _measure(command, timeout, cwd):
    start = time.perf_counter()
    process = subprocess.Popen(command, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                               start_new_session=os.name == "posix")
    streams = {}

    def drain(name):
        with getattr(process, name) as pipe:
            streams[name] = pipe.read()

    threads = [threading.Thread(target=drain, args=(name,)) for name in ("stdout", "stderr")]
    read_peak, peak, done = _peak_reader(process.pid, command), [0], threading.Event()

    def watch():
        while not done.is_set():
            try:
                value = read_peak()
                if value:
                    peak[0] = max(peak[0], value)
            except Exception:
                pass
            done.wait(0.001)

    if read_peak:
        threads.append(threading.Thread(target=watch))
    for thread in threads:
        thread.start()
    # A blocking wait gives exact timing (wait(timeout=...) polls in up to 50 ms steps).
    timed_out = threading.Event()

    def stop():
        if process.poll() is not None:
            return
        timed_out.set()
        # A compiler or standalone launcher can leave a worker holding both
        # output pipes. Stop the tree while the parent still identifies it.
        try:
            if os.name == "nt":
                taskkill = Path(os.environ["SystemRoot"]) / "System32" / "taskkill.exe"
                subprocess.run([str(taskkill), "/T", "/F", "/PID", str(process.pid)],
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=10)
            else:
                os.killpg(process.pid, signal.SIGKILL)
        except (OSError, subprocess.TimeoutExpired):
            pass
        if process.poll() is None:
            process.kill()

    timer = threading.Timer(timeout, stop)
    timer.start()
    process.wait()
    elapsed = time.perf_counter() - start
    timer.cancel()
    timer.join()
    done.set()
    for thread in threads:
        thread.join()
    if timed_out.is_set():
        return (-9, "", f"timed out after {timeout:g}s", elapsed, None)
    return (process.returncode, streams["stdout"].decode(errors="replace"),
            streams["stderr"].decode(errors="replace"), elapsed, peak[0] or None)


def first_line(text):
    lines = text.strip().splitlines()
    return lines[0][:100] if lines else ""


def rattle_workspace(work):
    # Bazel keys its output base by workspace path. Keep the module stable
    # without taking over an unrelated directory or changing its override.
    root = Path(os.environ["RATTLE_ROOT"]).resolve()
    files = {
        work / ".bazelversion": "9.3.1\n",
        work / "MODULE.bazel": (
            'bazel_dep(name = "rattle")\n'
            f'local_path_override(module_name = "rattle", path = {json.dumps(str(root))})\n'
        ),
    }
    try:
        work.mkdir(parents=True)
    except FileExistsError:
        if work.is_symlink() or any(path.is_symlink() or not path.is_file() or path.read_bytes() != text.encode()
                                    for path, text in files.items()):
            raise SystemExit(f"unexpected Rattle workspace at {work}, choose a different --work")
    else:
        for path, text in files.items():
            path.write_bytes(text.encode())


def build_and_check(toolchain, name, source_text, work, anvl, timeout, repeat, expected, *, args=(), warmup=0):
    """Build once, check every execution and time only the measured repeats."""
    work.mkdir(parents=True, exist_ok=True)
    if toolchain.get("rattle"):
        src = work / "src/main.rs"
        if not src.exists():
            src.parent.mkdir()
            (work / "BUILD.bazel").write_text(
                'load("@rattle//bazel:rules.bzl", "rattle_binary")\n'
                'rattle_binary(name = "program", deps = ["@rattle//library/std"], proved = True, fallback = False)\n',
                encoding="utf-8")
        src.write_text(source_text, encoding="utf-8")
        out = work.parent / "bazel-bin" / work.name / "program"
        return measure_program(toolchain, src, out, anvl, timeout, repeat, expected, args, warmup, cwd=work.parent)
    src = work / f"main{EXTENSIONS[toolchain['language']]}"
    src.write_text(source_text, encoding="utf-8")
    # ANVL refuses to overwrite an executable. Keep the source and cache paths
    # stable across edits, giving only the output a fresh location.
    fresh = toolchain["language"] == "anvl" and "{out}" in toolchain["run"]
    output = tempfile.TemporaryDirectory(dir=work) if fresh else contextlib.nullcontext(work)
    with output as folder:
        return measure_program(toolchain, src, Path(folder) / f"main{EXE}", anvl, timeout, repeat,
                               expected, args, warmup)


def measure_program(toolchain, src, out, anvl, timeout, repeat, expected, args, warmup, *, cwd=None):
    values = {"src": str(src), "out": str(out), "work": str(src.parent), "anvl": str(anvl) if anvl else "anvl",
              "python": sys.executable}
    row = {"build_s": None, "run_s": None, "samples_s": [], "args": list(args),
           "peak_mb": None, "binary_kb": None, "ok": False, "detail": ""}
    if toolchain["build"]:
        command = fill(toolchain["build"], package=src.parent.parent.name, **values)
        code, stdout, stderr, seconds, _ = measure(command, timeout, cwd=cwd)
        row["build_s"] = seconds
        if code != 0:
            row["detail"] = "build failed: " + first_line(stderr or stdout)
            return row
        if out.exists():
            row["binary_kb"] = out.stat().st_size / 1024
            row["executable"] = out.name
    command = [*fill(toolchain["run"], **values), *args]
    peaks = []
    for i in range(warmup + repeat):
        code, stdout, stderr, seconds, peak = measure(command, timeout)
        if code != 0:
            row["detail"] = f"run failed (exit {code}): " + first_line(stderr or stdout)
            return row
        if stdout.strip() != expected:
            row["detail"] = f"wrong answer: got {first_line(stdout)!r}, expected {expected!r}"
            return row
        if i < warmup:
            continue
        row["samples_s"].append(seconds)
        if peak:
            peaks.append(peak)
    row["run_s"] = statistics.median(row["samples_s"])
    row["peak_mb"] = max(peaks) / 1048576 if peaks else None
    row["ok"] = True
    return row


def fmt(value, digits=3):
    return "-" if value is None else f"{value:.{digits}f}"


def available(toolchain_names, toolchains, anvl, require_all=False):
    if len(toolchain_names) != len(set(toolchain_names)):
        raise SystemExit("duplicate toolchain in --toolchains")
    usable = []
    for name in toolchain_names:
        toolchain = toolchains.get(name)
        if toolchain is None:
            print(f"skip {name}: not defined in bench.json")
        elif toolchain["language"] == "anvl" and toolchain["build"] is None and name != "anvl-interp":
            print(f"skip {name}: no build command yet (see bench.json)")
        elif toolchain["language"] == "anvl" and anvl is None:
            print(f"skip {name}: anvl binary not found (use --anvl)")
        elif name == "anvl-native" and (sys.platform != "linux" or platform.machine() != "x86_64"):
            print(f"skip {name}: standalone builds require Linux x86-64")
        elif toolchain.get("rattle"):
            root = os.environ.get("RATTLE_ROOT")
            if sys.platform != "linux" or platform.machine() != "x86_64":
                print(f"skip {name}: requires Linux x86-64")
            elif not shutil.which("bazel"):
                print(f"skip {name}: bazel not on PATH")
            elif not root or not os.access(Path(root) / "build/rattle", os.X_OK) or not all(
                    (Path(root) / item).is_file() for item in ("MODULE.bazel", "bazel/rules.bzl", "build/rattle")):
                print(f"skip {name}: set RATTLE_ROOT to a prepared Rattle module")
            else:
                usable.append(name)
        elif toolchain["language"] in COMPILERS and shutil.which(COMPILERS[toolchain["language"]]) is None:
            print(f"skip {name}: {COMPILERS[toolchain['language']]} not on PATH")
        else:
            usable.append(name)
    if require_all and len(usable) != len(toolchain_names):
        raise SystemExit("missing toolchains: " + ", ".join(sorted(set(toolchain_names) - set(usable))))
    return usable


def save(kind, payload):
    folder = HERE / "results"
    folder.mkdir(exist_ok=True)
    path = folder / f"{datetime.now().strftime('%Y-%m-%d_%H%M%S')}_{kind}.json"
    path.write_text(json.dumps(payload, indent=2), encoding="utf-8")
    print(f"\nresults saved to {path}")


def time_targets(kind, results, config):
    """Set a budget per workload and phase. Never use ANVL as its own peer."""
    metrics = ("run_s",) if kind == "run" else ("clean_build_s", "rebuild_s")
    fastest = {}
    for row in results:
        toolchain = config["toolchains"][row["toolchain"]]
        if not row["ok"] or toolchain["language"] == "anvl" or toolchain.get("rattle"):
            continue
        for metric in metrics:
            seconds = row[metric]
            if seconds is None or seconds <= 0 or not math.isfinite(seconds):
                continue
            key = (row.get("kernel"), metric)
            if key not in fastest or seconds < fastest[key]["peer_s"]:
                fastest[key] = dict(metric=metric, kernel=key[0], peer=row["toolchain"],
                                    peer_s=seconds, target_s=seconds / config["goals"]["speedup"])
    return list(fastest.values())


def save_results(kind, results, config, requested, **settings):
    if not results:
        raise SystemExit("no benchmarks ran: check the selected kernels and toolchains")
    targets = time_targets(kind, results, config)
    factor = config["goals"]["speedup"]
    if targets:
        print(f"\nANVL {factor}x time budgets from the fastest verified peers in this run")
        for target in targets:
            label = target["kernel"] or target["metric"].removesuffix("_s").replace("_", " ")
            print(f"  {label:<14} {target['target_s'] * 1000:.5g} ms  ({target['peer']})")
    else:
        print("\nANVL time budgets unavailable without a verified peer timing")
    measured = {row["toolchain"] for row in results}
    skipped = [name for name in requested.split(",") if name not in measured]
    save(kind, {**settings, "skipped_toolchains": skipped, "speedup_goal": factor,
                "time_targets": targets, "results": results})
    if any(not row["ok"] for row in results):
        raise SystemExit("at least one benchmark failed")


# ---------------------------------------------------------------- run

def command_run(options, config, anvl):
    toolchains = config["toolchains"]
    names = available(options.toolchains.split(","), toolchains, anvl, options.require_all)
    kernels = [k for k in config["kernels"] if not options.kernels or k["name"] in options.kernels.split(",")]
    if options.require_all and options.kernels:
        missing = set(options.kernels.split(",")) - {k["name"] for k in kernels}
        if missing:
            raise SystemExit("missing kernels: " + ", ".join(sorted(missing)))
    stamp = time.time_ns()
    results = []
    header = f"{'kernel':<10} {'toolchain':<21} {'build s':>8} {'run s':>9} {'peak MB':>8} {'bin KB':>8}  result"
    print(header)
    print("-" * len(header))
    for kernel in kernels:
        params = kernel["sizes"][options.size]
        expected = kernel["expected"][options.size]
        for name in names:
            toolchain = toolchains[name]
            template = (HERE / "kernels" / kernel["name"] / f"{kernel['name']}{EXTENSIONS[toolchain['language']]}").read_text(encoding="utf-8")
            work = options.work / name / f"{kernel['name']}-{options.size}"
            if toolchain.get("rattle"):
                rattle_workspace(work.parent)
                work = Path(tempfile.mkdtemp(prefix=work.name + "-", dir=work.parent))
            args = fill(kernel.get("args", []), **params) if toolchain["language"] in ("anvl", "go") else []
            row = build_and_check(toolchain, kernel["name"], instantiate(template, params, stamp, toolchain["language"]), work,
                                  anvl, options.timeout, options.repeat, expected, args=args, warmup=options.warmup)
            row.update(kernel=kernel["name"], toolchain=name, size=options.size)
            results.append(row)
            print(f"{kernel['name']:<10} {name:<21} {fmt(row['build_s'], 2):>8} {fmt(row['run_s'], 4):>9} "
                  f"{fmt(row['peak_mb'], 1):>8} {fmt(row['binary_kb'], 0):>8}  {'ok' if row['ok'] else row['detail']}")
    # A subset can hide the hardest kernels and distort the comparison.
    baseline = {r["kernel"]: r["run_s"] for r in results if r["toolchain"] == options.baseline and r["ok"]}
    if options.baseline in options.toolchains.split(",") and kernels and options.baseline != "rattle-proved":
        requested = len(set(options.kernels.split(","))) if options.kernels else len(kernels)
        print(f"\nrun time relative to {options.baseline} (geometric mean; lower is faster):")
        for name in names:
            if toolchains[name].get("rattle"):
                continue
            ratios = [r["run_s"] / baseline[r["kernel"]] for r in results
                      if r["toolchain"] == name and r["ok"] and r["run_s"] > 0 and baseline.get(r["kernel"], 0) > 0]
            if len(ratios) == requested:
                mean = math.exp(sum(math.log(x) for x in ratios) / len(ratios))
                print(f"  {name:<21} {mean:6.2f}x  over {len(ratios)} kernel(s), worst {max(ratios):.2f}x")
            else:
                print(f"  {name:<21} incomplete ({len(ratios)}/{requested} comparable kernels)")
    save_results("run", results, config, options.toolchains, size=options.size, repeat=options.repeat, warmup=options.warmup, baseline=options.baseline)


# ---------------------------------------------------------------- compile

MODULUS = 1000003


def function_value(i, multiplier):
    # Expand the three iterations algebraically, independently of the generated loop.
    return i * (1 + multiplier + multiplier**2 + multiplier**3) % MODULUS


def generate(language, count, edited):
    """A program with `count` small functions; function `edited` uses a different constant."""
    lines = []
    if language == "anvl":
        lines.append("module main;\n")
        for i in range(count):
            m = 37 if i == edited else 31
            lines += [f"fn func{i}(x: u64) -> u64 !{{panic}} {{", "    var acc = x;", "    var j = 0_u64;",
                      "    while j < 3_u64 {", f"        acc = (acc * {m}_u64 + {i}_u64) % {MODULUS}_u64;",
                      "        j = j + 1_u64;", "    };", "    acc", "}", ""]
        lines += ["fn main() -> u64 !{panic} {", "    var total = 0_u64;"]
        lines += [f"    total = total + func{i}({i}_u64);" for i in range(count)]
        lines += ["    total", "}"]
    elif language == "rs":
        lines.append("use std::hint::black_box;\n")
        for i in range(count):
            m = 37 if i == edited else 31
            lines += [f"fn f{i}(x: u64) -> u64 {{", "    let mut acc = x;", "    let mut j = 0;", "    while j < 3 {",
                      f"        acc = (acc * {m} + {i}) % {MODULUS};", "        j += 1;", "    }", "    acc", "}", ""]
        lines += ["fn main() {", "    let mut total: u64 = 0;"]
        lines += [f"    total += f{i}(black_box({i}));" for i in range(count)]
        lines += ['    println!("{}", total);', "}"]
    elif language == "c":
        lines.append("#include <stdint.h>\n#include <stdio.h>\n")
        for i in range(count):
            m = 37 if i == edited else 31
            lines += [f"static uint64_t f{i}(uint64_t x) {{", "    uint64_t acc = x;", "    for (int j = 0; j < 3; j++) {",
                      f"        acc = (acc * {m} + {i}) % {MODULUS};", "    }", "    return acc;", "}", ""]
        lines += ["int main(void) {", "    uint64_t total = 0;"]
        lines += [f"    total += f{i}({i});" for i in range(count)]
        lines += ['    printf("%llu\\n", (unsigned long long)total);', "    return 0;", "}"]
    elif language == "zig":
        lines.append("const std = @import(\"std\");\n")
        for i in range(count):
            m = 37 if i == edited else 31
            lines += [f"fn func{i}(x: u64) u64 {{", "    var acc = x;", "    var j: u32 = 0;", "    while (j < 3) : (j += 1) {",
                      f"        acc = (acc * {m} + {i}) % {MODULUS};", "    }", "    return acc;", "}", ""]
        lines += ["pub fn main(init: std.process.Init) !void {", "    var total: u64 = 0;"]
        lines += [f"    total += func{i}({i});" for i in range(count)]
        lines += ["    var buffer: [32]u8 = undefined;",
                  "    const text = try std.fmt.bufPrint(&buffer, \"{d}\\n\", .{total});",
                  "    try std.Io.File.stdout().writeStreamingAll(init.io, text);", "}"]
    elif language == "py":
        for i in range(count):
            m = 37 if i == edited else 31
            lines += [f"def f{i}(x):", "    acc = x", "    for _ in range(3):",
                      f"        acc = (acc * {m} + {i}) % {MODULUS}", "    return acc", ""]
        lines += ["total = 0"] + [f"total += f{i}({i})" for i in range(count)] + ["print(total)"]
    else:
        lines.append("package main\n\nimport \"fmt\"\n")
        for i in range(count):
            m = 37 if i == edited else 31
            lines += [f"func f{i}(x uint64) uint64 {{", "\tacc := x", "\tfor j := 0; j < 3; j++ {",
                      f"\t\tacc = (acc*{m} + {i}) % {MODULUS}", "\t}", "\treturn acc", "}", ""]
        lines += ["func main() {", "\tvar total uint64"]
        lines += [f"\ttotal += f{i}({i})" for i in range(count)]
        lines += ["\tfmt.Println(total)", "}"]
    return "\n".join(lines) + "\n"


def command_scaling(options, anvl):
    """Report frontend wall time; Decision 0054 gates component instruction counts."""
    if anvl is None:
        raise SystemExit("scaling check requires --anvl pointing to the release CLI")
    results, commands = [], []
    folder = options.work / "scaling"
    folder.mkdir(parents=True, exist_ok=True)
    for count in (1000, 10000):
        source = folder / f"functions-{count}.anvl"
        source.write_text(generate("anvl", count, 500), encoding="utf-8", newline="\n")
        commands.append([str(anvl), "check", str(source)])
        results.append({"functions": count, "seconds": [], "peak_bytes": []})
    def sample(index, retain):
        code, stdout, stderr, seconds, peak = measure(commands[index], options.timeout)
        if code != 0 or stdout.strip() != "checked: main":
            raise SystemExit(f"scaling check failed at {results[index]['functions']} functions: {stderr or stdout}")
        if retain:
            results[index]["seconds"].append(seconds)
            if peak is not None:
                results[index]["peak_bytes"].append(peak)
    for index in range(2):
        sample(index, False)
    # Interleave sizes and reverse each pair to reduce thermal/order drift.
    for repeat in range(options.repeat):
        for index in ((0, 1) if repeat % 2 == 0 else (1, 0)):
            sample(index, True)
    for row in results:
        row["median_seconds"] = statistics.median(row["seconds"])
        row["median_peak_bytes"] = statistics.median(row["peak_bytes"]) if row["peak_bytes"] else None
        print(f"{row['functions']:>5} functions: {row['median_seconds']:.4f} s; "
              f"peak {row['median_peak_bytes']} bytes")
    ratio = results[1]["median_seconds"] / results[0]["median_seconds"]
    save("scaling", {"results": results, "ratio": ratio, "wall_time_gate": None,
                     "component_instruction_maximum_ratio": 10.5})
    print(f"t(10k)/t(1k): {ratio:.3f} (frontend wall time reported without a gate; "
          "the 10.5 wall-time gate applies to the whole clean native build)")


COMPILE_PHASES = ("clean_build_s", "rebuild_s", "post_edit_run_s", "edit_to_result_s",
                  "clean_check_s", "recheck_s")


def compile_pair(toolchain, parent, options, anvl, first, edited, before, after):
    count = options.functions
    language = toolchain["language"]
    executable = toolchain["build"] and "{out}" in toolchain["run"]
    clean, rebuild = ("clean_build_s", "rebuild_s") if executable else ("clean_check_s", "recheck_s")
    sample = dict.fromkeys(COMPILE_PHASES)
    sample.update(ok=False, detail="")
    phase = "clean"
    try:
        # One fresh directory per pair. Its unique suffix also defeats source caches.
        if toolchain.get("rattle"):
            rattle_workspace(parent)
        parent.mkdir(parents=True, exist_ok=True)
        work = Path(tempfile.mkdtemp(prefix=f"compile-{count}-", dir=parent))
        stamp = stamp_line(language, work.name)
        for phase, key, expected in (("clean", clean, before), ("edit", rebuild, after)):
            source = first if phase == "clean" else generate(language, count, edited)
            result = build_and_check(toolchain, "compile", stamp + source, work, anvl, options.timeout, 1, expected)
            sample[key] = result["build_s"]
            if not result["ok"]:
                sample["detail"] = f"{phase}: {result['detail']}"
                return sample
            if phase == "edit" and executable:
                sample["post_edit_run_s"] = result["run_s"]
                sample["edit_to_result_s"] = result["build_s"] + result["run_s"]
    except OSError as error:
        sample["detail"] = f"{phase}: {error}"
        return sample
    sample["ok"] = True
    return sample


def print_compile(name, lines, label, row):
    clean, edit = row["clean_build_s"], row["rebuild_s"]
    rate = lines / clean if clean else None
    if clean is None:
        clean, edit = row["clean_check_s"], row["recheck_s"]
    print(f"{name:<21} {label:>6} {lines:>7} {fmt(clean):>13} {fmt(rate, 0):>9} {fmt(edit):>12} "
          f"{fmt(row['post_edit_run_s']):>10} {fmt(row['edit_to_result_s']):>16}  "
          f"{'ok' if row['ok'] else row['detail']}")


def command_compile(options, config, anvl):
    if options.scaling_check:
        return command_scaling(options, anvl)
    toolchains = config["toolchains"]
    names = available(options.toolchains.split(","), toolchains, anvl, options.require_all)
    count = options.functions
    if count < 2:
        raise SystemExit("compile --functions must be at least 2")
    edited = count // 2
    delta = function_value(edited, 37) - function_value(edited, 31)
    if delta == 0:
        raise SystemExit("choose another --functions count: the edit would not change the answer")
    total = sum(function_value(i, 31) for i in range(count))
    before, after = str(total), str(total + delta)
    repeat = getattr(options, "repeat", 1)
    rows = {name: dict(toolchain=name, samples=[]) for name in names}
    print(f"{count} functions, {repeat} pair(s) per toolchain. The rebuild changes one constant in f{edited}.")
    print("Edit to result sums each rebuild and its verified execution. Each column has its own median.")
    if "anvl-interp" in names:
        print("anvl-interp shows frontend checks in the clean and rebuild columns.")
    print(f"{'toolchain':<21} {'pair':>6} {'lines':>7} {'clean build s':>13} {'lines/s':>9} "
          f"{'rebuild s':>12} {'edit run s':>10} {'edit to result s':>16}  result")
    for trial in range(repeat):
        # Rotate which toolchain starts each round, keeping each clean/edit pair together.
        offset = trial % len(names) if names else 0
        for position, name in enumerate(names[offset:] + names[:offset], 1):
            toolchain = toolchains[name]
            first = generate(toolchain["language"], count, -1)
            rows[name]["lines"] = first.count("\n")
            sample = compile_pair(toolchain, options.work / name, options, anvl, first, edited, before, after)
            sample.update(trial=trial + 1, position=position)
            rows[name]["samples"].append(sample)
            print_compile(name, rows[name]["lines"], trial + 1, sample)

    for name, row in rows.items():
        samples = row["samples"]
        failures = [f"pair {s['trial']}: {s['detail']}" for s in samples if not s["ok"]]
        row.update(ok=not failures, detail=" | ".join(failures))
        for key in COMPILE_PHASES:
            values = [s[key] for s in samples]
            row[key] = statistics.median(values) if row["ok"] and None not in values else None
        print_compile(name, row["lines"], "median", row)
    save_results("compile", list(rows.values()), config, options.toolchains, functions=count, repeat=repeat)


# ---------------------------------------------------------------- main

def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--anvl", help="path to the anvl binary")
    parser.add_argument("--require-all", action="store_true",
                        help="fail before timing if any selected kernel or toolchain is missing")
    parser.add_argument("--timeout", type=float, default=600.0, help="seconds per build or run")
    parser.add_argument("--work", type=Path, default=HERE / "work", help="folder for generated sources and binaries")
    sub = parser.add_subparsers(dest="command", required=True)
    run = sub.add_parser("run", help="runtime benchmarks")
    run.add_argument("--size", choices=["small", "medium", "full"], default="full",
                     help="small: smoke test; medium: interpreters vs CPython; full: compiled languages")
    run.add_argument("--toolchains", default="c-release,c-release-checked,rust-release,rust-release-checked,"
                                             "zig-release-fast,zig-release-safe,go-release,anvl-release")
    run.add_argument("--kernels", default="")
    run.add_argument("--warmup", type=int, default=0, help="checked executions before the timed samples")
    run.add_argument("--repeat", type=int, default=5)
    run.add_argument("--baseline", default="rust-release")
    compile_ = sub.add_parser("compile", help="build-time benchmark")
    compile_.add_argument("--functions", type=int, default=1000)
    compile_.add_argument("--scaling-check", action="store_true",
                          help="report ANVL frontend 10k/1k wall time and peak memory (no component wall-time gate)")
    compile_.add_argument("--repeat", type=int,
                          help="clean/edit pairs per toolchain (default 1), or scaling samples after warm-up (default 5)")
    compile_.add_argument("--toolchains", default="c-dev,c-release,rust-dev,rust-release,zig-debug,zig-release-fast,"
                                                 "go-dev,go-release,anvl-dev,anvl-release")
    options = parser.parse_args()
    if "rattle-proved" in options.toolchains.split(",") and os.environ.get("RATTLE_ROOT"):
        if (options.work / "rattle-proved").resolve().is_relative_to(Path(os.environ["RATTLE_ROOT"]).resolve()):
            raise SystemExit("choose --work outside RATTLE_ROOT")
    if options.repeat is None:
        options.repeat = 5 if options.scaling_check else 1
    if options.repeat < 1:
        raise SystemExit("--repeat must be positive")
    if options.command == "run" and options.warmup < 0:
        raise SystemExit("--warmup must be nonnegative")
    config = json.loads((HERE / "bench.json").read_text(encoding="utf-8"))
    anvl = find_anvl(options.anvl)
    if options.command == "run":
        command_run(options, config, anvl)
    else:
        command_compile(options, config, anvl)


if __name__ == "__main__":
    main()
