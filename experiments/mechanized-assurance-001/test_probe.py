import importlib.util
import pathlib
import unittest


ROOT = pathlib.Path(__file__).parent
SPEC = importlib.util.spec_from_file_location("mechanized_assurance_probe", ROOT / "probe.py")
assert SPEC is not None and SPEC.loader is not None
PROBE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PROBE)


class BoundedProbeTests(unittest.TestCase):
    def test_baseline_exhausts_the_frozen_domain(self) -> None:
        result = PROBE.run_probe()
        self.assertEqual(result["states_checked"], 72)
        self.assertEqual(result["violations"], [])

    def test_every_preregistered_mutant_is_killed(self) -> None:
        result = PROBE.run_probe()
        self.assertEqual(set(result["mutants_killed"]), set(PROBE.MUTANTS))
        self.assertEqual(result["mutants_survived"], [])

    def test_replay_is_deterministic(self) -> None:
        self.assertEqual(PROBE.canonical_result(), PROBE.canonical_result())


if __name__ == "__main__":
    unittest.main()
