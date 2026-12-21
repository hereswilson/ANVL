"""Exact byte checks for the bounded CSV launcher. Run with --evidence NEW_DIRECTORY."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
LAUNCHER = HERE / "anvl_csv.py"
sys.path.insert(0, str(HERE.parent))
import csv_fixtures as frozen

# A nonempty prefix followed by a data error distinguishes the decoy from every fixture.
DECOY = b"name,value\nprivate-stdin-decoy,7\nbad,-1\n"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def diagnostic(category, line):
    return f"anvl-csv: {category.replace(' ', '_')} line={line}\n".encode("ascii")


def both(name, data, expected):
    yield name + "-stdin", ["--", "-"], data, expected
    yield name + "-file", ["--", name + ".csv"], data, expected


def cases():
    if (len(frozen.VALID), len(frozen.REJECT)) != (7, 30):
        raise ValueError("review changed CSV fixture inventory")
    for i, (_, data, output) in enumerate(frozen.VALID):
        yield from both(f"valid-{i}", data, (0, output, b""))
    for i, (_, data, code, line, category) in enumerate(frozen.REJECT):
        yield from both(f"reject-{i}", data, (code, b"", diagnostic(category, line)))
    data, output, code, line, category = frozen.LATE_DATA_ERROR
    yield from both("late-data-error", data, (code, output, diagnostic(category, line)))

    missing = "private-missing.csv"
    for name, args in [
        ("missing-separator", ["-"]),
        ("missing-input", ["--"]),
        ("extra-input", ["--", "-", "private-extra"]),
        ("unknown-option", ["--private-option", "--", missing]),
    ]:
        yield name, args, None, (3, b"", b"anvl-csv: invocation line=0\n")
    for name, path in [("missing", missing), ("denied", "private-denied.csv")]:
        yield name, ["--", path], None, (4, b"", b"anvl-csv: io line=0\n")

    # Independent invocations after failure, never a retry of failed input.
    yield from both("recovery", b"name,value\napi,2\n", (0, frozen.API, b""))

    # Only the exact "-" selects stdin. Keep "-/" literal, even on Windows.
    yield "missing-dash-slash", ["--", "-/"], None, (4, b"", b"anvl-csv: io line=0\n")
    yield from both("repeated-1954", b"name,value\n" + b"a,0\n" * 1954,
                    (0, b'{"name":"a","value":0}\n' * 1954, b""))
    yield ("repeated-10000-file", ["--", "repeated-10000.csv"], b"name,value\n" + b"a,0\n" * 10000,
           (0, b'{"name":"a","value":0}\n' * 10000, b""))


def run_case(directory, name, args, data, expected):
    stdin = DECOY
    if args == ["--", "-/"]:
        # Isolate the missing path without ever converting the argument to a Path.
        directory = directory / "empty-cwd"
        directory.mkdir()
    elif data is not None:
        if args == ["--", "-"]:
            stdin = data
        else:
            with (directory / args[1]).open("xb") as selected:
                selected.write(data)
    command = [sys.executable, "-B", str(LAUNCHER), *args]
    started = time.monotonic_ns()
    try:
        result = subprocess.run(command, cwd=directory, input=stdin, capture_output=True, timeout=90)
        code, out, err = result.returncode, result.stdout, result.stderr
        failure = None
    except subprocess.TimeoutExpired as exc:
        code, out, err, failure = None, exc.stdout or b"", exc.stderr or b"", "timeout"
    except OSError as exc:
        code, out, err, failure = None, b"", b"", type(exc).__name__
    elapsed = time.monotonic_ns() - started
    return {
        "case": name, "elapsed_ns": elapsed, "exit": code, "expected_exit": expected[0],
        "input_sha256": digest(data) if data is not None else None,
        "stdin_sha256": digest(stdin),
        "stdout_bytes": len(out), "stdout_sha256": digest(out),
        "stderr_bytes": len(err), "stderr_sha256": digest(err),
        "expected_stdout_sha256": digest(expected[1]), "expected_stderr_sha256": digest(expected[2]),
        "failure": failure, "passed": (code, out, err) == expected,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--evidence", type=Path, required=True)
    directory = parser.parse_args().evidence.resolve()
    sources = [Path(__file__), Path(frozen.__file__), LAUNCHER]
    hashes = {path.name: digest(path.read_bytes()) for path in sources}
    directory.mkdir(parents=True, exist_ok=False)
    denied = directory / "private-denied.csv"
    if os.name == "nt":
        denied.mkdir()  # Windows denies a normal file open on a directory.
    else:
        denied.touch(mode=0, exist_ok=False)  # Run as an unprivileged user.

    rows = []
    for case in cases():
        row = run_case(directory, *case)
        rows.append(row)
        print("PASS" if row["passed"] else "FAIL", row["case"], row["exit"], flush=True)
    passed = sum(row["passed"] for row in rows)
    stable = all(digest(path.read_bytes()) == hashes[path.name] for path in sources)
    report = {"platform": sys.platform, "sources_sha256": hashes, "sources_unchanged": stable,
              "passed": passed, "failed": len(rows) - passed, "cases": rows}
    with (directory / "results.json").open("x", encoding="utf-8") as output:
        json.dump(report, output, indent=2)
        output.write("\n")
    return 0 if stable and passed == len(rows) == 88 else 1


if __name__ == "__main__":
    sys.exit(main())
