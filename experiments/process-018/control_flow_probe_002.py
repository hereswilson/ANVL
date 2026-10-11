"""Finite source-control-flow comparison; literal oracles live in the frozen plan."""
import json
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import unittest


CASES = json.loads(Path(__file__).with_name("control-flow-probe-002.json").read_text(encoding="utf-8"))["cases"]


class ProbeFailure(Exception):
    pass


def python_trace(case, head_test):
    trace, count = [], 0

    def body():
        nonlocal count
        count += 1
        if count > 6:
            raise RuntimeError("Emergency body bound reached; not a semantic success")
        trace.append(f"body:{count}")
        if count == 1 and case["action"] == "fail":
            raise ProbeFailure("body")
        return case["action"] if count == 1 else "normal"

    def condition():
        trace.append(f"test:{count}")
        if case.get("fail_condition"):
            raise ProbeFailure("condition")
        return count < case["limit"]

    try:
        if head_test:
            first = True
            while first or condition():
                first = False
                action = body()
                if action == "continue":
                    continue
                if action == "break":
                    break
        else:
            while True:
                action = body()
                if action == "continue":
                    continue
                if action == "break":
                    break
                if not condition():
                    break
    except ProbeFailure as error:
        trace.append(f"error:{error}")
    return trace


def javascript_traces():
    # Deliberately do not give the compared program any expected answers.
    inputs = [{key: value for key, value in case.items()
               if key in ("id", "limit", "action", "fail_condition")} for case in CASES]
    source = r"""
const cases = JSON.parse(require('node:fs').readFileSync(0, 'utf8'));
class ProbeFailure extends Error {}
const traces = {};
for (const c of cases) {
  const trace = []; let count = 0;
  function condition() {
    trace.push(`test:${count}`);
    if (c.fail_condition) throw new ProbeFailure('condition');
    return count < c.limit;
  }
  try {
    do {
      count++;
      if (count > 6) throw new Error('Emergency body bound reached');
      trace.push(`body:${count}`);
      if (count === 1 && c.action === 'fail') throw new ProbeFailure('body');
      if (count === 1 && c.action === 'continue') continue;
      if (count === 1 && c.action === 'break') break;
    } while (condition());
  } catch (error) {
    if (!(error instanceof ProbeFailure)) throw error;
    trace.push(`error:${error.message}`);
  }
  traces[c.id] = trace;
}
process.stdout.write(JSON.stringify({node:process.version, v8:process.versions.v8, traces}));
"""
    node = shutil.which("node")
    if not node:
        raise RuntimeError("Existing Node executable required; do not silently skip")
    process = subprocess.run([node, "-e", source], input=json.dumps(inputs), text=True,
                             capture_output=True, check=True, timeout=10)
    return json.loads(process.stdout)


class ControlFlowTests(unittest.TestCase):
    def test_native_js_matches_independent_traces(self):
        observations = javascript_traces()["traces"]
        self.assertEqual(set(observations), {case["id"] for case in CASES})
        for case in CASES:
            with self.subTest(case=case["id"]):
                self.assertEqual(observations[case["id"]], case["expected"])

    def test_first_flag_translation_matches_independent_traces(self):
        for case in CASES:
            with self.subTest(case=case["id"]):
                self.assertEqual(python_trace(case, True), case["expected"])

    def test_bottom_test_control_reaches_the_same_assertion(self):
        for case in CASES:
            with self.subTest(case=case["id"]):
                actual = python_trace(case, False)
                if "bottom_test_counterexample" in case:
                    self.assertEqual(actual, case["bottom_test_counterexample"])
                    with self.assertRaises(AssertionError):
                        self.assertEqual(actual, case["expected"])
                else:
                    self.assertEqual(actual, case["expected"])


if __name__ == "__main__":
    if sys.argv[1:] == ["--observe"]:
        print(json.dumps({"python": platform.python_version(), "platform": platform.platform(),
                          "javascript": javascript_traces(),
                          "first_flag_python": {c["id"]: python_trace(c, True) for c in CASES},
                          "bottom_test_python": {c["id"]: python_trace(c, False) for c in CASES}}, indent=2))
    else:
        unittest.main()
