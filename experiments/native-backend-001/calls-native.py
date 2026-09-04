"""P03 adapter over the existing pinned, sequential native probe harness."""
import json
import pathlib
import struct

import native
import calls
from bridge import canonical, sha256
from native import NativeTools, HERE, ROOT, file_hash


class CallsTools(NativeTools):
    def setup_runner(self, ssa):
        functions, _ = calls.validate(ssa)
        params = functions[ssa["entry"]]["parameters"]
        key = sha256(canonical(params))[:16]
        self.runner_source = self.directory / f"runner-{key}.c"
        self.runner_object = self.directory / f"runner-{key}.o"
        if not self.runner_object.exists():
            table = [1 if t == "u8" else 2 for t in params] + [0] * (128-len(params))
            self.runner_source.write_text("static const unsigned long long types[128]={" + ",".join(map(str,table)) + "};\n" + (HERE / "p03-runner.c").read_text(), encoding="utf-8")
            self.c_object(self.runner_source, self.runner_object, 0, "gnu11")
        if not (self.directory / "start.o").exists():
            self.checked([self.tools["as"], "--64", "-o", self.directory / "start.o", HERE / "start.s"])

    def link(self, obj, executable):
        self.checked([self.tools["ld"], "-m", "elf_x86_64", "-static", "--build-id=none", "-z", "noexecstack",
                      "-e", "_start", "-o", executable, self.runner_object, self.directory / "start.o", obj])

    def compile(self, ssa, route, level, name):
        # ponytail: reuse the frozen scalar command pipeline through its hook.
        # Sequential-only; use an explicit callback if compilation gains threads.
        previous = native.lower
        try:
            native.lower = calls.lower
            executable = super().compile(ssa, route, level, name)
        finally:
            native.lower = previous
        path = executable.parent / "binding.json"
        binding = json.loads(path.read_bytes())
        binding.update({"abi":"anvl-native-p03-abi/1", "abi_sha256":file_hash(HERE / "p03-native-abi.json"),
                        "runner_source":str(self.runner_source), "runner_source_sha256":file_hash(self.runner_source),
                        "runner_object":str(self.runner_object), "runner_object_sha256":file_hash(self.runner_object)})
        path.write_bytes(canonical(binding))
        return executable


def encode(inputs, ssa):
    functions, _ = calls.validate(ssa)
    params = functions[ssa["entry"]]["parameters"]
    if len(inputs) > 64:
        raise ValueError("P03 batch limit")
    for row in inputs:
        if len(row) != len(params) or any((type(v) is not bool if t == "bool" else type(v) is not int or not 0 <= v <= 255) for t, v in zip(params, row)):
            raise ValueError("P03 input types")
    return b"".join(struct.pack("<128Q", *[int(v) for v in row], *([0]*(128-len(row)))) for row in inputs)


def decode(data, ssa, identifier):
    functions, _ = calls.validate(ssa)
    entry = functions[ssa["entry"]]
    names = sorted(functions)
    if not isinstance(data, bytes) or len(data) % 1032 or len(data) > 64*1032:
        raise ValueError("P03 output framing")
    def value(word, ty):
        if ty == "bool" and word <= 1: return {"kind":"bool", "value":bool(word)}
        if ty == "u8" and word <= 255: return {"kind":"unsigned", "width":"u8", "value":word}
        raise ValueError("P03 noncanonical scalar")
    observations = []
    for row in struct.iter_unpack("<129Q", data):
        word = row[0]
        if word >> 63:
            owner, ordinal, payload = (word >> 40) & 7, (word >> 8) & (2**32-1), word & 255
            if word & (((1<<20)-1)<<43) or owner >= len(names) or payload not in (1, 2):
                raise ValueError("P03 panic encoding")
            fn = functions[names[owner]]
            if ordinal not in {s["node_ordinal"] for s in fn["source_subjects"]}:
                raise ValueError("P03 panic subject")
            outcome = {"panic":{"definition":names[owner],"node_ordinal":ordinal,"payload":"Overflow" if payload == 1 else "DivideByZero"}}
        else:
            outcome = {"return":value(word, entry["result"])}
        outputs = [value(row[i+1], ty) for i, ty in enumerate(calls.inouts(entry))]
        if any(row[1+len(outputs):]): raise ValueError("P03 nonzero output padding")
        observations.append({"schema":"anvl-m1f-observation/1","id":identifier,"status":"complete","outcome":outcome,
            "invalid":None,"limit":None,"host_events":[],"allocation_events":[],"inout_outputs":outputs})
    return observations
