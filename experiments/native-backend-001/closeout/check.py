"""M3 closeout evidence admission and deterministic comparison (no native run)."""
import argparse
import collections
import copy
import functools
import importlib
import io
import json
import math
import pathlib
import re
import statistics
import struct
import subprocess
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
EXP = HERE.parent
ROOT = EXP.parent.parent
sys.path.insert(0, str(EXP))
from bridge import canonical, sha256
from native import file_hash
from batch_common import PLAN, fixtures, marker, object_identity


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_bytes())


def exact(actual, expected, message):
    require(canonical(actual) == canonical(expected), message)


def inventory(rows, keys, expected, message):
    actual = [tuple(row[key] for key in keys) for row in rows]
    # Canonical encoding distinguishes bool from int, unlike Python equality.
    exact(sorted(canonical(list(x)).decode() for x in actual),
          sorted(canonical(list(x)).decode() for x in expected), message)


@functools.cache
def source_expectations():
    result = {}
    scalar = read(EXP / "scalar-results.json")
    for row in scalar["smoke"]["results"]:
        name, width, route, level = row["id"].rsplit("-", 3)
        if route == "N02" and level == "O0":
            result["scalar", name, int(width)] = (5, row["observation_sha256"])
    for (name, width), row in importlib.import_module("test-layout-native-record").expectations().items():
        result["layout", name, width] = (len(row["observations"]), sha256(canonical(row["observations"])))
    return result


def references():
    batch = json.loads((EXP / "batch-results.json").read_bytes())
    refs = {"attempt1": batch["attempts"][0], "attempt2": batch["attempts"][1],
            "failed_p05": batch["attempts"][0]["failure_evidence"]}
    for name, row in batch["execution"].items():
        if name == "P04":
            refs["P04q"], refs["P04s"] = row["qualification"], row["source"]
        else:
            refs[name] = row
    return refs


def reports():
    path = HERE / "evidence.json"
    if path.exists():
        return json.loads(path.read_bytes())["reports"]
    return {name: json.loads((ROOT / ref["artifact"]).read_bytes())
            for name, ref in references().items()}


