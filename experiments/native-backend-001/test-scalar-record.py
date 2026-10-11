"""Portable recorded-evidence checks, not a fresh native execution claim."""
import copy
import importlib
import json
import re

from native import HERE, ROOT, file_hash
from bridge import canonical, sha256
from exhaustive import batches, check_coverage


def check(record):
    def require(ok, message):
        if not ok:
            raise ValueError(message)
    def digest(value):
        return isinstance(value, str) and re.fullmatch(r"[0-9a-f]{64}", value)
    try:
        require(record["schema"] == "anvl-native-scalar-evidence/1", "schema")
        require(record["status"] == "p01_p02_and_targeted_fault_controls_passed", "checkpoint scope")
        pins = {"scalar-native-contract.json", "scalar-contract-amendments.md", "local-sdk.json", "lower.py", "native.py",
                "runner.c", "start.s", "test-lowering.py", "test-native.py", "exhaustive.py", "test-exhaustive.py",
                "mutation-contract.json", "mutations.py", "test-mutations.py", "fixtures-p01-p02.json", "toolchain-runtime.json", "bridge.py"}
        require(set(record["input_hashes"]) == pins, "input inventory")
        for path, expected in record["input_hashes"].items():
            if path == "local-sdk.json":
                actual = file_hash(HERE / "local-sdk-before-part33.json")
            elif path in ("native.py", "test-native.py"):
                actual = importlib.import_module("test-layout-record").historical_file_hash("experiments/native-backend-001/" + path)
            else:
                actual = file_hash(HERE / path)
            require(digest(expected) and actual == expected, "changed input: " + path)
        fixtures = json.loads((HERE / "fixtures-p01-p02.json").read_bytes())
        names = [f["id"] for f in fixtures["arithmetic"] + [fixtures["branch"]]]
        faults = [c["fault"] for c in json.loads((HERE / "mutation-contract.json").read_bytes())["cases"]]
        for section, roots in (("smoke", names), ("mutations", faults)):
            result = record[section]
            require(result["status"] == "passed", "unfinished " + section)
            path = (ROOT / result["artifact"]).resolve()
            require(path.is_relative_to(ROOT / "target/native-backend-001"), "artifact outside task scratch")
            require(digest(result["sha256"]) and digest(result["commands_sha256"]), "artifact digest")
            expected_ids = {f"{name}-{width}-{route}-O{level}" for name in roots for width in (32, 64)
                            for route in ("N01", "N02", "N03") for level in (0, 2)}
            rows = result["results"]
            require(len(rows) == 72 and {r["id"] for r in rows} == expected_ids, "missing/duplicate " + section)
            for row in rows:
                if section == "smoke":
                    require(type(row["observations"]) is int and row["observations"] == 5, "incomplete boundary observations")
                    require(digest(row["observation_sha256"]) and digest(row["executable_sha256"]), "invalid observation/artifact digest")
                else:
                    require(row["detected"] is True and row["reason"] in ("complete_observation_mismatch", "invalid_observation", "abnormal_or_incomplete_execution"), "undetected or nonsemantic mutant")
        require(record["smoke"]["sandbox_controls"] == 11, "containment controls")
        p02 = record["exhaustive"]
        check_coverage(p02)
        require(p02["schema"] == "anvl-native-exhaustive/1" and p02["failures"] == [] and p02["input_batches_count"] == 160, "P02 completion")
        require(all(type(p02[k]) is int for k in ("native_evaluations", "unique_source_inputs", "input_batches_count")), "P02 count types")
        require(all(type(c[k]) is int for c in p02["cells"] for k in ("width", "level", "batches", "observations")), "P02 cell types")
        require(p02["baseline_smoke_sha256"] == record["smoke"]["sha256"], "P02 baseline binding")
        require(all(digest(p02[k]) for k in ("sha256", "commands_sha256", "producer_sha256", "log_sha256")), "P02 digests")
        require((ROOT / p02["artifact"]).resolve().is_relative_to(ROOT / "target/native-backend-001"), "P02 artifact path")
    except (KeyError, TypeError, OSError) as error:
        raise ValueError("malformed or unavailable scalar evidence") from error


