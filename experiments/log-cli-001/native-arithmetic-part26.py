"""Fixed unsigned arithmetic/PanicInfo experiment, not a production launcher."""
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

PLAN = HERE / "native-arithmetic-part26-plan.json"
PAYLOADS = {"Overflow", "DivideByZero", "InvalidShift"}


def equal(actual, expected, label):
    if canonical(actual) != canonical(expected):
        raise ValueError("arithmetic fixture mismatch: " + label)


def keys(value, expected):
    if not isinstance(value, dict):
        raise ValueError("JSON object required")
    equal(sorted(value), sorted(expected), "closed fields")


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate JSON key: " + key)
        result[key] = value
    return result


def read_json(path):
    if path.stat().st_size > 512 * 1024:
        raise ValueError("oversized experiment JSON")
    return json.loads(path.read_bytes(), object_pairs_hook=unique_object)


def qualified(value):
    if not isinstance(value, str) or re.fullmatch(r"[^\s:]+:[^\s:]+:sha256:[0-9a-f]{64}", value) is None:
        raise ValueError("invalid source-owner qualified identity")


def bound_file(path, digest, limit=4_194_304):
    if not isinstance(digest, str) or re.fullmatch(r"[0-9a-f]{64}", digest) is None:
        raise ValueError("invalid SHA256")
    if not path.is_file() or path.resolve(strict=True) != path or not 0 < path.stat().st_size <= limit:
        raise ValueError("file must be regular, nonempty, bounded and at its exact fixture path")
    equal(file_hash(path), digest, "bound file bytes: " + str(path))


def number(value, maximum, bits):
    if isinstance(value, str):
        value = {"max": maximum, "max_minus_1": maximum - 1, "max_minus_3": maximum - 3,
                 "bits": bits, "bits_minus_1": bits - 1}[value]
    if type(value) is not int or not 0 <= value < 2**64:
        raise ValueError("canonical full-u64 integer required")
    return value


