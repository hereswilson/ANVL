# Longest Collatz chain below N: tight integer loops and calls.
def chain_length(start):
    n = start
    steps = 0
    while n != 1:
        n = n // 2 if n % 2 == 0 else 3 * n + 1
        steps += 1
    return steps


limit = {{N}}
best_start, best_length = 1, 0
for start in range(1, limit):
    length = chain_length(start)
    if length > best_length:
        best_length = length
        best_start = start
print(best_start)
