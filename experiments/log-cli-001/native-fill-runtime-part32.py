"""Private fill qualification and retained update relink; no ambient runtime."""
import argparse
import hashlib
import importlib.util
import pathlib
import struct
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
PLAN = HERE / "native-fill-runtime-part32-plan.json"
SOURCE = HERE / "native-fill-part32.s"
PROBE = HERE / "native-fill-part32-probe.c"
OBSERVER = HERE / "native-memory-part30-probe.s"
VERSION = "anvl-private-native-fill-runtime/1"
spec = importlib.util.spec_from_file_location("part32_copy", HERE / "native-memory-runtime-part30.py")
copy = importlib.util.module_from_spec(spec)
spec.loader.exec_module(copy)
aggregate = copy.aggregate
equal, read_json, file_hash = copy.equal, copy.read_json, copy.file_hash


def observe(tools, executable, rows):
    data = b"".join(struct.pack("<QQQ", *row) for row in rows)
    code, output, error = tools.execute_bytes(executable, data, timeout=5)
    words = [list(row) for row in struct.iter_unpack("<QQQ", output)] if len(output) == len(rows) * 24 else None
    return {"exit": code, "words": words, "stdout_sha256": hashlib.sha256(output).hexdigest(),
            "stderr_sha256": hashlib.sha256(error).hexdigest()}


