"""Actual contained layout baseline: full observations plus compiler queries."""
import importlib
import json
import struct

from bridge import canonical, sha256
from native import HERE, ROOT, file_hash, qualify

adapter = importlib.import_module("layout-native")
PINS = ("layout-native-plan.json","p03-layout-contract.json","layout-fixture-freeze.json","layout-source-results.json",
        "layout-lower.py","layout-emit.py","layout-native.py","test-layout-emission.py","test-layout-native.py",
        "calls-native.py","calls.py","p03-native-abi.json","p03-runner.c","lower.py","native.py","start.s","local-sdk.json","toolchain-runtime.json")


def controls(tools,corpus):
    first = corpus[0][3]
    for fault in ("missing","stale"):
        sdk = json.loads((HERE/"local-sdk.json").read_bytes())
        sdk["tools"]["cc1"]["path" if fault == "missing" else "sha256"] = "/anvl-no-tool" if fault == "missing" else "0"*64
        try: qualify(sdk)
        except ValueError: pass
        else: raise AssertionError(fault)
    tools.setup_runner(first)
    source = tools.directory/"layout-control.c"
    source.write_text("typedef unsigned long long u64; void anvl_p03(const u64*a,u64*o){o[1]=a[0];} void anvl_layout(u64*o){o[0]=0;}\n")
    obj,exe = tools.directory/"layout-control.o",tools.directory/"layout-control"
    tools.c_object(source,obj)
    tools.link(obj,exe)
    data = struct.pack("<128Q",42,*([0]*127))
    expected = struct.pack("<129Q",0,42,*([0]*127))
    assert tools.execute_bytes(exe,data)[:2] == (0,expected)
    assert tools.execute_bytes(exe,b"","Q")[:2] == (0,b"\0"*1032)
    for mode in ("open","socket","fork","mmap"):
        assert tools.execute_bytes(exe,b"",mode)[:2] == (0,b""),mode
    for bad in (b"x",data*65,struct.pack("<128Q",1<<32,*([0]*127)),struct.pack("<128Q",0,*([0]*126),1)):
        assert tools.execute_bytes(exe,bad)[0] == 2
    assert tools.execute_bytes(exe,b"","loop",1)[0] == "timeout"
    code,out,_ = tools.execute_bytes(exe,b"","write")
    assert code != 0 and len(out) == 4194304
    wide = next(ssa for case,_,_,ssa in corpus if case["id"] == "usize-identity" and ssa["target_width"] == 64)
    tools.setup_runner(wide)
    wide_exe = tools.directory/"layout-control-wide"
    tools.link(obj,wide_exe)
    assert tools.execute_bytes(wide_exe,struct.pack("<128Q",(1<<64)-1,*([0]*127)))[:2] == (0,struct.pack("<129Q",0,(1<<64)-1,*([0]*127)))
    mixed = next(ssa for case,_,_,ssa in corpus if case["id"] == "mixed-tuple")
    tools.setup_runner(mixed)
    byte_exe = tools.directory/"layout-control-byte"
    tools.link(obj,byte_exe)
    assert tools.execute_bytes(byte_exe,struct.pack("<128Q",256,*([0]*127)))[0] == 2
    previous = adapter.runner_source
    try:
        adapter.runner_source = lambda ssa: previous(ssa).replace("sizeof(args)-used","1").replace("sizeof(out)-used","1").replace("sizeof(query)-used","1")
        tools.setup_runner(first)
        one = tools.directory/"layout-control-bytewise"
        tools.link(obj,one)
        assert tools.execute_bytes(one,data)[:2] == (0,expected)
        assert tools.execute_bytes(one,b"","Q")[:2] == (0,b"\0"*1032)
        for name,change in (("partial",lambda text:text.replace("while(used<sizeof(out))","while(used<7)").replace("sizeof(out)-used","7-used")),
                            ("overlong",lambda text:text.replace("anvl_p03(args,out);","anvl_p03(args,out); if(call3(1,1,(long)out,1)!=1) return 2;"))):
            adapter.runner_source = lambda ssa,change=change:change(previous(ssa))
            tools.setup_runner(first)
            bad_exe = tools.directory/("layout-control-"+name)
            tools.link(obj,bad_exe)
            code,out,_ = tools.execute_bytes(bad_exe,data)
            assert code == 0
            try: adapter.decode(out,first,"control")
            except ValueError: pass
            else: raise AssertionError(name+" output accepted")
    finally: adapter.runner_source = previous
    print("PASS 20 actual SDK, scalar-width, containment and framing controls",flush=True)


