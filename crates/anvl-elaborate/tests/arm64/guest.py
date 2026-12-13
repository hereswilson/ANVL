"""Boot two sandboxed ANVL workers in a disposable Linux AArch64 guest."""

import argparse
import os
from pathlib import Path
import stat
from subprocess import run
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
SOURCES = {
    "quickstart": ROOT / "examples/quickstart.anvl",
    "validator": ROOT / "examples/telemetry-validation/validator.anvl",
}


def initramfs(work):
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
    for name in ("init", *SOURCES):
        add(name, stat.S_IFREG | 0o755, (work / name).read_bytes())
    add("TRAILER!!!", 0)
    image.extend(bytes(-len(image) % 512))
    (work / "guest.cpio").write_bytes(image)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("anvl", type=Path, help="CLI built with --features native-arm64")
    parser.add_argument("kernel", type=Path, help="bootable Arm64 Linux Image with initramfs and seccomp")
    args = parser.parse_args()
    cc = [os.environ.get("AARCH64_CC", "aarch64-linux-gnu-gcc"),
          "-std=c11", "-O2", "-march=armv8-a", "-static", "-ffp-contract=off",
          "-fno-fast-math", "-Wall", "-Wextra", "-Werror"]
    qemu = os.environ.get("QEMU_SYSTEM_AARCH64", "qemu-system-aarch64")
    runtime = ROOT / "crates/anvl-native/src/shared/native_runtime.c"
    with TemporaryDirectory(prefix="anvl-arm64-") as directory:
        work = Path(directory)
        run([*cc, HERE / "guest.c", "-o", work / "init"], check=True)
        for mode in ("none", "speed"):
            for name, source in SOURCES.items():
                obj = work / f"{name}-{mode}.o"
                run([args.anvl.resolve(), "build", source, "--native", "--native-opt", mode,
                     "--emit-object", "aarch64-unknown-linux-gnu", "-o", obj], check=True)
                run([*cc, obj, runtime, "-lm", "-o", work / name], check=True)
            initramfs(work)
            guest = run([qemu, "-machine", "virt,accel=tcg", "-cpu", "cortex-a53",
                         "-m", "768M", "-smp", "1", "-nographic", "-nodefaults",
                         "-no-user-config", "-nic", "none", "-serial", "stdio",
                         "-monitor", "none", "-no-reboot", "-kernel", args.kernel,
                         "-initrd", work / "guest.cpio", "-append",
                         "console=ttyAMA0 rdinit=/init panic=1 quiet -- anvl-test-guest"],
                        input="", capture_output=True, text=True, timeout=90)
            # QEMU can exit successfully on a guest panic with -no-reboot.
            if guest.returncode or "ANVL ARM64 PASS 11" not in guest.stdout.splitlines():
                raise SystemExit(f"{mode} guest failed\n{guest.stdout}\n{guest.stderr}")
            print(f"{mode} passed quickstart and 10 telemetry cases under Linux AArch64")


if __name__ == "__main__":
    main()
