/* anvl-native-runtime/1: private child runtime; never loaded by the compiler. */
#ifndef _WIN32
#define _GNU_SOURCE
#define _POSIX_C_SOURCE 200809L
#endif
#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <limits.h>
#include <time.h>
#if defined(__aarch64__) && defined(__linux__)
#include <fenv.h>
#else
#include <immintrin.h>
#endif
#ifdef _WIN32
#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
typedef SOCKET channel_t;
#define BAD_CHANNEL INVALID_SOCKET
#else
#include <sys/socket.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <unistd.h>
typedef int channel_t;
#define BAD_CHANNEL (-1)
#endif

#define FRAME_MAX (4u * 1024u * 1024u)
#define FRAME_HEADER 16u
#define ARGUMENT_MAX 128u
#define RUNTIME_VERSION 1u
enum frame_kind {
    HELLO = 1, START = 2, ALLOC_REQUEST = 3, ALLOC_RESPONSE = 4,
    HOST_REQUEST = 5, HOST_RESPONSE = 6, RETURN = 7, PANIC = 8,
    RESOURCE_ABORT = 9, INFRASTRUCTURE_FAILURE = 10, PANIC_TEXT = 12,
    PREWARMED = 16
};
static channel_t channel = BAD_CHANNEL;
#ifdef _WIN32
static HANDLE response_pipe, observation_pipe;
static int pipe_channel;
#endif
static uint64_t next_ordinal;
static uint32_t argument_count;
static uint64_t arguments[ARGUMENT_MAX][2];
/* START may carry one UTF-8 string instead of scalar slots. It must survive
   report reuse for allocations, panics and aggregate returns. */
static unsigned char start_frame[72 + 65536];
static uint64_t input_scalars;
static uint64_t input_descriptor[3];
/* Reserve the header before the entire payload so even a full aggregate
   chunk can be sent with one write_all and no additional copy. */
static unsigned char report_frame[FRAME_HEADER + FRAME_MAX];
static unsigned char *const report = report_frame + FRAME_HEADER;
static uint64_t started;
#ifdef _WIN32
static uint64_t clock_frequency;
#endif
extern const unsigned char anvl_program_contract[32];
extern void anvl_entry(void);
#ifndef ANVL_MINIMAL_WORKER
#include "native_numeric.h"
#endif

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
#ifdef _WIN32
    LARGE_INTEGER counter;
    if (!QueryPerformanceCounter(&counter) || counter.QuadPart < 0) transport_failure();
    return (uint64_t)counter.QuadPart;
#else
    struct timespec value;
    if (clock_gettime(CLOCK_MONOTONIC, &value) || value.tv_sec < 0) transport_failure();
    return (uint64_t)value.tv_sec * UINT64_C(1000000000) + (uint64_t)value.tv_nsec;
#endif
}
static uint64_t elapsed_ns(void) {
    uint64_t now = clock_ticks();
    if (now < started) transport_failure();
#ifdef _WIN32
    double ns = (double)(now - started) * 1e9 / (double)clock_frequency;
    if (!(ns >= 0 && ns < 1e18)) transport_failure();
    return (uint64_t)ns;
#else
    return now - started;
#endif
}
static void write_all(const unsigned char *p, size_t n) {
    while (n) {
#ifdef _WIN32
        if (pipe_channel) {
            DWORD count = 0;
            if (!WriteFile(observation_pipe, p, (DWORD)n, &count, NULL) || !count)
                transport_failure();
            p += count; n -= count; continue;
        }
#endif
        int count = send(channel, (const char *)p, (int)n, 0);
        if (count <= 0) transport_failure();
        p += count; n -= (size_t)count;
    }
}
static void read_all(unsigned char *p, size_t n) {
    while (n) {
#ifdef _WIN32
        if (pipe_channel) {
            DWORD count = 0;
            if (!ReadFile(response_pipe, p, (DWORD)n, &count, NULL) || !count)
                transport_failure();
            p += count; n -= count; continue;
        }
#endif
        int count = recv(channel, (char *)p, (int)n, 0);
        if (count <= 0) transport_failure();
        p += count; n -= (size_t)count;
    }
}
static void encode_header(uint32_t length, uint32_t kind) {
    unsigned char *bytes = report_frame;
    if (length > FRAME_MAX || kind > UINT16_MAX || next_ordinal == UINT64_MAX)
        transport_failure();
    put32(bytes, length);
    bytes[4] = 1; bytes[5] = 0;
    bytes[6] = (unsigned char)kind; bytes[7] = (unsigned char)(kind >> 8);
    put64(bytes + 8, next_ordinal++);
}
static void send_report(uint32_t length, uint32_t kind) {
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
    if (kind == START) {
        if (length > sizeof start_frame) infrastructure(4);
        read_all(start_frame, length);
    } else {
        read_all(report, length);
    }
    return length;
}
static _Noreturn void finish(int status) {
#ifndef ANVL_MINIMAL_WORKER
    /* Flush existing output; no ANVL host request, allocation or callback. */
    if (fflush(stdout) || fflush(stderr)) transport_failure();
#endif
#ifdef _WIN32
    if (pipe_channel) {
        if (!FlushFileBuffers(observation_pipe) || !CloseHandle(observation_pipe) ||
            !CloseHandle(response_pipe)) transport_failure();
    } else if (shutdown(channel, SD_SEND) || closesocket(channel)) transport_failure();
#else
    if (shutdown(channel, SHUT_WR) || close(channel)) transport_failure();
#endif
    _Exit(status);
}
static _Noreturn void infrastructure(uint32_t reason) {
    put32(report, reason);
    send_report(4, INFRASTRUCTURE_FAILURE);
    finish(127);
}

