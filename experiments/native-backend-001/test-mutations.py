"""Run valid-but-wrong code through the actual contained native pipeline."""
import json
import struct
import subprocess

import native
from bridge import canonical, request, verify_response
from mutations import mutated_text
from native import HERE, ROOT, NativeTools, decode, file_hash, qualify


def main():
    if not __debug__:
        raise SystemExit("assertion-disabled replay is unsupported")
    matrix = json.loads((HERE / "mutation-contract.json").read_bytes())
    fixtures = json.loads((HERE / "fixtures-p01-p02.json").read_bytes())
    by_id = {f["id"]: f for f in fixtures["arithmetic"] + [fixtures["branch"]]}
    producer = ROOT / "target/native-backend-001/bridge-linux/debug/anvl-native-probe-bridge"
    tools = NativeTools()
    print(f"Mutation attempt retained: {tools.directory}", flush=True)
    tools.setup_runner()
    results = []
    for case in matrix["cases"]:
        for width in matrix["widths"]:
            sent = request(by_id[case["fixture"]], width, case["arguments"])
            proc = subprocess.run([str(producer)], input=canonical(sent), capture_output=True, timeout=60, check=True)
            received = json.loads(proc.stdout)
            ssa = verify_response(sent, received)
            expected = [r["ssa"] for r in received["observations"]]
            for route in matrix["routes"]:
                for level in matrix["levels"]:
                    name = f"{case['fault']}-{width}-{route}-O{level}"
                    original_lower = native.lower
                    try:
                        native.lower = lambda program, selected: mutated_text(program, selected, case["fault"])
                        executable = tools.compile(ssa, route, level, name)
                    finally:
                        native.lower = original_lower
                    inputs = [[int(v) for v in row] + [0] * (3-len(row)) for row in sent["inputs"]]
                    code, out, err = tools.execute(executable, inputs)
                    actual, reason = None, None
                    if code != 0 or len(out) != 8 * len(inputs):
                        reason = "abnormal_or_incomplete_execution"
                    else:
                        try:
                            actual = [decode(word[0], ssa, sent["id"]) for word in struct.iter_unpack("<Q", out)]
                        except ValueError:
                            reason = "invalid_observation"
                        else:
                            if canonical(actual) != canonical(expected):
                                reason = "complete_observation_mismatch"
                    record = {"id": name, "fault": case["fault"], "width": width, "route": route, "level": level,
                              "detected": reason is not None, "reason": reason, "exit": code, "stdout_hex": out.hex(),
                              "stderr": err.decode(errors="replace"), "expected": expected, "actual": actual,
                              "request": sent, "ssa": ssa, "producer_sha256": file_hash(producer),
                              "executable_sha256": file_hash(executable)}
                    (executable.parent / "observation.json").write_bytes(canonical(record))
                    results.append(record)
                    (tools.directory / "mutations.json").write_bytes(canonical({"status": "running", "results": results}))
                    assert reason is not None, f"undetected semantic mutant: {name} (no-op injection must fail)"
                    print(f"PASS killed {name}: {reason}", flush=True)
    assert len(results) == 72 and all(r["detected"] for r in results)
    qualify()
    report = {"schema": "anvl-native-mutations/1", "status": "passed", "compiled_mutants": 72,
              "detected_mutants": 72, "results": results, "contract_sha256": file_hash(HERE / "mutation-contract.json"),
              "commands_sha256": file_hash(tools.directory / "commands.json")}
    (tools.directory / "mutations.json").write_bytes(canonical(report))
    print(json.dumps({"status": "passed", "compiled_and_detected_mutants": 72, "evidence": str(tools.directory / "mutations.json")}), flush=True)


if __name__ == "__main__":
    main()
