#!/usr/bin/env python3
import argparse
import json


def decimal_text(numerator: int) -> str:
    sign = "-" if numerator < 0 else ""
    return f"{sign}{abs(numerator) // 100}.{abs(numerator) % 100:02d}"


def analyze(minus: int, zero: int, plus: int) -> dict:
    if min(minus, zero, plus) < 0:
        raise ValueError("Task-difference category counts must be nonnegative.")
    if minus + zero + plus != 100:
        raise ValueError("Task-difference category counts must sum to exactly 100.")

    distribution = {0: 1}
    for _ in range(100):
        following: dict[int, int] = {}
        for total, ways in distribution.items():
            for delta, weight in ((-1, minus), (0, zero), (1, plus)):
                if weight:
                    following[total + delta] = following.get(total + delta, 0) + ways * weight
        distribution = following

    total_ways = 100**100
    cumulative = 0
    lower = upper = None
    for total in sorted(distribution):
        cumulative += distribution[total]
        if lower is None and cumulative * 40 >= total_ways:
            lower = total
        if upper is None and cumulative * 40 >= total_ways * 39:
            upper = total

    estimate = plus - minus
    return {
        "schema": "anvl-exact-discrete-task-bootstrap/1",
        "experiment_id": "agent-usability-001",
        "empirical_counts": {"minus_one": minus, "zero": zero, "plus_one": plus},
        "point_estimate": {"numerator": estimate, "denominator": 100, "decimal": decimal_text(estimate)},
        "interval95": {
            "lower_numerator": lower,
            "upper_numerator": upper,
            "denominator": 100,
            "lower_decimal": decimal_text(lower),
            "upper_decimal": decimal_text(upper),
            "quantile_rule": "first cumulative mass at or above 1/40 and 39/40",
        },
        "method": {
            "id": "exact_discrete_task_bootstrap",
            "draws_with_replacement": 100,
            "seed": "not_applicable_exact_enumeration",
            "monte_carlo_replicates": 0,
            "reachable_sums": len(distribution),
            "arithmetic": "standard-library arbitrary-precision integers",
        },
        "claim_boundary": "Fixed 100-task corpus robustness interval only; no task-, human-, model-, language-, product-, market-, or industry-population inference.",
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--minus", type=int, required=True)
    parser.add_argument("--zero", type=int, required=True)
    parser.add_argument("--plus", type=int, required=True)
    args = parser.parse_args()
    print(json.dumps(analyze(args.minus, args.zero, args.plus), ensure_ascii=False, separators=(",", ":")))


if __name__ == "__main__":
    main()
