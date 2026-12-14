"""Install a pinned Linux release in sealed memory for one command tree."""

import argparse
from contextlib import ExitStack, contextmanager
import hashlib
import os
from pathlib import Path
import re
import stat
import struct
import subprocess


MAX_IMAGE = 256 * 1024 * 1024


def verified(path, expected, limit=MAX_IMAGE):
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as source:
        info = os.fstat(fd)
        if not stat.S_ISREG(info.st_mode) or info.st_size > limit:
            raise ValueError(f"invalid size or type for {path.name}")
        data = source.read(info.st_size + 1)
    if len(data) != info.st_size or hashlib.sha256(data).hexdigest() != expected:
        raise ValueError(f"SHA-256 mismatch for {path.name}")
    return data


def split(image):
    """Check the v4 template and v3 image checksum before splitting the worker."""
    marker = b"ANVL.release.v4!\x01"
    slot = image.find(marker) + len(marker)
    if (slot < len(marker) or len(image) < slot + 76 or not image.startswith(b"\x7fELF")
            or image[slot+32:slot+36] != struct.pack("<I", slot)):
        raise ValueError("expected a portable v4 release")
    mid = slot + (len(image) - slot) // 2
    root = hashlib.sha256(b"ANVL.image.v3\0" + struct.pack("<QQ", len(image), slot))
    for part in (image[:slot], bytes(32) + image[slot+32:mid], image[mid:]):
        root.update(hashlib.sha256(part).digest())
    if root.digest() != image[slot:slot+32]:
        raise ValueError("invalid v3 image digest")
    n, size = struct.unpack_from("<II", image, len(image) - 8)
    worker = len(image) - 40 - size
    if (not 4 <= n <= 4 * 1024 * 1024 or worker - n < slot + 36
            or size < 4 or image[worker:worker+4] != b"\x7fELF"):
        raise ValueError("invalid v3 release layout")
    return image[worker-n:worker], image[worker:-40], image[-40:]


def sealed(stack, name, contents):
    import fcntl
    fd = os.memfd_create(name, os.MFD_ALLOW_SEALING | os.MFD_CLOEXEC)
    stack.callback(os.close, fd)
    os.fchmod(fd, 0o500)
    data = contents(os.fstat(fd))
    if len(data) > MAX_IMAGE or os.write(fd, data) != len(data):
        raise ValueError("incomplete session file")
    seals = fcntl.F_SEAL_WRITE | fcntl.F_SEAL_GROW | fcntl.F_SEAL_SHRINK | fcntl.F_SEAL_SEAL
    fcntl.fcntl(fd, fcntl.F_ADD_SEALS, seals)
    if os.fstat(fd).st_size != len(data) or os.pread(fd, len(data), 0) != data:
        raise ValueError("session file changed before sealing")
    return fd


@contextmanager
def installed(folder, pin, tools):
    """Keep the verified files alive until the last synchronous launch exits."""
    if pin is None:
        yield {name: folder / name for name in tools}
        return
    if not hasattr(os, "memfd_create"):
        raise ValueError("session installation requires Linux memfd and procfs")
    manifest = verified(folder / "SHA256SUMS", pin, 65536)
    hashes = {}
    for line in manifest.decode("ascii").splitlines():
        digest, name = line.split("  ", 1)
        if name in hashes or not re.fullmatch("[0-9a-f]{64}", digest):
            raise ValueError("invalid SHA256SUMS")
        hashes[name] = digest
    template = verified(folder / "session-template", hashes.get("session-template"))
    with ExitStack() as stack:
        commands = {}
        for name in tools:
            if not re.fullmatch("anvl-[a-z0-9-]+", name):
                raise ValueError("invalid session tool name")
            payload, code, footer = split(verified(folder / name, hashes.get(name)))
            worker = sealed(stack, name + "-worker", lambda _: code)
            meta = os.fstat(worker)

            def launch_image(own):
                binding = struct.pack("<IIQQQQ", os.getpid(), worker, own.st_dev, own.st_ino,
                                      meta.st_dev, meta.st_ino)
                return template + payload + footer + binding + b"ANVL.session.v1!"

            fd = sealed(stack, name, launch_image)
            commands[name] = Path(f"/proc/{os.getpid()}/fd/{fd}")
        yield commands


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pin", required=True, help="trusted SHA-256 of SHA256SUMS")
    parser.add_argument("--bin-dir", type=Path, default=Path(__file__).resolve().parent)
    parser.add_argument("tool")
    parser.add_argument("command", nargs=argparse.REMAINDER, help="receives ANVL_EXE")
    args = parser.parse_args()
    if not args.command:
        parser.error("supply a command to use the installed tool")
    try:
        with installed(args.bin_dir, args.pin, [args.tool]) as commands:
            result = subprocess.run(args.command, env={**os.environ, "ANVL_EXE": str(commands[args.tool])})
            raise SystemExit(result.returncode)
    except (ValueError, OSError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
