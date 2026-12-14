"""Compile ANVL telemetry to LLVM IR and boot freestanding firmware in QEMU."""

import argparse
import os
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
SOURCE = ROOT / "examples/telemetry-validation/validator.anvl"
BOARDS = {
    "thumbv7m-none-eabi": (
        0, 0x20000000, os.getenv("QEMU_SYSTEM_ARM", "qemu-system-arm"), "-M", "mps2-an385"
    ),
    "riscv32-unknown-elf": (
        0x80000000, 0x80004000, os.getenv("QEMU_SYSTEM_RISCV32", "qemu-system-riscv32"),
        "-M", "virt", "-bios", "none"
    ),
}

# For each range every reading 0..255 is observed for each flag pair.
# A reversed range takes precedence even when either flag is clear.
INACTIVE = b"1" * (3 * 256)
EXPECTED = (
    INACTIVE + b"0" + b"4" * 255
    + INACTIVE + b"3" * 10 + b"0" * 91 + b"4" * 155
    + INACTIVE + b"3" * 127 + b"00" + b"4" * 127
    + INACTIVE + b"3" * 255 + b"0"
    + b"2" * (4 * 256)
    + b"!"  # Stack canary intact and test completed.
)


def static_frames(obj):
    # This validator and driver are acyclic. Summing every emitted frame
    # once overestimates their call chains. This does not cover interrupts.
    entries = obj.with_suffix(".su").read_text().splitlines()
    total = 0
    for entry in entries:
        _, size, kind = entry.rsplit("\t", 2)
        if kind != "static":
            raise SystemExit(f"unbounded frame: {entry}")
        total += int(size)
    if not entries:
        raise SystemExit(f"missing stack usage for {obj}")
    return total


def boot(target, ir, work):
    base, stack, *qemu = BOARDS[target]
    cc = [os.getenv("CLANG", "clang"), "--target=" + target, "-ffreestanding", "-fstack-usage", "-c"]
    driver = work / "board.o"
    run([*cc, "-std=c11", "-Wall", "-Wextra", "-Werror", "-Os", HERE / "board.c",
         "-o", driver], check=True, timeout=30)
    for level in ("-O0", "-O2"):
        validator, image = work / f"validator{level}.o", work / f"firmware{level}.elf"
        run([*cc, level, ir, "-o", validator], check=True, timeout=30)
        frames = static_frames(driver) + static_frames(validator)
        if frames > 1024 - 4:  # First word of the stack is a canary.
            raise SystemExit(f"{target} {level} exceeds stack budget ({frames} bytes)")
        run([os.getenv("LD_LLD", "ld.lld"), "--no-undefined", "--no-relax", "--print-memory-usage",
             f"--defsym=base={base}", f"--defsym=stack_bottom={stack}",
             "-T", HERE / "board.ld", driver, validator, "-o", image], check=True, timeout=30)
        guest = run([*qemu, "-accel", "tcg", "-nodefaults", "-no-user-config", "-nic", "none",
                     "-display", "none", "-serial", "stdio", "-monitor", "none", "-no-reboot",
                     "-kernel", image], capture_output=True, input=b"", timeout=15)
        if guest.returncode or guest.stdout != EXPECTED:
            index = next((n for n, (a, b) in enumerate(zip(guest.stdout, EXPECTED)) if a != b),
                         min(len(guest.stdout), len(EXPECTED)))
            raise SystemExit(f"{target} {level} QEMU exit {guest.returncode}, byte {index}: "
                             f"expected {EXPECTED[index:index+8]!r}, got {guest.stdout[index:index+8]!r}"
                             f"\n{guest.stderr.decode(errors='replace')}")
        print(f"{target} {level} passed {len(EXPECTED)-1} readings and stack canary, "
              f"{frames} bytes of static frames including driver", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("anvl", type=Path)
    parser.add_argument("--target", choices=BOARDS, help="default: boot both boards")
    args = parser.parse_args()
    # Relative paths on a shared volume also let WSL run a Windows-built CLI.
    cache = ROOT / "target"
    cache.mkdir(exist_ok=True)
    for target in [args.target] if args.target else BOARDS:
        with TemporaryDirectory(prefix="anvl-board-", dir=cache) as directory:
            work = Path(directory)
            ir = work / "validator.ll"
            run([args.anvl.resolve(strict=True), "build", os.path.relpath(SOURCE, work),
                 "--native", "--emit-llvm", target, "-o", ir.name],
                cwd=work, check=True, timeout=30)
            # Clang can override a mismatched module target when compiling IR.
            if f'target triple = "{target}"' not in ir.read_text().splitlines():
                raise SystemExit(f"expected LLVM IR for {target}")
            boot(target, ir, work)


if __name__ == "__main__":
    main()