def primitive(directory, candidate="A", controls=True):
    if candidate not in ("A", "B", "C"):
        raise ValueError("closed fill candidate required")
    directory = directory.resolve(strict=True)
    root = (ROOT / "target/native-toolchain-tests").resolve(strict=True)
    if directory == root or not directory.is_relative_to(root) or any(directory.iterdir()):
        raise ValueError("fresh private fill directory required")
    plan = read_json(PLAN)
    tools = copy.NativeTools()
    evidence = {"schema": "anvl-native-fill-primitive-results/1", "version": VERSION, "state": "running",
                "candidate": candidate, "plan_sha256": file_hash(PLAN), "helper_sha256": file_hash(SOURCE),
                "probe_sha256": file_hash(PROBE), "observer_sha256": file_hash(OBSERVER),
                "caller_sha256": file_hash(HERE / "native-scalar-part25-runner.c"),
                "start_sha256": file_hash(ROOT / "experiments/native-backend-001/start.s"),
                "controller_sha256": file_hash(pathlib.Path(__file__)), "sdk_pins": tools.pins,
                "controls": [], "limits": "Private Linux fill ABI/extents only; not arbitrary-pointer safety, app speed, accounting, native Windows or production support."}
    try:
        tools.c_object(HERE / "native-scalar-part25-runner.c", tools.directory / "runner.o", 0, "gnu11")
        tools.checked([tools.tools["as"], "--64", "-o", tools.directory / "start.o", ROOT / "experiments/native-backend-001/start.s"])
        observer_source = directory / "observer.s"
        observer_source.write_bytes(OBSERVER.read_bytes().replace(b"anvl_test_copy", b"anvl_test_fill").replace(b"call memcpy", b"call memset"))
        probe, observer, helper = [directory / name for name in ("probe.o", "observer.o", "helper.o")]
        tools.c_object(PROBE, probe, 0, "gnu11")
        tools.checked([tools.tools["as"], "--64", "-o", observer, observer_source])
        tools.checked([tools.tools["as"], "--64", "--defsym", "VARIANT=" + str("ABC".index(candidate)), "-o", helper, SOURCE])
        evidence["objects"] = {str(path): file_hash(path) for path in (probe, observer, helper)}
        headers = tools.checked([tools.tools["llvm-readobj"], "--symbols", "--relocations", "--hex-dump=.text", helper])
        (directory / "helper-headers.txt").write_bytes(headers)
        if b"STV_HIDDEN" not in headers or b"Name: memset" not in headers or b"Type: Function" not in headers or b"Relocations [\n]" not in headers:
            raise ValueError("closed hidden fill leaf without relocations required")
        evidence["text_sha256"] = hashlib.sha256(copy.section(helper.read_bytes(), b".text")).hexdigest()
        executable = directory / "probe"
        copy.link(tools, executable, probe, observer, helper)
        headers = tools.checked([tools.tools["llvm-readobj"], "--file-headers", "--program-headers", "--symbols", executable])
        (directory / "headers.txt").write_bytes(headers)
        evidence["guard"] = copy.guard(executable, headers, buffer="destination")
        evidence["executable_sha256"] = file_hash(executable)
        evidence["headers_sha256"] = hashlib.sha256(headers).hexdigest()
        rows = plan["probe_rows"] + plan["probe_invalid_rows"]
        expected = [[0, 0, 0] for _ in plan["probe_rows"]] + [[2, 0, 0] for _ in plan["probe_invalid_rows"]]
        evidence["normal"] = {"rows": rows, **observe(tools, executable, rows)}
        equal(evidence["normal"]["exit"], 0, "clean fill probe completion")
        equal(evidence["normal"]["stderr_sha256"], hashlib.sha256(b"").hexdigest(), "empty fill stderr")
        equal(evidence["normal"]["words"], expected, "independent byte/extent/return/ABI observations")
        if controls:
            text = SOURCE.read_text(encoding="utf-8")
            faults = {"extent-fault": ("    # fill-body", "    dec %rdx\n    # fill-body", [256, 7, 3], 1),
                      "byte-fault": ("    # fill-body", "    xor $1, %esi\n    # fill-body", [256, 7, 3], 1),
                      "return-fault": ("    # return", "    inc %r8\n    # return", [256, 7, 3], 4),
                      "register-fault": ("    # return", "    xor %rbx, %rbx\n    # return", [256, 7, 3], 8),
                      "df-fault": ("    # return", "    std\n    # return", [256, 7, 3], 16),
                      "overwrite-fault": ("    # fill-body", "    inc %rdx\n    # fill-body", [1179648, 7, 64], None)}
            for name, (old, replacement, row, bit) in faults.items():
                if text.count(old) != 1:
                    raise ValueError("one frozen fill control seam required")
                source, obj, guest = [directory / (name + suffix) for suffix in (".s", ".o", "")]
                source.write_text(text.replace(old, replacement), encoding="utf-8")
                tools.checked([tools.tools["as"], "--64", "--defsym", "VARIANT=" + str("ABC".index(candidate)), "-o", obj, source])
                copy.link(tools, guest, probe, observer, obj)
                result = {"name": name, "row": row, "source_sha256": file_hash(source),
                          "object_sha256": file_hash(obj), "executable_sha256": file_hash(guest)}
                if bit is None:
                    headers = tools.checked([tools.tools["llvm-readobj"], "--file-headers", "--program-headers", "--symbols", guest])
                    result["guard"] = copy.guard(guest, headers, buffer="destination")
                    (directory / (name + ".headers.txt")).write_bytes(headers)
                    result["guard"]["headers_sha256"] = hashlib.sha256(headers).hexdigest()
                result.update(observe(tools, guest, [row]))
                evidence["controls"].append(result)
                if bit is None:
                    if result["exit"] not in (-11, 139) or result["words"] is not None:
                        raise ValueError("guarded overwrite must access-fault before any output frame")
                    result["guard"]["access_fault_control"] = "killed"
                    evidence["guard"]["access_fault_control"] = "killed"
                elif result["exit"] != 0 or result["words"] != [[0, bit, 0]] or result["stderr_sha256"] != hashlib.sha256(b"").hexdigest():
                    raise ValueError("clean wrong fill control survived: " + name)
                result["fault_killed"] = True
        evidence["state"] = "passed" if controls else "probe_passed_without_controls"
    except Exception as error:
        evidence["state"] = "failed"
        evidence["error"] = str(error)
        raise
    finally:
        journal = tools.directory / "commands.json"
        evidence["command_journal"] = str(journal)
        evidence["command_journal_sha256"] = file_hash(journal) if journal.exists() else None
        aggregate.write_new_receipt(directory / "primitive.json", evidence)
    if not controls:
        print(candidate + " probe rows passed without controls; not qualified", flush=True)
        return None
    print(candidate + " fill rows and six controls passed: " + str(directory / "primitive.json"), flush=True)
    return qualified_runtime(directory)


