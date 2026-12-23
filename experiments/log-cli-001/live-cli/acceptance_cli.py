"""Replay existing independent acceptance vectors through the actual private CLI."""
import hashlib
import json
import subprocess
import sys
import unittest

import oracle
import test_oracle
from contract_model import error_result


def collect():
    vectors, excluded, returned = {}, [], []
    origin = ""
    analyze, render = test_oracle.analyze, test_oracle.render

    def remember(data, options, human, expected):
        key = (data, json.dumps(options, sort_keys=True), human)
        if key not in vectors:
            vectors[key] = {"data":data, "options":dict(options), "human":human,
                            "expected":expected, "origins":[]}
        assert vectors[key]["expected"] == expected, "inconsistent independent fixture"
        if origin not in vectors[key]["origins"]:
            vectors[key]["origins"].append(origin)

    def observe(data, **options):
        reason = ("model-only counter-width seam; no CLI option" if "counter_max" in options else
                  "model-only Python boolean option type; CLI arguments are strings"
                  if any(type(value) is bool for value in options.values()) else None)
        representable = reason is None
        if not representable:
            excluded.append({"origin":origin, "options":options, "reason":reason})
        try:
            groups = analyze(data, **options)
        except oracle.LogError as error:
            if representable:
                code, message = error_result(error)
                remember(data, options, False, (code, b"", message))
            raise
        if representable:
            remember(data, options, False, (0, render(groups), b""))
            returned.append((groups, data, dict(options)))
        return groups

    def observe_render(groups, *, human=False):
        output = render(groups, human=human)
        if human:
            for result, data, options in returned:
                if result is groups:
                    remember(data, options, True, (0, output, b""))
                    break
            else:
                raise AssertionError("unmapped rendered acceptance input")
        return output

    result = unittest.TestResult()
    test_oracle.analyze, test_oracle.render = observe, observe_render
    try:
        suite = unittest.defaultTestLoader.loadTestsFromTestCase(test_oracle.OracleAcceptance)
        for test in suite:
            origin = test.id()
            if test._testMethodName == "test_oracle_fault_controls_require_specific_wrong_results":
                excluded.append({"origin":origin, "reason":"deliberately mutated oracle, not production expectations"})
                continue
            test.run(result)
    finally:
        test_oracle.analyze, test_oracle.render = analyze, render
    assert result.wasSuccessful(), (result.errors, result.failures)
    return list(vectors.values()), {"baseline_methods_passed":result.testsRun,
                                   "excluded":excluded}


def replay(repo, evidence, diagnose, *, stop_on_failure=False):
    vectors, report = collect()
    if not vectors:
        raise RuntimeError("empty acceptance corpus")
    mapping = {"service":"--service", "min_level":"--min-level", "max_line":"--max-line-bytes",
               "max_depth":"--max-depth", "max_groups":"--max-groups", "max_service":"--max-service-bytes"}
    script = repo / "experiments/log-cli-001/live-cli/anvl_log.py"
    outcomes, inventory = [], []

    def persist():
        (evidence / "acceptance-corpus.json").write_text(json.dumps({
            **report, "planned_vectors":len(vectors), "vectors":inventory, "outcomes":outcomes}, indent=2) + "\n")

    for index, vector in enumerate(vectors):
        name = f"acceptance-{index:03d}"
        flags = [part for key, value in vector["options"].items() for part in (mapping[key], str(value))]
        if vector["human"]:
            flags += ["--format", "table"]
        code, out, err = vector["expected"]
        inventory.append({"name":name, "origins":vector["origins"], "options":flags,
                          "input_hex":vector["data"].hex(), "expected_exit":code,
                          "expected_stdout_hex":out.hex(), "expected_stderr_hex":err.hex()})
    persist()  # Freeze every expected input/output before the first child runs.
    for vector, fixture in zip(vectors, inventory):
        name, flags = fixture["name"], fixture["options"]
        (evidence / (name + ".input")).write_bytes(vector["data"])
        aborted = None
        try:
            result = subprocess.run([sys.executable, "-B", str(script), *flags, "--", "-"],
                                    input=vector["data"], capture_output=True, timeout=90)
            code, out, err = result.returncode, result.stdout, result.stderr
        except subprocess.TimeoutExpired as error:
            code, out, err = None, error.stdout or b"", error.stderr or b""
            aborted = "CLI observation timed out; child was killed; external containment must be rechecked"
        except OSError as error:
            code, out, err = None, b"", b""
            aborted = repr(error)
        (evidence / (name + ".stdout")).write_bytes(out)
        (evidence / (name + ".stderr")).write_bytes(err)
        passed = aborted is None and (code, out, err) == vector["expected"]
        item = {"name":name, "passed":passed, "actual_exit":code,
                "stdout_sha256":hashlib.sha256(out).hexdigest(),
                "stderr_sha256":hashlib.sha256(err).hexdigest()}
        if aborted:
            item["execution_error"] = aborted
        outcomes.append(item)
        persist()  # A diagnostic failure must not erase the actual CLI result.
        if not passed and aborted is None:
            try:
                # Diagnostic replay is not a second acceptance pass or an override.
                item["worker_diagnosis"] = diagnose(name + "-diagnosis", vector["data"], flags)[:2]
            except Exception as error:
                aborted = item["diagnosis_error"] = repr(error)
            persist()
        if aborted or (stop_on_failure and not passed):
            raise RuntimeError(("corpus stopped; failed observation retained", name, aborted))
        print("CORPUS", "PASS" if passed else "FAIL", name, flush=True)
    report.update(unique_vectors=len(vectors), passed=sum(item["passed"] for item in outcomes),
                  failed=sum(not item["passed"] for item in outcomes))
    (evidence / "acceptance-summary.json").write_text(json.dumps(report, indent=2) + "\n")
    assert report["failed"] == 0, report
    return report


def distinct_groups(count):
    """Reverse insertion, independently expected ascending report; fixed duration1."""
    data = b"".join(
        ('{"service":"g%03d","level":"info","duration_ms":1}\n' % index).encode()
        for index in reversed(range(count)))
    groups = [dict(service=f"g{index:03d}", count=1, duration_sum_ms=1, duration_max_ms=1)
              for index in range(count)]
    groups.sort(key=lambda row: row["service"])
    expected = (json.dumps({"groups": groups}, separators=(",", ":")) + "\n").encode()
    return data, (0, expected, b"")
