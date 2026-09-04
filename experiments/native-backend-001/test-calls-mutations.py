"""Compiled wrong-code controls; a no-op injection must fail this test."""
import importlib
import json
import subprocess

import calls
from p03 import request, verify_response
from bridge import canonical, sha256
from native import HERE, ROOT, file_hash, qualify

adapter = importlib.import_module("calls-native")
mutate = importlib.import_module("calls-mutations").mutate


def main():
    tools = adapter.CallsTools()
    print(f"P03 mutant attempt: {tools.directory}",flush=True)
    fixtures = {f["id"]:f for f in json.loads((HERE/"fixtures-p03-source.json").read_bytes())["cases"]}
    frozen = json.loads((HERE/"p03-faults.json").read_bytes())
    producer = ROOT/"target/native-backend-001/bridge-linux/debug/p03"
    results=[]
    for case in frozen["cases"]:
        for width in (32,64):
            sent=request(fixtures[case["fixture"]],width,case["inputs"])
            completed=subprocess.run([str(producer)],input=canonical(sent),capture_output=True,timeout=60,check=True)
            response=json.loads(completed.stdout)
            ssa=verify_response(sent,response)
            tools.setup_runner(ssa)
            expected=[row["ssa"] for row in response["observations"]]
            for route in ("N01","N02","N03"):
                for level in (0,2):
                    name=f"{case['fault']}-{width}-{route}-O{level}"
                    original=calls.lower
                    try:
                        calls.lower=lambda s,r: mutate(original,s,r,case["fault"])
                        executable=tools.compile(ssa,route,level,name)
                    finally: calls.lower=original
                    code,out,err=tools.execute_bytes(executable,adapter.encode(case["inputs"],ssa))
                    actual=None
                    if code!=0 or len(out)!=1032*len(expected): reason="abnormal_or_incomplete_execution"
                    else:
                        try: actual=adapter.decode(out,ssa,sent["id"])
                        except ValueError: reason="invalid_observation"
                        else: reason="complete_observation_mismatch" if canonical(actual)!=canonical(expected) else "undetected"
                    receipt={"id":name,"fault":case["fault"],"request":sent,"ssa":ssa,"expected":expected,"actual":actual,
                             "exit":code,"reason":reason,"raw_sha256":sha256(out),"executable_sha256":file_hash(executable)}
                    (executable.parent/"reproducer.json").write_bytes(canonical(receipt))
                    (executable.parent/"raw.bin").write_bytes(out)
                    assert reason!="undetected", (name,"no-op injection must fail",str(executable.parent))
                    results.append({"id":name,"reason":reason,"detected":True,"reproducer_sha256":file_hash(executable.parent/"reproducer.json"),"executable_sha256":file_hash(executable)})
                    print(f"DETECTED {name}: {reason}",flush=True)
    assert len(results)==84
    qualify()
    summary={"schema":"anvl-native-p03-mutations/1","status":"passed","results":results,"producer_sha256":file_hash(producer),
             "commands_sha256":file_hash(tools.directory/"commands.json")}
    (tools.directory/"p03-mutations.json").write_bytes(canonical(summary))
    print(json.dumps({"status":"passed","evidence":str(tools.directory/"p03-mutations.json"),"detected":84}),flush=True)


if __name__=="__main__": main()
