"""Independent corruption controls for the grouping measurement summary."""
import copy
import unittest
from summarize_group_costs import HEADER, parse, summarize


def fixture():
    rows = []
    for sample in range(4):
        for cell, (implementation, engine) in enumerate((("linear","reference"),("linear","ssa"),("indexed","reference"),("indexed","ssa"))):
            row = dict.fromkeys(HEADER.split(","),"1")
            row.update(implementation=implementation,engine=engine,width="32",size="32",key_bytes="5",scenario="hit",sample=str(sample),ordinal=str(sample*4+(cell-sample)%4),complete="true",limit="None",status="0")
            for field in ("reference_transitions","reference_elements","reference_logical_bytes"):
                row[field] = "17" if engine == "reference" else "NA"
            rows.append(row)
    return sorted(rows, key=lambda row: int(row["ordinal"]))


def text(rows):
    return HEADER+"\n"+"\n".join(",".join(row[k] for k in HEADER.split(",")) for row in rows)+"\n"


class GroupSummary(unittest.TestCase):
    def test_total_is_sum_per_sample_not_sum_of_phase_medians(self):
        rows=fixture()
        for row in rows:
            if row["sample"] != "0":
                times=((1,100,1),(100,1,1),(1,1,100))[int(row["sample"])-1]
                for phase,value in zip(("input","run","output"),times):
                    row[phase+"_ns"]=str(value)
        result=summarize(parse(text(rows),"32","32","5","hit"))
        self.assertEqual(len(result),4)
        self.assertTrue(all(cell["total_ns"] == {"median":102,"min":102,"max":102} for cell in result))
        self.assertTrue(all(cell["samples"] == 3 for cell in result))

    def test_warmup_excluded(self):
        rows=fixture()
        for row in rows:
            if row["sample"] == "0":
                row["run_ns"]="999999999"
        result=summarize(parse(text(rows),"32","32","5","hit"))
        self.assertTrue(all(cell["total_ns"]["median"] == 3 for cell in result))

    def test_missing_duplicate_unexpected_rows_rejected(self):
        good=fixture()
        bad=copy.deepcopy(good)
        bad[0]["width"]="64"
        for rows in (good[:-1], good+[good[0]], bad):
            with self.assertRaises(ValueError):
                parse(text(rows),"32","32","5","hit")

    def test_bad_status_counter_order_and_numeric_cells_rejected(self):
        good=fixture()
        for index,field,value in ((0,"status","7"),(1,"reference_elements","17"),(0,"ordinal","2"),(0,"input_ns","-1"),(7,"reference_elements","18"),(2,"complete","false")):
            rows=copy.deepcopy(good)
            rows[index][field]=value
            with self.subTest(field=field,index=index), self.assertRaises(ValueError):
                parse(text(rows),"32","32","5","hit")

    def test_stops_remain_stops_not_completed_samples(self):
        rows=fixture()
        for row in rows:
            if row["implementation"] == "linear" and row["engine"] == "reference":
                row.update(complete="false",limit="Some(ValueElements)",status="NA")
        result=summarize(parse(text(rows),"32","32","5","hit"))
        stopped=next(row for row in result if row["implementation"]=="linear" and row["engine"]=="reference")
        self.assertFalse(stopped["complete"])
        self.assertEqual(stopped["limit"],"Some(ValueElements)")


if __name__ == "__main__":
    unittest.main()
