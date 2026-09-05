"""Full fixed graph/SSA/independent matrix and corrupt response controls."""
import copy
import json
import pathlib
import subprocess
import sys

from bridge import canonical, sha256
from layout import CONTRACT, request, verify_response
from native import HERE, ROOT, file_hash


def main():
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    producer = pathlib.Path(sys.argv[1]).resolve(strict=True)
    for path,digest in CONTRACT["origin"].items(): assert file_hash(ROOT/path) == digest, path
    samples, cells = {}, []
    for case in CONTRACT["cases"]:
        for width in (32,64):
            sent = request(case,width)
            process = subprocess.run([str(producer)],input=canonical(sent),capture_output=True,timeout=60,check=True)
            assert len(process.stdout) < 4194304
            received = json.loads(process.stdout)
            verify_response(sent,received)
            repeat = subprocess.run([str(producer)],input=canonical(sent),capture_output=True,timeout=60,check=True)
            assert repeat.stdout == process.stdout, "layout exact replay"
            cells.append({"id":case["id"],"width":width,"observations":len(sent["inputs"]),
                "fixture_sha256":received["fixture_sha256"],"ssa_sha256":received["ssa_sha256"],
                "observation_sha256":sha256(canonical(received["observations"]))})
            if case["id"] == "usize-identity": samples[width] = (sent,received)
    faults = ("schema","id","target_width","inputs_sha256","fixture_sha256","ssa_sha256","program_body",
              "program_width","program_limits","program_arguments","ssa_width","ssa_entry","row_ordinal",
              "row_arguments","row_count","correlated_value","correlated_width","correlated_host","correlated_inout","boolean_value")
    for width,(sent,good) in samples.items():
        for fault in faults:
            bad = copy.deepcopy(good)
            if fault in ("schema","id","inputs_sha256","fixture_sha256","ssa_sha256"): bad[fault] = "wrong"
            elif fault == "target_width": bad[fault] = 64 if width == 32 else 32
            elif fault == "program_body": bad["program"]["definitions"][0]["body"]["binder"] = "other"
            elif fault == "program_width": bad["program"]["target_width"] = 16
            elif fault == "program_limits": bad["program"]["limits"]["transitions"] += 1
            elif fault == "program_arguments": bad["program"]["arguments"] = [{"type":"usize","value":0}]
            elif fault == "ssa_width": bad["ssa"]["target_width"] = 16
            elif fault == "ssa_entry": bad["ssa"]["entry"] = "0"*64
            elif fault == "row_ordinal": bad["observations"][0]["ordinal"] = 1
            elif fault == "row_arguments": bad["observations"][0]["arguments"] = [True]
            elif fault == "row_count": bad["observations"].pop()
            else:
                for key in ("primary","ssa"):
                    obs = bad["observations"][0][key]
                    if fault == "correlated_value": obs["outcome"]["return"]["value"] = 1
                    elif fault == "correlated_width": obs["outcome"]["return"]["width"] = "u64"
                    elif fault == "correlated_host": obs["host_events"] = [{}]
                    elif fault == "correlated_inout": obs["inout_outputs"] = [{}]
                    else: obs["outcome"]["return"]["value"] = False
            if fault != "ssa_sha256": bad["ssa_sha256"] = sha256(canonical(bad["ssa"]))
            if fault != "fixture_sha256": bad["fixture_sha256"] = sha256(canonical({"program":bad["program"],"ssa":bad["ssa"]}))
            try: verify_response(sent,bad)
            except ValueError: pass
            else: raise AssertionError((width,fault,"escaped response control"))
    good = canonical(samples[32][0])
    for payload in (b"{",b"x"*1048577,good+b"junk"):
        result = subprocess.run([str(producer)],input=payload,capture_output=True,timeout=60)
        assert result.returncode == 2 and json.loads(result.stdout)["schema"] == "anvl-native-layout-error/1"
    assert len(cells) == 18 and sum(c["observations"] for c in cells) == 306
    summary = {"schema":"anvl-native-layout-source-execution/1","status":"passed","cells":cells,
               "oracle_observations":306,"exact_replays":18,"transport_faults":40,"process_rejections":3,
               "native_executions":0,"producer_sha256":file_hash(producer)}
    if "--output" in sys.argv:
        path = pathlib.Path(sys.argv[sys.argv.index("--output")+1]).resolve()
        assert path.is_relative_to((ROOT/"target/native-backend-001").resolve()), "layout report outside scratch"
        path.write_bytes(canonical(summary))
    print(json.dumps(summary),flush=True)


if __name__ == "__main__": main()
