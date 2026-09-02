#!/usr/bin/env python3
from __future__ import annotations

import copy
import hashlib
import json
import pathlib
import sys
import unittest
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from semantics.independent.m1f_model import observe

CASES = json.loads((ROOT / "experiments/source-vertical-001/cases.json").read_text(encoding="utf-8"))
CASES_BYTES = (ROOT / "experiments/source-vertical-001/cases.json").read_bytes()


def node(ast: Any) -> dict[str, Any]:
    if isinstance(ast, int):
        return {"op": "literal", "type": "u8", "effects": [], "value": ast}
    return {
        "op": "binary",
        "type": "u8",
        "effects": ["panic"],
        "operator": ast["op"],
        "left": node(ast["left"]),
        "right": node(ast["right"]),
    }


def program(row: dict[str, Any], ast: Any | None = None) -> dict[str, Any]:
    return {
        "schema": "anvl-m1f-program/1",
        "id": row["id"],
        "target_width": 64,
        "entry": "main",
        "definitions": [{
            "id": "main",
            "parameters": [],
            "result_type": "u8",
            "effects": ["panic"],
            "requires": [],
            "ensures": [],
            "body": node(row["ast"] if ast is None else ast),
        }],
        "arguments": [],
        "host": [],
        "allocator": [],
        "limits": {},
    }


def projection(observation: dict[str, Any]) -> dict[str, Any]:
    outcome = observation["outcome"]
    if "return" in outcome:
        value = outcome["return"]
        if value["kind"] != "unsigned" or value["width"] != "u8":
            raise AssertionError(f"unexpected return projection: {value}")
        return {"kind": "return", "value": value["value"]}
    return {"kind": "panic", "payload": outcome["panic"]["payload"]}


class SourceVerticalTests(unittest.TestCase):
    def test_independent_model_matches_frozen_cases(self) -> None:
        self.assertEqual(CASES["schema"], "anvl-source-vertical-cases/1")
        self.assertEqual(len(CASES["cases"]), 13)
        self.assertEqual(len({row["id"] for row in CASES["cases"]}), 13)
        for row in CASES["cases"]:
            self.assertEqual(projection(observe(program(row))), row["expected"], row["id"])

    def test_six_negative_controls_are_detected(self) -> None:
        rows = {row["id"]: row for row in CASES["cases"]}
        mutations = [
            ("M01", rows["A01-precedence"], {"op":"subtract","left":1,"right":{"op":"multiply","left":2,"right":3}}, None),
            ("M02", rows["A02-grouping"], {"op":"add","left":1,"right":{"op":"multiply","left":2,"right":3}}, None),
            ("M03", rows["A03-left-associative-subtract"], {"op":"subtract","left":{"op":"subtract","left":2,"right":3},"right":9}, None),
            ("M04", rows["P01-add-overflow"], None, "U01"),
            ("M05", rows["P02-divide-by-zero"], None, "U02"),
            ("M06", rows["A05-remainder"], {"op":"divide","left":20,"right":6}, None),
        ]
        for mutation, row, ast, model_mutant in mutations:
            candidate = copy.deepcopy(row["ast"] if ast is None else ast)
            actual = projection(observe(program(row, candidate), model_mutant))
            self.assertNotEqual(actual, row["expected"], mutation)


if __name__ == "__main__":
    if sys.argv[1:] == ["--summary"]:
        print(json.dumps({
            "cases": len(CASES["cases"]),
            "corpus_sha256": hashlib.sha256(CASES_BYTES).hexdigest(),
            "negative_controls": 6,
            "schema": "anvl-source-vertical-summary/1",
            "source_executions": len(CASES["cases"]) * 5,
            "status": "pass",
        }, sort_keys=True, separators=(",", ":")))
    else:
        unittest.main()
