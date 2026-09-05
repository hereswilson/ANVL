"""Actual graph/SSA exports, independent host replay and hostile transport."""
import argparse
import copy
import json
import pathlib
import subprocess

from bridge import canonical, sha256
from host import CONTRACT, request, verify_response
from native import ROOT, file_hash


def main():
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    parser = argparse.ArgumentParser()
    parser.add_argument("producer",type=pathlib.Path)
    parser.add_argument("--output",type=pathlib.Path)
    args = parser.parse_args()
    producer = args.producer.resolve(strict=True)
    for path,digest in CONTRACT["fixture_origin"].items():
        assert file_hash(ROOT/path) == digest, ("stale frozen host input",path)
    def run(sent):
        process = subprocess.run([str(producer)],input=canonical(sent),capture_output=True,timeout=60,check=True)
        assert len(process.stdout) <= 4*1024*1024, "host export output limit"
        received = json.loads(process.stdout)
        ssa = verify_response(sent,received)
        return received,ssa
    cells,observations = [],0
    for case in CONTRACT["cases"]:
        for width in (32,64):
            sent = request(case,width,case["inputs"])
            received,ssa = run(sent)
            assert canonical(received) == canonical(run(sent)[0]), "host deterministic replay"
            count = len(received["observations"])
            observations += count
            cells.append({"id":case["id"],"width":width,"observations":count,
                          "fixture_sha256":received["fixture_sha256"],"ssa_sha256":received["ssa_sha256"],
                          "observation_sha256":sha256(canonical(received["observations"]))})
    assert len(cells) == 12 and observations == 2052
    faults = ("schema","id","width","input_hash","ssa_digest","fixture_digest","entry","graph_width",
              "row_count","ordinal","argument","host_input","correlated_event_omission","correlated_event_order",
              "correlated_extra_event","correlated_inout","correlated_panic_owner","correlated_panic_site",
              "correlated_panic_payload","incomplete","extra_field")
    case = next(c for c in CONTRACT["cases"] if c["id"] == "nested-panic")
    for width in (32,64):
        sent = request(case,width,[42])
        received,_ = run(sent)
        for fault in faults:
            bad = copy.deepcopy(received)
            row = bad["observations"][0]
            if fault == "schema": bad["schema"] = "unknown"
            elif fault == "id": bad["id"] = "other"
            elif fault == "width": bad["target_width"] = 16
            elif fault == "input_hash": bad["inputs_sha256"] = "0"*64
            elif fault == "ssa_digest": bad["ssa_sha256"] = "0"*64
            elif fault == "fixture_digest": bad["fixture_sha256"] = "0"*64
            elif fault == "entry": bad["program"]["entry"] = "0"*64
            elif fault == "graph_width": bad["program"]["target_width"] = 16
            elif fault == "row_count": bad["observations"] = []
            elif fault == "ordinal": row["ordinal"] = True
            elif fault == "argument": row["argument"] = 41
            elif fault == "host_input": row["host"][0]["response"]["value"] = 41
            elif fault == "extra_field": bad["extra"] = None
            else:
                for name in ("primary","ssa"):
                    observation = row[name]
                    if fault == "correlated_event_omission": observation["host_events"].pop()
                    elif fault == "correlated_event_order": observation["host_events"].reverse()
                    elif fault == "correlated_extra_event": observation["host_events"].append(copy.deepcopy(observation["host_events"][0]))
                    elif fault == "correlated_inout": observation["inout_outputs"][0]["value"] = 42
                    elif fault == "correlated_panic_owner": observation["outcome"]["panic"]["definition"] = "b"*64
                    elif fault == "correlated_panic_site": observation["outcome"]["panic"]["node_ordinal"] += 1
                    elif fault == "correlated_panic_payload": observation["outcome"]["panic"]["payload"] = "Overflow"
                    elif fault == "incomplete": observation["status"] = "limit"
                    else: raise AssertionError(fault)
            try: verify_response(sent,bad)
            except ValueError: pass
            else: raise AssertionError(f"escaped host transport fault: {fault}")
    for raw in (b"{}",b"not json",b"x"*1048577):
        process = subprocess.run([str(producer)],input=raw,capture_output=True,timeout=60)
        assert process.returncode == 2 and json.loads(process.stdout)["schema"] == "anvl-native-host-error/1"
    report = {"schema":"anvl-native-host-source-execution/1","status":"passed","cells":cells,
              "oracle_observations":observations,"exact_replays":12,"transport_faults":len(faults)*2,
              "process_rejections":3,"producer_sha256":file_hash(producer),"native_executions":0}
    if args.output:
        path = args.output.resolve()
        assert path.is_relative_to((ROOT/"target/native-backend-001").resolve()), "report outside task scratch"
        path.write_bytes(canonical(report))
    print(json.dumps(report),flush=True)


if __name__ == "__main__": main()
