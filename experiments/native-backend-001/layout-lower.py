"""Closed width/layout SSA admission; no production backend authority."""
import re

from lower import keys, number, require, edges


def value_type(ty, depth=0, internal=False):
    require(depth <= 3, "layout type depth")
    if isinstance(ty,str):
        require(ty in ("u8","usize") or (internal and ty == "panic_info"), "layout scalar type")
    elif isinstance(ty,dict) and set(ty) == {"tuple"}:
        require(isinstance(ty["tuple"],list) and 1 <= len(ty["tuple"]) <= 3, "layout tuple arity")
        for field in ty["tuple"]: value_type(field,depth+1)
    elif isinstance(ty,dict) and set(ty) == {"array"}:
        keys(ty["array"],"element length")
        require(ty["array"]["element"] == "usize" and number(ty["array"]["length"],3) == 3, "layout array type")
    elif isinstance(ty,dict) and set(ty) == {"nominal"}:
        require(ty["nominal"] == "Packet", "layout nominal type")
    else:
        require(internal and ty == {"checked":"usize"}, "layout checked type")


def fields(ty, records):
    if isinstance(ty,str): return []
    if "tuple" in ty: return ty["tuple"]
    if "array" in ty: return [ty["array"]["element"]]*ty["array"]["length"]
    require(ty.get("nominal") in records, "layout missing record shape")
    return records[ty["nominal"]]


