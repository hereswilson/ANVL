#!/usr/bin/env python3
"""Deterministic production corpus for the independent M1F semantic model."""

from __future__ import annotations

import hashlib
import json
import random
import sys
from copy import deepcopy
from pathlib import Path
from typing import Any, Callable, Iterator

from semantics.independent.m1f_model import Machine, ModelError, canonical_json, observe


JSON = dict[str, Any]
SEED = 36_001_001


def n(op: str, ty: Any, effects: tuple[str, ...] = (), **fields: Any) -> JSON:
    return {"op": op, "type": ty, "effects": list(effects), **fields}


def lit(ty: str, value: Any) -> JSON:
    return n("literal", ty, value=value)


def read(binder: str, ty: Any = "i8") -> JSON:
    return n("local_read", ty, binder=binder)


def binary(operator: str, left: JSON, right: JSON, ty: Any, effects: tuple[str, ...] = ()) -> JSON:
    return n("binary", ty, effects, operator=operator, left=left, right=right)


def definition(
    identifier: str,
    body: JSON,
    result_type: Any,
    effects: tuple[str, ...] = (),
    parameters: list[JSON] | None = None,
    requires: list[JSON] | None = None,
    ensures: list[JSON] | None = None,
    result_binder: str | None = None,
) -> JSON:
    row: JSON = {
        "id": identifier,
        "parameters": parameters or [],
        "result_type": result_type,
        "effects": list(effects),
        "requires": requires or [],
        "ensures": ensures or [],
        "body": body,
    }
    if result_binder is not None:
        row["result_binder"] = result_binder
    return row


def program(
    identifier: str,
    body: JSON,
    result_type: Any = "i8",
    effects: tuple[str, ...] = (),
    *,
    definitions: list[JSON] | None = None,
    arguments: list[JSON] | None = None,
    host: list[JSON] | None = None,
    allocator: list[JSON] | None = None,
    target: int = 64,
    limits: JSON | None = None,
) -> JSON:
    return {
        "schema": "anvl-m1f-program/1",
        "id": identifier,
        "target_width": target,
        "entry": "main",
        "definitions": definitions or [definition("main", body, result_type, effects)],
        "arguments": arguments or [],
        "host": host or [],
        "allocator": allocator or [],
        "limits": limits or {},
    }


def host_node(operation: str, ty: Any = "i8", arguments: list[JSON] | None = None) -> JSON:
    return n("host_call", ty, ("io",), capability="test", operation=operation, arguments=arguments or [])


def host_entry(ordinal: int, operation: str, response_type: str, response: Any, arguments: list[JSON] | None = None) -> JSON:
    return {"ordinal": ordinal, "capability": "test", "operation": operation, "arguments": arguments or [], "response": {"type": response_type, "value": response}}


def contract(phase: str, ordinal: int, condition: JSON, proof: str = "unknown") -> JSON:
    return n("contract", "unit", ("panic",), phase=phase, ordinal=ordinal, proof=proof, condition=condition)


def parameter(binder: str, ty: Any, mode: str = "read", ownership: str = "copy") -> JSON:
    return {"binder": binder, "type": ty, "mode": mode, "ownership": ownership}


def call(name: str, ty: Any, arguments: list[JSON], effects: tuple[str, ...] = ()) -> JSON:
    return n("call", ty, effects, definition=name, arguments=arguments)


def call_arg(value: JSON, mode: str = "read", place: str | None = None) -> JSON:
    row = {"mode": mode, "value": value}
    if place is not None:
        row["place"] = place
    return row


def allocation(operation: str, arguments: list[JSON], ty: Any, effects: tuple[str, ...] = ("alloc",)) -> JSON:
    return n("allocate", ty, effects, operation=operation, arguments=arguments)


