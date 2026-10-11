"""Actual source/SSA/independent agreement; no native execution or SSA proof."""
import copy
import json
import pathlib
import re
import subprocess
import sys

from bridge import canonical, sha256
from p03 import request, verify_response

HERE = pathlib.Path(__file__).resolve().parent
PINS = ("fixtures-p03-source.json", "p03-contract.md", "bridge/src/bin/p03.rs", "bridge/Cargo.toml",
        "bridge/Cargo.lock", "p03.py", "test-p03.py", "bridge.py",
        "../../crates/anvl-wasm/tests/common/mod.rs", "../../semantics/independent/m1f_model.py")


def check_record(record, observed, input_hash=None):
    def require(ok, message):
        if not ok:
            raise ValueError(f"P03 recorded/fresh mismatch: {message}")
    try:
        require(record["schema"] == "anvl-native-p03-source-evidence/1"
                and record["status"] == "source_export_and_independent_replay_passed_native_pending", "scope")
        require(set(record["input_hashes"]) == set(PINS), "input inventory")
        for path, expected in record["input_hashes"].items():
            actual = input_hash(path) if input_hash is not None else sha256((HERE / path).read_bytes())
            require(actual == expected, "changed input " + path)
        baseline = record["baseline"]
        fresh = {key:value for key, value in observed.items() if key not in ("producer_sha256", "record_controls")}
        require(canonical(fresh) == canonical(baseline), "complete fresh corpus/controls")
        require(set(record["hosts"]) == {"windows", "ubuntu_wsl"}, "host evidence inventory")
        for host in record["hosts"].values():
            require(host["exit_code"] == 0 and all(isinstance(host[key], str) and re.fullmatch(r"[0-9a-f]{64}", host[key])
                    for key in ("producer_sha256", "log_sha256")), "host result/digests")
            log = (HERE.parents[1] / host["log"]).resolve()
            require(log.is_relative_to(HERE.parents[1] / "target/native-backend-001"), "log path")
            if log.exists():
                require(sha256(log.read_bytes()) == host["log_sha256"], "retained host log")
                report = json.loads(log.read_text(encoding="utf-8-sig").splitlines()[-1])
                require(report.pop("producer_sha256") == host["producer_sha256"], "retained producer binding")
                require(canonical(report) == canonical(baseline), "retained host corpus")
    except (KeyError, TypeError, OSError, IndexError) as error:
        raise ValueError("malformed or unavailable P03 evidence") from error


def record_controls(record, observed):
    names = ("missing_cell", "duplicate_cell", "source_pin", "status", "stream", "count", "native_claim", "hosts")
    for name in names:
        bad = copy.deepcopy(record)
        if name == "missing_cell": bad["baseline"]["cells"].pop()
        elif name == "duplicate_cell": bad["baseline"]["cells"][-1] = bad["baseline"]["cells"][0]
        elif name == "source_pin": bad["input_hashes"]["p03.py"] = "0" * 64
        elif name == "status": bad["baseline"]["status"] = "running"
        elif name == "stream": bad["baseline"]["observation_stream_sha256"] = "0" * 64
        elif name == "count": bad["baseline"]["source_ssa_independent_agreements"] = 1057
        elif name == "native_claim": bad["baseline"]["native_executions"] = 1
        else: del bad["hosts"]["ubuntu_wsl"]
        try:
            check_record(bad, observed)
        except ValueError:
            pass
        else:
            raise AssertionError(f"escaped P03 record fault {name}")
    return names


def run(producer, payload, success=True):
    result = subprocess.run([str(producer)], input=payload, capture_output=True, timeout=60)
    assert result.returncode == (0 if success else 2), (result.returncode, result.stderr[:1000])
    output = json.loads(result.stdout)
    assert output["schema"] == ("anvl-native-p03-response/1" if success else "anvl-native-p03-error/1")
    return output


