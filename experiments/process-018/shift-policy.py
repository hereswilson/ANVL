"""LR14 proposal-only policy comparison; run with Python 3 (stdlib only).

No compiler is invoked. The literal oracle below is frozen before candidates.
Columns: usize W32/W64, checked-integer W32/W64, bounded W32/W64.
Tokens: vN=value, p=InvalidShift, tU/tB=required usize/bounded type,
tI=noninteger, l=literal range, c=construction range, x=usize conversion range.
The bounded candidate is hypothetical Count<left-width>, not ANVL syntax.
"""

import hashlib
import json
from pathlib import Path
import sys


# Hand-derived before implementation. No candidate computes these expectations.
# id, left type/value, operator, count type/values, explicit adaptation, oracle
CASES = [
    ("literal-zero", "u8", 1, "<<", "literal", (0,), False, "v1 v1 v1 v1 v1 v1"),
    ("literal-last", "u8", 1, "<<", "literal", (7,), False, "v128 v128 v128 v128 v128 v128"),
    ("literal-width", "u8", 1, "<<", "literal", (8,), False, "p p p p l l"),
    ("literal-negative", "u8", 1, "<<", "literal", (-1,), False, "l l l l l l"),
    ("literal-large", "u8", 1, "<<", "literal", (4294967296,), False, "l p l p l l"),
    ("usize-zero", "u8", 1, "<<", "usize", (0,), False, "v1 v1 v1 v1 tB tB"),
    ("usize-last", "u8", 1, "<<", "usize", (7,), False, "v128 v128 v128 v128 tB tB"),
    ("usize-width", "u8", 1, "<<", "usize", (8,), False, "p p p p tB tB"),
    ("u8-last", "u8", 1, "<<", "u8", (7,), False, "tU tU v128 v128 tB tB"),
    ("i32-zero", "u8", 1, "<<", "i32", (0,), False, "tU tU v1 v1 tB tB"),
    ("i32-last", "u8", 1, "<<", "i32", (7,), False, "tU tU v128 v128 tB tB"),
    ("i32-width", "u8", 1, "<<", "i32", (8,), False, "tU tU p p tB tB"),
    ("i32-negative", "u8", 1, "<<", "i32", (-1,), False, "tU tU p p tB tB"),
    ("u64-large", "u8", 1, "<<", "u64", (4294967296,), False, "tU tU p p tB tB"),
    ("u128-large", "u8", 1, "<<", "u128", (18446744073709551616,), False, "tU tU p p tB tB"),
    ("signed-right", "i8", -128, ">>", "literal", (7,), False, "v-1 v-1 v-1 v-1 v-1 v-1"),
    ("unsigned-right", "u8", 128, ">>", "literal", (7,), False, "v1 v1 v1 v1 v1 v1"),
    ("u32-last", "u32", 1, "<<", "literal", (31,), False, "v2147483648 v2147483648 v2147483648 v2147483648 v2147483648 v2147483648"),
    ("u64-last", "u64", 1, "<<", "literal", (63,), False, "v9223372036854775808 v9223372036854775808 v9223372036854775808 v9223372036854775808 v9223372036854775808 v9223372036854775808"),
    ("u128-last", "u128", 0, ">>", "literal", (127,), False, "v0 v0 v0 v0 v0 v0"),
    ("u128-width", "u128", 0, ">>", "literal", (128,), False, "p p p p l l"),
    ("target-left", "usize", 1, "<<", "literal", (32,), False, "p v4294967296 p v4294967296 l v4294967296"),
    ("target-left-last", "usize", 1, "<<", "literal", (63,), False, "p v9223372036854775808 p v9223372036854775808 l v9223372036854775808"),
    ("bool-count", "u8", 1, "<<", "bool", (1,), False, "tI tI tI tI tI tI"),
    ("float-count", "u8", 1, "<<", "f32", (1,), False, "tI tI tI tI tI tI"),
    ("loop-usize", "u8", 1, "<<", "usize", (0, 1, 2, 3, 4, 5, 6, 7), False, "v1,2,4,8,16,32,64,128 v1,2,4,8,16,32,64,128 v1,2,4,8,16,32,64,128 v1,2,4,8,16,32,64,128 tB tB"),
    ("loop-i32", "u8", 1, "<<", "i32", (0, 1, 2, 3, 4, 5, 6, 7), False, "tU tU v1,2,4,8,16,32,64,128 v1,2,4,8,16,32,64,128 tB tB"),
    ("loop-u8", "u8", 1, "<<", "u8", (0, 1, 2, 3, 4, 5, 6, 7), False, "tU tU v1,2,4,8,16,32,64,128 v1,2,4,8,16,32,64,128 tB tB"),
    ("adapt-i32-last", "u8", 1, "<<", "i32", (7,), True, "v128 v128 v128 v128 v128 v128"),
    ("adapt-i32-negative", "u8", 1, "<<", "i32", (-1,), True, "x x p p c c"),
    ("adapt-i32-width", "u8", 1, "<<", "i32", (8,), True, "p p p p c c"),
    ("adapt-u64-large", "u8", 1, "<<", "u64", (4294967296,), True, "x p p p c c"),
    ("adapt-u128-large", "u8", 1, "<<", "u128", (18446744073709551616,), True, "x x p p c c"),
    ("adapt-usize-width", "u8", 1, "<<", "usize", (8,), True, "p p p p c c"),
    ("adapt-loop-i32", "u8", 1, "<<", "i32", (0, 1, 2, 3, 4, 5, 6, 7), True, "v1,2,4,8,16,32,64,128 v1,2,4,8,16,32,64,128 v1,2,4,8,16,32,64,128 v1,2,4,8,16,32,64,128 v1,2,4,8,16,32,64,128 v1,2,4,8,16,32,64,128"),
]

