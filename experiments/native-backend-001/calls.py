"""Closed native calls/inout experiment; no production code or source semantics."""
import json
import pathlib
import re

from lower import keys, number, require, helpers, OPS, CONTRACT

ABI = json.loads(pathlib.Path(__file__).with_name("p03-native-abi.json").read_bytes())


def inouts(fn):
    return [t for t, mode in zip(fn["parameters"], fn["parameter_modes"]) if mode == "inout"]


def components(ty):
    return 1 + len(ty["checked_call"]["inout"]) if isinstance(ty, dict) and "checked_call" in ty else 1


def outgoing(term):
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
    require(kind in ("return", "panic", "return_with_inout", "panic_with_inout"), "P03 terminator")
    keys(term, "kind value inout" if kind.endswith("with_inout") else "kind value")
    return []


def value_type(ty):
    if isinstance(ty, str):
        require(ty in ("u8", "bool", "unit", "panic_info", "access_token"), "P03 value type")
    elif isinstance(ty, dict) and set(ty) == {"checked"}:
        require(ty["checked"] == "u8", "checked scalar type")
    else:
        keys(ty, "checked_call")
        keys(ty["checked_call"], "result inout")
        require(ty["checked_call"]["result"] in ("u8", "bool") and isinstance(ty["checked_call"]["inout"], list)
                and len(ty["checked_call"]["inout"]) <= 128
                and all(t in ("u8", "bool") for t in ty["checked_call"]["inout"]), "checked call type")


def validate(ssa):
    """Independent closed shape/type/dominance/access admission, not a theorem."""
    try:
        keys(ssa, "schema core_schema target_width entry functions")
        require(ssa["schema"] == "anvl-native-calls-ssa/1" and ssa["core_schema"] == "anvl-core-ssa/0.2", "P03 schema")
        require(type(ssa["target_width"]) is int and ssa["target_width"] in (32, 64), "P03 width")
        require(isinstance(ssa["functions"], list) and 1 <= len(ssa["functions"]) <= 8, "P03 function count")
        functions = {}
        for fn in ssa["functions"]:
            keys(fn, "subject parameters result parameter_modes parameter_ownerships effects source_subjects blocks")
            subject = fn["subject"]
            require(isinstance(subject, str) and re.fullmatch(r"[0-9a-f]{64}", subject) and subject not in functions, "P03 function subject")
            params = fn["parameters"]
            require(isinstance(params, list) and len(params) <= 128 and all(t in ("u8", "bool") for t in params)
                    and fn["result"] in ("u8", "bool"), "P03 signature")
            require(len(fn["parameter_modes"]) == len(params) and all(m in ("read", "inout") for m in fn["parameter_modes"])
                    and fn["parameter_ownerships"] == ["copy"] * len(params), "P03 modes")
            require(fn["effects"] in ([], ["panic"]), "P03 effects")
            functions[subject] = fn
        require(ssa["entry"] in functions, "P03 entry")
        contexts = {subject: admit_function(fn, functions) for subject, fn in functions.items()}
        resolved = set()
        while len(resolved) < len(functions):
            ready = {s for s in functions if s not in resolved and contexts[s]["callees"] <= resolved}
            require(ready, "P03 recursive call graph")
            resolved |= ready
        return functions, contexts
    except (KeyError, TypeError, IndexError, AttributeError) as error:
        raise ValueError("malformed P03 SSA") from error


