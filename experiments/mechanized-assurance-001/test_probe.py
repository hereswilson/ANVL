import importlib.util
import json
import pathlib
import unittest


ROOT = pathlib.Path(__file__).parent
SPEC = importlib.util.spec_from_file_location("mechanized_assurance_probe", ROOT / "probe.py")
assert SPEC is not None and SPEC.loader is not None
PROBE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PROBE)


class BoundedProbeTests(unittest.TestCase):
    def test_every_preregistered_mutant_is_killed(self) -> None:
        result = PROBE.run_probe()
        self.assertEqual(result["states_checked"], 72)
        self.assertEqual(result["violations"], [])

        # The implementation's MUTANTS list cannot define its own coverage.
        expected = json.loads((ROOT / "preregistration.json").read_text(encoding="utf-8"))["negative_controls"]
        self.assertEqual(len(expected), 8)
        self.assertEqual(len(set(expected)), 8)
        self.assertEqual(result["mutants_killed"], expected)
        self.assertEqual(result["mutants_survived"], [])
        # Hand-counted from the 3*2*3*2*2 domain, not from observe()/violations().
        self.assertEqual(result["mutation_kill_counts"], dict(zip(expected, (24, 12, 8, 16, 12, 36, 36, 24))))

    def test_replay_is_deterministic(self) -> None:
        frozen = json.loads((ROOT / "probe-results.json").read_text(encoding="utf-8"))
        expected = json.JSONEncoder(sort_keys=True, separators=(",", ":")).encode(frozen)
        runs = (PROBE.canonical_result(), PROBE.canonical_result())
        self.assertEqual(runs, (expected, expected))


if __name__ == "__main__":
    unittest.main()
