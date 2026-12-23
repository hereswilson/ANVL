"""Dependency-free bounded checks for a proposed M1F mechanization boundary.

This is deliberately a finite model and mutation probe, not a proof or a fourth
independent semantic oracle.
"""

from __future__ import annotations

import itertools
import json
from typing import Any


JSON = dict[str, Any]
MUTANTS = (
    "M01_panic_runs_ensures",
    "M02_panic_skips_inout_commit",
    "M03_panic_cleanup_forward",
    "M04_panic_cleanup_duplicate",
    "M05_resource_abort_skips_inout_commit",
    "M06_host_mismatch_advances_cursor",
    "M07_capacity_overflow_allocates",
    "M08_return_skips_ensures",
)


def cases() -> list[JSON]:
    live_sets = ((), ("a",), ("a", "b"))
    rows = []
    for outcome, wrote_inout, live, host_match, capacity_overflow in itertools.product(
        ("return", "panic", "resource_abort"),
        (False, True),
        live_sets,
        (False, True),
        (False, True),
    ):
        rows.append(
            {
                "outcome": outcome,
                "wrote_inout": wrote_inout,
                "live": live,
                "host_match": host_match,
                "capacity_overflow": capacity_overflow,
            }
        )
    return rows


def observe(case: JSON, mutant: str | None = None) -> JSON:
    outcome = case["outcome"]
    ensures_ran = outcome == "return"
    if mutant == "M01_panic_runs_ensures" and outcome == "panic":
        ensures_ran = True
    if mutant == "M08_return_skips_ensures" and outcome == "return":
        ensures_ran = False

    inout_output = 1 if case["wrote_inout"] else 0
    if mutant == "M02_panic_skips_inout_commit" and outcome == "panic":
        inout_output = 0
    if mutant == "M05_resource_abort_skips_inout_commit" and outcome == "resource_abort":
        inout_output = 0

    cleanup: tuple[str, ...] | None = None
    if outcome == "panic":
        cleanup = tuple(reversed(case["live"]))
        if mutant == "M03_panic_cleanup_forward":
            cleanup = tuple(case["live"])
        if mutant == "M04_panic_cleanup_duplicate":
            cleanup = cleanup + cleanup

    host_cursor = 1 if case["host_match"] else 0
    if mutant == "M06_host_mismatch_advances_cursor" and not case["host_match"]:
        host_cursor = 1

    allocation_requests = 0 if case["capacity_overflow"] else 1
    if mutant == "M07_capacity_overflow_allocates" and case["capacity_overflow"]:
        allocation_requests = 1

    return {
        "outcome": outcome,
        "ensures_ran": ensures_ran,
        "inout_output": inout_output,
        "cleanup": cleanup,
        "cleanup_claim": "reverse_exactly_once" if outcome == "panic" else "not_claimed",
        "host_cursor": host_cursor,
        "allocation_requests": allocation_requests,
    }


def violations(case: JSON, observation: JSON) -> list[str]:
    failures = []
    if (observation["outcome"] != case["outcome"]
            or observation["outcome"] not in {"return", "panic", "resource_abort"}):
        failures.append("terminal_partition")
    if observation["ensures_ran"] != (case["outcome"] == "return"):
        failures.append("ensures_only_after_normal_result")
    if observation["inout_output"] != (1 if case["wrote_inout"] else 0):
        failures.append("complete_outcomes_commit_active_inout")
    if case["outcome"] == "panic":
        expected = tuple(reversed(case["live"]))
        if observation["cleanup"] != expected or len(set(observation["cleanup"])) != len(observation["cleanup"]):
            failures.append("panic_cleanup_reverse_exactly_once")
    elif observation["cleanup"] is not None or observation["cleanup_claim"] != "not_claimed":
        failures.append("unexpected_nonpanic_cleanup")
    if observation["host_cursor"] != (1 if case["host_match"] else 0):
        failures.append("host_mismatch_does_not_shift_cursor")
    if observation["allocation_requests"] != (0 if case["capacity_overflow"] else 1):
        failures.append("capacity_preflight_precedes_allocator")
    return failures


def run_probe() -> JSON:
    domain = cases()
    baseline_violations = []
    for index, case in enumerate(domain):
        for failure in violations(case, observe(case)):
            baseline_violations.append({"state": index, "invariant": failure})

    kill_counts: dict[str, int] = {}
    for mutant in MUTANTS:
        kill_counts[mutant] = sum(
            bool(violations(case, observe(case, mutant))) for case in domain
        )

    killed = [mutant for mutant in MUTANTS if kill_counts[mutant] > 0]
    survived = [mutant for mutant in MUTANTS if kill_counts[mutant] == 0]
    return {
        "schema": "anvl-mechanized-assurance-probe-results/1",
        "domain": {
            "outcomes": 3,
            "inout_write_states": 2,
            "affine_live_sets": 3,
            "host_match_states": 2,
            "capacity_states": 2,
        },
        "states_checked": len(domain),
        "violations": baseline_violations,
        "mutants_killed": killed,
        "mutants_survived": survived,
        "mutation_kill_counts": kill_counts,
        "claim": "Finite feasibility and mutation-sensitivity evidence only; not proof, semantic completeness, implementation correspondence, or independent review.",
    }


def canonical_result() -> str:
    return json.dumps(run_probe(), ensure_ascii=True, separators=(",", ":"), sort_keys=True)


if __name__ == "__main__":
    print(canonical_result())