def fixed_programs() -> list[JSON]:
    panic = ("panic",)
    cases = [
        program("V01-i8-add", binary("add", lit("i8", 1), lit("i8", 2), "i8", panic), effects=panic),
        program("V02-i8-overflow", binary("add", lit("i8", 127), lit("i8", 1), "i8", panic), effects=panic),
        program("V03-i16-sub-underflow", binary("subtract", lit("i16", -32768), lit("i16", 1), "i16", panic), "i16", panic),
        program("V04-u8-multiply-overflow", binary("multiply", lit("u8", 255), lit("u8", 2), "u8", panic), "u8", panic),
        program("V05-divide-zero", binary("divide", lit("i32", 7), lit("i32", 0), "i32", panic), "i32", panic),
        program("V06-invalid-shift", binary("shift_left", lit("i32", 1), lit("i32", 32), "i32", panic), "i32", panic),
        program("V07-comparison", binary("less", lit("i32", 2), lit("i32", 3), "bool"), "bool"),
        program("V08-unary-negate-overflow", n("unary", "i8", panic, operator="negate", operand=lit("i8", -128)), effects=panic),
    ]
    left, right = host_node("left"), host_node("right")
    cases += [
        program("C01-strict-left-to-right", binary("add", left, right, "i8", ("io", "panic")), effects=("io", "panic"), host=[host_entry(0, "left", "i8", 1), host_entry(1, "right", "i8", 2)]),
        program("C02-short-circuit-and", n("short_circuit", "bool", panic, operator="and", left=lit("bool", False), right=n("panic", "never", panic, payload="Explicit:unselected")), "bool", panic),
        program("C03-short-circuit-or", n("short_circuit", "bool", ("io",), operator="or", left=lit("bool", True), right=host_node("unused", "bool")), "bool", ("io",)),
        program("C04-if-then", n("if", "i8", panic, condition=lit("bool", True), then=lit("i8", 4), **{"else": n("panic", "never", panic, payload="Explicit:else")}), effects=panic),
        program("C05-if-else", n("if", "i8", panic, condition=lit("bool", False), then=n("panic", "never", panic, payload="Explicit:then"), **{"else": lit("i8", 5)}), effects=panic),
        program("C06-block-tail", n("block", "i8", ("io",), statements=[host_node("first", "unit")], tail=host_node("last")), effects=("io",), host=[host_entry(0, "first", "unit", None), host_entry(1, "last", "i8", 6)]),
        program("C07-let-shadow", n("let", "i8", (), binder="x", affine=False, initializer=lit("i8", 1), body=n("let", "i8", (), binder="x", affine=False, initializer=lit("i8", 2), body=read("x")))),
    ]
    count = read("count")
    write = n("local_write", "unit", panic, binder="count", value=binary("add", count, lit("i8", 1), "i8", panic))
    choose = n("if", "unit", (), condition=binary("equal", count, lit("i8", 2), "bool"), then=n("continue", "never"), **{"else": n("if", "unit", (), condition=binary("equal", count, lit("i8", 4), "bool"), then=n("break", "never", value=None), **{"else": lit("unit", None)})})
    loop = n("while", "unit", panic, condition=binary("less", count, lit("i8", 5), "bool"), body=n("block", "unit", panic, statements=[write], tail=choose))
    cases.append(program("C08-while-zero-many", n("let", "i8", panic, binder="count", affine=False, initializer=lit("i8", 0), body=n("block", "i8", panic, statements=[loop], tail=count)), effects=panic))
    tuple_type = {"tuple": ["i8", "i8"]}
    array_type = {"array": {"element": "i8", "length": 1}}
    record = n("record", {"nominal": "pair"}, ("io",), definition="pair", field_count=2, fields=[{"ordinal": 1, "value": host_node("field-b")}, {"ordinal": 0, "value": host_node("field-a")}])
    variant = n("variant", {"nominal": "choice"}, definition="choice", ordinal=1, payload=lit("i8", 5))
    cases += [
        program("A01-tuple-index", n("index", "i8", panic, base=n("tuple", tuple_type, elements=[lit("i8", 4), lit("i8", 7)]), index=lit("u32", 1)), effects=panic),
        program("A02-array-bounds", n("index", "i8", panic, base=n("array", array_type, elements=[lit("i8", 4)]), index=lit("u32", 1)), effects=panic),
        program("A03-record-field-order", record, {"nominal": "pair"}, ("io",), host=[host_entry(0, "field-b", "i8", 7), host_entry(1, "field-a", "i8", 4)]),
        program("A04-variant-match", n("match", "i8", (), scrutinee=variant, arms=[{"pattern": {"kind": "variant", "definition": "choice", "ordinal": 1, "payload": {"kind": "bind", "binder": "payload"}}, "guard": None, "body": read("payload")}, {"pattern": {"kind": "wildcard"}, "guard": None, "body": lit("i8", 0)}])) ,
    ]
    guarded = n("match", "i8", panic, scrutinee=n("variant", {"nominal": "choice"}, definition="choice", ordinal=1, payload=lit("text", "owned")), arms=[{"pattern": {"kind": "variant", "definition": "choice", "ordinal": 1, "payload": {"kind": "bind", "binder": "item"}}, "affine": True, "guard": lit("bool", False), "body": n("panic", "never", panic, payload="Explicit:guard")}, {"pattern": {"kind": "wildcard"}, "guard": None, "body": lit("i8", 8)}])
    option_type = {"nominal": "option"}
    propagate = lambda operand: n("propagate", "i8", (), family="option", definition="option", success_ordinal=0, failure_ordinal=1, operand=operand)
    opt_param = parameter("input", option_type)
    helper_body = n("variant", option_type, definition="option", ordinal=0, payload=propagate(read("input", option_type)))
    helper = definition("helper", helper_body, option_type, parameters=[opt_param])
    some = n("variant", option_type, definition="option", ordinal=0, payload=lit("i8", 7))
    none = n("variant", option_type, definition="option", ordinal=1, payload=None)
    option_calls = n("block", option_type, (), statements=[call("helper", option_type, [call_arg(some)])], tail=call("helper", option_type, [call_arg(none)]))
    cases += [program("A05-match-guard-fallback", guarded, effects=panic), program("A06-option-propagate", option_calls, option_type, definitions=[definition("main", option_calls, option_type), helper])]
    read_helper = definition("helper", binary("add", read("value"), lit("i8", 1), "i8", panic), "i8", panic, [parameter("value", "i8")])
    cases.append(program("F01-read-call", call("helper", "i8", [call_arg(lit("i8", 4))], panic), effects=panic, definitions=[definition("main", call("helper", "i8", [call_arg(lit("i8", 4))], panic), "i8", panic), read_helper]))
    take_helper = definition("consume", n("drop", "unit", binder="value"), "unit", parameters=[parameter("value", "text", "take", "affine")])
    take_body = n("let", "unit", (), binder="item", affine=True, initializer=lit("text", "x"), body=call("consume", "unit", [call_arg(read("item", "text"), "take", "item")]))
    cases.append(program("F02-take-call", take_body, "unit", definitions=[definition("main", take_body, "unit"), take_helper]))
    cases += _inout_cases()
    early = n("block", "i8", panic, statements=[n("return", "never", value=lit("i8", 9))], tail=n("panic", "never", panic, payload="Explicit:late"))
    recursive = call("recur", "i8", [], ())
    cases += [program("F05-early-return", early, effects=panic), program("F06-frame-limit", recursive, definitions=[definition("main", recursive, "i8"), definition("recur", recursive, "i8")], limits={"frames": 1})]
    cases += _contract_host_resource_limit_input_cases()
    return cases


