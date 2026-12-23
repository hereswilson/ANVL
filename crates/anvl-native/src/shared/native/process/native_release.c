/* Only the generated prototype, widths and positional indices precede this file.
 * The component receives scalars, never pointers, handles or ambient arguments. */
#ifdef _WIN32
typedef unsigned short unit;
extern int _setmode(int, int);
extern int _write(int, const void *, unsigned);
#define MAIN wmain
#else
typedef char unit;
extern long write(int, const void *, unsigned long);
#define MAIN main
#endif

static int output(int fd, const char *p, unsigned n) {
#ifdef _WIN32
    if (_setmode(fd, 0x8000) < 0) return 1; /* _O_BINARY */
    return _write(fd, p, n) != (int)n;
#else
    return write(fd, p, n) != (long)n;
#endif
}

#define FAIL(message) output(2, "anvl: argument admission failed: " message "\n", \
    sizeof("anvl: argument admission failed: " message "\n") - 1), 1

static int equal(const unit *s, const char *literal) {
    while (*literal && *s == *literal) { ++s; ++literal; }
    return !*literal && !*s;
}

/* Match the CLI's 128-bit parse error before the narrower type check. */
static int too_large(const unit *s, int sign, int negative) {
    const char *max = !sign ? "340282366920938463463374607431768211455" :
        negative ? "170141183460469231731687303715884105728" :
                   "170141183460469231731687303715884105727";
    while (*s == '0') ++s;
    int cmp = 0;
    for (; *s; ++s, ++max) {
        if (!*max) return 1;
        if (!cmp) cmp = *s - *max;
    }
    return !*max && cmp > 0;
}

static int render(unsigned value, int type) {
    if (!type) return value ? output(1, "true\n", 5) : output(1, "false\n", 6);
    const int negative = type < 0 && (value & (1u << (-type - 1)));
    if (negative) value = (0u - value) & (~0u >> (32 + type));
    char buf[12];
    unsigned pos = sizeof buf;
    buf[--pos] = '\n';
    do {
        buf[--pos] = (char)('0' + value % 10);
        value /= 10;
    } while (value);
    if (negative) buf[--pos] = '-';
    return output(1, buf + pos, sizeof buf - pos);
}

int MAIN(int argc, unit **argv) {
    int first = 1 + (argc > 1 && equal(argv[1], "--"));
    if (argc - first != count)
        return FAIL("arguments must match read-only scalar entry parameters");
    unsigned args[128];
    (void)args;
    int mismatch = 0;
    for (int i = 0; i < count; ++i) {
        const unit *s = argv[first + i];
        int type = kinds[i];
        if (!type) {
            args[i] = equal(s, "true");
            if (!args[i] && !equal(s, "false")) return FAIL("expected true or false");
            continue;
        }
        int negative = type < 0 && *s == '-';
        s += negative;
        if (!*s) return FAIL("expected a decimal integer");
        unsigned value = 0;
        for (const unit *p = s; *p; ++p) {
            if (*p < '0' || *p > '9') return FAIL("expected a decimal integer");
            unsigned digit = (unsigned)(*p - '0');
            if (value > (~0u - digit) / 10) mismatch = 1;
            value = value * 10 + digit;
        }
        if (too_large(s, type < 0, negative)) {
            if (type < 0) return FAIL("signed integer out of range");
            return FAIL("unsigned integer out of range");
        }
        unsigned limit = type < 0 ? (1u << (-type - 1)) - !negative : ~0u >> (32 - type);
        if (value > limit) mismatch = 1;
        args[i] = negative ? 0u - value : value;
    }
    if (mismatch) return FAIL("TypeMismatch");
    return render(CALL(args), kinds[count]);
}
