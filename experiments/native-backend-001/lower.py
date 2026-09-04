"""Closed experiment-only SSA lowering. No source text or expected answers."""
import json
import pathlib
import re

OPS = {"add": ("+", "add", "addi"), "subtract": ("-", "sub", "subi"),
       "multiply": ("*", "mul", "muli"), "divide": ("/", "udiv", "divui"),
       "remainder": ("%", "urem", "remui")}
CONTRACT = json.loads(pathlib.Path(__file__).with_name("scalar-native-contract.json").read_bytes())


def require(condition, message):
    if not condition:
        raise ValueError(f"unsupported or malformed scalar SSA: {message}")


def keys(value, names):
    require(isinstance(value, dict) and set(value) == set(names.split()), "fields")


def number(value, maximum=4095):
    require(type(value) is int and 0 <= value <= maximum, "integer bound")
    return value


def edges(term):
    kind = term["kind"]
    if kind == "jump":
        keys(term, "kind edge")
        return [term["edge"]]
    if kind == "branch":
        keys(term, "kind condition then else")
        return [term["then"], term["else"]]
    if kind == "checked_switch":
        keys(term, "kind outcome success panic")
        return [term["success"], term["panic"]]
    require(kind in ("return", "panic", "return_with_inout", "panic_with_inout"), "terminator")
    keys(term, "kind value inout" if kind.endswith("with_inout") else "kind value")
    require(not term.get("inout", []), "inout")
    return []


