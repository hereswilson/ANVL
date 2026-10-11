"""Bounded private copy qualification; no ambient runtime or production permit."""
import argparse
import hashlib
import importlib.util
import pathlib
import re
import struct
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
PLAN = HERE / "native-memory-runtime-part30-plan.json"
spec = importlib.util.spec_from_file_location("aggregate_helpers", HERE / "native-aggregate-part28.py")
aggregate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(aggregate)
NativeTools, equal, read_json, file_hash = aggregate.NativeTools, aggregate.equal, aggregate.read_json, aggregate.file_hash


def elf(data):
    if len(data) < 64 or data[:6] != b"\x7fELF\x02\x01" or data[18:20] != b"\x3e\x00":
        raise ValueError("bounded ELF64 little-endian x86-64 artifact required")
    return data


def section(data, name):
    data = elf(data)
    offset = struct.unpack_from("<Q", data, 40)[0]
    width, count, strings = struct.unpack_from("<HHH", data, 58)
    if width != 64 or not 0 < count <= 4096 or strings >= count or offset + width * count > len(data):
        raise ValueError("closed ELF section table required")
    headers = [struct.unpack_from("<IIQQQQIIQQ", data, offset + i * width) for i in range(count)]
    names = headers[strings]
    table = data[names[4]:names[4] + names[5]]
    found = [header for header in headers if table[header[0]:].split(b"\0", 1)[0] == name]
    if len(found) != 1 or found[0][4] + found[0][5] > len(data):
        raise ValueError("one exact bounded section required")
    return data[found[0][4]:found[0][4] + found[0][5]]


def guard(executable, headers, *, buffer="source"):
    if buffer not in ("source", "destination"):
        raise ValueError("closed guard buffer required")
    data = elf(executable.read_bytes())
    if data[16:18] != b"\x02\x00":
        raise ValueError("static executable kind required")
    symbols = []
    for block in headers.decode("utf-8").split("Symbol {")[1:]:
        block = block.split("}", 1)[0]
        if re.search(r"(?m)^\s*Name: " + buffer + r"(?:\s|\()", block):
            address = re.search(r"(?m)^\s*Value: (0x[0-9A-Fa-f]+)", block)
            size = re.search(r"(?m)^\s*Size: ([0-9]+)", block)
            if address is None or size is None:
                raise ValueError("source symbol address/extent required")
            symbols.append((int(address[1], 16), int(size[1])))
    if len(symbols) != 1:
        raise ValueError("one independent source buffer symbol required")
    address, size = symbols[0]
    equal(size, 1_179_648, "full Group source extent")
    if address % 4096 or (address + size) % 4096:
        raise ValueError("source extent must be page aligned")
    offset = struct.unpack_from("<Q", data, 32)[0]
    width, count = struct.unpack_from("<HH", data, 54)
    if width != 56 or not 0 < count <= 64 or offset + count * width > len(data):
        raise ValueError("closed ELF program headers required")
    programs = [struct.unpack_from("<IIQQQQQQ", data, offset + i * width) for i in range(count)]
    if any(program[0] == 3 for program in programs):
        raise ValueError("no dynamic interpreter permitted")
    stacks = [program for program in programs if program[0] == 0x6474E551]
    if len(stacks) != 1 or stacks[0][1] & 1:
        raise ValueError("one nonexecutecutable GNU stack required")
    end = address + size
    loads = [(program[3] & ~4095, (program[3] + program[6] + 4095) & ~4095)
             for program in programs if program[0] == 1]
    if not any(start <= address and mapped_end == end for start, mapped_end in loads):
        raise ValueError("source must end at its actual mapped extent")
    if any(start <= end < mapped_end for start, mapped_end in loads):
        raise ValueError("next source page must have no ELF mapping")
    return {buffer + "_address": address, buffer + "_bytes": size, "guard_address": end,
            "elf_page_boundary_verified": True, "access_fault_control": "pending"}


def link(tools, executable, probe, observer, helper):
    tools.checked([tools.tools["ld"], "-m", "elf_x86_64", "-static", "--build-id=none", "-z", "noexecstack",
                   "-e", "_start", "-o", executable, tools.directory / "runner.o", tools.directory / "start.o",
                   probe, observer, helper])


