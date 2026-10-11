"""Bounded LLVM UB interpretation; no native backend or language semantics."""
import importlib
import json
import re
import struct

from bridge import canonical, request, sha256, verify_response
from lower import CONTRACT, lower
from native import HERE, ROOT, NativeTools, decode as scalar_decode, file_hash, qualify

PLAN = json.loads((HERE / "p04-plan.json").read_bytes())


def classify(stage, code, stdout, stderr):
    if code == "timeout": return "outer-timeout"
    if type(code) is not int or code < 0 or code > 255 or stdout:
        return "tool-failure"
    if stage == "verify":
        if code == 0 and not stderr: return "verified"
        if code == 1 and (b" error:" in stderr or b"assembly parsed, but does not verify as correct!" in stderr):
            return "malformed-ir"
        return "tool-failure"
    if stage != "interpret": return "tool-failure"
    if code == 1:
        stderr = re.sub(rb"\AStacktrace:\n(?:#[0-9]+[^\n]*\n)+", b"", stderr)
        if stderr.startswith(b"Immediate UB detected: "): return "immediate-ub"
        if b"resulted in poison return value." in stderr: return "poison-return"
        if any(stderr.startswith(b"Error: " + message + b"\n") for message in (
            b"Maximum stack depth exceeded.", b"Exceeded maximum number of execution steps.",
            b"Insufficient stack space.")):
            return "resource-limit"
    return "tool-failure" if stderr else "returned:" + str(code)


def wrapper(kind, rows, expected, flip=False):
    """Validation-only LLVM main, appended AFTER candidate optimization.

    Exact output words encode the complete closed scalar/layout observations.
    No expected value is given to an emitter. All input and output memory is
    initialized; no target padding or unproved pointer attribute is observed.
    """
    if kind not in ("scalar", "layout") or not isinstance(rows, list) or not 1 <= len(rows) <= 64 or len(expected) != len(rows):
        raise ValueError("P04 wrapper shape")
    count = 1 if kind == "scalar" else 129
    for inputs, words in zip(rows, expected):
        if (not isinstance(inputs, list) or len(inputs) > (3 if kind == "scalar" else 128)
            or not isinstance(words, list) or len(words) != count
            or any(type(v) is not int or not 0 <= v < 2**64 for v in inputs + words)):
            raise ValueError("P04 wrapper words")
    lines = ["define i32 @main() {", "entry:"]
    if kind == "layout":
        lines += ["%input = alloca [128 x i64], align 8", "%output = alloca [129 x i64], align 8"]
    for row, (inputs, words) in enumerate(zip(rows, expected)):
        words = words.copy()
        if flip and row == 0: words[0] ^= 1
        if kind == "scalar":
            args = inputs + [0] * (3-len(inputs))
            lines += [f"%actual{row} = call i64 @anvl_probe(" + ", ".join(f"i64 {v}" for v in args) + ")",
                      f"%ok{row} = icmp eq i64 %actual{row}, {words[0]}"]
        else:
            lines += ["store [128 x i64] zeroinitializer, ptr %input, align 8",
                      "store [129 x i64] zeroinitializer, ptr %output, align 8"]
            for col, value in enumerate(inputs):
                lines += [f"%in{row}_{col} = getelementptr [128 x i64], ptr %input, i64 0, i64 {col}",
                          f"store i64 {value}, ptr %in{row}_{col}, align 1"]
            lines += ["call void @anvl_p03(ptr %input, ptr %output)"]
            for col, value in enumerate(words):
                lines += [f"%out{row}_{col} = getelementptr [129 x i64], ptr %output, i64 0, i64 {col}",
                          f"%actual{row}_{col} = load i64, ptr %out{row}_{col}, align 1",
                          f"%eq{row}_{col} = icmp eq i64 %actual{row}_{col}, {value}",
                          f"%all{row}_{col} = and i1 %eq{row}_{col}, " + ("true" if col == 0 else f"%all{row}_{col-1}")]
            lines += [f"%ok{row} = and i1 %all{row}_128, true"]
        lines += [f"br i1 %ok{row}, label %next{row}, label %bad{row}",
                  f"bad{row}:", f"ret i32 {42+row}", f"next{row}:"]
    return "\n".join(lines + ["ret i32 0", "}", ""])


def inputs():
    paths = {"p04.py", "test-p04.py", "p04-plan.json", "native.py", "lower.py", "bridge.py",
             "scalar-native-contract.json", "fixtures-p01-p02.json", "scalar-results.json",
             "local-sdk.json", "toolchain-runtime.json", "layout-native-plan.json", "layout-native.py",
             "layout-emit.py", "layout-lower.py", "layout.py", "layout-fixture-freeze.json",
             "p03-layout-contract.json", "test-layout-emission.py"}
    paths.update(json.loads((HERE/"layout-fixture-freeze.json").read_bytes())["input_hashes"])
    return {path:file_hash(HERE/path) for path in sorted(paths)}


