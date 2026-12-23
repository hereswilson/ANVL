"""Synthetic worker, never an implementation of the ANVL application."""
import json
import os
from pathlib import Path
import signal
import sys

mode = sys.argv[1]
if mode == "stdio":
    os.write(1, b"OUT\x00\xff:" + os.read(0, 256))
    os.write(2, b"ERR\x00\xfe")
elif mode == "term":
    os.kill(os.getpid(), signal.SIGTERM)
elif mode == "two":
    sys.exit(2)
elif mode == "arguments":
    os.write(1, json.dumps(sys.argv[2:], ensure_ascii=False).encode())
elif mode == "allocate":
    amount = int(sys.argv[2])
    os.write(2, b"before-allocation")
    memory = bytearray(amount)
    for index in range(0, amount, 4096):
        memory[index] = 0xA5
    del memory
    os.write(1, b"allocated-and-freed")
elif mode == "read":
    signal.signal(signal.SIGTERM, signal.SIG_IGN)
    os.write(2, b"before-read")
    os.read(0, 1)
    os.write(2, b"after-read")
elif mode == "write":
    signal.signal(signal.SIGTERM, signal.SIG_IGN)
    os.write(2, b"before-write")
    for _ in range(256):
        os.write(1, b"x" * 4096)
    os.write(2, b"after-write")
elif mode == "limits":
    location = Path("/proc/self/cgroup").read_text().strip().split("::", 1)[1]
    group = Path("/sys/fs/cgroup") / location.lstrip("/")
    result = {name: (group / name).read_text().strip() for name in
              ("memory.max", "memory.swap.max", "memory.oom.group", "pids.max")}
    result["pid"] = os.getpid()
    os.write(1, json.dumps(result, sort_keys=True).encode())
elif mode == "descendant":
    child = os.fork()
    if child == 0:
        signal.signal(signal.SIGTERM, signal.SIG_IGN)
        while True:
            signal.pause()
    else:
        os.write(1, str(child).encode())
elif mode == "fd":
    try:
        os.write(int(sys.argv[2]), b"leaked")
    except OSError:
        os.write(1, b"excluded")
    else:
        os.write(1, b"inherited")
else:
    raise AssertionError(mode)
