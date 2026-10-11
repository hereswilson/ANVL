"""Independent Python versions of the benchmark kernels.

Used only to compute the expected answers stored in bench.json:
    python reference.py            # prints answers for every kernel and size
"""
import json
from pathlib import Path


def lcg(seed):
    return (seed * 1103515245 + 12345) % 2147483648


def fib(N):
    a, b = 0, 1
    for _ in range(N):
        a, b = b, a + b
    return a


def sieve(N):
    composite = bytearray(N)
    count = 0
    for i in range(2, N):
        if not composite[i]:
            count += 1
            composite[i * i::i] = b"\x01" * len(range(i * i, N, i))
    return count


def collatz(N):
    cache = {1: 0}
    def length(n):
        path = []
        while n not in cache:
            path.append(n)
            n = n // 2 if n % 2 == 0 else 3 * n + 1
        steps = cache[n]
        for m in reversed(path):
            steps += 1
            cache[m] = steps
        return steps
    best_start, best_length = 1, 0
    for start in range(1, N):
        l = length(start)
        if l > best_length:
            best_start, best_length = start, l
    return best_start


def matmul(N, NN=None):
    seed, a, b = 9, [], []
    for _ in range(N * N):
        seed = lcg(seed); a.append(seed % 10)
        seed = lcg(seed); b.append(seed % 10)
    # sum over all cells of the product = sum_k (column sums of a)[k] * (row sums of b)[k]
    col_a = [sum(a[r * N + k] for r in range(N)) for k in range(N)]
    row_b = [sum(b[k * N + c] for c in range(N)) for k in range(N)]
    return sum(x * y for x, y in zip(col_a, row_b))


def heapsort(N):
    seed, xs = 42, []
    for _ in range(N):
        seed = lcg(seed); xs.append(seed)
    xs.sort()
    return sum(x * (p % 1000 + 1) for p, x in enumerate(xs))


def particles(P, S):
    def nxt(s):
        return (s * 1103515245 + 12345) % 2147483648
    seed, ps = 5, []
    for _ in range(P):
        seed = nxt(seed); x = seed % 10000
        seed = nxt(seed); y = seed % 10000
        seed = nxt(seed); vx = seed % 41 - 20
        seed = nxt(seed); vy = seed % 41 - 20
        ps.append([x, y, vx, vy])
    for _ in range(S):
        for p in ps:
            p[0] += p[2]; p[1] += p[3]
            if p[0] < 0: p[0] = -p[0]; p[2] = -p[2]
            if p[0] > 10000: p[0] = 20000 - p[0]; p[2] = -p[2]
            if p[1] < 0: p[1] = -p[1]; p[3] = -p[3]
            if p[1] > 10000: p[1] = 20000 - p[1]; p[3] = -p[3]
    return sum(p[0] * 3 + p[1] for p in ps)


KERNELS = {"fib": fib, "sieve": sieve, "collatz": collatz, "matmul": matmul,
           "heapsort": heapsort, "particles": particles}

if __name__ == "__main__":
    config = json.loads((Path(__file__).parent / "bench.json").read_text())
    for kernel in config["kernels"]:
        for size, params in kernel["sizes"].items():
            args = {k: v for k, v in params.items() if k != "NN"}
            print(kernel["name"], size, KERNELS[kernel["name"]](**args))
