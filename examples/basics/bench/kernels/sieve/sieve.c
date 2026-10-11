// Sieve of Eratosthenes: large array writes and branches.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    volatile size_t input = {{N}};
    size_t n = input;
    unsigned char *composite = calloc(n, 1);
    if (!composite) return 1;
    uint64_t count = 0;
    for (size_t i = 2; i < n; i++) {
        if (!composite[i]) {
            count++;
            for (size_t j = i * i; j < n; j += i) composite[j] = 1;
        }
    }
    free(composite);
    printf("%llu\n", (unsigned long long)count);
    return 0;
}
