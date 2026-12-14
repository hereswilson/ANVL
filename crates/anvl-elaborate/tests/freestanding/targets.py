"""Cross-compile the telemetry validator and check object identity and symbols.

Use --linux-qemu to link and run the ARM64 and RV64 Linux cases as well.
CLANG, LLVM_NM, LLVM_READOBJ, LD_LLD, QEMU_AARCH64 and QEMU_RISCV64 can
override tool paths. Clang and the inspection tools must cover all targets.
"""

import argparse
import os
from pathlib import Path
from shutil import copyfile
from subprocess import PIPE, run
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[4]
TESTS = ROOT / "crates/anvl-elaborate/tests"
SOURCE = ROOT / "examples/telemetry-validation/validator.anvl"

# Expected LLVM file format prefix and machine, independent of host detection.
TARGETS = {
    "x86_64-unknown-linux-gnu": ("elf64", "x86_64"),
    "aarch64-unknown-linux-gnu": ("elf64", "aarch64"),
    "x86_64-apple-darwin": ("Mach-O", "x86_64"),
    "aarch64-apple-darwin": ("Mach-O", "aarch64"),
    "x86_64-pc-windows-msvc": ("COFF", "x86_64"),
    "aarch64-pc-windows-msvc": ("COFF", "aarch64"),
    "riscv64-unknown-linux-gnu": ("elf64", "riscv64"),
    "thumbv7m-none-eabi": ("elf32", "arm"),
    "riscv32-unknown-elf": ("elf32", "riscv32"),
    "aarch64-linux-android24": ("elf64", "aarch64"),
    "arm64-apple-ios15.0": ("Mach-O", "aarch64"),
    "x86_64-unknown-freebsd": ("elf64", "x86_64"),
    "x86_64-unknown-linux-musl": ("elf64", "x86_64"),
}
EMULATED = {
    "aarch64-unknown-linux-gnu": os.getenv("QEMU_AARCH64", "qemu-aarch64"),
    "riscv64-unknown-linux-gnu": os.getenv("QEMU_RISCV64", "qemu-riscv64"),
}


def inspect(work, obj, target):
    fmt, arch = TARGETS[target]
    options = ["--macho-version-min"] if fmt == "Mach-O" else []
    headers = run([os.getenv("LLVM_READOBJ", "llvm-readobj"), "--file-headers", *options, obj],
                  cwd=work, timeout=30, check=True, text=True, stdout=PIPE).stdout.splitlines()
    if f"Arch: {arch}" not in headers or not any(h.startswith("Format: " + fmt) for h in headers):
        raise SystemExit(f"{target}: wrong object format or machine: {headers[:5]}")
    if fmt == "Mach-O":
        platform, version = ("macos", "11.0") if target.endswith("darwin") else ("ios", "15.0")
        fields = {h.strip() for h in headers}
        if not {f"Platform: {platform}", f"Version: {version}"} <= fields:
            raise SystemExit(f"{target}: wrong Apple platform or deployment version")
    if target.endswith("freebsd") and not any("OS/ABI: FreeBSD " in h for h in headers):
        raise SystemExit(f"{target}: missing FreeBSD ABI")
    if fmt == "COFF" and (work / obj).read_bytes()[4:8] != bytes(4):
        raise SystemExit(f"{target}: non-reproducible COFF timestamp")
    names = run([os.getenv("LLVM_NM", "llvm-nm"), "--extern-only", "--format=posix", obj],
                cwd=work, timeout=30, check=True, text=True, stdout=PIPE).stdout.splitlines()
    entry = "_anvl_entry" if fmt == "Mach-O" else "anvl_entry"
    if [line.split()[:2] for line in names] != [[entry, "T"]]:
        raise SystemExit(f"{target}: unexpected exports or runtime references: {names}")


def execute(work, cc, obj, target, expected, *flags):
    run([*cc, *flags, "-O2", "-fno-stack-protector", "-Wall", "-Wextra", "-Werror",
         TESTS / "llvm/linux.c", "-o", "driver.o"], cwd=work, timeout=30, check=True)
    run([os.getenv("LD_LLD", "ld.lld"), "--no-undefined", "--no-relax", "-static",
         "-e", "_start", "driver.o", obj, "-o", "validator"], cwd=work, timeout=30, check=True)
    result = run([EMULATED[target], "./validator"], cwd=work, timeout=15, check=True,
                 input=b"", stdout=PIPE)
    if result.stdout != expected:
        raise SystemExit(f"{target} {obj}: incorrect QEMU output ({len(result.stdout)} bytes)")