def primitive(directory):
    directory = directory.resolve(strict=True)
    root = (ROOT / "target/native-toolchain-tests").resolve(strict=True)
    if directory == root or not directory.is_relative_to(root) or not directory.is_dir() or any(directory.iterdir()):
        raise ValueError("fresh private primitive directory under target/native-toolchain-tests required")
    plan = read_json(PLAN)
    tools = NativeTools()
    helper_source = HERE / "native-memory-part30.s"
    probe_source = HERE / "native-memory-part30-probe.c"
    observer_source = HERE / "native-memory-part30-probe.s"
    helper_bytes = helper_source.read_bytes()
    (directory / "helper.s").write_bytes(helper_bytes)
    evidence = {"schema": "anvl-native-memory-primitive-results/1", "state": "running",
                "version": plan["private_copy_contract"]["version"], "controller_sha256": file_hash(pathlib.Path(__file__)),
                "plan_sha256": file_hash(PLAN), "helper_sha256": hashlib.sha256(helper_bytes).hexdigest(),
                "probe_sha256": file_hash(probe_source), "observer_sha256": file_hash(observer_source),
                "caller_sha256": file_hash(HERE / "native-scalar-part25-runner.c"),
                "start_sha256": file_hash(ROOT / "experiments/native-backend-001/start.s"),
                "sdk_pins": tools.pins, "controls": [],
                "limits": "Private target copy primitive only. Probe oracle trusts bound independent C/assembly and toolchain. Static extents and actual over-read control qualify this guard, not arbitrary addresses, partial overlap, production artifact admission/accounting/containment, native Windows or speed."}
    try:
        tools.c_object(HERE / "native-scalar-part25-runner.c", tools.directory / "runner.o", 0, "gnu11")
        tools.checked([tools.tools["as"], "--64", "-o", tools.directory / "start.o", ROOT / "experiments/native-backend-001/start.s"])
        probe, observer, helper = [directory / name for name in ("probe.o", "observer.o", "helper.o")]
        tools.c_object(probe_source, probe, 0, "gnu11")
        for source, output in ((observer_source, observer), (directory / "helper.s", helper)):
            tools.checked([tools.tools["as"], "--64", "-o", output, source])
        evidence["objects"] = {str(path): file_hash(path) for path in (probe, observer, helper)}
        helper_headers = tools.checked([tools.tools["llvm-readobj"], "--symbols", "--relocations", "--hex-dump=.text", helper])
        (directory / "helper-headers.txt").write_bytes(helper_headers)
        evidence["helper_headers_sha256"] = hashlib.sha256(helper_headers).hexdigest()
        if b"STV_HIDDEN" not in helper_headers or b"Name: memcpy" not in helper_headers or b"Type: Function" not in helper_headers:
            raise ValueError("hidden memcpy function symbol required")
        executable = directory / "probe"
        link(tools, executable, probe, observer, helper)
        headers = tools.checked([tools.tools["llvm-readobj"], "--file-headers", "--program-headers", "--symbols", executable])
        (directory / "headers.txt").write_bytes(headers)
        evidence["headers_sha256"] = hashlib.sha256(headers).hexdigest()
        evidence["executable_sha256"] = file_hash(executable)
        evidence["guard"] = guard(executable, headers)
        rows = plan["probe_rows"] + plan["probe_invalid_rows"]
        expected = [[0, 0, 0] for _ in plan["probe_rows"]] + [[2, 0, 0] for _ in plan["probe_invalid_rows"]]
        data = b"".join(struct.pack("<QQQ", *row) for row in rows)
        code, stdout, stderr = tools.execute_bytes(executable, data, timeout=5)
        (directory / "output.bin").write_bytes(stdout)
        (directory / "stderr.bin").write_bytes(stderr)
        words = [list(row) for row in struct.iter_unpack("<QQQ", stdout)] if len(stdout) == len(expected) * 24 else None
        evidence["normal"] = {"rows": rows, "expected_words": expected, "actual_words": words, "exit": code,
                              "stdout_sha256": hashlib.sha256(stdout).hexdigest(), "stderr_sha256": hashlib.sha256(stderr).hexdigest()}
        if code != 0 or stderr or words != expected:
            raise ValueError("private copy primitive fails independent byte/extent/return/ABI/DF observations")
        # Supplement execution with an exact conventional leaf instruction check.
        equal(section(helper.read_bytes(), b".text").hex(), "4889f84889d1fcf3a4c3", "copy leaf instruction bytes")
        text = helper_bytes.decode("utf-8")
        mutations = {
            "extent-fault": ("    rep movsb", "    dec %rcx\n    rep movsb", [256, 3, 0], 1),
            "return-fault": ("    ret", "    inc %rax\n    ret", [256, 3, 0], 4),
            "register-fault": ("    ret", "    xor %rbx, %rbx\n    ret", [256, 3, 0], 8),
            "df-fault": ("    ret", "    std\n    ret", [256, 3, 0], 16),
            "overread-fault": ("    rep movsb", "    inc %rcx\n    rep movsb", [1_179_648, 0, 2], None),
        }
        for name, (old, replacement, row, bit) in mutations.items():
            if text.count(old) != 1:
                raise ValueError("one frozen control seam required: " + name)
            source, obj, guest = [directory / (name + suffix) for suffix in (".s", ".o", "")]
            source.write_text(text.replace(old, replacement), encoding="utf-8")
            tools.checked([tools.tools["as"], "--64", "-o", obj, source])
            link(tools, guest, probe, observer, obj)
            mutant_guard = None
            if bit is None:
                mutant_headers = tools.checked([tools.tools["llvm-readobj"], "--file-headers", "--program-headers", "--symbols", guest])
                (directory / (name + ".headers.txt")).write_bytes(mutant_headers)
                mutant_guard = guard(guest, mutant_headers)
                mutant_guard["headers_sha256"] = hashlib.sha256(mutant_headers).hexdigest()
            code, output, error = tools.execute_bytes(guest, struct.pack("<QQQ", *row), timeout=5)
            (directory / (name + ".output.bin")).write_bytes(output)
            (directory / (name + ".stderr.bin")).write_bytes(error)
            observed = list(struct.unpack("<QQQ", output)) if len(output) == 24 else None
            record = {"name": name, "row": row, "source_sha256": file_hash(source), "object_sha256": file_hash(obj),
                      "executable_sha256": file_hash(guest), "exit": code, "words": observed,
                      "stdout_sha256": hashlib.sha256(output).hexdigest(), "stderr_sha256": hashlib.sha256(error).hexdigest()}
            evidence["controls"].append(record)
            if bit is None:
                if code not in (-11, 139) or output:
                    raise ValueError("guarded over-read must fail with access fault before any result frame")
                mutant_guard["access_fault_control"] = "killed"
                record["guard"] = mutant_guard
                evidence["guard"]["access_fault_control"] = "killed"
            elif code != 0 or error or observed is None or observed[0] != 0 or observed[2] != 0 or not observed[1] & bit:
                raise ValueError("clean wrong-result primitive control survived: " + name)
            record["fault_killed"] = True
        evidence["state"] = "passed"
    except Exception as error:
        evidence["state"] = "failed"
        evidence["error"] = str(error)
        raise
    finally:
        journal = tools.directory / "commands.json"
        evidence["command_journal"] = str(journal)
        evidence["command_journal_sha256"] = file_hash(journal) if journal.exists() else None
        aggregate.write_new_receipt(directory / "primitive.json", evidence)
    return qualified_runtime(directory)


