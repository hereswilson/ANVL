"""Executable requirements, not qualification of an ANVL host implementation."""
import subprocess
import sys
import unittest

from contract_model import ContractViolation, parse_args, read_fixture, write_fixture
import contract_model
from oracle import LogError, analyze, render


class ContractAcceptance(unittest.TestCase):
    def test_invocation_defaults_and_literal_paths(self):
        for path in ("-", "--odd-path", "space name", "é.jsonl"):
            self.assertEqual(parse_args(["--", path]), (path, "json", {}))
        self.assertEqual(parse_args(["--service", "--", "--", "-"]),
                         ("-", "json", {"service": "--"}))
        self.assertEqual(parse_args(["--max-depth", "000001", "--", "-"])[2],
                         {"max_depth": 1})

    def test_error_exit_and_rendering_contract(self):
        for code, categories in [(2, ("encoding", "framing", "json", "unicode", "record")),
                                 (3, ("invocation",)), (4, ("io",)),
                                 (5, ("line_limit", "depth_limit", "service_limit", "group_limit", "overflow"))]:
            for category in categories:
                line = 0 if category in ("invocation", "io") else 7
                self.assertEqual(contract_model.error_result(LogError(category, line)),
                                 (code, f"anvl-log: {category} line={line}\n".encode()))
        with self.assertRaises(ContractViolation):
            contract_model.error_result(LogError("untrusted\ntext", 1))

    def test_fixture_limits_and_invalid_flush_fail_closed(self):
        with self.assertRaises(ContractViolation):
            read_fixture(lambda _: b"x")
        for result in (True, 1, "Done"):
            with self.assertRaises(ContractViolation):
                write_fixture(b"", lambda *_: self.fail("empty write"), lambda _: result)

    def test_all_options_and_lowered_boundaries(self):
        path, style, options = parse_args([
            "--format", "table", "--service", "api", "--min-level", "warn",
            "--max-line-bytes", "65536", "--max-depth", "1",
            "--max-groups", "4096", "--max-service-bytes", "256", "--", "-"])
        self.assertEqual((path, style), ("-", "table"))
        self.assertEqual(options, dict(service="api", min_level="warn", max_line=65536,
                                      max_depth=1, max_groups=4096, max_service=256))

    def test_invalid_invocations_before_input_selection(self):
        cases = [[], ["-"], ["--"], ["--", "a", "b"], ["--", ""],
                 ["--unknown", "x", "--", "-"], ["--format"],
                 ["--format", "xml", "--", "-"], ["--service", "", "--", "-"],
                 ["--min-level", "INFO", "--", "-"], ["--", "\udcff"],
                 ["--service", "\ud800", "--", "-"], ["--", "nul\0path"],
                 ["--format", "json", "--format", "table", "--", "-"]]
        for option, ceiling in [("--max-line-bytes", 65536), ("--max-depth", 32),
                                ("--max-groups", 4096), ("--max-service-bytes", 256)]:
            for value in ("0", "-1", "+1", "1.0", " 1", "١", str(ceiling + 1), "9" * 5000):
                cases.append([option, value, "--", "-"])
        for args in cases:
            with self.subTest(args=args[:3]), self.assertRaises(LogError) as error:
                parse_args(args)
            self.assertEqual((error.exception.category, error.exception.line), ("invocation", 0))

    def test_short_reads_and_every_utf8_split_preserve_summary(self):
        data = '{"service":"é😀","level":"info","duration_ms":7}\n'.encode()
        expected = b'{"groups":[{"service":"\xc3\xa9\xf0\x9f\x98\x80","count":1,"duration_sum_ms":7,"duration_max_ms":7}]}\n'
        for split in range(1, len(data)):
            stream = iter([data[:split], data[split:], None])
            self.assertEqual(render(analyze(read_fixture(lambda _: next(stream)))), expected)

    def test_read_failure_does_not_reach_report_construction(self):
        for kind in ("Interrupted", "Unavailable", "Failed"):
            chunks = iter([b"valid prefix", OSError(kind)])
            reports = []
            with self.assertRaises(OSError):
                reports.append(render(analyze(read_fixture(lambda _: next(chunks)))))
            self.assertEqual(reports, [])

    def test_impossible_read_stops_without_next_effect(self):
        for bad in (b"", b"x" * 4097, 0, False):
            calls = []
            def read(maximum):
                calls.append(maximum)
                return bad
            with self.assertRaises(ContractViolation):
                read_fixture(read)
            self.assertEqual(calls, [4096])

    def test_partial_write_retries_only_suffix_then_flushes(self):
        calls, committed = [], bytearray()
        counts = iter([2, 3])
        def write(channel, data):
            calls.append((channel, data))
            count = next(counts)
            committed.extend(data[:count])
            return count
        write_fixture(b"abcde", write, lambda channel: calls.append((channel, "flush")))
        self.assertEqual(bytes(committed), b"abcde")
        self.assertEqual(calls, [(1, b"abcde"), (1, b"cde"), (1, "flush")])

    def test_write_failure_preserves_prefix_and_does_not_flush_or_retry(self):
        calls = []
        def write(channel, data):
            calls.append(data)
            return 2 if len(calls) == 1 else OSError("Failed")
        with self.assertRaises(OSError):
            write_fixture(b"abcde", write, lambda _: self.fail("flushed failed report"))
        self.assertEqual(calls, [b"abcde", b"cde"])

    def test_impossible_write_counts_fail_closed(self):
        for count in (0, -1, 6, True, None):
            calls = []
            def write(channel, data):
                calls.append(data)
                return count
            with self.assertRaises(ContractViolation):
                write_fixture(b"abcde", write, lambda _: self.fail("flush after violation"))
            self.assertEqual(calls, [b"abcde"])

    def test_chunks_are_bounded_and_flush_failure_is_not_success(self):
        sizes = []
        def write(channel, data):
            sizes.append(len(data))
            return len(data)
        with self.assertRaises(OSError):
            write_fixture(b"x" * 4097, write, lambda _: OSError("Failed"))
        self.assertEqual(sizes, [4096, 1])

    def test_missing_authority_prevents_callbacks(self):
        def forbidden(*args):
            self.fail("effect before admission")
        for admission in ({"grant": False}, {"io_effect": False}, {"binding_valid": False}):
            with self.assertRaises(ContractViolation):
                read_fixture(forbidden, **admission)
            with self.assertRaises(ContractViolation):
                write_fixture(b"x", forbidden, forbidden, **admission)

    def test_fixture_runner_can_kill_and_reap_blocked_pipe_child(self):
        # This qualifies only this fixture runner, not ANVL containment or memory limits.
        for code in ("import sys; sys.stdin.buffer.read(1)",
                     "import os;\nwhile True: os.write(1, b'x' * 4096)"):
            process = subprocess.Popen([sys.executable, "-B", "-c", code],
                                       stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                       stderr=subprocess.PIPE,
                                       creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
            try:
                with self.assertRaises(subprocess.TimeoutExpired):
                    process.wait(timeout=0.3)
                process.kill()
                self.assertIsNotNone(process.wait(timeout=5))
                self.assertNotEqual(process.returncode, 0)
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait(timeout=5)
                for pipe in (process.stdin, process.stdout, process.stderr):
                    pipe.close()


if __name__ == "__main__":
    unittest.main(verbosity=2)
