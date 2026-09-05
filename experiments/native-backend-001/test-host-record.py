"""Exact graph-host source evidence; does not claim native host execution."""
import copy
import json
import re

from bridge import canonical, sha256
from host import CONTRACT
from native import HERE, ROOT, file_hash


def check(record):
    def require(ok, message):
        if not ok: raise ValueError(message)
    def digest(value):
        return isinstance(value,str) and re.fullmatch(r"[0-9a-f]{64}",value)
    try:
        require(record["schema"] == "anvl-native-host-source-evidence/1" and record["status"] == "host_export_qualified_native_execution_pending", "host evidence scope")
        freeze = json.loads((HERE/"host-fixture-freeze.json").read_bytes())
        require(record["fixture_freeze_sha256"] == file_hash(HERE/"host-fixture-freeze.json"), "host fixture freeze")
        require(freeze["schema"] == "anvl-native-host-fixture-freeze/1" and freeze["state"] == "qualified_and_frozen_before_native_host_lowering", "freeze scope")
        pins = {"host-bridge/Cargo.toml","host-bridge/Cargo.lock","host-bridge/build.rs","host-bridge/src/main.rs",
                "host.py","test-host.py","p03-host-contract.json","p03-host-amendments.md"}
        require(set(freeze["input_hashes"]) == pins, "host input inventory")
        for path,expected in freeze["input_hashes"].items():
            require(file_hash(HERE/path) == expected, "changed host producer input: " + path)
        for path,expected in CONTRACT["fixture_origin"].items():
            require(file_hash(ROOT/path) == expected, "changed origin input: " + path)
        expected = {(c["id"],width):len(c["inputs"]) for c in CONTRACT["cases"] for width in (32,64)}
        require(set(record["hosts"]) == {"windows","ubuntu_wsl"}, "missing host")
        for name,host in record["hosts"].items():
            require(host["schema"] == "anvl-native-host-source-execution/1" and host["status"] == "passed", "unfinished host export")
            require(len(host["cells"]) == 12 and {(c["id"],c["width"]) for c in host["cells"]} == set(expected), "missing/duplicate host cells")
            require(canonical(host["cells"]) == canonical(freeze["cells"]), "host fixture/observation correspondence")
            for cell in host["cells"]:
                require(type(cell["observations"]) is int and cell["observations"] == expected[cell["id"],cell["width"]], "cell observations")
                require(all(digest(cell[k]) for k in ("fixture_sha256","ssa_sha256","observation_sha256")), "cell digest")
            for key,count in {"oracle_observations":2052,"exact_replays":12,"transport_faults":42,"process_rejections":3,"native_executions":0}.items():
                require(type(host[key]) is int and host[key] == count, "host count/scope: " + key)
            require(host["producer_sha256"] == freeze["hosts"][name]["producer_sha256"], "host producer binding")
            for key in ("report","log"):
                require((ROOT/host[key]).resolve().is_relative_to((ROOT/"target/native-backend-001").resolve()), "host artifact outside task scratch")
                require(digest(host[key+"_sha256"]), "host artifact digest")
            original = {k:v for k,v in host.items() if k not in ("report","report_sha256","log","log_sha256")}
            require(sha256(canonical(original)) == host["report_sha256"], "captured host report binding")
    except (KeyError,TypeError,OSError) as error:
        raise ValueError("malformed or missing host evidence") from error


def main():
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    record = json.loads((HERE/"host-source-results.json").read_bytes())
    check(record)
    faults = ("scope","freeze","missing_host","missing_cell","duplicate_cell","fixture","ssa","observation",
              "count","native_claim","replay","mutations","input_controls","producer","report","path")
    for fault in faults:
        bad = copy.deepcopy(record)
        host = bad["hosts"]["windows"]
        if fault == "scope": bad["status"] = "P03 complete"
        elif fault == "freeze": bad["fixture_freeze_sha256"] = "0"*64
        elif fault == "missing_host": bad["hosts"].pop("ubuntu_wsl")
        elif fault == "missing_cell": host["cells"].pop()
        elif fault == "duplicate_cell": host["cells"][-1] = host["cells"][0]
        elif fault in ("fixture","ssa","observation"): host["cells"][0][fault+"_sha256"] = "0"*64
        elif fault == "count": host["oracle_observations"] = 2051
        elif fault == "native_claim": host["native_executions"] = 1
        elif fault == "replay": host["exact_replays"] = 11
        elif fault == "mutations": host["transport_faults"] = 41
        elif fault == "input_controls": host["process_rejections"] = 2
        elif fault == "producer": host["producer_sha256"] = "0"*64
        elif fault == "report": host["report_sha256"] = "0"*64
        else: host["report"] = "../outside-task"
        try: check(bad)
        except ValueError: pass
        else: raise AssertionError(f"escaped host evidence control: {fault}")
    for host in record["hosts"].values():
        for path,digest in ((host["report"],host["report_sha256"]),(host["log"],host["log_sha256"])):
            local = ROOT/path
            if local.exists(): assert file_hash(local) == digest, "changed local host evidence"
    print("Host recorded source evidence: 2052 graph/SSA/independent observations per host; 16 corrupt records rejected; no native host execution claim")


if __name__ == "__main__": main()
