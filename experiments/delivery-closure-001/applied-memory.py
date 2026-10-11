"""Synthetic representation allocation, not authorized service transactions."""
import hashlib
import json
import os
from pathlib import Path
import platform
import runpy
import subprocess
import sys
import threading

memory = runpy.run_path(str(Path(__file__).with_name("retention-memory.py")))["memory"]
executable = Path(sys.argv[1]).resolve(strict=True)
for repetition in range(5):
    for count in (0, 1024, 65536):
        child = subprocess.Popen([str(executable)], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                 stderr=subprocess.PIPE,
                                 creationflags=subprocess.CREATE_NO_WINDOW if os.name == "nt" else 0)
        timer = threading.Timer(20, child.kill)
        timer.daemon = True
        timer.start()
        try:
            assert child.stdout.readline(100) == b"ready\n"
            before = memory(child.pid)
            child.stdin.write(f"{count}\n".encode())
            child.stdin.flush()
            retained, payload = map(int, child.stdout.readline(100).split())
            assert (retained, payload) == (count, count * 71)
            after = memory(child.pid)
            child.stdin.write(b"done\n")
            child.stdin.close()
            assert child.wait(timeout=5) == 0
            assert child.stdout.read() == b"" and child.stderr.read() == b""
            print(json.dumps({"repetition": repetition, "entries": count,
                              "payload_bytes": payload, "before": before, "after": after,
                              "delta": {key: after[key] - before[key] for key in before}}), flush=True)
        finally:
            timer.cancel()
            if child.poll() is None:
                child.kill()
            child.wait()
print(json.dumps({"platform": platform.platform(), "python": sys.version,
                  "executable_sha256": hashlib.sha256(executable.read_bytes()).hexdigest(),
                  "scope": "synthetic BTreeSet<String> allocation, not service commits"}))
