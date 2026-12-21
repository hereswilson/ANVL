"""Bounded disposable source instrumentation; exact guarded restoration.

prepare -> baseline build/run + red tests -> instrument -> green tests/build/run
-> compare -> restore. Builds use a separate target directory. No normal binaries
are replaced. File rewrites are exact mechanical substitutions with saved bytes.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import runpy
import sys
from unittest.mock import patch

REPO = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
FILES = ["crates/anvl-runtime/src/lib.rs", "crates/anvl-runtime/src/environment.rs",
         "crates/anvl-elaborate/src/log_stream.rs", "crates/anvl-host/examples/anvl-log-worker.rs"]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def save(path, data):
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def sub(source, old, new, count=1):
    assert source.count(old) == count, ("source drift", old, source.count(old), count)
    return source.replace(old, new)


def rewrite(root, state, label, values):
    # Validate every target before changing any of them. Preserve original newline bytes.
    for name in values:
        assert sha((REPO / name).read_bytes()) == state["current"][name], name
    for name, value in values.items():
        original = (root / "original" / name).read_bytes()
        raw = value.replace("\n", "\r\n").encode() if b"\r\n" in original else value.encode()
        archive = root / label / name
        archive.parent.mkdir(parents=True, exist_ok=True)
        archive.write_bytes(raw)
        (REPO / name).write_bytes(raw)
        state["current"][name] = sha(raw)
    save(root / "state.json", state)


def prepare(root):
    root.mkdir(parents=True, exist_ok=False)
    state = {"current": {}, "original": {}, "normal_binaries": {}}
    for name in ["target/release/examples/anvl-log-worker", "target/release/examples/anvl-log-worker.exe"]:
        state["normal_binaries"][name] = sha((REPO / name).read_bytes())
    for name in FILES:
        raw = (REPO / name).read_bytes()
        dest = root / "original" / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(raw)
        state["current"][name] = state["original"][name] = sha(raw)
    save(root / "state.json", state)
    lib = (REPO / FILES[0]).read_text()
    lib = sub(lib, "mod admission;", '#[path = "../../../experiments/log-cli-001/live-cli/runtime_attribution.rs"]\npub mod diagnostic_attribution;\nmod admission;')
    worker = (REPO / FILES[3]).read_text()
    worker = sub(worker, ".with_value_elements(768_000_000)\n            .with_value_bytes(1_073_741_824)",
                 ".with_value_elements(32_000_000_000)\n        .with_value_bytes(64_000_000_000)\n        .with_transitions(32_000_000)")
    rewrite(root, state, "prepared", {FILES[0]: lib, FILES[3]: worker})


def instrument(root):
    state = json.loads((root / "state.json").read_bytes())
    lib, env, stream, worker = [(REPO / name).read_text() for name in FILES]
    # Count visited nodes locally; one TLS update and one timer per aggregate walk.
    for start, end, kind, value in [
        ("    fn checked_shape(&self)", "\n}\n\n#[derive(Clone, Copy, Debug, Default", 0, "self"),
        ("fn runtime_value_matches_target(", "\nfn validate_reachability(", 1, "root"),
        ("pub fn runtime_value_is_affine(", "\nenum Step {", 2, "root"),
    ]:
        a, b = lib.index(start), lib.index(end, lib.index(start))
        section = lib[a:b]
        pos = section.index("{\n") + 2
        section = section[:pos] + f"        let mut diagnostic = diagnostic_attribution::Walk::new({kind}, {value});\n" + section[pos:]
        needle = "while let Some((value, depth)) = pending.pop() {" if kind == 0 else "while let Some(value) = pending.pop() {"
        section = sub(section, needle, needle + "\n            diagnostic.nodes += 1;")
        lib = lib[:a] + section + lib[b:]
    for old, new in [
        ("self.value(value.clone())", "self.value(diagnostic_attribution::copy(6, value))"),
        ("self.environment.insert(binder, value.clone());", "self.environment.insert(binder, diagnostic_attribution::copy(4, &value));"),
        ("                    .insert(binder.clone(), value.clone())", "                    .insert(binder.clone(), diagnostic_attribution::copy(5, &value))"),
        ("response: value.clone(),", "response: diagnostic_attribution::copy(7, &value),"),
        ("Box::new(arguments[0].clone())", "Box::new(diagnostic_attribution::copy(9, &arguments[0]))"),
        ("                        arguments[0].clone()", "                        diagnostic_attribution::copy(9, &arguments[0])"),
        ("let value = value.clone();", "let value = diagnostic_attribution::copy(3, value);"),
        (".insert(result_binder.clone(), value.clone());", ".insert(result_binder.clone(), diagnostic_attribution::copy(8, &value));"),
        ("bindings.insert(binder.clone(), value.clone())", "bindings.insert(binder.clone(), diagnostic_attribution::copy(10, value))"),
    ]:
        lib = sub(lib, old, new)
    env = sub(env, "use std::{cell::Cell, collections::BTreeMap, rc::Rc};", "use std::{cell::Cell, collections::BTreeMap, rc::Rc};\nuse super::diagnostic_attribution as diag;")
    env = sub(env, "Self::Shared(value) => Rc::unwrap_or_clone(value).value,", "Self::Shared(value) => {\n                let _probe = (Rc::strong_count(&value) > 1).then(|| diag::copy_guard(12, &value.value));\n                Rc::unwrap_or_clone(value).value\n            },")
    env = sub(env, "                let shared = Rc::make_mut(value);", "                let shared = {\n                    let _probe = (Rc::strong_count(value) > 1).then(|| diag::copy_guard(11, &value.value));\n                    Rc::make_mut(value)\n                };")
    env = sub(env, "            return Ok(shape);", "            diag::event(13, &self.value);\n            return Ok(shape);")
    env = sub(env, "        if !runtime_value_matches_target(&self.value, target) {", "        diag::event(14, &self.value);\n        if !runtime_value_matches_target(&self.value, target) {")
    env = sub(env, "let slot = self.values.get_mut(binder)?;", "let slot = self.values.get_mut(binder)?;\n        diag::event(16, slot.value());")
    env = sub(env, "            self.indexed = None;", "            if let Some(value) = self.get(binder) { diag::event(15, value); }\n            self.indexed = None;")
    env = sub(env, "            return Ok(*shape);", "            if let Some(value) = self.get(binder) { diag::event(13, value); }\n            return Ok(*shape);")
    env = sub(env, "        if let Some((cached, cached_target, shape)) = &self.indexed", "        if let Some(value) = self.get(binder) { diag::event(17, value); }\n        if let Some((cached, cached_target, shape)) = &self.indexed")
    env = sub(env, "        if !runtime_value_matches_target(value, target) {", "        diag::event(14, value);\n        if !runtime_value_matches_target(value, target) {")
    stream = sub(stream, "    let observation = interpreter.run_with_host", "    anvl_runtime::diagnostic_attribution::start();\n    let observation = interpreter.run_with_host")
    stream = sub(stream, "    Ok(SourceLiveOutput {", "    anvl_runtime::diagnostic_attribution::stop();\n    Ok(SourceLiveOutput {")
    # Only the live source boundary, not replay helpers. Disjoint phase intervals.
    live, replay = stream.split("#[derive(Clone, Copy, Debug)]\npub enum ReplayEngine", 1)
    live = sub(live, "    let compiled =", "    let diagnostic_compile = std::time::Instant::now();\n    let compiled =")
    live = sub(live, "    validate_operations(&compiled, false)?;", "    let diagnostic_compile_ns = diagnostic_compile.elapsed().as_nanos() as u64;\n    let diagnostic_admit = std::time::Instant::now();\n    validate_operations(&compiled, false)?;")
    live = sub(live, "    anvl_runtime::diagnostic_attribution::start();", "    let diagnostic_admit_ns = diagnostic_admit.elapsed().as_nanos() as u64;\n    anvl_runtime::diagnostic_attribution::start();")
    validation = "observation.validate_structure(context, program.entry(), target, output_budget)"
    live = sub(live, "    Ok(SourceLiveOutput {", "    let diagnostic_validate = std::time::Instant::now();\n    let output = " + validation + ";\n    anvl_runtime::diagnostic_attribution::record_phases([diagnostic_compile_ns, diagnostic_admit_ns, diagnostic_validate.elapsed().as_nanos() as u64]);\n    Ok(SourceLiveOutput {")
    live = sub(live, "output: " + validation + ",", "output,")
    stream = live + "#[derive(Clone, Copy, Debug)]\npub enum ReplayEngine" + replay
    worker = sub(worker, '    evidence["exit_code"] = json!(code);', '    let (rows, runtime_ns) = anvl_runtime::diagnostic_attribution::report();\n    evidence["runtime_attribution"] = json!({"labels":anvl_runtime::diagnostic_attribution::LABELS, "buckets":anvl_runtime::diagnostic_attribution::BUCKETS, "columns":["calls","nodes_or_direct_slots","ns"], "rows":rows, "runtime_ns":runtime_ns});\n    evidence["exit_code"] = json!(code);')
    worker = sub(worker, '"runtime_ns":runtime_ns}', '"runtime_ns":runtime_ns, "phase_labels":["compile","admit_setup","validate_output"], "phases_ns":anvl_runtime::diagnostic_attribution::phases(), "worker_ns":started.elapsed().as_nanos() as u64}')
    rewrite(root, state, "instrumented", dict(zip(FILES, [lib, env, stream, worker])))


def restore(root):
    state = json.loads((root / "state.json").read_bytes())
    for name in FILES:
        assert sha((REPO / name).read_bytes()) == state["current"][name], ("refuse to overwrite new changes", name)
    for name in FILES:
        raw = (root / "original" / name).read_bytes()
        assert sha(raw) == state["original"][name]
        (REPO / name).write_bytes(raw)
        state["current"][name] = sha(raw)
    state["restored"] = True
    save(root / "state.json", state)


def validate_probe(probe):
    assert probe["phase_labels"] == ["compile", "admit_setup", "validate_output"]
    assert len(probe["phases_ns"]) == 3 and all(type(v) is int and v > 0 for v in probe["phases_ns"])
    assert type(probe["worker_ns"]) is int and probe["worker_ns"] >= sum(probe["phases_ns"]) + probe["runtime_ns"]
    labels = ["shape", "target", "affine", "clone_read", "clone_write", "clone_replace", "clone_literal", "clone_host", "clone_ensures", "clone_builtin", "clone_pattern", "cow", "unwrap_copy", "cache_hit", "cache_miss", "invalidate", "snapshot", "cache_lookup"]
    assert probe["labels"] == labels
    assert probe["buckets"] == ["array65536", "array4096", "array256", "other_aggregate", "scalar"]
    assert probe["columns"] == ["calls", "nodes_or_direct_slots", "ns"]
    rows = probe["rows"]
    assert len(rows) == len(labels)
    for kind, buckets in enumerate(rows):
        assert len(buckets) == 5
        for bucket, row in enumerate(buckets):
            assert len(row) == 3 and all(type(v) is int and v >= 0 for v in row)
            if not row[0]:
                assert row == [0, 0, 0]
            if bucket == 4:
                assert row[2] == 0
            if kind < 3:
                assert row[1] >= row[0]
            if kind >= 13:
                assert row[1:] == [0, 0]
    assert probe["runtime_ns"] > sum(row[2] for kind in rows for row in kind)
    for k in range(3):
        assert rows[k][0][0] > 0 and rows[k][0][1] == rows[k][0][0] * 65537
    assert sum(v[0] for v in rows[13]) > 0 and sum(v[0] for v in rows[14]) > 0
    for bucket in range(5):
        assert rows[17][bucket][0] == rows[13][bucket][0] + rows[14][bucket][0]


def run(root, worker, variant):
    assert sys.platform == "linux", "attribution uses existing Linux native supervisor"
    out = root / variant
    sys.path.insert(0, str(HERE))
    sys.argv = [str(HERE / "worker_tests.py"), "--worker", str(worker), "--evidence", str(out), "--case", "direct-and-forged-bypass"]
    def checked_exit(code):
        if code:
            raise SystemExit(code)
    with patch.object(sys, "exit", checked_exit):
        harness = runpy.run_path(str(HERE / "worker_tests.py"))
    # Preserve the common runner's full source/binary archive even on later failure.
    receipt = json.loads((out / "results.json").read_bytes())
    receipt["attribution_controls"] = {}
    for name in ["runtime_attribution.py", "runtime_attribution.rs", "post-cache-plan.json", "oracle_timing.py"]:
        raw = (HERE / name).read_bytes()
        (out / name).write_bytes(raw)
        receipt["attribution_controls"][name] = sha(raw)
    receipt["measurements"] = []
    receipt["bypass"] = receipt["cases"][0]["detail"]
    save(out / "results.json", receipt)
    for count in (2, 128):
        name = f"attribution-{count}"
        data = b'{"service":"api","level":"info","duration_ms":1}\n' * count
        expected = ('{"groups":[{"service":"api","count":' + str(count) + ',"duration_sum_ms":' + str(count) + ',"duration_max_ms":1}]}\n').encode()
        row = harness["application"](name, data, expected=(0, expected, b""))
        if variant == "probed":
            validate_probe(row["worker"]["runtime_attribution"])
        else:
            assert "runtime_attribution" not in row["worker"]
        row["count"] = count
        row["input_sha256"] = sha(data)
        receipt["measurements"].append(row)
        save(out / "results.json", receipt)
        print(variant, count, row["supervisor"]["elapsed_ms"], flush=True)
    for path, binding in receipt["inputs"].items():
        assert sha(Path(path).read_bytes()) == binding["sha256"], ("source changed during measurement", path)
    for name, digest in receipt["attribution_controls"].items():
        assert sha((HERE / name).read_bytes()) == digest


def compare(root):
    base, probed = [json.loads((root / name / "results.json").read_bytes()) for name in ("baseline", "probed")]
    result = {"scope": "Linux W64 single-pair diagnostic attribution, not speedup", "measurements": []}
    assert len(base["measurements"]) == len(probed["measurements"]) == 2
    for a, b in zip(base["measurements"], probed["measurements"]):
        assert a["count"] == b["count"] and a["input_sha256"] == b["input_sha256"]
        # All observed ANVL work/results must remain identical, not just the return.
        for key in a["worker"]:
            if key != "elapsed_ms":
                assert a["worker"][key] == b["worker"][key], key
        probe = b["worker"]["runtime_attribution"]
        validate_probe(probe)
        faults = []
        for change in ("missing_probe", "missing_hit", "wrong_visit_count", "missing_phase", "phase_overflow"):
            broken = copy.deepcopy(probe)
            if change == "missing_probe":
                broken = {}
            elif change == "missing_hit":
                bucket = next(i for i, row in enumerate(broken["rows"][13]) if row[0])
                broken["rows"][13][bucket][0] -= 1
            elif change == "wrong_visit_count":
                broken["rows"][1][0][1] -= 1
            elif change == "missing_phase":
                del broken["phases_ns"]
            else:
                broken["phases_ns"][0] = broken["worker_ns"]
            try:
                validate_probe(broken)
            except (AssertionError, KeyError):
                faults.append(change)
            else:
                raise AssertionError(("fault escaped", change))
        rows = probe["rows"]
        hits, misses = (sum(x[0] for x in rows[k]) for k in (13, 14))
        result["measurements"].append({"count": a["count"], "runtime_ms": probe["runtime_ns"] / 1e6,
            "phases_ms": dict(zip(probe["phase_labels"], [v / 1e6 for v in probe["phases_ns"]])),
            "worker_remainder_ms": (probe["worker_ns"] - sum(probe["phases_ns"]) - probe["runtime_ns"]) / 1e6,
            "baseline_worker_ms": a["worker"]["elapsed_ms"], "probed_worker_ms": b["worker"]["elapsed_ms"],
            "cache_hits": hits, "cache_misses": misses, "cache_hit_fraction": hits / (hits + misses),
            "timed_aggregate_ms": {label: sum(x[2] for x in buckets) / 1e6 for label, buckets in zip(probe["labels"], rows)},
            "nodes_or_direct_slots": {label: sum(x[1] for x in buckets) for label, buckets in zip(probe["labels"], rows)},
            "checker_faults_rejected": faults})
    save(root / "comparison.json", result)
    print(json.dumps(result, indent=2))


def verify(root):
    state = json.loads((root / "state.json").read_bytes())
    assert state.get("restored") is True
    for name in FILES:
        assert sha((REPO / name).read_bytes()) == state["original"][name]
    binaries = state["normal_binaries"]
    for name, digest in binaries.items():
        assert sha((REPO / name).read_bytes()) == digest
    bindings = 0
    for variant in ("baseline", "probed"):
        directory = root / variant
        receipt = json.loads((directory / "results.json").read_bytes())
        for binding in receipt["inputs"].values():
            assert sha((directory / binding["archive"]).read_bytes()) == binding["sha256"]
            bindings += 1
        for name, digest in receipt["attribution_controls"].items():
            assert sha((directory / name).read_bytes()) == digest
            bindings += 1
    checks = ["linux-red.log", "linux-tests.log", "linux-clippy.log",
              "linux-baseline-build.log", "linux-probed-build.log", "comparison.json",
              "baseline/results.json", "probed/results.json", "state.json"]
    result = {"restored_sources": state["original"], "unchanged_normal_binaries": binaries,
              "verified_archived_bindings": bindings,
              "artifacts": {name: sha((root / name).read_bytes()) for name in checks}}
    save(root / "verified.json", result)
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["prepare", "instrument", "restore", "run", "compare", "verify"])
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--worker", type=Path)
    parser.add_argument("--variant", choices=["baseline", "probed"])
    args = parser.parse_args()
    if args.action == "run":
        run(args.root.resolve(), args.worker.resolve(), args.variant)
    else:
        globals()[args.action](args.root.resolve())