def validate_reports(data):
    try:
        exact(sorted(data), sorted(references()), "missing or extra campaign")
        for name, report in data.items():
            require(report["status"] == ("failed" if name in ("attempt1", "failed_p05") else "passed"), "campaign status: " + name)
            if name not in ("attempt1", "failed_p05"):
                require(report.get("failures", []) == [], "retained unresolved failures")
        for name, expected in (("attempt1", {"P04": "passed", "P05": "failed", "P07": "passed", "P08": "blocked_by_prerequisite", "P06": "passed"}),
                               ("attempt2", {"P05": "passed", "P08": "passed"})):
            inventory(data[name]["results"], ("id", "status"), expected.items(), "batch outcome inventory")
        require(len(data["failed_p05"]["failures"]) == 32, "lost failed P05 cells")
        q, s = data["P04q"], data["P04s"]
        cases = {c["id"]: c for c in read(EXP / "p04-plan.json")["qualification"]["cases"]}
        inventory(q["results"], ("id", "stage"), ((c["id"], stage) for c in cases.values() for stage in c["stages"]), "P04 qualification inventory")
        for row in q["results"]:
            case = cases[row["id"]]
            expected = case["expected"] if row["stage"] == "raw" or case["post_optimization"] == "same-outcome" else "record-only-no-equivalence-credit"
            exact(row["required_outcome"], expected, "P04 post-UB credit")
            if expected != "record-only-no-equivalence-credit":
                exact(row["outcome"], expected, "P04 required detection")
            require(row["outcome"] not in ("tool-failure", "outer-timeout"), "P04 tool failure")
        source = source_expectations()
        inventory(s["results"], ("id", "stage"),
                  ((f"{kind}-{name}-{width}-{route}", stage) for kind, name, width in source
                   for route in ("N01", "N02") for stage in ("raw", "O0", "O2")), "P04 source inventory")
        for row in s["results"]:
            prefix = row["kind"] + "-"
            name = row["id"][len(prefix):].rsplit("-", 2)[0]
            count, digest = source[row["kind"], name, row["width"]]
            exact([row["observations"], row["observation_sha256"]], [count, digest], "P04 complete observation binding")
            for key, code in (("baseline", 0), ("changed_oracle_word", 42)):
                exact([row[key]["verification"], row[key]["exit"], row[key]["outcome"]],
                      ["verified", code, f"returned:{code}"], "P04 observation control")
        exact([q["native_executions"], s["native_executions"], s["complete_observation_comparisons"], s["mismatch_controls"]],
              [0, 0, 2196, 180], "P04 totals/scope")
        require(sum(r["observations"] for r in s["results"]) == 2196, "P04 observation sum")
        p5 = data["P05"]
        cells = {c["id"]: c for c in fixtures()}
        expected_objects = [(name, route, target["triple"], level, repeat)
                            for name in cells for route in PLAN["p05"]["routes"]
                            for target in (PLAN["targets"] if route != "N03" else PLAN["targets"][:1])
                            for level in (0, 2) for repeat in (0, 1)]
        rows5 = [{**r, "triple": r["target"]["triple"]} for r in p5["results"]]
        inventory(rows5, ("fixture", "route", "triple", "level", "repeat"), expected_objects, "P05 object inventory")
        exact(p5["debug_loss_controls"], 52, "P05 debug-loss controls")
        by_id = {r["id"]: r for r in p5["results"]}
        require(len(by_id) == 104 and bool(p5["sdk"]), "P05 IDs/SDK")
        for row in rows5:
            target = next(t for t in PLAN["targets"] if t["triple"] == row["triple"])
            exact(row["target"], target, "P05 target identity")
            expected_id = f'p05-{row["fixture"]}-{row["route"]}-{row["triple"]}-O{row["level"]}-{row["repeat"]}'
            exact(row["id"], expected_id, "P05 row identity")
            require(type(row["object_bytes"]) is int and row["object_bytes"] > 0, "P05 size")
            other = by_id[row["id"][:-1] + str(1 - row["repeat"])]
            exact([row["object_sha256"], row["object_bytes"]], [other["object_sha256"], other["object_bytes"]], "P05 determinism")
        p6 = data["P06"]
        jobs = [(name, route, level) for name in cells for route in ("N01", "N02", "N03") for level in (0, 2)]
        inventory(p6["results"], ("fixture", "route", "level", "repetition"),
                  ((*job, repetition) for job in jobs for repetition in range(6)), "P06 full sample inventory")
        for row in p6["results"]:
            exact(row["warmup"], row["repetition"] == 0, "P06 warmup classification")
            require(type(row["compile_pipeline_ns"]) is int and row["compile_pipeline_ns"] > 0, "P06 compile time")
            exact([r["iterations"] for r in row["runtime"]], [0, 1048576], "P06 runtime controls")
            require(len(row["compile_samples"]) == {"N01": 6, "N02": 4, "N03": 4}[row["route"]], "P06 compiler stages")
            for sample in row["compile_samples"] + [r["measurement"] for r in row["runtime"]]:
                exact(sample["exit"], 0, "P06 failed sample")
                require(type(sample["peak_rss_bytes"]) is int and sample["peak_rss_bytes"] > 0, "P06 absent RSS")
                for key in ("outer_wall_seconds", "wall_seconds", "user_seconds", "system_seconds"):
                    require(type(sample[key]) in (int, float) and math.isfinite(sample[key]) and sample[key] >= 0, "P06 invalid time")
                exact(sample["wall_resolution_seconds"], 0.01, "P06 timer floor")
            cell = cells[row["fixture"]]
            cols = 3 if cell["kind"] == "scalar" else 128
            inputs = [[int(v) for v in r] + [0] * (cols - len(r)) for r in cell["request"]["inputs"]]
            seed = 31004 + row["repetition"]
            for runtime in row["runtime"]:
                iterations = runtime["iterations"]
                wire = struct.pack("<3Q", iterations, len(inputs), seed) + b"".join(struct.pack(f"<{cols}Q", *r) for r in inputs)
                # Independently sum cyclic complete observation words (not the measured driver).
                count, tail = divmod(iterations, len(cell["words"]))
                value = count * sum(map(sum, cell["words"])) + sum(sum(cell["words"][(seed + i) % len(cell["words"])]) for i in range(tail))
                exact([runtime["input_sha256"], runtime["stdout_sha256"]],
                      [sha256(wire), sha256(struct.pack("<Q", value % (1 << 64)))], "P06 independent checksum/input")
        inventory(p6["summaries"], ("fixture", "route", "level"), jobs, "P06 summary inventory")
        for summary in p6["summaries"]:
            rows = [r for r in p6["results"] if all(r[k] == summary[k] for k in ("fixture", "route", "level")) and not r["warmup"]]
            values = {"compile_pipeline_ns": [r["compile_pipeline_ns"] for r in rows],
                      "compiler_child_peak_rss_bytes": [max(s["peak_rss_bytes"] for s in r["compile_samples"]) for r in rows],
                      "startup_outer_seconds": [r["runtime"][0]["measurement"]["outer_wall_seconds"] for r in rows],
                      "workload_outer_seconds": [r["runtime"][1]["measurement"]["outer_wall_seconds"] for r in rows],
                      "contained_workload_peak_rss_bytes": [r["runtime"][1]["measurement"]["peak_rss_bytes"] for r in rows]}
            exact(summary["statistics"], {k: {"min": min(v), "median": statistics.median(v), "max": max(v)} for k, v in values.items()}, "P06 recomputed statistics")
        p7 = data["P07"]
        expected_controls = ["source_sha256", "ir_sha256", "entry", "parameter_ranges", "obligations", "obligations",
                             "missing-division-guard", "wrong-panic-site", "branch-exchange", "rare-input-miscompile", "equivalent-spelling"]
        inventory(p7["results"], ("id", "rejected", "scientific_class"),
                  ((name, True, "rigidity_cost" if name == "equivalent-spelling" else "negative_control") for name in expected_controls), "P07 control/rigidity inventory")
        inventory(p7["executions"], ("id", "level", "ordinary_boundary_passes", "witness_matches"),
                  ((name, level, 5, name != "rare") for name in ("baseline", "rare", "equivalent") for level in (0, 2)), "P07 independent held-out witness")
        inventory(p7["checker_cost"]["samples"], ("repetition", "warmup", "checks"),
                  ((r, r == 0, 100) for r in range(6)), "P07 cost samples")
        require(all(type(r["checking_ns"]) is int and r["checking_ns"] > 0 for r in p7["checker_cost"]["samples"]), "P07 checking time")
        p8 = data["P08"]
        inventory(p8["results"], ("id", "rejected_controls"), ((name, 12) for name in by_id), "P08 replay controls")
        for row in p8["results"]:
            obj = by_id[row["id"]]
            cell = cells[obj["fixture"]]
            expected = {"schema": "anvl-native-replay/1", "id": cell["id"],
                        "ssa_sha256": sha256(canonical(cell["ssa"])), "request_sha256": sha256(canonical(cell["request"])),
                        "context": {"target": obj["target"], "options": [obj["route"], obj["level"]], "sdk": p5["sdk"]},
                        "object_bytes": obj["object_bytes"], "object_sha256": obj["object_sha256"], "debug_sha256": obj["debug_sha256"],
                        "provenance_sha256": sha256(marker(cell, obj["target"]))}
            exact(row["receipt"], expected, "P08 exact P05/context binding")
        return {"objects": 104, "observation_comparisons": 2196, "replay_controls": 1248,
                "runtime_speed_winner": None, "p06_summaries": p6["summaries"]}
    except (KeyError, TypeError, IndexError, StopIteration) as error:
        raise ValueError("malformed closeout report") from error


