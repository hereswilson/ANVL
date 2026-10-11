// Naive N x N integer matrix product over flat arrays; returns the sum of the
// product's entries.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static uint64_t lcg(uint64_t seed) {
    return (seed * 1103515245u + 12345u) % 2147483648u;
}

int main(void) {
    volatile size_t input = {{N}};
    size_t n = input;
    uint64_t *a = malloc(n * n * sizeof *a);
    uint64_t *b = malloc(n * n * sizeof *b);
    if (!a || !b) return 1;
    uint64_t seed = 9;
    for (size_t i = 0; i < n * n; i++) {
        seed = lcg(seed);
        a[i] = seed % 10;
        seed = lcg(seed);
        b[i] = seed % 10;
    }
    uint64_t total = 0;
    for (size_t row = 0; row < n; row++) {
        for (size_t col = 0; col < n; col++) {
            uint64_t cell = 0;
            for (size_t k = 0; k < n; k++) cell += a[row * n + k] * b[k * n + col];
            total += cell;
        }
    }
    free(a);
    free(b);
    printf("%llu\n", (unsigned long long)total);
    return 0;
}
