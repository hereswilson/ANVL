"""Process-level observations under measurement-plan.md; not allocator accounting."""
import ctypes
import hashlib
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import sys
import threading
import time


def memory(pid):
    if os.name != "nt":
        fields = {}
        for line in Path(f"/proc/{pid}/smaps_rollup").read_text().splitlines()[1:]:
            name, value = line.split(":", 1)
            fields[name] = int(value.split()[0]) * 1024
        return {"rss_bytes": fields["Rss"],
                "private_resident_bytes": fields["Private_Clean"] + fields["Private_Dirty"]}
    from ctypes import wintypes
    class Counters(ctypes.Structure):
        _fields_ = [("cb", wintypes.DWORD), ("faults", wintypes.DWORD)] + [
            (name, ctypes.c_size_t) for name in (
                "peak_ws", "ws", "peak_paged", "paged", "peak_nonpaged", "nonpaged",
                "pagefile", "peak_pagefile", "private")]
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    psapi = ctypes.WinDLL("psapi", use_last_error=True)
    kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel.OpenProcess.restype = wintypes.HANDLE
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    psapi.GetProcessMemoryInfo.argtypes = [wintypes.HANDLE, ctypes.POINTER(Counters), wintypes.DWORD]
    psapi.GetProcessMemoryInfo.restype = wintypes.BOOL
    handle = kernel.OpenProcess(0x0400 | 0x0010, False, pid)
    if not handle:
        raise ctypes.WinError(ctypes.get_last_error())
    try:
        counters = Counters()
        counters.cb = ctypes.sizeof(counters)
        if not psapi.GetProcessMemoryInfo(handle, ctypes.byref(counters), counters.cb):
            raise ctypes.WinError(ctypes.get_last_error())
        return {"working_set_bytes": counters.ws, "private_committed_bytes": counters.private}
    finally:
        kernel.CloseHandle(handle)


def send(process, value):
    body = json.dumps(value, separators=(",", ":")).encode()
    frame = f"Content-Length: {len(body)}\r\n\r\n".encode() + body
    process.stdin.write(frame)
    return len(frame)


def response(process):
    header = process.stdout.readline(8193)
    assert header.startswith(b"Content-Length: "), header
    size = int(header.split(b":", 1)[1])
    assert 0 < size <= 2 * 1024 * 1024
    assert process.stdout.readline(8193) == b"\r\n"
    body = process.stdout.read(size)
    assert len(body) == size
    return json.loads(body)


def sample(executable, count, repetition):
    process = subprocess.Popen([str(executable)], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE,
                               creationflags=subprocess.CREATE_NO_WINDOW if os.name == "nt" else 0)
    deadline = threading.Timer(20, process.kill)
    deadline.daemon = True
    deadline.start()
    try:
        query = {"jsonrpc": "2.0", "id": 1, "method": "anvl/schema"}
        send(process, query)
        process.stdin.flush()
        assert response(process)["error"]["data"]["code"] == "server_not_initialized"
        before = memory(process.pid)
        started = time.perf_counter_ns()
        wire_bytes = 0
        for identity in range(count):
            wire_bytes += send(process, {"jsonrpc": "2.0", "method": "$/cancelRequest",
                                         "params": {"id": 10000 + identity}})
        wire_bytes += send(process, query)
        process.stdin.flush()
        result = response(process)
        elapsed = time.perf_counter_ns() - started
        expected = "budget_limited" if count > 4096 else "server_not_initialized"
        assert result["error"]["data"]["code"] == expected, result
        if count > 4096:
            assert result["error"]["data"]["retryable"] is False
        after = memory(process.pid)
        process.stdin.close()
        assert process.wait(timeout=5) == 0
        assert process.stdout.read() == b""
        assert process.stderr.read() == b""
        return {"repetition": repetition, "cancellations": count, "before": before,
                "after": after, "delta": {key: after[key] - before[key] for key in before},
                "ingestion_wall_ns": elapsed, "wire_bytes": wire_bytes, "outcome": expected}
    finally:
        deadline.cancel()
        if process.poll() is None:
            process.kill()
        process.wait()


if __name__ == "__main__":
    executable = Path(sys.argv[1]).resolve(strict=True)
    rows = []
    for repetition in range(5):
        for count in (0, 1024, 4096, 4097):
            row = sample(executable, count, repetition)
            rows.append(row)
            print(json.dumps({"sample": row}), flush=True)
    summary = {}
    for count in (0, 1024, 4096, 4097):
        group = [row for row in rows if row["cancellations"] == count]
        summary[count] = {}
        for key in group[0]["delta"]:
            values = [row["delta"][key] for row in group]
            summary[count][key] = {"median_delta": statistics.median(values),
                                   "minimum_delta": min(values), "maximum_delta": max(values)}
    print(json.dumps({"summary": summary, "platform": platform.platform(),
                      "python": sys.version, "executable": str(executable),
                      "executable_sha256": hashlib.sha256(executable.read_bytes()).hexdigest(),
                      "executable_bytes": executable.stat().st_size,
                      "scope": "process memory; no applied-ID or exact allocator claim"}), flush=True)
