"""Exact layout campaign accounting and independent retained-artifact replay."""
import copy
import functools
import importlib
import json
import re
import struct

from bridge import canonical, sha256, observe
from layout import CONTRACT, request
from native import HERE, ROOT, file_hash

adapter = importlib.import_module("layout-native")
PINS = (*importlib.import_module("test-layout-native").PINS,"layout-mutations.py","test-layout-mutations.py")


@functools.cache
def expectations():
    result = {}
    for case in CONTRACT["cases"]:
        program = case["program"]
        types,records = {},{}
        def walk(node):
            if isinstance(node,list):
                for child in node: walk(child)
            elif isinstance(node,dict):
                if "op" in node:
                    ty = node["type"]
                    if isinstance(ty,dict): types[canonical(ty)] = ty
                    if node["op"] == "record": records[node["definition"]] = [f["value"]["type"] for f in sorted(node["fields"],key=lambda f:f["ordinal"])]
                for child in node.values(): walk(child)
        walk(program)
        for width in (32,64):
            sent = request(case,width)
            observations = []
            for row in sent["inputs"]:
                supplied = copy.deepcopy(program)
                supplied["target_width"] = width
                supplied["arguments"] = [{"type":p["type"],"value":v} for p,v in zip(program["definitions"][0]["parameters"],row)]
                observations.append(observe(supplied))
            words = [len(types)]
            for key in sorted(types):
                layout = adapter.admit.memory_layout(types[key],width,records)
                words.extend((layout["size"],layout["alignment"],len(layout["offsets"]),*layout["offsets"]))
            query = struct.pack("<129Q",*words,*([0]*(129-len(words))))
            result[case["id"],width] = {"observations":observations,"request":sent,"query":query,"query_records":len(types)}
    return result