def validate(ssa):
    """Small independent shape/type/dominance admission for this closed export.

    It is not the Core SSA verifier, a proof of correspondence, or permission
    to run arbitrary native code. Serialized producers and tool hashes remain
    separately bound by the controller.
    """
    keys(ssa, "schema core_schema target_width entry functions")
    require(ssa["schema"] == "anvl-native-scalar-ssa/1" and ssa["core_schema"] == "anvl-core-ssa/0.2", "schema")
    require(type(ssa["target_width"]) is int and ssa["target_width"] in (32, 64), "source width")
    require(len(ssa["functions"]) == 1, "function count")
    fn = ssa["functions"][0]
    keys(fn, "subject parameters result parameter_modes parameter_ownerships effects source_subjects blocks")
    require(fn["subject"] == ssa["entry"] and re.fullmatch(r"[0-9a-f]{64}", fn["subject"]), "function subject")
    params = fn["parameters"]
    require(len(params) <= 3 and all(t in ("u8", "bool") for t in params) and fn["result"] in ("u8", "bool"), "signature")
    require(fn["parameter_modes"] == ["read"] * len(params) and fn["parameter_ownerships"] == ["copy"] * len(params), "modes")
    require(fn["effects"] in ([], ["panic"]), "effects")
    ordinals = set()
    for site in fn["source_subjects"]:
        keys(site, "definition node_ordinal")
        require(site["definition"] == fn["subject"], "source owner")
        ordinals.add(number(site["node_ordinal"], 2**32-1))
    blocks = fn["blocks"]
    require(0 < len(blocks) <= 512 and blocks[0]["id"] == 0, "blocks")
    by_id, definitions, incoming = {}, {}, {}
    for block in blocks:
        keys(block, "id parameters instructions terminator")
        bid = number(block["id"], 511)
        require(bid not in by_id, "duplicate block")
        by_id[bid] = block
        incoming[bid] = []
        for index, result in [(-1, r) for r in block["parameters"]] + [(i, r) for i, inst in enumerate(block["instructions"]) for r in inst["results"]]:
            keys(result, "id type ownership")
            vid = number(result["id"])
            require(vid not in definitions and result["ownership"] == "copy", "duplicate/affine value")
            require(result["type"] in ("u8", "bool", "unit", "panic_info", {"checked": "u8"}), "value type")
            definitions[vid] = (bid, index, result["type"])
    require([r["type"] for r in blocks[0]["parameters"]] == params, "entry parameters")
    all_edges = {}
    for block in blocks:
        for edge in edges(block["terminator"]):
            keys(edge, "id target arguments")
            eid, target = number(edge["id"]), number(edge["target"], 511)
            require(eid not in all_edges and target in by_id and target != 0, "edge identity/target")
            all_edges[eid] = (block["id"], edge)
            incoming[target].append((block["id"], edge))
    # Source loops are outside this initial bridge; reject cycles/unreachable
    # blocks explicitly instead of letting a malformed C path read uninitialized data.
    dom, pending = {0: {0}}, set(by_id) - {0}
    while pending:
        ready = [b for b in pending if incoming[b] and all(p in dom for p, _ in incoming[b])]
        require(ready, "cyclic/unreachable CFG")
        for bid in ready:
            dom[bid] = {bid} | set.intersection(*(dom[p] for p, _ in incoming[bid]))
            pending.remove(bid)

    def operand(vid, bid, index):
        number(vid)
        require(vid in definitions, "missing value")
        owner, order, ty = definitions[vid]
        require(owner in dom[bid] and (owner != bid or order < index), "dominance/order")
        return ty

    for block in blocks:
        bid = block["id"]
        for index, inst in enumerate(block["instructions"]):
            keys(inst, "results operation subject report_provenance")
            require(len(inst["results"]) == 1, "result count")
            result = inst["results"][0]["type"]
            if inst["subject"] is not None:
                keys(inst["subject"], "definition node_ordinal")
                require(inst["subject"]["definition"] == fn["subject"] and inst["subject"]["node_ordinal"] in ordinals, "instruction subject")
            if inst["report_provenance"] is not None: number(inst["report_provenance"], 2**32-1)
            op = inst["operation"]
            if op["kind"] == "constant":
                keys(op, "kind type value")
                require(result == op["type"], "constant type")
                require((result == "u8" and type(op["value"]) is int and 0 <= op["value"] <= 255)
                        or (result == "bool" and type(op["value"]) is bool)
                        or (result == "unit" and op["value"] is None), "constant value")
            elif op["kind"] == "copy":
                keys(op, "kind value")
                require(operand(op["value"], bid, index) == result, "copy type")
            else:
                keys(op, "kind operator arguments argument_modes access_tokens result_type result_ownership")
                require(op["kind"] == "checked_binary" and op["operator"] in OPS and len(op["arguments"]) == 2, "operation")
                require(not op["argument_modes"] and not op["access_tokens"] and op["result_ownership"] == "copy", "checked metadata")
                require(result == {"checked": "u8"} and op["result_type"] == "u8" and inst["subject"] is not None and fn["effects"] == ["panic"], "checked result/subject/effects")
                require(all(operand(v, bid, index) == "u8" for v in op["arguments"]), "arithmetic operand")
        end = len(block["instructions"])
        term = block["terminator"]
        if term["kind"] == "branch": require(operand(term["condition"], bid, end) == "bool", "branch type")
        elif term["kind"] == "checked_switch": require(operand(term["outcome"], bid, end) == {"checked": "u8"}, "checked control")
        elif term["kind"].startswith("return"): require(operand(term["value"], bid, end) == fn["result"], "return type")
        elif term["kind"].startswith("panic"): require(operand(term["value"], bid, end) == "panic_info", "panic type")
        for which, edge in enumerate(edges(term)):
            target_params = by_id[edge["target"]]["parameters"]
            require(len(edge["arguments"]) == len(target_params), "edge arity")
            for arg, param in zip(edge["arguments"], target_params):
                keys(arg, "kind id")
                ty = operand(arg["id"], bid, end)
                if arg["kind"] != "value":
                    require(term["kind"] == "checked_switch" and arg["id"] == term["outcome"] and arg["kind"] == ("checked_success" if which == 0 else "checked_panic"), "checked projection")
                    ty = "u8" if which == 0 else "panic_info"
                require(ty == param["type"], "edge type")
    return fn, definitions, incoming, all_edges


def panic_word(inst):
    return (1 << 63) | (inst["subject"]["node_ordinal"] << 8) | (2 if inst["operation"]["operator"] in ("divide", "remainder") else 1)


