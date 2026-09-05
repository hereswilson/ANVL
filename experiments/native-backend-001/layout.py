"""Frozen layout inputs and independent complete-observation comparison."""
import copy
import json

from bridge import canonical, sha256, observe
from native import HERE

CONTRACT = json.loads((HERE/"p03-layout-contract.json").read_bytes())


def inputs(case, width):
    values = [int(v) for v in CONTRACT["values"][str(width)]]
    maximum = (1 << width)-1
    rule = case["inputs"]
    if rule == "values": return [[v] for v in values]
    if rule == "pairs": return [[v,b] for v in values for b in (0,1,maximum)]
    if rule == "mixed": return [[17,v,255] for v in values]
    if rule == "array": return [[v,0,maximum] for v in values]
    if rule == "indices": return [[v,1,maximum,i] for v in values for i in (0,1,2,3,maximum)]
    raise ValueError("unknown frozen layout input rule")


def request(case, width):
    rows = inputs(case,width)
    return {"schema":"anvl-native-layout-request/1","id":case["id"],"target_width":width,
            "inputs":rows,"inputs_sha256":sha256(canonical(rows))}


def verify_response(sent, received):
    def equal(actual, expected, label):
        if canonical(actual) != canonical(expected): raise ValueError("layout response: "+label)
    try:
        equal(sorted(sent),["id","inputs","inputs_sha256","schema","target_width"],"request fields")
        equal(sent["schema"],"anvl-native-layout-request/1","request schema")
        width = sent["target_width"]
        if type(width) is not int or width not in (32,64): raise ValueError("layout request width")
        case = next(c for c in CONTRACT["cases"] if c["id"] == sent["id"])
        program = copy.deepcopy(case["program"])
        program["target_width"] = width
        params = program["definitions"][0]["parameters"]
        rows = sent["inputs"]
        if not isinstance(rows,list) or not 1 <= len(rows) <= 64: raise ValueError("layout input count")
        for row in rows:
            if not isinstance(row,list) or len(row) != len(params) or any(type(v) is not int or not 0 <= v < (256 if p["type"] == "u8" else 1<<width) for v,p in zip(row,params)):
                raise ValueError("layout input type/range")
        equal(sent["inputs_sha256"],sha256(canonical(rows)),"input digest")
        equal(sorted(received),sorted(("schema","id","target_width","inputs_sha256","ssa_sha256","fixture_sha256","program","ssa","observations")),"response fields")
        equal(received["schema"],"anvl-native-layout-response/1","response schema")
        for key in ("id","target_width","inputs_sha256"): equal(received[key],sent[key],key)
        equal(received["program"],program,"fixed input-only program")
        ssa = received["ssa"]
        equal(sorted(ssa),sorted(("schema","core_schema","target_width","entry","names","functions")),"SSA fields")
        equal(ssa["schema"],"anvl-native-layout-ssa/1","SSA schema")
        equal(ssa["core_schema"],"anvl-core-ssa/0.2","Core schema")
        equal(ssa["target_width"],width,"SSA width")
        equal(len(ssa["functions"]),1,"definition count")
        equal(ssa["functions"][0]["subject"],ssa["entry"],"SSA entry")
        equal(ssa["names"][ssa["entry"]],program["entry"],"definition alias")
        equal(ssa["functions"][0]["parameters"],[p["type"] for p in params],"SSA signature parameters")
        equal(ssa["functions"][0]["result"],program["definitions"][0]["result_type"],"SSA signature result")
        equal(received["ssa_sha256"],sha256(canonical(ssa)),"SSA digest")
        equal(received["fixture_sha256"],sha256(canonical({"program":program,"ssa":ssa})),"fixture digest")
        equal(len(received["observations"]),len(rows),"observation count")
        for ordinal,(row,observed) in enumerate(zip(rows,received["observations"])):
            equal(sorted(observed),["arguments","ordinal","primary","ssa"],"row fields")
            equal(observed["ordinal"],ordinal,"row ordinal")
            equal(observed["arguments"],row,"row arguments")
            independent_input = copy.deepcopy(program)
            independent_input["arguments"] = [{"type":p["type"],"value":v} for p,v in zip(params,row)]
            independent = observe(independent_input)
            equal(independent["status"],"complete","independent completeness")
            equal(observed["primary"],independent,"graph/independent observation")
            equal(observed["ssa"],independent,"SSA/independent observation")
        return copy.deepcopy(ssa)
    except (KeyError,TypeError,IndexError,StopIteration) as error:
        raise ValueError("malformed layout response") from error
