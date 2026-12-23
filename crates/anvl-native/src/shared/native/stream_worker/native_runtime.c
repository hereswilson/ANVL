/* anvl-native-runtime/1: private child runtime; never loaded by the compiler. */
#if !defined(_WIN32) || !defined(_WIN64) || !defined(__x86_64__) || defined(ANVL_RT_TESTING) || defined(ANVL_MINIMAL_WORKER)
#error Private streaming requires the full Windows x64 worker
#endif
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <limits.h>
#include <time.h>
#include <immintrin.h>
#include <windows.h>

#define FRAME_MAX (4u * 1024u * 1024u)
#define FRAME_HEADER 16u
/* The one-shot private stream worker buffers the fixed write envelope.
   Panic text is streamed directly from its verified descriptor. */
#define ANVL_FIXED_CSV 1
#define CSV_REPORT_BYTES (20u + 4096u)
#define RUNTIME_VERSION 1u
enum frame_kind {
    HELLO = 1, START = 2, ALLOC_REQUEST = 3, ALLOC_RESPONSE = 4,
    HOST_REQUEST = 5, HOST_RESPONSE = 6, RETURN = 7, PANIC = 8,
    RESOURCE_ABORT = 9, INFRASTRUCTURE_FAILURE = 10, PANIC_TEXT = 12,
    PREWARMED = 16
};
static HANDLE response_pipe, observation_pipe;
static int pipe_channel;
static uint64_t next_ordinal;
static unsigned char start_frame[72];
static unsigned char report_frame[FRAME_HEADER + CSV_REPORT_BYTES];
static unsigned char *const report = report_frame + FRAME_HEADER;
static uint64_t started;
static uint64_t clock_frequency;
extern const unsigned char anvl_program_contract[32];
extern void anvl_entry(void);


static void put32(unsigned char *p, uint32_t n) {
    for (unsigned i = 0; i < 4; ++i) p[i] = (unsigned char)(n >> (8 * i));
}
static void put64(unsigned char *p, uint64_t n) {
    for (unsigned i = 0; i < 8; ++i) p[i] = (unsigned char)(n >> (8 * i));
}
static uint32_t get32(const unsigned char *p) {
    uint32_t n = 0;
    for (unsigned i = 0; i < 4; ++i) n |= (uint32_t)p[i] << (8 * i);
    return n;
}
static uint64_t get64(const unsigned char *p) {
    uint64_t n = 0;
    for (unsigned i = 0; i < 8; ++i) n |= (uint64_t)p[i] << (8 * i);
    return n;
}
static _Noreturn void transport_failure(void) { _Exit(127); }
static uint64_t clock_ticks(void) {
    LARGE_INTEGER counter;
    if (!QueryPerformanceCounter(&counter) || counter.QuadPart < 0) transport_failure();
    return (uint64_t)counter.QuadPart;
}
static uint64_t elapsed_ns(void) {
    uint64_t now = clock_ticks();
    if (now < started) transport_failure();
    double ns = (double)(now - started) * 1e9 / (double)clock_frequency;
    if (!(ns >= 0 && ns < 1e18)) transport_failure();
    return (uint64_t)ns;
}
static void write_all(const unsigned char *p, size_t n) {
    while (n) {
        DWORD count = 0;
        if (!WriteFile(observation_pipe, p, (DWORD)n, &count, NULL) || !count)
            transport_failure();
        p += count; n -= count;
    }
}
static void read_all(unsigned char *p, size_t n) {
    while (n) {
        DWORD count = 0;
        if (!ReadFile(response_pipe, p, (DWORD)n, &count, NULL) || !count)
            transport_failure();
        p += count; n -= count;
    }
}
static void encode_header(uint32_t length, uint32_t kind) {
    /* This private scalar worker has no allocator or aggregate-return channel.
       In particular, kind 13 can only be the fixed-length metered stop. */
    if (kind == ALLOC_REQUEST || (kind == 13 && length != 52) ||
        kind == 14 || kind == 15 || kind == PREWARMED) transport_failure();
    unsigned char *bytes = report_frame;
    if (length > FRAME_MAX || kind > UINT16_MAX || next_ordinal == UINT64_MAX)
        transport_failure();
    put32(bytes, length);
    bytes[4] = 1; bytes[5] = 0;
    bytes[6] = (unsigned char)kind; bytes[7] = (unsigned char)(kind >> 8);
    put64(bytes + 8, next_ordinal++);
}
static void send_report(uint32_t length, uint32_t kind) {
    if (length > CSV_REPORT_BYTES) transport_failure();
    encode_header(length, kind);
    write_all(report_frame, FRAME_HEADER + length);
}
static _Noreturn void infrastructure(uint32_t reason);
static uint32_t response(uint32_t kind) {
    unsigned char bytes[FRAME_HEADER];
    read_all(bytes, sizeof bytes);
    uint32_t length = get32(bytes);
    if (length > FRAME_MAX || bytes[4] != 1 || bytes[5] != 0 ||
        bytes[6] != kind || bytes[7] != 0 ||
        get64(bytes + 8) != next_ordinal - 1) transport_failure();
    if (kind == START ? length != 72 :
        (kind != HOST_RESPONSE || (length != 12 && length != 4108))) transport_failure();
    if (kind == START) {
        if (length > sizeof start_frame) infrastructure(4);
        read_all(start_frame, length);
    } else {
        if (length > CSV_REPORT_BYTES) transport_failure();
        read_all(report, length);
    }
    return length;
}
static _Noreturn void finish(int status) {
    /* Flush existing output; no ANVL host request, allocation or callback. */
    if (fflush(stdout) || fflush(stderr)) transport_failure();
    if (!FlushFileBuffers(observation_pipe) || !CloseHandle(observation_pipe) ||
        !CloseHandle(response_pipe)) transport_failure();
    _Exit(status);
}
static _Noreturn void infrastructure(uint32_t reason) {
    put32(report, reason);
    send_report(4, INFRASTRUCTURE_FAILURE);
    finish(127);
}

