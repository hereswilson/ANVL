#!/usr/bin/env python3
"""Small trusted checker for the retained M1F K04 balance certificate."""

from __future__ import annotations

import hashlib
import json
from typing import Any

from semantics.independent.m1f_model import symbolic_capacity_witness


JSON = dict[str, Any]


def _digest(value: JSON) -> str:
    encoded = json.dumps(value, ensure_ascii=False, separators=(",", ":"), sort_keys=True).encode()
    return "sha256:" + hashlib.sha256(encoded).hexdigest()


def produce_capacity_certificate(left: int, right: int, target_width: int, *, consume_before_check: bool = False) -> JSON:
    witness = symbolic_capacity_witness(left, right, target_width)
    core = {
        "schema": "anvl-m1f-capacity-balance-certificate/1",
        "operation": "try_text_concat",
        "target_width": target_width,
        "logical_lengths": [left, right],
        "checked_sum": witness["checked_sum"],
        "capacity": witness["capacity"],
        "allocator_cursor": {"before": 0, "after": 1 if consume_before_check else witness["allocator_delta"]},
    }
    return {**core, "claim_hash": _digest(core)}


def check_capacity_certificate(certificate: JSON) -> bool:
    try:
        core = {key: value for key, value in certificate.items() if key != "claim_hash"}
        if set(certificate) != {"schema", "operation", "target_width", "logical_lengths", "checked_sum", "capacity", "allocator_cursor", "claim_hash"} or certificate["claim_hash"] != _digest(core):
            return False
        left, right = certificate["logical_lengths"]
        width, total = certificate["target_width"], certificate["checked_sum"]
        if certificate["schema"] != "anvl-m1f-capacity-balance-certificate/1" or certificate["operation"] != "try_text_concat" or width not in {32, 64}:
            return False
        if any(isinstance(value, bool) or not isinstance(value, int) or value < 0 for value in (left, right, total)) or total != left + right or total > (1 << 64) - 1:
            return False
        overflow = total > (1 << width) - 1
        cursor = certificate["allocator_cursor"]
        if type(cursor) is not dict or any(type(cursor[field]) is not int for field in ("before", "after")):
            return False
        return certificate["capacity"] == ("overflow" if overflow else "fits") and cursor == {"before": 0, "after": 0 if overflow else 1}
    except (KeyError, TypeError, ValueError):
        return False
