"""Private ABI regression checks; expected encodings never enter emitters."""
import importlib
import json
import pathlib
import struct
import sys

from bridge import canonical
from native import HERE

adapter = importlib.import_module("calls-native")
exported = importlib.import_module("test-calls").exported


def expected_frame(observation, ssa):
    outcome = observation["outcome"]
    if "return" in outcome:
        word = int(outcome["return"]["value"])
    else:
        panic = outcome["panic"]
        owner = sorted(f["subject"] for f in ssa["functions"]).index(panic["definition"])
        word = (1<<63) | (owner<<40) | (panic["node_ordinal"]<<8) | {"Overflow":1,"DivideByZero":2}[panic["payload"]]
    words = [word, *[int(v["value"]) for v in observation["inout_outputs"]]]
    return struct.pack("<129Q", *words, *([0]*(129-len(words))))


def main():
    samples, agreements, controls = {}, 0, 0
    for fixture, sent, response, ssa in exported(pathlib.Path(sys.argv[1]).resolve(strict=True)):
        expected = [r["ssa"] for r in response["observations"]]
        samples[fixture["id"],ssa["target_width"]] = (ssa,expected)
        for start in range(0,len(expected),64):
            rows = expected[start:start+64]
            data = b"".join(expected_frame(r,ssa) for r in rows)
            assert canonical(adapter.decode(data,ssa,fixture["id"])) == canonical(rows)
            assert len(adapter.encode(sent["inputs"][start:start+64],ssa)) == 1024*len(rows)
            agreements += len(rows)
    for width in (32,64):
        for fault in json.loads((HERE / "p03-native-abi.json").read_bytes())["controls"]["decoder"]:
            ssa,rows = samples["mixed" if fault == "bad_u8" else "bool-call",width]
            data = expected_frame(rows[0],ssa)
            words = list(struct.unpack("<129Q",data))
            if fault == "bad_word": data = None
            elif fault == "bad_bool": words[0] = 2
            elif fault == "bad_u8": words[0] = 256
            elif fault == "unknown_owner": words[0] = (1<<63) | (7<<40) | 1
            elif fault == "unknown_site": words[0] = (1<<63) | ((2**32-1)<<8) | 1
            elif fault == "bad_payload": words[0] = (1<<63) | 3
            elif fault == "reserved_bits": words[0] = (1<<63) | (1<<43) | 1
            elif fault == "missing_inout": data = data[:-8]
            elif fault == "bad_inout_type": words[1] = 2
            elif fault == "nonzero_padding": words[128] = 1
            elif fault == "wrong_length": data += b"x"
            else: raise AssertionError(fault)
            if fault not in ("bad_word","missing_inout","wrong_length"): data = struct.pack("<129Q",*words)
            try: adapter.decode(data,ssa,"test")
            except ValueError: controls += 1
            else: raise AssertionError(f"escaped P03 codec control {fault}")
    assert agreements == 1058 and controls == 22
    print(f"P03 codec: {agreements} full observation encodings, {controls} rejected noncanonical frames; not native execution")


if __name__ == "__main__": main()
