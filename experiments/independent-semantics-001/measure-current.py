"""Bounded current M1F suite/K04 measurements; never rewrites frozen results."""
import ctypes
import hashlib
import json
import platform
import subprocess
import sys
import time
import unittest
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))


def sample():
    from semantics.independent.m1f_certificate import check_capacity_certificate, produce_capacity_certificate
    from semantics.independent.m1f_model import observe
    from semantics.independent.m1f_suite import fixed_programs

    suite = unittest.defaultTestLoader.loadTestsFromName("semantics.independent.test_m1f_model")
    tests = suite.countTestCases()
    result = unittest.TextTestRunner().run(suite)
    if not result.wasSuccessful() or unittest.defaultTestLoader.errors:
        raise SystemExit(1)
    # R04 is the finite execution-cost witness, not the cheaper symbolic arithmetic.
    baseline = next(p for p in fixed_programs() if p["id"] == "R04-capacity-overflow-32")
    certificate = produce_capacity_certificate((1 << 32) - 1, 1, 32)
    times = []
    for operation in (lambda: observe(baseline), lambda: check_capacity_certificate(certificate)):
        start = time.perf_counter()
        for _ in range(1000):
            operation()
        times.append((time.perf_counter() - start) / 1000)
    if sys.platform == "win32":
        from ctypes import wintypes
        class Counters(ctypes.Structure):
            _fields_ = [("cb", wintypes.DWORD), ("faults", wintypes.DWORD)] + [
                (name, ctypes.c_size_t) for name in ("peak_ws", "ws", "peak_paged", "paged",
                                                    "peak_nonpaged", "nonpaged", "pagefile", "peak_pagefile")]
        kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        kernel.GetCurrentProcess.restype = wintypes.HANDLE
        psapi = ctypes.WinDLL("psapi", use_last_error=True)
        psapi.GetProcessMemoryInfo.argtypes = [wintypes.HANDLE, ctypes.POINTER(Counters), wintypes.DWORD]
        counters = Counters()
        counters.cb = ctypes.sizeof(counters)
        if not psapi.GetProcessMemoryInfo(kernel.GetCurrentProcess(), ctypes.byref(counters), counters.cb):
            raise ctypes.WinError(ctypes.get_last_error())
        peak = counters.peak_ws
    else:
        import resource
        peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss * 1024
    return dict(tests=tests, peak_working_set_mib=peak / 1048576,
                baseline_seconds_per_case=times[0], check_seconds_per_case=times[1])


if __name__ == "__main__":
    if sys.argv[1:] == ["--sample"]:
        print(json.dumps(sample()))
    elif not sys.argv[1:]:
        paths = ["semantics/independent/" + name for name in
                 ("m1f_model.py", "m1f_certificate.py", "m1f_suite.py", "test_m1f_model.py")]
        paths += ["experiments/independent-semantics-001/" + name for name in
                  ("measure-current.py", "production-corpus.json", "adapter-smoke.json")]
        def inputs():
            return {p: hashlib.sha256((ROOT / p).read_bytes()).hexdigest() for p in paths}
        before = inputs()
        samples = []
        for run in range(1, 6):
            start = time.perf_counter()
            child = subprocess.run([sys.executable, "-B", str(Path(__file__).resolve()), "--sample"],
                                   cwd=ROOT, stdout=subprocess.PIPE, text=True, check=True, timeout=20)
            elapsed = time.perf_counter() - start
            samples.append(dict(run=run, seconds=elapsed, exit_code=child.returncode, **json.loads(child.stdout)))
        if inputs() != before:
            raise SystemExit("Measurement inputs changed during the run")
        print(json.dumps(dict(host="windows" if sys.platform == "win32" else "ubuntu_wsl",
                              measured_on=str(date.today()), python=platform.python_version(),
                              platform=platform.platform(), sources=before, samples=samples)))
    else:
        raise SystemExit("Use no arguments for five samples, or --sample for the internal child")