def emit(cli, work, source, target, ir):
    run([cli, "build", os.path.relpath(source, work), "--native", "--emit-llvm",
         target, "-o", ir], cwd=work, timeout=30, check=True)
    # Clang can override an IR target, so inspect the original module first.
    module = (work / ir).read_text().splitlines()
    if f'target triple = "{target}"' not in module:
        raise SystemExit(f"expected LLVM IR for {target}")
    return module


def archive(work, obj, target, directory):
    folder = directory / target
    folder.mkdir()
    path = folder / ("telemetry.lib" if "windows" in target else "libtelemetry.a")
    ar = os.getenv("LLVM_AR", "llvm-ar")
    run([ar, "rcsD", path, obj], cwd=work, timeout=30, check=True)
    member = run([ar, "p", path, obj], cwd=work, timeout=30, check=True, stdout=PIPE)
    if member.stdout != (work / obj).read_bytes():
        raise SystemExit(f"{target}: archive member differs from tested object")
    copyfile(work / "validator.ll", folder / "validator.ll")
    copyfile(work / obj, folder / obj)


def universal(directory):
    lipo = os.getenv("LLVM_LIPO", "llvm-lipo")
    path = directory / "libtelemetry-macos.a"
    libs = [directory / f"{arch}-apple-darwin/libtelemetry.a" for arch in ("x86_64", "aarch64")]
    run([lipo, "-create", *libs, "-output", path], check=True, timeout=30)
    archs = run([lipo, "-archs", path], text=True, stdout=PIPE, check=True, timeout=30)
    if sorted(archs.stdout.split()) != ["arm64", "x86_64"]:
        raise SystemExit("macOS library needs both architectures")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("anvl", type=Path)
    parser.add_argument("--linux-qemu", action="store_true")
    parser.add_argument("--libraries", type=Path, help="save optimized objects and static libraries in a new directory")
    args = parser.parse_args()
    cli = args.anvl.resolve(strict=True)
    clang = os.getenv("CLANG", "clang")
    run([clang, "--version"], timeout=15, check=True)
    cache = ROOT / "target"
    cache.mkdir(exist_ok=True)
    if args.linux_qemu:
        # Share the same inputs and independent expected transcript as the boards.
        from boards import EXPECTED

    if args.libraries:
        args.libraries = args.libraries.resolve()
        args.libraries.mkdir()
        copyfile(SOURCE, args.libraries / SOURCE.name)
        copyfile(TESTS / "freestanding/telemetry.h", args.libraries / "telemetry.h")
    for target in TARGETS:
        with TemporaryDirectory(prefix="llvm-target-", dir=cache) as directory:
            work = Path(directory)
            print(target, flush=True)
            emit(cli, work, SOURCE, target, "validator.ll")
            rv64 = args.linux_qemu and target == "riscv64-unknown-linux-gnu"
            if rv64:
                source = work / "flip.anvl"
                source.write_text("module main; fn main(x: u32) -> u32 !{} { x ^ 2147483648_u32 }\n",
                                  encoding="ascii")
                module = emit(cli, work, source, target, "flip.ll")
                # Check the declared ABI as well as the register on return.
                if not any(line.startswith("define signext i32 @anvl_entry(i32 signext ") for line in module):
                    raise SystemExit("missing RV64 C ABI sign extension")
            cc = [clang, "--target=" + target, "-ffreestanding", "-c"]
            if target.endswith("darwin"):
                cc.append("-mmacosx-version-min=11.0")
            if "windows" in target:
                # Archive members do not need the incremental linker's timestamp.
                cc.append("-mno-incremental-linker-compatible")
            for opt in ("-O0", "-O2"):
                obj = f"validator{opt}.o"
                run([*cc, opt, "validator.ll", "-o", obj], cwd=work, timeout=30, check=True)
                inspect(work, obj, target)
                extra = ""
                if args.linux_qemu and target in EMULATED:
                    execute(work, cc, obj, target, EXPECTED)
                    extra = f", QEMU passed {len(EXPECTED) - 1} readings"
                if rv64:
                    run([*cc, opt, "flip.ll", "-o", "flip.o"], cwd=work, timeout=30, check=True)
                    execute(work, cc, "flip.o", target, b"!", "-DCHECK_RV64_ABI")
                    extra += " and RV64 ABI"
                print(f"  {opt} {(work / obj).stat().st_size} object bytes, no imports{extra}")
                if args.libraries and opt == "-O2":
                    archive(work, obj, target, args.libraries)
    if args.libraries:
        universal(args.libraries)


if __name__ == "__main__":
    main()