def run_ir(tools, path, steps):
    code, out, err = tools.run([tools.tools["llvm-as"], path, "-o", path.with_suffix(".bc")])
    verification = classify("verify", code, out, err)
    path.with_suffix(".verify.stderr").write_bytes(err)
    result = {"ir_sha256":file_hash(path), "verification":verification, "verifier_exit":code}
    if verification != "verified":
        result["outcome"] = verification
        return result
    config = PLAN["execution"]
    command = [tools.tools["llubi"], "--entry-function=main", "--seed="+str(config["seed"]),
               "--undef-behavior="+config["undef_behavior"], "--max-mem="+str(config["max_memory_bytes"]),
               "--max-stack-depth="+str(config["max_stack_depth"]), "--max-steps="+str(steps), path]
    code, out, err = tools.run(command)
    path.with_suffix(".stdout").write_bytes(out)
    path.with_suffix(".stderr").write_bytes(err)
    result.update({"exit":code, "outcome":classify("interpret", code, out, err),
                   "stdout_sha256":sha256(out), "stderr_sha256":sha256(err)})
    return result


def save(tools, filename, report):
    report["commands_sha256"] = file_hash(tools.directory/"commands.json")
    (tools.directory/filename).write_bytes(canonical(report))


def finish(tools, filename, report):
    qualify()
    if inputs() != report["input_hashes"]: raise ValueError("P04 inputs changed during execution")
    report["status"] = "passed"
    save(tools, filename, report)
    print(json.dumps({"status":"passed", "evidence":str(tools.directory/filename)}), flush=True)


def run_qualification(tools):
    if file_hash(tools.tools["llubi"]) != PLAN["research"]["llubi_sha256"]:
        raise ValueError("P04 interpreter identity")
    report = {"schema":"anvl-native-p04-qualification/1", "status":"running",
              "input_hashes":inputs(), "results":[], "native_executions":0}
    header = f'target triple = "{CONTRACT["native_triple"]}"\ntarget datalayout = "{CONTRACT["data_layout"]}"\n'
    for case in PLAN["qualification"]["cases"]:
        directory = tools.directory/case["id"]
        directory.mkdir()
        raw = directory/"raw.ll"
        raw.write_text(header+case["ir"], encoding="utf-8")
        for stage in case["stages"]:
            path = directory/(stage+".ll")
            if stage != "raw":
                tools.checked([tools.tools["opt"], "-passes=default<"+stage+">", "-S", raw, "-o", path])
            row = {"id":case["id"], "stage":stage, **run_ir(tools,path,PLAN["execution"]["qualification_max_steps"])}
            row["required_outcome"] = case["expected"] if stage == "raw" or case["post_optimization"] == "same-outcome" else "record-only-no-equivalence-credit"
            report["results"].append(row)
            save(tools,"p04-qualification.json",report)
            assert row["verification"] == ("malformed-ir" if case["expected"] == "malformed-ir" else "verified"), row
            if row["required_outcome"] != "record-only-no-equivalence-credit":
                assert row["outcome"] == row["required_outcome"], row
            print(f'P04 tool {case["id"]}/{stage}: {row["outcome"]}', flush=True)
    assert len(report["results"]) == 44
    finish(tools,"p04-qualification.json",report)


def scalar_corpus(tools):
    producer = ROOT/"target/native-backend-001/bridge-linux/debug/anvl-native-probe-bridge"
    old = json.loads((HERE/"scalar-results.json").read_bytes())
    if file_hash(producer) != old["exhaustive"]["producer_sha256"]:
        raise ValueError("P04 scalar producer drift")
    for path, digest in old["input_hashes"].items():
        if file_hash(HERE/path) != digest: raise ValueError("P04 scalar input drift: "+path)
    fixtures = json.loads((HERE/"fixtures-p01-p02.json").read_bytes())
    for fixture in fixtures["arithmetic"]+[fixtures["branch"]]:
        for width in (32,64):
            sent = request(fixture,width,fixture.get("arguments",[[0,0],[1,0],[255,1],[255,2],[127,2]]))
            code,out,err = tools.run([producer],canonical(sent))
            assert code == 0 and not err,("scalar producer",code,err)
            response = json.loads(out)
            ssa = verify_response(sent,response)
            expected = [r["ssa"] for r in response["observations"]]
            words = []
            for observation in expected:
                outcome = observation["outcome"]
                if "panic" in outcome:
                    panic = outcome["panic"]
                    word = (1<<63) | (panic["node_ordinal"]<<8) | (1 if panic["payload"] == "Overflow" else 2)
                else: word = int(outcome["return"]["value"])
                assert canonical(scalar_decode(word,ssa,sent["id"])) == canonical(observation)
                words.append([word])
            yield {"kind":"scalar", "sent":sent, "response":response, "ssa":ssa,
                   "rows":[[int(v) for v in row] for row in sent["inputs"]], "words":words,
                   "expected":expected, "producer_sha256":file_hash(producer)}


