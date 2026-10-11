"""Closed-template translation checking, deliberately distinct from arbitrary LLVM proof.

Reuses SSA admission, not emitter functions. Exact spelling is restrictive;
rejecting an equivalent schedule is a measured cost, never proof it is wrong.
"""
import copy
import json
import pathlib
import struct
import sys
import time

from bridge import canonical, request, sha256, verify_response
from lower import CONTRACT, validate
from native import HERE, ROOT, decode, file_hash
from batch_common import fixtures, start, finish, save

OBLIGATIONS=["closed-ssa","full-parameter-domain","control-flow-and-phis","guarded-operators","exact-panic-sites","whole-ir-no-extra-code"]


def expected_ir(ssa):
    fn,definitions,incoming,edge_map=validate(ssa)
    symbols={"add":"add","subtract":"sub","multiply":"mul","divide":"udiv","remainder":"urem"}
    operators={i["operation"]["operator"] for b in fn["blocks"] for i in b["instructions"] if i["operation"]["kind"] == "checked_binary"}
    lines=[f'target triple = "{CONTRACT["native_triple"]}"',f'target datalayout = "{CONTRACT["data_layout"]}"']
    for op in sorted(operators):
        lines += [f"define private i64 @checked_{op}(i64 %l, i64 %r, i64 %p) {{","entry:"]
        if op in ("subtract","divide","remainder"):
            condition="ult i64 %l, %r" if op == "subtract" else "eq i64 %r, 0"
            lines += ["%bad = icmp "+condition,"br i1 %bad, label %panic, label %ok","panic:","ret i64 %p","ok:",f"%v = {symbols[op]} i64 %l, %r","ret i64 %v","}"]
        else:
            lines += [f"%v = {symbols[op]} i64 %l, %r","%bad = icmp ugt i64 %v, 255","%out = select i1 %bad, i64 %p, i64 %v","ret i64 %out","}"]
    lines += ["define i64 @anvl_probe(i64 %a0, i64 %a1, i64 %a2) {","entry:","br label %b0"]
    for block in fn["blocks"]:
        bid=block["id"];lines.append(f"b{bid}:")
        for n,result in enumerate(block["parameters"]):
            items=[f"[ %a{n}, %entry ]"] if bid == 0 else [f"[ %v{e['arguments'][n]['id']}, %e{e['id']} ]" for _,e in incoming[bid]]
            lines.append(f"%v{result['id']} = phi i64 "+", ".join(items))
        for inst in block["instructions"]:
            vid=inst["results"][0]["id"];op=inst["operation"]
            if op["kind"] == "constant": lines.append(f"%v{vid} = add i64 0, {int(op['value'] or 0)}")
            elif op["kind"] == "copy": lines.append(f"%v{vid} = add i64 %v{op['value']}, 0")
            else:
                panic=(1<<63)+(inst["subject"]["node_ordinal"]<<8)+(2 if op["operator"] in ("divide","remainder") else 1)
                left,right=op["arguments"]
                lines.append(f"%v{vid} = call i64 @checked_{op['operator']}(i64 %v{left}, i64 %v{right}, i64 {panic-(1<<64)})")
        term=block["terminator"]
        outgoing=[edge for source,edge in edge_map.values() if source == bid]
        if not outgoing: lines.append(f"ret i64 %v{term['value']}")
        elif term["kind"] == "jump": lines.append(f"br label %e{outgoing[0]['id']}")
        else:
            checked=term["kind"] == "checked_switch"
            value=term["outcome" if checked else "condition"]
            yes,no=(outgoing[1],outgoing[0]) if checked else outgoing
            lines += [f"%c{bid} = icmp {'slt' if checked else 'ne'} i64 %v{value}, 0",f"br i1 %c{bid}, label %e{yes['id']}, label %e{no['id']}"]
    for eid,(_,edge) in edge_map.items(): lines += [f"e{eid}:",f"br label %b{edge['target']}"]
    return "\n".join(lines+["}",""])


def receipt(cell,text):
    return {"schema":"anvl-native-lowering-receipt/1","source_sha256":cell["request"]["source_sha256"],
            "ssa_sha256":sha256(canonical(cell["ssa"])),"ir_sha256":sha256(text.encode()),"entry":cell["ssa"]["entry"],
            "parameter_ranges":[[0,1 if t == "bool" else 255] for t in cell["ssa"]["functions"][0]["parameters"]],
            "obligations":OBLIGATIONS.copy()}


def check(cell,text,record):
    if canonical(record) != canonical(receipt(cell,text)): raise ValueError("false premise or stale receipt binding")
    if text != expected_ir(cell["ssa"]): raise ValueError("IR outside independently checked closed translation template")


def rare_mutation(text):
    prefix,body=text.split("define i64 @anvl_probe",1)
    original="entry:\nbr label %b0"
    replacement=("entry:\n%rare0 = icmp eq i64 %a0, 0\n%rare1 = icmp eq i64 %a1, 17\n"
                 "%rare2 = icmp eq i64 %a2, 19\n%rare3 = and i1 %rare0, %rare1\n%rare4 = and i1 %rare3, %rare2\n"
                 "br i1 %rare4, label %rare_bad, label %original_entry\nrare_bad:\nret i64 42\noriginal_entry:\nbr label %b0")
    if body.count(original) != 1: raise ValueError("rare mutant seam")
    body=body.replace(original,replacement)
    for arg in range(3): body=body.replace(f"[ %a{arg}, %entry ]",f"[ %a{arg}, %original_entry ]")
    return prefix+"define i64 @anvl_probe"+body


