"""Actual native host baseline with external event collection and limits."""
import copy
import importlib
import json
import struct

from bridge import canonical, sha256
from native import HERE, ROOT, file_hash, qualify

adapter = importlib.import_module("host-native")
normalize = importlib.import_module("host-lower").normalize
exported = importlib.import_module("test-host-lower").exported

PINS = ("host-native-plan.json","p03-host-contract.json","host-fixture-freeze.json","host-source-results.json",
        "host-lower.py","host-session.py","host-native.py","p03-host-runner.c","test-host-native.py",
        "test-host-session.py","test-host-lower.py","calls.py","calls-native.py","p03-native-abi.json",
        "p03-runner.c","native.py","lower.py","start.s","local-sdk.json","toolchain-runtime.json")


def controls(tools, ssa):
    for fault in ("missing","stale"):
        sdk = json.loads((HERE/"local-sdk.json").read_bytes())
        sdk["tools"]["cc1"]["path" if fault == "missing" else "sha256"] = "/anvl-no-tool" if fault == "missing" else "0"*64
        try: qualify(sdk)
        except ValueError: pass
        else: raise AssertionError(fault)
    tools.setup_runner()
    stub = tools.directory/"control.c"
    stub.write_text("typedef unsigned long long u64; void anvl_p03(const u64*a,u64*o){o[0]=a[0];}\n")
    obj = tools.directory/"control.o"
    tools.c_object(stub,obj)
    exe = tools.directory/"control"
    tools.link(obj,exe)
    data = struct.pack("<128Q",42,*([0]*127))
    assert tools.execute_bytes(exe,data)[:2] == (0,struct.pack("<131Q",0,0,42,*([0]*128)))
    for mode in ("open","socket","fork","mmap"):
        assert tools.execute_bytes(exe,b"",mode)[:2] == (0,b""), mode
    for data in (b"x",data*65,struct.pack("<128Q",256,*([0]*127)),struct.pack("<128Q",0,*([0]*126),1)):
        assert tools.execute_bytes(exe,data)[0] == 2
    assert tools.execute_bytes(exe,b"","loop",1)[0] == "timeout"
    code,out,_ = tools.execute_bytes(exe,b"","write")
    assert code != 0 and len(out) == 4194304
    for mode,status in (("loop","timeout"),("write","protocol_rejected")):
        report = tools.execute_host(exe,ssa,"control",[255],mode=mode,timeout=1)
        assert report["status"] == status, report
    stub.write_text("typedef unsigned long long u64; extern u64 anvl_trace(u64); void anvl_p03(const u64*a,u64*o){o[0]=99;o[1]=anvl_trace(a[0]);}\n")
    tools.c_object(stub,obj)
    exe = tools.directory/"echo-control"
    tools.link(obj,exe)
    previous = adapter.IO_CHUNK
    try:
        adapter.IO_CHUNK = 1
        report = tools.execute_host(exe,ssa,"control",[255,42])
    finally: adapter.IO_CHUNK = previous
    assert report["status"] == "complete" and len(report["observations"]) == 2
    assert [r["host_events"][0]["response"]["value"] for r in report["observations"]] == [255,42]
    source = (HERE/"p03-host-runner.c").read_text()
    for name,replacement in (("trailing","if(!transfer(1,out,sizeof(out)) || !transfer(1,out,1)) return 2;"),
                             ("partial-eof","if(!transfer(1,out,7)) return 2; return 0;")):
        needle = "if(!transfer(1,out,sizeof(out))) return 2;"
        assert source.count(needle) == 1
        tools.setup_runner(source.replace(needle,replacement))
        exe = tools.directory/name
        tools.link(obj,exe)
        report = tools.execute_host(exe,ssa,"control",[255])
        assert report["status"] == "protocol_rejected", report
    tools.setup_runner()
    print("PASS 17 SDK, containment, malformed I/O and interactive supervision controls",flush=True)


def main():
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    tools = adapter.HostTools()
    print(f"Host native attempt: {tools.directory}",flush=True)
    producer = ROOT/"target/native-backend-001/bridge-linux/debug/anvl-native-host-bridge"
    freeze = json.loads((HERE/"host-fixture-freeze.json").read_bytes())
    assert file_hash(producer) == freeze["hosts"]["ubuntu_wsl"]["producer_sha256"]
    corpus = list(exported(producer))
    controls(tools,normalize(corpus[0][3]))
    pins = {path:file_hash(HERE/path) for path in PINS}
    results = []
    for case,sent,response,ssa in corpus:
        normalized = normalize(ssa)
        for route in ("N01","N02","N03"):
            for level in (0,2):
                name = f"host-{case['id']}-{ssa['target_width']}-{route}-O{level}"
                exe = tools.compile(ssa,route,level,name)
                expected = [r["ssa"] for r in response["observations"]]
                for filename,value in (("request",sent),("ssa",ssa),("normalized-ssa",normalized),("expected",expected)):
                    (exe.parent/(filename+".json")).write_bytes(canonical(value))
                actual, sessions, rejections = [], [], []
                for start in range(0,len(sent["inputs"]),64):
                    report = tools.execute_host(exe,normalized,sent["id"],sent["inputs"][start:start+64])
                    sessions.append(report)
                    (exe.parent/"sessions.json").write_bytes(canonical(sessions))
                    if case["requests"] == 129:
                        assert report["status"] == "request_limit" and report["rejected_request"] == {"row":0,"ordinal":128,"argument":128}, (name,report)
                        assert not report["observations"] and len(report["serviced_prefix"]) == 128
                        assert canonical(report["serviced_prefix"]) == canonical(expected[start]["host_events"][:128])
                        rejections.append(report["rejected_request"])
                    else:
                        assert report["status"] == "complete", (name,report)
                        actual.extend(report["observations"])
                (exe.parent/"actual.json").write_bytes(canonical(actual))
                if case["requests"] != 129: assert canonical(actual) == canonical(expected), (name,"complete observation mismatch",str(exe.parent))
                results.append({"id":name,"observations":len(actual),"observation_sha256":sha256(canonical(actual)),
                    "ssa_sha256":response["ssa_sha256"],"fixture_sha256":response["fixture_sha256"],
                    "executable_sha256":file_hash(exe),"binding_sha256":file_hash(exe.parent/"binding.json"),
                    "sessions_sha256":file_hash(exe.parent/"sessions.json"),"processes":len(sessions),"request_rejections":len(rejections)})
                print(f"PASS {name}: {len(actual)} complete, {len(rejections)} external rejections",flush=True)
    assert len(results) == 72 and sum(r["observations"] for r in results) == 12300
    assert sum(r["request_rejections"] for r in results) == 12 and sum(r["processes"] for r in results) == 216
    qualify()
    assert all(file_hash(HERE/path) == digest for path,digest in pins.items()), "host campaign code changed during execution"
    assert file_hash(producer) == freeze["hosts"]["ubuntu_wsl"]["producer_sha256"]
    summary = {"schema":"anvl-native-host-execution/1","status":"passed","results":results,
               "native_observations":12300,"external_request_rejections":12,"sdk_containment_protocol_controls":17,
               "producer_sha256":file_hash(producer),"input_hashes":pins,"commands_sha256":file_hash(tools.directory/"commands.json")}
    (tools.directory/"host-native.json").write_bytes(canonical(summary))
    print(json.dumps({"status":"passed","evidence":str(tools.directory/"host-native.json")}),flush=True)


if __name__ == "__main__": main()
