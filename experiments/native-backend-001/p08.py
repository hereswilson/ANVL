"""Exact model-free replay bindings; identities are not semantic proofs."""
import copy
import json
import pathlib

from bridge import canonical, sha256
from batch_common import PLAN, fixtures, marker, start, finish, save
from native import ROOT, file_hash


def receipt(cell,blob,debug,context):
    return {"schema":"anvl-native-replay/1","id":cell["id"],"ssa_sha256":sha256(canonical(cell["ssa"])),
            "request_sha256":sha256(canonical(cell["request"])),"context":copy.deepcopy(context),
            "object_bytes":len(blob),"object_sha256":sha256(blob),"debug_sha256":sha256(debug),
            "provenance_sha256":sha256(marker(cell,context["target"]))}


def check(cell,blob,debug,context,record):
    if (not context.get("sdk") or not context.get("options") or context.get("target") not in PLAN["targets"]
        or not isinstance(blob,bytes) or not isinstance(debug,bytes)
        or marker(cell,context["target"]) not in blob
        or not all(token in debug for token in (b"DW_TAG_compile_unit",b"DW_TAG_subprogram"))):
        raise ValueError("missing provenance, debug or target/SDK context")
    if canonical(record) != canonical(receipt(cell,blob,debug,context)):
        raise ValueError("stale or malformed replay binding")


def read_bound_object(directory,row):
    values=[]
    for key in ("object","debug"):
        name=row[key]
        if not isinstance(name,str) or not name or pathlib.Path(name).is_absolute(): raise ValueError("invalid retained artifact path")
        path=(directory/name).resolve()
        if not path.is_relative_to(directory.resolve()): raise ValueError("retained artifact escaped campaign")
        value=path.read_bytes()
        if sha256(value) != row[key+"_sha256"]: raise ValueError("retained P05 artifact drift")
        values.append(value)
    if type(row["object_bytes"]) is not int or len(values[0]) != row["object_bytes"]: raise ValueError("retained object size")
    return tuple(values)


def run(tools,p05_result):
    path=pathlib.Path(p05_result["artifact"]).resolve()
    if not path.is_relative_to(ROOT/"target/native-backend-001") or file_hash(path) != p05_result["sha256"]:
        raise ValueError("P05 artifact path or binding")
    p05=json.loads(path.read_bytes())
    if p05["status"] != "passed": raise ValueError("P05 incomplete")
    report=start("P08",tools)
    cells={c["id"]:c for c in fixtures()}
    for row in p05["results"]:
        cell=cells[row["fixture"]]
        blob,debug=read_bound_object(path.parent,row)
        context={"target":row["target"],"options":[row["route"],row["level"]],"sdk":p05["sdk"]}
        record=receipt(cell,blob,debug,context)
        check(cell,blob,debug,context,record)
        detected=0
        bad_records=[]
        for key in ("request_sha256","ssa_sha256","object_sha256","debug_sha256","provenance_sha256"):
            bad=copy.deepcopy(record);bad.pop(key);bad_records.append(bad)
        bad=copy.deepcopy(record);bad["object_bytes"]=True;bad_records.append(bad)
        for key,value in (("sdk",{}),("options",["changed"]),("target",PLAN["targets"][(PLAN["targets"].index(row["target"])+1)%6])):
            bad=copy.deepcopy(record);bad["context"][key]=value;bad_records.append(bad)
        for bad in bad_records:
            try: check(cell,blob,debug,context,bad)
            except ValueError: detected+=1
            else: raise AssertionError("escaped replay mutation")
        for b,d in ((blob+b"changed",debug),(blob.replace(marker(cell,context["target"]),b"X"),debug),(blob,b"")):
            try: check(cell,b,d,context,record)
            except ValueError: detected+=1
            else: raise AssertionError("escaped artifact/provenance/debug loss")
        report["results"].append({"id":row["id"],"receipt":record,"rejected_controls":detected})
        save(tools,"P08",report)
    return finish("P08",tools,report)
