#ifndef ANVL_NATIVE_SANDBOX_LINUX_H
#define ANVL_NATIVE_SANDBOX_LINUX_H
#include <linux/audit.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <sys/prctl.h>
#include <sys/resource.h>
#include <sys/syscall.h>
#include <sys/mman.h>
#include <errno.h>

#ifdef ANVL_MINIMAL_WORKER
extern int anvl_prctl(int option, unsigned long mode, const void *arg);
#else
#define anvl_prctl(option, mode, arg) prctl(option, mode, arg, 0, 0)
#endif

/* Keep one check per argument policy. The enum and the dispatch table
   come from the same list so inserting a syscall cannot shift a jump
   onto a different rule. All other syscall numbers go to EPERM. */
#define ANVL_SYSCALLS(X) \
    X(read, channel_fd) X(recvfrom, channel_fd) X(sendto, channel_fd) \
    X(shutdown, channel_fd) X(close, channel_fd) X(write, output_fd) \
    X(mmap, mapping) X(mprotect, protection) \
    X(brk, allow) X(munmap, allow) X(madvise, allow) X(futex, allow) \
    X(clock_gettime, allow) X(getrandom, allow) X(rt_sigreturn, allow) \
    X(exit, allow) X(exit_group, allow)

static int enter_sandbox(void) {
    struct rlimit cpu = {120, 120};
    struct rlimit memory = {512u * 1024u * 1024u, 512u * 1024u * 1024u};
    struct rlimit stack = {64u * 1024u * 1024u, 64u * 1024u * 1024u};
    struct rlimit files = {16, 16};
    if (channel != STDIN_FILENO) return 0;
    if (setrlimit(RLIMIT_CPU, &cpu) || setrlimit(RLIMIT_AS, &memory) ||
        setrlimit(RLIMIT_STACK, &stack) || setrlimit(RLIMIT_NOFILE, &files)) return 0;

#if defined(__aarch64__)
#define ANVL_AUDIT_ARCH AUDIT_ARCH_AARCH64
#elif defined(__x86_64__)
#define ANVL_AUDIT_ARCH AUDIT_ARCH_X86_64
#else
#error "unsupported native sandbox architecture"
#endif
#define SLOT(name, target) test_##name,
    enum {
        arch, native_arch, kill_wrong_arch, syscall_number,
        ANVL_SYSCALLS(SLOT)
        unknown, output_fd, out, err, channel_fd, is_channel,
        mapping, anonymous, protection, executable, deny, allow
    };
#undef SLOT
#define DIST(from, to) ((to) - (from) - 1)
#define DISPATCH(name, target) \
    [test_##name] = BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, __NR_##name, DIST(test_##name, target), 0),
#define LOAD(field) BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, field))
    static struct sock_filter rules[] = {
        [arch] = LOAD(arch),
        [native_arch] = BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, ANVL_AUDIT_ARCH,
                                 DIST(native_arch, syscall_number), 0),
        [kill_wrong_arch] = BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_KILL_PROCESS),
        [syscall_number] = LOAD(nr),
        ANVL_SYSCALLS(DISPATCH)
        [unknown] = BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ERRNO | EPERM),

        /* Only write may also target the two captured output streams. */
        [output_fd] = LOAD(args[0]),
        [out] = BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, STDOUT_FILENO, DIST(out, allow), 0),
        [err] = BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, STDERR_FILENO, DIST(err, allow), 0),
        [channel_fd] = LOAD(args[0]),
        [is_channel] = BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, STDIN_FILENO,
                                DIST(is_channel, allow), DIST(is_channel, deny)),

        /* Only anonymous, non-executable mappings may be created after entry. */
        [mapping] = LOAD(args[3]),
        [anonymous] = BPF_JUMP(BPF_JMP | BPF_JSET | BPF_K, MAP_ANONYMOUS,
                               0, DIST(anonymous, deny)),
        [protection] = LOAD(args[2]),
        [executable] = BPF_JUMP(BPF_JMP | BPF_JSET | BPF_K, PROT_EXEC,
                                DIST(executable, deny), DIST(executable, allow)),
        [deny] = BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ERRNO | EPERM),
        [allow] = BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW)
    };
#undef LOAD
#undef ANVL_AUDIT_ARCH
#undef DISPATCH
#undef DIST
#undef ANVL_SYSCALLS
    struct sock_fprog program = {(unsigned short)(sizeof rules / sizeof rules[0]), rules};
    return anvl_prctl(PR_SET_NO_NEW_PRIVS, 1, NULL) == 0 &&
           anvl_prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &program) == 0;
}
#endif
