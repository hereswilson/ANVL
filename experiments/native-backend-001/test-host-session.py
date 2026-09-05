"""Fail-first partial-I/O and hostile framing controls, without native tools."""
import importlib
import pathlib
import struct
import sys

from bridge import canonical

Session = importlib.import_module("host-session").Session
normalize = importlib.import_module("host-lower").normalize
exported = importlib.import_module("test-host-lower").exported


def rejected(action):
    try: action()
    except ValueError: return
    raise AssertionError("escaped host protocol control")


def main():
    if not __debug__: raise SystemExit("assertion-disabled replay is unsupported")
    _, _, response, ssa = next(exported(pathlib.Path(sys.argv[1]).resolve(strict=True)))
    normalized = normalize(ssa)
    def session(inputs=None): return Session(normalized,"normal",[255] if inputs is None else inputs)
    def ready(inputs=None):
        s = session(inputs)
        assert s.pending == struct.pack("<128Q",s.inputs[0],*([0]*127))
        s.sent(len(s.pending))
        return s
    def request(row=0, ordinal=0, argument=255): return struct.pack("<4Q",1,row,ordinal,argument)
    def completion(row=0, value=99, output=2): return struct.pack("<131Q",0,row,value,output,*([0]*127))
    for cut in range(1,32):
        s = ready()
        frame = request()
        s.feed(frame[:cut])
        assert not s.pending and not s.events
        s.feed(frame[cut:])
        assert s.pending == struct.pack("<Q",255) and not s.events
        s.sent(7)
        assert not s.events and len(s.pending) == 1
        s.sent(1)
        assert len(s.events) == 1
    s = session([255,42])
    s.sent(1)
    assert len(s.pending) == 1023
    rejected(lambda:s.feed(request()))
    s.sent(1023)
    for row, argument in enumerate((255,42)):
        for ordinal, value in enumerate((argument,1,2)):
            for byte in request(row,ordinal,value): s.feed(bytes([byte]))
            for _ in range(8): s.sent(1)
        for byte in completion(row): s.feed(bytes([byte]))
        if row == 0:
            assert s.pending == struct.pack("<128Q",42,*([0]*127)) and not s.events
            s.sent(1024)
    s.finish(0)
    expected = [response["observations"][i]["ssa"] for i in (255,42)]
    assert canonical(s.observations) == canonical(expected)
    rejected(lambda:s.feed(b"x"))
    for field,value in ((0,2),(1,1),(2,1),(3,256)):
        s = ready()
        words = [1,0,0,255]
        words[field] = value
        rejected(lambda:s.feed(struct.pack("<4Q",*words)))
    for bad in ([],[True],[-1],[256],[1]*65,"x",[[1]]): rejected(lambda:session(bad))
    for bad in (0,-1,1025,True): rejected(lambda:session().sent(bad))
    s = ready()
    s.feed(request())
    rejected(lambda:s.feed(request(ordinal=1)))
    rejected(lambda:s.finish(0))
    for count in (128,129):
        s = ready()
        for ordinal in range(128):
            s.feed(request(ordinal=ordinal,argument=ordinal))
            s.sent(8)
        if count == 128:
            s.feed(completion(output=127))
            s.finish(0)
            assert len(s.observations[0]["host_events"]) == 128
        else:
            rejected(lambda:s.feed(request(ordinal=128,argument=128)))
            assert s.rejected_request == {"row":0,"ordinal":128,"argument":128}
            assert len(s.events) == 128 and not s.pending and not s.observations
            rejected(lambda:s.finish(0))
    for frame in (request()[:7],request()[:31],completion()[:-1]):
        s = ready()
        s.feed(frame)
        rejected(lambda:s.finish(0))
    for frame in (completion(value=256),completion()+b"x",completion(row=1)):
        rejected(lambda:ready().feed(frame))
    s = ready()
    s.feed(completion())
    s.finish(0)
    assert canonical(s.observations) != canonical([expected[0]]), "early completion must fail full comparison"
    rejected(lambda:s.finish(2))
    rejected(lambda:ready().feed(b"x"*4194305))
    print("Host protocol: 31 split requests; bytewise replies/completions; two-row independent agreement; 18 control families",flush=True)


if __name__ == "__main__": main()
