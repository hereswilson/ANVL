"""Exact P03 native evidence accounting, not a fresh native execution."""
import copy
import importlib
import json
import re

from bridge import canonical, sha256
from native import HERE, ROOT, file_hash

PINS = ("calls.py","calls-native.py","p03-native-abi.json","p03-runner.c","test-calls.py","test-calls-native.py",
        "native.py","lower.py","start.s","local-sdk.json","toolchain-runtime.json","p03-results.json",
        "test-calls-codec.py","p03-faults.json","calls-mutations.py","test-calls-mutations.py")


def check(record):
    def require(ok, message):
        if not ok: raise ValueError(message)
    def digest(value):
        return isinstance(value, str) and re.fullmatch(r"[0-9a-f]{64}", value)
    try:
        require(record["schema"] == "anvl-native-p03-evidence/1", "schema")
        require(record["scope"] == "calls_inout_passed_host_effects_and_width_layout_pending", "checkpoint scope")
        require(set(record["input_hashes"]) == set(PINS), "input inventory")
        for path, expected in record["input_hashes"].items():
            if path == "local-sdk.json":
                actual = file_hash(HERE / "local-sdk-before-part33.json")
            elif path == "native.py":
                actual = importlib.import_module("test-layout-record").historical_file_hash("experiments/native-backend-001/native.py")
            else:
                actual = file_hash(HERE / path)
            require(digest(expected) and actual == expected, "changed input: " + path)
        source = json.loads((HERE / "p03-results.json").read_bytes())
        corpus = {(c["id"], c["width"]): c for c in source["baseline"]["cells"]}
        faults = [c["fault"] for c in json.loads((HERE / "p03-faults.json").read_bytes())["cases"]]
        execution_pins = set(PINS) - {"test-calls-codec.py", "p03-faults.json", "calls-mutations.py", "test-calls-mutations.py"}
        require(record["execution"]["input_hashes"] == {p: record["input_hashes"][p] for p in execution_pins}, "execution input binding")
        require(type(record["execution"]["native_observations"]) is int and record["execution"]["native_observations"] == 6348, "observation total")
        require(type(record["execution"]["sdk_containment_framing_controls"]) is int and record["execution"]["sdk_containment_framing_controls"] == 14, "containment controls")
        for section in ("execution", "mutations"):
            result = record[section]
            require(result["schema"] == "anvl-native-p03-" + section + "/1" and result["status"] == "passed", "unfinished " + section)
            require(result["producer_sha256"] == source["hosts"]["ubuntu_wsl"]["producer_sha256"], "producer binding")
            path = (ROOT / result["artifact"]).resolve()
            require(path.is_relative_to((ROOT / "target/native-backend-001").resolve()), "artifact outside task scratch")
            require(digest(result["sha256"]) and digest(result["commands_sha256"]), "artifact digest")
            expected = ({f"{name}-{width}-{route}-O{level}": cell for (name, width), cell in corpus.items()
                         for route in ("N01", "N02", "N03") for level in (0, 2)} if section == "execution" else
                        {f"{fault}-{width}-{route}-O{level}": None for fault in faults for width in (32, 64)
                         for route in ("N01", "N02", "N03") for level in (0, 2)})
            rows = result["results"]
            require(len(rows) == len(expected) == (156 if section == "execution" else 84) and {r["id"] for r in rows} == set(expected), "missing/duplicate " + section)
            for row in rows:
                require(digest(row["executable_sha256"]), "executable digest")
                if section == "execution":
                    cell = expected[row["id"]]
                    require(type(row["observations"]) is int and row["observations"] == cell["observations"], "cell observations")
                    require(row["ssa_sha256"] == cell["ssa_sha256"] and digest(row["observation_sha256"]), "SSA/observation binding")
                else:
                    require(row["detected"] is True and row["reason"] in ("complete_observation_mismatch", "invalid_observation", "abnormal_or_incomplete_execution"), "undetected or nonsemantic mutant")
                    require(digest(row["reproducer_sha256"]), "reproducer digest")
            original = {k: v for k, v in result.items() if k not in ("artifact", "sha256")}
            require(sha256(canonical(original)) == result["sha256"], "captured summary binding")
        require(sum(r["observations"] for r in record["execution"]["results"]) == 6348, "incomplete observations")
    except (KeyError, TypeError, OSError) as error:
        raise ValueError("malformed or unavailable P03 native evidence") from error


def main():
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    record = json.loads((HERE / "calls-results.json").read_bytes())
    check(record)
    faults=("missing_pin","source_pin","missing_cell","duplicate_cell","count","digest","unfinished","sandbox",
            "missing_mutant","duplicate_mutant","undetected","syntax_failure","path","producer","scope")
    for fault in faults:
        bad=copy.deepcopy(record)
        if fault=="missing_pin": bad["input_hashes"].pop("calls.py")
        elif fault=="source_pin": bad["input_hashes"]["calls.py"]="0"*64
        elif fault=="missing_cell": bad["execution"]["results"].pop()
        elif fault=="duplicate_cell": bad["execution"]["results"][-1]=bad["execution"]["results"][0]
        elif fault=="count": bad["execution"]["native_observations"]=6347
        elif fault=="digest": bad["execution"]["results"][0]["observation_sha256"]="not-a-digest"
        elif fault=="unfinished": bad["execution"]["status"]="running"
        elif fault=="sandbox": bad["execution"]["sdk_containment_framing_controls"]=13
        elif fault=="missing_mutant": bad["mutations"]["results"].pop()
        elif fault=="duplicate_mutant": bad["mutations"]["results"][-1]=bad["mutations"]["results"][0]
        elif fault=="undetected": bad["mutations"]["results"][0]["detected"]=False
        elif fault=="syntax_failure": bad["mutations"]["results"][0]["reason"]="compiler_syntax_error"
        elif fault=="path": bad["execution"]["artifact"]="../outside-task"
        elif fault=="producer": bad["execution"]["producer_sha256"]="0"*64
        else: bad["scope"]="P03 complete"
        try: check(bad)
        except ValueError: pass
        else: raise AssertionError(f"escaped P03 native record control {fault}")
    # Scratch may be absent in another checkout: that is never fresh execution.
    for section in ("execution", "mutations"):
        result = record[section]
        artifact = ROOT / result["artifact"]
        if not artifact.exists(): continue
        assert file_hash(artifact) == result["sha256"], "changed local summary"
        assert file_hash(artifact.parent / "commands.json") == result["commands_sha256"], "changed local commands"
        for row in result["results"]:
            cell = artifact.parent / row["id"]
            assert file_hash(cell / "probe") == row["executable_sha256"], "changed local executable"
            if section == "execution":
                assert file_hash(cell / "ssa.json") == row["ssa_sha256"], "changed local SSA"
                assert file_hash(cell / "actual.json") == file_hash(cell / "expected.json") == row["observation_sha256"], "changed local observation"
            else:
                assert file_hash(cell / "reproducer.json") == row["reproducer_sha256"], "changed local reproducer"
    print(f"Historical P03 native evidence: 156 binaries / 6348 observations, 84 compiled faults, 14 sandbox/framing controls; {len(faults)} evidence controls passed. Frozen call-only checkpoint, not current host/layout status or fresh native execution.")


if __name__=="__main__": main()