def main():
    if not __debug__:
        raise SystemExit("assertion-disabled replay is unsupported")
    good = json.loads((HERE / "scalar-results.json").read_bytes())
    check(good)
    faults = ("schema", "source", "missing_pin", "missing_smoke", "duplicate_smoke", "smoke_count", "smoke_status",
              "missing_mutant", "duplicate_mutant", "undetected", "reason", "sandbox", "artifact", "stream", "p02_count",
              "p02_missing", "p02_duplicate", "p02_hash", "p02_status", "p02_type", "p02_baseline", "p02_batch", "p02_failure")
    for fault in faults:
        bad = copy.deepcopy(good)
        if fault == "schema": bad["schema"] = "unsupported"
        elif fault == "source": bad["input_hashes"]["lower.py"] = "0" * 64
        elif fault == "missing_pin": del bad["input_hashes"]["native.py"]
        elif fault == "missing_smoke": bad["smoke"]["results"].pop()
        elif fault == "duplicate_smoke": bad["smoke"]["results"][-1] = bad["smoke"]["results"][0]
        elif fault == "smoke_count": bad["smoke"]["results"][0]["observations"] = 4
        elif fault == "smoke_status": bad["smoke"]["status"] = "running"
        elif fault == "missing_mutant": bad["mutations"]["results"].pop()
        elif fault == "duplicate_mutant": bad["mutations"]["results"][-1] = bad["mutations"]["results"][0]
        elif fault == "undetected": bad["mutations"]["results"][0]["detected"] = False
        elif fault == "reason": bad["mutations"]["results"][0]["reason"] = "compiler_syntax_error"
        elif fault == "sandbox": bad["smoke"]["sandbox_controls"] = 10
        elif fault == "artifact": bad["smoke"]["artifact"] = "../outside-task"
        elif fault == "stream": bad["smoke"]["results"][0]["observation_sha256"] = "not-a-digest"
        elif fault == "p02_count": bad["exhaustive"]["native_evaluations"] -= 1
        elif fault == "p02_missing": bad["exhaustive"]["cells"].pop()
        elif fault == "p02_duplicate": bad["exhaustive"]["cells"][-1] = bad["exhaustive"]["cells"][0]
        elif fault == "p02_hash": bad["exhaustive"]["cells"][0]["actual_sha256"] = "0" * 64
        elif fault == "p02_status": bad["exhaustive"]["status"] = "running"
        elif fault == "p02_type": bad["exhaustive"]["cells"][0]["level"] = False
        elif fault == "p02_baseline": bad["exhaustive"]["baseline_smoke_sha256"] = "0" * 64
        elif fault == "p02_batch": bad["exhaustive"]["input_batches_count"] = 159
        else: bad["exhaustive"]["failures"] = ["unfinished"]
        try:
            check(bad)
        except ValueError:
            pass
        else:
            raise AssertionError(f"escaped recorded-evidence fault: {fault}")
    for name in ("smoke", "mutations", "exhaustive"):
        artifact = ROOT / good[name]["artifact"]
        if artifact.exists():
            assert file_hash(artifact) == good[name]["sha256"], f"local {name} artifact changed"
            assert file_hash(artifact.parent / "commands.json") == good[name]["commands_sha256"], f"local {name} commands changed"
            if name == "exhaustive":
                local = json.loads(artifact.read_bytes())
                assert canonical(local["cells"]) == canonical(good[name]["cells"])
                expected_keys = {(op, width, batch) for op in ("add", "subtract", "multiply", "divide", "remainder")
                                 for width in (32, 64) for batch in range(16)}
                records = local["input_batches"]
                assert len(records) == 160 and {(r["operator"], r["width"], r["batch"]) for r in records} == expected_keys
                batch_hashes = [sha256(canonical(inputs)) for inputs in batches()]
                assert all(r["inputs"] == 4096 and r["inputs_sha256"] == batch_hashes[r["batch"]] for r in records)
                commands = json.loads((artifact.parent / "commands.json").read_bytes())
                assert len(commands) == 960 and all(c["exit"] == 0 for c in commands)
    print(f"Native scalar recorded evidence: 360 boundary observations, 72 detected compiled mutants, 655360 exhaustive source/target inputs and 3932160 native evaluations; {len(faults)} invalid-record controls and input pins pass. Recorded-evidence validation, not a fresh native execution.")


if __name__ == "__main__":
    main()