def score(data, weights):
    require(len(weights) >= 2 and all(type(w) is int and w > 0 for w in weights.values()), "invalid weights")
    require(len({r["id"] for r in data}) == len(data), "duplicate candidate")
    for row in data:
        require(row["hard"] and set(row["hard"].values()) <= {"pass", "fail", "unknown"}, "hard constraints")
        exact(sorted(row["ratings"]), sorted(weights), "rating axes")
        for low, mid, high in row["ratings"].values():
            require(type(low) in (int, float) and type(high) in (int, float) and 0 <= low <= high <= 5, "rating interval")
            require(mid is None or (type(mid) in (int, float) and math.isfinite(mid) and low <= mid <= high), "rating judgment")
    eligible = [r for r in data if all(v == "pass" for v in r["hard"].values())]
    def totals(axes):
        result = {}
        for row in data:
            values = [sum(row["ratings"][a][i] * weights[a] for a in axes) * 20 / sum(weights[a] for a in axes)
                      if all(row["ratings"][a][i] is not None for a in axes) else None for i in range(3)]
            result[row["id"]] = dict(zip(("low", "central", "high"), values))
            if row not in eligible:
                result[row["id"]]["central"] = None
        return result
    def leaders(values):
        known = {r["id"]: values[r["id"]]["central"] for r in eligible if values[r["id"]]["central"] is not None}
        return sorted(k for k, v in known.items() if v == max(known.values())) if known else []
    values = totals(weights)
    best_lower = max((values[r["id"]]["low"] for r in eligible), default=None)
    possible = sorted(r["id"] for r in eligible if values[r["id"]]["high"] >= best_lower)
    return {"eligible": sorted(r["id"] for r in eligible), "scores": values, "leaders": leaders(values),
            "without_axis": {a: leaders(totals([k for k in weights if k != a])) for a in weights},
            "interval_possible_winners": possible, "robust_single_winner": len(possible) == 1,
            "method": "Ordinal judgments, normalized 0..100. Ineligible central scores suppressed. Intervals are plausible bounds, not confidence intervals; no automatic tie-break or approval."}


