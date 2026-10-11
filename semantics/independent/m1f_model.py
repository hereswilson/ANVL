#!/usr/bin/env python3
"""Independent, dependency-free executable model for the ANVL M1F-0.1 subset."""

from __future__ import annotations

import copy
import json
import math
import struct
from dataclasses import dataclass
from typing import Any, NoReturn


JSON = dict[str, Any]
_MISSING = object()
_DEFAULT_LIMITS = {
    "transitions": 1_000_000,
    "frames": 16_384,
    "continuations": 65_536,
    "locals": 65_536,
    "heap_objects": 65_536,
    "value_bytes": 64 * 1024 * 1024,
    "value_elements": 1_000_000,
    "value_depth": 256,
    "trace_events": 65_536,
    "allocator_requests": 65_536,
    "host_requests": 65_536,
    "report_frames": 4_096,
}


class ModelError(ValueError):
    """The experiment envelope is malformed or outside the declared subset."""


class Signal(Exception):
    def __init__(self, kind: str, detail: Any, node: JSON | None = None) -> None:
        super().__init__(f"{kind}:{detail}")
        self.kind = kind
        self.detail = detail
        self.node = node


@dataclass
class Slot:
    value: JSON
    affine: bool
    live: bool = True


@dataclass
class Frame:
    definition: JSON
    environment: dict[str, Slot]


class ValueStack(list[JSON]):
    def __init__(self, charge: Any) -> None:
        super().__init__()
        self.charge = charge

    def append(self, value: JSON) -> None:
        self.charge(value)
        super().append(value)


def canonical_json(value: Any) -> str:
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"), sort_keys=True)


def symbolic_capacity_witness(left: int, right: int, target_width: int) -> JSON:
    total = left + right
    overflow = total > (1 << target_width) - 1
    return {"checked_sum": total, "capacity": "overflow" if overflow else "fits", "allocator_delta": 0 if overflow else 1}


def _children(node: JSON) -> list[JSON]:
    kind = node.get("op")
    if kind in {"literal", "local_read", "move", "drop", "continue", "panic"}:
        return []
    if kind in {"local_write", "copy", "replace_drop"}:
        return [node["value"]]
    if kind in {"unary", "return", "assert"}:
        return [node.get("operand", node.get("value", node.get("condition")))]
    if kind in {"loop"}:
        return [node["body"]]
    if kind in {"binary", "short_circuit"}:
        return [node["left"], node["right"]]
    if kind == "if":
        return [node["condition"], node["then"], node["else"]]
    if kind == "while":
        return [node["condition"], node["body"]]
    if kind == "break":
        return [] if node.get("value") is None else [node["value"]]
    if kind == "block":
        return list(node["statements"]) + ([] if node.get("tail") is None else [node["tail"]])
    if kind == "let":
        return [node["initializer"], node["body"]]
    if kind == "call":
        return [row["value"] for row in node["arguments"]]
    if kind == "record":
        return [row["value"] for row in node["fields"]]
    if kind in {"field", "propagate"}:
        return [node.get("base", node.get("operand"))]
    if kind == "variant":
        return [] if node.get("payload") is None else [node["payload"]]
    if kind == "match":
        children = [node["scrutinee"]]
        for arm in node["arms"]:
            if arm.get("guard") is not None:
                children.append(arm["guard"])
            children.append(arm["body"])
        return children
    if kind in {"tuple", "array"}:
        return list(node["elements"])
    if kind == "index":
        return [node["base"], node["index"]]
    if kind == "contract":
        return [node["condition"]]
    if kind in {"host_call", "allocate"}:
        return list(node["arguments"])
    raise ModelError(f"unknown operation: {kind!r}")


def _prepare(case: JSON) -> JSON:
    try:
        prepared = copy.deepcopy(case)
        if prepared["schema"] != "anvl-m1f-program/1":
            raise ModelError(f"unknown schema: {prepared['schema']!r}")
        if prepared["target_width"] not in (32, 64):
            raise ModelError("target_width must be 32 or 64")
        definitions = prepared["definitions"]
        identifiers = [row["id"] for row in definitions]
        if not identifiers or len(set(identifiers)) != len(identifiers):
            raise ModelError("definition identifiers must be nonempty and unique")
        if prepared["entry"] not in identifiers:
            raise ModelError("entry definition is missing")
        for definition in definitions:
            ordinal = 0
            roots = list(definition.get("requires", [])) + list(definition.get("ensures", [])) + [definition["body"]]
            pending: list[tuple[JSON, bool]] = [(root, False) for root in reversed(roots)]
            while pending:
                node, visited = pending.pop()
                if visited:
                    node["_ordinal"] = ordinal
                    node["_definition"] = definition["id"]
                    ordinal += 1
                else:
                    pending.append((node, True))
                    pending.extend((child, False) for child in reversed(_children(node)))
        return prepared
    except (KeyError, TypeError) as error:
        raise ModelError(f"malformed program: {error}") from error


def _type_key(ty: Any) -> str:
    return canonical_json(ty) if isinstance(ty, dict) else str(ty)


def _int_shape(ty: str, target_width: int) -> tuple[str, int]:
    if ty == "usize":
        return "unsigned", target_width
    if ty in {"usize32", "usize64"}:
        return "unsigned", int(ty[5:])
    if len(ty) >= 2 and ty[0] in "iu" and ty[1:].isdigit():
        bits = int(ty[1:])
        if bits in (8, 16, 32, 64, 128):
            return ("signed" if ty[0] == "i" else "unsigned"), bits
    raise ModelError(f"unsupported integer type: {ty!r}")


def _bits_to_float(bits: int, width: int) -> float:
    code = "!f" if width == 32 else "!d"
    packed = struct.pack("!I" if width == 32 else "!Q", bits)
    return struct.unpack(code, packed)[0]


