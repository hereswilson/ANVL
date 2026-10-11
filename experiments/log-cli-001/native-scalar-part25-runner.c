/* Test-only SysV AMD64 caller; no production runtime or execution permit. */
typedef unsigned long long u64;
_Static_assert(sizeof(u64) == 8 && sizeof(long) == 8 && __CHAR_BIT__ == 8, "test ABI");
extern void anvl_entry_v1(u64 out[3], u64, u64, u64);

static long call3(long number, long a, long b, long c) {
    long result;
    __asm__ volatile("syscall" : "=a"(result) : "a"(number), "D"(a), "S"(b), "d"(c) : "rcx", "r11", "memory");
    return result;
}

u64 anvl_run(u64 argc, char **argv) {
    if (argc > 1) {
        char mode = argv[1][0];
        if (mode == 'o') return call3(2, (long)"/host-secret", 0, 0) == -1 ? 0 : 3;
        if (mode == 's') return call3(41, 2, 1, 0) == -1 ? 0 : 3;
        if (mode == 'f') return call3(57, 0, 0, 0) == -1 ? 0 : 3;
        if (mode == 'm') return call3(9, 0, 4096, 0) == -1 ? 0 : 3;
        return 2;
    }
    for (u64 count = 0;; ++count) {
        u64 args[3];
        u64 used = 0;
        while (used < sizeof(args)) {
            long got = call3(0, 0, (long)((char *)args + used), sizeof(args) - used);
            if (got == 0) return used == 0 ? 0 : 2;
            if (got < 0) return 2;
            used += (u64)got;
        }
        if (count >= 4096) return 2;
        /* Deliberately do not filter noncanonical bool/u8 or unused slots. */
        u64 out[3] = {~(u64)0, ~(u64)0, ~(u64)0};
        anvl_entry_v1(out, args[0], args[1], args[2]);
        used = 0;
        while (used < sizeof(out)) {
            long wrote = call3(1, 1, (long)((char *)out + used), sizeof(out) - used);
            if (wrote <= 0) return 2;
            used += (u64)wrote;
        }
    }
}
