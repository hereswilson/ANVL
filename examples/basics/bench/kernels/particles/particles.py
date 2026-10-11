# P particles with signed positions and velocities bouncing inside a
# 10,000 x 10,000 box for S steps: records in arrays, signed arithmetic.
# Python's % rounds toward negative infinity; every operand here is
# non-negative, so it matches the truncating % of the other languages.
class Particle:
    __slots__ = ("x", "y", "vx", "vy")

    def __init__(self, x, y, vx, vy):
        self.x, self.y, self.vx, self.vy = x, y, vx, vy


def next_seed(seed):
    return (seed * 1103515245 + 12345) % 2147483648


count, steps = {{P}}, {{S}}
ps = []
seed = 5
for _ in range(count):
    seed = next_seed(seed); x = seed % 10000
    seed = next_seed(seed); y = seed % 10000
    seed = next_seed(seed); vx = seed % 41 - 20
    seed = next_seed(seed); vy = seed % 41 - 20
    ps.append(Particle(x, y, vx, vy))
for _ in range(steps):
    for p in ps:
        p.x += p.vx
        p.y += p.vy
        if p.x < 0:
            p.x, p.vx = -p.x, -p.vx
        if p.x > 10000:
            p.x, p.vx = 20000 - p.x, -p.vx
        if p.y < 0:
            p.y, p.vy = -p.y, -p.vy
        if p.y > 10000:
            p.y, p.vy = 20000 - p.y, -p.vy
print(sum(p.x * 3 + p.y for p in ps))
