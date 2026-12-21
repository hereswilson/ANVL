import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import deploy


PAGE = b'<script type="application/octet-stream" id="wasm">AGFzbQEAAAA=</script>'
NODE = dict(wasm_bytes=8, wasm_sha256="93a44bbb96c751218e4c00d479e4c14358122a389acca16205b1e4d0dc5f9476",
            wasm_memory_bytes=65536,
            read_decode_ms=1, compile_ms=2, instantiate_ms=3, first_call_ms=4, first_result_ms=10,
            result=0, checks=10, node="v26.15.0", v8="14.9.1-node.1", rss_bytes=400, heap_used_bytes=123)
# Literal validator answers, independent of the benchmark's case list.
ANSWERS = {"42 10 100 true true": 0, "10 10 100 true true": 0, "100 10 100 true true": 0,
           "255 255 255 true true": 0, "0 10 100 false true": 1, "255 10 100 true false": 1,
           "42 100 10 false false": 2, "42 100 10 true true": 2, "9 10 100 true true": 3,
           "101 10 100 true true": 4}


def replace_reply(index, field, value):
    def change(i, reply):
        if i == index:
            reply[field] = value
    return change


class DeployTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        self.page = self.root / "page with spaces.html"
        self.native = self.root / "native.exe"
        self.node = self.root / "node.exe"
        self.helper = self.root / "deploy-wasm.mjs"
        for path, content in ((self.page, PAGE), (self.native, b"app"), (self.node, b"node"),
                              (self.helper, b"fixture")):
            path.write_bytes(content)

    def invoke(self, repeat=1, change=None):
        self.out, self.calls = io.StringIO(), []
        self.errors = io.StringIO()

        def measure(command, timeout):
            self.assertTrue(0 < timeout <= 60)
            self.calls.append(command)
            index = len(self.calls) - 1
            pair = max(0, (index - 10) // 2)
            if command[0] == str(self.native):
                answer = ANSWERS[" ".join(command[1:])]
                wall = 0.9 if index < 10 else [0.003, 0.001, 0.008][pair]
                reply = [0, f"{answer}\n", "", wall, None]
            else:
                self.assertEqual(command, [str(self.node), str(self.helper), str(self.page)])
                read = [1, 6, 3][pair]
                report = dict(NODE, read_decode_ms=read, first_result_ms=read + 9)
                reply = [0, json.dumps(report) + "\n", "", [0.040, 0.080, 0.020][pair], 700]
            if change:
                change(index, reply)
            return tuple(reply)

        with patch.object(deploy, "HELPER", self.helper), patch.object(deploy.shutil, "which", return_value=str(self.node)), \
             patch.object(deploy.bench, "measure", side_effect=measure), \
             contextlib.redirect_stdout(self.out), contextlib.redirect_stderr(self.errors):
            deploy.main(["--page", str(self.page), "--native", str(self.native), "--repeat", str(repeat)])
        return json.loads(self.out.getvalue())

    def reject(self, change, repeat=1):
        with self.assertRaises(SystemExit) as error:
            self.invoke(repeat, change)
        self.assertNotEqual(error.exception.code, 0)
        self.assertEqual(self.out.getvalue(), "")
        self.assertTrue(self.errors.getvalue())

    def test_order_units_and_independent_medians(self):
        result = self.invoke(3)
        self.assertEqual(self.errors.getvalue(), "")
        self.assertNotIn(self.root.name, self.out.getvalue())
        self.assertEqual(self.calls[0][1:], ["42", "10", "100", "true", "true"])
        self.assertCountEqual([" ".join(c[1:]) for c in self.calls[:10]], ANSWERS.keys())
        self.assertEqual([c[0] for c in self.calls[10:]], [str(p) for p in
                         (self.native, self.node, self.node, self.native, self.native, self.node)])
        for i in (10, 13, 14):
            self.assertEqual(self.calls[i], self.calls[0])
        self.assertEqual((result["page_bytes"], result["wasm_bytes"], result["native_bytes"]), (len(PAGE), 8, 3))
        self.assertEqual(result["wasm_sha256"], NODE["wasm_sha256"])
        self.assertEqual((result["node"], result["v8"]), (NODE["node"], NODE["v8"]))
        rows = result["samples"]
        self.assertEqual([r["first_result_ms"] for r in rows], [10, 15, 12])
        self.assertEqual([r["native_wall_ms"] for r in rows], [3, 1, 8])
        self.assertEqual([r["node_wall_ms"] for r in rows], [40, 80, 20])
        self.assertIsNone(rows[0]["native_peak_bytes"])
        self.assertEqual([r["wasm_memory_bytes"] for r in rows], [65536] * 3)
        self.assertEqual([rows[0][k] for k in ("node_peak_bytes", "rss_bytes", "heap_used_bytes")], [700, 400, 123])
        self.assertEqual(result["medians"], dict(native_wall_ms=3, node_wall_ms=40, read_decode_ms=3,
                         compile_ms=2, instantiate_ms=3, first_call_ms=4, first_result_ms=12))

    def test_memory_capacity_is_optional_page_aligned_and_stable(self):
        for value in (None, 0, 131072):
            raw = json.dumps(dict(NODE, wasm_memory_bytes=value))
            sample = self.invoke(change=replace_reply(11, 1, raw))["samples"][0]
            self.assertEqual(sample["wasm_memory_bytes"], value)
        for bad in (True, False, -65536, 65535, 65537, 65536.0, "65536"):
            with self.subTest(bad=bad):
                self.reject(replace_reply(11, 1, json.dumps(dict(NODE, wasm_memory_bytes=bad))))
        self.reject(replace_reply(12, 1, json.dumps(dict(NODE, wasm_memory_bytes=None))), 2)

    def test_strict_node_receipt(self):
        for key in NODE:
            with self.subTest(missing=key):
                self.reject(replace_reply(11, 1, json.dumps({k: v for k, v in NODE.items() if k != key})))
        for key, bad in (("result", False), ("result", 1), ("checks", 6), ("checks", 10.0),
                         ("checks", 7), ("checks", 9), ("checks", 11),
                         ("compile_ms", True), ("read_decode_ms", "1"), ("first_call_ms", -1),
                         ("instantiate_ms", float("nan")), ("first_result_ms", float("inf")),
                         ("first_result_ms", 10.001), ("rss_bytes", 0), ("heap_used_bytes", True),
                         ("node", " "), ("v8", 12), ("wasm_bytes", 9), ("wasm_sha256", "a" * 64),
                         ("extra", 1)):
            with self.subTest(key=key, bad=bad):
                self.reject(replace_reply(11, 1, json.dumps(dict(NODE, **{key: bad}))))
        for raw in ("{}", "[]", "garbage", json.dumps(NODE) + "{}",
                    '{"checks":10,' + json.dumps(NODE)[1:]):
            with self.subTest(raw=raw):
                self.reject(replace_reply(11, 1, raw))

    def test_direct_time_within_rounding_tolerance_is_retained(self):
        raw = json.dumps(dict(NODE, checks=10, first_result_ms=10.00009))
        result = self.invoke(change=replace_reply(11, 1, raw))
        self.assertEqual(result["medians"]["first_result_ms"], 10.00009)
        self.assertEqual(result["samples"][0]["checks"], 10)

    def test_reject_failed_or_inconsistent_process_even_late(self):
        for index, field, bad in ((6, 1, "1\n"), (10, 1, "0\nextra"), (13, 1, "1\n"), (12, 0, -9),
                                  (11, 2, "warning"), (10, 2, "\n"), (10, 0, 1), (10, 3, False),
                                  (11, 3, 0.001), (10, 4, False), (11, 3, float("nan")),
                                  (12, 1, json.dumps(dict(NODE, node="v26.15.1")))):
            with self.subTest(index=index, field=field, bad=bad):
                self.reject(replace_reply(index, field, bad), 2)
        self.reject(None, 0)
        self.assertEqual(self.calls, [])

    def test_artifacts_must_stay_bound(self):
        for path in (self.page, self.native, self.helper):
            original = path.read_bytes()
            with self.subTest(name=path.name):
                self.reject(lambda i, r: path.write_bytes(original + b" ") if i == 11 else None)
            path.write_bytes(original)
        for page in (PAGE + PAGE, PAGE.replace(b"AGFz", b"!GFz"), b"<html></html>"):
            self.page.write_bytes(page)
            self.reject(None)
            self.assertEqual(self.calls, [])
