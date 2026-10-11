"""Validate measured matrices before summarizing; no performance pass threshold."""
import base64
import csv
import itertools
import json
import pathlib
import statistics
import sys

from check_read_budget import compare

HERE = pathlib.Path(__file__).resolve().parent
EVIDENCE = HERE / "metadata-evidence"


def matrix(text, header, fields, expected):
    if text.count(header) != 1:
        raise ValueError("missing/duplicate header")
    lines = text[text.index(header):].splitlines()
    rows = list(csv.DictReader([line for line in lines if "," in line]))
    seen = set()
    for row in rows:
        key = tuple(row[field] for field in fields)
        if key in seen:
            raise ValueError("duplicate sample")
        seen.add(key)
    if seen != expected:
        raise ValueError("incomplete or unexpected matrix")
    return rows


def positive(row, name):
    value = int(row[name])
    if value <= 0:
        raise ValueError(f"nonpositive {name}")
    return value


def validate_utf8(row):
    if row["engine"] == "reference":
        span = int(row["work"])
        # Prior 8/32-byte preregistration, not inferred from this measurement.
        if int(row["transitions"]) != 74 * span + 22 or int(row["value_elements"]) != 65592 * span + 65556:
            raise ValueError("UTF-8 accounting changed")


def groups(rows, fields, metric, divisor=1):
    grouped = {}
    for row in rows:
        grouped.setdefault(tuple(row[field] for field in fields), []).append(row)
    output = []
    for key, samples in grouped.items():
        values = [positive(row, metric) / (int(row["iterations"]) if metric == "ns" else divisor) for row in samples]
        output.append(dict(zip(fields, key)) | {
            "samples": len(samples), "median": statistics.median(values),
            "min": min(values), "max": max(values),
        })
    return output


def run(platform, evidence=EVIDENCE):
    receipt = json.loads((evidence / f"receipt-{platform}.json").read_text(encoding="utf-8-sig"))
    if receipt["unchanged_inputs"] is not True:
        raise ValueError("changed inputs")

    def load(name):
        envelope = json.loads((evidence / f"{name}-{platform}.envelope.json").read_text(encoding="utf-8-sig"))
        text = base64.b64decode(envelope["stdout"]["data"], validate=True).decode()
        if text.rstrip() != (evidence / f"{name}-{platform}.csv").read_text(encoding="utf-8-sig").rstrip():
            raise ValueError("CSV disagrees with raw runner envelope")
        if envelope["status"] == "timed_out" and name.startswith("full-"):
            return None
        if envelope["status"] != "exited" or envelope["exit_code"] != 0 or envelope["stdout"]["truncated"] or envelope["stderr"]["truncated"]:
            raise ValueError(f"unsuccessful {name}")
        return text

    widths = ("32", "64")
    engines = ("reference", "ssa")
    sizes = ("16", "256", "4096", "65536")
    samples = ("1", "2", "3", "4", "5")
    fields = ("engine", "width", "length", "work", "sample")
    header = "workload,engine,width,length,work,sample,compile_ns,input_ns,run_ns,output_ns,transitions,value_elements,value_bytes"
    reads = matrix(load("reads"), header, fields, set(itertools.product(engines, widths, sizes, ("1", "32"), samples)))
    utf8 = matrix(load("utf8"), header, fields, set(itertools.product(engines, widths, ("65536",), ("0", "8", "32", "256"), samples)))
    for row in utf8:
        validate_utf8(row)
    candidates = ("separate", "fused-flat", "cold-reuse", "hot-reuse")
    metadata = matrix(load("metadata"), "candidate,width,length,reads,sample,iterations,ns,derived_nodes", ("candidate", "width", "length", "reads", "sample"), set(itertools.product(candidates, widths, sizes, ("1", "32"), samples)))
    for row in metadata:
        length, count, iterations = (int(row[k]) for k in ("length", "reads", "iterations"))
        if iterations != (8 if length == 65536 else 64):
            raise ValueError("iteration count changed")
        visits = {"separate": 2 * count, "fused-flat": count, "cold-reuse": 2, "hot-reuse": 0}[row["candidate"]]
        if int(row["derived_nodes"]) != iterations * (length + 1) * visits:
            raise ValueError("derived node count changed")
    full = []
    for width, engine in itertools.product(widths, engines):
        text = load(f"full-{width}-{engine}")
        if text is None:
            full.append({"width": width, "engine": engine, "status": "timed_out"})
        else:
            rows = matrix(text, header, fields, {(engine, width, "65536", "65536", "1")})
            validate_utf8(rows[0])
            full.append(rows[0] | {"status": "complete", "run_ms": positive(rows[0], "run_ns") / 1e6})
    load("allocation")
    allocation = compare(HERE / "read-optimization-evidence" / f"isolated-{platform}.log", evidence / f"allocation-{platform}.csv")
    # Same source workload: uninstrumented timing must retain the old counters too.
    allocation_rows = list(csv.DictReader((evidence / f"allocation-{platform}.csv").read_text(encoding="utf-8-sig").strip().splitlines()))
    for row in reads:
        if row["engine"] != "reference" or row["length"] not in ("16", "65536"):
            continue
        old = next(item for item in allocation_rows if all(item[field] == row[field] for field in ("engine", "width", "length", "sample")) and item["reads"] == row["work"])
        if any(row[field] != old[field] for field in ("transitions", "value_elements", "value_bytes")):
            raise ValueError("uninstrumented read accounting changed")
    return {
        "platform": platform, "scope": "input-bound interpreter measurements plus isolated metadata microexperiment; implementation status belongs to the corresponding run record",
        "reads_ms": groups(reads, fields[:-1], "run_ns", 1e6),
        "utf8_ms": groups(utf8, fields[:-1], "run_ns", 1e6),
        "utf8_input_ms": groups(utf8, fields[:-1], "input_ns", 1e6),
        "metadata_ns_per_batch": groups(metadata, ("candidate", "width", "length", "reads"), "ns"),
        "full_line_single_samples": full, "allocation_gate": allocation,
        "row_counts": {"reads": len(reads), "utf8": len(utf8), "metadata": len(metadata), "full": sum(row["status"] == "complete" for row in full), "allocation": len(allocation_rows)},
    }


if __name__ == "__main__":
    print(json.dumps(run(sys.argv[1], pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else EVIDENCE), indent=2))