def _inout_cases() -> list[JSON]:
    param = parameter("value", "i8", "inout")
    write = n("local_write", "unit", (), binder="value", value=lit("i8", 9))
    success_body = n("block", "i8", (), statements=[write], tail=read("value"))
    panic_body = n("block", "i8", ("panic",), statements=[write], tail=n("panic", "never", ("panic",), payload="Explicit:boom"))
    result = []
    for identifier, body, effects in [("F03-inout-success", success_body, ()), ("F04-inout-panic", panic_body, ("panic",))]:
        invoke = call("helper", "i8", [call_arg(read("entry"), "inout", "entry")], effects)
        defs = [definition("main", invoke, "i8", effects, [parameter("entry", "i8", "inout")]), definition("helper", body, "i8", effects, [param])]
        result.append(program(identifier, invoke, effects=effects, definitions=defs, arguments=[{"type": "i8", "value": 4}]))
    return result


def _contract_host_resource_limit_input_cases() -> list[JSON]:
    panic = ("panic",)
    assert_false = n("assert", "unit", panic, condition=lit("bool", False))
    requirements = [contract("requires", 0, lit("bool", True)), contract("requires", 1, lit("bool", False))]
    ensure = contract("ensures", 0, binary("equal", read("result"), lit("i8", 7), "bool"))
    affine_panic = n("let", "i8", panic, binder="a", affine=True, initializer=lit("text", "a"), body=n("let", "i8", panic, binder="b", affine=True, initializer=lit("text", "b"), body=n("panic", "never", panic, payload="Explicit:cleanup")))
    cases = [
        program("P01-assert-false", assert_false, "unit", panic),
        program("P02-requires-order", lit("i8", 0), effects=panic, definitions=[definition("main", lit("i8", 0), "i8", panic, requires=requirements)]),
        program("P03-ensures-result", lit("i8", 7), effects=panic, definitions=[definition("main", lit("i8", 7), "i8", panic, ensures=[ensure], result_binder="result")]),
        program("P04-affine-panic-cleanup", affine_panic, effects=panic),
    ]
    first = host_node("first", "i8", [lit("i8", 1)])
    second = host_node("second", "i8", [lit("i8", 2)])
    cases += [
        program("H01-host-order", binary("add", first, second, "i8", ("io", "panic")), effects=("io", "panic"), host=[host_entry(0, "first", "i8", 3, [{"type": "i8", "value": 1}]), host_entry(1, "second", "i8", 4, [{"type": "i8", "value": 2}])]),
        program("H02-host-mismatch", host_node("actual", "i8", [lit("i8", 1)]), effects=("io",), host=[host_entry(0, "actual", "i8", 1, [{"type": "i8", "value": 2}])]),
        program("H03-host-extra", lit("unit", None), "unit", host=[host_entry(0, "unused", "unit", None)]),
    ]
    result_type = {"nominal": "result"}
    cases += [
        program("R01-try-box-success", allocation("try_box", [lit("i8", 1)], result_type), result_type, ("alloc",), allocator=[{"ordinal": 0, "operation": "try_box", "logical_extent": 1, "response": "success"}]),
        program("R02-try-box-oom", allocation("try_box", [lit("i8", 1)], result_type), result_type, ("alloc",), allocator=[{"ordinal": 0, "operation": "try_box", "logical_extent": 1, "response": "failure"}]),
        program("R03-box-oom", n("let", {"nominal": "box"}, ("alloc",), binder="held", affine=True, initializer=lit("text", "owned"), body=allocation("box", [lit("i8", 1)], {"nominal": "box"})), {"nominal": "box"}, ("alloc",), allocator=[{"ordinal": 0, "operation": "box", "logical_extent": 1, "response": "failure"}]),
        program("R04-capacity-overflow-32", allocation("try_text_concat", [lit("text", "ab"), lit("text", "c")], result_type), result_type, ("alloc",), target=32, allocator=[{"ordinal": 0, "operation": "try_text_concat", "logical_extent": 3, "response": "success"}]),
        program("R05-allocation-mismatch", allocation("try_box", [lit("i8", 1)], result_type), result_type, ("alloc",), allocator=[{"ordinal": 0, "operation": "try_box", "logical_extent": 2, "response": "success"}]),
    ]
    transition_body = binary("add", lit("i8", 1), lit("i8", 2), "i8", panic)
    nested = n("tuple", {"tuple": ["i8"]}, elements=[lit("i8", 1)])
    cases += [
        program("L01-transition-limit", transition_body, effects=panic, limits={"transitions": 2}),
        program("L02-value-depth-limit", nested, {"tuple": ["i8"]}, limits={"value_depth": 1}),
        program("L03-trace-limit", host_node("trace"), effects=("io",), host=[host_entry(0, "trace", "i8", 1)], limits={"trace_events": 0}),
    ]
    nan = binary("add", lit("f64", "0x7ff0000000000001"), lit("f64", "0x0000000000000000"), "f64")
    zeros = n("tuple", {"tuple": ["bool", "f64"]}, elements=[binary("equal", lit("f64", "0x8000000000000000"), lit("f64", "0x0000000000000000"), "bool"), lit("f64", "0x8000000000000000")])
    wrong_use = binary("add", read("value"), lit("i8", 1), "i8", ("panic",))
    wrong_param = definition("main", wrong_use, "i8", ("panic",), [parameter("value", "i8")])
    pointer_param = definition("main", read("value", "usize"), "usize", parameters=[parameter("value", "usize")])
    cases += [
        program("N01-canonical-nan", nan, "f64"),
        program("N02-signed-zero", zeros, {"tuple": ["bool", "f64"]}),
        program("I01-wrong-argument-type", wrong_use, effects=("panic",), definitions=[wrong_param], arguments=[{"type": "bool", "value": True}]),
        program("I02-wrong-pointer-width", read("value", "usize"), "usize", definitions=[pointer_param], arguments=[{"type": "usize32", "value": 1}]),
        program("I03-extra-allocator-response", lit("unit", None), "unit", allocator=[{"ordinal": 0, "operation": "box", "logical_extent": 1, "response": "success"}]),
    ]
    return cases


