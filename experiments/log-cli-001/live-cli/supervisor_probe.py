"""Synthetic Windows worker, never the ANVL application or a success attestation."""
import ctypes
import json
import os
import sys

kernel = ctypes.WinDLL("kernel32", use_last_error=True)
kernel.VirtualAlloc.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_uint32, ctypes.c_uint32]
kernel.VirtualAlloc.restype = ctypes.c_void_p
kernel.VirtualFree.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_uint32]
kernel.VirtualFree.restype = ctypes.c_int
kernel.GetCurrentProcess.restype = ctypes.c_void_p
kernel.IsProcessInJob.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_int)]
contained = ctypes.c_int()
assert kernel.IsProcessInJob(kernel.GetCurrentProcess(), None, ctypes.byref(contained))
assert contained.value, "probe ran outside a job"
mode = sys.argv[1]
if mode == "stdio":
    data = os.read(0, 256)
    os.write(1, b"OUT\x00\xff:" + data)
    os.write(2, b"ERR\x00\xfe")
elif mode == "arguments":
    os.write(1, json.dumps(sys.argv[2:], ensure_ascii=False).encode("utf-8"))
elif mode == "allocate":
    amount = int(sys.argv[2])
    pointer = kernel.VirtualAlloc(None, amount, 0x3000, 4)
    error = ctypes.get_last_error()
    if pointer:
        ctypes.memset(pointer, 0xA5, amount)
        assert kernel.VirtualFree(pointer, 0, 0x8000)
    os.write(1, json.dumps({"allocated": bool(pointer), "error": error}).encode())
elif mode == "handle":
    kernel.SetEvent.argtypes = [ctypes.c_void_p]
    kernel.SetEvent.restype = ctypes.c_int
    signaled = bool(kernel.SetEvent(ctypes.c_void_p(int(sys.argv[2]))))
    os.write(1, json.dumps({"attempted": True, "signaled": signaled}).encode())
elif mode == "read":
    os.write(2, b"before-read")
    os.read(0, 1)
    os.write(2, b"after-read")
elif mode == "write":
    os.write(2, b"before-write")
    # An unconsumed anonymous pipe cannot accept this whole bounded payload.
    for _ in range(256):
        os.write(1, b"x" * 4096)
    os.write(2, b"after-write")
else:
    raise AssertionError(mode)
