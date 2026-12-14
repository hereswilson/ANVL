"""Check hosted Mach-O objects, then run a trusted fixture on a matching Mac.

--objects-only permits cross-compilation without the macOS SDK. Native runs
use a fixed test driver, never an installed ANVL worker or a sandbox claim.
"""

import argparse
import os
from pathlib import Path
import struct
from subprocess import run
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
SOURCE = HERE / "mixed.anvl"
MACH_CPU = {"x86_64-apple-darwin": 0x01000007, "aarch64-apple-darwin": 0x0100000C}


def check_interpreters(cli):
    for value, expected in [("1", "18446744073709551623"), ("3", "18446744073709551618"),
                            ("255", "anvl: program panicked: Overflow")]:
        result = run([cli, "run", SOURCE, value], capture_output=True, text=True, timeout=60)
        wanted = (1, "", expected) if value == "255" else (0, expected, "")
        if (result.returncode, result.stdout.strip(), result.stderr.strip()) != wanted:
            raise SystemExit(f"unexpected interpreter result for {value}: {result}")


def check_object(obj, target):
    # Little-endian MH_MAGIC_64, expected CPU type, MH_OBJECT.
    data = obj.read_bytes()
    if len(data) < 32 or struct.unpack_from("<II4xI", data) != (0xFEEDFACF, MACH_CPU[target], 1):
        raise SystemExit(f"expected a 64-bit Mach-O object for {target}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("anvl", type=Path)
    parser.add_argument("--target", required=True, choices=MACH_CPU)
    parser.add_argument("--objects-only", action="store_true")
    args = parser.parse_args()
    target = args.target
    if not args.objects_only:
        # Reuse native-host detection, including Rosetta rejection.
        sys.path.insert(0, str(HERE.parent / "freestanding"))
        from host import host_triple
        actual = host_triple()
        if actual != target:
            raise SystemExit(f"expected native {target}, detected {actual}")

    cli = args.anvl.resolve(strict=True)
    check_interpreters(cli)
    cpu = "armv8-a" if target.startswith("aarch64-") else "x86-64-v2"
    clang = [os.environ.get("CLANG", "clang"), f"--target={target}", f"-march={cpu}",
             "-mmacosx-version-min=11.0"]
    with TemporaryDirectory(prefix="anvl-hosted-") as directory:
        work = Path(directory)
        ir = work / "mixed.ll"
        run([cli, "build", SOURCE, "--native", "--emit-hosted-llvm", target, "-o", ir],
            check=True, timeout=60)
        if f'target triple = "{target}"' not in ir.read_text(encoding="utf-8").splitlines():
            raise SystemExit(f"expected hosted LLVM IR for {target}")
        driver = work / "driver.o"
        if not args.objects_only:
            run([*clang, "-std=c11", "-O2", "-ffp-contract=off", "-fno-fast-math", "-Wall",
                 "-Wextra", "-Werror", "-I", ROOT / "crates/anvl-native/src/shared", "-c",
                 HERE / "driver.c", "-o", driver], check=True, timeout=60)
        for opt in ("-O0", "-O2"):
            obj = work / f"mixed{opt}.o"
            run([*clang, opt, "-c", ir, "-o", obj], check=True, timeout=60)
            check_object(obj, target)
            if args.objects_only:
                print(f"{target} {opt} Mach-O object passed, no linking or execution")
                continue
            exe = work / f"mixed{opt}"
            run([*clang, driver, obj, "-o", exe], check=True, timeout=60)
            for value, code in [("1", 0), ("3", 0), ("255", 101), ("denied", 102)]:
                result = run([exe, value], capture_output=True, timeout=10)
                if result.returncode != code or result.stdout or result.stderr:
                    raise SystemExit(f"{target} {opt} unexpected fixture result: {result}")
            print(f"{target} {opt} passed two wide returns, checked panic and allocation denial")


if __name__ == "__main__":
    main()
