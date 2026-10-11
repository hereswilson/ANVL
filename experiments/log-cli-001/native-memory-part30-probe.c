/* Independent byte/extent oracle, not an ANVL feature or a memory API. */
typedef unsigned long long u64;
_Static_assert(sizeof(u64) == 8 && sizeof(long) == 8 && __CHAR_BIT__ == 8, "private SysV ABI");
enum { CAPACITY = 1179648 };
static unsigned char destination[CAPACITY + 64];
/* This section must end at the last mapped ELF page. The controller verifies
   actual program headers/symbols; alignment alone is not a guard claim. */
__attribute__((section(".bss.anvl_source_guard"), aligned(4096)))
static unsigned char source[CAPACITY];
extern void *anvl_test_copy(void *, const void *, u64, u64 *);

static unsigned char expected_byte(u64 index) {
    return (unsigned char)(index * 37 + 11);
}

void anvl_entry_v1(u64 out[3], u64 length, u64 offset, u64 mode) {
    out[0] = 2; out[1] = 0; out[2] = 0;
    if (length > CAPACITY || offset > 7 || mode > 3 || (mode == 3 && length != 0)) return;
    if (mode != 2 && length > CAPACITY - offset) return;
    u64 source_start = mode == 2 ? CAPACITY - length : offset;
    u64 destination_start = 16 + (offset * 3) % 8;
    u64 low = source_start > 16 ? source_start - 16 : 0;
    u64 high = source_start + length + 16;
    if (high > CAPACITY) high = CAPACITY;
    for (u64 i = low; i < high; ++i) source[i] = expected_byte(i);
    for (u64 i = 0; i < destination_start + length + 16; ++i) destination[i] = 0xA7;
    void *target = mode == 1 ? (void *)(source + source_start) : (void *)(destination + destination_start);
    const void *input = source + source_start;
    if (mode == 3) { target = (void *)0; input = (void *)0; }
    u64 abi = 0;
    void *returned = anvl_test_copy(target, input, length, &abi);
    u64 errors = returned != target ? 4 : 0;
    if (abi & 127) errors |= 8;
    if (abi & 1024) errors |= 16;
    for (u64 i = low; i < high; ++i) if (source[i] != expected_byte(i)) errors |= 2;
    if (mode == 0 || mode == 2) {
        for (u64 i = 0; i < destination_start + length + 16; ++i) {
            unsigned char expected = (i >= destination_start && i < destination_start + length)
                ? expected_byte(source_start + i - destination_start) : 0xA7;
            if (destination[i] != expected) errors |= 1;
        }
    }
    out[0] = 0; out[1] = errors;
}