def check(record):
    def require(ok, message):
        if not ok: raise ValueError(message)
    def keys(value, expected):
        require(isinstance(value,dict) and set(value) == set(expected), "layout evidence fields")
    def digest(value): return isinstance(value,str) and re.fullmatch(r"[0-9a-f]{64}",value)
    def count(value, expected): return type(value) is int and value == expected
    try:
        keys(record,("schema","scope","input_hashes","execution","mutations","limits"))
        require(record["schema"] == "anvl-native-layout-evidence/1" and record["scope"] == "native_layout_semantics_and_queries_passed_architecture_pending", "layout native scope")
        keys(record["input_hashes"],PINS)
        for path,expected in record["input_hashes"].items():
            if path == "local-sdk.json":
                actual = file_hash(HERE/"local-sdk-before-part33.json")
            elif path == "native.py":
                actual = importlib.import_module("test-layout-record").historical_file_hash("experiments/native-backend-001/native.py")
            else:
                actual = file_hash(HERE/path)
            require(digest(expected) and actual == expected, "changed layout native input: "+path)
        require(isinstance(record["limits"],list) and len(record["limits"]) >= 5 and all(isinstance(v,str) and v for v in record["limits"]), "layout evidence limits")
        freeze = json.loads((HERE/"layout-fixture-freeze.json").read_bytes())
        corpus = {(c["id"],c["width"]):c for c in freeze["cells"]}
        plan = json.loads((HERE/"layout-native-plan.json").read_bytes())
        common = ("schema","status","producer_sha256","input_hashes","commands_sha256","results","artifact","sha256")
        row_common = ("id","case","width","route","level","fixture_sha256","ssa_sha256","executable_sha256","binding_sha256","stdout_sha256","query_sha256","processes")
        for section in ("execution","mutations"):
            result = record[section]
            baseline = section == "execution"
            keys(result,(*common,*( ("native_observations","query_frames","nonempty_query_frames","aggregate_query_records","sdk_containment_protocol_controls") if baseline else ("compiled","counts","processes","syntax_failure_credit","abnormal_exit_credit") )))
            require(result["schema"] == ("anvl-native-layout-execution/1" if baseline else "anvl-native-layout-mutations/1") and result["status"] == "passed", "layout campaign status")
            require(result["producer_sha256"] == freeze["producer_sha256"]["ubuntu_wsl"], "layout producer binding")
            pins = PINS[:-2] if baseline else PINS
            require(result["input_hashes"] == {p:record["input_hashes"][p] for p in pins}, "layout campaign input binding")
            filename = "layout-native.json" if baseline else "layout-mutations.json"
            require(isinstance(result["artifact"],str) and re.fullmatch(r"target/native-backend-001/scalar-[a-z0-9_]+/"+re.escape(filename),result["artifact"]), "layout evidence path")
            require((ROOT/result["artifact"]).resolve().is_relative_to((ROOT/"target/native-backend-001").resolve()), "layout evidence traversal")
            require(digest(result["sha256"]) and digest(result["commands_sha256"]), "layout evidence digest")
            require(sha256(canonical({k:v for k,v in result.items() if k not in ("artifact","sha256")})) == result["sha256"], "captured layout summary")
            if baseline:
                expected = {f"layout-{name}-{width}-{route}-O{level}":(name,width,route,level,None)
                            for name,width in corpus for route in plan["routes"] for level in plan["levels"]}
                for key,value in (("native_observations",1836),("query_frames",108),("nonempty_query_frames",72),("aggregate_query_records",84),("sdk_containment_protocol_controls",20)):
                    require(count(result[key],value), "layout execution count: "+key)
            else:
                expected = {f"layout-fault-{f['id']}-{width}-{route}-O{level}":(f["case"],width,route,level,f)
                            for f in plan["faults"] for width in f["widths"] for route in plan["routes"] for level in plan["levels"]}
                for key,value in (("compiled",108),("processes",216),("syntax_failure_credit",0),("abnormal_exit_credit",0)):
                    require(count(result[key],value), "layout mutation count: "+key)
                require(canonical(result["counts"]) == canonical({"complete_observation_mismatch":78,"wire_rejection":12,"layout_query_mismatch":18}), "layout fault categories")
            rows = result["results"]
            require(isinstance(rows,list) and len(rows) == 108 and {r["id"] for r in rows} == set(expected), "missing/duplicate layout cells")
            for row in rows:
                keys(row,(*row_common,*( ("observations","observation_sha256","aggregate_query_records") if baseline else ("fault","outcome","compile","exit_code","query_exit_code") )))
                name,width,route,level,fault = expected[row["id"]]
                require(canonical([row["case"],row["width"],row["route"],row["level"]]) == canonical([name,width,route,level]), "layout cell identity")
                cell,oracle = corpus[name,width],expectations()[name,width]
                require(row["fixture_sha256"] == cell["fixture_sha256"] and row["ssa_sha256"] == cell["ssa_sha256"], "layout source/SSA binding")
                require(all(digest(row[k]) for k in ("executable_sha256","binding_sha256","stdout_sha256","query_sha256")), "layout cell digest")
                require(count(row["processes"],2), "layout cell processes")
                query_hash = sha256(oracle["query"])
                if baseline:
                    require(count(row["observations"],len(oracle["observations"])) and row["observation_sha256"] == sha256(canonical(oracle["observations"])), "independent layout observations")
                    require(count(row["aggregate_query_records"],oracle["query_records"]) and row["query_sha256"] == query_hash, "independent layout query")
                else:
                    require(row["fault"] == fault["id"] and row["outcome"] == fault["expected"], "layout fault identity/outcome")
                    require(row["compile"] == "success" and count(row["exit_code"],0) and count(row["query_exit_code"],0), "layout fault normal exit")
                    require((row["query_sha256"] != query_hash) == (row["outcome"] == "layout_query_mismatch"), "layout fault query classification")
            if baseline:
                require(sum(r["observations"] for r in rows) == 1836 and sum(r["aggregate_query_records"] for r in rows) == 84 and sum(r["aggregate_query_records"] > 0 for r in rows) == 72, "layout totals")
            else:
                require({k:sum(r["outcome"] == k for r in rows) for k in result["counts"]} == result["counts"], "layout fault totals")
    except (KeyError,TypeError,IndexError,OSError) as error:
        raise ValueError("malformed or missing layout native evidence") from error


