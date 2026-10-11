"""One source-bound loop-phi fault control; never reruns the passed baseline."""
import argparse
import hashlib
import json
import pathlib
import struct
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OLD = ROOT / "experiments/native-backend-001"
sys.path.insert(0, str(OLD))
from native import NativeTools, file_hash, write_new_receipt  # noqa: E402
from bridge import canonical  # noqa: E402

CONTROL = HERE / "native-phi-control-part25-plan.json"
SOURCE_PLAN = HERE / "native-scalar-execution-part25-plan.json"


def equal(actual, expected, label):
    if canonical(actual) != canonical(expected):
        raise ValueError("phi-control mismatch: " + label)


def execute(directory):
    directory = directory.resolve(strict=True)
    control = json.loads(CONTROL.read_bytes())
    baseline_path = ROOT / control["baseline"]
    ir_path = ROOT / control["baseline_ir"]
    if directory != baseline_path.parent.resolve(strict=True) or ir_path != directory / "o2/input.ll":
        raise ValueError("use the exact frozen baseline directory")
    output_path = directory / "phi-control.json"
    if output_path.exists() or output_path.is_symlink():
        raise ValueError("phi-control evidence already exists")
    baseline = json.loads(baseline_path.read_bytes())
    plan = json.loads(SOURCE_PLAN.read_bytes())
    workload = plan["workload"]
    equal(baseline["schema"], "anvl-native-scalar-execution-results/1", "baseline schema")
    equal(baseline["state"], "passed", "passed baseline")
    equal(baseline["plan_sha256"], file_hash(SOURCE_PLAN), "original frozen plan")
    equal(baseline["fixture_sha256"], file_hash(directory / "fixture.json"), "baseline fixture")
    equal(baseline["source_sha256"], hashlib.sha256(workload["source"].encode()).hexdigest(), "frozen source")
    equal(baseline["abi"], "anvl-private-native-scalar/1", "ABI")
    equal(baseline["target"], "x86_64-unknown-linux-gnu", "target")
    rows = workload["valid_rows"] + workload["invalid_rows"]
    expected_rows = workload["literal_valid_outputs"] + [workload["literal_invalid_output"]] * 2
    equal(baseline["inputs"], rows, "frozen input rows")
    equal(baseline["literal_outputs"], expected_rows, "frozen literal outputs")
    o2 = [artifact for artifact in baseline["artifacts"] if artifact["name"] == "o2"]
    if len(o2) != 1:
        raise ValueError("one passed O2 artifact required")
    equal(o2[0]["exit"], 0, "baseline clean O2 completion")
    equal(o2[0]["matches_literals"], True, "baseline O2 agreement")
    equal(o2[0]["result_words"], expected_rows, "baseline O2 literal observations")
    equal(o2[0]["ir_sha256"], control["baseline_ir_sha256"], "frozen O2 identity")
    equal(file_hash(ir_path), control["baseline_ir_sha256"], "actual frozen O2 input.ll")
    equal(file_hash(HERE / "native-scalar-part25-runner.c"), baseline["caller_sha256"], "same private caller")
    equal(file_hash(OLD / "start.s"), baseline["start_sha256"], "same static start")
    original = ir_path.read_text(encoding="utf-8")
    mutation = control["mutation"]
    if not mutation["from"] or original.count(mutation["from"]) != 1 or mutation["from"] == mutation["to"]:
        raise ValueError("the frozen phi mutation must alter exactly one occurrence")
    mutant = original.replace(mutation["from"], mutation["to"], 1)
    if len(rows) != 6 or len(expected_rows) != 6 or any(len(row) != 3 or any(type(word) is not int or not 0 <= word < 2**64 for word in row) for row in rows + expected_rows):
        raise ValueError("six full-u64 rows required")
    data = b"".join(struct.pack("<QQQ", *row) for row in rows)
    expected = b"".join(struct.pack("<QQQ", *row) for row in expected_rows)
    wrong_rows = [[0, 42, 0] for _ in range(4)] + [[2, 0, 0], [2, 0, 0]]
    tools = NativeTools()
    equal(tools.pins, baseline["sdk_pins"], "unchanged pinned SDK")
    work = tools.directory / "phi-fault"
    work.mkdir()
    files = {"ir": work / "input.ll", "optimized_ir": work / "optimized.ll", "object": work / "module.o",
             "executable": work / "probe", "object_headers": work / "object-headers.txt",
             "executable_headers": work / "headers.txt", "output": work / "output.bin", "stderr": work / "stderr.bin"}
    files["ir"].write_text(mutant, encoding="utf-8")
    evidence = {"schema": "anvl-native-loop-phi-control/1", "state": "running",
                "baseline": str(baseline_path), "baseline_sha256": file_hash(baseline_path),
                "baseline_ir_sha256": control["baseline_ir_sha256"], "control_plan_sha256": file_hash(CONTROL),
                "source_plan_sha256": file_hash(SOURCE_PLAN), "mutation": mutation,
                "inputs": rows, "literal_outputs": expected_rows, "literal_fault_outputs": wrong_rows,
                "sdk_pins": tools.pins, "caller_sha256": baseline["caller_sha256"], "start_sha256": baseline["start_sha256"],
                "limits": "Test-only targeted LLVM mutant, not a production emitter change. Reused part25 bwrap/seccomp ceilings; no production containment qualification, logical-resource accounting, PanicInfo or performance claim. Baseline is inspected, never recompiled or executed here."}
    try:
        tools.checked([tools.tools["opt"], "-passes=default<O2>", "-S", files["ir"], "-o", files["optimized_ir"]])
        tools.checked([tools.tools["llc"], "-mtriple=x86_64-unknown-linux-gnu", "-mcpu=x86-64",
                       "-relocation-model=static", "-filetype=obj", "-O=2", files["optimized_ir"], "-o", files["object"]])
        object_headers = tools.checked([tools.tools["llvm-readobj"], "--file-headers", files["object"]])
        files["object_headers"].write_bytes(object_headers)
        if b"Format: elf64-x86-64" not in object_headers:
            raise ValueError("unexpected phi-fault object format")
        tools.c_object(HERE / "native-scalar-part25-runner.c", tools.directory / "runner.o", 0, "gnu11")
        tools.checked([tools.tools["as"], "--64", "-o", tools.directory / "start.o", OLD / "start.s"])
        tools.link(files["object"], files["executable"])
        headers = tools.checked([tools.tools["llvm-readobj"], "--file-headers", "--program-headers", files["executable"]])
        files["executable_headers"].write_bytes(headers)
        with files["executable"].open("rb") as stream:
            header = stream.read(20)
        if len(header) != 20 or header[:6] != b"\x7fELF\x02\x01" or header[16:20] != bytes([2, 0, 62, 0]) or b"Format: elf64-x86-64" not in headers or b"PT_INTERP" in headers:
            raise ValueError("unexpected static x86-64 phi-fault executable")
        code, stdout, stderr = tools.execute_bytes(files["executable"], data, timeout=5)
        files["output"].write_bytes(stdout)
        files["stderr"].write_bytes(stderr)
        actual_rows = [list(row) for row in struct.iter_unpack("<QQQ", stdout)] if len(stdout) == len(expected) else None
        evidence.update({"exit": code, "result_words": actual_rows, "matches_source_literals": stdout == expected})
        if code != 0 or stderr or len(stdout) != 6 * 24:
            raise ValueError("phi fault must complete exactly six clean rows")
        equal(actual_rows, wrong_rows, "exact independently predicted phi-fault outputs")
        chosen = [index for index, row in enumerate(workload["valid_rows"]) if row[1] == 1]
        if not chosen or any(actual_rows[index] == expected_rows[index] for index in chosen):
            raise ValueError("phi fault survived a chosen valid source result")
        evidence.update({"state": "passed", "fault_killed": True, "chosen_valid_disagreements": chosen})
    except Exception as error:
        evidence["state"] = "failed"
        evidence["error"] = str(error)
        raise
    finally:
        evidence["files"] = {name: {"path": str(path), "sha256": file_hash(path) if path.is_file() else None} for name, path in files.items()}
        journal = tools.directory / "commands.json"
        evidence["command_journal"] = str(journal)
        evidence["command_journal_sha256"] = file_hash(journal) if journal.exists() else None
        write_new_receipt(output_path, evidence)
    print("Loop-carried phi fault completed and disagreed on every chosen valid source result: " + str(output_path))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline_directory", type=pathlib.Path)
    execute(parser.parse_args().baseline_directory)
