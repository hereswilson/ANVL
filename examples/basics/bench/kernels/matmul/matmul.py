# Naive N x N integer matrix product over flat arrays; returns the sum of the
# product's entries.
def lcg(seed):
    return (seed * 1103515245 + 12345) % 2147483648


n = {{N}}
a = [0] * (n * n)
b = [0] * (n * n)
seed = 9
for i in range(n * n):
    seed = lcg(seed)
    a[i] = seed % 10
    seed = lcg(seed)
    b[i] = seed % 10
total = 0
for row in range(n):
    for col in range(n):
        cell = 0
        for k in range(n):
            cell += a[row * n + k] * b[k * n + col]
        total += cell
print(total)
