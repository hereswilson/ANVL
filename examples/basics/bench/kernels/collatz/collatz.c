// Longest Collatz chain below N: tight integer loops and calls.
#include <stdint.h>
#include <stdio.h>

static uint64_t chain_length(uint64_t start) {
    uint64_t n = start, steps = 0;
    while (n != 1) {
        n = (n % 2 == 0) ? n / 2 : 3 * n + 1;
        steps++;
    }
    return steps;
}

int main(void) {
    volatile uint64_t input = {{N}};
    uint64_t limit = input;
    uint64_t best_start = 1, best_length = 0;
    for (uint64_t start = 1; start < limit; start++) {
        uint64_t length = chain_length(start);
        if (length > best_length) {
            best_length = length;
            best_start = start;
        }
    }
    printf("%llu\n", (unsigned long long)best_start);
    return 0;
}