def validate(ssa):
    """Bounded independent admission, not a replacement for the Core verifier."""
    try:
        keys(ssa,"schema core_schema target_width entry names functions")
        require(ssa["schema"] == "anvl-native-layout-ssa/1" and ssa["core_schema"] == "anvl-core-ssa/0.2", "layout schema")
        require(type(ssa["target_width"]) is int and ssa["target_width"] in (32,64), "layout source width")
        names = ssa["names"]
        require(isinstance(names,dict) and 1 <= len(names) <= 8, "layout name map")
        for digest,name in names.items():
            require(isinstance(digest,str) and re.fullmatch(r"[0-9a-f]{64}",digest)
                    and isinstance(name,str) and name in ("main","Packet","alloc_error","box","result"), "layout symbol")
        require(len(set(names.values())) == len(names) and names.get(ssa["entry"]) == "main", "layout symbol identity")
        require(isinstance(ssa["functions"],list) and len(ssa["functions"]) == 1, "layout function count")
        fn = ssa["functions"][0]
        keys(fn,"subject parameters result effects source_subjects blocks")
        require(fn["subject"] == ssa["entry"] and isinstance(fn["parameters"],list) and len(fn["parameters"]) <= 4
                and all(t in ("u8","usize") for t in fn["parameters"]) and fn["effects"] in ([],["panic"]), "layout signature")
        value_type(fn["result"])
        require(isinstance(fn["source_subjects"],list) and 1 <= len(fn["source_subjects"]) <= 128, "layout source count")
        sites = set()
        for site in fn["source_subjects"]:
            keys(site,"definition node_ordinal")
            ordinal = number(site["node_ordinal"],2**32-1)
            require(site["definition"] == fn["subject"] and ordinal not in sites, "layout source identity")
            sites.add(ordinal)
        blocks = fn["blocks"]
        require(isinstance(blocks,list) and 1 <= len(blocks) <= 16 and blocks[0]["id"] == 0, "layout blocks")
        by_id, defs, incoming, all_edges = {}, {}, {}, {}
        for block in blocks:
            keys(block,"id parameters instructions terminator")
            bid = number(block["id"],15)
            require(bid not in by_id and isinstance(block["parameters"],list) and isinstance(block["instructions"],list)
                    and len(block["parameters"]) <= 128 and len(block["instructions"]) <= 128, "layout block inventory")
            by_id[bid], incoming[bid] = block, []
            for inst in block["instructions"]:
                keys(inst,"operation results subject")
                require(isinstance(inst["results"],list) and len(inst["results"]) == 1, "layout result count")
            for index,result in [(-1,r) for r in block["parameters"]]+[(i,r) for i,inst in enumerate(block["instructions"]) for r in inst["results"]]:
                keys(result,"id type ownership")
                vid = number(result["id"],127)
                require(vid not in defs and result["ownership"] == "copy", "layout value identity/ownership")
                value_type(result["type"],internal=True)
                require(index != -1 or result["type"] != {"checked":"usize"}, "layout checked block parameter")
                defs[vid] = (bid,index,result["type"])
        require([r["type"] for r in blocks[0]["parameters"]] == fn["parameters"], "layout entry parameters")
        for block in blocks:
            term = block["terminator"]
            require(term["kind"] in ("return","panic","jump","checked_switch"), "layout terminator")
            for edge in edges(term):
                keys(edge,"id target arguments")
                eid,target = number(edge["id"],31),number(edge["target"],15)
                require(eid not in all_edges and target in by_id and target != 0 and isinstance(edge["arguments"],list), "layout edge")
                all_edges[eid] = (block["id"],edge)
                incoming[target].append((block["id"],edge))
        dom, order, pending = {0:{0}}, [0], set(by_id)-{0}
        while pending:
            ready = sorted(b for b in pending if incoming[b] and all(p in dom for p,_ in incoming[b]))
            require(ready,"layout cyclic/unreachable CFG")
            for bid in ready:
                dom[bid] = {bid}|set.intersection(*(dom[p] for p,_ in incoming[bid]))
                pending.remove(bid)
                order.append(bid)
        def operand(vid,bid,index):
            number(vid,127)
            require(vid in defs,"layout missing operand")
            owner,position,ty = defs[vid]
            require(owner in dom[bid] and (owner != bid or position < index),"layout dominance/order")
            return ty
        records = {}
        for bid in order:
            block = by_id[bid]
            for index,inst in enumerate(block["instructions"]):
                subject = inst["subject"]
                if subject is not None:
                    keys(subject,"definition node_ordinal")
                    require(subject["definition"] == fn["subject"] and number(subject["node_ordinal"],2**32-1) in sites,"layout instruction source")
                result,op = inst["results"][0]["type"],inst["operation"]
                kind = op["kind"]
                def get(v): return operand(v,bid,index)
                if kind == "constant":
                    keys(op,"kind type value width" if op["type"] == "usize" else "kind type value")
                    require(result == op["type"] and result in ("u8","usize"),"layout constant type")
                    if result == "usize": require(type(op["width"]) is int and op["width"] == ssa["target_width"],"layout constant width")
                    number(op["value"],255 if result == "u8" else (1<<ssa["target_width"])-1)
                elif kind == "copy":
                    keys(op,"kind value")
                    value_type(result)
                    require(get(op["value"]) == result,"layout copy type")
                else:
                    require(subject is not None,"layout required source")
                    extra = " definition field_ordinals" if kind == "record" else " ordinal" if kind == "field" else " operator" if kind == "checked_binary" else ""
                    keys(op,"kind arguments result_type"+extra)
                    require(isinstance(op["arguments"],list) and len(op["arguments"]) <= 3,"layout argument bound")
                    args = [get(v) for v in op["arguments"]]
                    require(result == ( {"checked":"usize"} if kind in ("checked_binary","checked_bounds") else op["result_type"]),"layout result type")
                    if kind == "record":
                        require(op["definition"] == "Packet" and result == {"nominal":"Packet"} and "Packet" in names.values()
                                and isinstance(op["field_ordinals"],list) and len(op["field_ordinals"]) == len(args) == 3,"layout record shape")
                        ordinals = [number(n,2) for n in op["field_ordinals"]]
                        require(sorted(ordinals) == [0,1,2],"layout record ordinals")
                        shape = [dict(zip(ordinals,args))[n] for n in range(3)]
                        require(not any(isinstance(t,dict) and "nominal" in t for t in shape),"layout recursive record")
                        for t in shape: value_type(t)
                        require("Packet" not in records or records["Packet"] == shape,"layout inconsistent record")
                        records["Packet"] = shape
                    elif kind == "tuple":
                        require(result == {"tuple":args},"layout tuple fields")
                    elif kind == "array":
                        require(result == {"array":{"element":"usize","length":3}} and args == ["usize"]*3,"layout array fields")
                    elif kind == "field":
                        ordinal = number(op["ordinal"],2)
                        require(args == [{"nominal":"Packet"}] and "Packet" in records and result == records["Packet"][ordinal],"layout field projection")
                    else:
                        require(kind in ("checked_binary","checked_bounds") and op["result_type"] == "usize" and fn["effects"] == ["panic"],"layout checked operation")
                        if kind == "checked_binary":
                            require(op["operator"] in ("add","subtract") and args == ["usize","usize"],"layout arithmetic")
                        else:
                            require(args == [{"array":{"element":"usize","length":3}},"usize"],"layout index")
                        require(block["terminator"]["kind"] == "checked_switch" and block["terminator"]["outcome"] == inst["results"][0]["id"],"layout mandatory checked control")
            term,end = block["terminator"],len(block["instructions"])
            if term["kind"] == "checked_switch": require(operand(term["outcome"],bid,end) == {"checked":"usize"},"layout checked control type")
            elif term["kind"] != "jump":
                require(operand(term["value"],bid,end) == ("panic_info" if term["kind"] == "panic" else fn["result"]),"layout exit type")
                require(term["kind"] != "panic" or fn["effects"] == ["panic"],"layout panic effect")
            for which,edge in enumerate(edges(term)):
                params = by_id[edge["target"]]["parameters"]
                require(len(edge["arguments"]) == len(params),"layout edge arity")
                for arg,param in zip(edge["arguments"],params):
                    keys(arg,"kind id")
                    ty = operand(arg["id"],bid,end)
                    if arg["kind"] != "value":
                        require(term["kind"] == "checked_switch" and arg["id"] == term["outcome"] and arg["kind"] == ("checked_success" if which == 0 else "checked_panic"),"layout checked projection")
                        ty = "usize" if which == 0 else "panic_info"
                    require(ty == param["type"],"layout edge type")
        # Resolve the actual construction-derived nominal shape before lowering.
        for _,_,ty in defs.values():
            if ty != "panic_info" and ty != {"checked":"usize"}: memory_layout(ty,ssa["target_width"],records)
        return {"fn":fn,"defs":defs,"incoming":incoming,"edges":all_edges,"records":records}
    except (KeyError,TypeError,IndexError,AttributeError,RecursionError) as error:
        raise ValueError("malformed layout SSA") from error


def memory_layout(ty, width, records):
    """Natural fixed-layout arithmetic independent of native compiler queries."""
    require(type(width) is int and width in (32,64),"layout arithmetic width")
    value_type(ty)
    def visit(t,depth):
        require(depth <= 3,"layout expanded depth")
        if isinstance(t,str):
            size = 1 if t == "u8" else width//8
            return {"size":size,"alignment":size,"offsets":[]},1
        offset,alignment,offsets,leaves = 0,1,[],0
        for field in fields(t,records):
            value_type(field)
            child,count = visit(field,depth+1)
            a = child["alignment"]
            offset = (offset+a-1)//a*a
            offsets.append(offset)
            offset += child["size"]
            alignment = max(alignment,a)
            leaves += count
        require(leaves <= 16,"layout scalar leaf bound")
        return {"size":(offset+alignment-1)//alignment*alignment,"alignment":alignment,"offsets":offsets},leaves
    return visit(ty,0)[0]
