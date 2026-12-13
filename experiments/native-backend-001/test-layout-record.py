"""Recorded layout source/admission evidence, not native execution evidence."""
import copy
import functools
import json
import re
import subprocess
import tomllib

from bridge import canonical, sha256
from layout import CONTRACT, inputs
from lower import keys, require
from native import HERE, ROOT, file_hash


HISTORICAL_REVISION = "ec9216086f957bfa0d928dbeb66aa6242f1b96db"


@functools.cache
def historical_bytes(path):
    """Read Git content in its captured checkout form."""
    require(isinstance(path, str) and re.fullmatch(r"[A-Za-z0-9_./-]+", path)
            and not path.startswith("/") and all(p not in ("", ".", "..") for p in path.split("/")),
            "invalid historical layout path")
    result = subprocess.run(["git", "-C", str(ROOT), "show", HISTORICAL_REVISION + ":" + path],
                            capture_output=True, timeout=10)
    require(result.returncode == 0, "historical layout bytes unavailable: " + path)
    content = result.stdout
    # This one frozen receipt captured a CRLF-generated corpus; Git stores LF.
    # Reconstruct that exact checkout from immutable content, not today's file.
    if path == "experiments/independent-semantics-001/production-corpus.json":
        require(b"\r" not in content, "historical corpus Git line endings changed")
        content = content.replace(b"\n", b"\r\n")
    return content


def historical_file_hash(path):
    return sha256(historical_bytes(path))


def check_live_inputs(record=None):
    """Current build inputs are not evidence of rerunning the historical campaign."""
    if record is None:
        record = json.loads((HERE / "layout-live-inputs.json").read_bytes())
    keys(record, "schema historical_revision frozen_contract_sha256 origin producer_inputs")
    require(record["schema"] == "anvl-layout-live-inputs/1" and
            record["historical_revision"] == HISTORICAL_REVISION, "live layout identity")
    require(record["frozen_contract_sha256"] == file_hash(HERE / "p03-layout-contract.json"),
            "live layout contract binding")
    freeze = json.loads((HERE / "layout-fixture-freeze.json").read_bytes())
    require(set(record["origin"]) == set(CONTRACT["origin"]), "live layout origin inventory")
    require(set(record["producer_inputs"]) == set(freeze["input_hashes"]) | {"test-layout-record.py"},
            "live layout producer inventory")
    for base, field in ((ROOT, "origin"), (HERE, "producer_inputs")):
        for path, expected in record[field].items():
            require(isinstance(expected, str) and re.fullmatch(r"[0-9a-f]{64}", expected)
                    and file_hash(base / path) == expected, "changed live layout input: " + path)
    return record


