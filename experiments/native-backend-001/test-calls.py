"""Fail-first SSA admission for the actual frozen P03 exports."""
import copy
import json
import pathlib
import subprocess
import sys

from bridge import canonical
from p03 import request, verify_response
from calls import validate, lower

HERE = pathlib.Path(__file__).resolve().parent


def exported(producer):
    fixtures = json.loads((HERE / "fixtures-p03-source.json").read_bytes())
    for fixture in fixtures["cases"]:
        for width in (32, 64):
            sent = request(fixture, width, fixture["inputs"])
            result = subprocess.run([str(producer)], input=canonical(sent), capture_output=True, timeout=60, check=True)
            response = json.loads(result.stdout)
            yield fixture, sent, response, verify_response(sent, response)


def main():
    count, mutations = 0, 0
    samples = {}
    for fixture, _, _, ssa in exported(pathlib.Path(sys.argv[1]).resolve(strict=True)):
        validate(ssa)
        samples[fixture["id"], ssa["target_width"]] = ssa
        count += 1
    assert count == 26
    names = json.loads((HERE / "p03-native-abi.json").read_bytes())["controls"]["ssa"]
    for width in (32, 64):
        for fault in names:
            bad = copy.deepcopy(samples["mixed" if fault == "wrong_inout_type" else "nested", width])
            all_insts = [(fn, b, i) for fn in bad["functions"] for b in fn["blocks"] for i in b["instructions"]]
            fn, block, call = next(row for row in all_insts if row[2]["operation"]["kind"] == "checked_call") if fault != "wrong_inout_type" else (None, None, None)
            if fault == "unknown_fields": bad["extra"] = True
            elif fault == "bad_width": bad["target_width"] = True
            elif fault == "duplicate_function": bad["functions"].append(copy.deepcopy(bad["functions"][0]))
            elif fault == "missing_entry": bad["entry"] = "0" * 64
            elif fault == "cyclic_callee": call["operation"]["callee"] = fn["subject"]
            elif fault == "wrong_call_signature": call["operation"]["arguments"].pop()
            elif fault == "wrong_call_mode": call["operation"]["argument_modes"][0] = "read"
            elif fault == "wrong_effects": call["operation"]["effects"] = []
            elif fault == "missing_access": call["operation"]["access_tokens"][0] = None
            elif fault == "ended_access":
                block["instructions"].insert(block["instructions"].index(call), {"operation":{"kind":"end_access","token":call["operation"]["access_tokens"][0]},"results":[],"subject":call["subject"],"report_provenance":None})
            elif fault in ("duplicate_access", "unclosed_access"):
                _, b, inst = next(r for r in all_insts if r[2]["operation"]["kind"] == "end_access")
                if fault == "duplicate_access": b["instructions"].insert(b["instructions"].index(inst),copy.deepcopy(inst))
                else: b["instructions"].remove(inst)
            elif fault == "bad_access_root":
                _, _, inst = next(r for r in all_insts if r[2]["operation"]["kind"] == "begin_access")
                inst["operation"]["root"] = inst["results"][0]["id"]
            elif fault == "bad_checked_projection":
                edge = block["terminator"]["success"]
                edge["arguments"][0]["index"] = 128
            elif fault == "bad_inout_index":
                next(i for _, _, i in all_insts if i["operation"]["kind"] == "commit_entry_inout")["operation"]["ordinal"] = 128
            elif fault == "wrong_inout_type":
                term = next(b["terminator"] for f in bad["functions"] for b in f["blocks"] if b["terminator"]["kind"] == "return_with_inout")
                term["inout"][1] = term["inout"][0]
            elif fault == "missing_definition": bad["functions"] = [f for f in bad["functions"] if f["subject"] != call["operation"]["callee"]]
            elif fault == "duplicate_value": all_insts[0][2]["results"][0]["id"] = 0
            elif fault == "bad_dominance": call["operation"]["arguments"][0] = call["results"][0]["id"]
            elif fault == "cyclic_cfg": block["terminator"]["success"]["target"] = 0
            elif fault == "missing_subject": call["subject"] = None
            elif fault == "boolean_subject_ordinal": all_insts[0][2]["subject"]["node_ordinal"] = False
            elif fault == "unexpected_attribute": call["operation"]["noalias"] = True
            else: raise AssertionError(fault)
            try: validate(bad)
            except ValueError: mutations += 1
            else: raise AssertionError(f"escaped P03 SSA mutation: {fault}")
    assert mutations == 46
    print(f"P03 native SSA admission: {count} accepted exports and {mutations} rejected malformed variants")
    if "--emission" in sys.argv:
        for ssa in samples.values():
            for route in ("N01", "N02", "N03"):
                text = lower(ssa, route)
                assert text == lower(ssa, route) and "anvl_p03" in text
                assert not any(word in text for word in (" noalias ", " inbounds ", " nsw ", " nuw ", " sret(", " poison", " undef"))
        print("P03 emission: 78 deterministic texts, conservative attribute surface")


if __name__ == "__main__":
    main()
