"""Closed host SSA admission, frozen fixture identity, deterministic emission."""
import copy
import importlib
import json
import pathlib
import subprocess
import sys

from bridge import canonical, sha256
from host import CONTRACT, request, verify_response
from native import HERE, file_hash

lowering = importlib.import_module("host-lower")


def exported(producer):
    freeze = json.loads((HERE/"host-fixture-freeze.json").read_bytes())
    for path,digest in freeze["input_hashes"].items():
        assert file_hash(HERE/path) == digest, ("changed frozen host producer",path)
    expected = {(c["id"],c["width"]):c for c in freeze["cells"]}
    for case in CONTRACT["cases"]:
        for width in (32,64):
            sent = request(case,width,case["inputs"])
            process = subprocess.run([str(producer)],input=canonical(sent),capture_output=True,timeout=60,check=True)
            assert len(process.stdout) <= 4*1024*1024
            response = json.loads(process.stdout)
            ssa = verify_response(sent,response)
            cell = expected[case["id"],width]
            assert response["fixture_sha256"] == cell["fixture_sha256"] and response["ssa_sha256"] == cell["ssa_sha256"]
            assert sha256(canonical(response["observations"])) == cell["observation_sha256"], "changed frozen host observation"
            yield case,sent,response,ssa


def main():
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    samples = []
    for _,_,_,ssa in exported(pathlib.Path(sys.argv[1]).resolve(strict=True)):
        normalized = lowering.normalize(ssa)
        assert len(normalized["functions"]) == len(ssa["functions"])+1
        assert normalized == lowering.normalize(ssa)
        samples.append(ssa)
    faults = ("capability","operation","arity","result_type","host_effect","function_effect","call_effect",
              "extra_attribute","missing_subject","extra_effect","reserved_definition","bad_width")
    for width in (32,64):
        good = next(s for s in samples if s["target_width"] == width and len(s["functions"]) == 2)
        for fault in faults:
            bad = copy.deepcopy(good)
            instructions = [(f,i) for f in bad["functions"] for b in f["blocks"] for i in b["instructions"]]
            fn,inst = next((f,i) for f,i in instructions if i["operation"]["kind"] == "host_call")
            op = inst["operation"]
            if fault == "capability": op["capability"] = "clock"
            elif fault == "operation": op["operation"] = "write"
            elif fault == "arity": op["arguments"] = []
            elif fault == "result_type": op["result_type"] = "bool"
            elif fault == "host_effect": op["effect"] = "panic"
            elif fault == "function_effect": fn["effects"] = []
            elif fault == "call_effect": next(i for _,i in instructions if i["operation"]["kind"] in ("call","checked_call"))["operation"]["effects"] = []
            elif fault == "extra_attribute": op["readnone"] = True
            elif fault == "missing_subject": inst["subject"] = None
            elif fault == "extra_effect": fn["effects"].append("alloc")
            elif fault == "reserved_definition": bad["functions"][0]["subject"] = lowering.HOST
            else: bad["target_width"] = True
            try: lowering.normalize(bad)
            except ValueError: pass
            else: raise AssertionError(f"escaped host SSA control: {fault}")
    assert len(samples) == 12
    print("Host SSA admission: 12 frozen exports, 24 rejected malformed variants",flush=True)
    if "--emission" in sys.argv:
        for ssa in samples:
            for route in ("N01","N02","N03"):
                text = lowering.lower(ssa,route)
                assert text == lowering.lower(ssa,route) and "anvl_trace" in text
                assert not any(p in text for p in ("readnone","readonly","memory(none)"," noalias "," inbounds "))
        print("Host emission: 36 deterministic texts with external effectful calls",flush=True)


if __name__ == "__main__": main()