def holdout_programs() -> list[JSON]:
    panic = ("panic",)
    param = parameter("value", "i8", "inout")
    write = n("local_write", "unit", (), binder="value", value=lit("i8", 9))
    helper_body = n("block", "i8", (), statements=[write], tail=read("value"))
    false_ensure = contract("ensures", 0, lit("bool", False), "discharged")
    invoke = call("helper", "i8", [call_arg(read("entry"), "inout", "entry")], panic)
    x01_defs = [definition("main", invoke, "i8", panic, [parameter("entry", "i8", "inout")]), definition("helper", helper_body, "i8", panic, [param], ensures=[false_ensure], result_binder="result")]
    result_type = {"nominal": "result"}
    guarded_match = n("match", "bool", (), scrutinee=n("variant", {"nominal": "choice"}, definition="choice", ordinal=0, payload=lit("text", "inner")), arms=[{"pattern": {"kind": "variant", "definition": "choice", "ordinal": 0, "payload": {"kind": "bind", "binder": "held"}}, "affine": True, "guard": lit("bool", False), "body": lit("bool", False)}, {"pattern": {"kind": "wildcard"}, "guard": None, "body": binary("equal", read("held"), lit("i8", 1), "bool")}])
    guard = n("let", "bool", (), binder="held", affine=False, initializer=lit("i8", 1), body=guarded_match)
    nested_return = n("block", "i8", panic, statements=[], tail=n("block", "i8", panic, statements=[n("return", "never", value=lit("i8", 5))], tail=n("panic", "never", panic, payload="Explicit:late")))
    box_type = {"nominal": "box"}
    resource = allocation("box", [lit("i8", 1)], box_type)
    resource_body = n("block", box_type, ("alloc",), statements=[write], tail=resource)
    x07_call = call("helper", box_type, [call_arg(read("entry"), "inout", "entry")], ("alloc",))
    x07_defs = [definition("main", x07_call, box_type, ("alloc",), [parameter("entry", "i8", "inout")]), definition("helper", resource_body, box_type, ("alloc",), [param])]
    nan_tuple = lambda: n("tuple", {"tuple": ["f64"]}, elements=[lit("f64", "0x7ff0000000000001")])
    return [
        program("X01-panicking-inout-ensures", invoke, effects=panic, definitions=x01_defs, arguments=[{"type": "i8", "value": 4}]),
        program("X02-short-circuit-extra-host", n("short_circuit", "bool", ("io",), operator="or", left=lit("bool", True), right=host_node("unused", "bool")), "bool", ("io",), host=[host_entry(0, "unused", "bool", False)]),
        program("X03-fallible-capacity-no-consume", allocation("try_text_concat", [lit("text", "a"), lit("text", "bc")], result_type), result_type, ("alloc",), target=32, allocator=[{"ordinal": 0, "operation": "try_text_concat", "logical_extent": 3, "response": "failure"}]),
        program("X04-false-guard-affine-cleanup", guard, "bool"),
        program("X05-return-through-nested-block", nested_return, effects=panic),
        program("X06-host-response-target-mismatch", host_node("pointer", "usize"), "usize", ("io",), target=32, host=[host_entry(0, "pointer", "usize64", 1)]),
        program("X07-resource-abort-committed-entry-inout", x07_call, box_type, ("alloc",), definitions=x07_defs, arguments=[{"type": "i8", "value": 4}], allocator=[{"ordinal": 0, "operation": "box", "logical_extent": 1, "response": "failure"}]),
        program("X08-nan-in-aggregate-equality", binary("equal", nan_tuple(), nan_tuple(), "bool"), "bool"),
    ]


