// Recursive Fibonacci: function-call overhead.
#include <stdint.h>
#include <stdio.h>

static uint64_t fib(uint64_t n) {
    return n < 2 ? n : fib(n - 1) + fib(n - 2);
}

int main(void) {
    volatile uint64_t input = {{N}};  // opaque to the optimizer, like black_box
    uint64_t n = input;
    printf("%llu\n", (unsigned long long)fib(n));
    return 0;
}
