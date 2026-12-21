"""Check hand answers against in-memory SQLite. Pass --anvl PATH to run ANVL too."""

import argparse
from contextlib import closing
from itertools import dropwhile
from pathlib import Path
import sqlite3
import subprocess


HERE = Path(__file__).resolve().parent
VALID = {
    "tie": ("8\n8,12,125,1\n8,9,125,1", "8,9,125\n"),
    "reversed": ("8\n8,9,125,1\n8,12,125,1", "8,9,125\n"),
    "mixed": (HERE / "sample.csv", "8,42,99\n2,none\n5,none\n3,0,0\n8,42,99\n"),
    "no offers": ("3,1\n", "3,none\n1,none\n"),
    "maximum": ("0\r\n0,1,4294967295,1\r\n", "0,1,4294967295\n"),
}
# Input, SQLite constraint failure, ANVL error (zero-based offsets for numbers).
INVALID = {
    "bad price": ("8\n8,9,x,1", "CHECK constraint failed: price", "ExpectedInteger(6)"),
    "overflow": ("8\n8,9,4294967296,1", "CHECK constraint failed: price", "OutOfRange(6)"),
    "bad flag": ("8\n8,9,1,2", "CHECK constraint failed: flag", "InvalidEligibility(2)"),
    "duplicate": ("8\n8,9,125,1\n4,9,0,0", "UNIQUE constraint failed: offers.id", "DuplicateId(9)"),
    # An unrequested, ineligible offer must still reserve its ID.
    "duplicate reversed": ("8\n4,9,0,0\n8,9,1,1", "UNIQUE constraint failed: offers.id", "DuplicateId(9)"),
}


def sqlite_answer(source):
    groups, *offers = source.splitlines()
    with closing(sqlite3.connect(":memory:")) as db:
        db.executescript("""
            CREATE TABLE requests (seq INTEGER PRIMARY KEY, grp INTEGER);
            CREATE TABLE offers (
                grp INTEGER, id INTEGER UNIQUE,
                cents INTEGER CONSTRAINT price CHECK (
                    typeof(cents) = 'integer' AND cents BETWEEN 0 AND 4294967295
                ),
                eligible INTEGER CONSTRAINT flag CHECK (eligible IN (0, 1))
            );
        """)
        db.executemany("INSERT INTO requests VALUES (?, ?)", enumerate(groups.split(",")))
        db.executemany("INSERT INTO offers VALUES (?, ?, ?, ?)", (row.split(",") for row in offers))
        rows = db.execute("""
            WITH ranked AS (
                SELECT *, row_number() OVER (PARTITION BY grp ORDER BY cents, id) AS rank
                FROM offers WHERE eligible = 1
            )
            SELECT r.grp || ',' || coalesce(o.id || ',' || o.cents, 'none')
            FROM requests AS r
            LEFT JOIN ranked AS o ON o.grp = r.grp AND o.rank = 1
            ORDER BY r.seq
        """)
        return "".join(row + "\n" for row, in rows)


def check_anvl(binary, name, source, expected="", error=None):
    inputs = ["--input", source] if isinstance(source, Path) else ["--", source]
    run = subprocess.run(
        [binary, "run", HERE / "main.anvl", "--std", "--compare-lowered", "--unwrap", *inputs],
        capture_output=True, timeout=120,
    )
    # --std can print generic copy counts before the comparison result.
    lines = run.stderr.decode().splitlines(keepends=True)
    diagnostics = "".join(dropwhile(lambda line: line.startswith("generic copies: "), lines))
    message = "lowered: matched\n"
    if error:
        message += f"anvl: InputError::{error}\n"
    actual = (run.returncode, run.stdout.decode(), diagnostics)
    wanted = (int(error is not None), expected, message)
    if actual != wanted:
        raise AssertionError(f"{name}: expected {wanted!r}, ANVL returned {actual!r}")
    print(f"ANVL {name}: matched")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--anvl", type=Path)
    args = parser.parse_args()
    if len(VALID) != 5 or len(INVALID) != 5:
        raise AssertionError("expected five valid inputs and five rejection cases")
    for name, (source, expected) in VALID.items():
        text = source.read_text(encoding="utf-8") if isinstance(source, Path) else source
        actual = sqlite_answer(text)
        if actual != expected:
            raise AssertionError(f"{name}: expected {expected!r}, SQLite returned {actual!r}")
        print(f"SQLite {name}: {actual!r}")
        if args.anvl:
            check_anvl(args.anvl.resolve(), name, source, expected)
    for name, (source, reason, error) in INVALID.items():
        try:
            sqlite_answer(source)
        except sqlite3.IntegrityError as exc:
            if str(exc) != reason:
                raise
            print(f"SQLite {name}: {exc}")
        else:
            raise AssertionError(f"SQLite accepted {name}")
        if args.anvl:
            check_anvl(args.anvl.resolve(), name, source, error=error)


if __name__ == "__main__":
    main()