#include "native_aggregate_runtime.h"
#include "native_csv_runtime.h"
_Static_assert(20u + CSV_CHUNK == CSV_REPORT_BYTES, "CSV request capacity");
_Static_assert(12u + CSV_CHUNK <= CSV_REPORT_BYTES, "CSV response capacity");
_Noreturn void anvl_return_scalar(uint64_t type, uint64_t low, uint64_t high) {
    /* No allocation constructor or live heap exists in this build. */
    if (type != 8 || low > 255 || high || csv_level || !csv_transitions)
        infrastructure(2);
    put64(report, elapsed_ns()); put32(report + 8, (uint32_t)type);
    put64(report + 12, low); put64(report + 20, high);
    csv_metrics(report + 28);
    send_report(76, RETURN); finish(0);
}
_Noreturn void anvl_panic(uint64_t site, uint64_t tag, uint64_t data,
                          const unsigned char *text, uint64_t length) {
    if (tag > UINT32_MAX || length > UINT32_MAX || (length && !text))
        infrastructure(3);
    put64(report, elapsed_ns()); put64(report + 8, site);
    put32(report + 16, (uint32_t)tag); put64(report + 20, data);
    put32(report + 28, (uint32_t)length);
    send_report(32, PANIC);
    while (length) {
        uint32_t chunk=length>FRAME_MAX?FRAME_MAX:(uint32_t)length;
        /* Panic text already lives outside the report buffer. */
        encode_header(chunk, PANIC_TEXT);
        write_all(report_frame, FRAME_HEADER);
        write_all(text, chunk);
        text += chunk; length -= chunk;
    }
    finish(101);
}
_Noreturn void anvl_out_of_memory(void) {
    put64(report, elapsed_ns()); put32(report + 8, 1);
    send_report(12, RESOURCE_ABORT); finish(102);
}

static unsigned hex_digit(char c) {
    if (c >= '0' && c <= '9') return (unsigned)(c - '0');
    if (c >= 'a' && c <= 'f') return (unsigned)(c - 'a') + 10;
    transport_failure();
}
static HANDLE pipe_argument(const char *s) {
    uint64_t value = 0;
    if (!*s) transport_failure();
    for (; *s; ++s) {
        if (*s < '0' || *s > '9' || value > (UINT64_MAX - 9) / 10)
            transport_failure();
        value = value * 10 + (unsigned)(*s - '0');
    }
    HANDLE handle = (HANDLE)(uintptr_t)value;
    if (GetFileType(handle) != FILE_TYPE_PIPE) transport_failure();
    return handle;
}
static int enter_sandbox(void) {
    if (!pipe_channel) return 0;
    HANDLE token = NULL; DWORD is_container = 0, bytes = 0;
    if (!OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &token)) return 0;
    BOOL in_job = FALSE;
    int ok = GetTokenInformation(token, TokenIsAppContainer, &is_container,
        sizeof is_container, &bytes) && is_container &&
        IsProcessInJob(GetCurrentProcess(), NULL, &in_job) && in_job;
    CloseHandle(token); return ok;
}
int main(int argc, char **argv) {
    const char *nonce = NULL;
    if (argc == 5 && !strcmp(argv[1], "--pipes")) {
        response_pipe = pipe_argument(argv[2]); observation_pipe = pipe_argument(argv[3]);
        pipe_channel = 1; nonce = argv[4];
    }
    if (!nonce || response_pipe == observation_pipe || !enter_sandbox()) transport_failure();
    if (strlen(nonce) != 32) transport_failure();
    put32(report, RUNTIME_VERSION);
    memcpy(report + 4, anvl_program_contract, 32);
    for (unsigned i = 0; i < 16; ++i)
        report[36 + i] = (unsigned char)((hex_digit(nonce[2*i]) << 4) |
                                        hex_digit(nonce[2*i+1]));
    send_report(52, HELLO);
    uint32_t length = response(START);
    const unsigned char *start = start_frame;
    if (length != 72 || get32(start) || get32(start + 4) || get32(start + 12) ||
        get32(start + 8) || get32(start + 68)) infrastructure(4);
    value_limit_bytes=get64(start+40);
    value_limit_elements=get64(start+56);
    value_limit_depth=get32(start+64);
    owned_limit=get64(start+48);
    for (uint64_t i=1;i<anvl_native_function_count;++i)
        if (anvl_native_functions[i]<=anvl_native_functions[i-1]) infrastructure(40);
    /* The sealed compiler object supplies the closed descriptor set and
       exact sites. Validate bounds and shapes before using any descriptor. */
    csv_init(start);
    put32(report, 1);
    put32(report + 4, 1);
    put32(report + 8, 31); send_report(12, 11);
    /* Descriptor requires gradual underflow and round-to-nearest, ties-to-even. */
    _mm_setcsr(_mm_getcsr() & ~((3u << 13) | (1u << 15) | (1u << 6)));
    LARGE_INTEGER frequency;
    if (!QueryPerformanceFrequency(&frequency) || frequency.QuadPart <= 0)
        transport_failure();
    clock_frequency = (uint64_t)frequency.QuadPart;
    started = clock_ticks();
    anvl_entry();
    infrastructure(5);
}
