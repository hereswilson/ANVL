"""Actual compiled P03 source corpus; unchanged OS sandbox and bounded frames."""
import copy
import importlib
import json
import struct

from bridge import canonical, sha256
from native import HERE, ROOT, file_hash, qualify

adapter = importlib.import_module("calls-native")
exported = importlib.import_module("test-calls").exported


def main():
    sdk = json.loads((HERE / "local-sdk.json").read_bytes())
    for fault in ("missing", "stale"):
        bad = copy.deepcopy(sdk)
        bad["tools"]["cc1"]["path" if fault == "missing" else "sha256"] = "/anvl-not-a-tool" if fault == "missing" else "0"*64
        try: qualify(bad)
        except ValueError: pass
        else: raise AssertionError(fault)
    tools = adapter.CallsTools()
    print(f"P03 native attempt: {tools.directory}", flush=True)
    producer = ROOT / "target/native-backend-001/bridge-linux/debug/p03"
    source_record = json.loads((HERE / "p03-results.json").read_bytes())
    assert file_hash(producer) == source_record["hosts"]["ubuntu_wsl"]["producer_sha256"], "stale P03 producer"
    for path, digest in source_record["input_hashes"].items():
        assert file_hash(HERE / path) == digest, ("changed P03 source input",path)
    pins = {path:file_hash(HERE / path) for path in ("calls.py","calls-native.py","p03-native-abi.json","p03-runner.c",
            "test-calls.py","test-calls-native.py","native.py","lower.py","start.s","local-sdk.json","toolchain-runtime.json","p03-results.json")}
    corpus = list(exported(producer))
    ssa = next(s for f, _, _, s in corpus if f["id"] == "mixed")
    tools.setup_runner(ssa)
    stub = tools.directory / "io-control.c"
    stub.write_text("typedef unsigned long long u64; void anvl_p03(const u64*a,u64*o){o[0]=a[0];}\n")
    tools.c_object(stub, tools.directory / "io-control.o")
    exe = tools.directory / "io-control"
    tools.link(tools.directory / "io-control.o", exe)
    data = adapter.encode([[42,0,False,0]], ssa)
    code, out, _ = tools.execute_bytes(exe, data)
    assert code == 0 and out == struct.pack("<129Q",42,*([0]*128)), "P03 contained I/O"
    for mode in ("open", "socket", "fork", "mmap"):
        assert tools.execute_bytes(exe, b"", mode)[:2] == (0,b""), mode
    for payload in (b"x", data*65, struct.pack("<128Q",256,*([0]*127)), struct.pack("<128Q",0,0,2,*([0]*125)), struct.pack("<128Q",*([0]*127),1)):
        assert tools.execute_bytes(exe, payload)[0] == 2, "P03 input rejection"
    assert tools.execute_bytes(exe,b"","loop",1)[0] == "timeout"
    code,out,_ = tools.execute_bytes(exe,b"","write")
    assert code != 0 and len(out)==4194304, "P03 output bound"
    print("PASS 14 SDK, containment and framing controls before candidate execution",flush=True)
    results=[]
    for fixture, sent, response, ssa in corpus:
        tools.setup_runner(ssa)
        for route in ("N01","N02","N03"):
            for level in (0,2):
                name=f"{fixture['id']}-{ssa['target_width']}-{route}-O{level}"
                executable=tools.compile(ssa,route,level,name)
                actual=[]
                for start in range(0,len(sent["inputs"]),64):
                    batch=sent["inputs"][start:start+64]
                    code,out,err=tools.execute_bytes(executable,adapter.encode(batch,ssa))
                    assert code==0 and len(out)==1032*len(batch), (name,code,err)
                    actual.extend(adapter.decode(out,ssa,sent["id"]))
                expected=[r["ssa"] for r in response["observations"]]
                cell=executable.parent
                (cell/"request.json").write_bytes(canonical(sent))
                (cell/"ssa.json").write_bytes(canonical(ssa))
                (cell/"expected.json").write_bytes(canonical(expected))
                (cell/"actual.json").write_bytes(canonical(actual))
                assert canonical(actual)==canonical(expected), (name,"complete observation mismatch",str(cell))
                results.append({"id":name,"observations":len(actual),"observation_sha256":sha256(canonical(actual)),"ssa_sha256":response["ssa_sha256"],"executable_sha256":file_hash(executable)})
                print(f"PASS {name}: {len(actual)} observations",flush=True)
    assert len(results)==156 and sum(r["observations"] for r in results)==6348
    qualify()
    assert all(file_hash(HERE / path)==digest for path,digest in pins.items()), "probe code changed during execution"
    assert file_hash(producer)==source_record["hosts"]["ubuntu_wsl"]["producer_sha256"], "producer changed during execution"
    summary={"schema":"anvl-native-p03-execution/1","status":"passed","results":results,"native_observations":6348,
             "sdk_containment_framing_controls":14,"producer_sha256":file_hash(producer),"input_hashes":pins,"commands_sha256":file_hash(tools.directory/"commands.json")}
    (tools.directory/"p03-native.json").write_bytes(canonical(summary))
    print(json.dumps({"status":"passed","evidence":str(tools.directory/"p03-native.json"),"observations":6348}),flush=True)


if __name__=="__main__": main()
