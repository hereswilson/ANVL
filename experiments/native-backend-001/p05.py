"""Object-only cross targets and explicit SSA-projection debug provenance."""
import re

from bridge import canonical, sha256
from batch_common import PLAN, fixtures, marker, object_identity, emit_ir, start, finish, save
from native import file_hash


def decorate(text,cell,target,level):
    if target not in PLAN["targets"] or type(level) is not int or level not in (0,2): raise ValueError("P05 target/level")
    if "!llvm.dbg.cu" in text or "@llvm.used" in text or "@anvl_provenance" in text:
        raise ValueError("preexisting debug/provenance requires explicit handling")
    if "!llvm.module.flags" in text:
        # The pinned MLIR translator emits exactly this version flag. Do not
        # duplicate its key or silently discard an unfamiliar module contract.
        declaration='!llvm.module.flags = !{!0}'
        definition='!0 = !{i32 2, !"Debug Info Version", i32 3}'
        if text.count("!llvm.module.flags") != 1 or declaration not in text or definition not in text:
            raise ValueError("unsupported preexisting module flags")
        text=text.replace(declaration+"\n","").replace(definition+"\n","")
    entry="anvl_probe" if cell["kind"] == "scalar" else "anvl_p03"
    text=re.sub(r'^target datalayout = .*\n','',text,flags=re.M)
    text=re.sub(r'^target triple = .*$',f'target triple = "{target["triple"]}"',text,flags=re.M)
    output=[]; inside=False; decorated=0
    for line in text.splitlines():
        if re.match(r'^define .*@'+entry+r'\(',line):
            if not line.endswith("{"): raise ValueError("unexpected entry declaration")
            line=line[:-1]+"!dbg !10004 {";inside=True;decorated+=1
        elif line.strip() == "}": inside=False
        elif inside and line.split(";",1)[0].strip() and not line.split(";",1)[0].rstrip().endswith(":"):
            line+=", !dbg !10007"
        output.append(line)
    if decorated != 1: raise ValueError("missing or duplicate entry for debug mapping")
    data=marker(cell,target)
    section="__DATA,__anvl_meta" if target["format"] == "MachO" else ".anvl.meta"
    encoded="".join(f"\\{byte:02X}" for byte in data)
    output += [f'@anvl_provenance = private constant [{len(data)} x i8] c"{encoded}", section "{section}"',
               '@llvm.used = appending global [1 x ptr] [ptr @anvl_provenance], section "llvm.metadata"',
               '!llvm.dbg.cu = !{!10000}', '!llvm.module.flags = !{!10008, !10009}',
               f'!10000 = distinct !DICompileUnit(language: 32768, file: !10001, producer: "ANVL M3 experiment", isOptimized: {str(level == 2).lower()}, runtimeVersion: 0, emissionKind: FullDebug)',
               f'!10001 = !DIFile(filename: "verified-ssa.json", directory: "/anvl/probe", checksumkind: CSK_SHA256, checksum: "{sha256(canonical(cell["ssa"]))}")',
               '!10002 = !DISubroutineType(types: !10003)', '!10003 = !{null}',
               f'!10004 = distinct !DISubprogram(name: "{entry}", scope: !10001, file: !10001, line: 1, type: !10002, scopeLine: 1, spFlags: DISPFlagDefinition, unit: !10000)',
               '!10007 = !DILocation(line: 1, column: 1, scope: !10004)',
               '!10008 = !{i32 2, !"Dwarf Version", i32 5}', '!10009 = !{i32 2, !"Debug Info Version", i32 3}']
    return "\n".join(output)+"\n"


def c_object(tools,source,obj,level,debug):
    assembly=obj.with_suffix(".s")
    args=[tools.tools["cc1"],"-quiet","-std=c11","-ffreestanding","-nostdinc","-fno-builtin",
          "-fno-stack-protector","-fno-pic","-fno-pie","-fno-asynchronous-unwind-tables","-m64",
          "-march=x86-64","-mtune=generic","-mno-red-zone",f"-O{level}",
          "-fdebug-prefix-map="+str(source.parent)+"=/anvl/probe"]
    if debug: args += ["-g","-gdwarf-5"]
    tools.checked(args+[source,"-o",assembly])
    tools.checked([tools.tools["as"],"--64","-o",obj,assembly])


