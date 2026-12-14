/* PID 1 in the isolated AArch64 Linux test guest. Drive the actual workers
   over loopback and require the runtime's sandbox-ready frame before results. */
#define _GNU_SOURCE
#if !defined(__linux__) || !defined(__aarch64__) || __BYTE_ORDER__ != __ORDER_LITTLE_ENDIAN__
#error "This harness requires a little-endian Linux AArch64 guest"
#endif
#include <arpa/inet.h>
#include <errno.h>
#include <net/if.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/reboot.h>
#include <sys/socket.h>
#include <sys/wait.h>
#include <unistd.h>

enum worker { QUICKSTART, VALIDATOR, MIXED, WORKERS };
static const char *const paths[WORKERS] = {"/quickstart", "/validator", "/mixed"};
enum outcome { BYTE, WIDE, OVERFLOW, DENIED };
static const struct {
    enum worker worker;
    unsigned count;
    uint8_t args[5], answer;
    enum outcome outcome;
} cases[] = {
    {QUICKSTART, 0, {0}, 42, BYTE},
    {VALIDATOR, 5, {42, 10, 100, 1, 1}, 0, BYTE},
    {VALIDATOR, 5, {10, 10, 100, 1, 1}, 0, BYTE},
    {VALIDATOR, 5, {100, 10, 100, 1, 1}, 0, BYTE},
    {VALIDATOR, 5, {255, 255, 255, 1, 1}, 0, BYTE},
    {VALIDATOR, 5, {0, 10, 100, 0, 1}, 1, BYTE},
    {VALIDATOR, 5, {255, 10, 100, 1, 0}, 1, BYTE},
    {VALIDATOR, 5, {42, 100, 10, 0, 0}, 2, BYTE},
    {VALIDATOR, 5, {42, 100, 10, 1, 1}, 2, BYTE},
    {VALIDATOR, 5, {9, 10, 100, 1, 1}, 3, BYTE},
    {VALIDATOR, 5, {101, 10, 100, 1, 1}, 4, BYTE},
#ifdef ANVL_LLVM
    /* 2^64 - 2 + 7 + 2 and 2^64 - 2 + 4. Both carry to the high limb. */
    {MIXED, 1, {1}, 7, WIDE},
    {MIXED, 1, {3}, 2, WIDE},
    {MIXED, 1, {255}, 0, OVERFLOW},
    {MIXED, 1, {1}, 0, DENIED},
#endif
};
static unsigned test;
static uint8_t contracts[WORKERS][32];

static _Noreturn void poweroff(void) {
    if (getpid() == 1) reboot(RB_POWER_OFF);
    _exit(125);
}

static void timeout(int sig) {
    (void)sig;
    static const char failure[] = "ANVL ARM64 FAIL: guest timeout\n";
    (void)write(1, failure, sizeof failure - 1);
    poweroff();
}

static _Noreturn void fail(const char *reason, int detail) {
    dprintf(1, "ANVL ARM64 FAIL: case %u %s (%d)\n", test + 1, reason, detail);
    poweroff();
}

#define CHECK(call) do { if ((call) < 0) fail(#call, errno); } while (0)

static void transfer(int fd, uint8_t *p, size_t len, int sending) {
    while (len) {
        ssize_t n = sending ? send(fd, p, len, MSG_NOSIGNAL) : recv(fd, p, len, 0);
        if (n < 0 && errno == EINTR) continue;
        if (n <= 0) fail(sending ? "send" : "short read", n ? errno : 0);
        p += n;
        len -= (size_t)n;
    }
}

static uint32_t u32(const uint8_t *p) { uint32_t n; memcpy(&n, p, 4); return n; }
static uint64_t u64(const uint8_t *p) { uint64_t n; memcpy(&n, p, 8); return n; }
static void put32(uint8_t *p, uint32_t n) { memcpy(p, &n, 4); }
static void put64(uint8_t *p, uint64_t n) { memcpy(p, &n, 8); }

static void frame(int fd, unsigned ordinal, unsigned kind, uint8_t *out, unsigned length) {
    uint8_t h[16];
    transfer(fd, h, sizeof h, 0);
    if (u64(h + 8) != ordinal) fail("frame ordinal", ordinal);
    if (u32(h) == 4 && u32(h + 4) == (1u | (10u << 16))) {
        uint8_t reason[4];
        transfer(fd, reason, 4, 0);
        fail("runtime infrastructure error", u32(reason));
    }
    if (u32(h + 4) != (1u | (kind << 16))) fail("frame version/kind", u32(h + 4));
    if (u32(h) != length) fail("frame length", u32(h));
    transfer(fd, out, length, 0);
}

static void allocation(int fd, int success) {
    uint8_t request[24];
    frame(fd, 2, 3, request, sizeof request);
    /* First allocation, infallible Box, extent one. */
    if (u64(request) || u32(request + 8) || u32(request + 12) || u64(request + 16) != 1)
        fail("Box request", 0);
    uint8_t response[16 + 16] = {0};
    put32(response, 16);
    put32(response + 4, 1u | (4u << 16));
    put64(response + 8, 2);
    put32(response + 24, success);
    transfer(fd, response, sizeof response, 1);
}

