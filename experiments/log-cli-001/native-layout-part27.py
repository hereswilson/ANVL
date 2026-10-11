"""Checked-source compact layouts versus target probes, not ANVL execution."""
import argparse
import hashlib
import importlib.util
import pathlib
import struct

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OLD = ROOT / "experiments/native-backend-001"
PLAN = HERE / "native-layout-part27-plan.json"
KERNEL = ROOT / "examples/log-analysis/kernel.anvl"

# Reuse the prior experiment's strict JSON/hash checks and existing supervisor.
spec = importlib.util.spec_from_file_location("part26_helpers", HERE / "native-arithmetic-part26.py")
shared = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shared)
NativeTools, file_hash, canonical = shared.NativeTools, shared.file_hash, shared.canonical
write_new_receipt = shared.write_new_receipt
equal, keys, read_json, qualified, bound_file = shared.equal, shared.keys, shared.read_json, shared.qualified, shared.bound_file


def checked_fixture(directory):
    directory = directory.resolve(strict=True)
    root = (ROOT / "target/native-toolchain-tests").resolve(strict=True)
    if directory == root or not directory.is_relative_to(root) or not directory.is_dir():
        raise ValueError("fresh fixture directory must be under target/native-toolchain-tests")
    if (directory / "execution.json").exists() or (directory / "execution.json").is_symlink():
        raise ValueError("layout execution evidence already exists")
    plan = read_json(PLAN)
    fixture = read_json(directory / "fixture.json")
    keys(fixture, ["schema", "memory_version", "source", "source_sha256", "kernel_sha256", "entry",
                   "ssa_debug_sha256", "layouts", "artifacts"])
    equal(fixture["schema"], "anvl-native-layout-experiment/1", "layout schema")
    equal(fixture["memory_version"], plan["private_version"], "private memory version")
    kernel = KERNEL.read_bytes()
    kernel_text = kernel.decode("utf-8")
    if kernel_text.count("fn main(") != 1:
        raise ValueError("exactly one original kernel entry required")
    source = kernel_text.replace("fn main(", "fn decimal_entry(", 1) + "\n" + plan["grouping_entry"] + "\n" + plan["layout_roots"]
    equal(fixture["source"], source, "unchanged kernel plus frozen grouping/layout roots")
    equal(fixture["kernel_sha256"], hashlib.sha256(kernel).hexdigest(), "unchanged kernel bytes")
    equal(fixture["source_sha256"], hashlib.sha256(source.encode()).hexdigest(), "exact admitted source bytes")
    qualified(fixture["entry"])
    bound_file(directory / "ssa-debug.txt", fixture["ssa_debug_sha256"])
    layouts = fixture["layouts"]
    literals = plan["literal_layouts"]
    if not isinstance(layouts, list) or len(layouts) != 10 or len(literals) != 10:
        raise ValueError("ten exact layout roots required")
    values, labels = [], []
    for ordinal, (layout, literal) in enumerate(zip(layouts, literals)):
        keys(layout, ["name", "size", "alignment", "offsets", "stride", "llvm_type", "metadata_nodes", "definition"])
        for field in ("name", "size", "alignment", "offsets", "stride"):
            equal(layout[field], literal[field], "independent " + literal["name"] + " " + field)
        if not isinstance(layout["llvm_type"], str) or not 0 < len(layout["llvm_type"].encode()) <= 65536:
            raise ValueError("bounded informational LLVM type required")
        if type(layout["metadata_nodes"]) is not int or not 0 < layout["metadata_nodes"] <= 4096:
            raise ValueError("bounded canonical compact metadata count required")
        if ordinal < 5:
            qualified(layout["definition"])
        else:
            equal(layout["definition"], None, "array roots have no nominal definition")
        fields = [("size", literal["size"]), ("alignment", literal["alignment"])]
        fields += [("offset:" + str(index), value) for index, value in enumerate(literal["offsets"])]
        if literal["stride"] is not None:
            fields.append(("stride", literal["stride"]))
        for field, value in fields:
            if type(value) is not int or not 0 <= value < 2**64:
                raise ValueError("canonical literal layout word required")
            labels.append({"layout": literal["name"], "field": field})
            values.append(value)
    artifacts = fixture["artifacts"]
    names = ["o0", "o2", "widened-byte-fault", "packed-record-fault"]
    if not isinstance(artifacts, list) or len(artifacts) != 4:
        raise ValueError("four exact target-probe artifacts required")
    equal(sorted(artifact["name"] for artifact in artifacts), sorted(names), "target-probe identities")
    for artifact in artifacts:
        keys(artifact, ["name", "level", "object", "ir_sha256", "object_sha256"])
        equal(artifact["level"], 0 if artifact["name"] == "o0" else 2, "probe optimization level")
        obj = directory / artifact["name"] / "module.o"
        if not isinstance(artifact["object"], str) or pathlib.Path(artifact["object"]) != obj:
            raise ValueError("object must be the exact fixture/probe artifact path")
        bound_file(obj, artifact["object_sha256"])
        bound_file(obj.parent / "input.ll", artifact["ir_sha256"], 1_048_576)
    if not 0 < len(values) <= 4096:
        raise ValueError("bounded layout query count required")
    return directory, fixture, labels, values


