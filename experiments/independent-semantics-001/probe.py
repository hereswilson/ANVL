#!/usr/bin/env python3
"""Dependency-free executable-semantics probe; not the production M1F model."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any, NoReturn


class Signal(Exception):
    def __init__(self, kind: str, detail: str) -> None:
        super().__init__(f"{kind}:{detail}")
        self.kind = kind
        self.detail = detail


def signal(kind: str, detail: str) -> NoReturn:
    raise Signal(kind, detail)


def value_text(value: tuple[str, Any]) -> str:
    kind, payload = value
    if kind == "unit":
        return "unit"
    if kind == "bool":
        return f"bool:{str(payload).lower()}"
    return f"{kind}:{payload}"


class Evaluator:
    def __init__(self, case: dict[str, Any], mutant: str) -> None:
        self.case = case
        self.mutant = mutant
        self.transitions = 0
        self.host_cursor = 0
        self.host_events: list[str] = []
        self.allocator_cursor = 0
        self.allocation_events = 0
        self.environment: dict[str, tuple[str, Any]] = {}

    def step(self) -> None:
        if self.transitions >= self.case["transition_limit"]:
            if self.mutant == "Q06-limit-as-panic":
                signal("panic", "Explicit:transition-limit")
            signal("limit", "Transitions")
        self.transitions += 1

    def evaluate(self, node: dict[str, Any]) -> tuple[str, Any]:
        self.step()
        kind = node["kind"]
        if kind == "literal":
            return node["type"], node["value"]
        if kind == "local_read":
            binder = node["binder"]
            if binder not in self.environment:
                signal("invalid", "UnknownLocal")
            return self.environment[binder]
        if kind == "let":
            initializer = self.evaluate(node["initializer"])
            binder = node["binder"]
            previous = self.environment.get(binder)
            self.environment[binder] = initializer
            try:
                return self.evaluate(node["body"])
            finally:
                if previous is None:
                    self.environment.pop(binder, None)
                else:
                    self.environment[binder] = previous
        if kind == "binary":
            if self.mutant == "Q02-right-to-left":
                right = self.evaluate(node["right"])
                left = self.evaluate(node["left"])
            else:
                left = self.evaluate(node["left"])
                right = self.evaluate(node["right"])
            return self.binary(node["operator"], node["type"], left, right)
        if kind == "short_circuit":
            left = self.evaluate(node["left"])
            if left[0] != "bool":
                signal("invalid", "TypeMismatch")
            if self.mutant == "Q03-eager-short-circuit":
                right = self.evaluate(node["right"])
                return "bool", bool(right[1]) if node["operator"] == "and" else bool(left[1] or right[1])
            if node["operator"] == "and" and not left[1]:
                return "bool", False
            if node["operator"] == "or" and left[1]:
                return "bool", True
            right = self.evaluate(node["right"])
            return "bool", bool(right[1])
        if kind == "if":
            condition = self.evaluate(node["condition"])
            if condition[0] != "bool":
                signal("invalid", "TypeMismatch")
            return self.evaluate(node["then"] if condition[1] else node["else"])
        if kind == "block":
            for statement in node["statements"]:
                self.evaluate(statement)
            return self.evaluate(node["tail"]) if node.get("tail") is not None else ("unit", None)
        if kind == "host_call":
            if self.host_cursor >= len(self.case["host"]):
                signal("invalid", "MissingHostResponse")
            entry = self.case["host"][self.host_cursor]
            if (
                entry["ordinal"] != self.host_cursor
                or entry["capability"] != node["capability"]
                or entry["operation"] != node["operation"]
            ):
                signal("invalid", "HostRequestMismatch")
            self.host_cursor += 1
            response = entry["response"]["type"], entry["response"]["value"]
            self.host_events.append(value_text(response))
            return response
        if kind == "allocation":
            self.evaluate(node["argument"])
            if self.allocator_cursor >= len(self.case["allocator"]):
                signal("invalid", "MissingAllocationResponse")
            entry = self.case["allocator"][self.allocator_cursor]
            if (
                entry["ordinal"] != self.allocator_cursor
                or entry["operation"] != node["operation"]
                or entry["extent"] != 1
            ):
                signal("invalid", "AllocationRequestMismatch")
            self.allocator_cursor += 1
            self.allocation_events += 1
            if entry["response"] == "success":
                return "allocation", self.allocator_cursor - 1
            if node["operation"] == "try_box" and self.mutant != "Q05-fallible-oom-aborts":
                return "alloc_error", "OutOfMemory"
            signal("resource_abort", "OutOfMemory")
        if kind == "panic":
            signal("panic", node["payload"])
        signal("invalid", "UnknownOperation")

    def binary(
        self,
        operator: str,
        result_type: str,
        left: tuple[str, Any],
        right: tuple[str, Any],
    ) -> tuple[str, Any]:
        if left[0] != result_type or right[0] != result_type:
            signal("invalid", "TypeMismatch")
        if operator == "less":
            return "bool", left[1] < right[1]
        operations = {
            "add": lambda a, b: a + b,
            "subtract": lambda a, b: a - b,
            "multiply": lambda a, b: a * b,
        }
        if operator not in operations:
            signal("invalid", "UnknownOperator")
        result = operations[operator](left[1], right[1])
        signed = result_type.startswith("i")
        bits = int(result_type[1:])
        minimum = -(1 << (bits - 1)) if signed else 0
        maximum = (1 << (bits - 1)) - 1 if signed else (1 << bits) - 1
        if result < minimum or result > maximum:
            if self.mutant != "Q01-wrap-integers":
                signal("panic", "Overflow")
            result %= 1 << bits
            if signed and result >= 1 << (bits - 1):
                result -= 1 << bits
        return result_type, result

    def observe(self) -> dict[str, Any]:
        try:
            value = self.evaluate(self.case["program"])
            if self.host_cursor != len(self.case["host"]) and self.mutant != "Q04-accept-extra-host":
                signal("invalid", "ExtraHostResponse")
            if self.allocator_cursor != len(self.case["allocator"]):
                signal("invalid", "ExtraAllocationResponse")
            status, outcome = "completed", f"return:{value_text(value)}"
        except Signal as caught:
            status = {"limit": "incomplete", "invalid": "invalid"}.get(caught.kind, "completed")
            outcome = f"{caught.kind}:{caught.detail}"
        return {
            "id": self.case["id"],
            "status": status,
            "outcome": outcome,
            "host_events": self.host_events,
            "allocation_events": self.allocation_events,
        }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--mutant", default="")
    arguments = parser.parse_args()
    root = Path(__file__).resolve().parent
    corpus = json.loads((root / "probe-cases.json").read_text(encoding="utf-8"))
    known_mutants = {row["id"] for row in corpus["probe_mutations"]}
    if arguments.mutant and arguments.mutant not in known_mutants:
        parser.error("unknown mutant")
    result = {
        "schema": "anvl-independent-semantics-probe-result/1",
        "implementation": "python_stdlib",
        "mutant": arguments.mutant or None,
        "cases": [Evaluator(case, arguments.mutant).observe() for case in corpus["cases"]],
    }
    print(json.dumps(result, separators=(",", ":"), ensure_ascii=False))


if __name__ == "__main__":
    main()