def checked_fixture(directory):
    directory = directory.resolve(strict=True)
    root = (ROOT / "target/native-toolchain-tests").resolve(strict=True)
    if directory == root or not directory.is_relative_to(root) or not directory.is_dir():
        raise ValueError("fresh fixture directory must be under target/native-toolchain-tests")
    if (directory / "execution.json").exists() or (directory / "execution.json").is_symlink():
        raise ValueError("execution evidence already exists")
    plan = read_json(PLAN)
    manifest = read_json(directory / "fixture.json")
    keys(manifest, ["schema", "abi", "target", "fixtures"])
    equal(manifest["schema"], "anvl-native-arithmetic-experiment/1", "schema")
    equal(manifest["abi"], "anvl-private-native-scalar/1", "ABI")
    equal(manifest["target"], "x86_64-unknown-linux-gnu", "target")
    fixtures = manifest["fixtures"]
    if not isinstance(fixtures, list) or len(fixtures) != 4:
        raise ValueError("four source fixtures required")
    equal([fixture["type"] for fixture in fixtures], [width["type"] for width in plan["widths"]], "four frozen source types")
    prepared = []
    for fixture, width in zip(fixtures, plan["widths"]):
        keys(fixture, ["type", "bits", "max", "source", "source_sha256", "entry", "ssa_debug_sha256",
                       "panics", "observations", "invalid_rows", "artifacts"])
        for field in ("type", "bits", "max"):
            equal(fixture[field], width[field], field)
        bits, maximum = width["bits"], width["max"]
        equal(maximum, (1 << bits) - 1, "width maximum")
        source = plan["source_template"].replace("TY", width["type"])
        equal(fixture["source"], source, "frozen source template")
        equal(fixture["source_sha256"], hashlib.sha256(source.encode()).hexdigest(), "source hash")
        qualified(fixture["entry"])
        base = directory / width["type"]
        bound_file(base / "ssa-debug.txt", fixture["ssa_debug_sha256"])
        panics = fixture["panics"]
        if not isinstance(panics, list) or not 0 < len(panics) <= 8192:
            raise ValueError("bounded original panic table required")
        for panic in panics:
            keys(panic, ["definition", "node_owner", "node_ordinal", "payload"])
            qualified(panic["definition"])
            qualified(panic["node_owner"])
            equal(panic["definition"], fixture["entry"], "panic definition")
            if type(panic["node_ordinal"]) is not int or not 0 <= panic["node_ordinal"] < 2**64 or panic["payload"] not in PAYLOADS:
                raise ValueError("invalid original panic subject/payload")
        if len({canonical(panic) for panic in panics}) != len(panics):
            raise ValueError("duplicate original panic identity")
        observations = fixture["observations"]
        if not isinstance(observations, list) or len(observations) != len(plan["rows"]):
            raise ValueError("exact frozen observation count required")
        rows, outputs, outcomes = [], [], []
        for observation, expected in zip(observations, plan["rows"]):
            keys(observation, ["input_words", "expected_output_words", "expected_outcome", "source_reference_ssa_complete_fields_match"])
            equal(observation["source_reference_ssa_complete_fields_match"], True, "source/reference/SSA complete-field agreement")
            row = [number(expected[field], maximum, bits) for field in ("a", "b", "op")]
            equal(observation["input_words"], row, "independent numeric input")
            outcome = observation["expected_outcome"]
            if "return" in expected:
                value = number(expected["return"], maximum, bits)
                equal(outcome, {"kind": "return", "width_bits": bits, "value": value}, "independent return")
                output = [0, value, 0]
            else:
                keys(outcome, ["kind", "definition", "node_owner", "node_ordinal", "payload"])
                equal(outcome["kind"], "panic", "panic kind")
                equal(outcome["payload"], expected["panic"], "independent panic payload")
                identity = {key: outcome[key] for key in ("definition", "node_owner", "node_ordinal", "payload")}
                matches = [index for index, panic in enumerate(panics) if canonical(panic) == canonical(identity)]
                if len(matches) != 1:
                    raise ValueError("expected full PanicInfo must match one original artifact-owned slot")
                output = [1, matches[0], 0]
            equal(observation["expected_output_words"], output, "original artifact transport")
            rows.append(row)
            outputs.append(output)
            outcomes.append(outcome)
        invalid = [[0, 0, 256]]
        if bits < 64:
            invalid += [[maximum + 1, 0, 0], [0, maximum + 1, 0]]
        equal(fixture["invalid_rows"], invalid, "independent malformed input rows")
        rows += invalid
        outputs += [[2, 0, 0] for _ in invalid]
        outcomes += [{"kind": "invalid_invocation"} for _ in invalid]
        artifacts = fixture["artifacts"]
        names = ["o0", "o2"] + (["overflow-fault", "signed-fault", "panic-site-fault"] if width["type"] == "u64" else [])
        if not isinstance(artifacts, list) or len(artifacts) != len(names):
            raise ValueError("bounded artifact count required")
        equal(sorted(artifact["name"] for artifact in artifacts), sorted(names), "artifact names")
        for artifact in artifacts:
            keys(artifact, ["name", "level", "object", "ir_sha256", "object_sha256"])
            equal(artifact["level"], 0 if artifact["name"] == "o0" else 2, "optimization level")
            obj = base / artifact["name"] / "module.o"
            if not isinstance(artifact["object"], str) or pathlib.Path(artifact["object"]) != obj:
                raise ValueError("object must have its exact fixture/type/artifact path")
            bound_file(obj, artifact["object_sha256"])
            bound_file(obj.parent / "input.ll", artifact["ir_sha256"], 1_048_576)
        prepared.append((fixture, rows, outputs, outcomes))
    return directory, manifest, prepared


def resolve(words, fixture):
    status, value, reserved = words
    if reserved != 0:
        raise ValueError("nonzero reserved native result word")
    if status == 0 and value <= fixture["max"]:
        return {"kind": "return", "width_bits": fixture["bits"], "value": value}
    if status == 1 and value < len(fixture["panics"]):
        return {"kind": "panic", **fixture["panics"][value]}
    if status == 2 and value == 0:
        return {"kind": "invalid_invocation"}
    raise ValueError("noncanonical native result")


