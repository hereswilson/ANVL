"""Pinned layout fixtures and separate-tag transport; no oracle in emission."""
import importlib
import json
import pathlib
import struct
import subprocess

import native
from bridge import canonical, sha256
from layout import CONTRACT, request, verify_response
from native import HERE, ROOT, file_hash

admit = importlib.import_module("layout-lower")
emit = importlib.import_module("layout-emit")


class LayoutTools(importlib.import_module("calls-native").CallsTools):
    def setup_runner(self,ssa):
        text = runner_source(ssa)
        key = sha256(text.encode())
        self.runner_source = self.directory/("layout-runner-"+key[:16]+".c")
        self.runner_object = self.runner_source.with_suffix(".o")
        if not self.runner_object.exists():
            self.runner_source.write_text(text,encoding="utf-8")
            self.c_object(self.runner_source,self.runner_object,0,"gnu11")
        if file_hash(self.runner_source) != key: raise ValueError("changed layout runner source")
        if not (self.directory/"start.o").exists():
            self.checked([self.tools["as"],"--64","-o",self.directory/"start.o",HERE/"start.s"])

    def compile(self,ssa,route,level,name):
        if type(level) is not int or level not in (0,2): raise ValueError("layout optimization level")
        self.setup_runner(ssa)
        # ponytail: reuse the pinned sequential compilation pipeline; an explicit
        # callback replaces this scoped hook only if compilation becomes parallel.
        previous = native.lower
        try:
            native.lower = emit.lower
            exe = native.NativeTools.compile(self,ssa,route,level,name)
        finally: native.lower = previous
        path = exe.parent/"binding.json"
        binding = json.loads(path.read_bytes())
        binding.update({"abi":"anvl-native-layout-plan/1","abi_sha256":file_hash(HERE/"layout-native-plan.json"),
            "runner_source":str(self.runner_source),"runner_source_sha256":file_hash(self.runner_source),
            "runner_object":str(self.runner_object),"runner_object_sha256":file_hash(self.runner_object)})
        path.write_bytes(canonical(binding))
        return exe


def runner_source(ssa):
    params = admit.validate(ssa)["fn"]["parameters"]
    path = HERE/"p03-runner.c"
    if file_hash(path) != CONTRACT["origin"]["experiments/native-backend-001/p03-runner.c"]: raise ValueError("changed original P03 runner")
    source = path.read_text()
    changes = {
        "extern void anvl_p03(const u64*,u64*);":"extern void anvl_p03(const u64*,u64*);\nextern void anvl_layout(u64*);",
        "types[i]==2 ? 1 : 0":"types[i]==2 ? 1 : types[i]==3 ? 4294967295ULL : types[i]==4 ? 18446744073709551615ULL : 0",
        "char mode=argv[1][0];":"char mode=argv[1][0];\n        if(mode=='Q') { u64 query[129]={0},used=0; anvl_layout(query); while(used<sizeof(query)) { long wrote=call3(1,1,(long)((char*)query+used),sizeof(query)-used); if(wrote<=0) return 2; used+=(u64)wrote; } return 0; }"
    }
    for old,new in changes.items():
        if source.count(old) != 1: raise ValueError("changed layout runner seam")
        source = source.replace(old,new)
    table = [1 if t == "u8" else 3 if ssa["target_width"] == 32 else 4 for t in params]+[0]*(128-len(params))
    return "static const unsigned long long types[128]={"+",".join(map(str,table))+"};\n"+source