def check(record):
    def equal(actual,expected,label): require(canonical(actual) == canonical(expected),"layout evidence: "+label)
    def digest(value): return isinstance(value,str) and re.fullmatch(r"[0-9a-f]{64}",value)
    def receipt(path,expected):
        require(isinstance(path,str) and digest(expected),"layout receipt type")
        local = (ROOT/path).resolve()
        require(local.is_relative_to((ROOT/"target/native-backend-001").resolve()),"layout receipt outside scratch")
        # A portable historical record need not ship scratch. If retained, verify
        # it; absence never becomes a fresh execution result.
        if local.exists(): require(file_hash(local) == expected,"changed retained layout receipt")
    try:
        keys(record,"schema status fixture_freeze_sha256 hosts admission implementation_hashes dependencies limitations")
        equal(record["schema"],"anvl-native-layout-source-evidence/1","schema")
        equal(record["status"],"layout_export_and_admission_qualified_native_execution_pending","scope")
        equal(record["fixture_freeze_sha256"],file_hash(HERE/"layout-fixture-freeze.json"),"freeze hash")
        freeze = json.loads((HERE/"layout-fixture-freeze.json").read_bytes())
        equal(freeze["schema"],"anvl-native-layout-fixture-freeze/1","freeze schema")
        equal(freeze["state"],"qualified_and_frozen_before_native_layout_lowering","freeze scope")
        equal(freeze["native_executions"],0,"freeze native count")
        equal(sorted(freeze["input_hashes"]),sorted(("layout-bridge/Cargo.toml","layout-bridge/Cargo.lock","layout-bridge/build.rs",
              "layout-bridge/src/main.rs","layout.py","test-layout.py","p03-layout-contract.json")),"producer pin inventory")
        check_live_inputs()
        for path,expected in freeze["input_hashes"].items(): equal(historical_file_hash("experiments/native-backend-001/"+path),expected,"historical producer input: "+path)
        for path,expected in CONTRACT["origin"].items(): equal(historical_file_hash(path),expected,"historical origin: "+path)
        expected_cells = {(c["id"],w):len(inputs(c,w)) for c in CONTRACT["cases"] for w in (32,64)}
        equal(sorted(record["hosts"]),["ubuntu_wsl","windows"],"host inventory")
        for name,host in record["hosts"].items():
            keys(host,"schema status cells oracle_observations exact_replays transport_faults process_rejections native_executions producer_sha256 report report_sha256 log log_sha256")
            equal(host["schema"],"anvl-native-layout-source-execution/1","host schema")
            equal(host["status"],"passed","host status")
            equal(host["cells"],freeze["cells"],"frozen cells")
            require(len(host["cells"]) == 18 and {(c["id"],c["width"]) for c in host["cells"]} == set(expected_cells),"layout cell inventory")
            for cell in host["cells"]:
                keys(cell,"id width observations fixture_sha256 ssa_sha256 observation_sha256")
                require(type(cell["width"]) is int,"layout cell width type")
                equal(cell["observations"],expected_cells[cell["id"],cell["width"]],"cell observation count")
                require(all(digest(cell[k]) for k in ("fixture_sha256","ssa_sha256","observation_sha256")),"layout cell hashes")
            for key,value in {"oracle_observations":306,"exact_replays":18,"transport_faults":40,"process_rejections":3,"native_executions":0}.items(): equal(host[key],value,"host "+key)
            equal(host["producer_sha256"],freeze["producer_sha256"][name],"producer identity")
            for key in ("report","log"): receipt(host[key],host[key+"_sha256"])
            original = {k:v for k,v in host.items() if k not in ("report","report_sha256","log","log_sha256")}
            equal(sha256(canonical(original)),host["report_sha256"],"embedded report hash")
        admission = record["admission"]
        keys(admission,"schema status accepted rejected constant_admissions constant_rejections layout_math_checks native_executions hosts")
        for key,value in {"schema":"anvl-native-layout-admission-tests/1","status":"passed","accepted":18,"rejected":78,"constant_admissions":4,"constant_rejections":12,"layout_math_checks":12,"native_executions":0}.items(): equal(admission[key],value,"admission "+key)
        equal(sorted(admission["hosts"]),["ubuntu_wsl","windows"],"admission hosts")
        for host in admission["hosts"].values():
            keys(host,"log log_sha256")
            receipt(host["log"],host["log_sha256"])
        equal(sorted(record["implementation_hashes"]),["layout-lower.py","test-layout-lower.py"],"admission implementation inventory")
        for path,expected in record["implementation_hashes"].items(): equal(file_hash(HERE/path),expected,"admission code: "+path)
        dependencies = record["dependencies"]
        keys(dependencies,"external_packages root_lock_sha256 status")
        equal(dependencies["external_packages"],23,"external package count")
        equal(dependencies["status"],"all_layout_external_name_version_source_checksum_entries_matched_root_lock_at_capture","dependency scope")
        require(digest(dependencies["root_lock_sha256"]),"root lock receipt")
        lock = historical_bytes("experiments/native-backend-001/layout-bridge/Cargo.lock")
        external = [p for p in tomllib.loads(lock.decode())["package"] if "source" in p]
        equal(len(external),23,"actual external package count")
        root_lock = historical_bytes("Cargo.lock")
        equal(sha256(root_lock),dependencies["root_lock_sha256"],"historical root lock")
        root = tomllib.loads(root_lock.decode())["package"]
        require(all(any(all(p.get(k) == q.get(k) for k in ("name","version","source","checksum")) for q in root) for p in external),"external lock correspondence")
        require(isinstance(record["limitations"],list) and len(record["limitations"]) >= 4 and all(isinstance(v,str) and v for v in record["limitations"]),"layout limitations")
    except (KeyError,TypeError,IndexError,OSError) as error:
        raise ValueError("malformed or missing layout evidence") from error


def main():
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    record = json.loads((HERE/"layout-source-results.json").read_bytes())
    check(record)
    faults = ("scope","freeze","missing_host","missing_cell","duplicate_cell","fixture","ssa","observation",
              "count","native_claim","native_boolean","replay","transport","process","producer","report","path",
              "admission_count","admission_native","admission_host","implementation","dependencies","admission_status","extra")
    for fault in faults:
        bad = copy.deepcopy(record)
        host = bad["hosts"]["windows"]
        if fault == "scope": bad["status"] = "P03 complete"
        elif fault == "freeze": bad["fixture_freeze_sha256"] = "0"*64
        elif fault == "missing_host": bad["hosts"].pop("ubuntu_wsl")
        elif fault == "missing_cell": host["cells"].pop()
        elif fault == "duplicate_cell": host["cells"][-1] = host["cells"][0]
        elif fault in ("fixture","ssa","observation"): host["cells"][0][fault+"_sha256"] = "0"*64
        elif fault == "count": host["oracle_observations"] = 305
        elif fault == "native_claim": host["native_executions"] = 1
        elif fault == "native_boolean": host["native_executions"] = False
        elif fault == "replay": host["exact_replays"] = 17
        elif fault == "transport": host["transport_faults"] = 39
        elif fault == "process": host["process_rejections"] = 2
        elif fault == "producer": host["producer_sha256"] = "0"*64
        elif fault == "report": host["report_sha256"] = "0"*64
        elif fault == "path": host["report"] = "../outside-task"
        elif fault == "admission_count": bad["admission"]["rejected"] = 77
        elif fault == "admission_native": bad["admission"]["native_executions"] = False
        elif fault == "admission_host": bad["admission"]["hosts"].pop("ubuntu_wsl")
        elif fault == "implementation": bad["implementation_hashes"]["layout-lower.py"] = "0"*64
        elif fault == "dependencies": bad["dependencies"]["external_packages"] = 24
        elif fault == "admission_status": bad["admission"]["status"] = "pending"
        else: host["inferred_native_equivalence"] = True
        try: check(bad)
        except ValueError: pass
        else: raise AssertionError((fault,"escaped layout evidence control"))
    print("Layout source record: 306 independent observations per host; 78 SSA rejections per host; 24 corrupt records rejected; no native layout execution claim",flush=True)


if __name__ == "__main__": main()
