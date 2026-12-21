"""Measure local telemetry artifacts in fresh native and Node processes. No browser is involved."""
import argparse
import base64
import hashlib
import json
import math
from pathlib import Path
import platform
import re
import shutil
import statistics

import bench


HELPER = Path(__file__).resolve().with_name("deploy-wasm.mjs")
# Reading, low, high, valid, enabled. Inverted bounds take precedence over both flags.
CASES = (
    ("42 10 100 true true", 0),
    ("10 10 100 true true", 0),
    ("100 10 100 true true", 0),
    ("255 255 255 true true", 0),
    ("0 10 100 false true", 1),
    ("255 10 100 true false", 1),
    ("42 100 10 false false", 2),
    ("42 100 10 true true", 2),
    ("9 10 100 true true", 3),
    ("101 10 100 true true", 4),
)
PHASES = ("read_decode_ms", "compile_ms", "instantiate_ms", "first_call_ms")
TIMES = (*PHASES, "first_result_ms", "native_wall_ms", "node_wall_ms")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def artifacts(page, native):
    html = page.read_bytes()
    match = re.search(rb'id="wasm">([A-Za-z0-9+/=]+)</script>', html)
    require(match and html.count(b'id="wasm"') == 1, "expected one embedded Wasm payload")
    wasm = base64.b64decode(match[1], validate=True)
    require(base64.b64encode(wasm) == match[1] and wasm.startswith(b"\0asm\1\0\0\0"), "invalid Core Wasm")
    info = {}
    for label, data in (("page", html), ("wasm", wasm), ("native", native.read_bytes()),
                        ("helper", HELPER.read_bytes())):
        require(data, f"empty {label}")
        info[label + "_bytes"] = len(data)
        info[label + "_sha256"] = hashlib.sha256(data).hexdigest()
    return info


def duration(value):
    return type(value) in (int, float) and math.isfinite(value) and value >= 0


def launch(command):
    code, out, err, seconds, peak = bench.measure(command, timeout=30)
    require(type(code) is int and code == 0 and err == "", f"exit {code}, stderr {err[:160]!r}")
    require(duration(seconds) and seconds > 0 and math.isfinite(seconds * 1000), "invalid process time")
    require(peak is None or (type(peak) is int and peak > 0), "invalid peak bytes")
    return out, seconds * 1000, peak


def run_native(native, case):
    arguments, answer = case
    output, wall, peak = launch([str(native), *arguments.split()])
    require(output == f"{answer}\n", f"wrong native output for {arguments}, expected {answer}")
    return dict(native_wall_ms=wall, native_peak_bytes=peak)


def unique_fields(pairs):
    obj = dict(pairs)
    require(len(obj) == len(pairs), "duplicate JSON field")
    return obj


def run_node(node, page, info):
    output, wall, peak = launch([str(node), str(HELPER), str(page)])
    data = json.loads(output, object_pairs_hook=unique_fields)
    fields = {*PHASES, "first_result_ms", "result", "checks", "node", "v8",
              "wasm_bytes", "wasm_sha256", "wasm_memory_bytes", "rss_bytes", "heap_used_bytes"}
    require(type(data) is dict and data.keys() == fields, "unexpected helper fields")
    for key in ("wasm_bytes", "checks", "rss_bytes", "heap_used_bytes"):
        require(type(data[key]) is int and data[key] > 0, f"invalid {key}")
    require(data["wasm_bytes"] == info["wasm_bytes"] and data["wasm_sha256"] == info["wasm_sha256"],
            "helper Wasm differs from the page")
    require(type(data["result"]) is int and data["result"] == 0 and data["checks"] == len(CASES),
            f"expected first result 0 and exactly {len(CASES)} checks")
    capacity = data["wasm_memory_bytes"]
    require(capacity is None or (type(capacity) is int and capacity >= 0 and capacity % 65536 == 0),
            "invalid wasm_memory_bytes")
    for key, prefix in (("node", "v"), ("v8", "")):
        require(type(data[key]) is str and re.fullmatch(prefix + r"[0-9]+(?:\.[0-9]+)+(?:[-+][\w.-]+)?", data[key]),
                f"invalid {key} version")
    for key in (*PHASES, "first_result_ms"):
        require(duration(data[key]), f"invalid {key}")
    first = data["first_result_ms"]
    require(abs(first - math.fsum(data[k] for k in PHASES)) <= 0.0001 and first <= wall,
            "inconsistent first-result time")
    return dict(data, node_wall_ms=wall, node_peak_bytes=peak)


def benchmark(page, native, repeat):
    require(repeat >= 1, "--repeat must be positive")
    executable = shutil.which("node")
    require(executable, "node not found on PATH")
    node = Path(executable).resolve()
    info = artifacts(page, native)
    for case in CASES:
        run_native(native, case)
    require(artifacts(page, native) == info, "artifacts changed during preflight")
    samples = []
    for trial in range(1, repeat + 1):
        order = ("native", "node") if trial % 2 else ("node", "native")
        row = dict(trial=trial, order=order)
        for kind in order:
            try:
                if kind == "native":
                    row.update(run_native(native, CASES[0]))
                else:
                    row.update(run_node(node, page, info))
            except (OSError, ValueError, OverflowError) as error:
                raise ValueError(f"trial {trial} {kind} failed, {error}") from error
        require(artifacts(page, native) == info, f"artifacts changed in trial {trial}")
        if samples:
            require(all(row[k] == samples[0][k] for k in ("node", "v8", "checks", "wasm_memory_bytes")),
                    f"runtime, control count or Wasm capacity changed in trial {trial}")
        samples.append(row)

    medians = {key: statistics.median(s[key] for s in samples) for key in TIMES}
    return dict(info, repeat=repeat, native_checks=len(CASES), node=samples[0]["node"], v8=samples[0]["v8"],
                system=platform.system(), release=platform.release(), machine=platform.machine(),
                python=platform.python_version(), samples=samples, medians=medians,
                timing_scope="Native wall includes launch through exit. Node wall includes launch, helper checks "
                             "and exit. first_result_ms spans local page read through the first Wasm call.",
                memory_scope="Peak bytes cover only each launched process, null when unavailable. "
                             "rss_bytes and heap_used_bytes are Node snapshots after its first call. "
                             "wasm_memory_bytes is exported capacity after that call, null if absent.")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--page", required=True, type=Path, help="built telemetry HTML")
    parser.add_argument("--native", required=True, type=Path, help="built native validator")
    parser.add_argument("--repeat", type=int, default=9, help="alternating pairs (default 9)")
    args = parser.parse_args(argv)
    try:
        report = benchmark(args.page.resolve(), args.native.resolve(), args.repeat)
        print(json.dumps(report, indent=2, allow_nan=False))
    except (OSError, ValueError, OverflowError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
