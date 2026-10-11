"""Reconcile the frozen grouping matrix; descriptive statistics, no pass threshold."""
import base64
import itertools
import json
import pathlib
import statistics
import sys

from summarize_metadata import matrix

HERE = pathlib.Path(__file__).resolve().parent
EVIDENCE = HERE / "compilation-limits-evidence"
HEADER = "implementation,engine,width,size,key_bytes,scenario,sample,ordinal,input_ns,input_base,input_requested,input_peak,run_ns,run_base,run_requested,run_peak,output_ns,output_base,output_requested,output_peak,reference_transitions,reference_elements,reference_logical_bytes,complete,limit,status"
KEY = ("implementation","engine","width","size","key_bytes","scenario")
PHASES = ("input","run","output")
COUNTERS = ("reference_transitions","reference_elements","reference_logical_bytes")


def parse(text, width, size, key_bytes, scenario):
    expected = set(itertools.product(("linear","indexed"),("reference","ssa"),(width,),(size,),(key_bytes,),(scenario,),("0","1","2","3")))
    rows = matrix(text,HEADER,KEY+("sample",),expected)
    stable = {}
    for ordinal,row in enumerate(rows):
        if set(row) != set(HEADER.split(",")) or any(value is None for value in row.values()):
            raise ValueError("malformed row")
        sample = int(row["sample"])
        cell = (2 if row["implementation"] == "indexed" else 0) + (row["engine"] == "ssa")
        if int(row["ordinal"]) != ordinal or ordinal != sample*4+(cell-sample)%4:
            raise ValueError("execution order changed")
        for phase,suffix in itertools.product(PHASES,("ns","base","requested","peak")):
            if int(row[phase+"_"+suffix]) < 0:
                raise ValueError("negative metric")
        if row["engine"] == "reference":
            if any(int(row[field]) <= 0 for field in COUNTERS):
                raise ValueError("invalid reference counter")
        elif any(row[field] != "NA" for field in COUNTERS):
            raise ValueError("fabricated SSA counters")
        if row["complete"] == "true":
            if row["limit"] != "None" or row["status"] != ("7" if scenario == "miss" else "0"):
                raise ValueError("unexpected completed outcome")
        elif row["complete"] == "false":
            if row["implementation"] != "linear" or row["status"] != "NA" or row["limit"] not in ("Some(ValueElements)","Some(Transitions)"):
                raise ValueError("unqualified stopped outcome")
        else:
            raise ValueError("invalid completion flag")
        key = tuple(row[field] for field in KEY)
        result = tuple(row[field] for field in ("complete","limit","status")+COUNTERS)
        if key in stable and stable[key] != result:
            raise ValueError("nondeterministic result/counters")
        stable[key] = result
    return rows


def stats(values):
    return {"median":statistics.median(values),"min":min(values),"max":max(values)}


def summarize(rows):
    grouped = {}
    for row in rows:
        if row["sample"] != "0":
            grouped.setdefault(tuple(row[field] for field in KEY),[]).append(row)
    result = []
    for key,samples in sorted(grouped.items()):
        if len(samples) != 3:
            raise ValueError("three measured samples required")
        first = samples[0]
        item = dict(zip(KEY,key)) | {"samples":3,"complete":first["complete"]=="true","limit":first["limit"],"status":first["status"]}
        for field in COUNTERS:
            item[field] = None if first[field]=="NA" else int(first[field])
        for phase,suffix in itertools.product(PHASES,("ns","base","requested","peak")):
            field=phase+"_"+suffix
            item[field]=stats([int(row[field]) for row in samples])
        # Sum actual observations BEFORE taking their median, not phase medians.
        for suffix in ("ns","requested"):
            item["total_"+suffix]=stats([sum(int(row[phase+"_"+suffix]) for phase in PHASES) for row in samples])
        result.append(item)
    return result


def run(platform):
    if platform not in ("windows","ubuntu"):
        raise ValueError("unknown platform")
    all_rows=[]
    receipts=[]
    for width,size,key_bytes,scenario in itertools.product(("32","64"),("32","4096"),("5","256"),("hit","miss","insert")):
        case=f"w{width}_{size}_{'long' if key_bytes=='256' else 'short'}_{scenario}"
        stem="index-cost-preflight" if platform=="windows" and case=="w32_4096_long_insert" else "index-cost-"+case
        path=EVIDENCE/f"{stem}-{platform}.envelope.json"
        envelope=json.loads(path.read_text(encoding="utf-8-sig"))
        if envelope["status"]!="exited" or envelope["exit_code"]!=0 or envelope["timeout_ms"]!=60000 or envelope["max_output_bytes"]!=1048576 or envelope["argv"][1]!=f"group_indexed::costs::{case}":
            raise ValueError(f"unqualified envelope {path.name}")
        decoded={}
        for stream in ("stdout","stderr"):
            if envelope[stream]["truncated"]:
                raise ValueError("truncated evidence")
            decoded[stream]=base64.b64decode(envelope[stream]["data"],validate=True).decode()
            log=(EVIDENCE/f"{stem}-{platform}.{stream}.log").read_text(encoding="utf-8-sig")
            if log.rstrip("\n")!=decoded[stream].rstrip("\n"):
                raise ValueError("decoded log mismatch")
        all_rows.extend(parse(decoded["stdout"],width,size,key_bytes,scenario))
        receipts.append(path.name)
    cells=summarize(all_rows)
    pairs=[]
    lookup={tuple(cell[field] for field in KEY):cell for cell in cells}
    for engine,width,size,key_bytes,scenario in itertools.product(("reference","ssa"),("32","64"),("32","4096"),("5","256"),("hit","miss","insert")):
        tail=(engine,width,size,key_bytes,scenario)
        linear,indexed=(lookup[(name,)+tail] for name in ("linear","indexed"))
        comparable=linear["complete"] and indexed["complete"]
        pairs.append(dict(zip(KEY[1:],tail)) | {"linear_complete":linear["complete"],"indexed_complete":indexed["complete"],
            "indexed_over_linear_total_ns":indexed["total_ns"]["median"]/linear["total_ns"]["median"] if comparable else None,
            "indexed_over_linear_run_ns":indexed["run_ns"]["median"]/linear["run_ns"]["median"] if comparable else None})
    return {"schema":"anvl-group-cost-summary/1","platform":platform,"raw_rows":len(all_rows),"warmups":96,"measured_rows":288,"cells":cells,"comparisons":pairs,"receipts":receipts,
        "scope":"Single admitted fold. Instrumented System requests/phase peak-extra, not RSS or total application memory. Phase baselines include harness fixtures and compiled programs. Compile/fixture/index construction, whole-stream accumulation, sorted rendering and observation teardown excluded. SSA counters unavailable. Ratios only for matched completed cells; three samples are descriptive, not statistical proof."}


if __name__=="__main__":
    result=run(sys.argv[1])
    if len(sys.argv)==3:
        # Generated evidence only; never overwrite an existing result.
        with pathlib.Path(sys.argv[2]).open("x",encoding="utf-8") as output:
            json.dump(result,output,indent=2)
            output.write("\n")
        print(json.dumps({key:result[key] for key in ("platform","raw_rows","warmups","measured_rows")}))
    else:
        print(json.dumps(result,indent=2))
