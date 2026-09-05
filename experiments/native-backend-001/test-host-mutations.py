"""Successfully compiled host mutants must fail the original full oracle."""
import importlib
import json
import pathlib
import sys

from bridge import canonical, sha256
from native import HERE, ROOT, file_hash, qualify

adapter = importlib.import_module("host-native")
faults = importlib.import_module("host-mutations")
lowering = importlib.import_module("host-lower")
baseline = importlib.import_module("test-host-native")


def main():
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    producer = pathlib.Path(sys.argv[1]).resolve(strict=True)
    corpus = [row for row in baseline.exported(producer) if row[0]["id"] == "nested-panic"]
    plan = json.loads((HERE/"host-native-plan.json").read_bytes())["compiled_mutations"]
    runner = (HERE/"p03-host-runner.c").read_text()
    for fault in plan["recipes"]:
        for _,_,_,ssa in corpus:
            for route in plan["routes"]:
                original = lowering.lower(ssa,route)
                changed = faults.mutate_text(original,route,fault)
                altered_runner = faults.mutate_runner(runner,fault)
                assert (changed != original) != (altered_runner != runner), (fault,"missing or ambiguous injection")
                assert changed == faults.mutate_text(original,route,fault) and altered_runner == faults.mutate_runner(runner,fault)
    print("Host mutation injection: 36 deterministic changed text/runner pairs",flush=True)
    if "--native" not in sys.argv: return
    freeze = json.loads((HERE/"host-fixture-freeze.json").read_bytes())
    assert file_hash(producer) == freeze["hosts"]["ubuntu_wsl"]["producer_sha256"]
    tools = adapter.HostTools()
    print(f"Host mutation attempt: {tools.directory}",flush=True)
    pins = {path:file_hash(HERE/path) for path in (*baseline.PINS,"host-mutations.py","test-host-mutations.py")}
    results = []
    for _,sent,response,ssa in corpus:
        expected = [response["observations"][255]["ssa"]]
        for fault in plan["recipes"]:
            tools.setup_runner(faults.mutate_runner(runner,fault))
            for route in plan["routes"]:
                for level in plan["levels"]:
                    name = f"host-{fault}-{ssa['target_width']}-{route}-O{level}"
                    original = lowering.lower
                    try:
                        lowering.lower = lambda graph,selected: faults.mutate_text(original(graph,selected),selected,fault)
                        exe = tools.compile(ssa,route,level,name)
                    finally: lowering.lower = original
                    report = tools.execute_host(exe,lowering.normalize(ssa),sent["id"],[255])
                    for filename,value in (("ssa",ssa),("expected",expected),("session",report)):
                        (exe.parent/(filename+".json")).write_bytes(canonical(value))
                    assert report["status"] == "complete" and canonical(report["observations"]) != canonical(expected), (name,"escaped or inconclusive mutant",report)
                    results.append({"id":name,"fault":fault,"route":route,"level":level,"width":ssa["target_width"],
                        "detection":"complete_observation_mismatch","executable_sha256":file_hash(exe),
                        "binding_sha256":file_hash(exe.parent/"binding.json"),"expected_sha256":sha256(canonical(expected)),
                        "session_sha256":file_hash(exe.parent/"session.json"),"ssa_sha256":response["ssa_sha256"]})
                    print(f"DETECTED {name}: complete observation mismatch",flush=True)
    assert len(results) == plan["count"] == 72
    qualify()
    assert all(file_hash(HERE/path) == digest for path,digest in pins.items()), "host mutation code changed during execution"
    assert file_hash(producer) == freeze["hosts"]["ubuntu_wsl"]["producer_sha256"]
    summary = {"schema":"anvl-native-host-mutation-execution/1","status":"passed","mutants":results,
        "detected":72,"syntax_failures":0,"runtime_rejections":0,"input_hashes":pins,
        "producer_sha256":file_hash(producer),"commands_sha256":file_hash(tools.directory/"commands.json")}
    (tools.directory/"host-mutations.json").write_bytes(canonical(summary))
    print(json.dumps({"status":"passed","evidence":str(tools.directory/"host-mutations.json")}),flush=True)


if __name__ == "__main__": main()