def check_path(base, name):
    require(isinstance(name, str) and name and "\\" not in name and ":" not in name, "invalid artifact path")
    path = pathlib.PurePosixPath(name)
    require(not path.is_absolute() and ".." not in path.parts, "escaped artifact path")
    result = (base / name).resolve()
    require(result.is_relative_to(base.resolve()), "escaped resolved artifact path")
    return result


def owner_boundary(task_status, decision_status, attested):
    require(task_status in ("in_progress", "complete") and decision_status in ("proposed", "accepted"), "invalid completion state")
    if task_status == "complete" or decision_status == "accepted":
        require(attested is True and decision_status == "accepted", "missing explicit owner approval")


def comparison_policy(data):
    protocol = read(EXP / "preregistration.json")
    exact(data["weights"], protocol["weights"], "changed frozen weights")
    inventory(data["candidates"], ("id",), ((c["id"],) for c in protocol["candidates"]), "eight frozen candidates")
    for row in data["candidates"]:
        for key, expected in (("hard", protocol["hard_constraints"]), ("hard_evidence", protocol["hard_constraints"]),
                              ("ratings", protocol["weights"]), ("rating_evidence", protocol["weights"])):
            exact(sorted(row[key]), sorted(expected), "missing comparison obligation: " + key)
        require(all(isinstance(v, str) and v.strip() for key in ("hard_evidence", "rating_evidence") for v in row[key].values()), "missing judgment evidence")
    return score(data["candidates"], data["weights"])


def validate_live_layout(current, freeze, producer_hash):
    exact(current, {"schema": "anvl-native-layout-source-execution/1", "status": "passed",
                    "cells": freeze["cells"], "producer_sha256": producer_hash,
                    "oracle_observations": sum(c["observations"] for c in freeze["cells"]),
                    "exact_replays": len(freeze["cells"]), "transport_faults": 40,
                    "process_rejections": 3, "native_executions": 0}, "live/frozen layout correspondence")


def before_array_snapshot(ssa):
    """Invert the single new copy in the frozen array-index fixture."""
    prior = copy.deepcopy(ssa)
    first, success, panic = prior["functions"][0]["blocks"]
    instructions = first["instructions"]
    array, snapshot, bounds = instructions
    exact(snapshot, {"operation": {"kind": "copy", "value": 4},
                     "results": [{"id": 5, "ownership": "copy", "type": {"array": {"element": "usize", "length": 3}}}],
                     "subject": bounds["subject"]}, "array snapshot before index")
    exact([array["results"][0]["id"], bounds["operation"]["arguments"]], [4, [5, 3]], "array snapshot use")
    # Renumber only the values following the copy. Both reconstructed hashes
    # must still equal the pre-snapshot capture, including all source subjects.
    instructions.pop(1)
    bounds["operation"]["arguments"][0] -= 1
    bounds["results"][0]["id"] -= 1
    first["terminator"]["outcome"] -= 1
    for edge, target in (("success", success), ("panic", panic)):
        first["terminator"][edge]["arguments"][0]["id"] -= 1
        target["parameters"][0]["id"] -= 1
        target["terminator"]["value"] -= 1
    return prior


