"""Frozen P01 boundary execution, after actual sandbox controls pass."""
import copy
import json
import pathlib
import struct
import subprocess
import sys

from bridge import canonical, request, sha256, verify_response
from native import HERE, ROOT, NativeTools, decode, file_hash, qualify


def main():
    if not __debug__:
        raise SystemExit("assertion-disabled replay is unsupported")
    sdk = json.loads((HERE / "local-sdk.json").read_bytes())
    for fault in ("missing", "stale"):
        bad = copy.deepcopy(sdk)
        bad["tools"]["cc1"]["path" if fault == "missing" else "sha256"] = "/anvl-not-a-tool" if fault == "missing" else "0" * 64
        try: qualify(bad)
        except ValueError: pass
        else: raise AssertionError(f"escaped {fault} SDK")
    tools = NativeTools()
    print(f"Native attempt retained: {tools.directory}", flush=True)
    tools.setup_runner()
    stub = tools.directory / "io-control.c"
    stub.write_text("typedef unsigned long long u64; u64 anvl_probe(u64 a,u64 b,u64 c){return a;}\n")
    tools.c_object(stub, tools.directory / "io-control.o")
    control = tools.directory / "io-control"
    tools.link(tools.directory / "io-control.o", control)
    code, out, _ = tools.execute(control, [[42, 0, 0]])
    assert code == 0 and out == struct.pack("<Q", 42), "contained I/O"
    for mode in ("open", "socket", "fork", "mmap"):
        code, out, _ = tools.execute(control, [], mode)
        assert code == 0 and out == b"", mode
    assert tools.execute_bytes(control, b"x")[0] == 2
    assert tools.execute(control, [[0, 0, 0]] * 4097)[0] == 2
    assert tools.execute(control, [], "loop", timeout=1)[0] == "timeout"
    code, out, _ = tools.execute(control, [], "write")
    assert code != 0 and len(out) == 4194304, "output limit"
    fixtures = json.loads((HERE / "fixtures-p01-p02.json").read_bytes())
    producer = ROOT / "target/native-backend-001/bridge-linux/debug/anvl-native-probe-bridge"
    results = []
    for fixture in fixtures["arithmetic"] + [fixtures["branch"]]:
        for width in (32, 64):
            sent = request(fixture, width, fixture.get("arguments", [[0, 0], [1, 0], [255, 1], [255, 2], [127, 2]]))
            proc = subprocess.run([str(producer)], input=canonical(sent), capture_output=True, timeout=60, check=True)
            received = json.loads(proc.stdout)
            ssa = verify_response(sent, received)
            for route in ("N01", "N02", "N03"):
                for level in (0, 2):
                    name = f"{fixture['id']}-{width}-{route}-O{level}"
                    executable = tools.compile(ssa, route, level, name)
                    inputs = [[int(v) for v in row] + [0] * (3-len(row)) for row in sent["inputs"]]
                    code, out, err = tools.execute(executable, inputs)
                    assert code == 0 and len(out) == len(inputs)*8, (name, code, out, err)
                    actual = [decode(value[0], ssa, sent["id"]) for value in struct.iter_unpack("<Q", out)]
                    expected = [row["ssa"] for row in received["observations"]]
                    assert canonical(actual) == canonical(expected), (name, inputs, actual, expected)
                    results.append({"id": name, "observations": len(actual), "observation_sha256": sha256(canonical(actual)),
                                    "executable_sha256": file_hash(executable), "ssa_sha256": received["ssa_sha256"]})
                    print(f"PASS {name}: {len(actual)} complete native observations", flush=True)
    assert len(results) == 72 and sum(r["observations"] for r in results) == 360
    qualify()
    summary = {"schema": "anvl-native-smoke/1", "status": "passed", "sandbox_controls": 11, "results": results,
               "native_observations": 360, "producer_sha256": file_hash(producer), "commands_sha256": file_hash(tools.directory / "commands.json"),
               "limits": "Boundary smoke only; no exhaustive, performance, other ISA, production ABI or architecture-promotion claim."}
    (tools.directory / "smoke.json").write_bytes(canonical(summary))
    print(json.dumps({"status": "passed", "native_observations": 360, "evidence": str(tools.directory / "smoke.json")}), flush=True)


if __name__ == "__main__":
    main()
