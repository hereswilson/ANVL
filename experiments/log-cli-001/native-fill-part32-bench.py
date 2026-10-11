"""One bounded screening/confirmation of the three qualified fill candidates."""
import argparse
import hashlib
import importlib.util
import os
import pathlib
import platform
import random
import statistics
import struct
import sys
import tempfile
import time

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
spec = importlib.util.spec_from_file_location("part32_fill", HERE / "native-fill-runtime-part32.py")
fill = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fill)
sys.path.insert(0, str(ROOT / "experiments/native-backend-001"))
from p06 import MeasuredTools

# Sparse frozen scenarios: actual small fills, alignment, bulk and labelled mix.
CASES = [(0, 8388608, 0), (1, 8388608, 0), (2, 8388608, 0), (3, 8388608, 0),
         (4, 8388608, 0), (5, 8388608, 0), (6, 8388608, 0), (7, 1048576, 0),
         (8, 8192, 0), (9, 8388608, 0), (1, 8388608, 1), (5, 8388608, 1),
         (8, 8192, 1), (9, 8388608, 1)]
BOUNDARIES = [[4,0,64],[4,7,1],[5,255,64],[6,128,63]]
STORAGE = 2 * (1179648 + 64)
NOOP = b'.text\n.globl memset\n.hidden memset\n.type memset,@function\nmemset:\n    mov %rdi,%rax\n    ret\n.size memset,.-memset\n.section .note.GNU-stack,"",@progbits\n'


def expected(case, noop=False):
    scenario, iterations, _ = case
    if scenario == 0:
        return iterations
    if noop:
        return 335 * iterations
    if scenario == 9:
        whole, remainder = divmod(iterations, 3)
        return whole * 31 + sum([1,15,15][:remainder])
    return iterations * (1 + 2 * [7,0,7,0,7,7,0,7,0][scenario])


