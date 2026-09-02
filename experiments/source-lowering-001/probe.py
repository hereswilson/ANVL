import argparse
import json
from pathlib import Path


MUTATIONS = (
    "M01-include-hard-fail",
    "M02-reverse-ranking",
    "M03-drop-weight",
    "M04-add-instead-of-multiply",
    "M05-allow-missing-rating",
    "M06-allow-out-of-range",
    "M07-unstable-tie",
    "M08-no-sensitivity-removal",
    "M09-include-zeroed-axis",
    "M10-hide-winner-change",
)


def _rank(weights, candidates, mutant=None):
    rows = []
    excluded = []
    included_index = 0
    for candidate in candidates:
        if not candidate["hard_pass"] and mutant != "M01-include-hard-fail":
            excluded.append(candidate["id"])
            continue
        total = 0
        for criterion_index, (criterion, weight) in enumerate(weights.items()):
            ratings = candidate["ratings"]
            if criterion not in ratings:
                raise ValueError(f"{candidate['id']} is missing {criterion}")
            rating = ratings[criterion]
            if not isinstance(rating, int) or not 0 <= rating <= 5:
                raise ValueError(f"{candidate['id']} has invalid {criterion}")
            if mutant == "M03-drop-weight" and criterion_index == 0:
                continue
            if mutant == "M04-add-instead-of-multiply":
                total += rating + weight
            elif mutant == "M05-allow-missing-rating" and included_index == 0 and criterion_index == 0:
                total += 0
            elif mutant == "M06-allow-out-of-range" and included_index == 0 and criterion_index == 0:
                total += (rating + 6) * weight
            else:
                total += rating * weight
        rows.append({"id": candidate["id"], "total": total})
        included_index += 1
    if mutant == "M07-unstable-tie" and len(rows) >= 2:
        rows[0]["total"] = rows[1]["total"]
        rows.sort(key=lambda row: -row["total"])
    else:
        rows.sort(key=lambda row: (-row["total"], row["id"]))
    if mutant == "M02-reverse-ranking":
        rows.reverse()
    return excluded, rows


def analyze(weights, candidates, mutant=None):
    if mutant is not None and mutant not in MUTATIONS:
        raise ValueError(f"unknown mutant: {mutant}")
    if not weights:
        raise ValueError("at least one weight is required")
    if any(not isinstance(weight, int) or weight <= 0 for weight in weights.values()):
        raise ValueError("weights must be positive integers")
    excluded, ranking = _rank(weights, candidates, mutant)
    if not ranking:
        raise ValueError("no hard-pass candidate")
    winner = ranking[0]["id"]
    sensitivity = {}
    for removed in weights:
        reduced = {key: value for key, value in weights.items() if key != removed}
        if mutant == "M08-no-sensitivity-removal":
            reduced = dict(weights)
        _, reduced_ranking = _rank(reduced, candidates)
        sensitivity_winner = reduced_ranking[0]["id"]
        reported_weights = dict(reduced)
        if mutant == "M09-include-zeroed-axis":
            reported_weights[removed] = 0
        if mutant == "M10-hide-winner-change" and sensitivity_winner != winner:
            sensitivity_winner = winner
        sensitivity[removed] = {"weights": reported_weights, "winner": sensitivity_winner}
    return {
        "excluded": sorted(excluded),
        "ranking": ranking,
        "winner": winner,
        "leave_one_out": sensitivity,
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--mutant", choices=MUTATIONS)
    arguments = parser.parse_args()
    root = Path(__file__).resolve().parent
    assessment = json.loads((root / "assessment.json").read_text(encoding="utf-8"))
    candidates = [
        {
            "id": candidate["id"],
            "hard_pass": all(candidate["hard"].values()),
            "ratings": candidate["ratings"],
        }
        for candidate in assessment["candidates"]
    ]
    result = analyze(assessment["weights"], candidates, arguments.mutant)
    print(json.dumps(result, sort_keys=True, separators=(",", ":")))


if __name__ == "__main__":
    main()
