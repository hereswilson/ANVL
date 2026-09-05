"""Frozen, experiment-only host fault injections; never expected observations."""


def mutate_text(text, route, fault):
    if fault in ("panic_prefix","copyback"): return text
    if fault not in ("missing","reordered","extra","wrong_response_use"): raise ValueError("unknown host fault")
    if route == "N03":
        needle = "out[0]=anvl_trace(args[0]);"
        if fault == "missing": body = "return a;"
        elif fault == "reordered": body = "anvl_trace(a==1 ? 2 : a==2 ? 1 : a); return a;"
        elif fault == "extra": body = "anvl_trace(200); return anvl_trace(a);"
        else: body = "anvl_trace(a); return 0;"
        wrapper = "static u64 anvl_fault_trace(u64 a){"+body+"}\n"
        assert text.count(needle) == 1 and text.count("extern u64 anvl_trace(u64);\n") == 1
        return text.replace(needle,"out[0]=anvl_fault_trace(args[0]);").replace("extern u64 anvl_trace(u64);\n","extern u64 anvl_trace(u64);\n"+wrapper)
    if route == "N02":
        needle = "call i64 @anvl_trace(i64 %a)"
        body = []
        if fault == "reordered":
            body += ["%one = icmp eq i64 %a, 1","%two = icmp eq i64 %a, 2",
                     "%b = select i1 %two, i64 1, i64 %a","%arg = select i1 %one, i64 2, i64 %b"]
        if fault == "extra": body += ["call i64 @anvl_trace(i64 200)"]
        if fault != "missing": body += ["%r = call i64 @anvl_trace(i64 "+("%arg" if fault == "reordered" else "%a")+")"]
        body += ["ret i64 "+("%a" if fault in ("missing","reordered") else "0" if fault == "wrong_response_use" else "%r")]
        wrapper = "define private i64 @anvl_fault_trace(i64 %a) {\n"+"\n".join(body)+"\n}\n"
        assert text.count(needle) == 1
        return text.replace(needle,"call i64 @anvl_fault_trace(i64 %a)")+wrapper
    if route != "N01": raise ValueError("unknown host route")
    needle = "func.call @anvl_trace(%a)"
    body = []
    if fault == "reordered":
        body += ["%one = arith.constant 1 : i64","%two = arith.constant 2 : i64",
                 "%isone = arith.cmpi eq, %a, %one : i64","%istwo = arith.cmpi eq, %a, %two : i64",
                 "%b = arith.select %istwo, %one, %a : i64","%arg = arith.select %isone, %two, %b : i64"]
    if fault == "extra": body += ["%extra = arith.constant 200 : i64","%ignored = func.call @anvl_trace(%extra) : (i64) -> i64"]
    if fault != "missing": body += ["%r = func.call @anvl_trace("+("%arg" if fault == "reordered" else "%a")+") : (i64) -> i64"]
    if fault == "wrong_response_use": body += ["%zero = arith.constant 0 : i64"]
    body += ["func.return "+("%a" if fault in ("missing","reordered") else "%zero" if fault == "wrong_response_use" else "%r")+" : i64"]
    wrapper = "func.func private @anvl_fault_trace(%a: i64) -> i64 {\n"+"\n".join(body)+"\n}\n"
    assert text.count(needle) == 1 and text.endswith("}\n")
    return text.replace(needle,"func.call @anvl_fault_trace(%a)")[:-2]+wrapper+"}\n"


def mutate_runner(text, fault):
    if fault not in ("panic_prefix","copyback"): return text
    needle = "anvl_p03(args,out+2);"
    assert text.count(needle) == 1
    return text.replace(needle,needle+(" anvl_trace(77);" if fault == "panic_prefix" else " out[3]=0;"))