def qualified_runtime(directory):
    directory = directory.resolve(strict=True)
    root = (ROOT / "target/native-toolchain-tests").resolve(strict=True)
    if directory == root or not directory.is_relative_to(root):
        raise ValueError("closed fill qualification directory required")
    receipt = directory / "primitive.json"
    evidence, plan = read_json(receipt), read_json(PLAN)
    aggregate.bound_file(receipt, file_hash(receipt))
    equal(evidence["schema"], "anvl-native-fill-primitive-results/1", "fill receipt schema")
    equal(evidence["state"], "passed", "fill qualification")
    equal(evidence["version"], VERSION, "fill version")
    if evidence["candidate"] not in ("A", "B", "C"):
        raise ValueError("closed fill candidate required")
    equal(evidence["plan_sha256"], file_hash(PLAN), "frozen fill plan")
    for key, path in (("helper_sha256", SOURCE), ("probe_sha256", PROBE), ("observer_sha256", OBSERVER),
                      ("caller_sha256", HERE / "native-scalar-part25-runner.c"), ("start_sha256", ROOT / "experiments/native-backend-001/start.s")):
        equal(evidence[key], file_hash(path), "qualified fill " + key)
    equal(evidence["normal"]["rows"], plan["probe_rows"] + plan["probe_invalid_rows"], "frozen fill rows")
    equal(evidence["normal"]["words"], [[0, 0, 0]] * len(plan["probe_rows"]) + [[2, 0, 0]] * len(plan["probe_invalid_rows"]), "all fill outcomes")
    equal(evidence["normal"]["exit"], 0, "fill normal exit")
    equal(evidence["normal"]["stderr_sha256"], hashlib.sha256(b"").hexdigest(), "fill stderr")
    names = ["extent-fault", "byte-fault", "return-fault", "register-fault", "df-fault", "overwrite-fault"]
    equal([item["name"] for item in evidence["controls"]], names, "six frozen fill faults")
    for item in evidence["controls"]:
        equal(item["fault_killed"], True, "fill fault killed")
    for guard in (evidence["guard"], evidence["controls"][-1]["guard"]):
        equal(guard["elf_page_boundary_verified"], True, "actual fill guard mapping")
        equal(guard["access_fault_control"], "killed", "actual overwrite fault")
    objects = {str(directory / name) for name in ("probe.o", "observer.o", "helper.o")}
    equal(sorted(evidence["objects"]), sorted(objects), "exact fill objects")
    for path, digest in evidence["objects"].items():
        aggregate.bound_file(pathlib.Path(path), digest)
    helper = directory / "helper.o"
    equal(hashlib.sha256(copy.section(helper.read_bytes(), b".text")).hexdigest(), evidence["text_sha256"], "bound fill instructions")
    symbols = copy.section(helper.read_bytes(), b".symtab")
    strings = copy.section(helper.read_bytes(), b".strtab")
    variants = [value for name, _, _, index, value, _ in struct.iter_unpack("<IBBHQQ", symbols)
                if strings[name:].split(b"\0", 1)[0] == b"VARIANT" and index == 0xFFF1]
    equal(variants, ["ABC".index(evidence["candidate"])], "actual assembled fill variant")
    return {"source": str(SOURCE), "source_sha256": evidence["helper_sha256"], "object": str(helper),
            "object_sha256": evidence["objects"][str(helper)], "version": VERSION, "candidate": evidence["candidate"],
            "qualification": str(receipt), "qualification_sha256": file_hash(receipt)}


