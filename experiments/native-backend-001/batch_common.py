"""Frozen batch inputs and reused native controller; no production interfaces."""
import importlib
import json
import pathlib
import struct

from bridge import canonical, sha256
from lower import lower, validate
from native import HERE, ROOT, file_hash

PLAN = json.loads((HERE/"batch-probes.json").read_bytes())


def fixtures():
    result=[]
    for spec in PLAN["fixtures"]:
        cell={key:spec[key] for key in ("id","kind","width")}
        for key in ("ssa","request","expected"):
            ref=spec[key]; path=(ROOT/ref["path"]).resolve()
            if not path.is_relative_to(HERE/"batch-fixtures") or file_hash(path) != ref["sha256"]:
                raise ValueError("missing, escaped or stale frozen batch input")
            cell[key]=json.loads(path.read_bytes())
            if sha256(canonical(cell[key])) != ref["origin"]["sha256"]:
                raise ValueError("batch snapshot differs from original canonical input")
        if cell["ssa"]["target_width"] != cell["width"] or cell["request"]["id"] != cell["id"]:
            raise ValueError("batch identity")
        if cell["kind"] == "scalar": validate(cell["ssa"])
        else: importlib.import_module("layout-lower").validate(cell["ssa"])
        if len(cell["expected"]) != len(cell["request"]["inputs"]): raise ValueError("batch observation count")
        cell["words"]=words(cell)
        result.append(cell)
    return result


def words(cell):
    if cell["kind"] == "layout":
        frame=importlib.import_module("test-layout-emission").frame
        blob=b"".join(frame(obs) for obs in cell["expected"])
        decoded=importlib.import_module("layout-native").decode(blob,cell["ssa"],cell["id"])
        result=[list(row) for row in struct.iter_unpack("<129Q",blob)]
    else:
        from native import decode
        result=[]
        for obs in cell["expected"]:
            outcome=obs["outcome"]
            if "panic" in outcome:
                p=outcome["panic"]
                value=(1<<63)|(p["node_ordinal"]<<8)|(1 if p["payload"] == "Overflow" else 2)
            else: value=int(outcome["return"]["value"])
            result.append([value])
        decoded=[decode(row[0],cell["ssa"],cell["id"]) for row in result]
    if canonical(decoded) != canonical(cell["expected"]): raise ValueError("non-complete batch wire observation")
    return result


def marker(cell,target):
    return b"ANVL-PROVENANCE-1:"+canonical({"id":cell["id"],"ssa_sha256":sha256(canonical(cell["ssa"])),
        "request_sha256":sha256(canonical(cell["request"])),"target":target,
        "subjects":[f["source_subjects"] for f in cell["ssa"]["functions"]]})


def object_identity(data):
    if not isinstance(data,bytes): raise ValueError("object bytes")
    if data.startswith(b"\x7fELF"):
        if len(data)<64 or data[4:7] != b"\x02\x01\x01" or struct.unpack_from("<H",data,16)[0] != 1:
            raise ValueError("unsupported ELF object")
        machine=struct.unpack_from("<H",data,18)[0]
        if machine in (62,183): return "ELF",machine
    elif data.startswith(b"\xcf\xfa\xed\xfe"):
        if len(data)<32 or struct.unpack_from("<I",data,12)[0] != 1: raise ValueError("unsupported Mach-O object")
        machine=struct.unpack_from("<I",data,4)[0]
        if machine in (16777223,16777228): return "MachO",machine
    elif len(data)>=20:
        machine,sections=struct.unpack_from("<HH",data)
        if machine in (34404,43620) and sections>0 and struct.unpack_from("<H",data,16)[0] == 0:
            return "COFF",machine
    raise ValueError("unsupported object identity")


def emit_ir(tools,cell,route,directory):
    emitter=lower if cell["kind"] == "scalar" else importlib.import_module("layout-emit").lower
    source=directory/("input.mlir" if route == "N01" else "input.ll" if route == "N02" else "input.c")
    source.write_text(emitter(cell["ssa"],route),encoding="utf-8")
    (directory/"verified-ssa.json").write_bytes(canonical(cell["ssa"]))
    if route == "N01":
        legal,ir=directory/"legal.mlir",directory/"input.ll"
        tools.checked([tools.tools["mlir-opt"],"--convert-arith-to-llvm","--convert-cf-to-llvm","--convert-func-to-llvm","--reconcile-unrealized-casts",source,"-o",legal])
        tools.checked([tools.tools["mlir-translate"],"--mlir-to-llvmir",legal,"-o",ir])
        return ir
    return source


def pins():
    paths=list(HERE.glob("*.py"))+list((HERE/"batch-fixtures").glob("*.json"))
    paths += [HERE/name for name in ("batch-probes.json","p04-plan.json","local-sdk.json","toolchain-runtime.json",
        "scalar-native-contract.json","layout-native-plan.json","layout-fixture-freeze.json","p03-layout-contract.json")]
    return {str(p.relative_to(ROOT)).replace("\\","/"):file_hash(p) for p in sorted(paths)}


def save(tools,name,report):
    if (tools.directory/"commands.json").exists(): report["commands_sha256"]=file_hash(tools.directory/"commands.json")
    (tools.directory/(name+".json")).write_bytes(canonical(report))


def start(name,tools):
    return {"schema":"anvl-native-"+name.lower()+"/1","status":"running","input_hashes":pins(),"results":[],"failures":[]}


def finish(name,tools,report):
    if pins() != report["input_hashes"]: raise ValueError("batch inputs changed during execution")
    report["status"]="failed" if report["failures"] else "passed"
    save(tools,name,report)
    if report["failures"]: raise AssertionError(f'{name}: {len(report["failures"])} retained failures at {tools.directory}')
    return {"status":"passed","artifact":str(tools.directory/(name+".json")),"sha256":file_hash(tools.directory/(name+".json"))}