def source_corpus(tools):
    yield from scalar_corpus(tools)
    adapter = importlib.import_module("layout-native")
    frame = importlib.import_module("test-layout-emission").frame
    producer = ROOT/"target/native-backend-001/bridge-linux/debug/anvl-native-layout-bridge"
    for case,sent,response,ssa in adapter.exported(producer):
        expected = [r["ssa"] for r in response["observations"]]
        wire = b"".join(frame(obs) for obs in expected)
        assert canonical(adapter.decode(wire,ssa,case["id"])) == canonical(expected)
        yield {"kind":"layout", "sent":sent, "response":response, "ssa":ssa, "rows":sent["inputs"],
               "words":[list(row) for row in struct.iter_unpack("<129Q",wire)], "expected":expected,
               "producer_sha256":file_hash(producer)}


def run_source():
    tools = NativeTools()
    print("P04 source attempt: "+str(tools.directory),flush=True)
    report = {"schema":"anvl-native-p04-source/1", "status":"running", "input_hashes":inputs(),
              "results":[], "complete_observation_comparisons":0, "mismatch_controls":0, "native_executions":0}
    for cell in source_corpus(tools):
        kind,sent,ssa = cell["kind"],cell["sent"],cell["ssa"]
        emitter = lower if kind == "scalar" else importlib.import_module("layout-emit").lower
        for route in PLAN["source_coverage"]["routes"]:
            name = f'{kind}-{sent["id"]}-{ssa["target_width"]}-{route}'
            directory = tools.directory/name
            directory.mkdir()
            for key in ("sent","response","ssa","expected"):
                (directory/(key+".json")).write_bytes(canonical(cell[key]))
            source = directory/("input.mlir" if route == "N01" else "input.ll")
            source.write_text(emitter(ssa,route),encoding="utf-8")
            raw = source
            if route == "N01":
                legal,raw = directory/"legal.mlir",directory/"input.ll"
                tools.checked([tools.tools["mlir-opt"],"--convert-arith-to-llvm","--convert-cf-to-llvm",
                               "--convert-func-to-llvm","--reconcile-unrealized-casts",source,"-o",legal])
                tools.checked([tools.tools["mlir-translate"],"--mlir-to-llvmir",legal,"-o",raw])
            for stage in PLAN["source_coverage"]["stages"]:
                candidate = raw
                if stage != "raw":
                    candidate = directory/(stage+".ll")
                    tools.checked([tools.tools["opt"],"-passes=default<"+stage+">","-S",raw,"-o",candidate])
                row = {"id":name, "stage":stage, "kind":kind, "width":ssa["target_width"], "route":route,
                       "observations":len(cell["expected"]), "observation_sha256":sha256(canonical(cell["expected"])),
                       "request_sha256":sha256(canonical(sent)), "ssa_sha256":sha256(canonical(ssa)),
                       "source_sha256":file_hash(source), "candidate_sha256":file_hash(candidate),
                       "producer_sha256":cell["producer_sha256"]}
                for label,flip in (("baseline",False),("changed_oracle_word",True)):
                    path = directory/(stage+"-"+label+".ll")
                    text = wrapper(kind,cell["rows"],cell["words"],flip)
                    path.write_text(candidate.read_text()+"\n"+text,encoding="utf-8")
                    row[label] = {"wrapper_sha256":sha256(text.encode()),
                                  **run_ir(tools,path,PLAN["execution"]["source_max_steps"])}
                report["results"].append(row)
                save(tools,"p04-source.json",report)
                assert row["baseline"]["outcome"] == "returned:0",row
                assert row["changed_oracle_word"]["outcome"] == "returned:42",row
                report["complete_observation_comparisons"] += len(cell["expected"])
                report["mismatch_controls"] += 1
                save(tools,"p04-source.json",report)
                print(f'P04 source {name}/{stage}: {len(cell["expected"])} exact observations plus mismatch control',flush=True)
    assert len(report["results"]) == 180 and report["complete_observation_comparisons"] == 2196
    assert report["mismatch_controls"] == 180
    finish(tools,"p04-source.json",report)
    return {"status":"passed","artifact":str(tools.directory/"p04-source.json"),"sha256":file_hash(tools.directory/"p04-source.json")}
