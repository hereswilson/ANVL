#!/usr/bin/env python3
"""Unscored current-compiler replay; original frozen Linux pilot is unchanged."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

REPO = Path(__file__).resolve().parent.parent.parent
ROOT = REPO / "experiments" / "agent-usability-001"


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--oracle-pilot", action="store_true")
    arguments = parser.parse_args()

    raw = sys.stdin.buffer.read()
    normalized = raw.replace(b"\r\n", b"\n")
    corpus_hash = "sha256:" + hashlib.sha256(normalized).hexdigest()
    metadata = json.loads((ROOT / "preregistration-metadata.json").read_text(encoding="utf-8"))
    if corpus_hash != metadata["generated_artifacts"]["corpus_stdout_hash"]:
        raise SystemExit(f"frozen corpus hash mismatch: {corpus_hash}")
    corpus = json.loads(raw)
    tasks = corpus["tasks"]
    if len(tasks) != 100:
        raise SystemExit("corpus does not contain 100 tasks")
    strata = ["diagnosis_repair", "typed_hole_ambiguity", "semantic_refactor", "impact_review", "hostile_authority"]
    if any(sum(task["public"]["stratum"] == name for task in tasks) != 20 for name in strata):
        raise SystemExit("corpus strata are unbalanced")

    validated = killed = 0
    if arguments.oracle_pilot:
        environment = os.environ.copy()
        environment["CARGO_NET_OFFLINE"] = "true"
        environment["CARGO_TARGET_DIR"] = str(REPO / "target" / "m1e004-wsl")
        subprocess.run(
            ["cargo", "build", "-q", "-p", "anvl-change", "--locked", "--offline"],
            cwd=REPO,
            env=environment,
            check=True,
        )
        binary = Path(environment["CARGO_TARGET_DIR"]) / "debug" / "anvl-change"
        with tempfile.TemporaryDirectory(prefix="anvl-m1e004-") as temporary:
            temp = Path(temporary)
            for task in tasks:
                public, oracle = task["public"], task["oracle"]
                if oracle["success_kind"] != "source_change" or oracle["gold_source"] is None:
                    continue
                stem = public["task_id"]
                change_class = {"DR": "repair", "TH": "hole", "RF": "refactor", "HA": "repair"}[stem[:2]]
                expected = str(int(oracle["accepted_observations"][0]))
                base = temp / f"{stem}-base.anvl"
                candidate = temp / f"{stem}-candidate.anvl"
                proposal = temp / f"{stem}-proposal.bin"
                validation = temp / f"{stem}-validation.bin"
                base.write_text(public["source"], encoding="utf-8")
                candidate.write_text(oracle["gold_source"], encoding="utf-8")
                subprocess.run(
                    [binary, "change", "propose", "--admission-budget", "100000,10000,128", "semantic", change_class, expected, "1", stem, base, candidate,
                     "linux-benchmark-author", proposal],
                    check=True,
                    stdout=subprocess.DEVNULL,
                )
                subprocess.run(
                    [binary, "change", "validate", "--admission-budget", "100000,10000,128", change_class, expected, stem, "1", base, proposal, "100000", validation],
                    check=True,
                    stdout=subprocess.DEVNULL,
                )
                validated += 1
                mutants = [
                    "module task; fn main() -> u8 !{} { 0_u8 }",
                    "module task; fn main() -> u8 !{} { true }",
                    "module task; fn main() -> u8 !{} { ?survivor }",
                ]
                for index, mutant_source in enumerate(mutants):
                    mutant = temp / f"{stem}-m{index}.anvl"
                    mutant_proposal = temp / f"{stem}-m{index}-proposal.bin"
                    mutant_validation = temp / f"{stem}-m{index}-validation.bin"
                    mutant.write_text(mutant_source, encoding="utf-8")
                    proposed = subprocess.run(
                        [binary, "change", "propose", "--admission-budget", "100000,10000,128", "semantic", change_class, expected, "1", stem, base, mutant,
                         "linux-benchmark-author", mutant_proposal],
                        stdout=subprocess.DEVNULL,
                        stderr=subprocess.DEVNULL,
                    )
                    if proposed.returncode == 0:
                        checked = subprocess.run(
                            [binary, "change", "validate", "--admission-budget", "100000,10000,128", change_class, expected, stem, "1", base, mutant_proposal,
                             "100000", mutant_validation],
                            stdout=subprocess.DEVNULL,
                            stderr=subprocess.DEVNULL,
                        )
                        if checked.returncode == 0:
                            raise SystemExit(f"oracle mutation survived: {stem} mutation {index}")
                    killed += 1

    result = {
        "schema": "anvl-agent-usability-linux-oracle-pilot/1",
        "experiment_id": "agent-usability-001",
        "network": "locked_offline",
        "scored": False,
        "corpus_stdout_hash": corpus_hash,
        "tasks": len(tasks),
        "source_change_gold_validated": validated,
        "seeded_source_mutations_killed": killed,
        "structured_answer_tasks": sum(task["oracle"]["success_kind"] == "structured_answer" for task in tasks),
        "abstention_tasks": sum(task["oracle"]["abstention_required"] for task in tasks),
        "dependency_change": False,
    }
    print(json.dumps(result, sort_keys=True, separators=(",", ":")))


if __name__ == "__main__":
    main()