def exported(producer):
    producer = pathlib.Path(producer).resolve(strict=True)
    freeze = json.loads((HERE/"layout-fixture-freeze.json").read_bytes())
    if file_hash(producer) not in freeze["producer_sha256"].values(): raise ValueError("layout producer identity")
    for path,digest in freeze["input_hashes"].items():
        if file_hash(HERE/path) != digest: raise ValueError("layout source input changed: "+path)
    for path,digest in CONTRACT["origin"].items():
        if file_hash(ROOT/path) != digest: raise ValueError("layout origin changed: "+path)
    for case in CONTRACT["cases"]:
        for width in (32,64):
            sent = request(case,width)
            result = subprocess.run([str(producer)],input=canonical(sent),capture_output=True,check=True,timeout=60)
            if len(result.stdout) > 4194304: raise ValueError("layout producer output bound")
            response = json.loads(result.stdout)
            ssa = verify_response(sent,response)
            cell = next(c for c in freeze["cells"] if (c["id"],c["width"]) == (case["id"],width))
            if response["fixture_sha256"] != cell["fixture_sha256"] or sha256(canonical(ssa)) != cell["ssa_sha256"] or sha256(canonical(response["observations"])) != cell["observation_sha256"]:
                raise ValueError("changed frozen layout export")
            admit.validate(ssa)
            yield case,sent,response,ssa


def encode(rows,ssa):
    params = admit.validate(ssa)["fn"]["parameters"]
    if not isinstance(rows,list) or not 1 <= len(rows) <= 64: raise ValueError("layout input row bound")
    for row in rows:
        if not isinstance(row,list) or len(row) != len(params) or any(type(v) is not int or not 0 <= v < (256 if t == "u8" else 1<<ssa["target_width"]) for v,t in zip(row,params)):
            raise ValueError("layout input type/range")
    return b"".join(struct.pack("<128Q",*row,*([0]*(128-len(row)))) for row in rows)


def decode(data,ssa,identifier):
    context = admit.validate(ssa)
    if not isinstance(data,bytes) or not data or len(data)%1032 or len(data) > 64*1032: raise ValueError("layout output frame")
    result = []
    sites = {s["node_ordinal"] for s in context["fn"]["source_subjects"]}
    for words in struct.iter_unpack("<129Q",data):
        cursor = 1
        def value(ty):
            nonlocal cursor
            if isinstance(ty,str):
                word = words[cursor]
                cursor += 1
                if word >= (256 if ty == "u8" else 1<<ssa["target_width"]): raise ValueError("noncanonical layout scalar")
                return {"kind":"unsigned","width":"u8" if ty == "u8" else "usize"+str(ssa["target_width"]),"value":word}
            values = [value(t) for t in admit.fields(ty,context["records"])]
            if "tuple" in ty: return {"kind":"tuple","elements":values}
            if "array" in ty: return {"kind":"array","element_type":"usize","elements":values}
            return {"kind":"record","definition":ty["nominal"],"fields":values}
        if words[0] == 0:
            outcome = {"return":value(context["fn"]["result"])}
        elif words[0] == 1:
            if words[1] not in (1,2) or words[2] not in sites: raise ValueError("layout panic fields")
            outcome = {"panic":{"definition":ssa["names"][ssa["entry"]],"node_ordinal":words[2],"payload":"Overflow" if words[1] == 1 else "Bounds"}}
            cursor = 3
        else: raise ValueError("layout output tag")
        if any(words[cursor:]): raise ValueError("layout nonzero output padding")
        result.append({"schema":"anvl-m1f-observation/1","id":identifier,"status":"complete","outcome":outcome,
                       "invalid":None,"limit":None,"host_events":[],"allocation_events":[],"inout_outputs":[]})
    return result


def query_expectation(ssa):
    context = admit.validate(ssa)
    types = {}
    def collect(ty):
        if isinstance(ty,str) or "checked" in ty: return
        types[canonical(ty)] = ty
        for field in admit.fields(ty,context["records"]): collect(field)
    for _,_,ty in context["defs"].values(): collect(ty)
    words = [len(types)]
    for key in sorted(types):
        item = admit.memory_layout(types[key],ssa["target_width"],context["records"])
        words.extend((item["size"],item["alignment"],len(item["offsets"]),*item["offsets"]))
    if len(words) > 129: raise ValueError("layout query bound")
    return struct.pack("<129Q",*words,*([0]*(129-len(words))))
