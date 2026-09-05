"""Graph-only host transport; independently constructed input transcripts."""
import copy
import json

from bridge import canonical, sha256, observe
from native import HERE

CONTRACT = json.loads((HERE / "p03-host-contract.json").read_bytes())


def request(case, width, inputs):
    return {"schema":"anvl-native-host-request/1", "id":case["id"], "target_width":width,
            "inputs":inputs, "inputs_sha256":sha256(canonical(inputs))}


def transcript(case, argument):
    return [{"ordinal":n,"capability":CONTRACT["interface"]["capability"],"operation":"echo",
             "arguments":[{"type":"u8","value":argument if n == 0 else n}],
             "response":{"type":"u8","value":argument if n == 0 else n}}
            for n in range(case["requests"])]


def verify_response(sent, received):
    def equal(actual, expected, label):
        if canonical(actual) != canonical(expected): raise ValueError("host transport: " + label)
    try:
        equal(sorted(sent), ["id","inputs","inputs_sha256","schema","target_width"], "request fields")
        equal(sent["schema"], "anvl-native-host-request/1", "request schema")
        case = next(c for c in CONTRACT["cases"] if c["id"] == sent["id"])
        if type(sent["target_width"]) is not int or sent["target_width"] not in (32,64): raise ValueError("host request width")
        inputs = sent["inputs"]
        if not isinstance(inputs,list) or not 1 <= len(inputs) <= 256 or any(type(v) is not int or not 0 <= v <= 255 for v in inputs): raise ValueError("host inputs")
        equal(sent["inputs_sha256"], sha256(canonical(inputs)), "input digest")
        equal(sorted(received), sorted(("schema","id","target_width","inputs_sha256","fixture_sha256","ssa_sha256","ssa","program","ordinal_maps","observations")), "response fields")
        equal(received["schema"], "anvl-native-host-response/1", "response schema")
        for key in ("id","target_width","inputs_sha256"): equal(received[key],sent[key],key)
        ssa, program = received["ssa"],received["program"]
        equal(ssa["schema"], "anvl-native-host-ssa/1", "SSA schema")
        equal(ssa["core_schema"], "anvl-core-ssa/0.2", "Core schema")
        equal(program["schema"], "anvl-m1f-program/1", "graph schema")
        equal(ssa["target_width"], sent["target_width"], "SSA width")
        equal(program["target_width"], sent["target_width"], "graph width")
        equal(program["id"], sent["id"], "graph id")
        equal(program["entry"], ssa["entry"], "entry")
        for key in ("arguments","host","allocator"): equal(program[key],[],"input-only graph " + key)
        equal(program["limits"],{},"independent limits")
        equal(received["ssa_sha256"], sha256(canonical(ssa)), "SSA digest")
        equal(received["fixture_sha256"], sha256(canonical({"ssa":ssa,"program":program,"ordinal_maps":received["ordinal_maps"]})), "fixture digest")
        equal(len(received["observations"]),len(inputs),"row count")
        for ordinal,(argument,row) in enumerate(zip(inputs,received["observations"])):
            equal(sorted(row),["argument","host","ordinal","primary","ssa"],"row fields")
            equal(row["ordinal"],ordinal,"row ordinal")
            equal(row["argument"],argument,"argument")
            host = transcript(case,argument)
            equal(row["host"],host,"host input transcript")
            independent_input = copy.deepcopy(program)
            independent_input["arguments"] = [{"type":"u8","value":argument}]
            independent_input["host"] = host
            independent = observe(independent_input)
            if independent["outcome"] and "panic" in independent["outcome"]:
                info = independent["outcome"]["panic"]
                info["node_ordinal"] = received["ordinal_maps"][info["definition"]][info["node_ordinal"]]
            equal(independent["status"],"complete","independent completeness")
            equal(row["primary"],independent,"graph/independent observation")
            equal(row["ssa"],independent,"SSA/independent observation")
        return copy.deepcopy(ssa)
    except (KeyError,TypeError,IndexError,StopIteration) as error:
        raise ValueError("malformed host transport") from error
