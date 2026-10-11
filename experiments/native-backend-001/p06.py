"""Bounded, exclusive cost measurements; never correctness or support scores."""
import importlib
import json
import math
import os
import platform
import random
import statistics
import struct
import time

import native
from native import NativeTools, file_hash
from bridge import canonical, sha256
from batch_common import PLAN, fixtures, start, finish, save


def parse_time(text):
    fields=text.split()
    if len(fields) != 5: raise ValueError("malformed time sample")
    try:
        elapsed,peak,user,system,code=float(fields[0]),int(fields[1]),float(fields[2]),float(fields[3]),int(fields[4])
    except ValueError as error: raise ValueError("invalid time sample") from error
    if code != 0 or peak<0 or any(not math.isfinite(v) or v<0 for v in (elapsed,user,system)):
        raise ValueError("failed or nonfinite time sample")
    return {"wall_seconds":elapsed,"peak_rss_bytes":peak*1024,"user_seconds":user,"system_seconds":system,"wall_resolution_seconds":0.01}


def expected_checksum(words,iterations,seed):
    if not words or type(iterations) is not int or not 0<=iterations<=1048576 or type(seed) is not int or not 0<=seed<2**32:
        raise ValueError("benchmark domain")
    rounds,remainder=divmod(iterations,len(words))
    total=rounds*sum(sum(row) for row in words)
    total+=sum(sum(words[(seed+i)%len(words)]) for i in range(remainder))
    return total % (1<<64)


def driver(kind):
    if kind not in ("scalar","layout"): raise ValueError("benchmark driver kind")
    cols=3 if kind == "scalar" else 128
    declaration="extern u64 anvl_probe(u64,u64,u64);" if kind == "scalar" else "extern void anvl_p03(const u64*,u64*);"
    invoke="sum += anvl_probe(rows[index][0],rows[index][1],rows[index][2]);" if kind == "scalar" else "u64 output[129]={0}; anvl_p03(rows[index],output); for(u64 col=0;col<129;col++) sum+=output[col];"
    validate_rows="for(u64 r=0;r<count;r++) if(rows[r][0]>1 || rows[r][1]>255 || rows[r][2]>255) return 2;" if kind == "scalar" else "for(u64 r=0;r<count;r++) for(u64 c=4;c<128;c++) if(rows[r][c]!=0) return 2;"
    return f'''typedef unsigned long long u64;
_Static_assert(sizeof(u64)==8 && sizeof(long)==8, "private benchmark ABI");
{declaration}
static long call3(long n,long a,long b,long c) {{ long r; __asm__ volatile("syscall" : "=a"(r) : "a"(n),"D"(a),"S"(b),"d"(c) : "rcx","r11","memory"); return r; }}
static int read_exact(void *data,u64 bytes) {{ u64 used=0; while(used<bytes) {{ long n=call3(0,0,(long)((char*)data+used),bytes-used); if(n<=0) return 0; used+=(u64)n; }} return 1; }}
static u64 rows[64][{cols}];
u64 anvl_run(u64 argc,char **argv) {{
 (void)argv; u64 header[3]; if(argc!=1 || !read_exact(header,sizeof(header))) return 2;
 u64 iterations=header[0],count=header[1],seed=header[2];
 if(iterations>1048576 || count==0 || count>64 || seed>4294967295ULL) return 2;
 if(!read_exact(rows,count*{cols}*8)) return 2;
 {validate_rows}
 char extra; if(call3(0,0,(long)&extra,1)!=0) return 2;
 u64 sum=0;
 for(u64 i=0;i<iterations;i++) {{ u64 index=(seed+i)%count; {invoke} }}
 u64 used=0; while(used<8) {{ long n=call3(1,1,(long)((char*)&sum+used),8-used); if(n<=0) return 2; used+=(u64)n; }}
 return 0;
}}
'''


class MeasuredTools(NativeTools):
    def __init__(self,base):
        self.__dict__=base.__dict__
        self.measurements=[]

    def link(self,obj,executable):
        self.checked([self.tools["ld"],"-m","elf_x86_64","-static","--build-id=none","-z","noexecstack",
                      "-e","_start","-o",executable,self.runner_object,self.directory/"start.o",obj])

    def run(self,argv,data=b"",timeout=60,pass_fds=()):
        sample=self.directory/f"time-{len(self.measurements)}.txt"
        wrapped=[self.tools["time"],"-f","%e %M %U %S %x","-o",sample,"--",*argv]
        result=NativeTools.run(self,wrapped,data,timeout,pass_fds)
        metric={"argv":list(map(str,argv)),"sample":sample.name,"exit":result[0],
                "outer_wall_seconds":self.commands[-1]["elapsed_seconds"]}
        if result[0] == 0 and sample.exists(): metric.update(parse_time(sample.read_text()))
        self.measurements.append(metric)
        return result


