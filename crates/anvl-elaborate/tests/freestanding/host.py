"""Compare the ANVL telemetry example with an exhaustive host C oracle."""

import argparse
import ctypes
import errno
import os
from pathlib import Path
import platform
from statistics import median
from subprocess import PIPE, run
from tempfile import TemporaryDirectory
from time import perf_counter

ROOT = Path(__file__).resolve().parents[4]
SOURCE = ROOT / "examples/telemetry-validation/validator.anvl"

# Independent decision table from examples/telemetry-validation/README.md.
ORACLE = r"""
#include <stdint.h>
#include <stdio.h>

extern uint32_t anvl_entry(uint32_t, uint32_t, uint32_t, uint32_t, uint32_t);

int main(void) {
    unsigned count = 0;
    for (unsigned lo = 0; lo < 256; ++lo)
    for (unsigned hi = 0; hi < 256; ++hi)
    for (unsigned flags = 0; flags < 4; ++flags)
    for (unsigned x = 0; x < 256; ++x) {
        unsigned want = lo > hi ? 2 : flags != 3 ? 1 : x < lo ? 3 : x > hi ? 4 : 0;
        unsigned got = anvl_entry(x, lo, hi, flags & 1, flags >> 1);
        if (want != got) {
            fprintf(stderr, "reading=%u [%u,%u] flags=%u expected %u, got %u\n",
                    x, lo, hi, flags, want, got);
            return 1;
        }
        ++count;
    }
    printf("%u\n", count);
    return 0;
}
"""


def host_triple():
    system = platform.system()
    machine = platform.machine().lower()
    if system == "Windows":
        # A translated process can report x64 even when the host is Arm64.
        process, native = ctypes.c_ushort(), ctypes.c_ushort()
        kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        current = ctypes.c_void_p(-1)
        if not kernel.IsWow64Process2(current, ctypes.byref(process), ctypes.byref(native)):
            raise ctypes.WinError(ctypes.get_last_error())
        machine = {0x8664: "x86_64", 0xAA64: "aarch64"}.get(native.value)
    elif system == "Darwin" and machine == "x86_64":
        # Reject Rosetta as evidence for an Intel runner.
        translated = ctypes.c_int()
        size = ctypes.c_size_t(ctypes.sizeof(translated))
        sysctl = ctypes.CDLL(None, use_errno=True).sysctlbyname
        if sysctl(b"sysctl.proc_translated", ctypes.byref(translated),
                  ctypes.byref(size), None, ctypes.c_size_t(0)) != 0:
            if ctypes.get_errno() != errno.ENOENT:
                raise OSError(os.strerror(ctypes.get_errno()))
        elif translated.value:
            raise SystemExit("a native macOS Python interpreter is required")
    arch = {"x86_64": "x86_64", "aarch64": "aarch64", "arm64": "aarch64"}.get(machine)
    suffix = {"Windows": "pc-windows-msvc", "Linux": "unknown-linux-gnu",
              "Darwin": "apple-darwin"}.get(system)
    if not arch or not suffix:
        raise SystemExit(f"unsupported host {system} {machine}")
    return f"{arch}-{suffix}"


def check_output(command, expected, work):
    result = run(command, cwd=work, timeout=60, check=True, stdout=PIPE, text=True)
    if result.stdout.strip() != expected:
        raise SystemExit(f"{command} expected {expected}, got {result.stdout!r}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("anvl", type=Path, help="path to freshly built CLI")
    parser.add_argument("--target", help="require this exact host triple")
    parser.add_argument("--timings", action="store_true",
                        help="time six paired, checked runs after warmup")
    args = parser.parse_args()
    target = host_triple()
    if args.target and args.target != target:
        raise SystemExit(f"expected {args.target}, detected {target}")
    cli = args.anvl.resolve(strict=True)
    clang = [os.environ.get("CLANG", "clang"), f"--target={target}"]
    run([*clang, "--version"], check=True, timeout=15)
    cache = ROOT / "target"
    cache.mkdir(exist_ok=True)
    with TemporaryDirectory(prefix="anvl-telemetry-", dir=cache) as directory:
        work = Path(directory)
        for inputs, expected in [
            ("10 10 100 true true", "0"), ("255 0 255 false true", "1"),
            ("42 10 9 false false", "2"), ("9 10 100 true true", "3"),
            ("101 10 100 true true", "4"),
        ]:
            check_output([cli, "run", SOURCE, *inputs.split()], expected, work)
        ir = work / "validator.ll"
        run([cli, "build", SOURCE, "--native", "--emit-llvm", target, "-o", ir],
            cwd=work, check=True, timeout=60)
        # Clang can silently retarget an input module.
        if f'target triple = "{target}"' not in ir.read_text(encoding="utf-8").splitlines():
            raise SystemExit(f"expected LLVM IR for {target}")
        oracle = work / "oracle.c"
        oracle.write_text(ORACLE, encoding="ascii")
        # Keep the oracle identical across optimization levels. Never give the
        # optimizer a chance to fold the tested function into its own oracle.
        driver = work / "oracle.o"
        run([*clang, "-O2", "-c", oracle, "-o", driver], cwd=work, check=True, timeout=60)
        programs = {}
        for opt in ("-O0", "-O2"):
            exe = work / ("validator" + opt + (".exe" if os.name == "nt" else ""))
            obj = work / f"validator{opt}.o"
            run([*clang, "-ffreestanding", opt, "-c", ir, "-o", obj],
                cwd=work, check=True, timeout=60)
            run([*clang, driver, obj, "-o", exe], cwd=work, check=True, timeout=60)
            check_output([exe], str(256**3 * 4), work)
            programs[opt] = exe
            print(f"{target} {opt} passed all {256**3 * 4:,} telemetry inputs, "
                  f"{obj.stat().st_size} object bytes")
        if args.timings:
            elapsed = {opt: [] for opt in programs}
            for i in range(6):
                for opt in (programs if i % 2 == 0 else reversed(programs)):
                    start = perf_counter()
                    check_output([programs[opt]], str(256**3 * 4), work)
                    elapsed[opt].append((perf_counter() - start) * 1000)
            for opt, times in elapsed.items():
                print(f"{opt} elapsed ms including startup and oracle, median {median(times):.1f}, "
                      f"range {min(times):.1f} to {max(times):.1f}")


if __name__ == "__main__":
    main()