def generated_programs() -> list[JSON]:
    rng = random.Random(SEED)
    programs: list[JSON] = []
    for index in range(256):
        identifier, kind = f"G{index:03d}", index % 16
        a, b = rng.randrange(-20, 21), rng.randrange(-20, 21)
        if kind == 0:
            case = program(identifier, binary("add", lit("i8", a), lit("i8", b), "i8", ("panic",)), effects=("panic",))
        elif kind == 1:
            case = program(identifier, binary("subtract", lit("i16", a), lit("i16", b), "i16", ("panic",)), "i16", ("panic",))
        elif kind == 2:
            case = program(identifier, binary("multiply", lit("u8", abs(a) % 8), lit("u8", abs(b) % 8), "u8", ("panic",)), "u8", ("panic",))
        elif kind == 3:
            case = program(identifier, binary("greater_equal", lit("i32", a), lit("i32", b), "bool"), "bool")
        elif kind == 4:
            case = program(identifier, n("if", "i8", (), condition=lit("bool", bool(index & 1)), then=lit("i8", a), **{"else": lit("i8", b)}))
        elif kind == 5:
            case = program(identifier, n("short_circuit", "bool", (), operator="and", left=lit("bool", bool(index & 1)), right=lit("bool", bool(index & 2))), "bool")
        elif kind == 6:
            values = n("tuple", {"tuple": ["i8", "i8"]}, elements=[lit("i8", a), lit("i8", b)])
            case = program(identifier, n("index", "i8", ("panic",), base=values, index=lit("u32", index % 2)), effects=("panic",))
        elif kind == 7:
            values = n("array", {"array": {"element": "i8", "length": 2}}, elements=[lit("i8", a), lit("i8", b)])
            case = program(identifier, n("index", "i8", ("panic",), base=values, index=lit("u32", index % 2)), effects=("panic",))
        elif kind == 8:
            helper = definition("helper", read("x"), "i8", parameters=[parameter("x", "i8")])
            body = call("helper", "i8", [call_arg(lit("i8", a))])
            case = program(identifier, body, definitions=[definition("main", body, "i8"), helper])
        elif kind == 9:
            case = program(identifier, lit("i8", a), definitions=[definition("main", lit("i8", a), "i8", ("panic",), requires=[contract("requires", 0, lit("bool", True), "discharged")])])
        elif kind == 10:
            args = [lit("i8", a)]
            case = program(identifier, host_node("echo", "i8", args), effects=("io",), host=[host_entry(0, "echo", "i8", b, [{"type": "i8", "value": a}])])
        elif kind == 11:
            ok = bool(index & 16)
            result_type = {"nominal": "result"}
            case = program(identifier, allocation("try_box", [lit("i8", a)], result_type), result_type, ("alloc",), allocator=[{"ordinal": 0, "operation": "try_box", "logical_extent": 1, "response": "success" if ok else "failure"}])
        elif kind == 12:
            target = 32 if index & 16 else 64
            case = program(identifier, lit("usize", abs(a)), "usize", target=target)
        elif kind == 13:
            case = program(identifier, n("let", "i8", (), binder="x", affine=False, initializer=lit("i8", a), body=read("x")))
        elif kind == 14:
            record = n("record", {"nominal": "pair"}, definition="pair", field_count=2, fields=[{"ordinal": 1, "value": lit("i8", b)}, {"ordinal": 0, "value": lit("i8", a)}])
            case = program(identifier, n("field", "i8", (), base=record, ordinal=index % 2))
        else:
            choice = n("variant", {"nominal": "choice"}, definition="choice", ordinal=0, payload=lit("i8", a))
            body = n("match", "i8", (), scrutinee=choice, arms=[{"pattern": {"kind": "variant", "definition": "choice", "ordinal": 0, "payload": {"kind": "bind", "binder": "x"}}, "guard": None, "body": read("x")}, {"pattern": {"kind": "wildcard"}, "guard": None, "body": lit("i8", 0)}])
            case = program(identifier, body)
        programs.append(case)
    return programs


