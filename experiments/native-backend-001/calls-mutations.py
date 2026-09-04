"""Deliberate P03 miscompilations, separate from every production emitter."""
import copy
import re


def output_slot(body, route, slot, value):
    if route == "N03":
        return re.sub(rf"out\[{slot}\]=[^;]+;", f"out[{slot}]={value}ULL;", body)
    if route == "N02":
        pointers = re.findall(rf"(%t\d+) = getelementptr i64, ptr %out, i64 {slot}\b", body)
        for pointer in pointers:
            body = re.sub(rf"store i64 [^,]+, ptr {re.escape(pointer)}, align 8", f"store i64 {value}, ptr {pointer}, align 8", body)
    else:
        pointers = re.findall(rf"(%t\d+) = llvm.getelementptr %out\[{slot}\]", body)
        body = body.replace("\n", f"\n%fault_value = arith.constant {value} : i64\n", 1)
        for pointer in pointers:
            body = re.sub(rf"llvm.store [^,]+, {re.escape(pointer)} ", f"llvm.store %fault_value, {pointer} ", body)
    return body


def replace_function(text, name, route, transform):
    header = (f"static void {name}(const u64 *args,u64 *out) {{" if route == "N03" else
              f"define private void @{name}(ptr %args, ptr %out) {{" if route == "N02" else
              f"func.func private @{name}(%args: !llvm.ptr, %out: !llvm.ptr) {{")
    start = text.index(header)
    end, depth = start + len(header), 1
    while depth:
        depth += (text[end] == "{") - (text[end] == "}")
        end += 1
    body = text[start:end]
    changed = transform(body)
    assert changed != body, "fault injection was a no-op"
    return text[:start] + changed + text[end:]


def mutate(lower, ssa, route, fault):
    if fault in ("normal_old_copyback", "panic_old_copyback"):
        bad = copy.deepcopy(ssa)
        entry = next(f for f in bad["functions"] if f["subject"] == bad["entry"])
        original = [p["id"] for p, mode in zip(entry["blocks"][0]["parameters"], entry["parameter_modes"]) if mode == "inout"]
        kind = "return_with_inout" if fault == "normal_old_copyback" else "panic_with_inout"
        changed = 0
        for block in entry["blocks"]:
            if block["terminator"]["kind"] == kind:
                block["terminator"]["inout"] = original[:]
                changed += 1
        assert changed
        return lower(bad,route)
    text = lower(ssa,route)
    names = {s:f"f{i}" for i,s in enumerate(sorted(f["subject"] for f in ssa["functions"]))}
    if fault == "wrong_panic_owner":
        fn, inst = next((f,i) for f in ssa["functions"] for b in f["blocks"] for i in b["instructions"]
                        if i["operation"]["kind"] == "checked_binary" and i["operation"]["operator"] == "divide")
        owner = sorted(names).index(fn["subject"])
        old = (1<<63) | (owner<<40) | (inst["subject"]["node_ordinal"]<<8) | 2
        new = (old & ~(7<<40)) | (((owner+1)%len(names))<<40)
        old, new = (old,new) if route == "N03" else (old-2**64,new-2**64)
        assert str(old) in text
        return text.replace(str(old),str(new))
    if fault == "wrong_call_result":
        callee = next(f for f in ssa["functions"] if f["subject"] != ssa["entry"])
        return replace_function(text,names[callee["subject"]],route,lambda b:output_slot(b,route,0,0))
    if fault == "bad_bool_inout":
        return replace_function(text,names[ssa["entry"]],route,lambda b:output_slot(b,route,2,2))
    if fault in ("swapped_mixed_copyback", "wrong_slot_offset"):
        swap = fault == "swapped_mixed_copyback"
        pattern = (r"(out\[)([12])(\])" if route == "N03" else
                   r"(getelementptr i64, ptr %out, i64 )([12])(\b)" if route == "N02" else
                   r"(llvm.getelementptr %out\[)([12])(\])")
        def replace(match):
            slot = int(match[2])
            return match[1] + str(3-slot if swap else 3 if slot==1 else slot) + match[3]
        changed = re.sub(pattern,replace,text)
        assert changed != text
        return changed
    raise ValueError("unknown P03 fault")