def requalify_layout(producer):
    """Fresh source evidence, never a replacement identity for a frozen native campaign."""
    producer = pathlib.Path(producer).resolve(strict=True)
    require(producer.is_relative_to(ROOT / "target/native-backend-001"), "producer outside task build directory")
    freeze = read(EXP / "layout-fixture-freeze.json")
    records = importlib.import_module("test-layout-record")
    live_inputs = records.check_live_inputs()
    for path, digest in freeze["input_hashes"].items():
        exact(records.historical_file_hash("experiments/native-backend-001/" + path), digest, "historical layout input drift: " + path)
    require(len(freeze["cells"]) == 18, "layout qualification inventory")
    digest = file_hash(producer)
    run = subprocess.run([sys.executable, "-B", str(EXP / "test-layout.py"), str(producer)],
                         capture_output=True, check=True, timeout=180)
    require(not run.stderr, "layout producer test stderr")
    recorded = json.loads(run.stdout)
    require(len(recorded["cells"]) == 18, "live layout capture count")
    from layout import CONTRACT, request, verify_response
    corpus = []
    for case in CONTRACT["cases"]:
        for width in (32, 64):
            sent = request(case, width)
            response = subprocess.run([str(producer)], input=canonical(sent), capture_output=True, check=True, timeout=60)
            require(len(response.stdout) <= 4194304, "layout response bound")
            received = json.loads(response.stdout)
            ssa = verify_response(sent, received)
            cell = next(c for c in recorded["cells"] if (c["id"], c["width"]) == (case["id"], width))
            exact([received["fixture_sha256"], sha256(canonical(ssa)), sha256(canonical(received["observations"]))],
                  [cell["fixture_sha256"], cell["ssa_sha256"], cell["observation_sha256"]], "live layout test corpus")
            if case["id"] == "array-index":
                prior = before_array_snapshot(ssa)
                cell["ssa_sha256"] = sha256(canonical(prior))
                cell["fixture_sha256"] = sha256(canonical({"program": received["program"], "ssa": prior}))
            corpus.append((case, sent, received, ssa))
    validate_live_layout(recorded, freeze, digest)
    codegen = check_live_layout_codegen(corpus)
    exact(file_hash(producer), digest, "producer changed during requalification")
    exact(records.check_live_inputs(), live_inputs, "live layout inputs changed during requalification")
    return {"schema": "anvl-live-layout-requalification/1", "status": "passed",
            "producer_sha256": digest, "frozen_fixture_sha256": file_hash(EXP / "layout-fixture-freeze.json"),
            "live_inputs_sha256": file_hash(EXP / "layout-live-inputs.json"),
            "authority_sha256": file_hash(ROOT / "spec/spec-graph.json"),
            "source_fixture_cells": 18, "complete_observations": 306, "exact_replays": 18,
            "transport_faults": 40, "process_rejections": 3, "native_executions": 0,
            "live_codegen": codegen,
            "historical_admission_evidence": "Original producer pins and 78 rejected SSA controls remain unchanged in layout-source-results.json; this is fresh exact source correspondence, not a rerun of that historical admission suite."}


def check_live_layout_codegen(corpus):
    # Reuse every original codec/emission assertion with an explicitly requalified
    # corpus. No file-hash spoofing, frozen-file edits or native campaign admission.
    original = importlib.import_module("test-layout-emission")
    class CurrentLayoutTests(original.LayoutTests):
        @classmethod
        def setUpClass(cls):
            cls.corpus = corpus
    output = io.StringIO()
    result = unittest.TextTestRunner(stream=output).run(unittest.defaultTestLoader.loadTestsFromTestCase(CurrentLayoutTests))
    require(result.wasSuccessful(), "live layout codec/emission checks failed: " + output.getvalue())
    adapter = importlib.import_module("layout-native")
    mutations = importlib.import_module("layout-mutations")
    cells = {(case["id"], ssa["target_width"]): ssa for case, _, _, ssa in corpus}
    count = 0
    for fault in mutations.PLAN["faults"]:
        for width in fault["widths"]:
            ssa = cells[fault["case"], width]
            for route in ("N01", "N02", "N03"):
                before = canonical(ssa)
                changed = mutations.inject(ssa, route, fault["id"])
                require(canonical(ssa) == before, "live mutation changed SSA")
                require(changed != (adapter.emit.lower(ssa, route), adapter.runner_source(ssa)), "live no-op injection")
                exact(changed, mutations.inject(ssa, route, fault["id"]), "live mutation determinism")
                exact(changed[0] != adapter.emit.lower(ssa, route), fault["id"] != "padding-leak", "live mutation layer")
                count += 1
    exact(count, 54, "live mutation inventory")
    return {"codec_emission_tests": result.testsRun, "mutation_texts": count, "native_executions": 0}


