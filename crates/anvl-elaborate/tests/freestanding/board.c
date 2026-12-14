/* Test firmware for QEMU's MPS2 AN385 and RV32 virt. Only this driver
   touches the UART and reset controller. The validator receives integers. */
#include <stdint.h>

extern volatile uint32_t stack_bottom;

#if defined(__ARM_ARCH_7M__)
/* The initial stack pointer and Thumb reset handler form the vector table. */
__asm__(".section .start,\"a\"\n"
        ".word stack_top, boot\n"
        ".previous");

static void transmit(uint8_t byte) {
    volatile uint32_t *uart = (volatile uint32_t *)0x40004000;
    uart[2] = 1; /* CMSDK APB UART0 TX enable */
    while (uart[1] & 1) {}
    uart[0] = byte;
}

static void stop(void) {
    *(volatile uint32_t *)0xe000ed0c = 0x05fa0004; /* SYSRESETREQ */
}
#elif defined(__riscv) && __riscv_xlen == 32
__asm__(".section .start,\"ax\"\n"
        "la sp, stack_top\n"
        "tail boot\n"
        ".previous");

static void transmit(uint8_t byte) {
    volatile uint8_t *uart = (volatile uint8_t *)0x10000000;
    while (!(uart[5] & 0x20)) {}
    uart[0] = byte;
}

static void stop(void) {
    *(volatile uint32_t *)0x100000 = 0x5555; /* SiFive test device shutdown */
}
#else
#error "Unsupported test board"
#endif

#include "readings.h"

_Noreturn void boot(void) {
    stack_bottom = 0x815e924f;
    readings();
    transmit(stack_bottom == 0x815e924f ? '!' : '?');
    stop();
    for (;;) {}
}