def admit_function(fn, functions):
    sites = set()
    require(isinstance(fn["source_subjects"], list) and 0 < len(fn["source_subjects"]) <= 4096, "P03 source subjects")
    for site in fn["source_subjects"]:
        keys(site, "definition node_ordinal")
        ordinal = number(site["node_ordinal"], 2**32-1)
        require(site["definition"] == fn["subject"] and ordinal not in sites, "P03 source identity")
        sites.add(ordinal)
    blocks = fn["blocks"]
    require(isinstance(blocks, list) and 0 < len(blocks) <= 512 and blocks[0]["id"] == 0, "P03 blocks")
    by_id, defs, incoming, all_edges = {}, {}, {}, {}
    for block in blocks:
        keys(block, "id parameters instructions terminator")
        bid = number(block["id"], 511)
        require(bid not in by_id and isinstance(block["parameters"], list) and isinstance(block["instructions"], list)
                and len(block["instructions"]) <= 4096, "P03 block inventory")
        by_id[bid], incoming[bid] = block, []
        for order, result in [(-1, r) for r in block["parameters"]] + [(i, r) for i, inst in enumerate(block["instructions"]) for r in inst["results"]]:
            keys(result, "id type ownership")
            vid = number(result["id"])
            require(vid not in defs and result["ownership"] == ("affine" if result["type"] == "access_token" else "copy"), "P03 value identity/ownership")
            value_type(result["type"])
            defs[vid] = (bid, order, result["type"])
    require(len(defs) <= 4096 and [r["type"] for r in blocks[0]["parameters"]] == fn["parameters"], "P03 entry parameters")
    for block in blocks:
        for edge in outgoing(block["terminator"]):
            keys(edge, "id target arguments")
            eid, target = number(edge["id"]), number(edge["target"], 511)
            require(eid not in all_edges and target in by_id and target != 0, "P03 edge identity/target")
            all_edges[eid] = (block["id"], edge)
            incoming[target].append((block["id"], edge))
    dom, order, pending = {0: {0}}, [0], set(by_id) - {0}
    while pending:
        ready = sorted(b for b in pending if incoming[b] and all(p in dom for p, _ in incoming[b]))
        require(ready, "P03 cyclic/unreachable CFG")
        for bid in ready:
            dom[bid] = {bid} | set.intersection(*(dom[p] for p, _ in incoming[bid]))
            order.append(bid)
            pending.remove(bid)
    def operand(vid, bid, index):
        number(vid)
        require(vid in defs, "P03 missing operand")
        owner, position, ty = defs[vid]
        require(owner in dom[bid] and (owner != bid or position < index), "P03 dominance/order")
        return ty
    states, callees = {}, set()
    for bid in order:
        block = by_id[bid]
        arrivals = [states[edge["id"]] for _, edge in incoming[bid]]
        require(not arrivals or all(s == arrivals[0] for s in arrivals), "P03 incompatible access merge")
        live = dict(arrivals[0]) if arrivals else {}
        for index, inst in enumerate(block["instructions"]):
            keys(inst, "results operation subject report_provenance")
            if inst["subject"] is not None:
                keys(inst["subject"], "definition node_ordinal")
                require(number(inst["subject"]["node_ordinal"], 2**32-1) in sites
                        and inst["subject"]["definition"] == fn["subject"], "P03 instruction subject")
            if inst["report_provenance"] is not None:
                number(inst["report_provenance"], 2**32-1)
            op, results = inst["operation"], inst["results"]
            rtypes = [r["type"] for r in results]
            kind = op["kind"]
            if kind not in ("constant", "copy", "end_access"):
                require(inst["subject"] is not None, "P03 required subject")
            def get(vid): return operand(vid, bid, index)
            if kind == "constant":
                keys(op, "kind type value")
                require(rtypes == [op["type"]] and ((op["type"] == "u8" and type(op["value"]) is int and 0 <= op["value"] <= 255)
                        or (op["type"] == "bool" and type(op["value"]) is bool) or (op["type"] == "unit" and op["value"] is None)), "P03 constant")
            elif kind == "copy":
                keys(op, "kind value")
                ty = get(op["value"])
                require(ty in ("u8", "bool", "unit") and rtypes == [ty], "P03 copy")
            elif kind == "begin_access":
                keys(op, "kind root mode")
                require(get(op["root"]) in ("u8", "bool") and op["mode"] in ("read", "inout") and rtypes == ["access_token"], "P03 begin access")
                require(all(root != op["root"] or (mode == op["mode"] == "read") for root, mode, _ in live.values()), "P03 overlapping access")
                live[results[0]["id"]] = (op["root"], op["mode"], results[0]["id"])
            elif kind == "end_access":
                keys(op, "kind token")
                require(not results and get(op["token"]) == "access_token" and op["token"] in live, "P03 ended/missing access")
                del live[op["token"]]
            elif kind == "commit_entry_inout":
                keys(op, "kind ordinal value")
                ordinal = number(op["ordinal"], 127)
                require(not results and ordinal < len(inouts(fn)) and get(op["value"]) == inouts(fn)[ordinal], "P03 commit type/index")
            elif kind == "checked_binary":
                keys(op, "kind operator arguments argument_modes access_tokens result_type result_ownership")
                require(op["operator"] in OPS and op["result_type"] == "u8" and op["result_ownership"] == "copy"
                        and op["argument_modes"] == [] and op["access_tokens"] == [] and len(op["arguments"]) == 2
                        and [get(v) for v in op["arguments"]] == ["u8", "u8"] and rtypes == [{"checked":"u8"}]
                        and fn["effects"] == ["panic"], "P03 checked binary")
            elif kind in ("call", "checked_call"):
                keys(op, "kind callee arguments argument_modes access_tokens result_type effects" + (" result_ownership" if kind == "checked_call" else ""))
                require(op["callee"] in functions, "P03 missing callee")
                callee = functions[op["callee"]]
                callees.add(op["callee"])
                require(op["argument_modes"] == callee["parameter_modes"] and [get(v) for v in op["arguments"]] == callee["parameters"]
                        and op["result_type"] == callee["result"] and op["effects"] == callee["effects"]
                        and set(op["effects"]) <= set(fn["effects"]) and len(op["access_tokens"]) == len(op["arguments"]), "P03 call signature/effects")
                tokens = []
                for arg, mode, token in zip(op["arguments"], op["argument_modes"], op["access_tokens"]):
                    if token is not None:
                        require(get(token) == "access_token" and token in live and live[token][:2] == (arg, mode), "P03 call access root/lifetime")
                        tokens.append(token)
                    else:
                        require(mode == "read", "P03 missing inout access")
                require(len(tokens) == len(set(tokens)), "P03 duplicate access")
                expected = [callee["result"], *inouts(callee)]
                if kind == "checked_call":
                    require(op["result_ownership"] == "copy" and callee["effects"] == ["panic"], "P03 checked call effects")
                    expected = [{"checked_call":{"result":callee["result"],"inout":inouts(callee)}}]
                else:
                    require(callee["effects"] == [], "P03 unguarded panic call")
                require(rtypes == expected, "P03 call results")
            else:
                raise ValueError("unsupported P03 operation")
        term, end = block["terminator"], len(block["instructions"])
        if term["kind"] == "branch":
            require(operand(term["condition"], bid, end) == "bool", "P03 branch type")
        elif term["kind"] == "checked_switch":
            ty = operand(term["outcome"], bid, end)
            require(isinstance(ty, dict), "P03 checked switch type")
        elif term["kind"] != "jump":
            require(operand(term["value"], bid, end) == ("panic_info" if term["kind"].startswith("panic") else fn["result"]), "P03 exit type")
            require([operand(v, bid, end) for v in term.get("inout", [])] == inouts(fn) and not live, "P03 exit inout/unclosed access")
        for which, edge in enumerate(outgoing(term)):
            params = by_id[edge["target"]]["parameters"]
            require(len(edge["arguments"]) == len(params), "P03 edge arity")
            transferred, next_live = [], {}
            for arg, param in zip(edge["arguments"], params):
                kind = arg["kind"]
                keys(arg, "kind id index" if kind.endswith("_at") else "kind id")
                ty = operand(arg["id"], bid, end)
                if kind != "value":
                    require(term["kind"] == "checked_switch" and arg["id"] == term["outcome"], "P03 projection source")
                    expected = "checked_success" if which == 0 else "checked_panic"
                    if kind.endswith("_at"):
                        require(kind == expected + "_at" and isinstance(ty, dict) and "checked_call" in ty, "P03 call projection")
                        projection = [ty["checked_call"]["result"] if which == 0 else "panic_info", *ty["checked_call"]["inout"]]
                        slot = number(arg["index"], 128)
                        require(slot < len(projection), "P03 projection index")
                        ty = projection[slot]
                    else:
                        require(kind == expected and ty == {"checked":"u8"}, "P03 scalar projection")
                        ty = "u8" if which == 0 else "panic_info"
                require(ty == param["type"], "P03 edge type")
                if ty == "access_token":
                    require(kind == "value" and arg["id"] in live, "P03 transfer ended access")
                    transferred.append(arg["id"])
                    next_live[param["id"]] = live[arg["id"]]
            require(len(transferred) == len(set(transferred)) and set(transferred) == set(live), "P03 access edge linearity")
            states[edge["id"]] = next_live
    return {"defs":defs, "incoming":incoming, "edges":all_edges, "callees":callees}


