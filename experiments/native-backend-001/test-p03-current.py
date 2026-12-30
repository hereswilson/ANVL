"""Additive current-input qualification; historical P03 campaigns stay historical."""
import argparse
import copy
import importlib
import importlib.util
import json
import pathlib
import sys
import tomllib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
spec = importlib.util.spec_from_file_location("frozen_p03_test", HERE / "test-p03.py")
old = importlib.util.module_from_spec(spec)
spec.loader.exec_module(old)
RECORD = HERE / "p03-live-results.json"
PRIOR_RECORD = HERE / "p03-current-results.json"
ARCHIVED_INPUTS = ("bridge/Cargo.toml", "bridge/Cargo.lock", "test-p03.py",
                   "../../semantics/independent/m1f_model.py", "bridge/src/bin/p03.rs")


def validate_historical(record):
    def input_hash(path):
        # These repaired inputs have exact immutable bytes; other pins must still match the retained files.
        if path in ARCHIVED_INPUTS:
            relative = (HERE / path).resolve().relative_to(ROOT).as_posix()
            return importlib.import_module("test-layout-record").historical_file_hash(relative)
        return old.sha256((HERE / path).read_bytes())
    old.check_record(record, record["baseline"], input_hash=input_hash)
    # The earlier two-host replay retained the original P03 input pins.
    # Check both sets against the archived bytes, keeping the later report intact.
    prior = PRIOR_RECORD.read_bytes()
    if old.sha256(prior) != "7eeca586eb84fceb4af0236fa066056f3c0a2ee9f91e292169e3cb25356c1cd0":
        raise ValueError("changed Decision 0047 requalification")
    snapshot = json.loads(prior)
    old.check_record(snapshot, snapshot["baseline"], input_hash=input_hash)


def live_inputs():
    paths = {HERE / "test-p03-current.py", HERE / "check-bridge.ps1", HERE / "p03-results.json", PRIOR_RECORD, ROOT / "Cargo.toml",
             ROOT / "Cargo.lock", ROOT / "spec/spec-graph.json"}
    # The bridge is its own locked workspace. Keep each local library's
    # complete module tree, excluding separate Cargo binary targets.
    lock = tomllib.loads((HERE / "bridge/Cargo.lock").read_text(encoding="utf-8"))
    for package in lock["package"]:
        if "source" in package or package["name"] == "anvl-native-probe-bridge":
            continue
        crate = ROOT / "crates" / package["name"]
        src = crate / "src"
        paths.add(crate / "Cargo.toml")
        paths.update(crate.glob("build.rs"))
        paths.update(path for path in src.rglob("*.rs")
                     if path != src / "main.rs" and not path.is_relative_to(src / "bin"))
    # Includes the probe's own src/bin/p03.rs and its out-of-tree module.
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
        inputs = live_inputs()
        # The isolated bridge needs the elaborate library, its build script
        # and transitive syntax dependency, but never enables the CLI feature.
        for path in ("crates/anvl-elaborate/Cargo.toml", "crates/anvl-elaborate/build.rs",
                     "crates/anvl-elaborate/src/lib.rs", "crates/anvl-syntax/src/parser.rs",
                     "experiments/native-backend-001/bridge/src/bin/p03.rs"):
            assert path in inputs, "missing P03 build input: " + path
        for path in inputs:
            assert not path.startswith(("crates/anvl-elaborate/src/bin/", "crates/anvl-native/")), path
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
            assert str(error) == "P03 recorded/fresh mismatch: changed input bridge/src/bin/p03.rs"
        else:
            raise AssertionError("historical reader accepted as current")
        # Isolate the original manifest mismatch behind the newly changed reader.
        current_reader = copy.deepcopy(historical)
        current_reader["input_hashes"]["bridge/src/bin/p03.rs"] = old.sha256((HERE / "bridge/src/bin/p03.rs").read_bytes())
        try:
            old.check_record(current_reader, historical["baseline"])
        except ValueError as error:
            assert str(error) == "P03 recorded/fresh mismatch: changed input bridge/Cargo.toml"
        else:
            raise AssertionError("historical pins accepted as current inputs")
        for path in ARCHIVED_INPUTS:
            changed = copy.deepcopy(historical)
            changed["input_hashes"][path] = old.sha256((HERE / path).read_bytes())
            assert changed["input_hashes"][path] != historical["input_hashes"][path]
            try:
                validate_historical(changed)
            except ValueError as error:
                assert str(error) == "P03 recorded/fresh mismatch: changed input " + path
            else:
                raise AssertionError("current input substituted for historical bytes: " + path)
        print(f"Verified historical inputs and rejected stale pins, {len(ARCHIVED_INPUTS)} substitutions and an incomplete record")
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
        for path in ("spec/spec-graph.json", "crates/anvl-elaborate/src/lib.rs", "crates/anvl-syntax/src/parser.rs"):
            changed = copy.deepcopy(current)
            assert path in changed["live_input_hashes"]
            changed["live_input_hashes"][path] = "0" * 64
            try:
                validate_current(changed, report)
            except ValueError as error:
                assert str(error) == "missing or changed current input inventory"
            else:
                raise AssertionError("changed current input accepted: " + path)
    print(json.dumps(report, sort_keys=True))


if __name__ == "__main__":
    main()