def validate_owner(owner, attestations, proposal_hash, decision):
    """Check the recorded human approval; these records are not cryptographic identity proof."""
    expected = {"schema": "anvl-owner-review/1", "task_id": "M3-GATE", "decision": "approved",
                "candidate": "N02", "reviewer": "hereswilson", "reviewed_at": "2026-09-05",
                "statement": "Okay I agree with the recommendation for decision 44",
                "proposal_sha256": proposal_hash,
                "accepted_decision": "spec/decisions/0044-reversible-direct-llvm-native-baseline.md"}
    for key, value in expected.items():
        exact(owner.get(key), value, "owner review binding: " + key)
    exact(attestations, [{"class": "owner_decision", "status": "satisfied", "attestor_kind": "repository_owner",
                         "attested_by": "hereswilson", "artifact": expected["accepted_decision"]}], "owner attestation")
    exact(sha256(canonical(owner["reviewed_package"])), owner["reviewed_package_sha256"], "reviewed package identity")
    exact(owner["reviewed_package"]["bindings"]["experiments/native-backend-001/proposal.md"], proposal_hash, "reviewed proposal identity")
    require(re.search(r"^- Status: accepted$", decision, re.M) is not None, "accepted decision status")
    require(proposal_hash in decision, "accepted decision proposal binding")


def comparison_result(comparison):
    result = comparison_policy(comparison)
    partial = dict(comparison["weights"])
    partial.pop("runtime_memory_and_size")
    projected = [{**row, "ratings": {a: row["ratings"][a] for a in partial}} for row in comparison["candidates"]]
    result["partial_excluding_unknown_runtime_axis"] = score(projected, partial)
    result["input_sha256"] = file_hash(HERE / "comparison.json")
    result["evidence_sha256"] = file_hash(HERE / "evidence.json")
    return result


def package_paths():
    return ["experiments/native-backend-001/closeout/" + name for name in
            ("plan.md", "check.py", "test_check.py", "evidence.json", "comparison.json", "comparison-results.json", "research.md")] + [
        "experiments/native-backend-001/" + name for name in
        ("check.ps1", "proposal.md", "preregistration.json", "batch-results.json", "batch-development.json", "batch-review.md",
         "research.json", "research-review.md", "seam-audit.md", "scalar-results.json", "calls-results.json", "host-native-results.json", "layout-native-results.json")
    ] + ["experiments/native-backend-001/closeout/decision-0044.md",
         "experiments/native-backend-001/closeout/owner-review.json",
         "spec/decisions/0044-reversible-direct-llvm-native-baseline.md",
         "experiments/native-backend-001/check-layout-bridge.ps1",
         "experiments/native-backend-001/layout-live-inputs.json"]


def validate_package(manifest):
    exact([manifest["schema"], manifest["status"]], ["anvl-native-closeout-package/1", "evidence_package"], "package status")
    exact(sorted(manifest["bindings"]), sorted(package_paths()), "package required bindings")
    for name, digest in manifest["bindings"].items():
        exact(file_hash(check_path(ROOT, name)), digest, "stale closeout artifact: " + name)


def check_ready():
    validate_package(read(HERE / "package.json"))
    exact(read(HERE / "comparison-results.json"), comparison_result(read(HERE / "comparison.json")), "stale comparison result")
    task = read(ROOT / "tasks/M3-GATE.json")
    evidence = read(ROOT / "evidence/agent/M3-GATE.json")
    for path in task["required_outputs"]:
        require(check_path(ROOT, path).is_file(), "missing task output: " + path)
    require(set(package_paths()).issubset(task["required_outputs"]), "task missing closeout outputs")
    owner = read(HERE / "owner-review.json")
    decision = check_path(ROOT, owner["accepted_decision"]).read_text(encoding="utf-8")
    status = re.search(r"^- Status: (proposed|accepted)$", decision, re.M)
    require(status is not None, "decision status")
    validate_owner(owner, evidence["external_validations"], file_hash(EXP / "proposal.md"), decision)
    owner_boundary(task["status"], status[1], True)
    require(file_hash(EXP / "proposal.md") in decision, "decision/proposal binding")
    results = read(EXP / "results.json")
    require(results["status"] == "approved", "native result status")
    exact(results["recommendation"]["candidate"], owner["candidate"], "accepted candidate")
    exact(results["recommendation"]["status"], "accepted", "recommendation status")
    exact(results["owner_approval"]["proposal_sha256"], owner["proposal_sha256"], "result approval binding")
    frontier = next(f for f in read(ROOT / "experiments/design-coverage-001/ledger.json")["frontiers"] if f["id"] == "F-M3-NATIVE")
    require(frontier["review_state"] == "satisfied", "frontier closeout status")
    expected = ("M3-GATE is complete; next is M3-001" if task["status"] == "complete" else
                "Decision 0044 is accepted; M3-GATE validation is in progress.")
    require(expected in (ROOT / "README.md").read_text(encoding="utf-8"), "README closeout status")


