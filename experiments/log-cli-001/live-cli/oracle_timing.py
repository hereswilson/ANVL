"""Bounded same-result batch baseline, not equivalent containment or memory usage."""
import hashlib
import json
from pathlib import Path
import statistics
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import oracle


def work(data):
    return oracle.render(oracle.analyze(data))


def main():
    if sys.argv[1:] == ['--child']:
        sys.stdout.buffer.write(work(sys.stdin.buffer.read()))
        return
    if len(sys.argv) != 2:
        raise SystemExit('usage: oracle_timing.py <new-evidence-directory>')
    output = Path(sys.argv[1]).resolve()
    output.mkdir(parents=True, exist_ok=False)
    inputs = {}
    for source in [Path(__file__).resolve(), Path(oracle.__file__), HERE / 'post-cache-plan.json',
                   HERE.parent / 'test_oracle.py']:
        raw = source.read_bytes()
        (output / source.name).write_bytes(raw)
        inputs[str(source)] = hashlib.sha256(raw).hexdigest()
    result = {'python': sys.version, 'platform': sys.platform, 'inputs': inputs, 'rows': [],
              'scope': 'Batch analyze+render only; no ANVL compiler, admission, logical charges, containment or streaming-memory guarantee.'}
    # Existing literal-backed oracle tests supply broader contract checks.
    # These two witnesses guard this measurement route independently of timing.
    assert work(b'{"service":"z","level":"warn","duration_ms":7}\n'
                b'{"service":"a","level":"info","duration_ms":2}\n') == (
        b'{"groups":[{"service":"a","count":1,"duration_sum_ms":2,"duration_max_ms":2},'
        b'{"service":"z","count":1,"duration_sum_ms":7,"duration_max_ms":7}]}\n')
    try:
        work(b'{"service":"api","service":"api","level":"info","duration_ms":1}\n')
    except oracle.LogError as error:
        assert (error.category, error.line) == ('json', 1)
    else:
        raise AssertionError('duplicate-key control escaped')
    for count in [2, 128]:
        data = b'{"service":"api","level":"info","duration_ms":1}\n' * count
        expected = ('{"groups":[{"service":"api","count":' + str(count)
                    + ',"duration_sum_ms":' + str(count) + ',"duration_max_ms":1}]}\n').encode()
        assert work(data) == expected
        warm = []
        for _ in range(5):
            started = time.perf_counter_ns()
            for _ in range(64):
                actual = work(data)
            warm.append((time.perf_counter_ns() - started) / 64)
            assert actual == expected
        cold = []
        for _ in range(3):
            started = time.perf_counter_ns()
            run = subprocess.run([sys.executable, '-B', str(Path(__file__).resolve()), '--child'],
                                 input=data, capture_output=True, timeout=10)
            cold.append(time.perf_counter_ns() - started)
            assert (run.returncode, run.stdout, run.stderr) == (0, expected, b'')
        row = {'records': count, 'input_bytes': len(data), 'input_sha256': hashlib.sha256(data).hexdigest(),
               'warm_ns_per_call_blocks': warm, 'cold_process_ns': cold,
               'warm_median_ms': statistics.median(warm) / 1e6,
               'cold_median_ms': statistics.median(cold) / 1e6,
               'output_sha256': hashlib.sha256(expected).hexdigest()}
        result['rows'].append(row)
        (output / 'results.json').write_text(json.dumps(result, indent=2) + '\n')
        print(json.dumps(row), flush=True)
    for path, digest in inputs.items():
        assert hashlib.sha256(Path(path).read_bytes()).hexdigest() == digest


if __name__ == '__main__':
    main()
