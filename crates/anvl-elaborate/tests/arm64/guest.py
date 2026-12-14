"""Boot sandboxed ANVL workers in a disposable Linux AArch64 guest.

Use --llvm to compile hosted IR with Clang and exercise a third worker.
"""

import argparse
import os
from pathlib import Path
import stat
from subprocess import run
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
TARGET = "aarch64-unknown-linux-gnu"
SOURCES = {
    "quickstart": ROOT / "examples/quickstart.anvl",
    "validator": ROOT / "examples/telemetry-validation/validator.anvl",
}


def initramfs(work, sources):
    # Linux newc archive. Describe the console in the archive so the host needs
    # neither root nor device nodes. The guest gets no disk or shared folders.
    image = bytearray()

    def add(name, mode, data=b"", device=(0, 0)):
        path = name.encode() + b"\0"
        fields = (len(image) + 1, mode, 0, 0, 1, 0, len(data), 0, 0,
                  *device, len(path), 0)
        image.extend(b"070701" + b"".join(b"%08x" % n for n in fields) + path)
        image.extend(bytes(-len(image) % 4))
        image.extend(data)
        image.extend(bytes(-len(image) % 4))

    add("dev", stat.S_IFDIR | 0o755)
    add("dev/console", stat.S_IFCHR | 0o600, device=(5, 1))
    for name in ("init", *sources):
        add(name, stat.S_IFREG | 0o755, (work / name).read_bytes())
    add("TRAILER!!!", 0)
    image.extend(bytes(-len(image) % 512))
    (work / "guest.cpio").write_bytes(image)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("anvl", type=Path, help="CLI built with --features native-arm64")
    parser.add_argument("kernel", type=Path, help="bootable Arm64 Linux Image with initramfs and seccomp")
    parser.add_argument("--llvm", action="store_true", help="test hosted LLVM instead of Cranelift")
    args = parser.parse_args()
    cli = args.anvl.resolve(strict=True)
    sources = SOURCES.copy()
    if args.llvm:
        sources["mixed"] = HERE.parent / "hosted_llvm/mixed.anvl"
    cc = [os.environ.get("AARCH64_CC", "aarch64-linux-gnu-gcc"),
          "-std=c11", "-O2", "-march=armv8-a", "-static", "-ffp-contract=off",
          "-fno-fast-math", "-Wall", "-Wextra", "-Werror"]
    qemu = os.environ.get("QEMU_SYSTEM_AARCH64", "qemu-system-aarch64")
    runtime = ROOT / "crates/anvl-native/src/shared/native_runtime.c"
    with TemporaryDirectory(prefix="anvl-arm64-") as directory:
        work = Path(directory)
        defines = ["-DANVL_LLVM"] if args.llvm else []
        run([*cc, *defines, HERE / "guest.c", "-o", work / "init"], check=True)
        if args.llvm:
            for name, source in sources.items():
                ir = work / f"{name}.ll"
                run([cli, "build", source, "--native", "--emit-hosted-llvm", TARGET, "-o", ir],
                    check=True, timeout=60)
                if f'target triple = "{TARGET}"' not in ir.read_text(encoding="utf-8").splitlines():
                    raise SystemExit(f"expected hosted LLVM IR for {TARGET}")
        for mode, opt in (("none", "-O0"), ("speed", "-O2")):
            for name, source in sources.items():
                obj = work / f"{name}-{mode}.o"
                if args.llvm:
                    run([os.environ.get("CLANG", "clang"), f"--target={TARGET}", "-march=armv8-a",
                         opt, "-c", work / f"{name}.ll", "-o", obj], check=True, timeout=60)
                else:
                    run([cli, "build", source, "--native", "--native-opt", mode,
                         "--emit-object", TARGET, "-o", obj], check=True)
                run([*cc, obj, runtime, "-lm", "-o", work / name], check=True)
            initramfs(work, sources)
            guest = run([qemu, "-machine", "virt,accel=tcg", "-cpu", "cortex-a53",
                         "-m", "768M", "-smp", "1", "-nographic", "-nodefaults",
                         "-no-user-config", "-nic", "none", "-serial", "stdio",
                         "-monitor", "none", "-no-reboot", "-kernel", args.kernel,
                         "-initrd", work / "guest.cpio", "-append",
                         "console=ttyAMA0 rdinit=/init panic=1 quiet -- anvl-test-guest"],
                        input="", capture_output=True, text=True, timeout=90)
            # QEMU can exit successfully on a guest panic with -no-reboot.
            count = 15 if args.llvm else 11
            if guest.returncode or f"ANVL ARM64 PASS {count}" not in guest.stdout.splitlines():
                raise SystemExit(f"{mode} guest failed\n{guest.stdout}\n{guest.stderr}")
            label = f"LLVM {opt}" if args.llvm else f"Cranelift {mode}"
            print(f"{label} passed {count} worker cases under Linux AArch64")


if __name__ == "__main__":
    main()
