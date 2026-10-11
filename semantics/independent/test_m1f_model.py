from __future__ import annotations

import unittest
import json
from pathlib import Path

from semantics.independent.m1f_model import ModelError, canonical_json, observe


def literal(ty: str, value: object) -> dict[str, object]:
    return {"op": "literal", "type": ty, "effects": [], "value": value}


def program(
    body: dict[str, object],
    *,
    result_type: str = "i8",
    effects: list[str] | None = None,
    host: list[dict[str, object]] | None = None,
    allocator: list[dict[str, object]] | None = None,
    limits: dict[str, int] | None = None,
) -> dict[str, object]:
    return {
        "schema": "anvl-m1f-program/1",
        "id": "unit-test",
        "target_width": 64,
        "entry": "main",
        "definitions": [
            {
                "id": "main",
                "parameters": [],
                "result_type": result_type,
                "effects": effects or [],
                "requires": [],
                "ensures": [],
                "body": body,
            }
        ],
        "arguments": [],
        "host": host or [],
        "allocator": allocator or [],
        "limits": limits or {},
    }


class IndependentModelTests(unittest.TestCase):
    def test_production_corpus_is_complete_and_frozen(self) -> None:
        from semantics.independent.m1f_suite import build_corpus

        root = Path(__file__).resolve().parents[2]
        frozen = json.loads((root / "experiments/independent-semantics-001/production-corpus.json").read_text(encoding="utf-8"))
        current = build_corpus()
        self.assertEqual(canonical_json(current), canonical_json(frozen))
        self.assertEqual(len(current["fixed"]), 48)
        self.assertEqual(len(current["holdouts"]), 8)
        self.assertGreaterEqual(len(current["generated"]), 256)
        self.assertEqual(len(current["metamorphics"]), 8)

    def test_noncertificate_semantic_mutants_have_named_detectors(self) -> None:
        from semantics.independent.m1f_suite import mutation_results

        results = mutation_results()
        self.assertEqual([row["id"] for row in results if not row["detected"]], ["U19", "U24"])

    def test_disagreement_reduction_is_deterministic_and_preserving(self) -> None:
        from semantics.independent.m1f_suite import minimize_disagreement

        divide = {"op": "binary", "type": "i8", "effects": ["panic"], "operator": "divide", "left": literal("i8", 7), "right": literal("i8", 0)}
        wrapped = {"op": "block", "type": "i8", "effects": ["panic"], "statements": [literal("unit", None)], "tail": divide}
        case = program({"op": "let", "type": "i8", "effects": ["panic"], "binder": "dead", "affine": False, "initializer": literal("bool", True), "body": wrapped}, effects=["panic"])
        differs = lambda candidate: canonical_json(observe(candidate)) != canonical_json(observe(candidate, "U02"))
        first = minimize_disagreement(case, differs)
        second = minimize_disagreement(case, differs)
        self.assertTrue(differs(first))
        self.assertEqual(canonical_json(first), canonical_json(second))
        self.assertEqual(first["definitions"][0]["body"], divide)

    def test_production_replay_summary_is_byte_identical(self) -> None:
        from semantics.independent.m1f_suite import replay_summary

        replays = [canonical_json(replay_summary()) for _ in range(3)]
        self.assertEqual(len(set(replays)), 1)
        self.assertEqual(replay_summary()["complete_agreements"], 316)
        self.assertEqual(replay_summary()["nonagreement_classifications"], 12)

    def test_k04_capacity_balance_certificate_kills_u19(self) -> None:
        from semantics.independent.m1f_certificate import check_capacity_certificate, produce_capacity_certificate

        valid = produce_capacity_certificate((1 << 32) - 1, 1, 32)
        mutant = produce_capacity_certificate((1 << 32) - 1, 1, 32, consume_before_check=True)
        self.assertTrue(check_capacity_certificate(valid))
        self.assertFalse(check_capacity_certificate(mutant))
        self.assertEqual(valid["allocator_cursor"], {"before": 0, "after": 0})

    def test_k04_certificate_cursor_counts_are_integers(self) -> None:
        from hashlib import sha256
        from semantics.independent.m1f_certificate import check_capacity_certificate, produce_capacity_certificate

        for left, right, width in ((1, 2, 32), ((1 << 32) - 1, 1, 32), (1, 2, 64)):
            valid = produce_capacity_certificate(left, right, width)
            self.assertTrue(check_capacity_certificate(valid))
            for field in ("before", "after"):
                count = valid["allocator_cursor"][field]
                for replacement in (bool(count), float(count), str(count), None):
                    with self.subTest(width=width, capacity=valid["capacity"], field=field, replacement=replacement):
                        forged = json.loads(json.dumps(valid))
                        forged["allocator_cursor"][field] = replacement
                        core = {key: value for key, value in forged.items() if key != "claim_hash"}
                        encoded = json.dumps(core, ensure_ascii=False, separators=(",", ":"), sort_keys=True).encode()
                        forged["claim_hash"] = "sha256:" + sha256(encoded).hexdigest()
                        self.assertFalse(check_capacity_certificate(forged))
            self.assertTrue(check_capacity_certificate(valid))

    def test_shared_adapter_smoke_fixture(self) -> None:
        root = Path(__file__).resolve().parents[2]
        fixture = json.loads((root / "experiments/independent-semantics-001/adapter-smoke.json").read_text(encoding="utf-8"))
        self.assertEqual(fixture["schema"], "anvl-m1f-adapter-smoke/1")
        for row in fixture["cases"]:
            self.assertEqual(observe(row["program"]), row["expected"])

    def test_unknown_schema_fails_closed(self) -> None:
        case = program(literal("i8", 1))
        case["schema"] = "unknown"
        with self.assertRaisesRegex(ModelError, "unknown schema"):
            observe(case)

    def test_checked_integer_success_and_panics(self) -> None:
        add = {
            "op": "binary",
            "type": "i8",
            "effects": ["panic"],
            "operator": "add",
            "left": literal("i8", 1),
            "right": literal("i8", 2),
        }
        self.assertEqual(observe(program(add, effects=["panic"]))["outcome"], {"return": {"kind": "signed", "width": "i8", "value": 3}})

        overflow = dict(add, left=literal("i8", 127), right=literal("i8", 1))
        self.assertEqual(observe(program(overflow, effects=["panic"]))["outcome"]["panic"]["payload"], "Overflow")

        divide = dict(add, type="i32", operator="divide", left=literal("i32", 7), right=literal("i32", 0))
        self.assertEqual(observe(program(divide, result_type="i32", effects=["panic"]))["outcome"]["panic"]["payload"], "DivideByZero")

        shift = dict(add, type="i32", operator="shift_left", left=literal("i32", 1), right=literal("i32", 32))
        self.assertEqual(observe(program(shift, result_type="i32", effects=["panic"]))["outcome"]["panic"]["payload"], "InvalidShift")

    def test_decision_0048_fixed_width_shifts(self) -> None:
        cases = (
            ("u8", 128, "u8", 1, "shift_left", 0),
            ("i8", 127, "i8", 1, "shift_left", -2),
            ("i8", -128, "u64", 7, "shift_right", -1),
            ("u8", 255, "u16", 7, "shift_right", 1),
            ("i8", 1, "u64", 7, "shift_left", -128),
            ("u8", 3, "usize", 1, "shift_left", 6),
            ("u8", 1, "i8", -1, "shift_left", None),
            ("u8", 1, "u64", (1 << 32) + 1, "shift_left", None),
            ("u8", 1, "u16", 256, "shift_right", None),
        )
        for target in (32, 64):
            for left_type, left, count_type, count, operation, expected in cases:
                with self.subTest(target=target, left_type=left_type, count_type=count_type, count=count, operation=operation):
                    body = {"op": "binary", "type": left_type, "effects": ["panic"], "operator": operation,
                            "left": literal(left_type, left), "right": literal(count_type, count)}
                    case = program(body, result_type=left_type, effects=["panic"])
                    case["target_width"] = target
                    result = observe(case)
                    self.assertEqual(result["status"], "complete")
                    if expected is None:
                        self.assertIn("panic", result["outcome"])
                        self.assertEqual(result["outcome"]["panic"]["payload"], "InvalidShift")
                    else:
                        self.assertEqual(result["outcome"], {"return": {"kind": "signed" if left_type.startswith("i") else "unsigned",
                                                                   "width": left_type, "value": expected}})
                    self.assertEqual(result["host_events"], [])
                    self.assertEqual(result["allocation_events"], [])
                    self.assertEqual(result["inout_outputs"], [])

    def test_mixed_arithmetic_and_noninteger_shift_counts_stay_invalid(self) -> None:
        for operation, right in (("add", literal("u64", 1)), ("shift_left", literal("bool", True))):
            body = {"op": "binary", "type": "u8", "effects": ["panic"], "operator": operation,
                    "left": literal("u8", 1), "right": right}
            result = observe(program(body, result_type="u8", effects=["panic"]))
            self.assertEqual((result["status"], result["invalid"]), ("invalid", "TypeMismatch"))
            self.assertEqual(result["host_events"], [])
            self.assertEqual(result["allocation_events"], [])

    def test_signed_minimum_division_and_remainder_overflow(self) -> None:
        for target in (32, 64):
            for bits in (8, 16, 32, 64, 128):
                ty, minimum = f"i{bits}", -(1 << (bits - 1))
                for operation, left, right, expected in (("divide", minimum, -1, None), ("remainder", minimum, -1, None),
                                                         ("remainder", minimum, 1, 0), ("remainder", minimum + 1, -1, 0)):
                    with self.subTest(target=target, ty=ty, operation=operation, left=left, right=right):
                        body = {"op": "binary", "type": ty, "effects": ["panic"], "operator": operation,
                                "left": literal(ty, left), "right": literal(ty, right)}
                        case = program(body, result_type=ty, effects=["panic"])
                        case["target_width"] = target
                        result = observe(case)
                        self.assertEqual(result["status"], "complete")
                        if expected is None:
                            self.assertIn("panic", result["outcome"])
                            self.assertEqual(result["outcome"]["panic"]["payload"], "Overflow")
                        else:
                            self.assertEqual(result["outcome"], {"return": {"kind": "signed", "width": ty, "value": expected}})
                        self.assertEqual(result["allocation_events"], [])
                        self.assertEqual(result["host_events"], [])

    def test_order_and_short_circuit_are_observable(self) -> None:
        left = {"op": "host_call", "type": "i8", "effects": ["io"], "capability": "test", "operation": "left", "arguments": []}
        right = {"op": "host_call", "type": "i8", "effects": ["io"], "capability": "test", "operation": "right", "arguments": []}
        body = {"op": "binary", "type": "i8", "effects": ["io", "panic"], "operator": "add", "left": left, "right": right}
        host = [
            {"ordinal": 0, "capability": "test", "operation": "left", "arguments": [], "response": {"type": "i8", "value": 1}},
            {"ordinal": 1, "capability": "test", "operation": "right", "arguments": [], "response": {"type": "i8", "value": 2}},
        ]
        result = observe(program(body, effects=["io", "panic"], host=host))
        self.assertEqual([event["operation"] for event in result["host_events"]], ["left", "right"])

        skipped = {"op": "panic", "type": "never", "effects": ["panic"], "payload": "Explicit:unselected"}
        short = {"op": "short_circuit", "type": "bool", "effects": ["panic"], "operator": "and", "left": literal("bool", False), "right": skipped}
        self.assertEqual(observe(program(short, result_type="bool", effects=["panic"]))["outcome"], {"return": {"kind": "bool", "value": False}})

    def test_locals_loop_break_and_return_use_abrupt_control(self) -> None:
        read = {"op": "local_read", "type": "i8", "effects": [], "binder": "count"}
        increment = {"op": "binary", "type": "i8", "effects": ["panic"], "operator": "add", "left": read, "right": literal("i8", 1)}
        write = {"op": "local_write", "type": "unit", "effects": ["panic"], "binder": "count", "value": increment}
        condition = {"op": "binary", "type": "bool", "effects": [], "operator": "equal", "left": read, "right": literal("i8", 3)}
        stop = {"op": "break", "type": "never", "effects": [], "value": read}
        loop_body = {"op": "block", "type": "unit", "effects": ["panic"], "statements": [write], "tail": {"op": "if", "type": "unit", "effects": [], "condition": condition, "then": stop, "else": literal("unit", None)}}
        loop = {"op": "loop", "type": "i8", "effects": ["panic"], "body": loop_body}
        body = {"op": "let", "type": "i8", "effects": ["panic"], "binder": "count", "affine": False, "initializer": literal("i8", 0), "body": loop}
        self.assertEqual(observe(program(body, effects=["panic"]))["outcome"], {"return": {"kind": "signed", "width": "i8", "value": 3}})

        early = {"op": "block", "type": "i8", "effects": ["panic"], "statements": [{"op": "return", "type": "never", "effects": [], "value": literal("i8", 9)}], "tail": {"op": "panic", "type": "never", "effects": ["panic"], "payload": "Explicit:late"}}
        self.assertEqual(observe(program(early, effects=["panic"]))["outcome"], {"return": {"kind": "signed", "width": "i8", "value": 9}})

    def test_aggregates_index_and_match(self) -> None:
        values = {"op": "tuple", "type": {"tuple": ["i8", "i8"]}, "effects": [], "elements": [literal("i8", 4), literal("i8", 7)]}
        index = {"op": "index", "type": "i8", "effects": ["panic"], "base": values, "index": literal("usize", 1)}
        self.assertEqual(observe(program(index, effects=["panic"]))["outcome"], {"return": {"kind": "signed", "width": "i8", "value": 7}})

        variant = {"op": "variant", "type": {"nominal": "choice"}, "effects": [], "definition": "choice", "ordinal": 1, "payload": literal("i8", 5)}
        match = {
            "op": "match", "type": "i8", "effects": [], "scrutinee": variant,
            "arms": [
                {"pattern": {"kind": "variant", "definition": "choice", "ordinal": 0, "payload": None}, "guard": None, "body": literal("i8", 0)},
                {"pattern": {"kind": "variant", "definition": "choice", "ordinal": 1, "payload": {"kind": "bind", "binder": "payload"}}, "guard": None, "body": {"op": "local_read", "type": "i8", "effects": [], "binder": "payload"}},
            ],
        }
        self.assertEqual(observe(program(match))["outcome"], {"return": {"kind": "signed", "width": "i8", "value": 5}})

    def test_calls_contracts_and_inout_outputs(self) -> None:
        update = {"op": "local_write", "type": "unit", "effects": ["panic"], "binder": "value", "value": {"op": "binary", "type": "i8", "effects": ["panic"], "operator": "add", "left": {"op": "local_read", "type": "i8", "effects": [], "binder": "value"}, "right": literal("i8", 1)}}
        helper = {
            "id": "helper", "parameters": [{"binder": "value", "type": "i8", "mode": "inout", "ownership": "copy"}],
            "result_type": "i8", "effects": ["panic"], "requires": [{"op": "contract", "type": "unit", "effects": ["panic"], "phase": "requires", "ordinal": 0, "proof": "discharged", "condition": literal("bool", True)}],
            "ensures": [], "body": {"op": "block", "type": "i8", "effects": ["panic"], "statements": [update], "tail": {"op": "local_read", "type": "i8", "effects": [], "binder": "value"}},
        }
        call = {"op": "call", "type": "i8", "effects": ["panic"], "definition": "helper", "arguments": [{"mode": "inout", "place": "entry", "value": {"op": "local_read", "type": "i8", "effects": [], "binder": "entry"}}]}
        main = {"id": "main", "parameters": [{"binder": "entry", "type": "i8", "mode": "inout", "ownership": "copy"}], "result_type": "i8", "effects": ["panic"], "requires": [], "ensures": [], "body": call}
        case = program(literal("i8", 0))
        case["definitions"] = [main, helper]
        case["arguments"] = [{"type": "i8", "value": 4}]
        result = observe(case)
        self.assertEqual(result["outcome"], {"return": {"kind": "signed", "width": "i8", "value": 5}})
        self.assertEqual(result["inout_outputs"], [{"kind": "signed", "width": "i8", "value": 5}])

    def test_host_and_allocator_transcripts_are_exact(self) -> None:
        allocation = {"op": "allocate", "type": {"nominal": "result"}, "effects": ["alloc"], "operation": "try_box", "arguments": [literal("i8", 1)]}
        allocator = [{"ordinal": 0, "operation": "try_box", "logical_extent": 1, "response": "failure"}]
        result = observe(program(allocation, result_type={"nominal": "result"}, effects=["alloc"], allocator=allocator))
        self.assertEqual(result["outcome"]["return"]["kind"], "variant")
        self.assertEqual(result["allocation_events"][0]["response"], "failure")

        extra = program(literal("unit", None), result_type="unit", host=[{"ordinal": 0, "capability": "test", "operation": "unused", "arguments": [], "response": {"type": "unit", "value": None}}])
        self.assertEqual(observe(extra)["invalid"], "ExtraHostResponse")

    def test_limits_and_canonical_replay(self) -> None:
        body = {"op": "binary", "type": "i8", "effects": ["panic"], "operator": "add", "left": literal("i8", 1), "right": literal("i8", 2)}
        limited = observe(program(body, effects=["panic"], limits={"transitions": 2}))
        self.assertEqual((limited["status"], limited["limit"]), ("incomplete", "Transitions"))

        nan = {"op": "binary", "type": "f64", "effects": [], "operator": "divide", "left": literal("f64", "0x0000000000000000"), "right": literal("f64", "0x0000000000000000")}
        first = observe(program(nan, result_type="f64"))
        second = observe(program(nan, result_type="f64"))
        self.assertEqual(first["outcome"], {"return": {"kind": "f64", "bits": "0x7ff8000000000000"}})
        self.assertEqual(canonical_json(first), canonical_json(second))


if __name__ == "__main__":
    unittest.main()
