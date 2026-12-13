"""Fail-first closeout controls, independent of the immutable report hashes."""
import copy
import json
import pathlib
import unittest
from unittest import mock

import check


class CloseoutTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.good = check.reports()

    def test_complete_campaign_inventory(self):
        result = check.validate_reports(self.good)
        self.assertEqual(result["objects"], 104)
        self.assertEqual(result["observation_comparisons"], 2196)
        self.assertEqual(result["replay_controls"], 1248)
        self.assertEqual(result["runtime_speed_winner"], None)

    def test_report_mutations_fail_without_relying_on_digest_mismatch(self):
        mutations = [
            lambda d: d.pop("attempt1"),
            lambda d: d["attempt1"].update(status="passed"),
            lambda d: d["failed_p05"]["failures"].pop(),
            lambda d: d["P04q"]["results"].pop(),
            lambda d: d["P04q"]["results"][0].update(outcome="immediate-ub"),
            lambda d: d["P04s"]["results"].pop(),
            lambda d: d["P04s"]["results"][0]["changed_oracle_word"].update(outcome="resource-limit"),
            lambda d: d["P04s"].update(complete_observation_comparisons=True),
            lambda d: d["P05"]["results"].pop(),
            lambda d: d["P05"]["results"].__setitem__(-1, d["P05"]["results"][0]),
            lambda d: d["P05"]["results"][0].update(level=True),
            lambda d: d["P05"].update(debug_loss_controls=51),
            lambda d: d["P05"]["results"][1].update(object_sha256="0" * 64),
            lambda d: d["P06"]["results"].pop(),
            lambda d: d["P06"]["results"][0].update(warmup=False),
            lambda d: d["P06"]["results"][0]["compile_samples"][0].update(peak_rss_bytes=0),
            lambda d: d["P06"]["results"][0]["runtime"][1].update(stdout_sha256="0" * 64),
            lambda d: d["P06"]["summaries"][0]["statistics"]["compile_pipeline_ns"].update(median=0),
            lambda d: d["P07"]["results"][-1].update(scientific_class="negative_control"),
            lambda d: d["P07"]["executions"][2].update(witness_matches=True),
            lambda d: d["P07"]["checker_cost"]["samples"].pop(),
            lambda d: d["P08"]["results"][0].update(rejected_controls=11),
            lambda d: d["P08"]["results"][0]["receipt"]["context"].update(sdk={}),
            lambda d: d["P08"]["results"][0]["receipt"].update(object_bytes=True),
        ]
        for i, mutate in enumerate(mutations):
            with self.subTest(control=i):
                bad = copy.deepcopy(self.good)
                mutate(bad)
                with self.assertRaises(ValueError):
                    check.validate_reports(bad)

    def test_contained_paths(self):
        base = pathlib.Path(__file__).resolve().parent
        self.assertEqual(check.check_path(base, "test_check.py"), base / "test_check.py")
        for name in ("", "../check.py", "/etc/passwd", "C:/Windows/system.ini", "a/../../x", "a\\..\\..\\x"):
            with self.subTest(name=name), self.assertRaises(ValueError):
                check.check_path(base, name)

    def test_unknown_and_failed_requirements_cannot_win(self):
        weights = {"a": 60, "b": 40}
        rows = [
            {"id": "pass", "hard": {"h": "pass"}, "ratings": {"a": [2, 3, 4], "b": [2, 3, 4]}},
            {"id": "unknown", "hard": {"h": "unknown"}, "ratings": {"a": [5, 5, 5], "b": [5, 5, 5]}},
            {"id": "fail", "hard": {"h": "fail"}, "ratings": {"a": [5, 5, 5], "b": [5, 5, 5]}},
        ]
        result = check.score(rows, weights)
        self.assertEqual(result["eligible"], ["pass"])
        self.assertEqual(result["leaders"], ["pass"])
        self.assertIsNone(result["scores"]["unknown"]["central"])
        self.assertEqual(result["scores"]["pass"]["central"], 60)

    def test_sensitivity_preserves_ties_intervals_and_unknown_ratings(self):
        rows = [{"id": "a", "hard": {"h": "pass"}, "ratings": {"x": [1, 5, 5], "y": [0, 0, 4]}},
                {"id": "b", "hard": {"h": "pass"}, "ratings": {"x": [0, 0, 4], "y": [1, 5, 5]}}]
        result = check.score(rows, {"x": 50, "y": 50})
        self.assertEqual(result["leaders"], ["a", "b"])
        self.assertEqual(result["without_axis"]["x"], ["b"])
        self.assertEqual(result["without_axis"]["y"], ["a"])
        self.assertFalse(result["robust_single_winner"])
        rows[1]["ratings"]["x"] = [0, None, 5]
        self.assertIsNone(check.score(rows, {"x": 50, "y": 50})["scores"]["b"]["central"])
        for bad in ([0, True, 5], [4, 3, 5], [0, float("nan"), 5]):
            rows[1]["ratings"]["x"] = bad
            with self.assertRaises(ValueError):
                check.score(rows, {"x": 50, "y": 50})

    def test_owner_approval_is_not_inferred(self):
        check.owner_boundary("in_progress", "proposed", False)
        check.owner_boundary("complete", "accepted", True)
        for args in (("complete", "proposed", False), ("complete", "accepted", False),
                     ("in_progress", "accepted", False)):
            with self.subTest(args=args), self.assertRaises(ValueError):
                check.owner_boundary(*args)

    def test_accepted_review_binds_exact_owner_proposal_and_decision(self):
        proposal = "1" * 64
        decision = "- Status: accepted\n" + proposal
        reviewed = {"bindings": {"experiments/native-backend-001/proposal.md": proposal}}
        owner = {"schema": "anvl-owner-review/1", "task_id": "M3-GATE",
                 "decision": "approved", "candidate": "N02", "reviewer": "hereswilson",
                 "reviewed_at": "2026-09-05", "statement": "Okay I agree with the recommendation for decision 44",
                 "proposal_sha256": proposal, "accepted_decision": "spec/decisions/0044-reversible-direct-llvm-native-baseline.md",
                 "reviewed_package": reviewed, "reviewed_package_sha256": check.sha256(check.canonical(reviewed))}
        attestation = {"class": "owner_decision", "status": "satisfied", "attestor_kind": "repository_owner",
                       "attested_by": "hereswilson", "artifact": owner["accepted_decision"]}
        check.validate_owner(owner, [attestation], proposal, decision)
        for key, value in (("schema", "other"), ("task_id", "M2-006"), ("decision", "pending"),
                           ("candidate", "N01"), ("reviewer", "agent"), ("proposal_sha256", "0" * 64),
                           ("accepted_decision", "spec/decisions/0043-native-second-isa-portability.md"),
                           ("statement", "Okay I agree with the recommendation for decision 43"),
                           ("reviewed_at", ""), ("reviewed_package_sha256", "0" * 64)):
            with self.subTest(key=key), self.assertRaises(ValueError):
                check.validate_owner({**owner, key: value}, [attestation], proposal, decision)
        bad_package = copy.deepcopy(owner)
        bad_package["reviewed_package"]["bindings"]["experiments/native-backend-001/proposal.md"] = "0" * 64
        bad_package["reviewed_package_sha256"] = check.sha256(check.canonical(bad_package["reviewed_package"]))
        with self.assertRaises(ValueError):
            check.validate_owner(bad_package, [attestation], proposal, decision)
        for validations in ([], [attestation, attestation], [{**attestation, "attested_by": "agent"}],
                            [{**attestation, "artifact": "missing.md"}]):
            with self.subTest(validations=validations), self.assertRaises(ValueError):
                check.validate_owner(owner, validations, proposal, decision)
        for text in (decision.replace("accepted", "proposed"), "- Status: accepted\n" + "0" * 64):
            with self.assertRaises(ValueError):
                check.validate_owner(owner, [attestation], proposal, text)

    def test_snapshot_hash_current_input_and_missing_local_fail_closed(self):
        check.check_bindings(self.good)
        bad = copy.deepcopy(self.good)
        bad["P05"]["input_hashes"].pop("experiments/native-backend-001/p05.py")
        with self.assertRaises(ValueError):
            check.check_bindings(bad)
        with mock.patch.object(check, "file_hash", return_value="0" * 64):
            with self.assertRaises(ValueError):
                check.check_bindings(self.good)
        original = check.file_hash
        def missing(path):
            if "target/native-backend-001" in pathlib.Path(path).as_posix():
                raise FileNotFoundError("deliberately missing retained artifact")
            return original(path)
        with mock.patch.object(check, "file_hash", side_effect=missing):
            with self.assertRaises(FileNotFoundError):
                check.check_bindings(self.good, local=True)

    def test_historical_sdk_checks_actual_archived_bytes_not_the_live_sdk(self):
        prefix = "experiments/native-backend-001/"
        digest = "b0fba6def40e84c8228cade4f7def502fa0709ec015ae0152f3002552e5504e6"
        old = {prefix + name: "1" * 64 for name in ("p05.py", "p08.py", "test-batch.py")}
        old[prefix + "local-sdk.json"] = digest
        old.update({prefix + name: expected for name, expected in (
            ("native.py", "6d2623aee826529dca671d6049c0b561900edb95003dc409992037ecee2921ab"),
            ("host-native.py", "c516dd0954a907ba89653fc02dc7d3000476ed90f3854ea171a1b12bb5781471"),
            ("test-native.py", "e5696568341a5fcf1f581cb0b370c13d8a92fda88bf4014ddd1afb2c60ca48a4"),
            ("test-p03.py", "a864032578fb14bc2923dd23a2804aea66226f881f5bbcd82f3555c839ba43bb"),
            ("test-layout-native-record.py", "a04e31d315c2476301babfa3e17e822e0c13facf0cd4d855bf7ff03061645574"),
            ("test-host-native-record.py", "91c6d3b5d8d51667bb2500926e116e31fea38f61d4ee48ac976ecb9287d5088f"),
            ("test-scalar-record.py", "a09ff65845e1048cb9ed20a2f7a6269f21bb289ff49ff4e919748a98ec6976b6"),
            ("test-calls-record.py", "49d148c1b729b5a49c48a6f8006f4a0a364a9f9be6e96db09aaf76bb711a4f37"),
        )})
        final = {path: "2" * 64 if pathlib.Path(path).name in ("p05.py", "p08.py", "test-batch.py") else value for path, value in old.items()}
        reports = {"attempt1": {"input_hashes": old}, "attempt2": {"input_hashes": final}}
        refs = {name: {"sha256": check.sha256(check.canonical(report)),
                       "artifact": "target/native-backend-001/sdk-binding-" + name + ".json"}
                for name, report in reports.items()}
        records = check.importlib.import_module("test-layout-record")
        original = check.file_hash
        archive = check.EXP / "local-sdk-before-part33.json"
        self.assertEqual(original(archive), digest)
        self.assertNotEqual(original(check.EXP / "local-sdk.json"), digest)
        for name in ("native.py", "host-native.py", "test-native.py", "test-p03.py", "test-layout-native-record.py", "test-host-native-record.py", "test-scalar-record.py", "test-calls-record.py"):
            self.assertEqual(records.historical_file_hash(prefix + name), old[prefix + name])
            self.assertNotEqual(original(check.EXP / name), old[prefix + name])
        def actual_sdk(path):
            path = pathlib.Path(path)
            if path.name in ("p05.py", "p08.py", "test-batch.py"):
                return "2" * 64
            return original(path)
        with mock.patch.object(records, "check_live_inputs"), mock.patch.object(check, "references", return_value=refs):
            with mock.patch.object(check, "file_hash", side_effect=actual_sdk):
                check.check_bindings(reports)
            with mock.patch.object(records, "historical_file_hash", return_value="0" * 64):
                with self.assertRaises(ValueError):
                    check.check_bindings(reports)
            for error in (None, FileNotFoundError("archived SDK unavailable")):
                def bad_archive(path):
                    if pathlib.Path(path) == archive:
                        if error is not None: raise error
                        return "0" * 64
                    return actual_sdk(path)
                with self.subTest(error=error), mock.patch.object(check, "file_hash", side_effect=bad_archive):
                    with self.assertRaises((ValueError, FileNotFoundError)):
                        check.check_bindings(reports)

    def test_completion_artifact_and_comparison_policy(self):
        protocol = check.read(check.EXP / "preregistration.json")
        candidates = [{"id": c["id"], "hard": {h: "unknown" for h in protocol["hard_constraints"]},
                       "hard_evidence": {h: "research.md" for h in protocol["hard_constraints"]},
                       "ratings": {a: [0, None, 5] for a in protocol["weights"]},
                       "rating_evidence": {a: "research.md" for a in protocol["weights"]}} for c in protocol["candidates"]]
        good = {"weights": protocol["weights"], "candidates": candidates}
        check.comparison_policy(good)
        for mutate in (lambda d: d["weights"].update(semantic_assurance=26),
                       lambda d: d["candidates"].pop(),
                       lambda d: d["candidates"][0]["hard"].pop("owner-promotion"),
                       lambda d: d["candidates"][0]["rating_evidence"].update(semantic_assurance="")):
            bad = copy.deepcopy(good)
            mutate(bad)
            with self.assertRaises(ValueError):
                check.comparison_policy(bad)

    def test_real_comparison_keeps_unknown_axis_separate(self):
        result = check.comparison_result(check.read(check.HERE / "comparison.json"))
        self.assertEqual(result["leaders"], [])
        self.assertTrue(all(result["scores"][n]["central"] is None for n in result["eligible"]))
        self.assertEqual(result["partial_excluding_unknown_runtime_axis"]["leaders"], ["N02"])

    def test_package_exact_required_files_and_stale_digest(self):
        good = {"schema": "anvl-native-closeout-package/1", "status": "evidence_package",
                "bindings": {path: "1" * 64 for path in check.package_paths()}}
        with mock.patch.object(check, "file_hash", return_value="1" * 64):
            check.validate_package(good)
            for mutate in (lambda d: d["bindings"].pop(check.package_paths()[0]),
                           lambda d: d["bindings"].update({check.package_paths()[0]: "0" * 64}),
                           lambda d: d["bindings"].update({"../escaped": "1" * 64}),
                           lambda d: d.update(status="approved")):
                bad = copy.deepcopy(good)
                mutate(bad)
                with self.assertRaises(ValueError):
                    check.validate_package(bad)

    def test_current_utf8_status_documents_and_owner_boundary(self):
        # Package digests are tested separately; allow this test to run before resealing.
        with mock.patch.object(check, "validate_package"):
            check.check_ready()

    def test_live_layout_requalification_does_not_rebind_frozen_evidence(self):
        freeze = {"cells": [{"id": "cell", "width": 32, "fixture_sha256": "f", "ssa_sha256": "s",
                             "observation_sha256": "o", "observations": 2}]}
        current = {"schema": "anvl-native-layout-source-execution/1", "status": "passed",
                   "cells": copy.deepcopy(freeze["cells"]), "producer_sha256": "1" * 64,
                   "oracle_observations": 2, "exact_replays": 1, "transport_faults": 40,
                   "process_rejections": 3, "native_executions": 0}
        check.validate_live_layout(current, freeze, "1" * 64)
        for mutate in (lambda d: d["cells"].pop(), lambda d: d["cells"][0].update(ssa_sha256="changed"),
                       lambda d: d["cells"][0].update(observation_sha256="changed"),
                       lambda d: d.update(producer_sha256="0" * 64), lambda d: d.update(status="failed"),
                       lambda d: d.update(native_executions=1), lambda d: d.update(oracle_observations=True),
                       lambda d: d.update(exact_replays=0), lambda d: d.update(transport_faults=0)):
            bad = copy.deepcopy(current)
            mutate(bad)
            with self.assertRaises(ValueError):
                check.validate_live_layout(bad, freeze, "1" * 64)

    def test_live_layout_codegen_checks_reject_an_empty_corpus(self):
        with self.assertRaises(ValueError):
            check.check_live_layout_codegen([])

    def test_only_the_fixed_array_snapshot_can_be_removed_for_historical_comparison(self):
        copy_op = {"operation": {"kind": "copy", "value": 4}, "subject": "index",
                   "results": [{"id": 5, "ownership": "copy", "type": {"array": {"element": "usize", "length": 3}}}]}
        bounds = {"operation": {"arguments": [5, 3]}, "subject": "index", "results": [{"id": 6}]}
        first = {"instructions": [{"results": [{"id": 4}]}, copy_op, bounds],
                 "terminator": {"outcome": 6, "success": {"arguments": [{"id": 6}]},
                                "panic": {"arguments": [{"id": 6}]}}}
        exits = [{"parameters": [{"id": n}], "terminator": {"value": n}} for n in (7, 8)]
        ssa = {"functions": [{"blocks": [first, *exits]}]}
        prior, success, panic = check.before_array_snapshot(ssa)["functions"][0]["blocks"]
        self.assertEqual(prior["instructions"][1]["operation"]["arguments"], [4, 3])
        self.assertEqual(prior["terminator"]["outcome"], 5)
        self.assertEqual([success["terminator"]["value"], panic["terminator"]["value"]], [6, 7])
        self.assertEqual(len(first["instructions"]), 3)
        for mutate, reason in (
            (lambda ops: ops[1]["operation"].update(value=3), "array snapshot before index"),
            (lambda ops: ops[1].update(subject="array"), "array snapshot before index"),
            (lambda ops: ops[2]["operation"].update(arguments=[4, 3]), "array snapshot use"),
        ):
            bad = copy.deepcopy(ssa)
            mutate(bad["functions"][0]["blocks"][0]["instructions"])
            with self.assertRaisesRegex(ValueError, reason):
                check.before_array_snapshot(bad)

    def test_layout_receipt_uses_archived_sdk_and_controller(self):
        records = check.importlib.import_module("test-layout-native-record")
        record = check.read(check.EXP / "layout-native-results.json")
        records.check(record)
        for path in ("local-sdk.json", "native.py"):
            changed = copy.deepcopy(record)
            changed["input_hashes"][path] = check.file_hash(check.EXP / path)
            self.assertNotEqual(changed["input_hashes"][path], record["input_hashes"][path])
            with self.subTest(input=path), self.assertRaisesRegex(ValueError, "changed layout native input: " + path):
                records.check(changed)

    def test_scalar_and_call_receipts_use_archived_sdk_and_controllers(self):
        for module, filename, paths in (
            ("test-scalar-record", "scalar-results.json", ("local-sdk.json", "native.py", "test-native.py")),
            ("test-calls-record", "calls-results.json", ("local-sdk.json", "native.py")),
        ):
            records = check.importlib.import_module(module)
            record = check.read(check.EXP / filename)
            with self.subTest(receipt=filename):
                records.check(record)
                for path in paths:
                    changed = copy.deepcopy(record)
                    changed["input_hashes"][path] = check.file_hash(check.EXP / path)
                    self.assertNotEqual(changed["input_hashes"][path], record["input_hashes"][path])
                    with self.subTest(input=path), self.assertRaises(ValueError) as failure:
                        records.check(changed)
                    self.assertEqual(str(failure.exception), "changed input: " + path)

    def test_host_current_input_controls_report_the_actual_count(self):
        current = check.importlib.import_module("test-host-current")
        live = check.read(check.EXP / "host-live-inputs.json")
        current.check_inputs(live)
        self.assertEqual(current.controls(live), 8)

    def test_host_receipt_uses_archived_sdk_and_controllers(self):
        records = check.importlib.import_module("test-host-native-record")
        record = check.read(check.EXP / "host-native-results.json")
        records.check(record)
        for path in ("local-sdk.json", "native.py", "host-native.py"):
            changed = copy.deepcopy(record)
            changed["input_hashes"][path] = check.file_hash(check.EXP / path)
            self.assertNotEqual(changed["input_hashes"][path], record["input_hashes"][path])
            with self.subTest(input=path), self.assertRaisesRegex(ValueError, "changed host native input: " + path):
                records.check(changed)

    def test_layout_live_inputs_are_complete_current_and_not_historical_claims(self):
        records = check.importlib.import_module("test-layout-record")
        good = check.read(check.EXP / "layout-live-inputs.json")
        records.check_live_inputs(good)
        for mutate in (
            lambda d: d.update(historical_revision="HEAD"),
            lambda d: d.update(frozen_contract_sha256="0" * 64),
            lambda d: d["origin"].pop("crates/anvl-ssa/src/lib.rs"),
            lambda d: d["origin"].update({"crates/anvl-ssa/src/lib.rs": "0" * 64}),
            lambda d: d["origin"].update({"../escape": "0" * 64}),
            lambda d: d["producer_inputs"].pop("layout-bridge/build.rs"),
            lambda d: d["producer_inputs"].update({"layout-bridge/build.rs": "0" * 64}),
            lambda d: d.update(status="campaign_repeated"),
        ):
            bad = copy.deepcopy(good)
            mutate(bad)
            with self.subTest(record=bad), self.assertRaises(ValueError):
                records.check_live_inputs(bad)
        frozen = check.read(check.EXP / "p03-layout-contract.json")["origin"]
        original = frozen["crates/anvl-ssa/src/lib.rs"]
        self.assertEqual(records.historical_file_hash("crates/anvl-ssa/src/lib.rs"), original)
        self.assertNotEqual(good["origin"]["crates/anvl-ssa/src/lib.rs"], original)
        corpus = "experiments/independent-semantics-001/production-corpus.json"
        self.assertEqual(records.historical_file_hash(corpus), frozen[corpus])
        # Git stores LF. Only the captured checkout had CRLF.
        live = (check.ROOT / corpus).read_bytes()
        self.assertNotIn(b"\r", live)
        self.assertEqual(check.sha256(live.replace(b"\n", b"\r\n")), frozen[corpus])
        bad = copy.deepcopy(good)
        bad["origin"][corpus] = frozen[corpus]
        with self.assertRaisesRegex(ValueError, "changed live layout input: " + corpus):
            records.check_live_inputs(bad)
        with self.assertRaises(ValueError):
            records.historical_file_hash("../not-a-repository-path")


if __name__ == "__main__":
    unittest.main(verbosity=2)