def execute(directory):
    directory, fixture, labels, values = checked_fixture(directory)
    (ROOT / "target/native-backend-001").mkdir(parents=True, exist_ok=True)
    tools = NativeTools()
    rows = [[ordinal, 0, 0] for ordinal in range(len(values))]
    outputs = [[0, value, 0] for value in values]
    data = b"".join(struct.pack("<QQQ", *row) for row in rows)
    expected_bytes = b"".join(struct.pack("<QQQ", *row) for row in outputs)
    evidence = {"schema": "anvl-native-layout-results/1", "state": "running",
                "fixture": str(directory / "fixture.json"), "fixture_sha256": file_hash(directory / "fixture.json"),
                "plan_sha256": file_hash(PLAN), "kernel_sha256": fixture["kernel_sha256"],
                "source_sha256": fixture["source_sha256"], "entry": fixture["entry"],
                "ssa_debug_sha256": fixture["ssa_debug_sha256"], "memory_version": fixture["memory_version"],
                "layouts": fixture["layouts"], "query_labels": labels, "inputs": rows, "literal_outputs": outputs,
                "sdk_pins": tools.pins, "caller_sha256": file_hash(HERE / "native-scalar-part25-runner.c"),
                "start_sha256": file_hash(OLD / "start.s"), "artifacts": [],
                "limits": "Separate non-source LLVM target-layout probes, not ANVL source/native application execution, aggregate calls/mutation/copyback, runtime admission or logical-resource evidence. Checked source/context and nominal identities trust the Rust producer. ssa-debug.txt is only the admitted inspect_layouts collector's private partial debug snapshot, not whole/canonical SSA or independent provenance. Reused experimental SDK/caller/bwrap/seccomp ceilings; denial/framing qualification not rerun. No production containment, native Windows, performance/physical-memory, M3 or LOG005 completion claim."}
    try:
        tools.c_object(HERE / "native-scalar-part25-runner.c", tools.directory / "runner.o", 0, "gnu11")
        tools.checked([tools.tools["as"], "--64", "-o", tools.directory / "start.o", OLD / "start.s"])
        for artifact in fixture["artifacts"]:
            name = artifact["name"]
            work = tools.directory / name
            work.mkdir()
            probe = work / "probe"
            result = {**artifact, "executable": str(probe)}
            evidence["artifacts"].append(result)
            tools.link(pathlib.Path(artifact["object"]), probe)
            result["executable_sha256"] = file_hash(probe)
            headers = tools.checked([tools.tools["llvm-readobj"], "--file-headers", "--program-headers", probe])
            (work / "headers.txt").write_bytes(headers)
            result["headers"] = str(work / "headers.txt")
            result["headers_sha256"] = hashlib.sha256(headers).hexdigest()
            with probe.open("rb") as stream:
                header = stream.read(20)
            if len(header) != 20 or header[:6] != b"\x7fELF\x02\x01" or header[16:20] != bytes([2, 0, 62, 0]) or b"Format: elf64-x86-64" not in headers or b"PT_INTERP" in headers:
                raise ValueError("unexpected static ELF64 x86-64 layout probe")
            code, stdout, stderr = tools.execute_bytes(probe, data, timeout=5)
            (work / "output.bin").write_bytes(stdout)
            (work / "stderr.bin").write_bytes(stderr)
            actual = [list(row) for row in struct.iter_unpack("<QQQ", stdout)] if len(stdout) == len(expected_bytes) else None
            result.update({"exit": code, "output": str(work / "output.bin"), "output_sha256": hashlib.sha256(stdout).hexdigest(),
                           "stderr": str(work / "stderr.bin"), "stderr_sha256": hashlib.sha256(stderr).hexdigest(),
                           "result_words": actual, "matches_literals": stdout == expected_bytes})
            if code != 0 or stderr or actual is None:
                raise ValueError(name + " must complete every exact clean layout query")
            if any(words[0] != 0 or words[2] != 0 for words in actual):
                raise ValueError("layout faults must remain complete normal scalar observations")
            if name in ("o0", "o2"):
                equal(actual, outputs, "all independent literal layout observations")
            else:
                discriminators = [("ServiceKey", "size"), ("line", "size"), ("line", "alignment")] if name == "widened-byte-fault" else [("ServiceKey", "size"), ("ServiceKey", "alignment"), ("ServiceKey", "offset:1"), ("Group", "alignment")]
                disagreements = []
                for layout, field in discriminators:
                    index = labels.index({"layout": layout, "field": field})
                    if actual[index] == outputs[index]:
                        raise ValueError(name + " survived its independent " + layout + " " + field + " discriminator")
                    disagreements.append({"query": index, **labels[index], "expected": outputs[index], "actual": actual[index]})
                result.update({"fault_killed": True, "intended_disagreements": disagreements})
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
    print("Independent O0/O2 target layouts and widened/packed layout fault controls passed: " + str(directory / "execution.json"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture_directory", type=pathlib.Path)
    execute(parser.parse_args().fixture_directory)
