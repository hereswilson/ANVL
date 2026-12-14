"""Compare Linux word-count launches. Keep syscall tracing out of latency samples."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import statistics
import tempfile

from compare import AWK, checked_outcome, launch_order
from session import installed


def checked_run(command, expected):
    if isinstance(expected, bytes):
        return checked_outcome(command, 0, expected, b"")
    return checked_outcome(command, *expected)


def fixtures(directory):
    for label, records in [("empty", 0), ("short", 8192), ("long", 1)]:
        path = directory / label
        # Change only the separators between pairs. Never omit the final LF.
        if records:
            path.write_bytes((b"one two " * (8192 // records - 1) + b"one two\n") * records)
            expected = b"Counts { bytes: 65536, scalars: 65536, words: 16384 }\n"
        else:
            path.write_bytes(b"")
            expected = b"Counts { bytes: 0, scalars: 0, words: 0 }\n"
        yield label, path, expected


def commands(binaries, directory, before_worker):
    cases = {}
    for label, path, expected in fixtures(directory):
        tools = {key: [exe, AWK if key == "bawk" else "--input", path]
                 for key, exe in binaries.items()}
        cases[label] = tools, expected
    if before_worker:
        # Release launchers admit the executable before parsing options.
        # An unrelated failure, including a corrupt image, must never score.
        usage = b"anvl: standalone options are --input, --unwrap and -- before literal arguments\n"
        tools = {key: [exe, "--unknown"] for key, exe in binaries.items() if key != "bawk"}
        cases["before_worker"] = tools, (1, b"", usage)
    return cases


def usage():
    import resource
    r = resource.getrusage(resource.RUSAGE_CHILDREN)
    return r.ru_utime, r.ru_stime, r.ru_minflt, r.ru_majflt


def measure(cases, samples, counters=usage):
    result = {}
    for case, (commands, expected) in cases.items():
        result[case] = {key: [] for key in commands}
        for cmd in commands.values():
            checked_run(cmd, expected)
    labels = list(cases)
    for i in range(samples):
        # Rotate both file order and which implementation runs first.
        offset = i % len(labels)
        for case in labels[offset:] + labels[:offset]:
            commands, expected = cases[case]
            for key in launch_order(commands, i):
                start = counters()
                ns = checked_run(commands[key], expected)
                delta = [b - a for a, b in zip(start, counters())]
                result[case][key].append((ns, *delta))
    for tools in result.values():
        for key, rows in tools.items():
            wall, user, system, minor, major = zip(*rows)
            ordered = sorted(wall)
            tools[key] = {
                "median_ms": statistics.median(wall) / 1e6,
                "p95_ms": ordered[(95 * samples - 1) // 100] / 1e6,
                "p99_ms": ordered[(99 * samples - 1) // 100] / 1e6,
                "mean_user_ms": statistics.mean(user) * 1000,
                "mean_system_ms": statistics.mean(system) * 1000,
                "median_minor_faults": statistics.median(minor),
                "total_major_faults": sum(major),
            }
    return result


def summarize_trace(lines, binary, source):
    counts = dict(execs=0, threads=0, input_reads=0, input_read_bytes=0,
                  image_read_bytes=0, worker_write_bytes=0, socket_sends=0, socket_send_bytes=0,
                  seccomp_install_us=[])
    for line in lines:
        # -ff gives each task a separate stream. Count successful transfers,
        # not the requested sizes, failed calls, or both sides of a socket.
        call, _, args = line.partition("(")
        args, _, ret = args.rpartition(" = ")
        if not ret or not ret.split()[0].isdecimal():
            continue
        n = int(ret.split()[0])
        if call in ("execve", "execveat") and n == 0:
            counts["execs"] += 1
        elif n == 0 and (
            (call == "prctl" and args.startswith("PR_SET_SECCOMP, SECCOMP_MODE_FILTER,"))
            or (call == "seccomp" and args.startswith("SECCOMP_SET_MODE_FILTER,"))
        ):
            # Keep these per-call elapsed times separate from untraced
            # latency. Scheduling and tracer overhead can dominate them.
            if duration := re.search(r"<(\d+\.\d+)>$", ret):
                counts["seccomp_install_us"].append(round(float(duration[1]) * 1e6))
        elif call in ("clone", "clone3") and n and "CLONE_THREAD" in args:
            counts["threads"] += 1
        elif n and call in ("sendto", "sendmsg"):
            counts["socket_sends"] += 1
            counts["socket_send_bytes"] += n
        # strace -yy marks unlinked files after the closing angle bracket.
        elif n and (fd := re.match(r"\d+<([^>]+)>(?:\(deleted\))?,", args)):
            path = fd[1]
            if call in ("read", "pread64", "readv"):
                if path == str(source):
                    counts["input_reads"] += 1
                    counts["input_read_bytes"] += n
                if path == str(binary):
                    counts["image_read_bytes"] += n
            elif call in ("write", "pwrite64", "writev") and path.endswith("/program.exe"):
                counts["worker_write_bytes"] += n
    if not counts["execs"]:
        raise ValueError("no successful exec in strace output")
    return counts


def trace(tracer, command, expected):
    with tempfile.TemporaryDirectory() as folder:
        prefix = Path(folder) / "syscalls"
        checked_run([tracer, "-ff", "-qq", "-yy", "-T", "-s", "0", "-o", prefix, "--", *command],
                    expected)
        lines = (line for log in prefix.parent.glob("syscalls.*")
                 for line in log.read_text(errors="replace").splitlines())
        binary = command[0]
        # strace renders a memfd by its kernel name instead of the
        # installer's /proc/<pid>/fd/<number> handle.
        if str(binary).startswith(f"/proc/{os.getpid()}/fd/"):
            binary = os.readlink(binary).removesuffix(" (deleted)")
        return summarize_trace(lines, binary, command[-1])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--anvl", type=Path, default=Path(__file__).with_name("anvl-wc"))
    parser.add_argument("--session-pin", help="install first using this trusted SHA-256 of SHA256SUMS")
    parser.add_argument("--baseline", type=Path, help="previous release anvl-wc executable")
    parser.add_argument("--before-worker", action="store_true",
                        help="also time ANVL release startup through option rejection")
    parser.add_argument("--bawk", type=Path, required=True)
    parser.add_argument("--strace", type=Path, help="optional path to Linux strace")
    parser.add_argument("--samples", type=int, default=42)
    args = parser.parse_args()
    if platform.system() != "Linux" or args.samples < 1:
        parser.error("use Linux and a positive sample count")

    app = args.anvl.absolute()
    with installed(app.parent, args.session_pin, [app.name]) as apps, tempfile.TemporaryDirectory() as folder:
        binaries = {"anvl": apps[app.name] if args.session_pin else app.resolve(), "bawk": args.bawk.resolve()}
        if args.baseline:
            binaries["baseline"] = args.baseline.resolve()
        cases = commands(binaries, Path(folder).resolve(), args.before_worker)
        report = {
            "host": platform.uname().release + " " + platform.machine(),
            "samples": args.samples,
            "session_pin": args.session_pin,
            "sha256": {key: hashlib.sha256(path.read_bytes()).hexdigest()
                       for key, path in binaries.items()},
            "untraced": measure(cases, args.samples),
        }
        if args.strace:
            report["traced"] = {
                case: {key: trace(args.strace.resolve(), cmd, expected)
                       for key, cmd in commands.items()}
                for case, (commands, expected) in cases.items()
            }
        print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