def lower(ssa, route):
    require(route in ABI["routes"], "P03 route")
    functions, contexts = validate(ssa)
    names = {subject:f"f{i}" for i, subject in enumerate(sorted(functions))}
    operators = {inst["operation"]["operator"] for fn in functions.values() for b in fn["blocks"]
                 for inst in b["instructions"] if inst["operation"]["kind"] == "checked_binary"}
    if route == "N03":
        lines = ["typedef unsigned long long u64;", '_Static_assert(sizeof(u64)==8 && __CHAR_BIT__==8, "P03 ABI");']
        lines += [f"static void {name}(const u64*,u64*);" for name in names.values()]
    elif route == "N02":
        lines = [f'target triple = "{CONTRACT["native_triple"]}"', f'target datalayout = "{CONTRACT["data_layout"]}"']
    else:
        lines = [f'module attributes {{llvm.target_triple = "{CONTRACT["native_triple"]}", llvm.data_layout = "{CONTRACT["data_layout"]}"}} {{']
    lines += helpers(operators, route)
    for subject in sorted(functions):
        lines += emit_function(functions[subject], contexts[subject], functions, names, route)
    entry = names[ssa["entry"]]
    if route == "N03": lines.append(f"void anvl_p03(const u64 *a,u64 *o) {{ {entry}(a,o); }}")
    elif route == "N02": lines += ["define void @anvl_p03(ptr %a, ptr %o) {", f"call void @{entry}(ptr %a, ptr %o)", "ret void", "}"]
    else: lines += ["func.func @anvl_p03(%a: !llvm.ptr, %o: !llvm.ptr) {", f"func.call @{entry}(%a, %o) : (!llvm.ptr, !llvm.ptr) -> ()", "func.return", "}", "}"]
    return "\n".join(lines) + "\n"