def qualified_runtime(directory):
    directory = directory.resolve(strict=True)
    root = (ROOT / "target/native-toolchain-tests").resolve(strict=True)
    if directory == root or not directory.is_relative_to(root):
        raise ValueError("closed private qualification directory required")
    receipt = directory / "primitive.json"
    evidence, plan = read_json(receipt), read_json(PLAN)
    equal(evidence["schema"], "anvl-native-memory-primitive-results/1", "primitive receipt schema")
    equal(evidence["state"], "passed", "primitive qualification")
    equal(evidence["version"], "anvl-private-native-memory-runtime/1", "closed memory runtime version")
    equal(evidence["plan_sha256"], file_hash(PLAN), "frozen primitive plan")
    for key, source in (("helper_sha256", HERE / "native-memory-part30.s"),
                        ("probe_sha256", HERE / "native-memory-part30-probe.c"),
                        ("observer_sha256", HERE / "native-memory-part30-probe.s"),
                        ("caller_sha256", HERE / "native-scalar-part25-runner.c"),
                        ("start_sha256", ROOT / "experiments/native-backend-001/start.s")):
        equal(evidence[key], file_hash(source), "current qualified " + key)
    rows = plan["probe_rows"] + plan["probe_invalid_rows"]
    expected = [[0, 0, 0] for _ in plan["probe_rows"]] + [[2, 0, 0] for _ in plan["probe_invalid_rows"]]
    equal(evidence["normal"]["rows"], rows, "all frozen primitive rows")
    equal(evidence["normal"]["actual_words"], expected, "all independently expected primitive outcomes")
    equal(evidence["normal"]["exit"], 0, "clean primitive completion")
    equal(evidence["normal"]["stderr_sha256"], hashlib.sha256(b"").hexdigest(), "empty primitive stderr")
    equal([item["name"] for item in evidence["controls"]],
          ["extent-fault", "return-fault", "register-fault", "df-fault", "overread-fault"], "all frozen primitive controls")
    for item in evidence["controls"]:
        equal(item["fault_killed"], True, "primitive fault killed")
    for checked_guard in (evidence["guard"], evidence["controls"][-1]["guard"]):
        equal(checked_guard["elf_page_boundary_verified"], True, "actual linked guard mapping")
        equal(checked_guard["access_fault_control"], "killed", "guard access fault observed")
    for path, digest in evidence["objects"].items():
        obj = pathlib.Path(path)
        if obj.parent != directory or obj.name not in ("probe.o", "observer.o", "helper.o"):
            raise ValueError("only exact primitive objects permitted")
        aggregate.bound_file(obj, digest)
    equal(len(evidence["objects"]), 3, "three bound primitive objects")
    helper = directory / "helper.o"
    equal(section(helper.read_bytes(), b".text").hex(), "4889f84889d1fcf3a4c3", "qualified copy instructions")
    return {"source": str(HERE / "native-memory-part30.s"), "source_sha256": evidence["helper_sha256"],
            "object": str(helper), "object_sha256": evidence["objects"][str(helper)],
            "version": evidence["version"], "qualification": str(receipt), "qualification_sha256": file_hash(receipt)}


