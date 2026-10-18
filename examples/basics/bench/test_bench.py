import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

import bench


class ScalingCheckTests(unittest.TestCase):
    def test_ratio_boundary_and_failed_build(self):
        with tempfile.TemporaryDirectory() as folder:
            options = SimpleNamespace(work=Path(folder), repeat=3, timeout=1)
            for large, accepted in [(10.5, True), (10.51, False)]:
                def measure(command, timeout):
                    seconds = 1.0 if command[-1].endswith("functions-1000.anvl") else large
                    return 0, "checked: main\n", "", seconds, 1024
                with patch.object(bench, "measure", side_effect=measure), \
                     patch.object(bench, "generate", return_value="module main; fn main() {}"), \
                     patch.object(bench, "save") as save:
                    if accepted:
                        bench.command_scaling(options, Path("anvl"))
                    else:
                        with self.assertRaises(SystemExit) as error:
                            bench.command_scaling(options, Path("anvl"))
                        self.assertEqual(error.exception.code, 1)
                    self.assertEqual(save.call_args.args[1]["ok"], accepted)
                    self.assertEqual(save.call_args.args[1]["ratio"], large)
            with patch.object(bench, "measure", return_value=(1, "", "compile failed", 1.0, None)), \
                 patch.object(bench, "generate", return_value="module main; fn main() {}"):
                with self.assertRaisesRegex(SystemExit, "compile failed"):
                    bench.command_scaling(options, Path("anvl"))
