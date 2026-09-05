"""Closed host admission and explicit external-call lowering over P03 calls."""
import copy

import calls
from bridge import sha256
from lower import keys, require

HOST = sha256(b"anvl-native-p03-private-trace-echo/1")


def normalize(ssa):
    """Map the fixed host import to a private signature stub for closed typing.

    The stub is NOT its executable semantics: lower() must emit the external
    effectful call instead. No source graph or independent expectation is changed.
    """
    try:
        keys(ssa,"schema core_schema target_width entry functions")
        require(ssa["schema"] == "anvl-native-host-ssa/1", "host SSA schema")
        require(isinstance(ssa["functions"],list) and 1 <= len(ssa["functions"]) <= 7, "host definition bound including private import")
        source = {f["subject"]:f for f in ssa["functions"]}
        require(HOST not in source and len(source) == len(ssa["functions"]), "reserved/duplicate host definition")
        result = copy.deepcopy(ssa)
        result["schema"] = "anvl-native-calls-ssa/1"
        count = 0
        for fn in result["functions"]:
            effects = fn["effects"]
            require(effects in ([],["io"],["panic"],["io","panic"]), "host function effects")
            for block in fn["blocks"]:
                for inst in block["instructions"]:
                    op = inst["operation"]
                    if op["kind"] == "host_call":
                        keys(op,"kind capability operation arguments result_type effect")
                        require(op["capability"] == "anvl:test/trace@0.1.0" and op["operation"] == "echo"
                                and op["effect"] == "io" and "io" in effects and op["result_type"] == "u8"
                                and isinstance(op["arguments"],list) and len(op["arguments"]) == 1
                                and inst["subject"] is not None, "unsupported host interface/effect")
                        inst["operation"] = {"kind":"call","callee":HOST,"arguments":op["arguments"],
                            "argument_modes":["read"],"access_tokens":[None],"result_type":"u8","effects":[]}
                        count += 1
                    elif op["kind"] in ("call","checked_call"):
                        require(op["callee"] in source and op["effects"] == source[op["callee"]]["effects"]
                                and set(op["effects"]) <= set(effects), "host call effect propagation")
                        op["effects"] = [e for e in op["effects"] if e != "io"]
            fn["effects"] = [e for e in effects if e != "io"]
        require(count > 0, "missing host operations")
        result["functions"].append({"subject":HOST,"parameters":["u8"],"result":"u8",
            "parameter_modes":["read"],"parameter_ownerships":["copy"],"effects":[],
            "source_subjects":[{"definition":HOST,"node_ordinal":0}],
            "blocks":[{"id":0,"parameters":[{"id":0,"type":"u8","ownership":"copy"}],"instructions":[],
                       "terminator":{"kind":"return","value":0}}]})
        calls.validate(result)
        return result
    except (KeyError,TypeError,IndexError) as error:
        raise ValueError("malformed host SSA") from error


def lower(ssa, route):
    require(route in ("N01","N02","N03"), "host route")
    normalized = normalize(ssa)
    original = calls.emit_function
    def emit(fn, context, functions, names, selected):
        if fn["subject"] != HOST: return original(fn,context,functions,names,selected)
        name = names[HOST]
        if selected == "N03":
            return [f"static void {name}(const u64 *args,u64 *out) {{ out[0]=anvl_trace(args[0]); }}"]
        if selected == "N02":
            return [f"define private void @{name}(ptr %args,ptr %out) {{",
                    "%a = load i64, ptr %args, align 8", "%r = call i64 @anvl_trace(i64 %a)",
                    "store i64 %r, ptr %out, align 8", "ret void", "}"]
        return [f"func.func private @{name}(%args: !llvm.ptr, %out: !llvm.ptr) {{",
                "%a = llvm.load %args {alignment = 8 : i64} : !llvm.ptr -> i64",
                "%r = func.call @anvl_trace(%a) : (i64) -> i64",
                "llvm.store %r, %out {alignment = 8 : i64} : i64, !llvm.ptr", "func.return", "}"]
    # ponytail: scoped sequential hook reuses the qualified calls pipeline.
    # An explicit callback replaces the hook if probe compilation becomes parallel.
    try:
        calls.emit_function = emit
        lines = calls.lower(normalized,route).splitlines()
    finally:
        calls.emit_function = original
    declaration = {"N01":"func.func private @anvl_trace(i64) -> i64",
                   "N02":"declare i64 @anvl_trace(i64)","N03":"extern u64 anvl_trace(u64);"}[route]
    lines.insert(2 if route == "N02" else 1,declaration)
    return "\n".join(lines)+"\n"