def run(tools):
    cell=fixtures()[0];report=start("P07",tools)
    # Obtain the candidate from the regular pipeline; only this campaign caller
    # invokes emission. The checker above never calls an emitter.
    from batch_common import emit_ir
    directory=tools.directory/"p07";directory.mkdir()
    source=emit_ir(tools,cell,"N02",directory);text=source.read_text()
    good=receipt(cell,text);check(cell,text,good)
    bads=[]
    for key in ("source_sha256","ir_sha256","entry"):
        bad=copy.deepcopy(good);bad[key]="0"*64;bads.append((key,text,bad))
    for key,value in (("parameter_ranges",[[0,0]]*3),("obligations",[]),("obligations",OBLIGATIONS[:-1])):
        bad=copy.deepcopy(good);bad[key]=value;bads.append((key,text,bad))
    for name,badtext in (("missing-division-guard",text.replace("%bad = icmp eq i64 %r, 0","%bad = icmp ne i64 %r, 0")),
                         ("wrong-panic-site",text.replace("-9223372036854775038","-9223372036854774782")),
                         ("branch-exchange",text.replace("label %e0, label %e1","label %e1, label %e0")),
                         ("rare-input-miscompile",rare_mutation(text)),
                         ("equivalent-spelling",text.replace("icmp eq i64 %r, 0","icmp eq i64 0, %r"))):
        if badtext == text: raise ValueError("no-op P07 mutation")
        bads.append((name,badtext,receipt(cell,badtext)))
    for name,badtext,record in bads:
        try: check(cell,badtext,record)
        except ValueError: report["results"].append({"id":name,"rejected":True,"scientific_class":"rigidity_cost" if name == "equivalent-spelling" else "negative_control"})
        else: raise AssertionError("P07 mutant accepted: "+name)
    producer=ROOT/"target/native-backend-001/bridge-linux/debug/anvl-native-probe-bridge"
    scalar_record=json.loads((HERE/"scalar-results.json").read_bytes())
    if file_hash(producer) != scalar_record["exhaustive"]["producer_sha256"]: raise ValueError("P07 producer drift")
    witness=request(cell["request"],64,[[False,17,19]])
    code,out,err=tools.run([producer],canonical(witness));assert code == 0 and not err
    response=json.loads(out);verify_response(witness,response)
    expected_witness=response["observations"][0]["ssa"]
    (directory/"witness.json").write_bytes(canonical({"request":witness,"response":response}))
    tools.setup_runner();report["executions"]=[]
    for name,candidate in (("baseline",text),("rare",rare_mutation(text)),("equivalent",text.replace("icmp eq i64 %r, 0","icmp eq i64 0, %r"))):
        for level in (0,2):
            ir=directory/f"{name}-O{level}.ll";ir.write_text(candidate)
            opt=ir.with_suffix(".optimized.ll");obj=ir.with_suffix(".o");exe=ir.with_suffix(".exe")
            tools.checked([tools.tools["opt"],f"-passes=default<O{level}>","-S",ir,"-o",opt])
            tools.checked([tools.tools["llc"],"-mtriple="+CONTRACT["native_triple"],"-mcpu=x86-64","-relocation-model=static","-filetype=obj",f"-O={level}",opt,"-o",obj])
            tools.link(obj,exe)
            rows=[[int(v) for v in row] for row in cell["request"]["inputs"]]
            code,out,err=tools.execute(exe,rows+[[0,17,19]])
            assert code == 0 and len(out) == 8*(len(rows)+1),(name,code,err)
            actual=[decode(w[0],cell["ssa"],cell["id"]) for w in struct.iter_unpack("<Q",out)]
            assert canonical(actual[:-1]) == canonical(cell["expected"]),"ordinary baseline mismatch"
            witness_matches=canonical(actual[-1]) == canonical(expected_witness)
            assert witness_matches == (name != "rare")
            (directory/f"{name}-O{level}.actual.json").write_bytes(canonical(actual))
            report["executions"].append({"id":name,"level":level,"ordinary_boundary_passes":len(rows),"witness_matches":witness_matches,"executable_sha256":file_hash(exe)})
    from p06 import parse_time
    samples=[]
    for repetition in range(6):
        metric=directory/f"checker-time-{repetition}.txt"
        code,out,err=tools.run([tools.tools["time"],"-f","%e %M %U %S %x","-o",metric,"--",sys.executable,"-B",__file__,"--check",source])
        assert code == 0 and not err,("checker measurement",code,err)
        samples.append({"repetition":repetition,"warmup":repetition == 0,**json.loads(out),**parse_time(metric.read_text())})
    report["checker_cost"]={"samples":samples,"receipt_bytes":len(canonical(good)),"checker_module_bytes":pathlib.Path(__file__).stat().st_size,
        "peak_rss_scope":"isolated checker Python process, including interpreter/module/fixture startup; not incremental allocation-only cost",
        "python_sha256":file_hash(sys.executable),
        "trusted_base":"shared closed SSA admission and canonical encoding; independent template semantics; source projection; Python runtime. LLVM remains trusted beyond this preoptimization boundary."}
    save(tools,"P07",report)
    return finish("P07",tools,report)


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 3 or sys.argv[1] != "--check": raise SystemExit("expected --check retained-ir")
    path=pathlib.Path(sys.argv[2]).resolve()
    if not path.is_relative_to(ROOT/"target/native-backend-001"): raise SystemExit("IR outside experiment scratch")
    cell=fixtures()[0];text=path.read_text();record=receipt(cell,text)
    started=time.perf_counter_ns()
    for _ in range(100): check(cell,text,record)
    print(json.dumps({"checks":100,"checking_ns":time.perf_counter_ns()-started}))
