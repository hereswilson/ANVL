"""Host native evidence scope, exact coverage and retained-artifact bindings."""
import copy
import importlib
import json
import re

from bridge import canonical, sha256
from native import HERE, ROOT, file_hash

PINS = (*importlib.import_module("test-host-native").PINS,"host-mutations.py","test-host-mutations.py")


def check(record):
    def require(ok, message):
        if not ok: raise ValueError(message)
    def digest(value): return isinstance(value,str) and re.fullmatch(r"[0-9a-f]{64}",value)
    def count(value, expected): return type(value) is int and value == expected
    try:
        require(record["schema"] == "anvl-native-host-evidence/1" and record["scope"] == "host_effects_passed_width_layout_and_architecture_pending", "host native scope")
        require(set(record["input_hashes"]) == set(PINS), "host native input inventory")
        for path,expected in record["input_hashes"].items():
            if path == "local-sdk.json":
                actual = file_hash(HERE/"local-sdk-before-part33.json")
            elif path in ("native.py", "host-native.py"):
                actual = importlib.import_module("test-layout-record").historical_file_hash("experiments/native-backend-001/"+path)
            else:
                actual = file_hash(HERE/path)
            require(digest(expected) and actual == expected,"changed host native input: "+path)
        freeze = json.loads((HERE/"host-fixture-freeze.json").read_bytes())
        corpus = {(c["id"],c["width"]):c for c in freeze["cells"]}
        plan = json.loads((HERE/"host-native-plan.json").read_bytes())["compiled_mutations"]
        for section in ("execution","mutations"):
            result = record[section]
            require(result["schema"] == ("anvl-native-host-execution/1" if section == "execution" else "anvl-native-host-mutation-execution/1") and result["status"] == "passed", "host campaign status")
            require(result["producer_sha256"] == freeze["hosts"]["ubuntu_wsl"]["producer_sha256"], "host native producer binding")
            pins = PINS[:-2] if section == "execution" else PINS
            require(result["input_hashes"] == {p:record["input_hashes"][p] for p in pins}, "host campaign input binding")
            require((ROOT/result["artifact"]).resolve().is_relative_to((ROOT/"target/native-backend-001").resolve()), "host evidence path")
            require(digest(result["sha256"]) and digest(result["commands_sha256"]), "host evidence digest")
            original = {k:v for k,v in result.items() if k not in ("artifact","sha256")}
            require(sha256(canonical(original)) == result["sha256"], "captured host summary")
            if section == "execution":
                require(count(result["native_observations"],12300) and count(result["external_request_rejections"],12)
                        and count(result["sdk_containment_protocol_controls"],17), "host execution counts")
                expected = {f"host-{name}-{width}-{route}-O{level}":cell for (name,width),cell in corpus.items()
                            for route in ("N01","N02","N03") for level in (0,2)}
                rows = result["results"]
                require(len(rows) == 72 and {r["id"] for r in rows} == set(expected), "missing/duplicate native host cells")
                for row in rows:
                    cell = expected[row["id"]]
                    rejected = cell["id"] == "boundary-129"
                    require(count(row["observations"],0 if rejected else cell["observations"]), "host cell observations")
                    require(count(row["request_rejections"],int(rejected)) and count(row["processes"],(cell["observations"]+63)//64), "host cell process/rejection counts")
                    require(row["fixture_sha256"] == cell["fixture_sha256"] and row["ssa_sha256"] == cell["ssa_sha256"], "host source/SSA binding")
                    require(all(digest(row[k]) for k in ("observation_sha256","executable_sha256","binding_sha256","sessions_sha256")), "host cell digest")
                require(sum(r["observations"] for r in rows) == 12300 and sum(r["request_rejections"] for r in rows) == 12
                        and sum(r["processes"] for r in rows) == 216, "host totals")
            else:
                require(count(result["detected"],72) and count(result["syntax_failures"],0) and count(result["runtime_rejections"],0), "host fault counts")
                expected = {f"host-{fault}-{width}-{route}-O{level}":(fault,width,route,level) for fault in plan["recipes"]
                            for width in (32,64) for route in ("N01","N02","N03") for level in (0,2)}
                rows = result["mutants"]
                require(len(rows) == 72 and {r["id"] for r in rows} == set(expected), "missing/duplicate host mutants")
                for row in rows:
                    fault,width,route,level = expected[row["id"]]
                    require(canonical([row["fault"],row["width"],row["route"],row["level"]]) == canonical([fault,width,route,level]), "host mutant identity")
                    require(row["detection"] == "complete_observation_mismatch" and row["ssa_sha256"] == corpus["nested-panic",width]["ssa_sha256"], "host mutation detection/source")
                    require(all(digest(row[k]) for k in ("executable_sha256","binding_sha256","expected_sha256","session_sha256")), "host mutant digest")
    except (KeyError,TypeError,OSError) as error:
        raise ValueError("malformed or missing host native evidence") from error


def main():
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    record = json.loads((HERE/"host-native-results.json").read_bytes())
    check(record)
    faults = ("scope","missing_pin","changed_pin","missing_cell","duplicate_cell","count","processes","rejections",
              "fixture","ssa","digest","producer","status","controls","missing_mutant","duplicate_mutant",
              "syntax","detection","mutant_input","path","summary","boolean_level")
    for fault in faults:
        bad = copy.deepcopy(record)
        execution,mutations = bad["execution"],bad["mutations"]
        if fault == "scope": bad["scope"] = "P03 complete"
        elif fault == "missing_pin": bad["input_hashes"].pop("host-session.py")
        elif fault == "changed_pin": bad["input_hashes"]["host-session.py"] = "0"*64
        elif fault == "missing_cell": execution["results"].pop()
        elif fault == "duplicate_cell": execution["results"][-1] = execution["results"][0]
        elif fault == "count": execution["native_observations"] = 12301
        elif fault == "processes": execution["results"][0]["processes"] = 3
        elif fault == "rejections": execution["results"][-1]["request_rejections"] = 0
        elif fault in ("fixture","ssa"): execution["results"][0][fault+"_sha256"] = "0"*64
        elif fault == "digest": execution["results"][0]["sessions_sha256"] = "invalid"
        elif fault == "producer": execution["producer_sha256"] = "0"*64
        elif fault == "status": execution["status"] = "running"
        elif fault == "controls": execution["sdk_containment_protocol_controls"] = 16
        elif fault == "missing_mutant": mutations["mutants"].pop()
        elif fault == "duplicate_mutant": mutations["mutants"][-1] = mutations["mutants"][0]
        elif fault == "syntax": mutations["syntax_failures"] = 1
        elif fault == "detection": mutations["mutants"][0]["detection"] = "compiler_error"
        elif fault == "mutant_input": mutations["input_hashes"]["host-session.py"] = "0"*64
        elif fault == "path": execution["artifact"] = "../outside-task"
        elif fault == "boolean_level": mutations["mutants"][0]["level"] = False
        # Re-sign summaries to test semantic checks, not just a stale checksum.
        for section in (execution,mutations):
            section["sha256"] = sha256(canonical({k:v for k,v in section.items() if k not in ("artifact","sha256")}))
        if fault == "summary": execution["sha256"] = "0"*64
        try: check(bad)
        except ValueError: pass
        else: raise AssertionError("escaped host native evidence control: "+fault)
    check_local(record)
    print("Recorded host native evidence: 72 binaries / 12300 complete observations / 12 external rejections; 72 compiled faults; 22 corrupt records rejected",flush=True)


def check_local(record):
    for section in ("execution","mutations"):
        result = record[section]
        artifact = ROOT/result["artifact"]
        if not artifact.exists(): continue  # Never claimed as fresh execution.
        assert file_hash(artifact) == result["sha256"]
        assert file_hash(artifact.parent/"commands.json") == result["commands_sha256"]
        def local(path):
            prefix = "/mnt/c/Users/Wilson/dev/repos/AILang/"+artifact.parent.relative_to(ROOT).as_posix()+"/"
            if not path.startswith(prefix): raise ValueError("host artifact escaped retained attempt")
            mapped = (artifact.parent/path[len(prefix):]).resolve()
            if not mapped.is_relative_to(artifact.parent.resolve()): raise ValueError("host artifact traversal")
            return mapped
        commands = json.loads((artifact.parent/"commands.json").read_bytes())
        for command in commands:
            if "host_report" not in command: continue
            report_path = local(command["host_report"])
            assert file_hash(report_path) == command["host_report_sha256"]
            report = json.loads(report_path.read_bytes())
            assert report["status"] == command["host_status"] and report["exit"] == command["exit"]
            for stream in ("stdout","stderr"):
                assert file_hash(local(report[stream+"_path"])) == report[stream+"_sha256"] == command[stream+"_sha256"]
        for row in result["results" if section == "execution" else "mutants"]:
            cell = artifact.parent/row["id"]
            assert file_hash(cell/"probe") == row["executable_sha256"]
            assert file_hash(cell/"ssa.json") == row["ssa_sha256"]
            assert file_hash(cell/"binding.json") == row["binding_sha256"]
            binding = json.loads((cell/"binding.json").read_bytes())
            assert binding["executable_sha256"] == row["executable_sha256"] and binding["ssa_sha256"] == row["ssa_sha256"]
            for name in ("runner_source","runner_object"):
                assert file_hash(local(binding[name])) == binding[name+"_sha256"]
            suffix = {"N01":"mlir","N02":"ll","N03":"c"}[binding["route"]]
            assert file_hash(cell/("input."+suffix)) == binding["source_sha256"] and file_hash(cell/"probe.o") == binding["object_sha256"]
            if section == "execution":
                assert file_hash(cell/"normalized-ssa.json") == binding["normalized_ssa_sha256"]
                assert file_hash(cell/"actual.json") == row["observation_sha256"]
                assert file_hash(cell/"sessions.json") == row["sessions_sha256"]
                sessions = json.loads((cell/"sessions.json").read_bytes())
                expected = json.loads((cell/"expected.json").read_bytes())
                actual = json.loads((cell/"actual.json").read_bytes())
                assert canonical(actual) == canonical([o for s in sessions for o in s["observations"]])
                assert len(sessions) == row["processes"]
                if row["request_rejections"]:
                    report, = sessions
                    assert report["status"] == "request_limit" and not report["observations"] and report["pending_response_bytes"] == 0
                    assert report["rejected_request"] == {"row":0,"ordinal":128,"argument":128}
                    assert canonical(report["serviced_prefix"]) == canonical(expected[0]["host_events"][:128])
                else:
                    assert all(s["status"] == "complete" and s["exit"] == 0 for s in sessions)
                    assert canonical(actual) == canonical(expected)
            else:
                assert file_hash(cell/"expected.json") == row["expected_sha256"]
                assert file_hash(cell/"session.json") == row["session_sha256"]
                report = json.loads((cell/"session.json").read_bytes())
                assert report["status"] == "complete" and report["exit"] == 0
                assert canonical(report["observations"]) != (cell/"expected.json").read_bytes()


if __name__ == "__main__": main()