def helpers(operators, route):
    lines = []
    for op in sorted(operators):
        c, llvm, mlir = OPS[op]
        guarded = op in ("subtract", "divide", "remainder")
        if route == "N03":
            condition = "l < r" if op == "subtract" else "r == 0"
            body = f"if ({condition}) return p; return l {c} r;" if guarded else f"u64 v=l {c} r; return v>255 ? p : v;"
            lines.append(f"static u64 checked_{op}(u64 l,u64 r,u64 p) {{ {body} }}")
        elif route == "N02":
            lines.append(f"define private i64 @checked_{op}(i64 %l, i64 %r, i64 %p) {{\nentry:")
            if guarded:
                comparison = "ult i64 %l, %r" if op == "subtract" else "eq i64 %r, 0"
                lines += [f"%bad = icmp {comparison}", "br i1 %bad, label %panic, label %ok", "panic:", "ret i64 %p", "ok:", f"%v = {llvm} i64 %l, %r", "ret i64 %v", "}"]
            else:
                lines += [f"%v = {llvm} i64 %l, %r", "%bad = icmp ugt i64 %v, 255", "%out = select i1 %bad, i64 %p, i64 %v", "ret i64 %out", "}"]
        else:
            lines.append(f"func.func private @checked_{op}(%l: i64, %r: i64, %p: i64) -> i64 {{")
            if guarded:
                lines.append("%zero = arith.constant 0 : i64")
                comparison = "ult, %l, %r" if op == "subtract" else "eq, %r, %zero"
                lines += [f"%bad = arith.cmpi {comparison} : i64", "cf.cond_br %bad, ^panic, ^ok", "^panic:", "func.return %p : i64", "^ok:", f"%v = arith.{mlir} %l, %r : i64", "func.return %v : i64", "}"]
            else:
                lines += [f"%v = arith.{mlir} %l, %r : i64", "%max = arith.constant 255 : i64", "%bad = arith.cmpi ugt, %v, %max : i64", "%out = arith.select %bad, %p, %v : i64", "func.return %out : i64", "}"]
    return lines