def faults(sent, response):
    controls = []
    for name in ("schema", "ssa_schema", "ssa_digest", "source", "input", "width", "row_count",
                 "row_ordinal", "row_arguments", "graph_entry", "graph_width", "ssa_width",
                 "missing_inout", "inout_bool_as_int", "swapped_inout", "correlated_panic_owner",
                 "correlated_panic_site", "correlated_panic_payload", "dropped_definition",
                 "incomplete", "extra_host", "extra_allocation", "old_scalar_tag"):
        bad = copy.deepcopy(response)
        if name == "schema": bad["schema"] = "unknown"
        elif name == "ssa_schema": bad["ssa"]["schema"] = "unknown"
        elif name == "ssa_digest": bad["ssa_sha256"] = "0" * 64
        elif name == "source": bad["source_sha256"] = "0" * 64
        elif name == "input": bad["inputs_sha256"] = "0" * 64
        elif name == "width": bad["target_width"] = 16
        elif name == "row_count": bad["observations"].pop()
        elif name == "row_ordinal": bad["observations"][0]["ordinal"] = True
        elif name == "row_arguments": bad["observations"][0]["arguments"][0] = False
        elif name == "graph_entry": bad["program"]["entry"] = "0" * 64
        elif name == "graph_width": bad["program"]["target_width"] = 16
        elif name == "ssa_width":
            bad["ssa"]["target_width"] = 16
            bad["ssa_sha256"] = sha256(canonical(bad["ssa"]))
        elif name == "dropped_definition": bad["program"]["definitions"].clear()
        elif name == "old_scalar_tag": bad["schema"] = "anvl-native-bridge-response/1"
        else:
            for kind in ("source", "ssa"):
                obs = bad["observations"][0][kind]
                if name == "missing_inout": obs["inout_outputs"].pop()
                elif name == "inout_bool_as_int": obs["inout_outputs"][1]["value"] = 1
                elif name == "swapped_inout": obs["inout_outputs"].reverse()
                elif name.startswith("correlated_panic"):
                    panic = bad["observations"][1][kind]["outcome"]["panic"]
                    field = {"owner":"definition", "site":"node_ordinal", "payload":"payload"}[name.rsplit("_",1)[1]]
                    panic[field] = "wrong"
                elif name == "incomplete": obs["status"] = "incomplete"
                elif name == "extra_host": obs["host_events"] = ["wrong"]
                elif name == "extra_allocation": obs["allocation_events"] = ["wrong"]
        try:
            verify_response(sent, bad)
        except ValueError:
            controls.append(f"{sent['target_width']}-{name}")
        else:
            raise AssertionError(f"undetected P03 response fault {name}")
    return controls


def projection_faults(sent, response):
    """Alter input projection independently of both Rust observation streams."""
    def nodes(value):
        if isinstance(value, dict):
            if "op" in value:
                yield value
            for child in value.values():
                yield from nodes(child)
        elif isinstance(value, list):
            for child in value:
                yield from nodes(child)

    controls = []
    for name in ("graph_callee", "graph_copyback_mode", "graph_assignment", "panic_ordinal_map"):
        bad = copy.deepcopy(response)
        graph_nodes = list(nodes(bad["program"]))
        if name == "graph_callee":
            next(n for n in graph_nodes if n["op"] == "call")["definition"] = "0" * 64
        elif name == "graph_copyback_mode":
            next(n for n in graph_nodes if n["op"] == "call")["arguments"][0]["mode"] = "read"
        elif name == "graph_assignment":
            next(n for n in graph_nodes if n["op"] == "literal" and n["value"] == 2)["value"] = 3
        else:
            panic = next(r["ssa"]["outcome"]["panic"] for r in bad["observations"] if "panic" in r["ssa"]["outcome"])
            bad["ordinal_maps"][panic["definition"]] = [0] * len(bad["ordinal_maps"][panic["definition"]])
        try:
            verify_response(sent, bad)
        except ValueError:
            controls.append(f"{sent['target_width']}-{name}")
        else:
            raise AssertionError(f"undetected P03 graph projection fault {name}")
    return controls


def main():
    if not __debug__:
        raise SystemExit("assertion-disabled replay is unsupported")
    producer = pathlib.Path(sys.argv[1]).resolve(strict=True)
    assert sha256((HERE / "fixtures-p03-source.json").read_bytes()) == "295c2c0f91d25ff4bb5a291c2b687c1c1f6f480ab1ac8805b91c1a03199bd5a6"
    fixtures = json.loads((HERE / "fixtures-p03-source.json").read_bytes())
    observations, controls, cells = [], [], []
    for width in fixtures["target_widths"]:
        for fixture in fixtures["cases"]:
            sent = request(fixture, width, fixture["inputs"])
            response = run(producer, canonical(sent))
            ssa = verify_response(sent, response)
            assert ssa == response["ssa"] and ssa is not response["ssa"]
            assert run(producer, canonical(sent)) == response, "nondeterministic export"
            observations.extend(response["observations"])
            if fixture["id"] == "mixed": controls.extend(faults(sent, response))
            if fixture["id"] == "nested": controls.extend(projection_faults(sent, response))
            cells.append({"id":fixture["id"], "width":width, "observations":len(response["observations"]),
                          "source_sha256":sent["source_sha256"], "ssa_sha256":response["ssa_sha256"],
                          "observation_sha256":sha256(canonical(response["observations"]))})
    for payload in (b"{", b"[]", b" " * (1024*1024+1)):
        run(producer, payload, False)
    assert len(cells) == 26 and len(observations) == 1058 and len(controls) == 54
    report = {"status":"passed", "source_ssa_independent_agreements":len(observations),
        "deterministic_replays":len(cells), "response_mutants_detected":controls, "cells":cells,
        "process_input_rejections":3, "producer_sha256":sha256(producer.read_bytes()),
        "observation_stream_sha256":sha256(canonical(observations)), "native_executions":0}
    record = json.loads((HERE / "p03-results.json").read_bytes())
    check_record(record, report)
    report["record_controls"] = record_controls(record, report)
    print(json.dumps(report, sort_keys=True))


if __name__ == "__main__":
    main()
