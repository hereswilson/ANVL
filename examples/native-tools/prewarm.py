"""Compare interactive Linux batch requests with and without prewarmed workers."""

import argparse
from pathlib import Path
import signal
import statistics
import subprocess
import tempfile
import time

import batch
import compare
from session import installed


def exchange(child, path, expected, size, warm):
    reply = batch.frame(expected)
    from_read, from_start = [], []
    for _ in range(size):
        start = time.perf_counter_ns()
        if warm:
            child.stdin.write(b"\xff" * 4)
            child.stdin.flush()
            if child.stdout.read(4) != b"\0" * 4:
                raise ValueError("missing worker readiness acknowledgement")
        ready = time.perf_counter_ns() if warm else start
        child.stdin.write(batch.frame(path.read_bytes()))
        child.stdin.flush()
        # Bound the read by the independent fixture, never by a child-supplied length.
        if child.stdout.read(len(reply)) != reply:
            raise ValueError("incorrect framed reply")
        end = time.perf_counter_ns()
        from_read.append(end - ready)
        from_start.append(end - start)
    return from_read, from_start


def launch(exe, path, expected, size, warm, timeout=30):
    def expired(*_):
        raise TimeoutError("batch deadline exceeded")

    command = [exe, "--batch"]
    if warm:
        command.append("--prewarm")
    start = time.perf_counter_ns()
    try:
        with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE, env={"LC_ALL": "C", "PATH": "/no-toolchain"}) as child:
            # One deadline covers even a blocked pipe write or a stalled shutdown.
            previous = signal.signal(signal.SIGALRM, expired)
            try:
                signal.setitimer(signal.ITIMER_REAL, timeout)
                reads, starts = exchange(child, path, expected, size, warm)
                child.stdin.close()
                if child.stdout.read(1) or child.stderr.read(1) or child.wait() != 0:
                    raise ValueError("extra output, stderr or nonzero exit")
            finally:
                signal.setitimer(signal.ITIMER_REAL, 0)
                signal.signal(signal.SIGALRM, previous)
                if child.poll() is None:
                    child.kill()
    except (ValueError, OSError) as error:
        raise SystemExit(f"Cannot measure {command} on {path.name}: {error}") from error
    return reads, starts, time.perf_counter_ns() - start


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, default=Path(__file__).resolve().parent)
    parser.add_argument("--session-pin", help="use sealed tools pinned by this SHA-256 of SHA256SUMS")
    parser.add_argument("--samples", type=int, default=8)
    parser.add_argument("--batch-size", type=int, default=16)
    args = parser.parse_args(argv)
    size = args.batch_size
    if args.samples < 1 or not 1 <= size <= 64:
        parser.error("use positive --samples and a --batch-size from 1 to 64")
    mode = "sealed" if args.session_pin is not None else "portable"
    print(f"{mode}, {args.samples} batches of {size} requests after one warmup per mode.")
    print("Median ms from file read to reply (after READY for prewarm), from request start "
          "including reservation, and whole batch wall per request including launch and exit.")
    print("Session installation excluded. Use compare.py and search.py for fresh CLI results.")
    print("       tool        case      mode   read-reply  start-reply  wall/request")
    tools = ["anvl-wc", "anvl-search"]
    with installed(args.bin_dir.resolve(), args.session_pin, tools) as apps, tempfile.TemporaryDirectory() as tmp:
        for label, tool, path, expected in batch.cases(Path(tmp)):
            times = {warm: ([], [], []) for warm in (False, True)}
            for i in range(-1, args.samples):
                for warm in compare.launch_order(times, max(0, i)):
                    reads, starts, wall = launch(apps[tool], path, expected, size, warm)
                    if i >= 0:
                        times[warm][0].extend(reads)
                        times[warm][1].extend(starts)
                        times[warm][2].append(wall / size)
            for warm, samples in times.items():
                mode = "prewarm" if warm else "batch"
                ms = (statistics.median(values) / 1e6 for values in samples)
                print(f"{tool:>11} {label:>11} {mode:>9}", *(f"{t:12.3f}" for t in ms), flush=True)


if __name__ == "__main__":
    main()
