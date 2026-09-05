"""Bounded external host protocol; no expected observation input."""
import importlib
import struct

codec = importlib.import_module("calls-native")


class Session:
    def __init__(self, ssa, identifier, inputs):
        if not isinstance(inputs,list) or not 1 <= len(inputs) <= 64 or any(type(v) is not int or not 0 <= v <= 255 for v in inputs):
            raise ValueError("host input bound/type")
        self.ssa, self.identifier, self.inputs = ssa, identifier, list(inputs)
        self.frames = [codec.encode([[v]],ssa) for v in inputs]
        self.pending = self.frames[0]
        self.pending_event = None
        self.buffer = b""
        self.events, self.observations = [], []
        self.rejected_request = None
        self.stdout_bytes = 0

    def sent(self, count):
        if type(count) is not int or not 1 <= count <= len(self.pending):
            raise ValueError("invalid host write acknowledgement")
        self.pending = self.pending[count:]
        if not self.pending and self.pending_event is not None:
            self.events.append(self.pending_event)
            self.pending_event = None

    def feed(self, data):
        if not isinstance(data,bytes): raise ValueError("host output type")
        self.stdout_bytes += len(data)
        if self.stdout_bytes > 4194304: raise ValueError("host stdout bound")
        if data and (self.pending or len(self.observations) == len(self.inputs) or self.rejected_request is not None):
            raise ValueError("unsolicited/trailing host output")
        self.buffer += data
        if len(self.buffer) < 8: return
        tag, = struct.unpack("<Q",self.buffer[:8])
        if tag not in (0,1): raise ValueError("host frame tag")
        size = 32 if tag == 1 else 1048
        if len(self.buffer) < size: return
        # One frame may arrive in many reads, but another frame may not precede
        # its response or next invocation's input.
        if len(self.buffer) != size: raise ValueError("pipelined/trailing host frame")
        frame, self.buffer = self.buffer, b""
        row, = struct.unpack("<Q",frame[8:16])
        if row != len(self.observations): raise ValueError("host frame row")
        if tag == 1:
            ordinal, argument = struct.unpack("<2Q",frame[16:])
            if ordinal != len(self.events) or argument > 255: raise ValueError("host ordinal/argument")
            if ordinal == 128:
                self.rejected_request = {"row":row,"ordinal":ordinal,"argument":argument}
                raise ValueError("host request limit")
            value = {"kind":"unsigned","width":"u8","value":argument}
            self.pending_event = {"ordinal":ordinal,"capability":"anvl:test/trace@0.1.0","operation":"echo",
                                  "arguments":[value],"response":dict(value)}
            self.pending = struct.pack("<Q",argument)
        else:
            observation, = codec.decode(frame[16:],self.ssa,self.identifier)
            observation["host_events"] = self.events
            self.observations.append(observation)
            self.events = []
            if row+1 < len(self.inputs): self.pending = self.frames[row+1]

    def finish(self, code):
        if code != 0 or self.buffer or self.pending or self.pending_event is not None or self.rejected_request is not None or len(self.observations) != len(self.inputs):
            raise ValueError("incomplete host execution")
