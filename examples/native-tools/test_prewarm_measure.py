import io
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

import prewarm


class PrewarmMeasurements(unittest.TestCase):
    @patch("prewarm.time.perf_counter_ns", side_effect=[10, 30, 37, 40, 70, 79])
    def test_only_ready_latency_excludes_reservation_and_each_input_is_read(self, clock):
        child = Mock(stdout=io.BytesIO((b"\0\0\0\0\x02\0\0\x004\n") * 2), stdin=io.BytesIO())
        path = Mock()
        path.read_bytes.side_effect = [b"", b"abc"]
        ready, total = prewarm.exchange(child, path, b"4\n", 2, True)
        self.assertEqual((ready, total), ([7, 9], [27, 39]))
        self.assertEqual(child.stdin.getvalue(),
                         b"\xff\xff\xff\xff\0\0\0\0\xff\xff\xff\xff\x03\0\0\0abc")

    def test_rejects_invalid_ready_and_partial_or_wrong_replies(self):
        for raw in [b"", b"\1\0\0\0", b"\0" * 4 + b"\2\0\0\0" + b"4",
                    b"\0" * 4 + b"\2\0\0\0" + b"5\n", b"\0" * 4 + b"\3\0\0\0" + b"4\n"]:
            child = Mock(stdout=io.BytesIO(raw), stdin=io.BytesIO())
            path = Mock()
            path.read_bytes.return_value = b"abc"
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                prewarm.exchange(child, path, b"4\n", 1, True)
            self.assertEqual(path.read_bytes.call_count, int(raw.startswith(b"\0" * 4)))

    @patch("sys.stdout", new_callable=io.StringIO)
    @patch("prewarm.launch")
    def test_eight_cases_rotate_exclude_warmup_and_charge_startup_once(self, launch, out):
        order = []

        def run(exe, path, expected, size, warm):
            order.append(warm)
            self.assertEqual(size, 2)
            self.assertTrue(path.is_file())
            if len(order) % 6 in (1, 2):
                return [100_000_000] * size, [100_000_000] * size, 100_000_000
            return [1_000_000, 3_000_000], [3_000_000, 5_000_000], 12_000_000

        launch.side_effect = run
        prewarm.main(["--samples", "2", "--batch-size", "2"])
        self.assertEqual(order, [False, True, False, True, True, False] * 8)
        rows = [line.split() for line in out.getvalue().splitlines() if line.strip().startswith("anvl-")]
        self.assertEqual(len(rows), 16)
        for row in rows:
            self.assertEqual(row[-3:], ["2.000", "4.000", "6.000"])

    @unittest.skipUnless(sys.platform == "linux", "Linux pipe deadlines")
    def test_bad_exit_noise_extra_bytes_and_stalled_pipes_cannot_score(self):
        spawn = subprocess.Popen
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "input"
            path.write_bytes(b"x" * 65536)
            read = "import os,sys; sys.stdin.buffer.read(65540); "
            good = read + r"os.write(1, b'\2\0\0\0' + b'4\n'); "

            def measure(program):
                def start(argv, **kw):
                    self.assertEqual(argv, ["fake", "--batch"])
                    return spawn([sys.executable, "-c", program], **kw)

                with patch("prewarm.subprocess.Popen", side_effect=start):
                    return prewarm.launch("fake", path, b"4\n", 1, False, timeout=0.5)

            reads, totals, wall = measure(good)
            self.assertEqual(reads, totals)
            self.assertGreaterEqual(wall, reads[0])
            for suffix in ["sys.exit(1)", "os.write(2,b'!')", "os.write(1,b'!')"]:
                with self.subTest(suffix=suffix), self.assertRaisesRegex(SystemExit, "extra output"):
                    measure(good + suffix)
            for prefix in ["", read]:
                with self.subTest(prefix=prefix), self.assertRaisesRegex(SystemExit, "deadline exceeded"):
                    measure(prefix + "import time; time.sleep(10)")
