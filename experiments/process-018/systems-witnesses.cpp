// Research-only C++20 witnesses; not ANVL production behavior or a benchmark.
#ifdef QUOTA_PROBE
constexpr int sum_five() {
    int result = 0;
    for (int i = 1; i <= 5; ++i) result += i;
    return result;
}
static_assert(sum_five() == 15);
#else
#include <array>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <exception>
#include <initializer_list>
#include <memory>
#include <utility>

std::array<int, 32> events{};
std::size_t used = 0;

void record(int event) noexcept {
    if (used == events.size()) std::_Exit(90);
    events[used++] = event;
}

void expect(const char* name, std::initializer_list<int> wanted) {
    bool equal = used == wanted.size();
    std::size_t index = 0;
    for (const int value : wanted) {
        if (index >= used || events[index] != value) equal = false;
        ++index;
    }
    std::printf("%s %s:", equal ? "PASS" : "FAIL", name);
    for (std::size_t i = 0; i < used; ++i) std::printf(" %d", events[i]);
    std::putchar('\n');
    if (!equal) std::exit(1);
    used = 0;
}

struct Guard {
    int id;
    explicit Guard(int value) : id(value) { record(id); }
    Guard(const Guard&) = delete;
    Guard& operator=(const Guard&) = delete;
    ~Guard() noexcept {
#ifdef FAULT_SKIP_SECOND
        if (id == 2) return;
#endif
        record(-id);
    }
};

struct Broken {
    Guard member{2};
    Broken() { record(3); throw 7; }
    ~Broken() noexcept { record(-9); }
};

struct ThrowOnDrop {
    ~ThrowOnDrop() noexcept(false) { throw 2; }
};

int main(int argc, char** argv) {
    if (argc == 2 && std::strcmp(argv[1], "terminate") == 0) {
        std::set_terminate([] {
            std::fputs("EXPECTED terminate handler\n", stderr);
            std::fflush(stderr);
            std::_Exit(77); // Defined local exit; no abort/core dump.
        });
        try {
            ThrowOnDrop guard;
            throw 1;
        } catch (...) {
            std::fputs("FAIL outer handler caught double exception\n", stderr);
            return 2;
        }
    }
    if (argc != 1) return 3;

    { Guard first{1}; Guard second{2}; }
    expect("reverse-completion", {1, 2, -2, -1});

    try { Guard outer{1}; Broken broken; }
    catch (int error) {
        if (error != 7) return 4;
        record(8);
    }
    expect("partial-construction", {1, 2, 3, -2, -1, 8});

    {
        auto original = std::make_unique<Guard>(1);
        auto owner = std::move(original);
        if (original || !owner) return 5;
    }
    expect("unique-owner-transfer", {1, -1});

    int state = 0;
    try { Guard guard{1}; state = 7; throw 1; }
    catch (int error) { if (error != 1) return 6; }
    if (state != 7) return 7;
    expect("cleanup-without-rollback", {1, -1});
    std::puts("PASS state-after-failure: 7");
}
#endif
