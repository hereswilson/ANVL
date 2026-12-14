/* Trusted mixed.anvl fixture only. Exercise the production numeric and owned
   helpers in a test process, without simulating worker sandbox admission. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#if defined(__SSE2__) || defined(_M_X64)
#include <emmintrin.h>
#endif
#include "native_numeric.h"

#define FRAME_MAX 4096u
enum { ALLOC_REQUEST = 3, ALLOC_RESPONSE = 4 };
static unsigned char report[FRAME_MAX];
static uint64_t input_descriptor[3], input_scalars;
static uint8_t input;
static int deny;
static unsigned stage;
extern void anvl_entry(void);

static _Noreturn void infrastructure(uint32_t reason) {
    fprintf(stderr, "unexpected runtime event %u at stage %u\n", reason, stage);
    exit(127);
}

/* Both macOS targets have little-endian argument limbs. */
static uint32_t get32(const unsigned char *p) { uint32_t n; memcpy(&n, p, 4); return n; }
static uint64_t get64(const unsigned char *p) { uint64_t n; memcpy(&n, p, 8); return n; }
static void put32(unsigned char *p, uint32_t n) { memcpy(p, &n, 4); }
static void put64(unsigned char *p, uint64_t n) { memcpy(p, &n, 8); }

/* The only permitted exchange is one Box request and its decision. */
static void send_report(uint32_t length, uint32_t kind) {
    if (stage || input == 255 || length != 24 || kind != ALLOC_REQUEST) infrastructure(100);
    if (get64(report) || get32(report + 8) || get32(report + 12) ||
        get64(report + 16) != 1) infrastructure(101);
    stage = 2;
}
static uint32_t response(uint32_t kind) {
    if (stage != 2 || kind != ALLOC_RESPONSE) infrastructure(102);
    stage = 3;
    memset(report, 0, 16);
    put32(report + 8, !deny);
    return 16;
}
/* No aggregate return is valid for this fixture. */
static uint64_t elapsed_ns(void) { infrastructure(103); }
static _Noreturn void finish(int status) { (void)status; infrastructure(104); }
#include "native_aggregate_runtime.h"

uint64_t anvl_argument_low(uint64_t ordinal) {
    if (ordinal) infrastructure(105);
    return input;
}
_Noreturn void anvl_return_scalar(uint64_t type, uint64_t low, uint64_t high) {
    owned_normal_exit();
    /* (2^64 - 2) + 7 + 2 and (2^64 - 2) + 4. */
    if (deny || stage != 3 || type != 128 || high != 1 || low != (input == 1 ? 7u : 2u))
        infrastructure(106);
    exit(0);
}
_Noreturn void anvl_panic(uint64_t site, uint64_t tag, uint64_t data,
                          const unsigned char *text, uint64_t length) {
    (void)site;
    if (input != 255 || stage || tag != 1 || data || text || length) infrastructure(107);
    exit(101);
}
_Noreturn void anvl_out_of_memory(void) {
    if (!deny || stage != 3) infrastructure(108);
    exit(102);
}

int main(int argc, char **argv) {
    if (argc != 2) return 125;
    if (!strcmp(argv[1], "1")) input = 1;
    else if (!strcmp(argv[1], "3")) input = 3;
    else if (!strcmp(argv[1], "255")) input = 255;
    else if (!strcmp(argv[1], "denied")) { input = 1; deny = 1; }
    else return 125;
    value_limit_bytes = FRAME_MAX;
    owned_limit = 1;
    anvl_entry();
    return 126;
}
