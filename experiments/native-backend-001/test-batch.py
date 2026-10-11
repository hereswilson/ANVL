"""Focused red/green checks for the remaining independent experiment modules."""
import copy
import importlib
import json
import math
import pathlib
import struct
import tempfile
import unittest

from native import HERE
from lower import lower


def module(name): return importlib.import_module(name)


class BatchTests(unittest.TestCase):
    def test_exact_object_identity_and_invalid_headers(self):
        identify = module("batch_common").object_identity
        elf = bytearray(64)
        elf[:7] = b"\x7fELF\x02\x01\x01"
        struct.pack_into("<HH",elf,16,1,62)
        coff = bytearray(20)
        struct.pack_into("<HH",coff,0,43620,1)
        macho = bytearray(32)
        struct.pack_into("<IIII",macho,0,0xfeedfacf,16777228,0,1)
        self.assertEqual(identify(bytes(elf)),("ELF",62))
        self.assertEqual(identify(bytes(coff)),("COFF",43620))
        self.assertEqual(identify(bytes(macho)),("MachO",16777228))
        for bad in (b"",b"x"*64,bytes(elf[:31]),bytes(coff[:19]),bytes(macho[:31])):
            with self.assertRaises(ValueError): identify(bad)
        for offset,value in ((4,1),(5,2),(16,2)):
            bad=elf.copy();bad[offset]=value
            with self.assertRaises(ValueError): identify(bytes(bad))

    def test_frozen_inputs_and_target_specific_debug_projection(self):
        common = module("batch_common")
        p05 = module("p05")
        fixture = common.fixtures()[0]
        text = lower(fixture["ssa"],"N02")
        target = common.PLAN["targets"][3]
        transformed = p05.decorate(text,fixture,target,2)
        self.assertIn(target["triple"],transformed)
        self.assertNotIn("target datalayout",transformed)
        self.assertIn("!DICompileUnit",transformed)
        self.assertIn("verified-ssa.json",transformed)
        self.assertIn("@llvm.used",transformed)
        self.assertIn("!dbg !",transformed)
        self.assertEqual(transformed,p05.decorate(text,fixture,target,2))
        self.assertNotEqual(common.marker(fixture,target),common.marker(fixture,common.PLAN["targets"][0]))

    def test_debug_projection_preserves_existing_version_without_duplicate_flags(self):
        common,p05=module("batch_common"),module("p05")
        cell=common.fixtures()[0]; target=common.PLAN["targets"][0]
        text=lower(cell["ssa"],"N02").replace("b0:","b0: ; preds = %entry")
        text+='\n!llvm.module.flags = !{!0}\n!0 = !{i32 2, !"Debug Info Version", i32 3}\n'
        result=p05.decorate(text,cell,target,0)
        self.assertEqual(result.count("!llvm.module.flags ="),1)
        self.assertEqual(result.count('!"Debug Info Version"'),1)
        self.assertNotIn("b0: ; preds = %entry, !dbg",result)
        with self.assertRaises(ValueError): p05.decorate(text.replace('!"Debug Info Version", i32 3','!"Debug Info Version", i32 2'),cell,target,0)

    def test_replay_reads_only_bound_objects_inside_the_campaign(self):
        p08=module("p08"); common=module("batch_common")
        with tempfile.TemporaryDirectory(prefix="anvl-replay-test-") as folder:
            root=pathlib.Path(folder)
            blob=b"original object";debug=b"original debug"
            (root/"probe.o").write_bytes(blob);(root/"debug.txt").write_bytes(debug)
            row={"object":"probe.o","object_bytes":len(blob),"object_sha256":common.sha256(blob),"debug":"debug.txt","debug_sha256":common.sha256(debug)}
            self.assertEqual(p08.read_bound_object(root,row),(blob,debug))
            for key,path in (("object","probe.o"),("debug","debug.txt")):
                (root/path).write_bytes(b"changed")
                with self.assertRaises(ValueError): p08.read_bound_object(root,row)
                (root/path).write_bytes(blob if key == "object" else debug)
            for key in ("object","debug"):
                for value in ("../escaped",str(root/"probe.o"),""):
                    with self.assertRaises(ValueError): p08.read_bound_object(root,{**row,key:value})
            with self.assertRaises(ValueError): p08.read_bound_object(root,{**row,"object_bytes":True})

    def test_measurement_parser_preserves_units_and_rejects_bad_samples(self):
        p06 = module("p06")
        sample = p06.parse_time("0.05 6328 0.01 0.02 0\n")
        self.assertEqual(sample["peak_rss_bytes"],6328*1024)
        self.assertEqual(sample["wall_seconds"],0.05)
        for bad in ("", "0.1 -1 0 0 0", "nan 1 0 0 0", "0.1 1 0 0 1", "0.1 1 0 0 0 extra"):
            with self.assertRaises(ValueError): p06.parse_time(bad)
        self.assertEqual(p06.expected_checksum([[1],[2],[3]],8,1),17)
        driver = p06.driver("layout")
        self.assertIn("anvl_p03",driver)
        self.assertIn("1048576",driver)
        self.assertIn("129",driver)
        self.assertNotIn("malloc",driver)

    def test_independent_receipt_catches_boundaries_and_structural_faults(self):
        common,p07 = module("batch_common"),module("p07")
        fixture = common.fixtures()[0]
        text = lower(fixture["ssa"],"N02")
        receipt = p07.receipt(fixture,text)
        p07.check(fixture,text,receipt)
        self.assertNotIn("lower(",pathlib.Path(p07.__file__).read_text())
        for key in ("source_sha256","ssa_sha256","ir_sha256","entry"):
            bad=copy.deepcopy(receipt);bad[key]="0"*64
            with self.assertRaises(ValueError): p07.check(fixture,text,bad)
        for key,value in (("parameter_ranges",[[0,0]]*3),("obligations",[]),("obligations",receipt["obligations"][:-1])):
            bad=copy.deepcopy(receipt);bad[key]=value
            with self.assertRaises(ValueError): p07.check(fixture,text,bad)
        for badtext in (text.replace("icmp eq i64 %r, 0","icmp eq i64 0, %r"),
                        text.replace("%bad = icmp eq i64 %r, 0","%bad = icmp ne i64 %r, 0"),
                        p07.rare_mutation(text)):
            self.assertNotEqual(text,badtext)
            with self.assertRaises(ValueError): p07.check(fixture,badtext,p07.receipt(fixture,badtext))

    def test_replay_receipt_binds_all_context_and_artifact_fields(self):
        common,p08 = module("batch_common"),module("p08")
        fixture=common.fixtures()[0]; target=common.PLAN["targets"][0]
        blob=b"object"+common.marker(fixture,target)
        debug=b"DW_TAG_compile_unit DW_TAG_subprogram verified-ssa.json"
        context={"target":target,"options":["O2"],"sdk":{"llvm":"a"*64}}
        record=p08.receipt(fixture,blob,debug,context)
        p08.check(fixture,blob,debug,context,record)
        for key in record:
            bad=copy.deepcopy(record)
            bad[key]=True if key == "object_bytes" else None
            with self.assertRaises(ValueError): p08.check(fixture,blob,debug,context,bad)
        for changed in ({**context,"options":["O0"]},{**context,"sdk":{}},{**context,"target":common.PLAN["targets"][1]}):
            with self.assertRaises(ValueError): p08.check(fixture,blob,debug,changed,record)
        for b,d in ((blob+b"x",debug),(b"object",debug),(blob,b"")):
            with self.assertRaises(ValueError): p08.check(fixture,b,d,context,record)
        with self.assertRaises(ValueError): p08.run(None,{"artifact":str(HERE/"../../../outside.json"),"sha256":"0"*64})

    def test_batch_continues_independent_failures_and_stops_dependents(self):
        batch=module("native_batch")
        calls=[]
        def work(name):
            calls.append(name)
            if name == "P05": raise AssertionError("isolated debug failure")
            return {"status":"passed"}
        result=batch.dispatch(["P05","P07","P08"],{"P08":["P05"]},work)
        self.assertEqual(calls,["P05","P07"])
        self.assertEqual([r["status"] for r in result],["failed","passed","blocked_by_prerequisite"])
        calls.clear()
        def unsafe(name):
            calls.append(name)
            raise batch.SharedPrerequisiteFailure("stale SDK")
        result=batch.dispatch(["P05","P07"],{},unsafe)
        self.assertEqual(calls,["P05"])
        self.assertEqual(result[-1]["status"],"blocked_by_prerequisite")
        def broken(name):
            if name == "P05": raise KeyError("unexpected malformed debug metadata")
            return {"status":"passed"}
        self.assertEqual([r["status"] for r in batch.dispatch(["P05","P07"],{},broken)],["failed","passed"])


if __name__ == "__main__":
    if not __debug__: raise SystemExit("assertion-disabled batch checks are unsupported")
    unittest.main(verbosity=2)