def main():
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    record = json.loads((HERE/"layout-native-results.json").read_bytes())
    check(record)
    faults = ("scope","missing_pin","changed_pin","missing_cell","duplicate_cell","observations","processes",
              "query_count","nonempty_count","query_records","query_hash","fixture","ssa","value_hash",
              "producer","status","controls","boolean_level","missing_mutant","duplicate_mutant","syntax_credit",
              "crash_credit","mutant_exit","fault_outcome","fault_identity","fault_count","mutant_input",
              "path","summary","extra","boolean_count")
    for fault in faults:
        bad = copy.deepcopy(record)
        execution,mutations = bad["execution"],bad["mutations"]
        row = execution["results"][0]
        if fault == "scope": bad["scope"] = "M3 complete"
        elif fault == "missing_pin": bad["input_hashes"].pop("layout-emit.py")
        elif fault == "changed_pin": bad["input_hashes"]["layout-emit.py"] = "0"*64
        elif fault == "missing_cell": execution["results"].pop()
        elif fault == "duplicate_cell": execution["results"][-1] = row
        elif fault == "observations": execution["native_observations"] = 1837
        elif fault == "processes": row["processes"] = 1
        elif fault == "query_count": execution["query_frames"] = 107
        elif fault == "nonempty_count": execution["nonempty_query_frames"] = 108
        elif fault == "query_records": row["aggregate_query_records"] = 1
        elif fault == "query_hash": row["query_sha256"] = "0"*64
        elif fault in ("fixture","ssa"): row[fault+"_sha256"] = "0"*64
        elif fault == "value_hash": row["observation_sha256"] = "0"*64
        elif fault == "producer": execution["producer_sha256"] = "0"*64
        elif fault == "status": execution["status"] = "running"
        elif fault == "controls": execution["sdk_containment_protocol_controls"] = 19
        elif fault == "boolean_level": row["level"] = False
        elif fault == "missing_mutant": mutations["results"].pop()
        elif fault == "duplicate_mutant": mutations["results"][-1] = mutations["results"][0]
        elif fault == "syntax_credit": mutations["syntax_failure_credit"] = 1
        elif fault == "crash_credit": mutations["abnormal_exit_credit"] = 1
        elif fault == "mutant_exit": mutations["results"][0]["exit_code"] = 2
        elif fault == "fault_outcome": mutations["results"][0]["outcome"] = "compiler_error"
        elif fault == "fault_identity": mutations["results"][0]["fault"] = "other"
        elif fault == "fault_count": mutations["counts"]["layout_query_mismatch"] = 17
        elif fault == "mutant_input": mutations["input_hashes"]["layout-emit.py"] = "0"*64
        elif fault == "path": execution["artifact"] = "../outside-task"
        elif fault == "extra": row["inferred"] = True
        elif fault == "boolean_count": mutations["abnormal_exit_credit"] = False
        for section in (execution,mutations): section["sha256"] = sha256(canonical({k:v for k,v in section.items() if k not in ("artifact","sha256")}))
        if fault == "summary": execution["sha256"] = "0"*64
        try: check(bad)
        except ValueError: pass
        else: raise AssertionError("escaped layout native evidence control: "+fault)
    check_local(record)
    print("Layout native record: 108 binaries / 1836 independent observations / 108 query frames (84 aggregate records); 108 compiled faults; 31 corrupt records rejected",flush=True)