def run(tools):
    report=start("P05",tools);report["sdk"]=tools.pins;report["debug_loss_controls"]=0
    report["execution_scope"]="Objects only; no new SDK, linker, runnable platform or support tier. GCC cross targets unavailable."
    for cell in fixtures():
        for route in PLAN["p05"]["routes"]:
            for target in PLAN["targets"][:1] if route == "N03" else PLAN["targets"]:
                for level in PLAN["p05"]["levels"]:
                    name=f'p05-{cell["id"]}-{route}-{target["triple"]}-O{level}'
                    directory=tools.directory/name;directory.mkdir()
                    try:
                        source=emit_ir(tools,cell,route,directory)
                        if route == "N03":
                            data=marker(cell,target)
                            source.write_text(source.read_text()+f'\n__attribute__((used,section(".anvl.meta"))) static const unsigned char anvl_provenance[{len(data)}]={{'+",".join(map(str,data))+"};\n")
                        else:
                            debug_ir=directory/"debug.ll"
                            debug_ir.write_text(decorate(source.read_text(),cell,target,level),encoding="utf-8")
                            source=debug_ir
                        hashes=[]
                        for repeat in range(2):
                            # llc embeds its output name in COFF CodeView data.
                            # Compile identical inputs, then retain separate copies.
                            obj=directory/"compiled.o"
                            if route == "N03": c_object(tools,source,obj,level,True)
                            else:
                                optimized=directory/"optimized.ll"
                                tools.checked([tools.tools["opt"],"-mtriple="+target["triple"],f"-passes=default<O{level}>","-S",source,"-o",optimized])
                                tools.checked([tools.tools["llc"],"-mtriple="+target["triple"],"-filetype=obj",f"-O={level}",optimized,"-o",obj])
                            blob=obj.read_bytes()
                            retained=directory/f"repeat-{repeat}.o";retained.write_bytes(blob)
                            assert object_identity(blob) == (target["format"],target["machine"]),"object target mismatch"
                            assert marker(cell,target) in blob,"lost provenance"
                            headers=tools.checked([tools.tools["llvm-readobj"],"--file-headers","--sections",obj])
                            debug=tools.checked([tools.tools["llvm-dwarfdump"],"--debug-info","--debug-line",obj])
                            assert b"DW_TAG_compile_unit" in debug and b"DW_TAG_subprogram" in debug,"lost debug units"
                            debugpath=directory/f"repeat-{repeat}.debug.txt";debugpath.write_bytes(debug)
                            (directory/f"repeat-{repeat}.headers.txt").write_bytes(headers)
                            hashes.append(file_hash(obj))
                            report["results"].append({"id":name+f"-{repeat}","fixture":cell["id"],"route":route,"target":target,
                                "level":level,"repeat":repeat,"object":str(retained.relative_to(tools.directory)),"object_sha256":hashes[-1],
                                "object_bytes":len(blob),"debug":str(debugpath.relative_to(tools.directory)),"debug_sha256":sha256(debug)})
                            save(tools,"P05",report)
                        assert hashes[0] == hashes[1],"nondeterministic repeated object"
                        stripped=directory/"no-debug.o"
                        if route == "N03": c_object(tools,source,stripped,level,False)
                        else:
                            no_debug=directory/"no-debug.ll"
                            tools.checked([tools.tools["opt"],"--strip-debug","-S",optimized,"-o",no_debug])
                            tools.checked([tools.tools["llc"],"-mtriple="+target["triple"],"-filetype=obj",f"-O={level}",no_debug,"-o",stripped])
                        lost=tools.checked([tools.tools["llvm-dwarfdump"],"--debug-info",stripped])
                        assert b"DW_TAG_subprogram" not in lost and marker(cell,target) in stripped.read_bytes(),"debug-loss control"
                        (directory/"no-debug.txt").write_bytes(lost)
                        report["debug_loss_controls"]+=1
                        print("PASS "+name,flush=True)
                    except (ValueError,RuntimeError,AssertionError) as error:
                        report["failures"].append({"id":name,"error":str(error)[:2048]})
                        print("FAIL "+name+": "+str(error)[:180],flush=True)
                    save(tools,"P05",report)
    if not report["failures"]:
        assert len(report["results"]) == 104 and report["debug_loss_controls"] == 52
    return finish("P05",tools,report)