def relink(directory, candidate="A"):
    plan = read_json(PLAN)
    for key in ("plan", "fixture", "storage", "failed_execution", "copy_primitive"):
        aggregate.bound_file(ROOT / plan["reuse"][key], plan["reuse"][key + "_sha256"])
    bundle = {"version": "anvl-private-native-copy-fill-runtime/1",
              "copy": copy.qualified_runtime((ROOT / plan["reuse"]["copy_primitive"]).parent),
              "fill": qualified_runtime(directory)}
    equal(bundle["fill"]["candidate"], candidate, "selected fill identity")
    aggregate.checked_runtime(bundle)
    spec = importlib.util.spec_from_file_location("part32_update", HERE / "native-update-part31.py")
    update = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(update)
    receipt = "execution-update-runtime-part32.json" if candidate == "A" else "execution-update-runtime-part32-C.json"
    update.execute((ROOT / plan["reuse"]["fixture"]).parent, private_runtime=bundle, receipt_name=receipt)
    for key in ("plan", "fixture", "storage", "failed_execution", "copy_primitive"):
        aggregate.bound_file(ROOT / plan["reuse"][key], plan["reuse"][key + "_sha256"])


def check_bindings(directory):
    plan = read_json(PLAN)
    bundle = {"version": "anvl-private-native-copy-fill-runtime/1",
              "copy": copy.qualified_runtime((ROOT / plan["reuse"]["copy_primitive"]).parent),
              "fill": qualified_runtime(directory)}
    if aggregate.checked_runtime(bundle) != (pathlib.Path(bundle["copy"]["object"]), pathlib.Path(bundle["fill"]["object"])):
        raise ValueError("two separately bound objects required")
    if aggregate.checked_runtime(bundle["copy"]) != pathlib.Path(bundle["copy"]["object"]):
        raise ValueError("unchanged single-copy binding required")
    controls = []
    for part in ("copy", "fill"):
        for field in ("source_sha256", "object_sha256", "qualification_sha256", "source", "object", "qualification", "version"):
            candidate = {**bundle, part: {**bundle[part]}}
            candidate[part][field] = "0" * 64 if field.endswith("sha256") else "absent-or-unqualified"
            try:
                aggregate.checked_runtime(candidate)
            except (ValueError, FileNotFoundError) as error:
                controls.append({"name": part + "-" + field, "rejected": True, "diagnostic": str(error)})
            else:
                raise ValueError("bad runtime binding admitted: " + part + "-" + field)
    candidate = {**bundle, "fill": {**bundle["fill"], "candidate": "Z"}}
    try:
        aggregate.checked_runtime(candidate)
    except ValueError as error:
        controls.append({"name": "unknown-fill-candidate", "rejected": True, "diagnostic": str(error)})
    else:
        raise ValueError("unknown fill candidate admitted")
    return controls


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertion-disabled replay is unsupported")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=pathlib.Path, nargs="?")
    parser.add_argument("--candidate", choices=("A", "B", "C"), default="A")
    parser.add_argument("--probe-only", action="store_true")
    parser.add_argument("--relink-only", action="store_true")
    parser.add_argument("--bindings-only", action="store_true")
    args = parser.parse_args()
    root = ROOT / "target/native-toolchain-tests"
    root.mkdir(parents=True, exist_ok=True)
    if args.bindings_only and (args.directory is None or args.relink_only or args.probe_only):
        parser.error("bindings-only requires an existing qualified directory")
    if args.relink_only and (args.directory is None or args.probe_only or args.candidate == "B"):
        parser.error("relink-only requires an existing baseline or selected-C directory")
    directory = args.directory or pathlib.Path(tempfile.mkdtemp(prefix="part32-fill-", dir=root))
    print("Fill directory: " + str(directory), flush=True)
    if args.bindings_only:
        import json
        controls = check_bindings(directory)
        print(json.dumps({"state": "passed", "binding_controls": controls}, sort_keys=True))
    elif args.relink_only:
        relink(directory, args.candidate)
    else:
        primitive(directory, args.candidate, not args.probe_only)
