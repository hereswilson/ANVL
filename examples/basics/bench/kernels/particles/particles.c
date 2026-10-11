// P particles with signed positions and velocities bouncing inside a
// 10,000 x 10,000 box for S steps: records in arrays, signed arithmetic.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct { int64_t x, y, vx, vy; } Particle;

static int64_t next(int64_t seed) {
    return (seed * 1103515245 + 12345) % 2147483648;
}

int main(void) {
    volatile size_t count_input = {{P}};
    volatile uint64_t steps_input = {{S}};
    size_t count = count_input;
    uint64_t steps = steps_input;
    Particle *ps = malloc(count * sizeof *ps);
    if (!ps) return 1;
    int64_t seed = 5;
    for (size_t i = 0; i < count; i++) {
        seed = next(seed); int64_t x = seed % 10000;
        seed = next(seed); int64_t y = seed % 10000;
        seed = next(seed); int64_t vx = seed % 41 - 20;
        seed = next(seed); int64_t vy = seed % 41 - 20;
        ps[i] = (Particle){x, y, vx, vy};
    }
    for (uint64_t s = 0; s < steps; s++) {
        for (size_t i = 0; i < count; i++) {
            Particle *p = &ps[i];
            p->x += p->vx;
            p->y += p->vy;
            if (p->x < 0) { p->x = -p->x; p->vx = -p->vx; }
            if (p->x > 10000) { p->x = 20000 - p->x; p->vx = -p->vx; }
            if (p->y < 0) { p->y = -p->y; p->vy = -p->vy; }
            if (p->y > 10000) { p->y = 20000 - p->y; p->vy = -p->vy; }
        }
    }
    int64_t checksum = 0;
    for (size_t i = 0; i < count; i++) checksum += ps[i].x * 3 + ps[i].y;
    free(ps);
    printf("%lld\n", (long long)checksum);
    return 0;
}