def run(base):
    tools=MeasuredTools(base);report=start("P06",tools)
    report["host"]={"platform":platform.platform(),"logical_cpus":os.cpu_count(),"clock_resolution_seconds":time.get_clock_info("perf_counter").resolution}
    report["scope"]="Per-tool and whole-contained-command costs. Runtime peak RSS includes containment, not isolated guest RSS. Driver/transport costs are retained; no application or cross-ISA ranking."
    cells=fixtures();jobs=[(cell,route,level) for cell in cells for route in PLAN["p06"]["routes"] for level in (0,2)]
    for repetition in range(6):
        ordered=jobs.copy();random.Random(31004+repetition).shuffle(ordered)
        for cell,route,level in ordered:
            name=f'p06-{cell["id"]}-{route}-O{level}-r{repetition}'
            try:
                runner=tools.directory/("runner-"+cell["kind"]+".c");runner.write_text(driver(cell["kind"]))
                tools.runner_object=runner.with_suffix(".o")
                tools.c_object(runner,tools.runner_object,0,"gnu11")
                tools.checked([tools.tools["as"],"--64","-o",tools.directory/"start.o",native.HERE/"start.s"])
                start_sample=len(tools.measurements);started=time.perf_counter_ns();load_before=os.getloadavg()
                previous=native.lower
                try:
                    if cell["kind"] == "layout": native.lower=importlib.import_module("layout-emit").lower
                    exe=tools.compile(cell["ssa"],route,level,name)
                finally: native.lower=previous
                compile_ns=time.perf_counter_ns()-started
                compile_samples=tools.measurements[start_sample:].copy()
                expected=cell["words"];cols=3 if cell["kind"] == "scalar" else 128
                rows=[[int(v) for v in row]+[0]*(cols-len(row)) for row in cell["request"]["inputs"]]
                runtime=[]
                for iterations in (0,1048576):
                    seed=31004+repetition
                    data=struct.pack("<3Q",iterations,len(rows),seed)+b"".join(struct.pack(f"<{cols}Q",*row) for row in rows)
                    code,out,err=tools.execute_bytes(exe,data)
                    assert code == 0 and out == struct.pack("<Q",expected_checksum(expected,iterations,seed)),(name,iterations,code,err)
                    runtime.append({"iterations":iterations,"input_sha256":sha256(data),"stdout_sha256":sha256(out),"measurement":tools.measurements[-1]})
                row={"id":name,"fixture":cell["id"],"route":route,"level":level,"repetition":repetition,"warmup":repetition == 0,
                     "compile_pipeline_ns":compile_ns,"compile_samples":compile_samples,"runtime":runtime,"load_before":load_before,"load_after":os.getloadavg(),
                     "object_bytes":(exe.parent/"probe.o").stat().st_size,"executable_bytes":exe.stat().st_size,"executable_sha256":file_hash(exe),
                     "driver_sha256":file_hash(runner),"driver_input_storage_bytes":64*cols*8,"driver_output_storage_bytes":8 if cols == 3 else 129*8}
                report["results"].append(row)
                print("PASS "+name,flush=True)
            except (ValueError,RuntimeError,AssertionError) as error:
                report["failures"].append({"id":name,"error":str(error)[:2048]})
                print("FAIL "+name+": "+str(error)[:160],flush=True)
            save(tools,"P06",report)
    if not report["failures"]:
        assert len(report["results"]) == 72
        report["summaries"]=[]
        for cell,route,level in jobs:
            rows=[r for r in report["results"] if (r["fixture"],r["route"],r["level"]) == (cell["id"],route,level) and not r["warmup"]]
            assert len(rows) == 5
            values={"compile_pipeline_ns":[r["compile_pipeline_ns"] for r in rows],
                    "compiler_child_peak_rss_bytes":[max(s["peak_rss_bytes"] for s in r["compile_samples"]) for r in rows],
                    "startup_outer_seconds":[r["runtime"][0]["measurement"]["outer_wall_seconds"] for r in rows],
                    "workload_outer_seconds":[r["runtime"][1]["measurement"]["outer_wall_seconds"] for r in rows],
                    "contained_workload_peak_rss_bytes":[r["runtime"][1]["measurement"]["peak_rss_bytes"] for r in rows]}
            report["summaries"].append({"fixture":cell["id"],"route":route,"level":level,
                "statistics":{key:{"min":min(v),"median":statistics.median(v),"max":max(v)} for key,v in values.items()},
                "timer_floor":"GNU time wall/CPU samples have 0.01 s resolution; outer monotonic timings include harness startup. No automatic ranking or baseline subtraction."})
    return finish("P06",tools,report)
