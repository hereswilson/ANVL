"""Fixed source-native correctness experiment; not a production guest launcher."""
import argparse
import hashlib
import json
import pathlib
import re
import struct
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OLD = ROOT / "experiments/native-backend-001"
sys.path.insert(0, str(OLD))
from native import NativeTools, file_hash, write_new_receipt  # noqa: E402
from bridge import canonical  # noqa: E402

PLAN = HERE / "native-scalar-execution-part25-plan.json"
DEBUG_LIMIT = "Private exact debug snapshot only, not portable canonical SSA serialization or independent producer proof."


def equal(actual, expected, label):
    if canonical(actual) != canonical(expected):
        raise ValueError("fixture mismatch: " + label)


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate JSON key: " + key)
        result[key] = value
    return result


def read_json(path):
    data = path.read_bytes()
    if len(data) > 65536:
        raise ValueError("oversized experiment JSON")
    return json.loads(data, object_pairs_hook=unique_object)


def digest(value):
    if not isinstance(value, str) or re.fullmatch(r"[0-9a-f]{64}", value) is None:
        raise ValueError("invalid SHA256 identity")
    return value


def checked_fixture(directory):
    directory = directory.resolve(strict=True)
    root = (ROOT / "target/native-toolchain-tests").resolve(strict=True)
    if directory == root or not directory.is_relative_to(root) or not directory.is_dir():
        raise ValueError("fixture directory must be under target/native-toolchain-tests")
    if (directory / "execution.json").exists() or (directory / "execution.json").is_symlink():
        raise ValueError("execution evidence already exists; use a fresh fixture")
    plan = read_json(PLAN)
    workload = plan["workload"]
    fixture = read_json(directory / "fixture.json")
    equal(sorted(fixture), sorted([
        "schema", "source", "source_sha256", "entry", "ssa_debug_sha256", "ssa_debug_limit",
        "abi", "target", "observations", "invalid_rows", "invalid_output", "artifacts",
    ]), "manifest fields")
    equal(fixture["schema"], "anvl-native-scalar-execution-experiment/1", "schema")
    equal(fixture["abi"], "anvl-private-native-scalar/1", "ABI")
    equal(fixture["target"], "x86_64-unknown-linux-gnu", "target")
    equal(fixture["source"], workload["source"], "frozen source")
    equal(digest(fixture["source_sha256"]), hashlib.sha256(workload["source"].encode()).hexdigest(), "source hash")
    if not isinstance(fixture["entry"], str) or re.fullmatch(r"[^\s:]+:[^\s:]+:sha256:[0-9a-f]{64}", fixture["entry"]) is None:
        raise ValueError("invalid qualified source-owner entry identity")
    equal(fixture["ssa_debug_limit"], DEBUG_LIMIT, "debug provenance limit")
    equal(digest(fixture["ssa_debug_sha256"]), file_hash(directory / "ssa-debug.txt"), "private debug snapshot hash")
    equal(fixture["invalid_rows"], workload["invalid_rows"], "invalid rows")
    equal(fixture["invalid_output"], workload["literal_invalid_output"], "invalid output")
    expected_observations = [
        {"input_words": words, "literal_output": output,
         "source_reference_ssa_complete_fields_match": True, "complete": True,
         "invalid": None, "limit": None, "host_events": [], "allocation_events": [], "inout_outputs": []}
        for words, output in zip(workload["valid_rows"], workload["literal_valid_outputs"])
    ]
    equal(fixture["observations"], expected_observations, "exact complete observation fields/count")
    artifacts = fixture["artifacts"]
    if not isinstance(artifacts, list) or len(artifacts) != 4:
        raise ValueError("four named artifacts required")
    equal(sorted(artifact["name"] for artifact in artifacts), ["bool-fault", "branch-fault", "o0", "o2"], "artifact identities")
    for artifact in artifacts:
        name = artifact["name"]
        equal(sorted(artifact), ["ir_sha256", "level", "name", "object", "object_sha256"], "artifact fields")
        equal(artifact["level"], 0 if name == "o0" else 2, "optimization level")
        obj = directory / name / "module.o"
        if not isinstance(artifact["object"], str) or pathlib.Path(artifact["object"]) != obj or obj.resolve(strict=True) != obj:
            raise ValueError("object must be the exact fixture artifact path")
        equal(digest(artifact["object_sha256"]), file_hash(obj), "object hash")
        equal(digest(artifact["ir_sha256"]), file_hash(directory / name / "input.ll"), "input.ll hash")
    rows = workload["valid_rows"] + workload["invalid_rows"]
    outputs = workload["literal_valid_outputs"] + [workload["literal_invalid_output"]] * len(workload["invalid_rows"])
    if len(rows) != 6 or len(outputs) != 6 or any(len(row) != 3 or any(type(word) is not int or not 0 <= word < 2**64 for word in row) for row in rows + outputs):
        raise ValueError("frozen six-row full-u64 transport required")
    return directory, fixture, artifacts, rows, outputs


