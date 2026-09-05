"""Fail-first emission/codec checks over the actual frozen layout exports."""
import importlib
import json
import pathlib
import struct
import sys
import unittest

from bridge import canonical, sha256
from native import HERE

adapter = importlib.import_module("layout-native")
emit = importlib.import_module("layout-emit")


def frame(observation):
    """Test-only independent wire fixture construction from oracle observations."""
    outcome = observation["outcome"]
    if "panic" in outcome:
        panic = outcome["panic"]
        words = [1,1 if panic["payload"] == "Overflow" else 2,panic["node_ordinal"]]
    else:
        def leaves(value):
            if value["kind"] == "unsigned": return [value["value"]]
            return [v for e in value.get("elements",value.get("fields",[])) for v in leaves(e)]
        words = [0,*leaves(outcome["return"])]
    return struct.pack("<129Q",*words,*([0]*(129-len(words))))


class LayoutTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls): cls.corpus = list(adapter.exported(pathlib.Path(sys.argv[1])))

    def test_separate_tag_codec_preserves_all_complete_observations(self):
        observations = 0
        for case,sent,response,ssa in self.corpus:
            encoded = adapter.encode(sent["inputs"],ssa)
            self.assertEqual(len(encoded),len(sent["inputs"])*1024)
            expected = [r["ssa"] for r in response["observations"]]
            wire = b"".join(frame(r) for r in expected)
            self.assertEqual(canonical(adapter.decode(wire,ssa,case["id"])),canonical(expected))
            observations += len(expected)
            for bad in (wire[:-1],wire+b"x",b"\0"*1032*65):
                with self.assertRaises(ValueError): adapter.decode(bad,ssa,case["id"])
            for badrows in ([[True]*len(ssa["functions"][0]["parameters"])],sent["inputs"]*65,[[1<<64]*len(ssa["functions"][0]["parameters"])]):
                with self.assertRaises(ValueError): adapter.encode(badrows,ssa)
            for index,value in ((0,2),(128,1)):
                bad = list(struct.unpack("<129Q",wire[:1032])); bad[index]=value
                with self.assertRaises(ValueError): adapter.decode(struct.pack("<129Q",*bad),ssa,case["id"])
        self.assertEqual(observations,306)

    def test_three_route_text_is_deterministic_typed_and_query_capable(self):
        texts,records,nonempty = [],0,0
        for case,_,_,ssa in self.corpus:
            query = adapter.query_expectation(ssa)
            self.assertEqual(len(query),1032)
            words = struct.unpack("<129Q",query)
            records += words[0]
            nonempty += words[0] != 0
            for route in ("N01","N02","N03"):
                text = emit.lower(ssa,route)
                self.assertEqual(text,emit.lower(ssa,route))
                self.assertIn("anvl_p03",text)
                self.assertIn("anvl_layout",text)
                self.assertNotIn("inbounds",text)
                self.assertNotIn("noalias",text)
                self.assertNotIn(" nsw ",text)
                self.assertNotIn(" nuw ",text)
                self.assertLess(len(text.encode()),4194304)
                if words[0]: self.assertIn("sizeof(" if route == "N03" else "getelementptr",text)
                texts.append({"case":case["id"],"width":ssa["target_width"],"route":route,"sha256":sha256(text.encode())})
            with self.assertRaises(ValueError): emit.lower(ssa,"unsupported")
        self.assertEqual((len(texts),nonempty,records),(54,12,14))
        print(json.dumps({"schema":"anvl-native-layout-text-tests/1","status":"passed","texts":texts,"native_executions":0}),flush=True)


if __name__ == "__main__":
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    unittest.main(argv=[sys.argv[0]],verbosity=2)
