import copy
import unittest

import probe


WEIGHTS = {"a": 3, "b": 1}
CANDIDATES = [
    {"id": "C2", "hard_pass": True, "ratings": {"a": 4, "b": 5}},
    {"id": "C0", "hard_pass": False, "ratings": {"a": 5, "b": 5}},
    {"id": "C1", "hard_pass": True, "ratings": {"a": 5, "b": 4}},
]
EXPECTED = {
    "excluded": ["C0"],
    "ranking": [
        {"id": "C1", "total": 19},
        {"id": "C2", "total": 17},
    ],
    "winner": "C1",
    "leave_one_out": {
        "a": {"weights": {"b": 1}, "winner": "C2"},
        "b": {"weights": {"a": 3}, "winner": "C1"},
    },
}


class ProbeTests(unittest.TestCase):
    def test_frozen_scoring_exclusion_and_sensitivity(self):
        self.assertEqual(EXPECTED, probe.analyze(WEIGHTS, CANDIDATES))

    def test_validation_rejects_missing_and_out_of_range_ratings(self):
        missing = copy.deepcopy(CANDIDATES)
        del missing[0]["ratings"]["a"]
        with self.assertRaises(ValueError):
            probe.analyze(WEIGHTS, missing)
        invalid = copy.deepcopy(CANDIDATES)
        invalid[0]["ratings"]["a"] = 6
        with self.assertRaises(ValueError):
            probe.analyze(WEIGHTS, invalid)

    def test_ties_are_stable_by_candidate_id(self):
        tied = [
            {"id": "C9", "hard_pass": True, "ratings": {"a": 1}},
            {"id": "C8", "hard_pass": True, "ratings": {"a": 1}},
        ]
        self.assertEqual(["C8", "C9"], [row["id"] for row in probe.analyze({"a": 1}, tied)["ranking"]])

    def test_every_preregistered_negative_control_is_detected(self):
        for mutation in probe.MUTATIONS:
            with self.subTest(mutation=mutation):
                try:
                    observed = probe.analyze(WEIGHTS, CANDIDATES, mutant=mutation)
                except ValueError:
                    continue
                self.assertNotEqual(EXPECTED, observed)

    def test_rating_faults_target_the_first_included_candidate(self):
        leading_excluded = [
            {"id": "C0", "hard_pass": False, "ratings": {"a": 5, "b": 5}},
            {"id": "C1", "hard_pass": True, "ratings": {"a": 5, "b": 4}},
            {"id": "C2", "hard_pass": True, "ratings": {"a": 4, "b": 5}},
        ]
        expected = probe.analyze(WEIGHTS, leading_excluded)
        for mutation in ("M05-allow-missing-rating", "M06-allow-out-of-range"):
            with self.subTest(mutation=mutation):
                self.assertNotEqual(
                    expected,
                    probe.analyze(WEIGHTS, leading_excluded, mutant=mutation),
                )


if __name__ == "__main__":
    unittest.main()