def execute(directory):
    directory, fixture, artifacts, rows, outputs = checked_fixture(directory)
    (ROOT / "target/native-backend-001").mkdir(parents=True, exist_ok=True)
    tools = NativeTools()
    data = b"".join(struct.pack("<QQQ", *row) for row in rows)
    expected = b"".join(struct.pack("<QQQ", *row) for row in outputs)
    evidence = {
        "schema": "anvl-native-scalar-execution-results/1", "state": "running",
        "fixture": str(directory / "fixture.json"), "fixture_sha256": file_hash(directory / "fixture.json"),
        "plan_sha256": file_hash(PLAN), "source_sha256": fixture["source_sha256"],
        "entry": fixture["entry"], "entry_limit": "Source-owner identity from trusted Rust producer, not independent provenance.",
        "ssa_debug_sha256": fixture["ssa_debug_sha256"], "ssa_debug_limit": DEBUG_LIMIT,
        "abi": fixture["abi"], "target": fixture["target"], "inputs": rows, "literal_outputs": outputs,
        "sdk_pins": tools.pins, "caller_sha256": file_hash(HERE / "native-scalar-part25-runner.c"),
        "start_sha256": file_hash(OLD / "start.s"), "artifacts": [],
        "limits": "Test-only bwrap/seccomp and pinned SDK experiment; no production containment qualification, logical-resource accounting, PanicInfo support, or latency/capacity claim. Native outputs are compared against frozen literals and trusted producer full-field reference/SSA checks, not an independent SSA serialization proof.",
    }
    try:
        tools.c_object(HERE / "native-scalar-part25-runner.c", tools.directory / "runner.o", 0, "gnu11")
        tools.checked([tools.tools["as"], "--64", "-o", tools.directory / "start.o", OLD / "start.s"])
        for artifact in artifacts:
            name = artifact["name"]
            work = tools.directory / name
            work.mkdir()
            probe = work / "probe"
            tools.link(pathlib.Path(artifact["object"]), probe)
            headers = tools.checked([tools.tools["llvm-readobj"], "--file-headers", "--program-headers", probe])
            (work / "headers.txt").write_bytes(headers)
            with probe.open("rb") as stream:
                header = stream.read(20)
            if len(header) != 20 or header[:6] != b"\x7fELF\x02\x01" or header[16:20] != bytes([2, 0, 62, 0]) or b"Format: elf64-x86-64" not in headers or b"PT_INTERP" in headers:
                raise ValueError("unexpected static x86-64 executable")
            code, stdout, stderr = tools.execute_bytes(probe, data, timeout=5)
            (work / "output.bin").write_bytes(stdout)
            (work / "stderr.bin").write_bytes(stderr)
            result = {**artifact, "executable": str(probe), "executable_sha256": file_hash(probe),
                      "output": str(work / "output.bin"), "output_sha256": hashlib.sha256(stdout).hexdigest(),
                      "exit": code, "stderr_sha256": hashlib.sha256(stderr).hexdigest(),
                      "result_words": [list(row) for row in struct.iter_unpack("<QQQ", stdout)] if len(stdout) == len(expected) else None,
                      "matches_literals": stdout == expected, "controls": []}
            evidence["artifacts"].append(result)
            if code != 0 or stderr or len(stdout) != len(expected):
                raise ValueError(name + " did not complete exactly six clean output rows")
            if name in ("o0", "o2"):
                if stdout != expected:
                    raise ValueError(name + " disagrees with frozen literal outputs")
                for mode in ("o", "s", "f", "m"):
                    denial_code, denial_out, denial_err = tools.execute_bytes(probe, b"", mode=mode, timeout=5)
                    result["controls"].append({"mode": mode, "exit": denial_code, "stdout_bytes": len(denial_out), "stderr_bytes": len(denial_err)})
                    if denial_code != 0 or denial_out or denial_err:
                        raise ValueError(name + " syscall denial control failed: " + mode)
                truncated_code, truncated_out, truncated_err = tools.execute_bytes(probe, data[:23], timeout=5)
                result["controls"].append({"mode": "truncated-row", "exit": truncated_code, "stdout_bytes": len(truncated_out), "stderr_bytes": len(truncated_err)})
                if truncated_code != 2 or truncated_out or truncated_err:
                    raise ValueError(name + " truncated-row control failed")
            else:
                selected = slice(0, 4 * 24) if name == "branch-fault" else slice(4 * 24, 6 * 24)
                if stdout[selected] == expected[selected]:
                    raise ValueError(name + " survived its intended literal oracle")
                result["fault_killed"] = True
        evidence["state"] = "passed"
    except Exception as error:
        evidence["state"] = "failed"
        evidence["error"] = str(error)
        raise
    finally:
        journal = tools.directory / "commands.json"
        evidence["command_journal"] = str(journal)
        evidence["command_journal_sha256"] = file_hash(journal) if journal.exists() else None
        write_new_receipt(directory / "execution.json", evidence)
    print("O0/O2 literal outputs, branch/bool fault controls and syscall/framing controls passed: " + str(directory / "execution.json"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture_directory", type=pathlib.Path)
    execute(parser.parse_args().fixture_directory)