static void run(int listener, const char *port) {
    const enum worker worker = cases[test].worker;
    const char *path = paths[worker];
    uint8_t nonce[16];
    char hex[33];
    for (unsigned i = 0; i < 16; ++i) {
        nonce[i] = (uint8_t)(test * 16 + i + 1);
        snprintf(hex + 2 * i, 3, "%02x", (unsigned)nonce[i]);
    }
    pid_t child = fork();
    CHECK(child);
    if (child == 0) {
        execl(path, path, port, hex, (char *)NULL);
        dprintf(1, "ANVL ARM64 FAIL: exec %s (%d)\n", path, errno);
        _exit(127);
    }
    int fd = accept(listener, NULL, NULL);
    CHECK(fd);
    uint8_t hello[52];
    frame(fd, 0, 1, hello, sizeof hello);
    if (u32(hello) != 1 || memcmp(hello + 36, nonce, 16)) fail("HELLO", 0);
    const uint8_t *contract = hello + 4;
    if (!memcmp(contract, (uint8_t[32]){0}, 32)) fail("empty contract", 0);
    if (!memcmp(contracts[worker], (uint8_t[32]){0}, 32)) memcpy(contracts[worker], contract, 32);
    for (unsigned i = 0; i < WORKERS; ++i)
        if ((i == worker) != (memcmp(contract, contracts[i], 32) == 0))
            fail("program contract identity", i);

    /* START echoes ordinal zero. Scalar argument high halves remain zero. */
    uint8_t request[16 + 72 + 5 * 16] = {0};
    unsigned count = cases[test].count;
    put32(request, 72 + count * 16);
    put32(request + 4, 1u | (2u << 16));
    uint8_t *body = request + 16;
    put32(body + 4, count);
    put32(body + 8, 1);
    for (unsigned i = 0; i < 6; i++) put64(body + 16 + i * 8, 1048576);
    put32(body + 64, 256);
    for (unsigned i = 0; i < count; i++) put64(body + 72 + i * 16, cases[test].args[i]);
    transfer(fd, request, 16 + 72 + count * 16, 1);

    uint8_t ready[12], result[32];
    frame(fd, 1, 11, ready, sizeof ready);
    if (u32(ready) != 1 || u32(ready + 4) != 2 || u32(ready + 8) != 31)
        fail("Linux sandbox admission", 0);
    const enum outcome outcome = cases[test].outcome;
    int expected_exit = 0;
    if (outcome == WIDE || outcome == DENIED) allocation(fd, outcome == WIDE);
    if (outcome == OVERFLOW) {
        /* The input addition must panic before requesting any storage. */
        frame(fd, 2, 8, result, 32);
        if (u32(result + 16) != 1 || u64(result + 20) || u32(result + 28))
            fail("overflow panic", 0);
        expected_exit = 101;
    } else if (outcome == DENIED) {
        frame(fd, 3, 9, result, 12);
        if (u32(result + 8) != 1) fail("out of memory", 0);
        expected_exit = 102;
    } else {
        frame(fd, outcome == WIDE ? 3 : 2, 7, result, 28);
        if (u32(result + 8) != (outcome == WIDE ? 128 : 8) ||
            u64(result + 20) != (outcome == WIDE) || u64(result + 12) != cases[test].answer)
            fail("scalar return value", (int)u64(result + 12));
    }
    if (u64(result) > UINT64_C(120000000000)) fail("elapsed bound", 0);
    uint8_t extra;
    if (recv(fd, &extra, 1, 0) != 0) fail("missing EOF", 0);
    CHECK(close(fd));
    int status;
    CHECK(waitpid(child, &status, 0));
    if (!WIFEXITED(status) || WEXITSTATUS(status) != expected_exit) fail("worker status", status);
    dprintf(1, "ANVL ARM64 case %u %s (sandbox 1/2/31, exit %d)\n", test + 1, path, expected_exit);
}

int main(int argc, char **argv) {
    if (getpid() != 1 || argc != 2 || strcmp(argv[1], "anvl-test-guest")) return 125;
    signal(SIGALRM, timeout);
    alarm(60);
    int listener = socket(AF_INET, SOCK_STREAM | SOCK_CLOEXEC, IPPROTO_TCP);
    CHECK(listener);
    struct ifreq lo = { .ifr_name = "lo" };
    CHECK(ioctl(listener, SIOCGIFFLAGS, &lo));
    lo.ifr_flags |= IFF_UP;
    CHECK(ioctl(listener, SIOCSIFFLAGS, &lo));
    struct sockaddr_in addr = {.sin_family = AF_INET, .sin_addr.s_addr = htonl(INADDR_LOOPBACK)};
    CHECK(bind(listener, (struct sockaddr *)&addr, sizeof addr));
    CHECK(listen(listener, 1));
    socklen_t len = sizeof addr;
    CHECK(getsockname(listener, (struct sockaddr *)&addr, &len));
    char port[6];
    snprintf(port, sizeof port, "%u", (unsigned)ntohs(addr.sin_port));
    for (test = 0; test < sizeof cases / sizeof cases[0]; ++test) run(listener, port);
    CHECK(close(listener));
    dprintf(1, "ANVL ARM64 PASS %u\n", test);
    poweroff();
}