ORACLE_SHA256 = "0edf7562399380740314eee5fd2d1e82b72f6c2230d760cdd311e3745cb36f3b"
POLICIES = ("exact_usize", "checked_integer", "bounded_unsigned")
INTEGER_TYPES = {"usize", "i8", "i16", "i32", "i64", "i128", "u8", "u16", "u32", "u64", "u128"}


def candidate(case, policy, target, fault=""):
    _, left_type, left, operator, count_type, counts, adapt, _ = case
    width = target if left_type == "usize" else int(left_type[1:])
    if fault == "left_width_uses_target":
        width = target
    if count_type != "literal" and count_type not in INTEGER_TYPES:
        return "tI"
    if policy == "exact_usize" and count_type not in ("usize", "literal"):
        if not adapt and fault != "implicit_usize":
            return "tU"
        if adapt and any(not 0 <= n < 2**target for n in counts):
            return "x"
    if policy == "checked_integer" and fault == "reject_signed" and count_type.startswith("i"):
        return "tU"
    if policy == "bounded_unsigned":
        if count_type != "literal" and not adapt and fault != "implicit_bounded":
            return "tB"
        if fault != "defer_bounded_range" and any(not 0 <= n < width for n in counts):
            return "l" if count_type == "literal" else "c"
    if count_type == "literal" and policy != "bounded_unsigned":
        if any(not 0 <= n < 2**target for n in counts):
            return "l"
    values = []
    for count in counts:
        if fault == "truncate_before_check" and policy == "checked_integer":
            count %= 2**target
        if fault == "absolute_signed_count" and policy == "checked_integer":
            count = abs(count)
        if count < 0 or count >= width + (fault == "allow_width"):
            return "l" if fault == "wrong_failure_phase" else "p"
        operand = left % 2**width if fault == "logical_signed_right" else left
        values.append(operand << count if operator == "<<" else operand >> count)
    # ponytail: safe-value corpus only; no overflow or left-shift bit-loss policy modeled.
    return "v" + ",".join(map(str, values))


