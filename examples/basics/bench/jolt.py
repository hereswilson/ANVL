"""Optional Jolt v0.3.0 Fibonacci probe. One JSONL record, outside the six-kernel score."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
VERSION = "jolt 0.3.0 self-hosted (macOS arm64)"


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def probe(args, row):
    compiler = args.jolt
    if (row["system"], row["machine"]) != ("Darwin", "arm64"):
        raise ValueError("requires Darwin arm64")
    if not compiler.is_absolute() or not compiler.is_file() or not os.access(compiler, os.X_OK):
        raise ValueError("supply an absolute path to a trusted executable with --jolt")

    config = (HERE / "bench.json").read_bytes()
    fib, = (k for k in json.loads(config)["kernels"] if k["name"] == "fib")
    source = HERE / "kernels/fib/fib.jt"
    row.update(compiler_sha256=sha(compiler), source_sha256=sha(source),
               config_sha256=hashlib.sha256(config).hexdigest(),
               n=fib["sizes"][args.size]["N"], expected=fib["expected"][args.size])

    with tempfile.TemporaryDirectory(prefix="jolt-fib-") as tmp:
        work = Path(tmp).resolve()
        exe = work / "fib"

        def run(cmd):
            return subprocess.run(cmd, cwd=work, stdin=subprocess.DEVNULL,
                                  capture_output=True, timeout=60)

        version = run([str(compiler), "--version"])
        row["compiler_version"] = version.stdout.decode("utf-8", "replace").rstrip("\n")[:128]
        if (version.returncode, version.stdout, version.stderr) != (0, (VERSION + "\n").encode(), b""):
            raise ValueError(f"expected version {VERSION}")

        row["phase"] = "build"
        start = time.perf_counter_ns()
        built = run([str(compiler), "build", str(source), "-o", str(exe)])
        row["build_ns"] = time.perf_counter_ns() - start
        if built.returncode or not exe.is_file() or exe.is_symlink():
            raise ValueError(f"build failed or missing executable (exit {built.returncode})")
        row.update(native_bytes=exe.stat().st_size, native_sha256=sha(exe), repeat_ns=[])

        def launch(size, phase):
            row["phase"] = phase
            cmd = [str(exe), str(fib["sizes"][size]["N"])]
            expected = (fib["expected"][size] + "\n").encode("ascii")
            if phase != "control":
                start = time.perf_counter_ns()
            result = run(cmd)
            if phase != "control":
                elapsed = time.perf_counter_ns() - start
            if (result.returncode, result.stdout, result.stderr) != (0, expected, b""):
                raise ValueError(f"incorrect output or exit (exit {result.returncode}, "
                                 f"stdout {result.stdout[:64]!r}, stderr {len(result.stderr)} bytes)")
            if phase != "control":
                return elapsed

        row["first_ns"] = launch(args.size, "first")
        for i in range(args.repeat):
            row["repeat_ns"].append(launch(args.size, f"repeat-{i + 1}"))
        # An executable that ignores argv can pass every selected-size launch.
        row["control_size"] = "medium" if args.size == "small" else "small"
        launch(row["control_size"], "control")
        row["phase"] = "identity"
        if (sha(compiler), sha(source), sha(exe)) != (
                row["compiler_sha256"], row["source_sha256"], row["native_sha256"]):
            raise ValueError("compiler, source or executable changed")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--jolt", type=Path, required=True, help="absolute path to trusted self-hosted Jolt")
    parser.add_argument("--size", choices=("small", "medium", "full"), default="small")
    parser.add_argument("--repeat", type=int, default=3, help="fresh launches after the first (default 3)")
    args = parser.parse_args(argv)
    if args.repeat < 1:
        parser.error("--repeat must be positive")
    # Avoid platform.uname's shell fallback on Windows, even on the unavailable path.
    host = os.uname() if hasattr(os, "uname") else None
    row = dict(kernel="fib", toolchain="jolt", size=args.size, repeat=args.repeat,
               system=host.sysname if host else sys.platform, machine=host.machine if host else None,
               release=host.release if host else None,
               python=platform.python_version(), phase="preflight")
    try:
        probe(args, row)
    except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
        unavailable = row["phase"] == "preflight"
        reason = "timeout after 60s" if isinstance(exc, subprocess.TimeoutExpired) else str(exc)
        row.update(status="unavailable" if unavailable else "failed", reason=reason)
        code = 2 if unavailable else 1
    else:
        row.update(status="ok", phase="complete")
        code = 0
    print(json.dumps(row))
    return code


if __name__ == "__main__":
    raise SystemExit(main())
