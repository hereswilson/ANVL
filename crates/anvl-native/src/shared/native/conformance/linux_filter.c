/* Evaluate the actual classic BPF passed to prctl against a separate model
   before asking the kernel to install it in this disposable test process. */
#define _GNU_SOURCE
#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <linux/audit.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <sys/mman.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
#include <errno.h>

static uint32_t policy(const struct seccomp_data *d) {
    int allowed;
    if (d->arch != AUDIT_ARCH_X86_64) return SECCOMP_RET_KILL_PROCESS;
    switch (d->nr) {
    case __NR_read: case __NR_recvfrom: case __NR_sendto: case __NR_shutdown:
    case __NR_close:
        allowed = (uint32_t)d->args[0] == 0;
        break;
    case __NR_write:
        allowed = (uint32_t)d->args[0] <= 2;
        break;
    case __NR_mmap:
        allowed = (d->args[3] & MAP_ANONYMOUS) && !(d->args[2] & PROT_EXEC);
        break;
    case __NR_mprotect:
        allowed = !(d->args[2] & PROT_EXEC);
        break;
    case __NR_brk: case __NR_munmap: case __NR_madvise: case __NR_futex:
    case __NR_clock_gettime: case __NR_getrandom: case __NR_rt_sigreturn:
    case __NR_exit: case __NR_exit_group:
        allowed = 1;
        break;
    default:
        allowed = 0;
    }
    return allowed ? SECCOMP_RET_ALLOW : (SECCOMP_RET_ERRNO | EPERM);
}

static uint32_t evaluate(const struct sock_fprog *p, const struct seccomp_data *d) {
    uint32_t a = 0;
    for (unsigned pc = 0; pc < p->len; ) {
        const struct sock_filter *ins = p->filter + pc++;
        switch (ins->code) {
        case BPF_LD | BPF_W | BPF_ABS:
            if (ins->k > sizeof(*d) - sizeof(a)) abort();
            memcpy(&a, (const char *)d + ins->k, sizeof(a));
            break;
        case BPF_JMP | BPF_JEQ | BPF_K:
            pc += a == ins->k ? ins->jt : ins->jf;
            break;
        case BPF_JMP | BPF_JSET | BPF_K:
            pc += (a & ins->k) ? ins->jt : ins->jf;
            break;
        case BPF_RET | BPF_K:
            return ins->k;
        default:
            abort();
        }
    }
    abort();
}

static void check(const struct sock_fprog *p) {
    const unsigned arch[] = {AUDIT_ARCH_X86_64, AUDIT_ARCH_I386, 0};
    const uint64_t fd[] = {0, 1, 2, 3, 15, UINT64_MAX, 1ull << 32};
    for (unsigned a = 0; a < sizeof arch / sizeof *arch; a++)
    for (int nr = -1; nr <= 1024; nr++)
    for (unsigned x32 = 0; x32 <= 1; x32++)
    for (unsigned i = 0; i < sizeof fd / sizeof *fd; i++)
    for (unsigned prot = 0; prot < 8; prot++)
    for (unsigned anon = 0; anon <= 1; anon++) {
        struct seccomp_data d = {.arch = arch[a], .nr = nr | (x32 << 30)};
        d.args[0] = fd[i];
        d.args[2] = prot;
        d.args[3] = MAP_PRIVATE | (anon ? MAP_ANONYMOUS : 0);
        if (evaluate(p, &d) != policy(&d)) {
            fprintf(stderr, "policy mismatch arch=%x nr=%d fd=%llu prot=%u anon=%u\n",
                    d.arch, d.nr, (unsigned long long)fd[i], prot, anon);
            exit(1);
        }
    }
    int loads = 0;
    for (unsigned i = 0; i < p->len; ++i)
        if (p->filter[i].code == (BPF_LD | BPF_W | BPF_ABS) &&
            p->filter[i].k == offsetof(struct seccomp_data, args[0])) loads++;
    if (loads > 2) {
        fprintf(stderr, "expected shared descriptor checks, got %d loads\n", loads);
        exit(2);
    }
}

static int channel = STDIN_FILENO;
static int checked;
static int install(int option, unsigned long arg, struct sock_fprog *p) {
    if (option == PR_SET_SECCOMP && arg == SECCOMP_MODE_FILTER) {
        check(p);
        checked++;
    }
    return prctl(option, arg, p, 0, 0);
}
#define prctl(option, arg, p, ...) install(option, arg, p)
#include "native_sandbox_linux.h"

int main(void) {
    channel = STDERR_FILENO;
    if (enter_sandbox() || checked) return 4;
    channel = STDIN_FILENO;
    return enter_sandbox() && checked == 1 ? 0 : 3;
}