def run(baseline, reuse=None):
    root = ROOT / "target/native-toolchain-tests"
    directory = pathlib.Path(tempfile.mkdtemp(prefix="part32-bench-", dir=root))
    print("Benchmark directory: " + str(directory), flush=True)
    evidence = {"schema": "anvl-native-fill-comparison/1", "state": "running", "cases": [list(row) for row in CASES],
                "boundary_rows": BOUNDARIES, "driver_sha256": fill.file_hash(HERE / "native-fill-part32-bench.c"),
                "controller_sha256": fill.file_hash(pathlib.Path(__file__)), "candidates": {}, "samples": [],
                "host": {"platform": platform.platform(), "cpus": os.cpu_count(), "cpuinfo": pathlib.Path("/proc/cpuinfo").read_text().split("\n\n",1)[0],
                         "outer_clock_resolution_seconds": time.get_clock_info("perf_counter").resolution},
                "budget": {"screen_repetitions": 3, "confirmation_repetitions": 5, "measurement_wall_seconds": 120, "guest_timeout_seconds": 5},
                "limits": "Primitive plus driver/initialization/containment timings, not app-speed proof. Two-buffer rotation is not a cold-DRAM test. GNU time resolution0.01s; no baseline subtraction or isolated guest RSS claim."}
    tools = None
    try:
        qualified = {"A": fill.qualified_runtime(baseline)}
        for candidate in ("B", "C"):
            if reuse is not None:
                qualified[candidate] = fill.qualified_runtime(reuse / candidate)
                fill.equal(qualified[candidate]["candidate"], candidate, "reused alternative identity")
            else:
                candidate_dir = directory / candidate
                candidate_dir.mkdir()
                qualified[candidate] = fill.primitive(candidate_dir, candidate)
        base = fill.copy.NativeTools()
        tools = MeasuredTools(base)
        evidence["sdk_pins"] = tools.pins
        runner, driver = tools.directory / "runner.o", directory / "driver.o"
        tools.c_object(HERE / "native-scalar-part25-runner.c", runner, 0, "gnu11")
        tools.c_object(HERE / "native-fill-part32-bench.c", driver, 2, "gnu11")
        tools.checked([tools.tools["as"], "--64", "-o", tools.directory / "start.o", ROOT / "experiments/native-backend-001/start.s"])
        headers = tools.checked([tools.tools["llvm-readobj"], "--symbols", "--relocations", driver])
        (directory / "driver-headers.txt").write_bytes(headers)
        if headers.count(b"R_X86_64_PLT32 memset") != 1:
            raise ValueError("one actual separately compiled helper call site required")
        assembly = driver.with_suffix(".s").read_text()
        if assembly.count("\tcall\tmemset") != 1:
            raise ValueError("fill loop must retain one actual helper call; no substitute initialization call")
        noop_source, noop_object = directory / "noop.s", directory / "noop.o"
        noop_source.write_bytes(NOOP)
        tools.checked([tools.tools["as"], "--64", "-o", noop_object, noop_source])
        executables = {}
        for candidate in ("A", "B", "C", "N"):
            helper = noop_object if candidate == "N" else pathlib.Path(qualified[candidate]["object"])
            executable = directory / ("timed-" + candidate)
            tools.checked([tools.tools["ld"], "-m", "elf_x86_64", "-static", "--build-id=none", "-z", "noexecstack",
                           "-e", "_start", "-o", executable, runner, tools.directory / "start.o", driver, helper])
            executables[candidate] = executable
            evidence["candidates"][candidate] = {"binding": None if candidate == "N" else qualified[candidate],
                                               "helper_sha256": fill.file_hash(helper), "executable_sha256": fill.file_hash(executable),
                                               "text_bytes": len(fill.copy.section(helper.read_bytes(), b".text")), "driver_storage_bytes": STORAGE}
            if candidate != "N":
                result = fill.observe(tools, pathlib.Path(qualified[candidate]["object"]).parent / "probe", BOUNDARIES)
                fill.equal(result["words"], [[0,0,0]] * len(BOUNDARIES), "supplementary shared store-width boundaries")
                fill.equal(result["exit"], 0, "supplementary boundary completion")
                fill.equal(result["stderr_sha256"], hashlib.sha256(b"").hexdigest(), "supplementary boundary stderr")
                evidence["candidates"][candidate]["boundaries"] = result
        started = time.monotonic()

        def sample(candidate, case, phase, repetition):
            if time.monotonic() - started > 120:
                raise ValueError("frozen measurement budget exhausted; no additional session")
            executable = executables[candidate]
            fill.equal(fill.file_hash(executable), evidence["candidates"][candidate]["executable_sha256"], "benchmark executable binding")
            code, output, error = tools.execute_bytes(executable, struct.pack("<QQQ", *case), timeout=5)
            fill.equal([code, error.hex(), output.hex()], [0, "", struct.pack("<QQQ", 0, expected(case, candidate == "N"), STORAGE).hex()], "independent benchmark checksum")
            metric = tools.measurements[-1]
            if "wall_seconds" not in metric:
                raise ValueError("complete GNU time sample required")
            evidence["samples"].append({"candidate": candidate, "case": list(case), "phase": phase,
                                       "repetition": repetition, "measurement": metric,
                                       "stdout_sha256": hashlib.sha256(output).hexdigest()})

        for candidate in executables:
            sample(candidate, (1, 1024, 0), "warmup", 0)
            sample(candidate, (1, 0, 0), "startup", 0)
        for repetition in range(3):
            jobs = [(candidate, case) for candidate in executables for case in CASES]
            random.Random(32008 + repetition).shuffle(jobs)
            for candidate, case in jobs:
                sample(candidate, case, "screen", repetition)
            print("Screen repetition " + str(repetition + 1) + "/3 passed", flush=True)

        def times(candidate, case, phase):
            return [row["measurement"]["wall_seconds"] for row in evidence["samples"]
                    if row["candidate"] == candidate and row["case"] == list(case) and row["phase"] == phase]

        promising = []
        for candidate in ("B", "C"):
            for case in CASES:
                if case[0] == 0:
                    continue
                a, other = times("A", case, "screen"), times(candidate, case, "screen")
                if max(other) + 0.01 < min(a):
                    promising.append((statistics.median(a) - statistics.median(other), candidate, case))
        if promising:
            _, candidate, case = max(promising)
            evidence["confirmation"] = {"candidate": candidate, "case": list(case)}
            for repetition in range(5):
                jobs = [(name, row) for name in ("A", candidate, "N") for row in dict.fromkeys((case, (9, 8388608, 0), (8, 8192, 1)))]
                random.Random(32508 + repetition).shuffle(jobs)
                for name, row in jobs:
                    sample(name, row, "confirmation", repetition)
                print("Confirmation repetition " + str(repetition + 1) + "/5 passed", flush=True)
        evidence["summaries"] = []
        for phase in ("screen", "confirmation"):
            for candidate in executables:
                for case in CASES:
                    values = times(candidate, case, phase)
                    if values:
                        evidence["summaries"].append({"phase": phase, "candidate": candidate, "case": list(case),
                                                     "wall_seconds": {"min": min(values), "median": statistics.median(values), "max": max(values)}})
        evidence["state"] = "passed"
    except Exception as error:
        evidence["state"] = "failed"
        evidence["error"] = str(error)
        raise
    finally:
        if tools is not None:
            journal = tools.directory / "commands.json"
            evidence["command_journal"] = str(journal)
            evidence["command_journal_sha256"] = fill.file_hash(journal) if journal.exists() else None
        fill.aggregate.write_new_receipt(directory / "comparison.json", evidence)
    print("Bounded fill comparison passed: " + str(directory / "comparison.json"), flush=True)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertion-disabled replay is unsupported")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=pathlib.Path)
    parser.add_argument("--reuse", type=pathlib.Path, help="reuse revalidated B/C qualifications after a setup failure")
    args = parser.parse_args()
    run(args.baseline, args.reuse)
