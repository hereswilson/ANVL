"""Deliberately wrong experimental code; never used by normal lowering."""
import copy

from lower import lower, panic_word


def mutated_text(ssa, route, fault):
    baseline = lower(ssa, route)
    changed = copy.deepcopy(ssa)
    fn = changed["functions"][0]
    instructions = [i for b in fn["blocks"] for i in b["instructions"] if i["operation"]["kind"] == "checked_binary"]
    if fault == "add_to_subtract":
        inst = next(i for i in instructions if i["operation"]["operator"] == "add")
        inst["operation"]["operator"] = "subtract"
        text = lower(changed, route)
    elif fault == "branch_arms":
        term = next(b["terminator"] for b in fn["blocks"] if b["terminator"]["kind"] == "branch")
        term["then"], term["else"] = term["else"], term["then"]
        text = lower(changed, route)
    elif fault in ("panic_payload", "panic_subject"):
        inst = instructions[0]
        before = panic_word(inst)
        if fault == "panic_payload":
            after = (before & ~255) | (2 if before & 255 == 1 else 1)
        else:
            other = min(s["node_ordinal"] for s in fn["source_subjects"] if s["node_ordinal"] != inst["subject"]["node_ordinal"])
            after = (1 << 63) | (other << 8) | (before & 255)
        old, new = (f"{before}ULL", f"{after}ULL") if route == "N03" else (str(before - 2**64), str(after - 2**64))
        assert baseline.count(old) == 1, "mutation must affect exactly one panic constant"
        text = baseline.replace(old, new)
    else:
        replacements = {
            "overflow_guard": {
                "N01": ("%bad = arith.cmpi ugt, %v, %max : i64", "%bad = arith.constant false"),
                "N02": ("%bad = icmp ugt i64 %v, 255", "%bad = icmp ne i64 0, 0"),
                "N03": ("v>255 ? p : v", "0 ? p : v")},
            "division_guard": {
                "N01": ("%bad = arith.cmpi eq, %r, %zero : i64", "%bad = arith.constant false"),
                "N02": ("%bad = icmp eq i64 %r, 0", "%bad = icmp ne i64 0, 0"),
                "N03": ("if (r == 0)", "if (0)")}}
        if fault not in replacements:
            raise ValueError("unknown frozen mutation")
        old, new = replacements[fault][route]
        assert baseline.count(old) == 1, "mutation must affect exactly one guard"
        text = baseline.replace(old, new)
    assert text != baseline, "no-op mutation"
    return text