def check_bindings(data, local=False):
    """Admit portable snapshots; optional strict audit of retained local bytes."""
    refs = references()
    layout_records = importlib.import_module("test-layout-record")
    layout_records.check_live_inputs()
    require(set(data) == set(refs), "report inventory")
    final_pins = data["attempt2"]["input_hashes"]
    old_pins = data["attempt1"]["input_hashes"]
    changed = {k for k in old_pins if old_pins[k] != final_pins.get(k)}
    exact(sorted(changed), ["experiments/native-backend-001/" + n for n in ("p05.py", "p08.py", "test-batch.py")], "selective rerun impact")
    for name, report in data.items():
        ref = refs[name]
        exact(sha256(canonical(report)), ref["sha256"], "captured report hash: " + name)
        for key, digest in report["input_hashes"].items():
            relative = key if key.startswith("experiments/") else "experiments/native-backend-001/" + key
            # Historical unrelated P05/P08 pins do not invalidate P04/P06/P07.
            expected = final_pins[relative] if relative in changed else digest
            if relative in changed:
                require(digest == (old_pins[relative] if name in ("attempt1", "failed_p05", "P06", "P07") else final_pins[relative]), "unexpected historical pin")
            if relative in ("experiments/native-backend-001/layout-bridge/build.rs",
                            "experiments/native-backend-001/layout-bridge/Cargo.toml",
                            "experiments/native-backend-001/layout-bridge/Cargo.lock",
                            "experiments/native-backend-001/layout-bridge/src/main.rs",
                            "experiments/native-backend-001/test-layout.py",
                            "experiments/native-backend-001/test-layout-record.py",
                            "experiments/native-backend-001/native.py",
                            "experiments/native-backend-001/host-native.py",
                            "experiments/native-backend-001/test-native.py",
                            "experiments/native-backend-001/test-p03.py",
                            "experiments/native-backend-001/test-layout-native-record.py",
                            "experiments/native-backend-001/test-host-native-record.py",
                            "experiments/native-backend-001/test-scalar-record.py",
                            "experiments/native-backend-001/test-calls-record.py"):
                # Requalified live controllers do not replace captured campaign bytes.
                exact(layout_records.historical_file_hash(relative), expected, "historical execution input drift: " + relative)
            else:
                # The approved SDK refresh must not rebind historical campaign bytes.
                captured = "experiments/native-backend-001/local-sdk-before-part33.json" if relative == "experiments/native-backend-001/local-sdk.json" else relative
                exact(file_hash(check_path(ROOT, captured)), expected, "execution input drift: " + relative)
        artifact = check_path(ROOT, ref["artifact"])
        require(artifact.is_relative_to(ROOT / "target/native-backend-001"), "report outside native scratch")
        if local:
            exact(file_hash(artifact), ref["sha256"], "retained report drift")
            if "commands_sha256" in report:
                exact(file_hash(artifact.parent / "commands.json"), report["commands_sha256"], "retained commands drift")
    if local:
        audit_local(data)


