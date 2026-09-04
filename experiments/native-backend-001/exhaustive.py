"""Complete P02 domain controller, separate from the native code generators."""
import hashlib
import json
import pathlib
import re
import struct
import subprocess
import sys

from bridge import canonical, request, verify_response
from native import HERE, ROOT, NativeTools, decode, file_hash, qualify

OPERATORS = ("add", "subtract", "multiply", "divide", "remainder")


def batches():
    for start in range(0, 65536, 4096):
        yield [[index // 256, index % 256] for index in range(start, start + 4096)]


def check_coverage(record):
    expected = {(op, width, route, level) for op in OPERATORS for width in (32, 64)
                for route in ("N01", "N02", "N03") for level in (0, 2)}
    seen = set()
    try:
        if record["status"] != "passed" or record["unique_source_inputs"] != 655360 or record["native_evaluations"] != 3932160:
            raise ValueError("incomplete exhaustive campaign")
        for cell in record["cells"]:
            key = tuple(cell[k] for k in ("operator", "width", "route", "level"))
            if key not in expected or key in seen or cell["batches"] != 16 or cell["observations"] != 65536:
                raise ValueError("missing/duplicated/partial exhaustive cell")
            if not re.fullmatch(r"[0-9a-f]{64}", cell["actual_sha256"]) or cell["actual_sha256"] != cell["expected_sha256"]:
                raise ValueError("exhaustive stream mismatch")
            seen.add(key)
        if seen != expected:
            raise ValueError("missing exhaustive cells")
    except (KeyError, TypeError) as error:
        raise ValueError("malformed exhaustive record") from error


def main():
    if not __debug__:
        raise SystemExit("assertion-disabled replay is unsupported")
    baseline = pathlib.Path(sys.argv[1]).resolve(strict=True)
    if not baseline.is_relative_to(ROOT / "target/native-backend-001"):
        raise ValueError("baseline is outside task scratch")
    smoke = json.loads((baseline / "smoke.json").read_bytes())
    if smoke["status"] != "passed" or smoke["native_observations"] != 360 or smoke["sandbox_controls"] != 11:
        raise ValueError("native smoke and containment prerequisites incomplete")
    producer = ROOT / "target/native-backend-001/bridge-linux/debug/anvl-native-probe-bridge"
    if file_hash(producer) != smoke["producer_sha256"]:
        raise ValueError("stale checked producer")
    contract = json.loads((HERE / "scalar-native-contract.json").read_bytes())
    if file_hash(HERE / "fixtures-p01-p02.json") != contract["source_fixtures_sha256"]:
        raise ValueError("source fixture freeze changed")
    fixtures = json.loads((HERE / "fixtures-p01-p02.json").read_bytes())
    tools = NativeTools()
    print(f"Exhaustive attempt retained: {tools.directory}", flush=True)
    cells, batch_records = [], []
    report = {"schema": "anvl-native-exhaustive/1", "status": "running", "cells": cells,
              "unique_source_inputs": 0, "native_evaluations": 0, "baseline_smoke_sha256": file_hash(baseline / "smoke.json"),
              "producer_sha256": file_hash(producer), "failures": []}
    output = tools.directory / "exhaustive.json"
    try:
        for fixture in fixtures["arithmetic"]:
            for width in (32, 64):
                streams = {(route, level): hashlib.sha256() for route in ("N01", "N02", "N03") for level in (0, 2)}
                expected_stream = hashlib.sha256()
                for batch_index, inputs in enumerate(batches()):
                    sent = request(fixture, width, inputs)
                    proc = subprocess.run([str(producer)], input=canonical(sent), capture_output=True, timeout=60, check=True)
                    received = json.loads(proc.stdout)
                    ssa = verify_response(sent, received)
                    expected = [row["ssa"] for row in received["observations"]]
                    expected_bytes = [canonical(row) + b"\n" for row in expected]
                    for row in expected_bytes: expected_stream.update(row)
                    for route, level in streams:
                        name = f"{fixture['id']}-{width}-{route}-O{level}"
                        directory = baseline / name
                        binding = json.loads((directory / "binding.json").read_bytes())
                        executable = directory / "probe"
                        cell = next(row for row in smoke["results"] if row["id"] == name)
                        if (binding["route"], binding["level"], binding["source_width"], binding["native_triple"], binding["ssa_sha256"]) != (route, level, width, contract["native_triple"], received["ssa_sha256"]):
                            raise ValueError("stale executable binding: " + name)
                        if file_hash(executable) != binding["executable_sha256"] or binding["executable_sha256"] != cell["executable_sha256"]:
                            raise ValueError("substituted executable: " + name)
                        code, native_bytes, stderr = tools.execute(executable, [row + [0] for row in inputs])
                        if code != 0 or len(native_bytes) != 8 * len(inputs):
                            raise ValueError(f"{name} batch {batch_index}: incomplete native execution {code}: {stderr!r}")
                        for ordinal, (word,) in enumerate(struct.iter_unpack("<Q", native_bytes)):
                            actual = decode(word, ssa, fixture["id"])
                            actual_bytes = canonical(actual) + b"\n"
                            if actual_bytes != expected_bytes[ordinal]:
                                mismatch = {"id": name, "batch": batch_index, "input": inputs[ordinal], "source": fixture["source"],
                                            "expected": expected[ordinal], "actual": actual, "ssa": ssa}
                                (tools.directory / "first-mismatch.json").write_bytes(canonical(mismatch))
                                raise ValueError(f"complete-observation mismatch: {name}/{batch_index}/{ordinal}; exact scalar reproducer retained")
                            streams[(route, level)].update(actual_bytes)
                        report["native_evaluations"] += len(inputs)
                    report["unique_source_inputs"] += len(inputs)
                    batch_records.append({"operator": fixture["operator"], "width": width, "batch": batch_index,
                                          "inputs": len(inputs), "inputs_sha256": sent["inputs_sha256"], "ssa_sha256": received["ssa_sha256"]})
                    output.write_bytes(canonical(report))
                    print(f"PASS exhaustive {fixture['id']}/{width} batch {batch_index+1}/16: 4096 inputs, six native cells", flush=True)
                for (route, level), stream in streams.items():
                    cells.append({"operator": fixture["operator"], "width": width, "route": route, "level": level,
                                  "batches": 16, "observations": 65536, "actual_sha256": stream.hexdigest(), "expected_sha256": expected_stream.hexdigest()})
        qualify()
        report["status"] = "passed"
        check_coverage(report)
    except BaseException as error:
        report["status"] = "failed"
        report["failures"].append(str(error))
        raise
    finally:
        report["commands_sha256"] = file_hash(tools.directory / "commands.json") if tools.commands else None
        report["input_batches"] = batch_records
        output.write_bytes(canonical(report))
    print(json.dumps({"status": "passed", "unique_source_inputs": report["unique_source_inputs"],
                      "native_evaluations": report["native_evaluations"], "evidence": str(output)}), flush=True)


if __name__ == "__main__":
    main()
