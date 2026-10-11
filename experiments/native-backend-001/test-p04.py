"""Fail-first P04 result classification and exact observation wrapper checks."""
import importlib
import json
import pathlib
import sys
import unittest

from native import HERE, NativeTools

p04 = importlib.import_module("p04")


class P04Tests(unittest.TestCase):
    def test_outcome_classes_do_not_conflate_exit_one(self):
        cases = [
            ("interpret", 0, b"", b"", "returned:0"),
            ("interpret", 1, b"", b"", "returned:1"),
            ("interpret", 42, b"", b"", "returned:42"),
            ("interpret", 1, b"", b"Immediate UB detected: poison branch.\nExecution of function 'main' failed.\n", "immediate-ub"),
            ("interpret", 1, b"", b"Stacktrace:\n#0   br i1 %c, label %yes, label %no at @main /tmp/raw.ll:7\nImmediate UB detected: Branch on poison condition.\nerror: Execution of function 'main' failed.\n", "immediate-ub"),
            ("interpret", 1, b"", b"Stacktrace:\n#0   call at @main /tmp/raw.ll:3\nError: Maximum stack depth exceeded.\nerror: Execution of function 'main' failed.\n", "resource-limit"),
            ("interpret", 1, b"", b"Execution of function 'main' resulted in poison return value.\n", "poison-return"),
            ("interpret", 1, b"", b"Error: Maximum stack depth exceeded.\nExecution of function 'main' failed.\n", "resource-limit"),
            ("interpret", 1, b"", b"Error: Exceeded maximum number of execution steps.\nExecution of function 'main' failed.\n", "resource-limit"),
            ("interpret", 1, b"", b"Error: Insufficient stack space.\nExecution of function 'main' failed.\n", "resource-limit"),
            ("verify", 1, b"", b"llvm-as: input.ll: error: value has wrong type\n", "malformed-ir"),
            ("verify", 1, b"", b"llvm-as: assembly parsed, but does not verify as correct!\nInstruction does not dominate all uses!\n", "malformed-ir"),
            ("interpret", "timeout", b"", b"", "outer-timeout"),
            ("interpret", -11, b"", b"Immediate UB detected: spoof\n", "tool-failure"),
            ("interpret", 1, b"", b"Error: unsupported instruction.\n", "tool-failure"),
            ("interpret", 0, b"unexpected", b"", "tool-failure"),
            ("interpret", 0, b"", b"warning: null arguments supplied\n", "tool-failure"),
            ("verify", 0, b"", b"", "verified"),
            ("verify", 1, b"", b"input missing\n", "tool-failure"),
            ("interpret", True, b"", b"", "tool-failure"),
        ]
        for stage, code, out, err, expected in cases:
            with self.subTest(stage=stage, code=code, err=err):
                self.assertEqual(p04.classify(stage, code, out, err), expected)

    def test_frozen_cases_and_distinct_post_ub_policy(self):
        plan = p04.PLAN
        cases = plan["qualification"]["cases"]
        self.assertEqual(len(cases), 18)
        self.assertEqual(len({c["id"] for c in cases}), 18)
        self.assertEqual(sum(len(c["stages"]) for c in cases), 44)
        self.assertEqual(plan["source_coverage"]["expected_comparisons"], 2196)
        for case in cases:
            self.assertIn("define i32 @main()", case["ir"])
            self.assertNotIn("declare ", case["ir"])
            if case["expected"] in ("immediate-ub", "poison-return"):
                self.assertEqual(case["post_optimization"], "record-only-no-equivalence-credit")

    def test_wrapper_compares_all_words_without_narrowing(self):
        large = 2**64 - 1
        scalar = p04.wrapper("scalar", [[255, 2, 0]], [[large]])
        self.assertIn("call i64 @anvl_probe(i64 255, i64 2, i64 0)", scalar)
        self.assertIn("icmp eq i64 %actual0, 18446744073709551615", scalar)
        self.assertIn("define i32 @main()", scalar)
        self.assertIn("ret i32 42", scalar)
        layout = p04.wrapper("layout", [[large]], [[0, large] + [0]*127])
        self.assertEqual(layout.count(" = icmp eq i64 "), 129)
        self.assertIn("i64 128", layout)
        self.assertIn("store i64 18446744073709551615", layout)
        self.assertNotIn("inbounds", layout)
        self.assertNotIn("nsw", layout)
        self.assertNotEqual(scalar, p04.wrapper("scalar", [[255, 2, 0]], [[large]], flip=True))
        self.assertEqual(scalar, p04.wrapper("scalar", [[255, 2, 0]], [[large]]))
        for kind, rows, words in [("unknown", [[0]], [[0]]), ("scalar", [], []),
                                  ("scalar", [[0]*4], [[0]]), ("scalar", [[True]], [[0]]),
                                  ("layout", [[0]], [[0]*128]), ("scalar", [[0]], [[2**64]]),
                                  ("scalar", [[0]], [[0], [0]]), ("scalar", [[0]]*65, [[0]]*65)]:
            with self.subTest(kind=kind, rows=len(rows)):
                with self.assertRaises(ValueError): p04.wrapper(kind, rows, words)

    def test_layout_wrapper_memory_is_independent_of_batch_length(self):
        text = p04.wrapper("layout", [[i] for i in range(64)], [[0,i]+[0]*127 for i in range(64)])
        self.assertEqual(text.count(" = alloca "), 2)
        self.assertEqual(text.count("store [128 x i64] zeroinitializer"), 64)
        self.assertEqual(text.count("store [129 x i64] zeroinitializer"), 64)
        self.assertEqual(text.count(" = icmp eq i64 "), 64*129)


if __name__ == "__main__":
    if not __debug__: raise SystemExit("assertion-disabled P04 checks are unsupported")
    if len(sys.argv) == 1:
        unittest.main(verbosity=2)
    elif sys.argv[1:] == ["--qualification"]:
        tools = NativeTools()
        print("P04 qualification attempt: " + str(tools.directory), flush=True)
        p04.run_qualification(tools)
    elif sys.argv[1:] == ["--source"]:
        p04.run_source()
    elif sys.argv[1:] == ["--memory-regression"]:
        tools = NativeTools()
        print("P04 memory regression: " + str(tools.directory), flush=True)
        text = ('define void @anvl_p03(ptr %input, ptr %output) {\n'
                '%v = load i64, ptr %input, align 1\n'
                '%p = getelementptr i64, ptr %output, i64 1\n'
                'store i64 %v, ptr %p, align 1\nret void\n}\n')
        text += p04.wrapper("layout", [[i] for i in range(64)], [[0,i]+[0]*127 for i in range(64)])
        path = tools.directory/"memory-regression.ll"
        path.write_text(text,encoding="utf-8")
        result = p04.run_ir(tools,path,p04.PLAN["execution"]["source_max_steps"])
        print(json.dumps(result),flush=True)
        assert result["outcome"] == "returned:0", result
    else:
        raise SystemExit("expected --qualification or --source")