def _float_to_bits(value: float, width: int) -> int:
    if math.isnan(value):
        return 0x7FC00000 if width == 32 else 0x7FF8000000000000
    code = "!f" if width == 32 else "!d"
    try:
        packed = struct.pack(code, value)
    except OverflowError:
        packed = struct.pack(code, math.copysign(math.inf, value))
    return struct.unpack("!I" if width == 32 else "!Q", packed)[0]


def _decode_value(encoded: JSON, target_width: int) -> JSON:
    ty = encoded["type"]
    value = encoded.get("value")
    if ty == "unit":
        return {"kind": "unit"}
    if ty == "bool" and isinstance(value, bool):
        return {"kind": "bool", "value": value}
    if ty == "char" and isinstance(value, str) and len(value) == 1:
        return {"kind": "char", "value": value}
    if ty == "text" and isinstance(value, str):
        return {"kind": "text", "value": value}
    if ty in {"f32", "f64"}:
        width = int(ty[1:])
        bits = int(value, 16) if isinstance(value, str) else _float_to_bits(float(value), width)
        mask = (1 << width) - 1
        return {"kind": ty, "bits": f"0x{bits & mask:0{width // 4}x}"}
    kind, bits = _int_shape(ty, target_width)
    if isinstance(value, bool) or not isinstance(value, int):
        raise ModelError(f"invalid {ty} literal")
    minimum = -(1 << (bits - 1)) if kind == "signed" else 0
    maximum = (1 << (bits - 1)) - 1 if kind == "signed" else (1 << bits) - 1
    if not minimum <= value <= maximum:
        raise ModelError(f"out-of-range {ty} literal")
    width = ty if ty != "usize" else f"usize{target_width}"
    return {"kind": kind, "width": width, "value": value}


def _value_type(value: JSON) -> Any:
    kind = value["kind"]
    if kind in {"unit", "bool", "char", "text", "f32", "f64"}:
        return kind
    if kind in {"signed", "unsigned"}:
        width = value["width"]
        return "usize" if width in {"usize32", "usize64"} else width
    if kind == "tuple":
        return {"tuple": [_value_type(row) for row in value["elements"]]}
    if kind == "array":
        element = _value_type(value["elements"][0]) if value["elements"] else value["element_type"]
        return {"array": {"element": element, "length": len(value["elements"])}}
    if kind in {"record", "variant"}:
        return {"nominal": value["definition"]}
    if kind == "box":
        return {"nominal": "box"}
    raise ModelError(f"unknown value kind: {kind!r}")


def _matches_type(value: JSON, ty: Any, target_width: int) -> bool:
    if ty == "usize":
        return value.get("kind") == "unsigned" and value.get("width") == f"usize{target_width}"
    return _value_type(value) == ty


def _language_equal(left: JSON, right: JSON) -> bool:
    pending = [(left, right)]
    while pending:
        left, right = pending.pop()
        if left["kind"] != right["kind"]:
            return False
        kind = left["kind"]
        if kind in {"f32", "f64"}:
            width = int(kind[1:])
            a = _bits_to_float(int(left["bits"], 16), width)
            b = _bits_to_float(int(right["bits"], 16), width)
            if math.isnan(a) or math.isnan(b) or a != b:
                return False
        elif kind in {"tuple", "array"}:
            if len(left["elements"]) != len(right["elements"]):
                return False
            pending.extend(zip(left["elements"], right["elements"]))
        elif kind == "record":
            if left["definition"] != right["definition"] or len(left["fields"]) != len(right["fields"]):
                return False
            pending.extend(zip(left["fields"], right["fields"]))
        elif kind == "variant":
            if left["definition"] != right["definition"] or left["ordinal"] != right["ordinal"]:
                return False
            if (left.get("payload") is None) != (right.get("payload") is None):
                return False
            if left.get("payload") is not None:
                pending.append((left["payload"], right["payload"]))
        elif kind == "box":
            pending.append((left["value"], right["value"]))
        elif left != right:
            return False
    return True