def observations(fault=""):
    rows = []
    for case in CASES:
        for index, (policy, target) in enumerate((p, w) for p in POLICIES for w in (32, 64)):
            actual = candidate(case, policy, target, fault)
            rows.append((case[0], policy, target, case[-1].split()[index], actual))
    return rows


def report():
    oracle = hashlib.sha256(json.dumps(CASES, separators=(",", ":")).encode()).hexdigest()
    assert oracle == ORACLE_SHA256, "frozen hand-derived oracle changed"
    rows = observations()
    assert all(expected == actual for _, _, _, expected, actual in rows), [r for r in rows if r[3] != r[4]]
    faults = ("implicit_usize", "reject_signed", "implicit_bounded", "defer_bounded_range",
              "truncate_before_check", "absolute_signed_count", "left_width_uses_target",
              "allow_width", "wrong_failure_phase", "logical_signed_right")
    rejected = []
    for fault in faults:
        mismatches = [r for r in observations(fault) if r[3] != r[4]]
        assert mismatches, f"oracle did not reject fault: {fault}"
        case, policy, target, expected, actual = mismatches[0]
        rejected.append(dict(fault=fault, case=case, policy=policy, target=target, expected=expected, actual=actual))
    direct_ids = {c[0] for c in CASES if not c[6]}
    totals = {}
    for policy in POLICIES:
        outcomes = [r[4] for r in rows if r[1] == policy and r[0] in direct_ids]
        totals[policy] = dict(target_case_pairs=len(outcomes), values=sum(v.startswith("v") for v in outcomes),
                              invalid_shift=outcomes.count("p"), literal_range=outcomes.count("l"),
                              noninteger=outcomes.count("tI"), conversion_sites=sum(v in ("tU", "tB") for v in outcomes))
    root = Path(__file__).resolve().parents[2]
    paths = ("spec/operators.json", "spec/rules.json", "experiments/operator-typing-001/holdouts.json",
             "experiments/constant-engine-001/holdouts.json", "experiments/process-018/shift-policy.py")
    return dict(schema="anvl-lr14-policy-comparison/1", recorded_on="2026-09-26",
                status="bounded_model_passed_no_policy_selected", oracle_sha256=oracle,
                input_sha256={p: hashlib.sha256((root / p).read_bytes()).hexdigest() for p in paths},
                cases=len(CASES), target_widths=[32, 64], checked_outcomes=len(rows),
                direct_totals=totals, result_columns=[f"{p}_W{w}" for p in POLICIES for w in (32, 64)],
                outcomes={c[0]: [r[4] for r in rows if r[0] == c[0]] for c in CASES}, faults_rejected=rejected,
                limitations=["Hand-derived visible single-author oracle; not an independent review or proof.",
                             "Models types/counts only; not compiler, native target, timing, usability or production TDD evidence.",
                             "Integer candidate retains usize literal context; all typed integer counts checked directly.",
                             "Bounded Count<left-width> and checked construction are hypothetical, not current ANVL syntax.",
                             "Conversion sites count direct input sites per target, not executed casts or measured effort.",
                             "Loops are explicit count sequences, not parsed/executed ANVL loops; construction occurs per use.",
                             "No constant K6103 mapping, effect ordering, count reuse, overflow or left-shift bit loss is tested."])


if __name__ == "__main__":
    result = report()
    if sys.argv[1:] == ["--check"]:
        retained = Path(__file__).with_name("shift-policy-results.json")
        assert json.loads(retained.read_text(encoding="utf-8")) == result, "retained result drift"
        print(f"PASS: {result['checked_outcomes']} outcomes; {len(result['faults_rejected'])} faults rejected; retained result exact")
    else:
        assert not sys.argv[1:], "usage: shift-policy.py [--check]"
        print(json.dumps(result, indent=2))