uint64_t anvl_argument_low(uint64_t ordinal) {
    if (input_descriptor[0] || ordinal >= argument_count) infrastructure(1);
    return arguments[ordinal][0];
}
uint64_t anvl_argument_text(void) {
    if (!input_descriptor[0]) infrastructure(1);
    return (uint64_t)(uintptr_t)input_descriptor;
}
#include "native_aggregate_runtime.h"
uint64_t anvl_argument_high(uint64_t ordinal) {
    if (input_descriptor[0] || ordinal >= argument_count) infrastructure(1);
    return arguments[ordinal][1];
}
_Noreturn void anvl_return_scalar(uint64_t type, uint64_t low, uint64_t high) {
    owned_normal_exit();
    if (type > UINT32_MAX) infrastructure(2);
    put64(report, elapsed_ns()); put32(report + 8, (uint32_t)type);
    put64(report + 12, low); put64(report + 20, high);
    send_report(28, RETURN); finish(0);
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
#ifndef _WIN32
#include "native_sandbox_linux.h"
#endif
#ifdef _WIN32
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
    int ok = GetTokenInformation(token, TokenIsAppContainer, &is_container,
        sizeof is_container, &bytes) && is_container;
    CloseHandle(token); return ok;
}
#endif
int main(int argc, char **argv) {
    const char *nonce = NULL;
#ifdef _WIN32
    if (argc == 5 && !strcmp(argv[1], "--pipes")) {
        response_pipe = pipe_argument(argv[2]); observation_pipe = pipe_argument(argv[3]);
        pipe_channel = 1; nonce = argv[4];
    }
#endif
    if (!nonce) {
#if defined(_WIN32) && !defined(ANVL_RT_TESTING)
        transport_failure();
#endif
        if (argc != 3) transport_failure();
        nonce = argv[2];
    }
    if (strlen(nonce) != 32) transport_failure();
#ifndef _WIN32
    /* The parent passes one end of a connected, unnamed Unix socket.
       No listener, address lookup or network connection is needed. */
    int prewarm = !strcmp(argv[1], "--prewarm-channel");
    if (!prewarm && strcmp(argv[1], "--channel")) transport_failure();
    channel = STDIN_FILENO;
    struct sockaddr_storage peer;
    socklen_t peer_length = sizeof peer;
    if (getpeername(channel, (struct sockaddr *)&peer, &peer_length) ||
        peer.ss_family != AF_UNIX) transport_failure();
#else
    if (argc == 3) {
    unsigned long port = 0;
    for (const char *p = argv[1]; *p; ++p) {
        if (*p < '0' || *p > '9' || port > 6553) transport_failure();
        port = port * 10 + (unsigned)(*p - '0');
    }
    if (!port || port > 65535) transport_failure();
    WSADATA data;
    if (WSAStartup(MAKEWORD(2, 2), &data)) transport_failure();
    channel = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    if (channel == BAD_CHANNEL) transport_failure();
    int no_delay = 1;
    if (setsockopt(channel, IPPROTO_TCP, TCP_NODELAY,
                   (const char *)&no_delay, sizeof no_delay)) transport_failure();
    struct sockaddr_in address;
    memset(&address, 0, sizeof address);
    address.sin_family = AF_INET;
    address.sin_port = htons((unsigned short)port);
    address.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (connect(channel, (const struct sockaddr *)&address, sizeof address))
        transport_failure();
    }
#endif
    put32(report, RUNTIME_VERSION);
    memcpy(report + 4, anvl_program_contract, 32);
    for (unsigned i = 0; i < 16; ++i)
        report[36 + i] = (unsigned char)((hex_digit(nonce[2*i]) << 4) |
                                        hex_digit(nonce[2*i+1]));
#ifndef _WIN32
    /* Ordinary launches overlap sandbox installation with authentication.
       A reservation may be advertised only after the sandbox is active. */
    if (!prewarm) send_report(52, HELLO);
    if (!enter_sandbox()) infrastructure(6);
    if (prewarm) send_report(52, PREWARMED);
#else
    send_report(52, HELLO);
#endif
    uint32_t length = response(START);
    const unsigned char *start = start_frame;
    if (length < 72 || get32(start) != 0 || get32(start + 68) != 0) infrastructure(4);
    uint32_t flags = get32(start + 8);
    if (flags > 1 && flags != 3) infrastructure(4);
    argument_count = get32(start + 4);
    uint32_t format = get32(start + 12);
    if (format == 1) {
        uint32_t n = length - 72;
        if (argument_count != 1 || n > 65536) infrastructure(4);
        /* Validate all UTF-8 once. START stays immutable until exit. */
        input_scalars = text_scalar(start + 72, n, 0, 1);
        input_descriptor[0] = (uint64_t)(uintptr_t)(start + 72);
        input_descriptor[1] = n;
        input_descriptor[2] = 0; /* Borrowed static storage. */
    } else {
        if (format || argument_count > ARGUMENT_MAX || length != 72 + 16 * argument_count)
            infrastructure(4);
        for (uint32_t i = 0; i < argument_count; ++i) {
            arguments[i][0] = get64(start + 72 + 16 * i);
            arguments[i][1] = get64(start + 80 + 16 * i);
        }
    }
    value_limit_bytes=get64(start+40);
    value_limit_elements=get64(start+56);
    value_limit_depth=get32(start+64);
    owned_limit=get64(start+48);
    /* START flags 0 and 1 keep full replay. Local receipts also require
       sufficient resources and a fresh, non-minimal worker. */
    if (flags == 3) {
#ifdef ANVL_MINIMAL_WORKER
        infrastructure(4);
#else
#ifndef _WIN32
        if (prewarm) infrastructure(4);
#endif
        uint64_t requests=get64(start+16),trace=get64(start+24);
        local_receipts=requests<trace?requests:trace;
        if (local_receipts>HEAP_MAX) local_receipts=HEAP_MAX;
        if (!local_receipts) infrastructure(4);
#endif
    }
    for (uint64_t i=1;i<anvl_native_function_count;++i)
        if (anvl_native_functions[i]<=anvl_native_functions[i-1]) infrastructure(40);
#ifdef _WIN32
    if (!enter_sandbox()) infrastructure(6);
#endif
    put32(report, 1);
#ifdef _WIN32
    put32(report + 4, 1);
#else
    put32(report + 4, 2);
#endif
    put32(report + 8, 31); send_report(12, 11);
    /* Descriptor requires gradual underflow and round-to-nearest, ties-to-even. */
#if defined(__aarch64__) && defined(__linux__)
    if (fesetenv(FE_DFL_ENV)) infrastructure(5);
#else
    _mm_setcsr(_mm_getcsr() & ~((3u << 13) | (1u << 15) | (1u << 6)));
#endif
#ifdef _WIN32
    LARGE_INTEGER frequency;
    if (!QueryPerformanceFrequency(&frequency) || frequency.QuadPart <= 0)
        transport_failure();
    clock_frequency = (uint64_t)frequency.QuadPart;
#endif
    started = clock_ticks();
    anvl_entry();
    infrastructure(5);
}