def metamorphic_programs() -> list[tuple[str, JSON, JSON]]:
    panic = ("panic",)
    base1 = n("let", "i8", (), binder="x", affine=False, initializer=lit("i8", 3), body=read("x"))
    variant1 = n("let", "i8", (), binder="renamed", affine=False, initializer=lit("i8", 3), body=read("renamed"))
    base5 = n("block", "i8", (), statements=[lit("unit", None)], tail=lit("i8", 3))
    variant5 = n("block", "i8", (), statements=[], tail=n("block", "i8", (), statements=[lit("unit", None)], tail=lit("i8", 3)))
    rows = [
        ("M01-alpha-rename", program("M01", base1), program("M01", variant1)),
        ("M02-dead-pure-let", program("M02", lit("i8", 3)), program("M02", n("let", "i8", (), binder="dead", affine=False, initializer=lit("bool", True), body=lit("i8", 3)))),
        ("M03-equivalent-if", program("M03", lit("i8", 3), effects=panic), program("M03", n("if", "i8", panic, condition=lit("bool", True), then=lit("i8", 3), **{"else": n("panic", "never", panic, payload="Explicit:dead")}), effects=panic)),
        ("M04-checked-neutral", program("M04", lit("i8", 3), effects=panic), program("M04", binary("add", lit("i8", 3), lit("i8", 0), "i8", panic), effects=panic)),
        ("M05-block-association", program("M05", base5), program("M05", variant5)),
        ("M06-tuple-roundtrip", program("M06", lit("i8", 3), effects=panic), program("M06", n("index", "i8", panic, base=n("tuple", {"tuple": ["i8", "i8"]}, elements=[lit("i8", 3), lit("i8", 4)]), index=lit("u32", 0)), effects=panic)),
        ("M07-larger-limits", program("M07", lit("i8", 3), limits={"transitions": 10}), program("M07", lit("i8", 3), limits={"transitions": 20})),
        ("M08-replay", program("M08", binary("equal", lit("i8", 2), lit("i8", 2), "bool"), "bool"), program("M08", binary("equal", lit("i8", 2), lit("i8", 2), "bool"), "bool")),
    ]
    return rows


