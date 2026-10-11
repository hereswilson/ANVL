// In-place heapsort of N pseudo-random values; verifies order and returns a
// position-weighted checksum (weights cycle 1..1000).
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static void sift_down(uint64_t *xs, size_t start, size_t end) {
    size_t root = start;
    for (;;) {
        size_t child = root * 2 + 1;
        if (child > end) break;
        size_t largest = root;
        if (xs[largest] < xs[child]) largest = child;
        if (child + 1 <= end && xs[largest] < xs[child + 1]) largest = child + 1;
        if (largest == root) break;
        uint64_t t = xs[root];
        xs[root] = xs[largest];
        xs[largest] = t;
        root = largest;
    }
}

int main(void) {
    volatile size_t input = {{N}};
    size_t n = input;
    uint64_t *xs = malloc(n * sizeof *xs);
    if (!xs) return 1;
    uint64_t seed = 42;
    for (size_t i = 0; i < n; i++) {
        seed = (seed * 1103515245u + 12345u) % 2147483648u;
        xs[i] = seed;
    }
    for (size_t start = (n - 2) / 2;; start--) {
        sift_down(xs, start, n - 1);
        if (start == 0) break;
    }
    for (size_t end = n - 1; end > 0;) {
        uint64_t t = xs[end];
        xs[end] = xs[0];
        xs[0] = t;
        end--;
        sift_down(xs, 0, end);
    }
    uint64_t checksum = 0, weight = 1;
    for (size_t p = 0; p < n; p++) {
        if (p > 0 && xs[p - 1] > xs[p]) {
            printf("0\n");
            return 0;
        }
        checksum += xs[p] * weight;
        weight = weight == 1000 ? 1 : weight + 1;
    }
    free(xs);
    printf("%llu\n", (unsigned long long)checksum);
    return 0;
}
