"""Additive live host qualification; frozen contracts/campaigns are not rewritten."""
import copy
import importlib
import json
import pathlib
import subprocess
import sys

from bridge import canonical, sha256
from host import CONTRACT, request, verify_response
from native import HERE, ROOT, file_hash

REVISION = "ec9216086f957bfa0d928dbeb66aa6242f1b96db"
FIXTURE = "crates/anvl-wasm/tests/component_host.rs"
BUILD = "experiments/native-backend-001/host-bridge/build.rs"
P03 = "experiments/native-backend-001/bridge/src/bin/p03.rs"
MODEL = "semantics/independent/m1f_model.py"


def require(ok, message):
    if not ok:
        raise ValueError(message)


def original_fixture(data):
    require(data.count(b'"definition-v2"') == 1, "missing/duplicate current domain")
    old = data.replace(b'"definition-v2"', b'"definition-v1"', 1)
    require(sha256(old) == CONTRACT["fixture_origin"][FIXTURE], "unreviewed fixture delta")
    return old


def historical_hash(path):
    relative = pathlib.Path(path).resolve().relative_to(ROOT).as_posix()
    if relative == FIXTURE:
        return sha256(original_fixture((ROOT / relative).read_bytes()))
    if relative in (BUILD, MODEL, P03, "experiments/native-backend-001/host-bridge/Cargo.toml",
                    "experiments/native-backend-001/host-bridge/Cargo.lock"):
        result = subprocess.run(["git", "-C", str(ROOT), "show", REVISION + ":" + relative],
                                capture_output=True, timeout=10, check=True)
        return sha256(result.stdout)
    return file_hash(path)


def check_inputs(live):
    require(set(live) == {"schema", "historical_revision", "frozen_contract_sha256", "origin", "producer_inputs"}, "live fields")
    require(live["schema"] == "anvl-host-live-inputs/1" and live["historical_revision"] == REVISION, "live identity")
    require(live["frozen_contract_sha256"] == file_hash(HERE / "p03-host-contract.json"), "frozen contract")
    require(set(live["origin"]) == set(CONTRACT["fixture_origin"]), "origin inventory")
    freeze = json.loads((HERE / "host-fixture-freeze.json").read_bytes())
    require(set(live["producer_inputs"]) == set(freeze["input_hashes"]) | {"test-host-current.py", "check-host-bridge.ps1"}, "producer inventory")
    for base, field in ((ROOT, "origin"), (HERE, "producer_inputs")):
        for path, expected in live[field].items():
            require(file_hash(base / path) == expected, "changed live input: " + path)
    original_fixture((ROOT / FIXTURE).read_bytes())
    for path, expected in CONTRACT["fixture_origin"].items():
        require(historical_hash(ROOT / path) == expected, "changed frozen origin: " + path)
    for path, expected in freeze["input_hashes"].items():
        require(historical_hash(HERE / path) == expected, "changed frozen producer: " + path)


def controls(live):
    completed = 0
    for fault in ("pin", "missing", "downgrade", "model_downgrade", "contract"):
        bad = copy.deepcopy(live)
        if fault == "pin": bad["origin"][FIXTURE] = "0" * 64
        elif fault == "missing": del bad["origin"][FIXTURE]
        elif fault == "downgrade": bad["origin"][FIXTURE] = CONTRACT["fixture_origin"][FIXTURE]
        elif fault == "model_downgrade": bad["origin"][MODEL] = CONTRACT["fixture_origin"][MODEL]
        else: bad["frozen_contract_sha256"] = "0" * 64
        try: check_inputs(bad)
        except ValueError: completed += 1
        else: raise AssertionError("escaped live input control: " + fault)
    data = (ROOT / FIXTURE).read_bytes()
    for bad in (data.replace(b'"definition-v2"', b'"definition-v1"'), data + b"\n", data + b'"definition-v2"'):
        try: original_fixture(bad)
        except ValueError: completed += 1
        else: raise AssertionError("escaped exact-delta control")
    return completed


def main():
    require(__debug__, "assertion-disabled replay unsupported")
    live = json.loads((HERE / "host-live-inputs.json").read_bytes())
    check_inputs(live)
    input_controls = controls(live)
    if sys.argv[1:] == ["--inputs-only"]:
        print(f"Current host pins, exact v1-v2 delta and {input_controls} negative controls passed")
        return
    producer = pathlib.Path(sys.argv[1]).resolve(strict=True)
    # Original historical record checks still compare their unchanged frozen
    # hashes. Only the specifically reviewed paths get historical bytes.
    record = importlib.import_module("test-host-record")
    record.file_hash = historical_hash
    record.main()
    fresh = importlib.import_module("test-host")
    fresh.CONTRACT = copy.deepcopy(CONTRACT)
    fresh.CONTRACT["fixture_origin"] = live["origin"]
    original_argv = sys.argv[:]
    sys.argv = [str(HERE / "test-host.py"), str(producer)]
    fresh.main()  # Full independent replay, 42 transport faults, three process rejections.
    freeze = json.loads((HERE / "host-fixture-freeze.json").read_bytes())
    expected = {(cell["id"], cell["width"]): cell for cell in freeze["cells"]}
    cells = []

    def current_exports(binary):
        for case in CONTRACT["cases"]:
            for width in (32, 64):
                sent = request(case, width, case["inputs"])
                result = subprocess.run([str(binary)], input=canonical(sent), capture_output=True, timeout=60, check=True)
                require(len(result.stdout) <= 4 * 1024 * 1024, "export size")
                response = json.loads(result.stdout)
                ssa = verify_response(sent, response)
                # Domain migration may change structural digests, never the oracle.
                require(sha256(canonical(response["observations"])) == expected[case["id"], width]["observation_sha256"], "changed historical host observation")
                yield case, sent, response, ssa

    for case, sent, response, _ in current_exports(producer):
        cells.append({"id": case["id"], "width": sent["target_width"],
                      "fixture_sha256": response["fixture_sha256"], "ssa_sha256": response["ssa_sha256"]})
    lowering = importlib.import_module("test-host-lower")
    lowering.exported = current_exports
    sys.argv = [str(HERE / "test-host-lower.py"), str(producer), "--emission"]
    print("Following reused assertions operate on CURRENT exports, not frozen producer identities")
    lowering.main()
    # Import after binding current exports; these helpers retain all protocol and
    # deterministic mutation assertions but do not run heavy native campaigns.
    for name in ("test-host-session", "test-host-mutations", "test-host-native-record"):
        sys.argv = [str(HERE / (name + ".py")), str(producer)]
        importlib.import_module(name).main()
    sys.argv = original_argv
    print(json.dumps({"schema": "anvl-current-host-requalification/1", "status": "passed",
                      "producer_sha256": file_hash(producer), "live_inputs_sha256": file_hash(HERE / "host-live-inputs.json"),
                      "cells": cells, "oracle_observations": 2052, "transport_faults": 42,
                      "process_rejections": 3, "input_negative_controls": input_controls, "native_executions": 0}))


if __name__ == "__main__":
    main()