def relink(directory):
    # Pure controller extension does not invalidate the unchanged machine-code
    # primitive; its dated controller identity remains in primitive.json.
    runtime = qualified_runtime(directory)
    plan = read_json(PLAN)
    for key in ("fixture", "storage", "failed_execution"):
        aggregate.bound_file(ROOT / plan["reuse"][key], plan["reuse"][key + "_sha256"])
    spec = importlib.util.spec_from_file_location("storage_helpers", HERE / "native-memory-part29.py")
    storage = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(storage)
    fixture_directory = (ROOT / plan["reuse"]["fixture"]).parent
    controls = []
    cases = {
        "stale-object": {**runtime, "object_sha256": "0" * 64},
        "stale-source": {**runtime, "source_sha256": "0" * 64},
        "stale-qualification": {**runtime, "qualification_sha256": "0" * 64},
        "unknown-runtime": {**runtime, "version": "unqualified-memmove/1"},
        "missing-helper": {**runtime, "object": str(pathlib.Path(runtime["object"]).parent / "absent" / "helper.o"),
                           "qualification": str(pathlib.Path(runtime["object"]).parent / "absent" / "primitive.json")},
    }
    for name, candidate in cases.items():
        try:
            aggregate.checked_runtime(candidate)
        except (ValueError, FileNotFoundError) as error:
            controls.append({"name": name, "rejected": True, "diagnostic": str(error)})
        else:
            raise ValueError("bad private runtime binding admitted: " + name)
    for name, kwargs in (("original-receipt-overwrite", {}), ("unknown-receipt", {"receipt_name": "alternate.json"})):
        try:
            aggregate.checked_fixture(fixture_directory, **kwargs)
        except ValueError as error:
            controls.append({"name": name, "rejected": True, "diagnostic": str(error)})
        else:
            raise ValueError("closed receipt control survived: " + name)
    fixture_directory, additional, private_storage = storage.checked_storage(fixture_directory, receipt_name="execution-memory-part30.json")
    private_storage["runtime_plan"] = str(PLAN)
    private_storage["runtime_plan_sha256"] = file_hash(PLAN)
    private_storage["runtime_binding_controls"] = controls
    private_storage["relink_controllers"] = {str(path): file_hash(path) for path in
                                           (pathlib.Path(__file__), HERE / "native-aggregate-part28.py", HERE / "native-memory-part29.py")}
    aggregate.execute(fixture_directory, additional_fixtures=additional, private_storage=private_storage,
                      receipt_name="execution-memory-part30.json", private_runtime=runtime)
    for key in ("fixture", "storage", "failed_execution"):
        aggregate.bound_file(ROOT / plan["reuse"][key], plan["reuse"][key + "_sha256"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("primitive_directory", type=pathlib.Path, nargs="?")
    parser.add_argument("--primitive-only", action="store_true")
    parser.add_argument("--relink-only", action="store_true")
    args = parser.parse_args()
    if args.primitive_only and args.relink_only:
        parser.error("choose primitive-only or relink-only")
    if args.relink_only and args.primitive_directory is None:
        parser.error("relink requires an existing qualified primitive directory")
    if args.primitive_directory is None:
        args.primitive_directory = pathlib.Path(tempfile.mkdtemp(prefix="part30-primitive-", dir=ROOT / "target/native-toolchain-tests"))
    print("Private primitive directory: " + str(args.primitive_directory.resolve()), flush=True)
    if not args.relink_only:
        primitive(args.primitive_directory)
        print("Private copy primitive and five controls passed: " + str(args.primitive_directory / "primitive.json"))
    if not args.primitive_only:
        relink(args.primitive_directory)