def lower(ssa, route):
    require(route in ("N01", "N02", "N03"), "route")
    try:
        fn, defs, incoming, all_edges = validate(ssa)
        operators = {i["operation"]["operator"] for b in fn["blocks"] for i in b["instructions"] if i["operation"]["kind"] == "checked_binary"}
        if route == "N03":
            lines = ["typedef unsigned long long u64;", "_Static_assert(sizeof(u64)==8 && __CHAR_BIT__==8, \"test ABI\");"] + helpers(operators, route)
            lines += ["u64 anvl_probe(u64 a0,u64 a1,u64 a2) {", "u64 " + ",".join(f"v{v}" for v in sorted(defs)) + ";"]
            lines += [f"v{r['id']}=a{i};" for i, r in enumerate(fn["blocks"][0]["parameters"])] + ["goto b0;"]
        elif route == "N02":
            lines = [f'target triple = "{CONTRACT["native_triple"]}"', f'target datalayout = "{CONTRACT["data_layout"]}"'] + helpers(operators, route)
            lines += ["define i64 @anvl_probe(i64 %a0, i64 %a1, i64 %a2) {", "entry:", "br label %b0"]
        else:
            lines = [f'module attributes {{llvm.target_triple = "{CONTRACT["native_triple"]}", llvm.data_layout = "{CONTRACT["data_layout"]}"}} {{'] + helpers(operators, route)
            params = fn["blocks"][0]["parameters"]
            args = ", ".join(f"%a{i}" for i in range(len(params)))
            values = f"({args} : {', '.join('i64' for _ in params)})" if params else ""
            lines += ["func.func @anvl_probe(%a0: i64, %a1: i64, %a2: i64) -> i64 {", f"cf.br ^b0{values}"]
        for block in fn["blocks"]:
            bid = block["id"]
            if route == "N01":
                args = ", ".join(f"%v{r['id']}: i64" for r in block["parameters"])
                lines.append(f"^b{bid}" + (f"({args})" if args else "") + ":")
            else:
                lines.append(f"b{bid}:")
                if route == "N02":
                    for n, result in enumerate(block["parameters"]):
                        values = [f"[ %a{n}, %entry ]"] if bid == 0 else [f"[ %v{edge['arguments'][n]['id']}, %e{edge['id']} ]" for _, edge in incoming[bid]]
                        lines.append(f"%v{result['id']} = phi i64 " + ", ".join(values))
            for inst in block["instructions"]:
                vid, op = inst["results"][0]["id"], inst["operation"]
                if op["kind"] == "constant":
                    value = int(op["value"] or 0)
                    lines.append(f"v{vid}={value}ULL;" if route == "N03" else f"%v{vid} = add i64 0, {value}" if route == "N02" else f"%v{vid} = arith.constant {value} : i64")
                elif op["kind"] == "copy":
                    value = op["value"]
                    lines.append(f"v{vid}=v{value};" if route == "N03" else f"%v{vid} = add i64 %v{value}, 0" if route == "N02" else f"%z{vid} = arith.constant 0 : i64\n%v{vid} = arith.addi %v{value}, %z{vid} : i64")
                else:
                    left, right = op["arguments"]
                    word = panic_word(inst)
                    if route == "N03": lines.append(f"v{vid}=checked_{op['operator']}(v{left},v{right},{word}ULL);")
                    elif route == "N02": lines.append(f"%v{vid} = call i64 @checked_{op['operator']}(i64 %v{left}, i64 %v{right}, i64 {word - 2**64})")
                    else: lines += [f"%p{vid} = arith.constant {word - 2**64} : i64", f"%v{vid} = func.call @checked_{op['operator']}(%v{left}, %v{right}, %p{vid}) : (i64, i64, i64) -> i64"]
            term = block["terminator"]
            outgoing = edges(term)
            if not outgoing:
                value = term["value"]
                lines.append(f"return v{value};" if route == "N03" else f"ret i64 %v{value}" if route == "N02" else f"func.return %v{value} : i64")
                continue
            def dest(edge):
                if route != "N01": return f"e{edge['id']}"
                values = ", ".join(f"%v{a['id']}" for a in edge["arguments"])
                return f"^b{edge['target']}" + (f"({values} : {', '.join('i64' for _ in edge['arguments'])})" if values else "")
            if term["kind"] == "jump":
                lines.append(f"goto {dest(outgoing[0])};" if route == "N03" else f"br label %{dest(outgoing[0])}" if route == "N02" else f"cf.br {dest(outgoing[0])}")
            else:
                checked = term["kind"] == "checked_switch"
                value = term["outcome" if checked else "condition"]
                yes, no = (outgoing[1], outgoing[0]) if checked else outgoing
                if route == "N03": lines.append(f"if (v{value}{' >> 63' if checked else ' != 0'}) goto {dest(yes)}; else goto {dest(no)};")
                elif route == "N02": lines += [f"%c{bid} = icmp {'slt' if checked else 'ne'} i64 %v{value}, 0", f"br i1 %c{bid}, label %{dest(yes)}, label %{dest(no)}"]
                else: lines += [f"%z_b{bid} = arith.constant 0 : i64", f"%c{bid} = arith.cmpi {'slt' if checked else 'ne'}, %v{value}, %z_b{bid} : i64", f"cf.cond_br %c{bid}, {dest(yes)}, {dest(no)}"]
        if route != "N01":
            for eid, (_, edge) in all_edges.items():
                lines.append(f"e{eid}:")
                if route == "N03":
                    lines.append("{")
                    lines += [f"u64 t{n}=v{a['id']};" for n, a in enumerate(edge["arguments"])]
                    target = next(b for b in fn["blocks"] if b["id"] == edge["target"])
                    lines += [f"v{r['id']}=t{n};" for n, r in enumerate(target["parameters"])]
                    lines += [f"goto b{edge['target']};", "}"]
                else: lines.append(f"br label %b{edge['target']}")
        lines.append("}")
        if route == "N01": lines.append("}")
        return "\n".join(lines) + "\n"
    except (KeyError, TypeError, IndexError) as error:
        raise ValueError("malformed scalar SSA structure") from error
