"""Additional preregistered metadata-reuse gate; preserve prior read gates."""
import json
import sys
from check_read_budget import cells, compare


def check(before, after):
    report = compare(before, after)
    baseline = cells(before)
    for key, rows in cells(after).items():
        if max(int(row["peak_extra_bytes"]) for row in rows) > max(int(row["peak_extra_bytes"]) for row in baseline[key]) * 1.10:
            raise ValueError("peak allocation regression")
        engine, _width, length, reads = key
        if (engine, length, reads) == ("reference", "65536", "32"):
            if any(int(row["requested_bytes"]) >= 20_000_000 for row in rows):
                raise ValueError("metadata-reuse ceiling: expected <20000000 requested bytes")
    return report


if __name__ == "__main__":
    print(json.dumps(check(*sys.argv[1:3]), indent=2))
