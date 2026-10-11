# In-place heapsort of N pseudo-random values; verifies order and returns a
# position-weighted checksum (weights cycle 1..1000).
def sift_down(xs, start, end):
    root = start
    while True:
        child = root * 2 + 1
        if child > end:
            break
        largest = root
        if xs[largest] < xs[child]:
            largest = child
        if child + 1 <= end and xs[largest] < xs[child + 1]:
            largest = child + 1
        if largest == root:
            break
        xs[root], xs[largest] = xs[largest], xs[root]
        root = largest


def main():
    n = {{N}}
    xs = [0] * n
    seed = 42
    for i in range(n):
        seed = (seed * 1103515245 + 12345) % 2147483648
        xs[i] = seed
    start = (n - 2) // 2
    while True:
        sift_down(xs, start, n - 1)
        if start == 0:
            break
        start -= 1
    end = n - 1
    while end > 0:
        xs[end], xs[0] = xs[0], xs[end]
        end -= 1
        sift_down(xs, 0, end)
    checksum, weight = 0, 1
    for p in range(n):
        if p > 0 and xs[p - 1] > xs[p]:
            return 0
        checksum += xs[p] * weight
        weight = 1 if weight == 1000 else weight + 1
    return checksum


print(main())