def check_local(record):
    for section in ("execution","mutations"):
        result = record[section]
        artifact = ROOT/result["artifact"]
        if not artifact.exists(): continue  # Historical evidence, never fresh execution.
        assert file_hash(artifact) == result["sha256"]
        assert file_hash(artifact.parent/"commands.json") == result["commands_sha256"]
        commands = json.loads((artifact.parent/"commands.json").read_bytes())
        prefix = "/mnt/c/Users/Wilson/dev/repos/AILang/"+artifact.parent.relative_to(ROOT).as_posix()+"/"
        def local(path):
            if not isinstance(path,str) or not path.startswith(prefix): raise ValueError("layout artifact outside retained attempt")
            mapped = (artifact.parent/path[len(prefix):]).resolve()
            if not mapped.is_relative_to(artifact.parent.resolve()): raise ValueError("layout artifact traversal")
            return mapped
        for row in result["results"]:
            cell = artifact.parent/row["id"]
            assert file_hash(cell/"probe") == row["executable_sha256"]
            assert file_hash(cell/"ssa.json") == row["ssa_sha256"]
            assert file_hash(cell/"binding.json") == row["binding_sha256"]
            binding = json.loads((cell/"binding.json").read_bytes())
            assert canonical([binding["route"],binding["level"],binding["source_width"]]) == canonical([row["route"],row["level"],row["width"]])
            assert binding["abi"] == "anvl-native-layout-plan/1" and binding["abi_sha256"] == record["input_hashes"]["layout-native-plan.json"]
            assert binding["native_triple"] == "x86_64-unknown-linux-gnu" and binding["executable_sha256"] == row["executable_sha256"] and binding["ssa_sha256"] == row["ssa_sha256"]
            for key in ("runner_source","runner_object"): assert file_hash(local(binding[key])) == binding[key+"_sha256"]
            suffix = {"N01":"mlir","N02":"ll","N03":"c"}[row["route"]]
            assert file_hash(cell/("input."+suffix)) == binding["source_sha256"] and file_hash(cell/"probe.o") == binding["object_sha256"]
            oracle = expectations()[row["case"],row["width"]]
            assert (cell/"expected.json").read_bytes() == canonical(oracle["observations"])
            assert (cell/"request.json").read_bytes() == canonical(oracle["request"])
            assert (cell/"query-expected.bin").read_bytes() == oracle["query"]
            ssa = json.loads((cell/"ssa.json").read_bytes())
            out,query = (cell/"stdout.bin").read_bytes(),(cell/"query.bin").read_bytes()
            assert sha256(out) == row["stdout_sha256"] and sha256(query) == row["query_sha256"]
            if section == "execution":
                actual = adapter.decode(out,ssa,row["case"])
                assert canonical(actual) == canonical(oracle["observations"]) == (cell/"actual.json").read_bytes()
                assert sha256(canonical(actual)) == row["observation_sha256"] and query == oracle["query"]
            elif row["outcome"] == "wire_rejection":
                try: adapter.decode(out,ssa,row["case"])
                except ValueError: pass
                else: raise AssertionError("recorded wire rejection is not reproduced")
                assert query == oracle["query"]
            else:
                actual = adapter.decode(out,ssa,row["case"])
                assert canonical(actual) == (cell/"actual.json").read_bytes()
                if row["outcome"] == "complete_observation_mismatch": assert canonical(actual) != canonical(oracle["observations"]) and query == oracle["query"]
                else: assert canonical(actual) == canonical(oracle["observations"]) and len(query) == 1032 and query != oracle["query"]
            expected_path = prefix+row["id"]+"/probe"
            executions = [c for c in commands if expected_path in c["argv"] and "--ro-bind" in c["argv"]]
            assert len(executions) == 2
            normal,queried = executions
            assert normal["argv"][-1] == "/probe" and queried["argv"][-1] == "Q"
            assert normal["exit"] == 0 and queried["exit"] == 0
            assert normal["input_sha256"] == sha256(adapter.encode(oracle["request"]["inputs"],ssa)) and queried["input_sha256"] == sha256(b"")
            assert normal["stdout_sha256"] == row["stdout_sha256"] and queried["stdout_sha256"] == row["query_sha256"]
            assert normal["stderr_sha256"] == file_hash(cell/"stderr.bin")


if __name__ == "__main__": main()
