"""Reject no-op injections; optionally compile and classify all frozen faults."""
import importlib
import json
import pathlib
import sys

from bridge import canonical, sha256
from native import HERE, file_hash, qualify

adapter = importlib.import_module("layout-native")
mutations = importlib.import_module("layout-mutations")


def main():
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    corpus = {(case["id"],ssa["target_width"]):(case,sent,response,ssa) for case,sent,response,ssa in adapter.exported(pathlib.Path(sys.argv[1]))}
    selections = []
    for fault in mutations.PLAN["faults"]:
        for width in fault["widths"]:
            case,sent,response,ssa = corpus[fault["case"],width]
            for route in ("N01","N02","N03"):
                original_ssa = canonical(ssa)
                text,runner = mutations.inject(ssa,route,fault["id"])
                assert canonical(ssa) == original_ssa,"fault changed the frozen SSA instead of emission"
                assert (text,runner) != (adapter.emit.lower(ssa,route),adapter.runner_source(ssa)),"no-op layout injection: "+fault["id"]
                assert (text,runner) == mutations.inject(ssa,route,fault["id"]),"nondeterministic layout injection"
                assert (text != adapter.emit.lower(ssa,route)) == (fault["id"] != "padding-leak"),"wrong mutation layer"
                selections.append((fault,case,sent,response,ssa,route,text,runner))
    assert len(selections) == 54
    print("PASS 54 deterministic layout fault texts/adapters; no native execution claim",flush=True)
    if "--native" not in sys.argv: return
    tools = adapter.LayoutTools()
    print("Layout mutation attempt: "+str(tools.directory),flush=True)
    basepins = importlib.import_module("test-layout-native").PINS
    pins = {path:file_hash(HERE/path) for path in (*basepins,"layout-mutations.py","test-layout-mutations.py")}
    results = []
    previous_lower,previous_runner = adapter.emit.lower,adapter.runner_source
    try:
        for fault,case,sent,response,ssa,route,text,runner in selections:
            expected = [r["ssa"] for r in response["observations"]]
            query = adapter.query_expectation(ssa)
            for level in (0,2):
                name = f"layout-fault-{fault['id']}-{ssa['target_width']}-{route}-O{level}"
                adapter.emit.lower = lambda supplied,selected,text=text:text
                adapter.runner_source = lambda supplied,runner=runner:runner
                exe = tools.compile(ssa,route,level,name)
                code,out,error = tools.execute_bytes(exe,adapter.encode(sent["inputs"],ssa))
                (exe.parent/"stdout.bin").write_bytes(out)
                (exe.parent/"stderr.bin").write_bytes(error)
                for filename,value in (("ssa",ssa),("request",sent),("expected",expected)):
                    (exe.parent/(filename+".json")).write_bytes(canonical(value))
                assert code == 0,(name,"crash/timeout is not mutation credit",code,error)
                try:
                    actual = adapter.decode(out,ssa,case["id"])
                    (exe.parent/"actual.json").write_bytes(canonical(actual))
                    outcome = "complete_observation_mismatch" if canonical(actual) != canonical(expected) else "undetected"
                except ValueError as error:
                    (exe.parent/"wire-error.txt").write_text(str(error))
                    outcome = "wire_rejection"
                qcode,qout,error = tools.execute_bytes(exe,b"","Q")
                (exe.parent/"query.bin").write_bytes(qout)
                (exe.parent/"query-expected.bin").write_bytes(query)
                assert qcode == 0 and len(qout) == 1032,(name,"invalid query process/frame")
                if qout != query:
                    assert outcome == "undetected",(name,"query fault also altered values/wire")
                    outcome = "layout_query_mismatch"
                assert outcome == fault["expected"],(name,outcome,fault["expected"])
                results.append({"id":name,"fault":fault["id"],"case":case["id"],"width":ssa["target_width"],"route":route,"level":level,
                    "outcome":outcome,"compile":"success","exit_code":code,"query_exit_code":qcode,"processes":2,
                    "ssa_sha256":response["ssa_sha256"],"fixture_sha256":response["fixture_sha256"],"executable_sha256":file_hash(exe),
                    "binding_sha256":file_hash(exe.parent/"binding.json"),"stdout_sha256":sha256(out),"query_sha256":sha256(qout)})
                print("PASS "+name+": "+outcome,flush=True)
    finally: adapter.emit.lower,adapter.runner_source = previous_lower,previous_runner
    counts = {outcome:sum(r["outcome"] == outcome for r in results) for outcome in ("complete_observation_mismatch","wire_rejection","layout_query_mismatch")}
    assert len(results) == 108 and counts == {"complete_observation_mismatch":78,"wire_rejection":12,"layout_query_mismatch":18}
    qualify()
    assert all(file_hash(HERE/path) == digest for path,digest in pins.items()),"layout mutation code changed during execution"
    summary = {"schema":"anvl-native-layout-mutations/1","status":"passed","results":results,"compiled":108,"counts":counts,
        "processes":216,"syntax_failure_credit":0,"abnormal_exit_credit":0,"input_hashes":pins,
        "producer_sha256":file_hash(pathlib.Path(sys.argv[1])),"commands_sha256":file_hash(tools.directory/"commands.json")}
    (tools.directory/"layout-mutations.json").write_bytes(canonical(summary))
    print(json.dumps({"status":"passed","evidence":str(tools.directory/"layout-mutations.json")}),flush=True)


if __name__ == "__main__": main()