def execute(directory):
    directory, manifest, prepared = checked_fixture(directory)
    (ROOT / "target/native-backend-001").mkdir(parents=True, exist_ok=True)
    tools = NativeTools()
    evidence = {"schema": "anvl-native-arithmetic-results/1", "state": "running",
                "fixture": str(directory / "fixture.json"), "fixture_sha256": file_hash(directory / "fixture.json"),
                "plan_sha256": file_hash(PLAN), "abi": manifest["abi"], "target": manifest["target"],
                "sdk_pins": tools.pins, "caller_sha256": file_hash(HERE / "native-scalar-part25-runner.c"),
                "start_sha256": file_hash(OLD / "start.s"), "fixtures": [],
                "limits": "Test-only pinned SDK/bwrap/seccomp experiment. Source/reference/SSA complete-field agreement and original PanicInfo table trust the Rust producer; qualified identities and debug hashes are not independent provenance or canonical SSA. Mutants use only the original table. Part25 denial/framing evidence is reused, not rerun. No production containment/admission, accounting, native Windows, timing/capacity or LOG005 completion claim."}
    try:
        tools.c_object(HERE / "native-scalar-part25-runner.c", tools.directory / "runner.o", 0, "gnu11")
        tools.checked([tools.tools["as"], "--64", "-o", tools.directory / "start.o", OLD / "start.s"])
        for fixture, rows, outputs, outcomes in prepared:
            record = {"type": fixture["type"], "source_sha256": fixture["source_sha256"], "entry": fixture["entry"],
                      "ssa_debug_sha256": fixture["ssa_debug_sha256"], "original_panics": fixture["panics"],
                      "inputs": rows, "expected_output_words": outputs, "expected_outcomes": outcomes, "artifacts": []}
            evidence["fixtures"].append(record)
            data = b"".join(struct.pack("<QQQ", *row) for row in rows)
            expected_bytes = b"".join(struct.pack("<QQQ", *row) for row in outputs)
            for artifact in fixture["artifacts"]:
                name = artifact["name"]
                work = tools.directory / fixture["type"] / name
                work.mkdir(parents=True)
                probe = work / "probe"
                result = {**artifact, "executable": str(probe)}
                record["artifacts"].append(result)
                tools.link(pathlib.Path(artifact["object"]), probe)
                result["executable_sha256"] = file_hash(probe)
                headers = tools.checked([tools.tools["llvm-readobj"], "--file-headers", "--program-headers", probe])
                (work / "headers.txt").write_bytes(headers)
                with probe.open("rb") as stream:
                    header = stream.read(20)
                if len(header) != 20 or header[:6] != b"\x7fELF\x02\x01" or header[16:20] != bytes([2, 0, 62, 0]) or b"Format: elf64-x86-64" not in headers or b"PT_INTERP" in headers:
                    raise ValueError("unexpected static ELF64 x86-64 executable")
                code, stdout, stderr = tools.execute_bytes(probe, data, timeout=5)
                (work / "output.bin").write_bytes(stdout)
                (work / "stderr.bin").write_bytes(stderr)
                actual = [list(row) for row in struct.iter_unpack("<QQQ", stdout)] if len(stdout) == len(expected_bytes) else None
                result.update({"exit": code, "output": str(work / "output.bin"), "output_sha256": hashlib.sha256(stdout).hexdigest(),
                               "stderr": str(work / "stderr.bin"), "stderr_sha256": hashlib.sha256(stderr).hexdigest(),
                               "result_words": actual, "matches_original_words": stdout == expected_bytes})
                if code != 0 or stderr or actual is None:
                    raise ValueError(f"{fixture['type']}/{name} must complete all exact clean rows")
                resolved = [resolve(words, fixture) for words in actual]
                result["resolved_original_outcomes"] = resolved
                if name in ("o0", "o2"):
                    equal(actual, outputs, "all original transport words")
                    equal(resolved, outcomes, "all full original PanicInfo/return outcomes")
                else:
                    discriminator = [fixture["max"], 1, 8 if name == "signed-fault" else 0]
                    index = rows.index(discriminator)
                    if canonical(actual[index]) == canonical(outputs[index]) or canonical(resolved[index]) == canonical(outcomes[index]):
                        raise ValueError(name + " survived its intended discriminator")
                    if name == "panic-site-fault" and (resolved[index]["kind"] != "panic" or resolved[index]["payload"] != "Overflow"):
                        raise ValueError("panic-site control must retain a valid same-payload original index")
                    result.update({"fault_killed": True, "discriminator_index": index, "discriminator_words": discriminator})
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
    print("Four unsigned O0/O2 fixtures and three targeted O2 arithmetic/PanicInfo controls passed: " + str(directory / "execution.json"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture_directory", type=pathlib.Path)
    execute(parser.parse_args().fixture_directory)
