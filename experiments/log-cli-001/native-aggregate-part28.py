"""Fixed source aggregate-read qualification; not application/runtime promotion."""
import argparse
import hashlib
import importlib.util
import pathlib
import re
import struct

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OLD = ROOT / "experiments/native-backend-001"
PLAN = HERE / "native-aggregate-part28-plan.json"
UPDATE_PLAN = HERE / "native-update-part31-plan.json"
CALLS_PLAN = HERE / "native-calls-part33-plan.json"
KERNEL = ROOT / "examples/log-analysis/kernel.anvl"

spec = importlib.util.spec_from_file_location("part26_helpers", HERE / "native-arithmetic-part26.py")
shared = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shared)
NativeTools, file_hash, canonical = shared.NativeTools, shared.file_hash, shared.canonical
write_new_receipt = shared.write_new_receipt
equal, keys, read_json, qualified, bound_file = shared.equal, shared.keys, shared.read_json, shared.qualified, shared.bound_file


def checked_fixture(directory, *, additional_fixtures=(), private_storage=None, receipt_name="execution.json", fixture_plan=PLAN):
    if fixture_plan == PLAN:
        allowed_receipts = ("execution.json", "execution-memory-part30.json")
    elif fixture_plan == UPDATE_PLAN and not additional_fixtures:
        allowed_receipts = ("execution-update-part31.json", "execution-update-runtime-part32.json", "execution-update-runtime-part32-C.json")
    elif fixture_plan == CALLS_PLAN and not additional_fixtures:
        allowed_receipts = ("execution-calls-part33.json",)
    else:
        raise ValueError("closed aggregate fixture plan required")
    if receipt_name not in allowed_receipts:
        raise ValueError("closed aggregate receipt name required")
    directory = directory.resolve(strict=True)
    root = (ROOT / "target/native-toolchain-tests").resolve(strict=True)
    if directory == root or not directory.is_relative_to(root) or not directory.is_dir():
        raise ValueError("fresh fixture directory must be under target/native-toolchain-tests")
    if (directory / receipt_name).exists() or (directory / receipt_name).is_symlink():
        raise ValueError("aggregate execution evidence already exists")
    plan = read_json(fixture_plan)
    expected_fixtures = plan["fixtures"] + list(additional_fixtures)
    expected_count = 10 if fixture_plan == UPDATE_PLAN else 6
    if len(plan["fixtures"]) != expected_count or len(additional_fixtures) > 1:
        raise ValueError("exact frozen fixtures and bounded private extension required")
    manifest = read_json(directory / "fixture.json")
    keys(manifest, ["schema", "abi", "target", "kernel_sha256", "fixtures"])
    equal(manifest["schema"], "anvl-native-aggregate-experiment/1", "aggregate schema")
    equal(manifest["abi"], "anvl-private-native-scalar/1", "private scalar ABI")
    equal(manifest["target"], "x86_64-unknown-linux-gnu", "target")
    kernel = KERNEL.read_bytes()
    equal(manifest["kernel_sha256"], hashlib.sha256(kernel).hexdigest(), "unchanged kernel bytes")
    kernel_text = kernel.decode("utf-8")
    if kernel_text.count("fn frame_chunk(") != 1:
        raise ValueError("one exact kernel declaration boundary required")
    declarations = kernel_text.split("fn frame_chunk(", 1)[0]
    fixtures = manifest["fixtures"]
    if not isinstance(fixtures, list) or len(fixtures) != len(expected_fixtures):
        raise ValueError("exact frozen aggregate fixture count required")
    equal([fixture["name"] for fixture in fixtures], [fixture["name"] for fixture in expected_fixtures], "frozen fixture order")
    if private_storage is not None:
        equal(private_storage["manifest"]["fixture_sha256"], file_hash(directory / "fixture.json"), "private storage fixture binding")
    prepared = []
    for fixture, expected in zip(fixtures, expected_fixtures):
        keys(fixture, ["name", "bits", "max", "source", "source_sha256", "entry", "ssa_debug_sha256",
                       "panics", "observations", "invalid_rows", "artifacts"])
        for field in ("name", "bits", "max"):
            equal(fixture[field], expected[field], field)
        equal(fixture["max"], (1 << fixture["bits"]) - 1, "result width maximum")
        source = (declarations + "\n" if expected.get("kernel_declarations", False) else "") + expected["source"]
        equal(fixture["source"], source, "exact frozen source/declarations")
        equal(fixture["source_sha256"], hashlib.sha256(source.encode()).hexdigest(), "source hash")
        qualified(fixture["entry"])
        base = directory / fixture["name"]
        bound_file(base / "ssa-debug.txt", fixture["ssa_debug_sha256"])
        panics = fixture["panics"]
        if not isinstance(panics, list) or len(panics) > 8192:
            raise ValueError("bounded original panic table required")
        if fixture["name"] == "record":
            equal(panics, [], "record has no original panic sites")
        overflow_names = ("loop", "swap") if fixture_plan == PLAN else ("all_bytes", "update_loop", "distinct_versions")
        allowed_payloads = {"Bounds", "Overflow", "DivideByZero"} if fixture_plan == CALLS_PLAN else ({"Bounds", "Overflow"} if fixture["name"] in overflow_names else {"Bounds"})
        for panic in panics:
            keys(panic, ["definition", "node_owner", "node_ordinal", "payload"])
            qualified(panic["definition"])
            qualified(panic["node_owner"])
            equal(panic["definition"], panic["node_owner"] if fixture_plan == CALLS_PLAN else fixture["entry"], "original panic definition")
            if not isinstance(panic["payload"], str) or panic["payload"] not in allowed_payloads:
                raise ValueError("unexpected original panic payload for " + fixture["name"])
            if type(panic["node_ordinal"]) is not int or not 0 <= panic["node_ordinal"] < 2**64:
                raise ValueError("canonical source node ordinal required")
        if len({canonical(panic) for panic in panics}) != len(panics):
            raise ValueError("duplicate original PanicInfo identity")
        observations = fixture["observations"]
        if not isinstance(observations, list) or len(observations) != len(expected["rows"]):
            raise ValueError("exact frozen observation count required")
        rows, outputs, outcomes = [], [], []
        for observation, literal in zip(observations, expected["rows"]):
            keys(observation, ["input_words", "expected_output_words", "expected_outcome", "source_reference_ssa_complete_fields_match"])
            equal(observation["source_reference_ssa_complete_fields_match"], True, "source/reference/SSA complete-field agreement")
            equal(observation["input_words"], literal["input"], "independent literal inputs")
            outcome = observation["expected_outcome"]
            if "return" in literal:
                equal(outcome, {"kind": "return", "width_bits": fixture["bits"], "value": literal["return"]}, "independent literal return")
                output = [0, literal["return"], 0]
            else:
                keys(outcome, ["kind", "definition", "node_owner", "node_ordinal", "payload"])
                equal(outcome["kind"], "panic", "panic outcome kind")
                equal(outcome["payload"], literal["panic"], "independent panic payload")
                identity = {key: outcome[key] for key in ("definition", "node_owner", "node_ordinal", "payload")}
                slots = [index for index, panic in enumerate(panics) if canonical(panic) == canonical(identity)]
                if len(slots) != 1:
                    raise ValueError("full source PanicInfo must match exactly one original artifact slot")
                output = [1, slots[0], 0]
            equal(observation["expected_output_words"], output, "original transport words")
            rows.append(literal["input"])
            outputs.append(output)
            outcomes.append(outcome)
        equal(fixture["invalid_rows"], expected["invalid"], "unfiltered frozen invalid rows")
        rows += expected["invalid"]
        outputs += [[2, 0, 0] for _ in expected["invalid"]]
        outcomes += [{"kind": "invalid_invocation"} for _ in expected["invalid"]]
        if not 0 < len(rows) <= 4096 or any(len(row) != 3 or any(type(word) is not int or not 0 <= word < 2**64 for word in row) for row in rows + outputs):
            raise ValueError("bounded canonical full-u64 transport required")
        artifacts = fixture["artifacts"]
        names = ["o0", "o2"] + expected["faults"]
        if "panic_copyback_probe" in expected:
            names += ["panic-copyback-probe-o0", "panic-copyback-probe-o2"] + expected["panic_copyback_probe"]["faults"]
        if not isinstance(artifacts, list) or len(artifacts) != len(names):
            raise ValueError("bounded exact artifact count required")
        equal(sorted(artifact["name"] for artifact in artifacts), sorted(names), "frozen artifact identities")
        for artifact in artifacts:
            keys(artifact, ["name", "level", "object", "ir_sha256", "object_sha256"])
            equal(artifact["level"], 0 if artifact["name"] in ("o0", "panic-copyback-probe-o0") else 2, "artifact level")
            obj = base / artifact["name"] / "module.o"
            if not isinstance(artifact["object"], str) or pathlib.Path(artifact["object"]) != obj:
                raise ValueError("object must be at its exact fixture/name/artifact path")
            bound_file(obj, artifact["object_sha256"])
            bound_file(obj.parent / "input.ll", artifact["ir_sha256"], 1_048_576)
        prepared.append((fixture, rows, outputs, outcomes))
    return directory, manifest, prepared