def emit_function(fn, context, functions, names, route):
    """Same value-result ABI; distinct C, LLVM phi and MLIR block-arg syntax."""
    name, defs = names[fn["subject"]], context["defs"]
    c, llvm = route == "N03", route == "N02"
    lines = [f"static void {name}(const u64 *args,u64 *out) {{" if c else
             f"define private void @{name}(ptr %args, ptr %out) {{\nentry:" if llvm else
             f"func.func private @{name}(%args: !llvm.ptr, %out: !llvm.ptr) {{"]
    serial = 0
    def fresh():
        nonlocal serial
        serial += 1
        return ("" if c else "%") + f"t{serial}"
    def var(vid, slot=0): return ("" if c else "%") + f"v{vid}_{slot}"
    def ref(name): return name if c else "%" + name
    def constant(value):
        if c: return f"{value}ULL"
        value = value if value < 2**63 else value - 2**64
        if llvm: return str(value)
        dest = fresh()
        lines.append(f"{dest} = arith.constant {value} : i64")
        return dest
    def put(dest, value):
        operand = constant(value) if isinstance(value, int) else value
        lines.append(f"{dest}={operand};" if c else f"{dest} = add i64 {operand}, 0" if llvm else
                     f"{dest} = arith.addi {operand}, {constant(0)} : i64")
    def pointer(base, index):
        if c: return f"{base}[{index}]"
        dest = fresh()
        lines.append(f"{dest} = getelementptr i64, ptr {base}, i64 {index}" if llvm else
                     f"{dest} = llvm.getelementptr {base}[{index}] : (!llvm.ptr) -> !llvm.ptr, i64")
        return dest
    def store(base, index, value):
        operand = constant(value) if isinstance(value, int) else value
        address = pointer(base, index)
        lines.append(f"{address}={operand};" if c else f"store i64 {operand}, ptr {address}, align 8" if llvm else
                     f"llvm.store {operand}, {address} {{alignment = 8 : i64}} : i64, !llvm.ptr")
    def load(base, index, dest):
        address = pointer(base, index)
        lines.append(f"{dest}={address};" if c else f"{dest} = load i64, ptr {address}, align 8" if llvm else
                     f"{dest} = llvm.load {address} {{alignment = 8 : i64}} : !llvm.ptr -> i64")
    def allocate(name, count):
        count = max(count, 1)
        address = ref(name)
        if c: lines.append(f"u64 {name}[{count}];")
        elif llvm: lines.append(f"{address} = alloca i64, i64 {count}, align 8")
        else: lines.append(f"{address} = llvm.alloca {constant(count)} x i64 {{alignment = 8 : i64}} : (i64) -> !llvm.ptr")
        for index in range(count): store(address, index, 0)
        return address
    def edge_values(edge):
        values = []
        for arg in edge["arguments"]:
            if arg["kind"].endswith("_at"):
                values.append(var(arg["id"], arg["index"]))
            elif arg["kind"] != "value": values.append(var(arg["id"]))
            else: values += [var(arg["id"], n) for n in range(components(defs[arg["id"]][2]))]
        return values
    def dest(edge):
        if c or llvm: return f"e{edge['id']}"
        values = edge_values(edge)
        return f"^b{edge['target']}" + (f"({', '.join(values)} : {', '.join('i64' for _ in values)})" if values else "")
    if c:
        variables = [var(vid, n) for vid in sorted(defs) for n in range(components(defs[vid][2]))]
        lines.append("u64 " + ",".join(variables) + ";")
    buffers = {}
    for block in fn["blocks"]:
        for inst in block["instructions"]:
            op = inst["operation"]
            if op["kind"] in ("call", "checked_call"):
                vid = inst["results"][0]["id"]
                buffers[vid] = (allocate(f"args{vid}", len(op["arguments"])),
                                allocate(f"out{vid}", 1 + len(inouts(functions[op["callee"]]))))
    if c: lines += [f"u64 a{i};" for i in range(len(fn["parameters"]))]
    for i in range(len(fn["parameters"])): load(ref("args"), i, ref(f"a{i}"))
    store(ref("out"), 0, 0)
    for slot, index in enumerate(i for i, mode in enumerate(fn["parameter_modes"]) if mode == "inout"):
        store(ref("out"), slot + 1, ref(f"a{index}"))
    params = fn["blocks"][0]["parameters"]
    if c:
        for i, param in enumerate(params): put(var(param["id"]), ref(f"a{i}"))
        lines.append("goto b0;")
    elif llvm: lines.append("br label %b0")
    else: lines.append("cf.br ^b0" + (f"({', '.join(ref(f'a{i}') for i in range(len(params)))} : {', '.join('i64' for _ in params)})" if params else ""))
    for block in fn["blocks"]:
        bid = block["id"]
        flattened = [var(p["id"], n) for p in block["parameters"] for n in range(components(p["type"]))]
        if not c and not llvm:
            lines.append(f"^b{bid}" + ("(" + ", ".join(f"{v}: i64" for v in flattened) + ")" if flattened else "") + ":")
        else:
            lines.append(f"b{bid}:")
            if llvm:
                for n, target in enumerate(flattened):
                    values = [f"[ %a{n}, %entry ]"] if bid == 0 else [f"[ {edge_values(edge)[n]}, %e{edge['id']} ]" for _, edge in context["incoming"][bid]]
                    lines.append(f"{target} = phi i64 " + ", ".join(values))
        for inst in block["instructions"]:
            op, results = inst["operation"], inst["results"]
            kind = op["kind"]
            if kind == "constant": put(var(results[0]["id"]), int(op["value"] or 0))
            elif kind == "copy": put(var(results[0]["id"]), var(op["value"]))
            elif kind == "begin_access": put(var(results[0]["id"]), 0)
            elif kind == "end_access": pass  # checked linear metadata; no runtime handle.
            elif kind == "commit_entry_inout": store(ref("out"), 1 + op["ordinal"], var(op["value"]))
            elif kind == "checked_binary":
                owner = sorted(functions).index(fn["subject"])
                word = (1 << 63) | (owner << 40) | (inst["subject"]["node_ordinal"] << 8) | (2 if op["operator"] in ("divide", "remainder") else 1)
                args = [var(v) for v in op["arguments"]] + [constant(word)]
                out = var(results[0]["id"])
                lines.append(f"{out}=checked_{op['operator']}({','.join(args)});" if c else
                             f"{out} = call i64 @checked_{op['operator']}({', '.join('i64 '+a for a in args)})" if llvm else
                             f"{out} = func.call @checked_{op['operator']}({', '.join(args)}) : (i64, i64, i64) -> i64")
            else:
                argbuf, outbuf = buffers[results[0]["id"]]
                for i, vid in enumerate(op["arguments"]): store(argbuf, i, var(vid))
                callee = names[op["callee"]]
                lines.append(f"{callee}({argbuf},{outbuf});" if c else f"call void @{callee}(ptr {argbuf}, ptr {outbuf})" if llvm else
                             f"func.call @{callee}({argbuf}, {outbuf}) : (!llvm.ptr, !llvm.ptr) -> ()")
                targets = [var(results[0]["id"], n) for n in range(components(results[0]["type"]))] if kind == "checked_call" else [var(r["id"]) for r in results]
                for i, out in enumerate(targets): load(outbuf, i, out)
        term = block["terminator"]
        edges = outgoing(term)
        if not edges:
            store(ref("out"), 0, var(term["value"]))
            for i, vid in enumerate(term.get("inout", [])): store(ref("out"), i + 1, var(vid))
            lines.append("return;" if c else "ret void" if llvm else "func.return")
        elif term["kind"] == "jump":
            lines.append(f"goto {dest(edges[0])};" if c else f"br label %{dest(edges[0])}" if llvm else f"cf.br {dest(edges[0])}")
        else:
            checked = term["kind"] == "checked_switch"
            value = var(term["outcome" if checked else "condition"])
            yes, no = (edges[1], edges[0]) if checked else edges
            if c: lines.append(f"if ({value}{' >> 63' if checked else ' != 0'}) goto {dest(yes)}; else goto {dest(no)};")
            else:
                condition = fresh()
                if llvm: lines += [f"{condition} = icmp {'slt' if checked else 'ne'} i64 {value}, 0", f"br i1 {condition}, label %{dest(yes)}, label %{dest(no)}"]
                else: lines += [f"{condition} = arith.cmpi {'slt' if checked else 'ne'}, {value}, {constant(0)} : i64", f"cf.cond_br {condition}, {dest(yes)}, {dest(no)}"]
    if c or llvm:
        for eid, (_, edge) in context["edges"].items():
            lines.append(f"e{eid}:")
            if c:
                lines.append("{")
                values = edge_values(edge)
                lines += [f"u64 edge{n}={v};" for n, v in enumerate(values)]
                block = next(b for b in fn["blocks"] if b["id"] == edge["target"])
                targets = [var(p["id"], n) for p in block["parameters"] for n in range(components(p["type"]))]
                lines += [f"{v}=edge{n};" for n, v in enumerate(targets)] + [f"goto b{edge['target']};", "}"]
            else: lines.append(f"br label %b{edge['target']}")
    lines.append("}")
    return lines
