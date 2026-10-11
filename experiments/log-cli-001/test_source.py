"""Source-path acceptance baseline; intentionally red until loop delivery works."""
from pathlib import Path
import subprocess
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
COMPILER = Path(sys.argv[1]).resolve()


class SourceAcceptance(unittest.TestCase):
    def run_source(self, relative):
        result = subprocess.run(
            [str(COMPILER), "run", str(ROOT / relative),
             "--admission-budget", "100000,10000,128"],
            capture_output=True, text=True, timeout=30,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout.strip()

    def test_existing_smoke(self):
        self.assertEqual(self.run_source("examples/quickstart.anvl"), "42")

    def test_count_with_source_while(self):
        self.assertEqual(
            self.run_source("experiments/log-cli-001/loop-probe.anvl"), "3"
        )


if __name__ == "__main__":
    unittest.main(argv=[sys.argv[0]], verbosity=2)