def checked_runtime(runtime):
    if isinstance(runtime, dict) and runtime.get("version") == "anvl-private-native-copy-fill-runtime/1":
        keys(runtime, ["version", "copy", "fill"])
        if not isinstance(runtime["copy"], dict) or runtime["copy"].get("version") != "anvl-private-native-memory-runtime/1":
            raise ValueError("combined runtime requires the unchanged qualified copy")
        copy_object = checked_runtime(runtime["copy"])
        spec = importlib.util.spec_from_file_location("part32_fill_binding", HERE / "native-fill-runtime-part32.py")
        fill = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(fill)
        keys(runtime["fill"], ["source", "source_sha256", "object", "object_sha256", "version", "candidate", "qualification", "qualification_sha256"])
        candidate = runtime["fill"]
        obj = pathlib.Path(candidate["object"])
        if pathlib.Path(candidate["qualification"]) != obj.parent / "primitive.json" or obj.name != "helper.o":
            raise ValueError("exact fill object and qualification required")
        qualified_fill = fill.qualified_runtime(obj.parent)
        equal(candidate, qualified_fill, "separate qualified fill binding")
        return (copy_object, obj)
    keys(runtime, ["source", "source_sha256", "object", "object_sha256", "version", "qualification", "qualification_sha256"])
    equal(runtime["version"], "anvl-private-native-memory-runtime/1", "closed private runtime")
    source, obj, receipt = [pathlib.Path(runtime[key]) for key in ("source", "object", "qualification")]
    if source != HERE / "native-memory-part30.s":
        raise ValueError("only exact private copy source permitted")
    root = (ROOT / "target/native-toolchain-tests").resolve(strict=True)
    if obj.name != "helper.o" or obj.parent == root or not obj.parent.is_relative_to(root) or receipt != obj.parent / "primitive.json":
        raise ValueError("only exact qualified primitive object permitted")
    for path, digest in ((source, runtime["source_sha256"]), (obj, runtime["object_sha256"]), (receipt, runtime["qualification_sha256"])):
        bound_file(path, digest)
    evidence = read_json(receipt)
    equal(evidence["schema"], "anvl-native-memory-primitive-results/1", "private qualification schema")
    equal(evidence["state"], "passed", "private helper qualified")
    equal(evidence["version"], runtime["version"], "qualified runtime version")
    equal(evidence["helper_sha256"], runtime["source_sha256"], "qualified source bytes")
    equal(evidence["objects"][str(obj)], runtime["object_sha256"], "qualified object bytes")
    return obj


