"""Contract examples and fault controls; no network or compiler execution."""
import copy
import unittest
from unittest.mock import patch
from pathlib import Path

import language_matrix as matrix


IDS = [f"F{i:02}" for i in range(1, 35)]


def documents():
    inventory = "\n".join(
        f"| {fid} | Capability {fid}; comparator | B for bounded {fid}; U for wider API. | Test {fid}. |"
        for fid in IDS
    )
    audit = "\n".join(
        f"| {fid} | Wider {fid} remains open. | B2 | Library candidate; no selection. |"
        for fid in IDS
    )
    return inventory, audit


def record():
    return {
        "id": "demo", "name": "Demo", "version_scope": "Manual version 1, selected sections",
        "reviewed_on": "2026-10-03", "review_status": "partial_review", "executed": False,
        "sources": [{"id": "S1", "title": "Manual", "url": "https://example.org/manual",
                     "inspected": "Arrays and lifetime", "limits": "No runtime execution"}],
        "features": {fid: {"support": "unknown", "note": "Not established in inspected material.",
                           "sources": []} for fid in IDS},
        "review": {key: "Scoped example with remaining evidence [S1]." for key in
                   ("design", "implementation", "strengths", "tradeoffs", "boundary",
                    "alternatives", "anvl_action", "experiment", "ai_native", "open_questions")},
    }


def detail_fixture():
    taxonomy = {f"{fid}.example": {"name": f"Example {fid}", "question": f"What precisely is {fid}?"}
                for fid in IDS}
    taxonomy["F04.linked_list"] = {"name": "Linked list", "question": "Is the representation actually linked?"}
    rec = record()
    rec["features"]["F04"] = {"support": "library", "note": "Sequences", "sources": ["S1"]}
    detail = {"id": "demo", "reviewed_on": "2026-10-03", "version_scope": "Selected manual sections",
              "coverage_note": "No execution; unclassified entries are unknown.", "sources": [],
              "claims": [{"ids": ["F04.example"], "support": "standard_library",
                          "note": "Resizable contiguous vector, not a linked list.", "sources": ["S1"]}]}
    anvl = {"sources": [], "claims": []}
    features = matrix.parse_features(*documents())
    intents = {fid: {"direction": "Compare library first", "selection": "candidate"} for fid in IDS}
    return taxonomy, [{"id": "demo", "name": "Demo"}], {"demo": rec}, {"demo": detail}, features, intents, anvl


