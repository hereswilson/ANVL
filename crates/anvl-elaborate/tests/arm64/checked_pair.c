/* Test-only ABI driver for two fixed, pure programs. The real runtime exits
   after a return or panic. Here each outcome starts a new entry invocation. */
#include <setjmp.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

extern void anvl_entry(void);
static jmp_buf finished;
static unsigned x, y, returns, panics;

uint64_t anvl_argument_low(uint64_t index) {
    if (index > 1) abort();
    return index ? y : x;
}

_Noreturn void anvl_return_scalar(uint64_t type, uint64_t low, uint64_t high) {
    if (type != 8 || high) abort();
#ifdef DELTA
    if (x < y || low != x - y) abort();
#else
    if (x + y > 255 || low != x + y) abort();
#endif
    ++returns;
    longjmp(finished, 1);
}

_Noreturn void anvl_panic(uint64_t site, uint64_t tag, uint64_t data,
                          const unsigned char *text, uint64_t length) {
    (void)site;
#ifdef DELTA
    if (tag || data || x >= y || length != 6 || !text ||
        memcmp(text, "h\xc3\xa9llo", 6)) abort();
#else
    (void)text;
    if (tag != 1 || data || length || x + y <= 255) abort();
#endif
    ++panics;
    longjmp(finished, 1);
}

int main(void) {
    for (x = 0; x < 256; ++x) {
        for (y = 0; y < 256; ++y) {
            if (setjmp(finished) == 0) {
                anvl_entry();
                abort();
            }
        }
    }
#ifdef DELTA
    printf("%u differences, %u explicit panics\n", returns, panics);
#else
    printf("%u sums, %u overflows\n", returns, panics);
#endif
}