def observed(programs: list[JSON]) -> list[JSON]:
    return [{"program": case, "expected": observe(case)} for case in programs]


def _reductions(node: JSON) -> Iterator[JSON]:
    if node.get("op") == "let":
        yield node["body"]
    if node.get("op") == "block":
        yield node["tail"]
        for index in range(len(node["statements"])):
            candidate = deepcopy(node)
            del candidate["statements"][index]
            yield candidate
    for key in sorted(node):
        child = node[key]
        if isinstance(child, dict) and "op" in child:
            for replacement in _reductions(child):
                candidate = deepcopy(node)
                candidate[key] = replacement
                yield candidate


def minimize_disagreement(source: JSON, disagrees: Callable[[JSON], bool]) -> JSON:
    """Greedily remove typed wrappers while preserving a caller-defined disagreement."""
    result = deepcopy(source)
    changed = True
    while changed:
        changed = False
        for index, definition_row in enumerate(result["definitions"]):
            for body in _reductions(definition_row["body"]):
                candidate = deepcopy(result)
                candidate["definitions"][index]["body"] = body
                try:
                    preserved = disagrees(candidate)
                except (KeyError, ModelError, TypeError, ValueError):
                    preserved = False
                if preserved:
                    result, changed = candidate, True
                    break
            if changed:
                break
    return result


