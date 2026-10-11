"""Additive current-input qualification; historical P03 campaigns stay historical."""
import argparse
import copy
import importlib
import importlib.util
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
spec = importlib.util.spec_from_file_location("frozen_p03_test", HERE / "test-p03.py")
old = importlib.util.module_from_spec(spec)
spec.loader.exec_module(old)
RECORD = HERE / "p03-current-results.json"


def validate_historical(record):
    def input_hash(path):
        # These repaired inputs have exact immutable bytes; other pins must still match the retained files.
        if path in ("test-p03.py", "../../semantics/independent/m1f_model.py"):
            relative = (HERE / path).resolve().relative_to(ROOT).as_posix()
            return importlib.import_module("test-layout-record").historical_file_hash(relative)
        return old.sha256((HERE / path).read_bytes())
    old.check_record(record, record["baseline"], input_hash=input_hash)


def live_inputs():
    paths = {HERE / "test-p03-current.py", HERE / "check-bridge.ps1", HERE / "p03-results.json", ROOT / "Cargo.toml",
             ROOT / "Cargo.lock", ROOT / "spec/spec-graph.json"}
    for crate in (ROOT / "crates").iterdir():
        if crate.is_dir():
            paths.update(crate.glob("Cargo.toml"))
            paths.update(crate.glob("build.rs"))
            paths.update((crate / "src").rglob("*.rs"))
    paths.update((HERE / "bridge/src").rglob("*.rs"))
    paths.update(HERE / path for path in old.PINS)
    return {path.resolve().relative_to(ROOT).as_posix(): old.sha256(path.read_bytes())
            for path in sorted(paths)}


def validate_current(record, observed):
    if not isinstance(record, dict) or record.get("live_input_hashes") != live_inputs():
        raise ValueError("missing or changed current input inventory")
    old.check_record(record, observed)


def capture(producer):
    producer = pathlib.Path(producer).resolve(strict=True)
    fixture_bytes = (HERE / "fixtures-p03-source.json").read_bytes()
    assert old.sha256(fixture_bytes) == "295c2c0f91d25ff4bb5a291c2b687c1c1f6f480ab1ac8805b91c1a03199bd5a6"
    fixtures = json.loads(fixture_bytes)
    observations, controls, cells = [], [], []
    for width in fixtures["target_widths"]:
        for fixture in fixtures["cases"]:
            sent = old.request(fixture, width, fixture["inputs"])
            response = old.run(producer, old.canonical(sent))
            ssa = old.verify_response(sent, response)
            assert ssa == response["ssa"] and ssa is not response["ssa"]
            assert old.run(producer, old.canonical(sent)) == response
            observations.extend(response["observations"])
            if fixture["id"] == "mixed": controls.extend(old.faults(sent, response))
            if fixture["id"] == "nested": controls.extend(old.projection_faults(sent, response))
            cells.append({"id": fixture["id"], "width": width, "observations": len(response["observations"]),
                          "source_sha256": sent["source_sha256"], "ssa_sha256": response["ssa_sha256"],
                          "observation_sha256": old.sha256(old.canonical(response["observations"]))})
    for payload in (b"{", b"[]", b" " * (1024*1024+1)):
        old.run(producer, payload, False)
    assert len(cells) == 26 and len(observations) == 1058 and len(controls) == 54
    return {"status": "passed", "source_ssa_independent_agreements": len(observations),
            "deterministic_replays": len(cells), "response_mutants_detected": controls, "cells": cells,
            "process_input_rejections": 3, "producer_sha256": old.sha256(producer.read_bytes()),
            "observation_stream_sha256": old.sha256(old.canonical(observations)), "native_executions": 0}


def main():
    if not __debug__:
        raise SystemExit("assertion-disabled replay is unsupported")
    parser = argparse.ArgumentParser()
    parser.add_argument("producer", nargs="?")
    parser.add_argument("--capture", action="store_true")
    parser.add_argument("--test-validator", action="store_true")
    args = parser.parse_args()
    if args.test_validator:
        try:
            validate_current({}, {})
        except ValueError:
            pass
        else:
            raise AssertionError("incomplete current record accepted")
        historical = json.loads((HERE / "p03-results.json").read_bytes())
        validate_historical(historical)
        try:
            old.check_record(historical, historical["baseline"])
        except ValueError as error:
            assert "changed input ../../semantics/independent/m1f_model.py" in str(error)
        else:
            raise AssertionError("historical pins accepted as current inputs")
        for path in ("test-p03.py", "../../semantics/independent/m1f_model.py"):
            changed = copy.deepcopy(historical)
            changed["input_hashes"][path] = old.sha256((HERE / path).read_bytes())
            assert changed["input_hashes"][path] != historical["input_hashes"][path]
            try:
                validate_historical(changed)
            except ValueError:
                pass
            else:
                raise AssertionError("current input substituted for historical bytes: " + path)
        print("historical inputs verified; current-mode stale pins, two substitutions and incomplete current record rejected")
        return
    if not args.producer:
        parser.error("producer required")
    historical = json.loads((HERE / "p03-results.json").read_bytes())
    validate_historical(historical)
    report = capture(args.producer)
    if not args.capture:
        current = json.loads(RECORD.read_bytes())
        validate_current(current, report)
        report["record_controls"] = old.record_controls(current, report)
        changed = copy.deepcopy(current)
        changed["live_input_hashes"]["spec/spec-graph.json"] = "0" * 64
        try:
            validate_current(changed, report)
        except ValueError:
            pass
        else:
            raise AssertionError("changed current input accepted")
    print(json.dumps(report, sort_keys=True))


if __name__ == "__main__":
    main()
