"""Actual frozen SSA admission, adversarial cases and independent layout math."""
import copy
import importlib.util
import json
import pathlib
import subprocess
import sys

from bridge import canonical, sha256
from layout import CONTRACT, request
from native import HERE, file_hash

spec = importlib.util.spec_from_file_location("layout_lower", HERE/"layout-lower.py")
lower = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lower)


def main():
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    producer = pathlib.Path(sys.argv[1]).resolve(strict=True)
    freeze = json.loads((HERE/"layout-fixture-freeze.json").read_bytes())
    for path,digest in freeze["input_hashes"].items(): assert file_hash(HERE/path) == digest, path
    assert file_hash(producer) in freeze["producer_sha256"].values()
    samples = {}
    for case in CONTRACT["cases"]:
        for width in (32,64):
            sent = request(case,width)
            received = json.loads(subprocess.run([str(producer)],input=canonical(sent),capture_output=True,check=True,timeout=60).stdout)
            cell = next(c for c in freeze["cells"] if (c["id"],c["width"]) == (case["id"],width))
            assert sha256(canonical(received["ssa"])) == cell["ssa_sha256"]
            assert received["fixture_sha256"] == cell["fixture_sha256"]
            lower.validate(received["ssa"])
            samples[case["id"],width] = received["ssa"]
    faults = (
        ("usize-add","schema"),("usize-add","width"),("usize-add","extra"),
        ("usize-add","name"),("usize-add","duplicate_name"),("usize-add","function_count"),
        ("usize-add","subject"),("usize-add","site_owner"),("usize-add","site_boolean"),
        ("usize-add","duplicate_site"),("usize-add","affine"),("usize-add","duplicate_value"),
        ("usize-add","large_id"),("usize-add","boolean_id"),("usize-add","missing_operand"),
        ("usize-add","forward_operand"),("usize-add","wrong_operand_type"),
        ("usize-add","unchecked_effect"),("usize-add","unsupported_operator"),
        ("usize-add","instruction_attribute"),("usize-add","missing_instruction_subject"),
        ("usize-add","edge_projection"),("usize-add","edge_arity"),("usize-add","duplicate_edge"),
        ("usize-add","cyclic_cfg"),("usize-add","unreachable_cfg"),("usize-add","wrong_return"),
        ("record-project","duplicate_ordinal"),("record-project","boolean_ordinal"),
        ("record-project","record_definition"),("record-project","field_bound"),
        ("record-project","record_shape"),("array-index","index_type"),
        ("array-index","array_length"),("mixed-tuple","tuple_arity"),
        ("nested-tuple","constant_boolean"),("nested-tuple","constant_range"),
        ("mixed-tuple","deep_type"),("usize-add","unsupported_type"))
    for width in (32,64):
        for case,fault in faults:
            bad = copy.deepcopy(samples[case,width])
            fn = bad["functions"][0]
            block = fn["blocks"][0]
            inst = block["instructions"][0]
            op = inst["operation"]
            if fault == "schema": bad["schema"] = "wrong"
            elif fault == "width": bad["target_width"] = True
            elif fault == "extra": bad["layout"] = "packed"
            elif fault == "name": bad["names"][bad["entry"]] = "injected();"
            elif fault == "duplicate_name": bad["names"]["f"*64] = "main"
            elif fault == "function_count": bad["functions"].append(copy.deepcopy(fn))
            elif fault == "subject": fn["subject"] = "0"*64
            elif fault == "site_owner": fn["source_subjects"][0]["definition"] = "0"*64
            elif fault == "site_boolean": fn["source_subjects"][0]["node_ordinal"] = False
            elif fault == "duplicate_site": fn["source_subjects"].append(copy.deepcopy(fn["source_subjects"][0]))
            elif fault == "affine": inst["results"][0]["ownership"] = "affine"
            elif fault == "duplicate_value": inst["results"][0]["id"] = 0
            elif fault == "large_id": inst["results"][0]["id"] = 128
            elif fault == "boolean_id": op["arguments"][0] = False
            elif fault == "missing_operand": op["arguments"][0] = 127
            elif fault == "forward_operand": op["arguments"][0] = inst["results"][0]["id"]
            elif fault == "wrong_operand_type": block["parameters"][0]["type"] = "u8"; fn["parameters"][0] = "u8"
            elif fault == "unchecked_effect": fn["effects"] = []
            elif fault == "unsupported_operator": op["operator"] = "multiply"
            elif fault == "instruction_attribute": inst["nsw"] = True
            elif fault == "missing_instruction_subject": inst["subject"] = None
            elif fault == "edge_projection": block["terminator"]["success"]["arguments"][0]["kind"] = "checked_panic"
            elif fault == "edge_arity": block["terminator"]["success"]["arguments"].clear()
            elif fault == "duplicate_edge": block["terminator"]["panic"]["id"] = block["terminator"]["success"]["id"]
            elif fault == "cyclic_cfg": block["terminator"]["success"]["target"] = 0
            elif fault == "unreachable_cfg": extra=copy.deepcopy(fn["blocks"][1]); extra["id"]=3; extra["parameters"][0]["id"]=6; extra["terminator"]["value"]=6; fn["blocks"].append(extra)
            elif fault == "wrong_return": fn["blocks"][1]["terminator"]["value"] = 4
            elif fault == "duplicate_ordinal": op["field_ordinals"] = [0,0,1]
            elif fault == "boolean_ordinal": op["field_ordinals"][2] = False
            elif fault == "record_definition": op["definition"] = "Other"
            elif fault == "field_bound": block["instructions"][1]["operation"]["ordinal"] = 3
            elif fault == "record_shape": op["arguments"].pop()
            elif fault == "index_type": block["instructions"][1]["operation"]["arguments"][1] = 4
            elif fault == "array_length": op["result_type"]["array"]["length"] = 4
            elif fault == "tuple_arity": op["arguments"].pop()
            elif fault.startswith("constant_"):
                constant=next(i["operation"] for i in block["instructions"] if i["operation"]["kind"] == "constant")
                constant["value"] = True if fault == "constant_boolean" else 256
            elif fault == "deep_type": inst["results"][0]["type"] = {"tuple":[{"tuple":[{"tuple":[{"tuple":["usize"]}]}]}]}
            else: inst["results"][0]["type"] = "ptr"
            try: lower.validate(bad)
            except ValueError: pass
            else: raise AssertionError((width,fault,"escaped SSA admission"))
    for width in (32,64):
        # Producer-format controls beyond the frozen runtime-argument corpus:
        # usize constants retain explicit source width in the actual exporter.
        constant = copy.deepcopy(samples["usize-identity",width])
        fn = constant["functions"][0]
        block = fn["blocks"][0]
        fn["parameters"],block["parameters"] = [],[]
        block["instructions"] = [{"operation":{"kind":"constant","type":"usize","width":width,"value":0},
            "results":[{"id":0,"type":"usize","ownership":"copy"}],"subject":None}]
        for value in (0,(1<<width)-1):
            block["instructions"][0]["operation"]["value"] = value
            lower.validate(constant)
        for fault in ("missing_width","wrong_width","boolean_width","extra","boolean_value","overflow"):
            bad = copy.deepcopy(constant)
            op = bad["functions"][0]["blocks"][0]["instructions"][0]["operation"]
            if fault == "missing_width": op.pop("width")
            elif fault == "wrong_width": op["width"] = 64 if width == 32 else 32
            elif fault == "boolean_width": op["width"] = True
            elif fault == "extra": op["native_width"] = 64
            elif fault == "boolean_value": op["value"] = False
            else: op["value"] = 1<<width
            try: lower.validate(bad)
            except ValueError: pass
            else: raise AssertionError((width,fault,"escaped usize constant admission"))
        scalar = width//8
        assert lower.memory_layout("usize",width,{}) == {"size":scalar,"alignment":scalar,"offsets":[]}
        assert lower.memory_layout("u8",width,{}) == {"size":1,"alignment":1,"offsets":[]}
        mixed = {"tuple":["u8","usize","u8"]}
        expected = {"size":3*scalar,"alignment":scalar,"offsets":[0,scalar,2*scalar]}
        assert lower.memory_layout(mixed,width,{}) == expected
        assert lower.memory_layout({"nominal":"Packet"},width,{"Packet":mixed["tuple"]}) == expected
        assert lower.memory_layout({"array":{"element":"usize","length":3}},width,{}) == {"size":3*scalar,"alignment":scalar,"offsets":[0,scalar,2*scalar]}
        assert lower.memory_layout({"tuple":["u8",{"tuple":["u8","usize"]},"u8"]},width,{}) == {"size":4*scalar,"alignment":scalar,"offsets":[0,scalar,3*scalar]}
    print(json.dumps({"schema":"anvl-native-layout-admission-tests/1","status":"passed","accepted":18,"rejected":len(faults)*2,"constant_admissions":4,"constant_rejections":12,"layout_math_checks":12,"native_executions":0}),flush=True)


if __name__ == "__main__": main()
