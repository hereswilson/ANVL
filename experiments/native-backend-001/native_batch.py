"""Sequential broad matrix: retain independent failures, block unsafe dependents."""
import argparse
import importlib
import json
import pathlib
import tempfile
import traceback

from bridge import canonical
from native import HERE, ROOT, NativeTools, file_hash, qualify
from batch_common import PLAN, pins


class SharedPrerequisiteFailure(RuntimeError): pass


def dispatch(order,dependencies,work,update=lambda rows:None):
    results=[];statuses={};shared_failure=False
    for name in order:
        unmet=[dep for dep in dependencies.get(name,[]) if statuses.get(dep) != "passed"]
        if shared_failure or unmet:
            row={"id":name,"status":"blocked_by_prerequisite","dependencies":unmet,"shared_failure":shared_failure}
        else:
            update(results+[{"id":name,"status":"running"}])
            try:
                result=work(name)
                if not isinstance(result,dict) or result.get("status") != "passed": raise ValueError("group returned no verified completion")
                row={"id":name,**result}
            except SharedPrerequisiteFailure as error:
                shared_failure=True;row={"id":name,"status":"failed","shared_failure":True,"error":str(error)}
            except Exception as error:
                row={"id":name,"status":"failed","error":str(error),"traceback":traceback.format_exc()}
        results.append(row);statuses[name]=row["status"];update(results)
    return results


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--groups",nargs="+",choices=PLAN["batch"]["order"],default=PLAN["batch"]["order"])
    args=parser.parse_args();selected=set(args.groups)
    for group in tuple(selected): selected.update(PLAN["batch"]["dependencies"].get(group,[]))
    order=[group for group in PLAN["batch"]["order"] if group in selected]
    directory=pathlib.Path(tempfile.mkdtemp(prefix="batch-",dir=ROOT/"target/native-backend-001"))
    print("Native batch retained: "+str(directory),flush=True)
    report={"schema":"anvl-native-batch/1","status":"running","input_hashes":pins(),"order":order,"results":[]}
    completed={}
    def update(rows):
        report["results"]=rows
        staging=directory/"batch.next.json";staging.write_bytes(canonical(report));staging.replace(directory/"batch.json")
    def work(name):
        used=sum(path.stat().st_size for path in (ROOT/"target/native-backend-001").rglob("*") if path.is_file())
        if used>12884901888: raise SharedPrerequisiteFailure("native experiment scratch exceeds the frozen 12 GiB limit")
        try: tools=NativeTools()
        except ValueError as error: raise SharedPrerequisiteFailure(str(error)) from error
        print("START "+name+" at "+str(tools.directory),flush=True)
        if name == "P04":
            p04=importlib.import_module("p04");p04.run_qualification(tools)
            result=p04.run_source()
            result["qualification"]={"artifact":str(tools.directory/"p04-qualification.json"),"sha256":file_hash(tools.directory/"p04-qualification.json")}
        elif name == "P08": result=importlib.import_module("p08").run(tools,completed["P05"])
        else: result=importlib.import_module(name.lower()).run(tools)
        try: qualify()
        except ValueError as error: raise SharedPrerequisiteFailure(str(error)) from error
        completed[name]=result
        return result
    update([])
    try:
        rows=dispatch(order,PLAN["batch"]["dependencies"],work,update)
        report["status"]="passed" if all(row["status"] == "passed" for row in rows) else "failed"
        if pins() != report["input_hashes"]: report["status"]="failed";report["input_drift"]=True
        update(rows)
    except KeyboardInterrupt:
        report["status"]="interrupted";update(report["results"]);raise
    print(json.dumps({"status":report["status"],"artifact":str(directory/"batch.json")}),flush=True)
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    if not __debug__: raise SystemExit("assertion-disabled batch execution is unsupported")
    raise SystemExit(main())