class Machine:
    def __init__(self, case: JSON, mutant: str | None = None) -> None:
        self.case = _prepare(case)
        self.definitions = {row["id"]: row for row in self.case["definitions"]}
        self.target_width = self.case["target_width"]
        self.limits = dict(_DEFAULT_LIMITS)
        self.limits.update(self.case.get("limits", {}))
        if any(isinstance(value, bool) or not isinstance(value, int) or value < 0 for value in self.limits.values()):
            raise ModelError("limits must be nonnegative integers")
        self.mutant = mutant
        self.tasks: list[tuple[Any, ...]] = []
        self.value_bytes = 0
        self.value_elements = 0
        self.values: list[JSON] = ValueStack(self.charge_value)
        self.frames: list[Frame] = []
        self.transitions = 0
        self.host_cursor = 0
        self.allocator_cursor = 0
        self.host_events: list[JSON] = []
        self.allocation_events: list[JSON] = []
        self.cleanup: list[str] = []
        self.heap_objects = 0
        self.final_outcome: JSON | None = None
        self.final_inout: list[JSON] = []

    def matches_type(self, value: JSON, ty: Any) -> bool:
        return (self.mutant == "U23" and ty == "usize" and value.get("width") in {"usize32", "usize64"}) or _matches_type(value, ty, self.target_width)

    @property
    def frame(self) -> Frame:
        return self.frames[-1]

    def fail(self, kind: str, detail: Any, node: JSON | None = None) -> NoReturn:
        raise Signal(kind, detail, node)

    def push(self, task: tuple[Any, ...]) -> None:
        if len(self.tasks) >= self.limits["continuations"]:
            self.fail("limit", "Continuations")
        self.tasks.append(task)

    def step(self, node: JSON) -> None:
        if self.transitions >= self.limits["transitions"]:
            self.fail("panic" if self.mutant == "U20" else "limit", "Explicit:Transitions" if self.mutant == "U20" else "Transitions", node)
        self.transitions += 1

    def charge_value(self, root: JSON) -> None:
        byte_count = 0
        element_count = 0
        maximum_depth = 0
        pending = [(root, 1)]
        while pending:
            value, depth = pending.pop()
            element_count += 1
            maximum_depth = max(maximum_depth, depth)
            kind = value["kind"]
            if kind == "unit":
                size = 0
            elif kind == "bool":
                size = 1
            elif kind == "char":
                size = 4
            elif kind in {"signed", "unsigned"}:
                width = value["width"]
                size = int(width[5:] if width.startswith("usize") else width[1:]) // 8
            elif kind in {"f32", "f64"}:
                size = int(kind[1:]) // 8
            elif kind == "text":
                size = len(value["value"].encode("utf-8"))
            else:
                size = 0
                children = value.get("elements", value.get("fields", []))
                if kind == "variant" and value.get("payload") is not None:
                    children = [value["payload"]]
                elif kind == "box":
                    children = [value["value"]]
                pending.extend((child, depth + 1) for child in children)
            byte_count += size
        if maximum_depth > self.limits["value_depth"]:
            self.fail("limit", "ValueDepth")
        if self.value_elements + element_count > self.limits["value_elements"]:
            self.fail("limit", "ValueElements")
        if self.value_bytes + byte_count > self.limits["value_bytes"]:
            self.fail("limit", "ValueBytes")
        self.value_elements += element_count
        self.value_bytes += byte_count

    def bind(self, binder: str, value: JSON, affine: bool) -> object:
        if binder not in self.frame.environment and len(self.frame.environment) >= self.limits["locals"]:
            self.fail("limit", "Locals")
        previous: object = self.frame.environment.get(binder, _MISSING)
        self.frame.environment[binder] = Slot(copy.deepcopy(value), affine)
        return previous

    def restore(self, binder: str, previous: object) -> None:
        current = self.frame.environment.get(binder)
        if current is not None and current.affine and current.live:
            self.cleanup.append(binder)
        if previous is _MISSING:
            self.frame.environment.pop(binder, None)
        else:
            self.frame.environment[binder] = previous  # type: ignore[assignment]

    def read(self, binder: str, node: JSON, move: bool = False) -> JSON:
        slot = self.frame.environment.get(binder)
        if slot is None or not slot.live:
            self.fail("invalid", "UnknownBinder", node)
        value = copy.deepcopy(slot.value)
        if move:
            slot.live = False
        return value

    def schedule_sequence(self, nodes: list[JSON], tail: JSON | None) -> None:
        self.push(("sequence", nodes, 0, tail, False))

    def enter_definition(self, definition: JSON, arguments: list[JSON], context: JSON | None) -> None:
        if len(self.frames) >= self.limits["frames"]:
            self.fail("limit", "Frames")
        parameters = definition.get("parameters", [])
        if len(parameters) != len(arguments):
            self.fail("invalid", "TypeMismatch")
        environment: dict[str, Slot] = {}
        for parameter, value in zip(parameters, arguments):
            if not self.matches_type(value, parameter["type"]):
                self.fail("invalid", "TypeMismatch")
            environment[parameter["binder"]] = Slot(copy.deepcopy(value), parameter.get("ownership") == "affine")
        self.frames.append(Frame(definition, environment))
        frame_index = len(self.frames) - 1
        self.push(("definition_boundary", frame_index, context))
        self.push(("after_body", frame_index, context))
        checks = list(definition.get("requires", []))
        if self.mutant == "U10":
            checks += list(definition.get("ensures", []))
        self.schedule_sequence(checks, definition["body"])

    def begin(self) -> None:
        try:
            arguments = [_decode_value(row, self.target_width) for row in self.case.get("arguments", [])]
        except (KeyError, TypeError, ModelError):
            self.fail("invalid", "TypeMismatch")
        self.enter_definition(self.definitions[self.case["entry"]], arguments, None)

    def eval_node(self, node: JSON) -> None:
        self.step(node)
        kind = node["op"]
        if kind == "literal":
            value = _decode_value({"type": node["type"], "value": node.get("value")}, self.target_width)
            if self.mutant == "U21" and value["kind"] == "signed":
                value["value"] += self.limits["transitions"] // 20
            self.values.append(value)
        elif kind == "local_read":
            self.values.append(self.read(node["binder"], node))
        elif kind == "move":
            self.values.append(self.read(node["binder"], node, move=True))
        elif kind == "drop":
            slot = self.frame.environment.get(node["binder"])
            if slot is None or not slot.live:
                self.fail("invalid", "UnknownBinder", node)
            slot.live = False
            self.cleanup.append(node["binder"])
            self.values.append({"kind": "unit"})
        elif kind == "local_write":
            self.push(("local_write", node))
            self.push(("eval", node["value"]))
        elif kind == "block":
            self.schedule_sequence(list(node["statements"]), node.get("tail"))
        elif kind == "let":
            self.push(("let_init", node))
            self.push(("eval", node["initializer"]))
        elif kind == "binary":
            self.push(("binary_reversed" if self.mutant == "U03" else "binary", node))
            self.push(("eval", node["left"] if self.mutant == "U03" else node["right"]))
            self.push(("eval", node["right"] if self.mutant == "U03" else node["left"]))
        elif kind == "unary":
            self.push(("unary", node))
            self.push(("eval", node["operand"]))
        elif kind == "short_circuit":
            self.push(("short", node))
            self.push(("eval", node["left"]))
        elif kind == "if":
            self.push(("if", node))
            self.push(("eval", node["condition"]))
        elif kind == "loop":
            self.push(("loop_boundary", node))
            self.push(("loop_iter", node))
        elif kind == "while":
            self.push(("while_boundary", node))
            self.push(("while_iter", node))
        elif kind == "break":
            self.push(("emit_break", node))
            if node.get("value") is None:
                self.values.append({"kind": "unit"})
            else:
                self.push(("eval", node["value"]))
        elif kind == "continue":
            self.fail("continue", None, node)
        elif kind == "return":
            if self.mutant != "U06":
                self.push(("emit_return", node))
            self.push(("eval", node["value"]))
        elif kind == "call":
            self.push(("collect", "call", node, 0, []))
        elif kind in {"tuple", "array"}:
            self.push(("collect", kind, node, 0, []))
        elif kind == "record":
            self.push(("collect", "record", node, 0, []))
        elif kind == "variant":
            if node.get("payload") is None:
                self.values.append({"kind": "variant", "definition": node["definition"], "ordinal": node["ordinal"], "payload": None})
            else:
                self.push(("variant", node))
                self.push(("eval", node["payload"]))
        elif kind == "field":
            self.push(("field", node))
            self.push(("eval", node["base"]))
        elif kind == "index":
            self.push(("index", node))
            self.push(("eval", node["index"]))
            self.push(("eval", node["base"]))
        elif kind == "match":
            self.push(("match", node, 0))
            self.push(("eval", node["scrutinee"]))
        elif kind == "propagate":
            self.push(("propagate", node))
            self.push(("eval", node["operand"]))
        elif kind == "contract":
            if self.mutant == "U11" and node["proof"] == "discharged":
                self.values.append({"kind": "unit"})
            else:
                self.push(("contract", node))
                self.push(("eval", node["condition"]))
        elif kind == "assert":
            self.push(("assert", node))
            self.push(("eval", node["condition"]))
        elif kind == "copy":
            self.push(("copy", node))
            self.push(("eval", node["value"]))
        elif kind == "replace_drop":
            self.push(("replace_drop", node))
            self.push(("eval", node["value"]))
        elif kind in {"host_call", "allocate"}:
            self.push(("collect", kind, node, 0, []))
        elif kind == "panic":
            self.fail("panic", node["payload"], node)
        else:
            raise ModelError(f"unknown operation: {kind!r}")

    def integer_binary(self, node: JSON, left: JSON, right: JSON) -> JSON:
        operator = node["operator"]
        if (left["kind"] not in {"signed", "unsigned"} or right["kind"] not in {"signed", "unsigned"}
                or (operator not in {"shift_left", "shift_right"} and _value_type(left) != _value_type(right))):
            self.fail("invalid", "TypeMismatch", node)
        a, b = left["value"], right["value"]
        bits = self.target_width if left["width"].startswith("usize") else int(left["width"][1:])
        signed = left["kind"] == "signed"
        if operator in {"equal", "not_equal", "less", "less_equal", "greater", "greater_equal"}:
            result = {"equal": a == b, "not_equal": a != b, "less": a < b, "less_equal": a <= b, "greater": a > b, "greater_equal": a >= b}[operator]
            return {"kind": "bool", "value": result}
        if operator in {"divide", "remainder"} and b == 0:
            if self.mutant == "U02":
                return {"kind": left["kind"], "width": left["width"], "value": 0}
            self.fail("panic", "DivideByZero", node)
        if operator in {"divide", "remainder"} and signed and a == -(1 << (bits - 1)) and b == -1 and self.mutant != "U01":
            self.fail("panic", "Overflow", node)
        if operator in {"shift_left", "shift_right"} and not 0 <= b < bits:
            self.fail("panic", "InvalidShift", node)
        if operator == "add":
            value = a + b
        elif operator == "subtract":
            value = a - b
        elif operator == "multiply":
            value = a * b
        elif operator == "divide":
            value = abs(a) // abs(b) * (-1 if (a < 0) != (b < 0) else 1)
        elif operator == "remainder":
            quotient = abs(a) // abs(b) * (-1 if (a < 0) != (b < 0) else 1)
            value = a - quotient * b
        elif operator == "shift_left":
            value = (a << b) % (1 << bits)
            if signed and value >= 1 << (bits - 1):
                value -= 1 << bits
        elif operator == "shift_right":
            value = a >> b
        elif operator == "bit_and":
            value = a & b
        elif operator == "bit_or":
            value = a | b
        elif operator == "bit_xor":
            value = a ^ b
        else:
            self.fail("invalid", "TypeMismatch", node)
        minimum = -(1 << (bits - 1)) if signed else 0
        maximum = (1 << (bits - 1)) - 1 if signed else (1 << bits) - 1
        if not minimum <= value <= maximum:
            if self.mutant == "U01":
                value %= 1 << bits
                if signed and value >= 1 << (bits - 1):
                    value -= 1 << bits
            else:
                self.fail("panic", "Overflow", node)
        return {"kind": left["kind"], "width": left["width"], "value": value}

    def float_binary(self, node: JSON, left: JSON, right: JSON) -> JSON:
        width = int(left["kind"][1:])
        a = _bits_to_float(int(left["bits"], 16), width)
        b = _bits_to_float(int(right["bits"], 16), width)
        operator = node["operator"]
        if operator in {"equal", "not_equal", "less", "less_equal", "greater", "greater_equal"}:
            result = {"equal": a == b, "not_equal": a != b, "less": a < b, "less_equal": a <= b, "greater": a > b, "greater_equal": a >= b}[operator]
            return {"kind": "bool", "value": result}
        if operator == "add":
            value = a + b
        elif operator == "subtract":
            value = a - b
        elif operator == "multiply":
            value = a * b
        elif operator in {"divide", "remainder"}:
            if b == 0.0:
                if a == 0.0 or math.isnan(a):
                    value = math.nan
                elif operator == "divide":
                    value = math.copysign(math.inf, a * b if b != 0.0 else a)
                else:
                    value = math.nan
            else:
                value = a / b if operator == "divide" else math.fmod(a, b)
        else:
            self.fail("invalid", "TypeMismatch", node)
        bits = int(left["bits"], 16) if self.mutant == "U22" and math.isnan(value) else _float_to_bits(value, width)
        return {"kind": left["kind"], "bits": f"0x{bits:0{width // 4}x}"}

    def apply_binary(self, node: JSON, left: JSON, right: JSON) -> JSON:
        if left["kind"] in {"signed", "unsigned"}:
            return self.integer_binary(node, left, right)
        if left["kind"] in {"f32", "f64"} and left["kind"] == right["kind"]:
            return self.float_binary(node, left, right)
        if node["operator"] in {"equal", "not_equal"}:
            equal = _language_equal(left, right)
            return {"kind": "bool", "value": equal if node["operator"] == "equal" else not equal}
        self.fail("invalid", "TypeMismatch", node)

    def match_pattern(self, pattern: JSON, value: JSON) -> dict[str, JSON] | None:
        bindings: dict[str, JSON] = {}
        pending = [(pattern, value)]
        while pending:
            pattern, value = pending.pop()
            kind = pattern["kind"]
            if kind == "wildcard":
                continue
            if kind == "bind":
                if pattern["binder"] in bindings:
                    return None
                bindings[pattern["binder"]] = copy.deepcopy(value)
            elif kind == "literal":
                expected = _decode_value({"type": pattern["type"], "value": pattern.get("value")}, self.target_width)
                if not _language_equal(expected, value):
                    return None
            elif kind == "tuple" and value["kind"] == "tuple" and len(pattern["elements"]) == len(value["elements"]):
                pending.extend(zip(pattern["elements"], value["elements"]))
            elif kind == "record" and value["kind"] == "record" and pattern["definition"] == value["definition"]:
                for row in pattern["fields"]:
                    pending.append((row["pattern"], value["fields"][row["ordinal"]]))
            elif kind == "variant" and value["kind"] == "variant" and pattern["definition"] == value["definition"] and pattern["ordinal"] == value["ordinal"]:
                if pattern.get("payload") is not None and value.get("payload") is not None:
                    pending.append((pattern["payload"], value["payload"]))
                elif pattern.get("payload") is not None or value.get("payload") is not None:
                    return None
            else:
                return None
        return bindings

    def handle_control(self, signal: Signal) -> bool:
        if signal.kind == "return":
            for index in range(len(self.tasks) - 1, -1, -1):
                if self.tasks[index][0] == "after_body" and self.tasks[index][1] == len(self.frames) - 1:
                    self.unwind(self.tasks[index + 1 :])
                    self.tasks = self.tasks[: index + 1]
                    self.values.append(signal.detail)
                    return True
        if signal.kind in {"break", "continue"}:
            for index in range(len(self.tasks) - 1, -1, -1):
                task = self.tasks[index]
                if task[0] in {"loop_boundary", "while_boundary"}:
                    self.unwind(self.tasks[index + 1 :])
                    if signal.kind == "break":
                        self.tasks = self.tasks[:index]
                        self.values.append(signal.detail)
                    else:
                        self.tasks = self.tasks[: index + 1]
                        self.push(("loop_iter" if task[0] == "loop_boundary" else "while_iter", task[1]))
                    return True
        return False

    def unwind(self, tasks: list[tuple[Any, ...]]) -> None:
        for task in reversed(tasks):
            if task[0] == "restore":
                self.restore(task[1], task[2])

    def panic_unwind(self) -> None:
        ordered_tasks = self.tasks if self.mutant == "U07" else reversed(self.tasks)
        for task in ordered_tasks:
            if task[0] == "restore":
                self.restore(task[1], task[2])
        ordered_frames = self.frames if self.mutant == "U07" else reversed(self.frames)
        for frame in ordered_frames:
            slots = frame.environment.items() if self.mutant == "U07" else reversed(list(frame.environment.items()))
            for binder, slot in slots:
                if slot.affine and slot.live:
                    self.cleanup.append(binder)

    def commit_active_inouts(self, signal_kind: str) -> None:
        if signal_kind == "panic" and self.mutant == "U09":
            return
        boundaries = {
            task[1]: task[2]
            for task in self.tasks
            if task[0] == "definition_boundary"
        }
        for frame_index in range(len(self.frames) - 1, 0, -1):
            context = boundaries.get(frame_index)
            if context is None:
                continue
            frame = self.frames[frame_index]
            parameters = frame.definition.get("parameters", [])
            updates = [
                frame.environment[row["binder"]].value
                for row in parameters
                if row["mode"] == "inout"
            ]
            cursor = 0
            caller = self.frames[context["caller"]]
            for argument in context["arguments"]:
                if argument["mode"] == "inout":
                    caller.environment[argument["place"]].value = copy.deepcopy(updates[cursor])
                    cursor += 1

    def complete_definition(self, context: JSON | None, result: JSON) -> None:
        frame = self.frames.pop()
        parameters = frame.definition.get("parameters", [])
        inouts = [copy.deepcopy(frame.environment[row["binder"]].value) for row in parameters if row["mode"] == "inout"]
        boundary = self.tasks.pop()
        if boundary[0] != "definition_boundary":
            raise ModelError("definition boundary corruption")
        if context is None:
            self.final_outcome = {"return": result}
            self.final_inout = inouts
            self.tasks.clear()
            return
        caller = self.frames[context["caller"]]
        inout_index = 0
        for argument in context["arguments"]:
            if argument["mode"] == "inout":
                place = argument.get("place")
                slot = caller.environment.get(place)
                if slot is None:
                    self.fail("invalid", "UnknownBinder")
                slot.value = inouts[inout_index]
                slot.live = True
                inout_index += 1
        self.values.append(result)

    def dispatch(self, task: tuple[Any, ...]) -> None:
        kind = task[0]
        if kind == "eval":
            self.eval_node(task[1])
        elif kind == "sequence":
            _, nodes, index, tail, discard = task
            if discard:
                self.values.pop()
            if index < len(nodes):
                self.push(("sequence", nodes, index + 1, tail, True))
                self.push(("eval", nodes[index]))
            elif tail is None:
                self.values.append({"kind": "unit"})
            else:
                self.push(("eval", tail))
        elif kind == "local_write":
            node = task[1]
            value = self.values.pop()
            slot = self.frame.environment.get(node["binder"])
            if slot is None:
                self.fail("invalid", "UnknownBinder", node)
            if slot.affine and slot.live:
                self.cleanup.append(node["binder"])
            slot.value, slot.live = value, True
            self.values.append({"kind": "unit"})
        elif kind == "let_init":
            node = task[1]
            previous = self.bind(node["binder"], self.values.pop(), bool(node.get("affine")))
            self.push(("restore", node["binder"], previous))
            self.push(("eval", node["body"]))
        elif kind == "restore":
            value = self.values.pop()
            self.restore(task[1], task[2])
            self.values.append(value)
        elif kind == "binary":
            right, left = self.values.pop(), self.values.pop()
            self.values.append(self.apply_binary(task[1], left, right))
        elif kind == "binary_reversed":
            left, right = self.values.pop(), self.values.pop()
            self.values.append(self.apply_binary(task[1], left, right))
        elif kind == "unary":
            node, value = task[1], self.values.pop()
            operator = node["operator"]
            if operator == "logical_not" and value["kind"] == "bool":
                self.values.append({"kind": "bool", "value": not value["value"]})
            elif operator == "negate" and value["kind"] == "signed":
                zero = {"kind": "signed", "width": value["width"], "value": 0}
                self.values.append(self.integer_binary(dict(node, operator="subtract"), zero, value))
            elif operator == "bitwise_not" and value["kind"] in {"signed", "unsigned"}:
                bits = self.target_width if value["width"].startswith("usize") else int(value["width"][1:])
                mask = (1 << bits) - 1
                raw = (~value["value"]) & mask
                if value["kind"] == "signed" and raw >= 1 << (bits - 1):
                    raw -= 1 << bits
                self.values.append(dict(value, value=raw))
            else:
                self.fail("invalid", "TypeMismatch", node)
        elif kind == "short":
            node, left = task[1], self.values.pop()
            if left["kind"] != "bool":
                self.fail("invalid", "TypeMismatch", node)
            selected = node["operator"] == "and" and left["value"] or node["operator"] == "or" and not left["value"]
            if selected or self.mutant == "U04":
                self.push(("short_finish", node, left))
                self.push(("eval", node["right"]))
            else:
                self.values.append(left)
        elif kind == "short_finish":
            node, left, right = task[1], task[2], self.values.pop()
            if right["kind"] != "bool":
                self.fail("invalid", "TypeMismatch", node)
            self.values.append({"kind": "bool", "value": left["value"] and right["value"] if node["operator"] == "and" else left["value"] or right["value"]})
        elif kind == "if":
            node, condition = task[1], self.values.pop()
            if condition["kind"] != "bool":
                self.fail("invalid", "TypeMismatch", node)
            selected, unselected = (node["then"], node["else"]) if condition["value"] else (node["else"], node["then"])
            if self.mutant == "U05":
                self.push(("if_both", selected))
                self.push(("eval", unselected))
            else:
                self.push(("eval", selected))
        elif kind == "if_both":
            self.values.pop()
            self.push(("eval", task[1]))
        elif kind == "loop_iter":
            self.push(("loop_again", task[1]))
            self.push(("eval", task[1]["body"]))
        elif kind == "loop_again":
            self.values.pop()
            self.push(("loop_iter", task[1]))
        elif kind == "while_iter":
            self.push(("while_check", task[1]))
            self.push(("eval", task[1]["condition"]))
        elif kind == "while_check":
            node, condition = task[1], self.values.pop()
            if condition["kind"] != "bool":
                self.fail("invalid", "TypeMismatch", node)
            if condition["value"]:
                self.push(("while_again", node))
                self.push(("eval", node["body"]))
            else:
                boundary = self.tasks.pop()
                if boundary[0] != "while_boundary":
                    raise ModelError("while boundary corruption")
                self.values.append({"kind": "unit"})
        elif kind == "while_again":
            self.values.pop()
            self.push(("while_iter", task[1]))
        elif kind == "emit_break":
            self.fail("break", self.values.pop(), task[1])
        elif kind == "emit_return":
            self.fail("return", self.values.pop(), task[1])
        elif kind == "collect":
            _, purpose, node, index, collected = task
            if index:
                collected.append(self.values.pop())
            source = node["arguments"] if purpose in {"call", "host_call", "allocate"} else node["elements"] if purpose in {"tuple", "array"} else node["fields"]
            if index < len(source):
                self.push(("collect", purpose, node, index + 1, collected))
                self.push(("eval", source[index]["value"] if purpose in {"call", "record"} else source[index]))
            else:
                self.finish_collect(purpose, node, collected)
        elif kind == "variant":
            node = task[1]
            self.values.append({"kind": "variant", "definition": node["definition"], "ordinal": node["ordinal"], "payload": self.values.pop()})
        elif kind == "field":
            node, base = task[1], self.values.pop()
            if base["kind"] != "record" or not 0 <= node["ordinal"] < len(base["fields"]):
                self.fail("invalid", "TypeMismatch", node)
            self.values.append(copy.deepcopy(base["fields"][node["ordinal"]]))
        elif kind == "index":
            node, index, base = task[1], self.values.pop(), self.values.pop()
            if base["kind"] not in {"tuple", "array"} or index["kind"] != "unsigned" or not 0 <= index["value"] < len(base["elements"]):
                if base["kind"] in {"tuple", "array"} and index["kind"] == "unsigned":
                    self.fail("panic", "AssertionFailed" if self.mutant == "U14" else "Bounds", node)
                self.fail("invalid", "TypeMismatch", node)
            self.values.append(copy.deepcopy(base["elements"][index["value"]]))
        elif kind == "match":
            node, start = task[1], task[2]
            scrutinee = self.values.pop()
            self.begin_match(node, start, scrutinee)
        elif kind == "match_guard":
            _, node, next_arm, scrutinee, arm, saved = task
            guard = self.values.pop()
            if guard["kind"] != "bool":
                self.fail("invalid", "TypeMismatch", node)
            if guard["value"]:
                self.push(("restore_many", saved))
                self.push(("eval", arm["body"]))
            else:
                if self.mutant != "U13":
                    self.restore_many(saved)
                self.values.append(scrutinee)
                self.push(("match", node, next_arm))
        elif kind == "restore_many":
            value = self.values.pop()
            self.restore_many(task[1])
            self.values.append(value)
        elif kind == "propagate":
            node, value = task[1], self.values.pop()
            if value["kind"] != "variant" or value["definition"] != node["definition"]:
                self.fail("invalid", "TypeMismatch", node)
            if value["ordinal"] == node["success_ordinal"] and value.get("payload") is not None:
                self.values.append(value["payload"])
            elif value["ordinal"] == node["failure_ordinal"]:
                self.fail("return", value, node)
            else:
                self.fail("invalid", "TypeMismatch", node)
        elif kind == "contract":
            node, condition = task[1], self.values.pop()
            if condition["kind"] != "bool":
                self.fail("invalid", "TypeMismatch", node)
            if not condition["value"]:
                self.fail("panic", {"ContractViolation": {"phase": node["phase"], "ordinal": node["ordinal"]}}, node)
            self.values.append({"kind": "unit"})
        elif kind == "assert":
            node, condition = task[1], self.values.pop()
            if condition["kind"] != "bool":
                self.fail("invalid", "TypeMismatch", node)
            if not condition["value"]:
                self.fail("panic", "AssertionFailed", node)
            self.values.append({"kind": "unit"})
        elif kind == "copy":
            self.values.append(copy.deepcopy(self.values.pop()))
        elif kind == "replace_drop":
            node, value = task[1], self.values.pop()
            slot = self.frame.environment.get(node["binder"])
            if slot is None:
                self.fail("invalid", "UnknownBinder", node)
            if slot.live:
                self.cleanup.append(node["binder"])
            slot.value, slot.live = value, True
            self.values.append({"kind": "unit"})
        elif kind == "after_body":
            _, frame_index, context = task
            if frame_index != len(self.frames) - 1:
                raise ModelError("call-frame corruption")
            definition, result = self.frame.definition, self.values.pop()
            if not self.matches_type(result, definition["result_type"]):
                self.fail("invalid", "TypeMismatch")
            saved: object = _MISSING
            if definition.get("result_binder") is not None:
                saved = self.bind(definition["result_binder"], result, False)
            self.push(("finish_definition", context, result, definition.get("result_binder"), saved))
            self.schedule_sequence([] if self.mutant == "U10" else list(definition.get("ensures", [])), None)
        elif kind == "finish_definition":
            _, context, result, binder, previous = task
            self.values.pop()
            if binder is not None:
                self.restore(binder, previous)
            self.complete_definition(context, result)
        elif kind in {"definition_boundary", "loop_boundary", "while_boundary"}:
            raise ModelError(f"unconsumed boundary: {kind}")
        else:
            raise ModelError(f"unknown machine task: {kind}")

    def finish_collect(self, purpose: str, node: JSON, values: list[JSON]) -> None:
        if purpose == "tuple":
            self.values.append({"kind": "tuple", "elements": values})
        elif purpose == "array":
            element_type = node["type"]["array"]["element"]
            self.values.append({"kind": "array", "element_type": element_type, "elements": values})
        elif purpose == "record":
            if self.mutant == "U12":
                self.values.append({"kind": "record", "definition": node["definition"], "fields": values})
                return
            fields: list[JSON | None] = [None] * node["field_count"]
            for row, value in zip(node["fields"], values):
                if not 0 <= row["ordinal"] < len(fields) or fields[row["ordinal"]] is not None:
                    self.fail("invalid", "TypeMismatch", node)
                fields[row["ordinal"]] = value
            if any(value is None for value in fields):
                self.fail("invalid", "TypeMismatch", node)
            self.values.append({"kind": "record", "definition": node["definition"], "fields": fields})
        elif purpose == "call":
            definition = self.definitions.get(node["definition"])
            if definition is None or len(definition.get("parameters", [])) != len(values):
                self.fail("invalid", "TypeMismatch", node)
            for argument, parameter in zip(node["arguments"], definition["parameters"]):
                if argument["mode"] != parameter["mode"]:
                    self.fail("invalid", "TypeMismatch", node)
                if argument["mode"] == "take" and self.mutant != "U08":
                    place = argument.get("place")
                    if place is not None:
                        slot = self.frame.environment.get(place)
                        if slot is None or not slot.live:
                            self.fail("invalid", "UnknownBinder", node)
                        slot.live = False
            context = {"caller": len(self.frames) - 1, "arguments": node["arguments"]}
            self.enter_definition(definition, values, context)
        elif purpose == "host_call":
            self.consume_host(node, values)
        elif purpose == "allocate":
            self.consume_allocation(node, values)

    def begin_match(self, node: JSON, start: int, scrutinee: JSON) -> None:
        for index in range(start, len(node["arms"])):
            arm = node["arms"][index]
            bindings = self.match_pattern(arm["pattern"], scrutinee)
            if bindings is None:
                continue
            saved = [(binder, self.bind(binder, value, bool(arm.get("affine")))) for binder, value in bindings.items()]
            if arm.get("guard") is None:
                self.push(("restore_many", saved))
                self.push(("eval", arm["body"]))
            else:
                self.push(("match_guard", node, index + 1, scrutinee, arm, saved))
                self.push(("eval", arm["guard"]))
            return
        self.fail("invalid", "TypeMismatch", node)

    def restore_many(self, saved: list[tuple[str, object]]) -> None:
        for binder, previous in reversed(saved):
            self.restore(binder, previous)

    def consume_host(self, node: JSON, arguments: list[JSON]) -> None:
        if self.host_cursor >= self.limits["host_requests"]:
            self.fail("limit", "HostRequests", node)
        if len(self.host_events) >= self.limits["trace_events"]:
            self.fail("limit", "TraceEvents", node)
        host = self.case.get("host", [])
        if self.host_cursor >= len(host):
            self.fail("invalid", "MissingHostResponse", node)
        entry = host[self.host_cursor]
        expected_arguments = [_decode_value(row, self.target_width) for row in entry["arguments"]]
        if entry["ordinal"] != self.host_cursor or entry["capability"] != node["capability"] or entry["operation"] != node["operation"] or (expected_arguments != arguments and self.mutant != "U15"):
            self.fail("invalid", "HostRequestMismatch", node)
        response = _decode_value(entry["response"], self.target_width)
        event = {"ordinal": self.host_cursor, "capability": node["capability"], "operation": node["operation"], "arguments": arguments, "response": response}
        self.host_cursor += 1
        self.host_events.append(event)
        if not self.matches_type(response, node["type"]):
            self.fail("invalid", "TypeMismatch", node)
        self.values.append(response)

    def consume_allocation(self, node: JSON, arguments: list[JSON]) -> None:
        operation = node["operation"]
        fallible = operation.startswith("try_")
        if operation in {"box", "try_box"} and len(arguments) == 1:
            extent = 1
        elif operation in {"text_clone", "try_text_clone"} and len(arguments) == 1 and arguments[0]["kind"] == "text":
            extent = len(arguments[0]["value"].encode("utf-8"))
        elif operation in {"text_concat", "try_text_concat"} and len(arguments) == 2 and all(row["kind"] == "text" for row in arguments):
            extent = sum(len(row["value"].encode("utf-8")) for row in arguments)
        else:
            self.fail("invalid", "InvalidAllocationArguments", node)
        if extent > (1 << self.target_width) - 1:
            if fallible:
                self.values.append(self.allocation_result(None, "CapacityOverflow"))
                return
            self.fail("resource", "OutOfMemory", node)
        if self.allocator_cursor >= self.limits["allocator_requests"]:
            self.fail("limit", "AllocatorRequests", node)
        allocator = self.case.get("allocator", [])
        if self.allocator_cursor >= len(allocator):
            self.fail("invalid", "MissingAllocatorResponse", node)
        entry = allocator[self.allocator_cursor]
        if entry["ordinal"] != self.allocator_cursor or entry["operation"] != operation or entry["logical_extent"] != extent:
            self.fail("invalid", "AllocatorRequestMismatch", node)
        event = {"ordinal": self.allocator_cursor, "operation": operation, "fallible": fallible, "logical_extent": extent, "response": entry["response"]}
        self.allocator_cursor += 1
        self.allocation_events.append(event)
        if entry["response"] == "failure":
            if fallible:
                if self.mutant == "U17":
                    self.fail("resource", "OutOfMemory", node)
                self.values.append(self.allocation_result(None, "OutOfMemory"))
            else:
                self.fail("resource", "OutOfMemory", node)
        elif entry["response"] == "success":
            self.heap_objects += 1
            if self.heap_objects > self.limits["heap_objects"]:
                self.fail("limit", "HeapObjects", node)
            value = (
                {"kind": "box", "allocation_ordinal": self.allocator_cursor - 1, "value": arguments[-1]}
                if operation.endswith("box")
                else {"kind": "text", "value": "".join(row["value"] for row in arguments)}
            )
            self.values.append(self.allocation_result(value, None) if fallible else value)
        else:
            raise ModelError("unknown allocator response")

    @staticmethod
    def allocation_result(value: JSON | None, error: str | None) -> JSON:
        payload = value if error is None else {"kind": "variant", "definition": "alloc_error", "ordinal": 0 if error == "OutOfMemory" else 1, "payload": None}
        return {"kind": "variant", "definition": "result", "ordinal": 0 if error is None else 1, "payload": payload}

    def root_inout(self) -> list[JSON]:
        if not self.frames:
            return self.final_inout
        root = self.frames[0]
        return [copy.deepcopy(root.environment[row["binder"]].value) for row in root.definition.get("parameters", []) if row["mode"] == "inout"]

    def run(self) -> JSON:
        status, outcome, limit, invalid = "complete", None, None, None
        try:
            self.begin()
            while self.tasks:
                task = self.tasks.pop()
                try:
                    self.dispatch(task)
                except Signal as signal:
                    if self.handle_control(signal):
                        continue
                    raise
            outcome = self.final_outcome
            if self.host_cursor != len(self.case.get("host", [])) and self.mutant != "U16":
                self.fail("invalid", "ExtraHostResponse")
            if self.allocator_cursor != len(self.case.get("allocator", [])):
                self.fail("invalid", "ExtraAllocatorResponse")
        except Signal as signal:
            self.commit_active_inouts(signal.kind)
            if signal.kind == "panic":
                self.panic_unwind()
                node = signal.node or {"_definition": self.case["entry"], "_ordinal": 0}
                outcome = {"panic": {"definition": node["_definition"], "node_ordinal": node["_ordinal"], "payload": signal.detail}}
            elif signal.kind == "resource":
                if self.mutant == "U18":
                    self.panic_unwind()
                outcome = {"resource_abort": signal.detail}
            elif signal.kind == "limit":
                status, outcome, limit = "incomplete", None, signal.detail
            elif signal.kind == "invalid":
                status, outcome, invalid = "invalid", None, signal.detail
            else:
                raise ModelError(f"unhandled control signal: {signal.kind}") from signal
        return {
            "schema": "anvl-m1f-observation/1",
            "id": self.case["id"],
            "status": status,
            "outcome": outcome,
            "limit": limit,
            "invalid": invalid,
            "host_events": self.host_events,
            "allocation_events": self.allocation_events,
            "inout_outputs": self.root_inout(),
        }


def observe(case: JSON, mutant: str | None = None) -> JSON:
    return Machine(case, mutant).run()