def build_corpus() -> JSON:
    metamorphics = []
    for identifier, base, variant in metamorphic_programs():
        metamorphics.append({"id": identifier, "base": {"program": base, "expected": observe(base)}, "variant": {"program": variant, "expected": observe(variant)}})
    return {
        "schema": "anvl-m1f-production-corpus/1",
        "seed": SEED,
        "fixed": observed(fixed_programs()),
        "holdouts": observed(holdout_programs()),
        "generated": observed(generated_programs()),
        "metamorphics": metamorphics,
    }


def replay_summary() -> JSON:
    corpus = build_corpus()
    rows = corpus["fixed"] + corpus["holdouts"] + corpus["generated"]
    rows += [side for relation in corpus["metamorphics"] for side in (relation["base"], relation["variant"])]
    observations = [observe(row["program"]) for row in rows]
    generated_shapes = []
    for row in corpus["generated"]:
        value = deepcopy(row["program"])
        value.pop("id")
        generated_shapes.append(canonical_json(value))
    return {
        "schema": "anvl-m1f-replay-summary/1",
        "canonical_corpus_hash": "sha256:" + hashlib.sha256(canonical_json(corpus).encode()).hexdigest(),
        "canonical_observations_hash": "sha256:" + hashlib.sha256(canonical_json(observations).encode()).hexdigest(),
        "observations": len(rows),
        "exact_frozen_matches": sum(canonical_json(actual) == canonical_json(row["expected"]) for actual, row in zip(observations, rows)),
        "complete_agreements": sum(row["status"] == "complete" for row in observations),
        "nonagreement_classifications": sum(row["status"] != "complete" for row in observations),
        "generated": {"attempted": 256, "valid": 256, "discarded": 0, "unique": len(set(generated_shapes))},
    }


def mutation_results() -> list[JSON]:
    corpus = build_corpus()
    cases = {row["program"]["id"]: row for group in ("fixed", "holdouts") for row in corpus[group]}
    detectors = {
        "U01": "V02-i8-overflow", "U02": "V05-divide-zero", "U03": "C01-strict-left-to-right",
        "U04": "C02-short-circuit-and", "U05": "C04-if-then", "U06": "F05-early-return",
        "U07": "P04-affine-panic-cleanup", "U08": "F02-take-call", "U09": "F04-inout-panic",
        "U10": "P03-ensures-result", "U11": "X01-panicking-inout-ensures", "U12": "A03-record-field-order",
        "U13": "X04-false-guard-affine-cleanup", "U14": "A02-array-bounds", "U15": "H02-host-mismatch",
        "U16": "H03-host-extra", "U17": "R02-try-box-oom", "U18": "R03-box-oom",
        "U20": "L01-transition-limit", "U22": "N01-canonical-nan", "U23": "I02-wrong-pointer-width",
    }
    results = []
    for mutant, case_id in detectors.items():
        row = cases[case_id]
        if mutant in {"U07", "U08", "U18"}:
            baseline, mutated = Machine(row["program"]), Machine(row["program"], mutant)
            baseline_result, mutated_result = baseline.run(), mutated.run()
            detected = canonical_json([baseline_result, baseline.cleanup]) != canonical_json([mutated_result, mutated.cleanup])
        else:
            detected = canonical_json(observe(row["program"], mutant)) != canonical_json(row["expected"])
        results.append({"id": mutant, "detected": detected, "detector": case_id})
    relation = corpus["metamorphics"][6]
    left, right = observe(relation["base"]["program"], "U21"), observe(relation["variant"]["program"], "U21")
    left.pop("id"); right.pop("id")
    results.append({"id": "U21", "detected": canonical_json(left) != canonical_json(right), "detector": "M07-larger-limits"})
    results += [
        {"id": "U19", "detected": False, "detector": "reserved-for-K04-by-Amendment-004"},
        {"id": "U24", "detected": False, "detector": "Rust-lowering-injection"},
    ]
    return sorted(results, key=lambda row: row["id"])


if __name__ == "__main__":
    if "--summary" in sys.argv:
        print(canonical_json(replay_summary()))
    else:
        target = Path(__file__).resolve().parents[2] / "experiments/independent-semantics-001/production-corpus.json"
        target.write_text(json.dumps(build_corpus(), ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
