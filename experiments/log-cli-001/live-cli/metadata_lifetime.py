"""Reuse the existing contained worker/actual-CLI checks for one frozen variant."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import sys
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--evidence", type=Path, required=True)
    parser.add_argument("--counts", type=int, nargs="+", choices=[2, 128], default=[2, 128])
    parser.add_argument("--plan", type=Path, default=HERE / "metadata-lifetime-plan.json")
    args = parser.parse_args()
    evidence = args.evidence.resolve()
    worker = REPO / "target/release/examples" / ("anvl-log-worker.exe" if sys.platform == "win32" else "anvl-log-worker")
    sys.path.insert(0, str(HERE))
    sys.argv = [str(HERE / "worker_tests.py"), "--worker", str(worker), "--evidence", str(evidence),
                "--case", "launcher-completion-contract"]
    def checked_exit(code):
        if code:
            raise SystemExit(code)
    with patch.object(sys, "exit", checked_exit):
        harness = runpy.run_path(str(HERE / "worker_tests.py"))
    receipt = json.loads((evidence / "results.json").read_bytes())
    receipt["batch_inputs"] = {}
    for source in [HERE / "metadata_lifetime.py", args.plan.resolve()]:
        name = source.name
        (evidence / name).write_bytes(source.read_bytes())
        receipt["batch_inputs"][name] = digest(source)
    receipt["delivery_pairs"] = []
    for count in args.counts:
        row = harness["fixed_capacity_delivery"](count)
        receipt["delivery_pairs"].append(row)
        (evidence / "results.json").write_text(json.dumps(receipt, indent=2) + "\n")
        print(count, "CLI ms", row["cli_elapsed_ns"] / 1e6, flush=True)
    for path, binding in receipt["inputs"].items():
        assert digest(Path(path)) == binding["sha256"], ("changed input", path)
    for source in [HERE / "metadata_lifetime.py", args.plan.resolve()]:
        assert digest(source) == receipt["batch_inputs"][source.name]


if __name__ == "__main__":
    main()
