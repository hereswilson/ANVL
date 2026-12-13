/* Linux test parent for the freestanding validator. Only the driver uses
   write(1, bytes, count) and exit(0). No C runtime or target sysroot. */
#include <stdint.h>

static uint8_t output[5 * 4 * 256 + 1];
static unsigned count;

static void transmit(uint8_t byte) {
    if (count == sizeof output) __builtin_trap();
    output[count++] = byte;
}

#ifdef CHECK_RV64_ABI
/* A C uint32_t argument must arrive sign-extended in a0. Tail-call the
   high-bit flip and observe the entire a0 register on return. */
extern uint64_t raw_return(uint32_t);
__asm__(".text\n.globl raw_return\nraw_return:\ntail anvl_entry\n");

static void readings(void) {
    if (raw_return(0) != UINT64_C(0xffffffff80000000) ||
        raw_return(0x7fffffff) != UINT64_MAX ||
        raw_return(0x80000000) != 0 || raw_return(0xffffffff) != 0x7fffffff) {
        transmit('?');
    }
}
#else
#include "../freestanding/readings.h"
#endif

_Noreturn void write_and_exit(unsigned fd, const uint8_t *bytes, unsigned length);
_Noreturn void _start(void) {
    readings();
    transmit('!');
    write_and_exit(1, output, count);
}

/* The first three C arguments are already in the Linux syscall registers.
   The host also checks the full transcript to catch short or failed writes. */
__asm__(".text\n.globl write_and_exit\nwrite_and_exit:\n"
#if defined(__aarch64__)
        "mov x8, #64\nsvc #0\nmov x0, #0\nmov x8, #93\nsvc #0\n"
#elif defined(__riscv) && __riscv_xlen == 64
        "li a7, 64\necall\nli a0, 0\nli a7, 93\necall\n"
#else
#error "Unsupported Linux test target"
#endif
);
