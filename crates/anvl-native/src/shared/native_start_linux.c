/* Linux x86-64 entry for a statically linked, nonallocating worker. Only
   native_runtime.c calls these functions. No stdio, constructors or TLS.
   The caller treats all negative kernel results as fatal, never reads errno,
   and never passes an address or flags to send/recv. */
#define _POSIX_C_SOURCE 200809L
#include <stdint.h>
#include <stddef.h>
#include <sys/syscall.h>
#include <sys/mman.h>

static long call3(long number, long a, long b, long c) {
    register long d __asm__("r10") = 0;
    register long e __asm__("r8") = 0;
    register long f __asm__("r9") = 0;
    __asm__ volatile ("syscall" : "+a"(number)
        : "D"(a), "S"(b), "d"(c), "r"(d), "r"(e), "r"(f)
        : "rcx", "r11", "cc", "memory");
    return number;
}

_Noreturn void _Exit(int status) {
    call3(SYS_exit_group, status, 0, 0);
    __builtin_trap();
}
_Noreturn void __stack_chk_fail(void) { _Exit(127); }

/* GCC uses a global guard in both objects. Reserve a whole page so that
   making it read-only cannot freeze unrelated runtime state. Set it before
   the first protected frame, before reading the channel or entering ANVL. */
_Alignas(4096) uintptr_t __stack_chk_guard[4096 / sizeof(uintptr_t)];
extern int main(int, char **);
_Noreturn void anvl_boot(int argc, char **argv) {
    if (call3(SYS_getrandom, (long)__stack_chk_guard, sizeof(uintptr_t), 0)
            != sizeof(uintptr_t) || !__stack_chk_guard[0] ||
        call3(SYS_mprotect, (long)__stack_chk_guard, sizeof __stack_chk_guard, PROT_READ))
        _Exit(127);
    _Exit(main(argc, argv));
}
__asm__(".text\n.globl _start\n.type _start,@function\n"
        "_start:\n"
        "xor %ebp,%ebp\n"
        "mov (%rsp),%rdi\n"
        "lea 8(%rsp),%rsi\n"
        "and $-16,%rsp\n"
        "call anvl_boot\n"
        "ud2\n.size _start,.-_start\n");

#include <sys/resource.h>
#include <sys/socket.h>
#include <time.h>
#include <unistd.h>
int clock_gettime(clockid_t clock, struct timespec *ts) {
    return call3(SYS_clock_gettime, clock, (long)ts, 0);
}
int setrlimit(int resource, const struct rlimit *limit) {
    return call3(SYS_setrlimit, resource, (long)limit, 0);
}
int getpeername(int fd, struct sockaddr *address, socklen_t *length) {
    return call3(SYS_getpeername, fd, (long)address, (long)length);
}
ssize_t send(int fd, const void *bytes, size_t size, int flags) {
    if (flags) _Exit(127);
    return call3(SYS_sendto, fd, (long)bytes, size);
}
ssize_t recv(int fd, void *bytes, size_t size, int flags) {
    if (flags) _Exit(127);
    return call3(SYS_recvfrom, fd, (long)bytes, size);
}
int shutdown(int fd, int how) { return call3(SYS_shutdown, fd, how, 0); }
int close(int fd) { return call3(SYS_close, fd, 0, 0); }

/* The two sandbox calls always pass exactly three meaningful arguments. */
int anvl_prctl(int option, unsigned long mode, const void *arg) {
    return call3(SYS_prctl, option, mode, (long)arg);
}

size_t strlen(const char *s) {
    size_t n = 0;
    while (s[n]) ++n;
    return n;
}
int strcmp(const char *a, const char *b) {
    while (*a && *a == *b) { ++a; ++b; }
    return (unsigned char)*a - (unsigned char)*b;
}
int memcmp(const void *a, const void *b, size_t n) {
    const unsigned char *x = a, *y = b;
    for (size_t i = 0; i < n; ++i)
        if (x[i] != y[i]) return x[i] - y[i];
    return 0;
}
void *memset(void *to, int byte, size_t n) {
    unsigned char *p = to;
    for (size_t i = 0; i < n; ++i) p[i] = (unsigned char)byte;
    return to;
}
void *memcpy(void *to, const void *from, size_t n) {
    unsigned char *dst = to;
    const unsigned char *src = from;
    for (size_t i = 0; i < n; ++i) dst[i] = src[i];
    return to;
}
void *__memcpy_chk(void *to, const void *from, size_t n, size_t capacity) {
    if (n > capacity) _Exit(127);
    return memcpy(to, from, n);
}
void *memmove(void *to, const void *from, size_t n) {
    unsigned char *dst = to;
    const unsigned char *src = from;
    if ((uintptr_t)dst <= (uintptr_t)src)
        for (size_t i = 0; i < n; ++i) dst[i] = src[i];
    else
        while (n) { --n; dst[n] = src[n]; }
    return to;
}