def main():
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    producer = ROOT/"target/native-backend-001/bridge-linux/debug/anvl-native-layout-bridge"
    corpus = list(adapter.exported(producer))
    pins = {path:file_hash(HERE/path) for path in PINS}
    tools = adapter.LayoutTools()
    print("Layout native attempt: "+str(tools.directory),flush=True)
    controls(tools,corpus)
    results = []
    for case,sent,response,ssa in corpus:
        expected = [r["ssa"] for r in response["observations"]]
        query = adapter.query_expectation(ssa)
        for route in ("N01","N02","N03"):
            for level in (0,2):
                name = f"layout-{case['id']}-{ssa['target_width']}-{route}-O{level}"
                exe = tools.compile(ssa,route,level,name)
                for filename,value in (("request",sent),("ssa",ssa),("expected",expected)):
                    (exe.parent/(filename+".json")).write_bytes(canonical(value))
                code,out,error = tools.execute_bytes(exe,adapter.encode(sent["inputs"],ssa))
                (exe.parent/"stdout.bin").write_bytes(out)
                (exe.parent/"stderr.bin").write_bytes(error)
                assert code == 0,(name,code,error)
                actual = adapter.decode(out,ssa,case["id"])
                (exe.parent/"actual.json").write_bytes(canonical(actual))
                assert canonical(actual) == canonical(expected),(name,"complete observation mismatch")
                code,qout,error = tools.execute_bytes(exe,b"","Q")
                (exe.parent/"query.bin").write_bytes(qout)
                (exe.parent/"query-expected.bin").write_bytes(query)
                (exe.parent/"query-stderr.bin").write_bytes(error)
                assert code == 0 and qout == query,(name,"native layout query mismatch",qout.hex(),query.hex())
                count = struct.unpack("<129Q",query)[0]
                results.append({"id":name,"case":case["id"],"width":ssa["target_width"],"route":route,"level":level,
                    "observations":len(actual),"observation_sha256":sha256(canonical(actual)),"fixture_sha256":response["fixture_sha256"],
                    "ssa_sha256":response["ssa_sha256"],"executable_sha256":file_hash(exe),"binding_sha256":file_hash(exe.parent/"binding.json"),
                    "stdout_sha256":sha256(out),"query_sha256":sha256(qout),"aggregate_query_records":count,"processes":2})
                print(f"PASS {name}: {len(actual)} complete observations, {count} queried aggregate types",flush=True)
    assert len(results) == 108 and sum(r["observations"] for r in results) == 1836
    assert sum(r["processes"] for r in results) == 216 and sum(r["aggregate_query_records"] for r in results) == 84
    assert sum(r["aggregate_query_records"] > 0 for r in results) == 72
    qualify()
    assert all(file_hash(HERE/path) == digest for path,digest in pins.items()),"layout campaign inputs changed"
    summary = {"schema":"anvl-native-layout-execution/1","status":"passed","results":results,"native_observations":1836,
               "query_frames":108,"nonempty_query_frames":72,"aggregate_query_records":84,"sdk_containment_protocol_controls":20,
               "producer_sha256":file_hash(producer),"input_hashes":pins,"commands_sha256":file_hash(tools.directory/"commands.json")}
    (tools.directory/"layout-native.json").write_bytes(canonical(summary))
    print(json.dumps({"status":"passed","evidence":str(tools.directory/"layout-native.json")}),flush=True)


if __name__ == "__main__": main()