def audit_local(data):
    """Hash/read existing artifacts only: never execute a captured command."""
    refs = references()
    for name in ("p05.py", "p08.py", "test-batch.py"):
        path = ROOT / "target/native-backend-001/batch-9x61_t1y" / name
        exact(file_hash(path), data["attempt1"]["input_hashes"]["experiments/native-backend-001/" + name], "preserved pre-repair source")
    cells = {c["id"]: c for c in fixtures()}
    directory = (ROOT / refs["P05"]["artifact"]).parent
    receipts = {r["id"]: r["receipt"] for r in data["P08"]["results"]}
    for row in data["P05"]["results"]:
        for key in ("object", "debug"):
            check_path(directory, row[key])
        blob, debug = importlib.import_module("p08").read_bound_object(directory, row)
        exact(list(object_identity(blob)), [row["target"]["format"], row["target"]["machine"]], "actual object header")
        cell = cells[row["fixture"]]
        record = receipts[row["id"]]
        importlib.import_module("p08").check(cell, blob, debug, record["context"], record)
        if row["repeat"] == 0:
            folder = check_path(directory, row["object"]).parent
            require(b"DW_TAG_subprogram" not in (folder / "no-debug.txt").read_bytes(), "actual debug-loss control")
            require(marker(cell, row["target"]) in (folder / "no-debug.o").read_bytes(), "stripped object provenance")
    for name in ("P04q", "P04s"):
        directory = (ROOT / refs[name]["artifact"]).parent
        for row in data[name]["results"]:
            base = check_path(directory, row["id"])
            checks = [(base / (row["stage"] + ".ll"), row)] if name == "P04q" else [
                (base / (row["stage"] + "-" + label + ".ll"), row[label]) for label in ("baseline", "changed_oracle_word")]
            for path, result in checks:
                exact(file_hash(path), result["ir_sha256"], "actual interpreted IR")
                if result["verification"] == "verified":
                    out, err = path.with_suffix(".stdout").read_bytes(), path.with_suffix(".stderr").read_bytes()
                    exact([sha256(out), sha256(err)], [result["stdout_sha256"], result["stderr_sha256"]], "actual interpreter output")
                    exact(importlib.import_module("p04").classify("interpret", result["exit"], out, err), result["outcome"], "interpreter classification replay")
    directory = (ROOT / refs["P06"]["artifact"]).parent
    for row in data["P06"]["results"]:
        exact(file_hash(check_path(directory, row["id"] + "/probe")), row["executable_sha256"], "actual benchmark executable")
        for sample in row["compile_samples"] + [r["measurement"] for r in row["runtime"]]:
            parsed = importlib.import_module("p06").parse_time(check_path(directory, sample["sample"]).read_text())
            exact(parsed, {k: sample[k] for k in parsed}, "actual GNU time sample")
    directory = (ROOT / refs["P07"]["artifact"]).parent / "p07"
    witness = read(directory / "witness.json")
    from bridge import verify_response
    verify_response(witness["request"], witness["response"])
    expected = witness["response"]["observations"][0]["ssa"]
    for row in data["P07"]["executions"]:
        stem = f'{row["id"]}-O{row["level"]}'
        exact(file_hash(directory / (stem + ".exe")), row["executable_sha256"], "actual checker probe executable")
        actual = read(directory / (stem + ".actual.json"))
        exact(actual[:-1], cells["guarded-divide"]["expected"], "actual P07 ordinary observations")
        exact(canonical(actual[-1]) == canonical(expected), row["witness_matches"], "actual P07 witness")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--capture", action="store_true", help="capture exact reports after strict local validation")
    parser.add_argument("--local-artifacts", action="store_true", help="require retained local artifacts; no execution")
    parser.add_argument("--write-comparison", action="store_true", help="recompute the deterministic comparison output")
    parser.add_argument("--seal", action="store_true", help="bind the current evidence package; does not grant approval")
    parser.add_argument("--layout-producer", help="requalify a current local source producer against unchanged frozen SSA/observations")
    args = parser.parse_args()
    if args.layout_producer:
        validate_package(read(HERE / "package.json"))
        check_bindings(reports())
        print(json.dumps(requalify_layout(args.layout_producer)), flush=True)
        return
    data = reports() if not args.capture else {k: read(ROOT / v["artifact"]) for k, v in references().items()}
    summary = validate_reports(data)
    check_bindings(data, args.local_artifacts or args.capture)
    if args.capture:
        (HERE / "evidence.json").write_bytes(canonical({"schema": "anvl-native-closeout-evidence/1", "reports": data}))
    if args.write_comparison:
        result = comparison_result(read(HERE / "comparison.json"))
        (HERE / "comparison-results.json").write_bytes(canonical(result))
    if args.seal:
        manifest = {"schema": "anvl-native-closeout-package/1", "status": "evidence_package",
                    "bindings": {path: file_hash(check_path(ROOT, path)) for path in package_paths()}}
        (HERE / "package.json").write_bytes(canonical(manifest))
    if not (args.capture or args.write_comparison):
        check_ready()
    print(json.dumps({"status": "passed", "mode": "local_artifact_audit" if args.local_artifacts or args.capture else "recorded_evidence_only",
                      "native_executions": 0, "objects": summary["objects"], "runtime_speed_winner": None}))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertion-disabled closeout is unsupported")
    main()
