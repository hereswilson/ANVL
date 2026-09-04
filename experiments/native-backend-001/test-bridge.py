"""Bounded subprocess smoke/transport controls, with the independent model."""
import copy
import json
import pathlib
import subprocess
import sys

from bridge import canonical, request, sha256, verify_response

ROOT = pathlib.Path(__file__).resolve().parents[2]


def run(producer, payload, success):
    completed = subprocess.run([str(producer)], input=payload, capture_output=True, timeout=60)
    assert completed.returncode == (0 if success else 2), (completed.returncode, completed.stderr[:1000])
    output = json.loads(completed.stdout)
    assert output["schema"] == ("anvl-native-bridge-response/1" if success else "anvl-native-bridge-error/1")
    return output


def main():
    producer = pathlib.Path(sys.argv[1]).resolve(strict=True)
    fixture_path = pathlib.Path(__file__).with_name("fixtures-p01-p02.json")
    assert sha256(fixture_path.read_bytes()) == "428916c7833b88342593d17cf327a927537b6ec91f41e429a82a81a3ea00dcda"
    fixtures = json.loads(fixture_path.read_bytes())
    observations = []
    controls = []
    for width in (32, 64):
        for fixture in fixtures["arithmetic"] + [fixtures["branch"]]:
            inputs = fixture.get("arguments", [[0, 0], [1, 0], [255, 1], [255, 2], [127, 2]])
            sent = request(fixture, width, inputs)
            received = run(producer, canonical(sent), True)
            verify_response(sent, received)
            assert run(producer, canonical(sent), True) == received, "nondeterministic bridge"
            observations.extend(received["observations"])
            if fixture["id"] == "u8-div":
                for key in ("source_sha256", "inputs_sha256", "target_width", "id", "ssa_sha256"):
                    bad = copy.deepcopy(received)
                    bad[key] = "wrong"
                    controls.append(expect_rejection(sent, bad, f"{width}-{key}"))
                bad = copy.deepcopy(received)
                bad["observations"][0]["ssa"]["outcome"]["panic"]["payload"] = "Overflow"
                controls.append(expect_rejection(sent, bad, f"{width}-ssa-panic"))
                for field in ("payload", "node_ordinal", "definition"):
                    bad = copy.deepcopy(received)
                    for kind in ("source", "ssa"):
                        bad["observations"][0][kind]["outcome"]["panic"][field] = "wrong"
                    controls.append(expect_rejection(sent, bad, f"{width}-correlated-{field}"))
                for field in ("inout_outputs", "host_events", "allocation_events"):
                    bad = copy.deepcopy(received)
                    for kind in ("source", "ssa"):
                        bad["observations"][0][kind][field] = ["wrong"]
                    controls.append(expect_rejection(sent, bad, f"{width}-correlated-{field}"))
                for field, value in (("ordinal", 7), ("arguments", [255, 0])):
                    bad = copy.deepcopy(received)
                    bad["observations"][0][field] = value
                    controls.append(expect_rejection(sent, bad, f"{width}-row-{field}"))
                bad = copy.deepcopy(received)
                bad["program"]["target_width"] = 16
                controls.append(expect_rejection(sent, bad, f"{width}-graph-target"))
                bad = copy.deepcopy(received)
                bad["ssa"]["target_width"] = 16
                bad["ssa_sha256"] = sha256(canonical(bad["ssa"]))
                controls.append(expect_rejection(sent, bad, f"{width}-ssa-target"))
    for payload in (b"{", b"[]", b" " * (1024 * 1024 + 1)):
        run(producer, payload, False)
    assert len(observations) == 60 and len(controls) == 32
    print(json.dumps({"status": "passed", "actual_source_program_targets": 12,
                      "source_ssa_independent_agreements": len(observations),
                      "deterministic_replays": 12, "response_mutants_detected": controls,
                      "process_input_rejections": 3, "producer_sha256": sha256(producer.read_bytes()),
                      "observation_stream_sha256": sha256(canonical(observations)),
                      "native_executions": 0}, sort_keys=True))


def expect_rejection(sent, received, name):
    try:
        verify_response(sent, received)
    except ValueError:
        return name
    raise AssertionError(f"response mutation escaped: {name}")


if __name__ == "__main__":
    main()