class MatrixTests(unittest.TestCase):
    def test_research_summary_separates_missing_explicit_unknown_and_anvl_evidence(self):
        args = detail_fixture()
        args[3]["demo"]["claims"].append({"ids": ["F04.linked_list"], "support": "unknown",
                                         "note": "Insufficient representation evidence.", "sources": []})
        args[6]["claims"] = [{"ids": ["F01.example"], "intent": "retain", "current": "specified"}]
        report = matrix.research_summary(args[0], args[1], args[3], args[6])
        self.assertEqual(report["comparators"], {
            "subjects": 1, "questions": 35, "cells": 35, "classified": 1,
            "explicit_unknown": 1, "unreviewed": 33, "total_unknown": 34})
        self.assertEqual(report["languages"]["demo"]["explicit_unknown"], 1)
        self.assertEqual(report["families"]["F04"]["unreviewed"], 0)
        self.assertEqual(report["anvl"]["explicit_dispositions"], 1)
        self.assertEqual(report["anvl"]["without_individual_disposition"], 34)
        self.assertEqual(report["anvl"]["current"], {"specified": 1})
        self.assertNotIn("percent_complete", report)

    def test_summary_counts_each_language_and_grouped_question_separately(self):
        args = detail_fixture()
        args[1].append({"id": "other", "name": "Other"})
        args[3]["other"] = {"claims": [
            {"ids": ["F01.example", "F02.example"], "support": "absent"},
            {"ids": ["F04.example"], "support": "unknown"}]}
        args[6]["claims"] = [
            {"ids": ["F01.example", "F02.example"], "intent": "retain", "current": "specified"},
            {"ids": ["F04.example"], "intent": "candidate", "current": "unassessed"}]
        report = matrix.research_summary(args[0], args[1], args[3], args[6])
        self.assertEqual(report["comparators"], {
            "subjects": 2, "questions": 35, "cells": 70, "classified": 3,
            "explicit_unknown": 1, "unreviewed": 66, "total_unknown": 67})
        self.assertEqual(report["languages"]["other"], {
            "classified": 2, "explicit_unknown": 1, "unreviewed": 32, "total_unknown": 33})
        self.assertEqual(report["families"]["F04"], {
            "classified": 1, "explicit_unknown": 1, "unreviewed": 2, "total_unknown": 3})
        self.assertEqual(report["anvl"]["current"], {"specified": 2, "unassessed": 1})
        self.assertEqual(report["anvl"]["intent"], {"retain": 2, "candidate": 1})
        self.assertEqual(report["anvl"]["without_individual_disposition"], 32)

    def test_join_preserves_bounded_status_and_real_gap(self):
        joined = matrix.parse_features(*documents())
        self.assertEqual(joined["F04"]["status"], "B for bounded F04; U for wider API.")
        self.assertEqual(joined["F04"]["gap"], "Wider F04 remains open.")
        self.assertEqual(joined["F04"]["route"], "B2")
        self.assertEqual(joined["F04"]["probe"], "Test F04.")

    def test_missing_duplicate_and_malformed_owner_rows_rejected(self):
        inventory, audit = documents()
        faults = [inventory.replace(inventory.splitlines()[3] + "\n", ""),
                  inventory + "\n" + inventory.splitlines()[3],
                  inventory.replace("| Test F04. |", "| extra | Test F04. |")]
        for faulty in faults:
            with self.subTest(fault=faulty[-80:]), self.assertRaises(ValueError):
                matrix.parse_features(faulty, audit)

    def test_unknown_is_valid_but_not_positive_or_absent_without_evidence(self):
        valid = record()
        matrix.validate_record(valid, "demo")
        for state in ("language", "absent", "library", "partial", "tooling", "not_applicable"):
            bad = copy.deepcopy(valid)
            bad["features"]["F04"]["support"] = state
            with self.subTest(state=state), self.assertRaisesRegex(ValueError, "source"):
                matrix.validate_record(bad, "demo")

    def test_bad_sources_dates_identity_and_missing_feature_rejected(self):
        faults = []
        bad = record(); bad["features"]["F04"]["sources"] = ["S9"]; faults.append(bad)
        bad = record(); del bad["features"]["F04"]; faults.append(bad)
        bad = record(); bad["reviewed_on"] = "2026-02-30"; faults.append(bad)
        bad = record(); bad["id"] = "../outside"; faults.append(bad)
        bad = record(); bad["sources"][0]["url"] = "file:///secret"; faults.append(bad)
        bad = record(); bad["sources"].append(copy.deepcopy(bad["sources"][0])); faults.append(bad)
        bad = record(); bad["executed"] = "false"; faults.append(bad)
        bad = record(); bad["review_status"] = "complete"; faults.append(bad)
        bad = record(); bad["review"]["design"] = "Unsupported combined citation [S1,S99]."; faults.append(bad)
        for bad in faults:
            with self.subTest(record=bad["id"]), self.assertRaises(ValueError):
                matrix.validate_record(bad, "demo")

    def test_views_keep_unknown_pending_and_anvl_unselected_separate(self):
        features = matrix.parse_features(*documents())
        intents = {fid: {"direction": "Compare library first", "selection": "candidate"} for fid in IDS}
        rec = record()
        rec["features"]["F04"] = {"support": "partial", "note": "Fixed arrays only | no maps",
                                     "sources": ["S1"]}
        roster = [{"id": "demo", "name": "Demo"}, {"id": "pending", "name": "Pending"}]
        outputs = matrix.build_outputs(roster, {"demo": rec}, features, intents)
        main = outputs["MATRIX.md"]
        self.assertIn("0/2 documented reviews", main)
        self.assertIn("1 partial", main)
        self.assertIn("1 pending", main)
        self.assertIn("| [Demo](profiles/demo.md) | partial_review | 33 | 2026-10-03 | none |", main)
        self.assertIn("ANVL", main)
        self.assertIn("[B/U](#anvl-f04)", main)
        self.assertIn("candidate: Compare library first", main)
        self.assertIn("B for bounded F04; U for wider API.", main)
        self.assertIn("Wider F04 remains open.", main)
        self.assertIn("Evidence codes and delivery routes", main)
        self.assertIn("U = unassessed", main)
        self.assertIn("L = specified/layered", main)
        self.assertNotIn("U = unsupported", main)
        profile = outputs["profiles/demo.md"]
        self.assertIn("Fixed arrays only \\| no maps", profile)
        self.assertIn("https://example.org/manual", profile)
        self.assertIn("Not established", profile)
        self.assertIn("pending", outputs["profiles/pending.md"])
        comparison = outputs["features/f04.md"]
        self.assertIn("Fixed arrays only \\| no maps", comparison)
        self.assertIn("../profiles/demo.md#source-s1", comparison)
        self.assertIn("Wider F04 remains open.", comparison)
        self.assertIn("../../feature-design-evidence-audit-2026.md#capability-by-capability-disposition", comparison)
        self.assertIn("../../language-feature-inventory-2026.md", comparison)
        self.assertIn("Review pending", comparison)
        self.assertNotIn("demonstrated AI advantage", main)
        self.assertEqual(outputs, matrix.build_outputs(roster, {"demo": rec}, features, intents))

    def test_changed_owner_propagates_and_hidden_duplicate_roster_is_rejected(self):
        inventory, audit = documents()
        features = matrix.parse_features(inventory, audit)
        intents = {fid: {"direction": "Compare", "selection": "candidate"} for fid in IDS}
        roster = [{"id": "demo", "name": "Demo"}]
        old = matrix.build_outputs(roster, {}, features, intents)
        fresh = matrix.parse_features(inventory.replace("B for bounded F04", "U for F04"), audit)
        new = matrix.build_outputs(roster, {}, fresh, intents)
        self.assertNotEqual(old["MATRIX.md"], new["MATRIX.md"])
        self.assertIn("U for F04; U for wider API.", new["MATRIX.md"])
        with self.assertRaises(ValueError):
            matrix.build_outputs(roster + roster, {}, features, intents)
        with self.assertRaises(ValueError):
            matrix.build_outputs(roster, {"orphan": record()}, features, intents)

    def test_profile_fingerprint_uses_the_bytes_that_were_parsed(self):
        markers = []
        with patch.object(Path, "read_bytes", side_effect=[b"{}", b"[]"]):
            self.assertEqual(matrix.read_json(Path("anvl-details.json"), markers), {})
        self.assertEqual(markers, [
            "<!-- anvl-details.json 44136FA355B3678A1146AD16F7E8649E94FB4FC21FE77E8310C060F61CAAFF8A -->"
        ])

    def test_duplicate_json_and_stale_views_are_rejected(self):
        with patch.object(Path, "read_bytes", return_value=b'{"F04": "partial", "F04": "language"}'):
            with self.assertRaisesRegex(ValueError, "duplicate JSON"):
                matrix.read_json(Path("fixture.json"))
        expected = {"MATRIX.md": "bounded\n", "profiles/demo.md": "unknown\n"}
        matrix.verify_outputs(expected, {"MATRIX.md": b"bounded\n", "profiles/demo.md": b"unknown\n"})
        for bad in ({"MATRIX.md": b"bounded\n"},
                    {"MATRIX.md": b"complete\n", "profiles/demo.md": b"unknown\n"},
                    {"MATRIX.md": b"bounded\n", "profiles/demo.md": b"unknown\n", "profiles/orphan.md": b"old"}):
            with self.subTest(files=list(bad)), self.assertRaises(ValueError):
                matrix.verify_outputs(expected, bad)

    def test_explicit_inherited_local_source_is_not_a_fresh_web_review(self):
        rec = record()
        rec["sources"][0]["url"] = "../../languages/rust.md"
        rec["sources"][0]["inspected"] = "Inherited dated probe, not rerun."
        matrix.validate_record(rec, "demo")

    def test_subfeatures_do_not_inherit_parent_support_or_adoption(self):
        outputs = matrix.build_detail_outputs(*detail_fixture())
        page = outputs["detail-features/f04.md"]
        self.assertIn("Resizable contiguous vector, not a linked list.", page)
        self.assertIn("Linked list", page)
        self.assertIn("No subfeature claim reviewed; unknown is not absence.", page)
        self.assertIn("unassessed", page)
        self.assertIn("unselected", page)
        self.assertIn("../profiles/demo.md#source-s1", page)
        self.assertIn("1/35 classified", outputs["SUBFEATURES.md"])
        self.assertIn("[F04.linked_list]", outputs["detail-profiles/demo.md"])
        self.assertNotIn("| Linked list | standard_library", page)

    def test_evidence_by_intent_counts_questions_and_only_lists_retained_gaps(self):
        args = detail_fixture()
        args[6]["sources"] = [
            {"id": "A1", "path": "crates/example/src/lib.rs", "kind": "implementation", "inspected": "Lowering."},
            {"id": "A2", "path": "crates/example/tests/run.rs", "kind": "test", "inspected": "Execution."}]
        args[6]["claims"] = [
            {"ids": ids, "intent": intent, "current": current, "sources": ["A1", "A2"],
             "note": "Limited scope.", "remaining": "Check order | bounds."}
            for ids, intent, current in [
                (["F01.example"], "retain", "bounded"),
                (["F02.example", "F04.linked_list"], "retain", "specified"),
                (["F03.example"], "candidate", "bounded"),
                (["F05.example"], "deferred", "deferred"),
                (["F06.example"], "exclude", "excluded"),
                (["F07.example"], "unselected", "specified"),
                (["F08.example"], "retain", "unassessed")]]
        profile = matrix.build_detail_outputs(*args)["detail-profiles/anvl.md"]
        self.assertEqual(profile.count("\n## Evidence by intent\n"), 1)
        section, following = profile.split("\n## Evidence by intent\n")[1].split("\n## ", 1)
        self.assertTrue(following.startswith("F01\n"))
        self.assertIn("| Intent | bounded | specified | deferred | unassessed | excluded | Total |", section)
        self.assertIn("| retain | 1 | 2 | 0 | 1 | 0 | 4 |", section)
        self.assertIn("| candidate | 1 | 0 | 0 | 0 | 0 | 1 |", section)
        self.assertIn("| deferred | 0 | 0 | 1 | 0 | 0 | 1 |", section)
        self.assertIn("| unselected | 0 | 1 | 0 | 27 | 0 | 28 |", section)
        self.assertIn("| exclude | 0 | 0 | 0 | 0 | 1 | 1 |", section)
        self.assertIn("| Total | 2 | 3 | 1 | 28 | 1 | 35 |", section)
        self.assertIn("<summary>Retained questions without bounded evidence (3)</summary>", section)
        self.assertEqual(section.count("../detail-features/"), 3)
        self.assertIn("[F02.example](../detail-features/f02.md#f02example) Example F02 | specified |", section)
        self.assertIn(r"[F04.linked_list](../detail-features/f04.md#f04linked_list) Linked list | specified | Check order \| bounds.", section)
        self.assertIn("[F08.example](../detail-features/f08.md#f08example) Example F08 | unassessed |", section)

    def test_evidence_by_intent_preserves_empty_rows_and_omits_empty_gap_list(self):
        profile = matrix.build_detail_outputs(*detail_fixture())["detail-profiles/anvl.md"]
        section = profile.split("\n## F01\n")[0]
        self.assertIn("| retain | 0 | 0 | 0 | 0 | 0 | 0 |", section)
        self.assertIn("| unselected | 0 | 0 | 0 | 35 | 0 | 35 |", section)
        self.assertIn("| Total | 0 | 0 | 0 | 35 | 0 | 35 |", section)
        self.assertNotIn("<details>", section)

    def test_generic_calls_render_as_text_beside_real_evidence_links(self):
        args = detail_fixture()
        detail = args[3]["demo"]
        detail["sources"] = [{"id": "D1", "title": "Manual", "url": "https://example.org/detail",
                              "inspected": "AsType[E error](err error)", "limits": "No execution"}]
        detail["claims"][0].update(note="Point[3](fun(i) { ... })", sources=["D1"])
        outputs = matrix.build_detail_outputs(*args)
        profile = outputs["detail-profiles/demo.md"]
        page = outputs["detail-features/f04.md"]
        for view in (profile, page):
            self.assertIn(r"Point[3]\(fun(i) { ... })", view)
        self.assertIn(r"AsType[E error]\(err error)", profile)
        self.assertIn("[D1](../detail-profiles/demo.md#source-d1)", page)

    def test_subfeature_duplicate_orphan_and_unsourced_claims_are_rejected(self):
        for fault in ("duplicate", "unknown_id", "source", "absent", "orphan", "missing", "date", "parent"):
            args = detail_fixture()
            claim = args[3]["demo"]["claims"][0]
            if fault == "duplicate": args[3]["demo"]["claims"].append(copy.deepcopy(claim))
            elif fault == "unknown_id": claim["ids"] = ["F99.fake"]
            elif fault == "source": claim["sources"] = ["D404"]
            elif fault == "absent": claim.update(support="absent", sources=[])
            elif fault == "orphan": args[3]["other"] = args[3]["demo"]
            elif fault == "missing": del args[3]["demo"]
            elif fault == "date": args[3]["demo"]["reviewed_on"] = "2026-02-30"
            elif fault == "parent": del args[0]["F34.example"]
            with self.subTest(fault=fault), self.assertRaises(ValueError):
                matrix.build_detail_outputs(*args)

    def test_subfeature_source_changes_cascade_without_changing_parent(self):
        args = detail_fixture()
        before = matrix.build_detail_outputs(*args)
        args[3]["demo"]["claims"][0]["note"] = "Only sorted keys; no hash lookup."
        after = matrix.build_detail_outputs(*args)
        self.assertIn("Only sorted keys; no hash lookup.", after["detail-features/f04.md"])
        self.assertNotEqual(before["detail-profiles/demo.md"], after["detail-profiles/demo.md"])
        self.assertEqual(args[2]["demo"]["features"]["F04"]["note"], "Sequences")

    def test_library_and_host_api_evidence_do_not_imply_http_server_or_anvl_support(self):
        args = detail_fixture()
        args[0].update({
            "F04.stable_sort": {"name": "Stable sorting", "question": "Are equal-key elements kept in order?"},
            "F30.http_client": {"name": "HTTP client", "question": "Can requests be made?"},
            "F30.http_server": {"name": "HTTP server", "question": "Can requests be served?"}})
        args[3]["demo"]["claims"] += [
            {"ids": ["F04.stable_sort"], "support": "standard_library", "sources": ["S1"],
             "note": "The selected distribution ships a stable sort."},
            {"ids": ["F30.http_client"], "support": "platform_api", "sources": ["S1"],
             "note": "A named host supplies request APIs; this is not a server or portable core promise."}]
        outputs = matrix.build_detail_outputs(*args)
        profile = outputs["detail-profiles/demo.md"]
        self.assertIn("Stable sorting | standard_library |", profile)
        self.assertIn("HTTP client | platform_api |", profile)
        self.assertIn("HTTP server | unknown |", profile)
        self.assertIn("HTTP client | unselected | unassessed |", outputs["detail-profiles/anvl.md"])
        args[3]["demo"]["claims"][-1]["sources"] = []
        with self.assertRaisesRegex(ValueError, "source required"):
            matrix.build_detail_outputs(*args)

    def test_invalid_subfeature_diagnostic_names_the_owner(self):
        args = detail_fixture()
        args[3]["demo"]["claims"][0]["ids"] = ["F04.typo"]
        with self.assertRaisesRegex(ValueError, "demo: unknown subfeature identity"):
            matrix.build_detail_outputs(*args)

    def test_deliberate_anvl_exclusion_is_not_unimplemented_work(self):
        args = detail_fixture()
        args[6]["sources"] = [{"id": "A1", "path": "spec/rules.json", "kind": "specification",
                               "inspected": "Active-path shadowing is forbidden."}]
        args[6]["claims"] = [{"ids": ["F01.example"], "current": "excluded", "intent": "exclude",
                              "note": "An existing rule deliberately forbids this form.", "sources": ["A1"],
                              "remaining": "Preserve rejection; an owner decision is required to reopen."}]
        page = matrix.build_detail_outputs(*args)["detail-profiles/anvl.md"]
        self.assertIn("| exclude | excluded |", page)
        self.assertIn("Preserve rejection", page)

    def test_granular_anvl_requires_real_evidence_not_category_approval(self):
        args = detail_fixture()
        args[6]["claims"] = [{"ids": ["F04.example"], "current": "bounded", "intent": "retain",
                              "note": "Fixed Copy arrays on reference/SSA only.", "sources": [],
                              "remaining": "Dynamic containers remain unqualified."}]
        with self.assertRaisesRegex(ValueError, "evidence"):
            matrix.build_detail_outputs(*args)
        args[6]["sources"] = [
            {"id": "A1", "path": "crates/example/src/lib.rs", "kind": "implementation", "inspected": "Array lowering."},
            {"id": "A2", "path": "crates/example/tests/array.rs", "kind": "test", "inspected": "Literal boundary cases."}]
        args[6]["claims"][0]["sources"] = ["A1", "A2"]
        page = matrix.build_detail_outputs(*args)["detail-profiles/anvl.md"]
        self.assertIn("bounded", page)
        self.assertIn("Fixed Copy arrays on reference/SSA only.", page)
        self.assertIn("Dynamic containers remain unqualified.", page)
        args[6]["sources"][1]["kind"] = "specification"
        with self.assertRaisesRegex(ValueError, "test"):
            matrix.build_detail_outputs(*args)


if __name__ == "__main__":
    unittest.main()