def execute(directory, *, additional_fixtures=(), private_storage=None, receipt_name="execution.json", private_runtime=None, fixture_plan=PLAN):
    fill_receipts = ("execution-update-runtime-part32.json", "execution-update-runtime-part32-C.json", "execution-calls-part33.json")
    if (receipt_name in ("execution-memory-part30.json", "execution-update-part31.json", *fill_receipts)) != (private_runtime is not None):
        raise ValueError("private memory relink requires its exact qualified runtime and separate receipt")
    combined = isinstance(private_runtime, dict) and private_runtime.get("version") == "anvl-private-native-copy-fill-runtime/1"
    if (receipt_name in fill_receipts) != combined:
        raise ValueError("combined copy/fill runtime requires its exact part32 receipt")
    if combined:
        expected_candidate = "C" if receipt_name in ("execution-update-runtime-part32-C.json", "execution-calls-part33.json") else "A"
        if not isinstance(private_runtime.get("fill"), dict) or private_runtime["fill"].get("candidate") != expected_candidate:
            raise ValueError("exact fill candidate/receipt pairing required")
    if fixture_plan == UPDATE_PLAN:
        if private_storage is None:
            raise ValueError("update execution requires its validated private storage binding")
        equal(private_storage["plan"], str(UPDATE_PLAN), "exact update storage plan")
        equal(private_storage["plan_sha256"], file_hash(UPDATE_PLAN), "update storage plan bytes")
    if fixture_plan == CALLS_PLAN:
        equal(receipt_name, "execution-calls-part33.json", "exact private calls receipt")
        equal(combined, True, "private calls use qualified copy/fill")
    if private_runtime is not None:
        checked_runtime(private_runtime)
    directory, manifest, prepared = checked_fixture(directory, additional_fixtures=additional_fixtures, private_storage=private_storage, receipt_name=receipt_name, fixture_plan=fixture_plan)
    (ROOT / "target/native-backend-001").mkdir(parents=True, exist_ok=True)
    tools = NativeTools()
    evidence = {"schema": "anvl-native-aggregate-results/1", "state": "running",
                "fixture": str(directory / "fixture.json"), "fixture_sha256": file_hash(directory / "fixture.json"),
                "plan_sha256": file_hash(fixture_plan), "kernel_sha256": manifest["kernel_sha256"],
                "abi": manifest["abi"], "target": manifest["target"], "sdk_pins": tools.pins,
                "caller_sha256": file_hash(HERE / "native-scalar-part25-runner.c"), "start_sha256": file_hash(OLD / "start.s"),
                "fixtures": [], "limits": "Restricted source aggregate construction/projection/read and edge transport with scalar entry words. Not aggregate entry/call/mutation/copyback, host or grouping-application execution. Original source/reference/SSA full-field agreement and PanicInfo trust the Rust producer; debug hashes/qualified identities are not canonical SSA or independent provenance. Existing test-only SDK/caller/bwrap/seccomp ceilings reused; denial/framing not repeated. No production execution/admission/accounting, physical-stack safety, native Windows, speed/capacity or LOG005 completion claim. Required memory libcalls are reported, never supplied by this helper."}
    if private_storage is not None:
        evidence["private_storage"] = private_storage
    if fixture_plan == UPDATE_PLAN:
        evidence["plan"] = str(UPDATE_PLAN)
        evidence["limits"] = evidence["limits"].replace("Restricted source aggregate construction/projection/read and edge transport", "Restricted source array update/snapshot and aggregate edge transport").replace("Not aggregate entry/call/mutation/copyback", "Not aggregate entry/call/copyback")
        evidence["limits"] += " The unsupported Unit-element update source remains a preserved plan negative, not native-positive coverage. O(n) update copies remain; no copy elision or lifetime/cost qualification."
    if fixture_plan == CALLS_PLAN:
        evidence["plan"] = str(CALLS_PLAN)
        evidence["limits"] = "Private nonrecursive calls, compact aggregate arguments/results and ordered inout using scalar external entry. Probe artifacts are explicit test-only observations of checked-call output fields before branching, not ANVL catch semantics. Exact panic identity comes from the original source/reference/SSA producer, not independent canonical provenance. Existing test containment reused; no host/app execution, physical peak, production accounting, performance, native Windows or LOG005 claim. Unknown required memory libcalls still fail closed."
    if private_runtime is not None:
        evidence["private_runtime"] = private_runtime
        evidence["limits"] = evidence["limits"].replace("Required memory libcalls are reported, never supplied by this helper.",
                                                       "Unknown required memory libcalls still fail closed.")
        evidence["limits"] += " Part30 supplies only its explicitly qualified hidden static copy leaf; no ambient runtime. Primitive qualification does not establish arbitrary-pointer safety or fastest copying."
        if combined:
            evidence["limits"] = evidence["limits"].replace("Part30 supplies only its explicitly qualified hidden static copy leaf", "Part32 supplies separately qualified hidden static copy and fill leaves")
    try:
        tools.c_object(HERE / "native-scalar-part25-runner.c", tools.directory / "runner.o", 0, "gnu11")
        tools.checked([tools.tools["as"], "--64", "-o", tools.directory / "start.o", OLD / "start.s"])
        for fixture, rows, outputs, outcomes in prepared:
            record = {"name": fixture["name"], "source_sha256": fixture["source_sha256"], "entry": fixture["entry"],
                      "ssa_debug_sha256": fixture["ssa_debug_sha256"], "original_panics": fixture["panics"],
                      "inputs": rows, "expected_output_words": outputs, "expected_outcomes": outcomes, "artifacts": []}
            evidence["fixtures"].append(record)
            data = b"".join(struct.pack("<QQQ", *row) for row in rows)
            expected_bytes = b"".join(struct.pack("<QQQ", *row) for row in outputs)
            for artifact in fixture["artifacts"]:
                name = artifact["name"]
                work = tools.directory / fixture["name"] / name
                work.mkdir(parents=True)
                probe = work / "probe"
                result = {**artifact, "executable": str(probe)}
                record["artifacts"].append(result)
                try:
                    bound_file(pathlib.Path(artifact["object"]), artifact["object_sha256"])
                    if private_runtime is None:
                        tools.link(pathlib.Path(artifact["object"]), probe)
                    else:
                        helper = checked_runtime(private_runtime)
                        helpers = helper if isinstance(helper, tuple) else (helper,)
                        tools.checked([tools.tools["ld"], "-m", "elf_x86_64", "-static", "--build-id=none", "-z", "noexecstack",
                                       "-e", "_start", "-o", probe, tools.directory / "runner.o", tools.directory / "start.o",
                                       pathlib.Path(artifact["object"]), *helpers])
                except RuntimeError as error:
                    diagnostic = str(error).partition("\n")[2]
                    helpers = sorted(set(re.findall(r"(?:undefined reference to|undefined symbol:)[^\n]*\b(memcpy|memmove|memset|bzero)\b", diagnostic)))
                    if helpers:
                        evidence["memory_runtime_requirement"] = helpers
                        raise RuntimeError("Aggregate link requires existing memory runtime helper(s): " + ", ".join(helpers) + "; no helper invented. " + str(error)) from error
                    raise
                result["executable_sha256"] = file_hash(probe)
                headers = tools.checked([tools.tools["llvm-readobj"], "--file-headers", "--program-headers", probe])
                (work / "headers.txt").write_bytes(headers)
                result.update({"headers": str(work / "headers.txt"), "headers_sha256": hashlib.sha256(headers).hexdigest()})
                with probe.open("rb") as stream:
                    header = stream.read(20)
                if len(header) != 20 or header[:6] != b"\x7fELF\x02\x01" or header[16:20] != bytes([2, 0, 62, 0]) or b"Format: elf64-x86-64" not in headers or b"PT_INTERP" in headers:
                    raise ValueError("unexpected static ELF64 x86-64 aggregate executable")
                code, stdout, stderr = tools.execute_bytes(probe, data, timeout=5)
                (work / "output.bin").write_bytes(stdout)
                (work / "stderr.bin").write_bytes(stderr)
                actual = [list(row) for row in struct.iter_unpack("<QQQ", stdout)] if len(stdout) == len(expected_bytes) else None
                result.update({"exit": code, "output": str(work / "output.bin"), "output_sha256": hashlib.sha256(stdout).hexdigest(),
                               "stderr": str(work / "stderr.bin"), "stderr_sha256": hashlib.sha256(stderr).hexdigest(),
                               "result_words": actual, "matches_original_words": stdout == expected_bytes})
                if code != 0 or stderr or actual is None:
                    raise ValueError(f"{fixture['name']}/{name} must complete every exact clean row")
                observer = "copyback-probe" in name or name in ("panic-scalar-copyback-fault", "panic-aggregate-copyback-fault")
                # Test-only checksums are u64 transport, not source-return u8 values.
                if not observer:
                    resolved = [shared.resolve(words, fixture) for words in actual]
                    result["resolved_original_outcomes"] = resolved
                if observer:
                    literal = next(f for f in read_json(CALLS_PLAN)["fixtures"] if f["name"] == fixture["name"])["panic_copyback_probe"]
                    probe_outputs = [[0, literal["return"], 0]] * len(fixture["observations"]) + [[2, 0, 0]] * len(fixture["invalid_rows"])
                    result["test_only_output_observer"] = True
                    result["observer_expected_words"] = probe_outputs
                    if "copyback-probe" in name:
                        equal(actual, probe_outputs, "literal aggregate/scalar outputs on normal and panic edges")
                    else:
                        index = rows.index(literal["input"])
                        wrong = 7 if name == "panic-scalar-copyback-fault" else 14
                        equal(actual[index], [0, wrong, 0], "exact wrong panic copyback")
                        result.update({"fault_killed": True, "discriminator_index": index, "discriminator_words": literal["input"]})
                elif name == "panic-owner-fault":
                    index = rows.index([5, 1, 0])
                    equal(resolved[index]["kind"], "panic", "wrong-owner fault remains a panic")
                    equal(resolved[index]["payload"], outcomes[index]["payload"], "wrong-owner fault keeps payload")
                    equal(resolved[index]["definition"], fixture["entry"], "wrong entry owner instead of leaf")
                    if canonical(resolved[index]) == canonical(outcomes[index]):
                        raise ValueError("wrong original panic owner survived")
                    result.update({"fault_killed": True, "discriminator_index": index, "discriminator_words": [5, 1, 0]})
                elif name in ("o0", "o2"):
                    equal(actual, outputs, "all independent literal transport words")
                    equal(resolved, outcomes, "all full original source outcomes")
                else:
                    discriminator = {"bounds-fault": [5, 9, 3], "element-fault": [5, 9, 0], "narrow-fault": [255, 0, 1], "snapshot-fault": [37, 2, 0],
                                     "update-snapshot-fault": [5, 0, 9], "update-store-fault": [5, 3, 9], "update-tag-fault": [5, 0, 9],
                                     "normal-copyback-fault": [5,9,0], "aggregate-copyback-fault": [5,0,9]}[name]
                    index = rows.index(discriminator)
                    if canonical(actual[index]) == canonical(outputs[index]) or canonical(resolved[index]) == canonical(outcomes[index]):
                        raise ValueError(name + " survived its intended independent discriminator")
                    if name == "bounds-fault":
                        if resolved[index]["kind"] != "return":
                            raise ValueError("bounds fault must return through a safely selected address")
                    else:
                        wrong = {"element-fault": 9, "narrow-fault": 127, "snapshot-fault": 7,
                                 "update-snapshot-fault": 9, "update-store-fault": 0, "update-tag-fault": 1,
                                 "normal-copyback-fault": 0, "aggregate-copyback-fault": 5}[name]
                        equal(actual[index], [0, wrong, 0], "exact wrong element/narrow observation")
                        equal(resolved[index], {"kind": "return", "width_bits": fixture["bits"], "value": wrong}, "exact wrong resolved return")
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
        write_new_receipt(directory / receipt_name, evidence)
    faults = sum(artifact["name"].endswith("-fault") for fixture, _, _, _ in prepared for artifact in fixture["artifacts"])
    slice_name = "private-calls" if fixture_plan == CALLS_PLAN else ("array-update" if fixture_plan == UPDATE_PLAN else "aggregate-read")
    print(f"{len(prepared)} {slice_name} O0/O2 source fixtures and {faults} targeted faults passed: " + str(directory / receipt_name))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture_directory", type=pathlib.Path)
    parser.add_argument("--private-calls", action="store_true")
    args = parser.parse_args()
    if args.private_calls:
        bundle = read_json(ROOT / "target/native-toolchain-tests/part31-source-01/execution-update-runtime-part32-C.json")["private_runtime"]
        execute(args.fixture_directory, fixture_plan=CALLS_PLAN, receipt_name="execution-calls-part33.json", private_runtime=bundle)
    else:
        execute(args.fixture_directory)
