/* Independent byte/extent oracle; no fill helper is used by its loops. */
typedef unsigned long long u64;
_Static_assert(sizeof(u64) == 8 && sizeof(long) == 8 && __CHAR_BIT__ == 8, "private SysV ABI");
enum { CAPACITY = 1179648 };
static unsigned char ordinary[CAPACITY + 96];
/* The controller verifies the actual ELF mapping, not just this alignment. */
__attribute__((section(".bss.anvl_fill_guard"), aligned(4096)))
static unsigned char destination[CAPACITY];
extern void *anvl_test_fill(void *, u64, u64, u64 *);

void anvl_entry_v1(u64 out[3], u64 length, u64 value, u64 offset) {
    out[0] = 2; out[1] = 0; out[2] = 0;
    if (length > CAPACITY || offset > 65 || (offset == 65 && length != 0)) return;
    if (offset < 64 && length > CAPACITY - offset) return;
    unsigned char *buffer = offset == 64 ? destination : ordinary;
    u64 start = offset == 64 ? CAPACITY - length : 16 + offset;
    u64 low = start > 16 ? start - 16 : 0;
    u64 high = start + length + (offset == 64 ? 0 : 16);
    unsigned char expected_byte = (unsigned char)value;
    unsigned char sentinel = (unsigned char)(expected_byte ^ 0xA7);
    for (u64 i = low; i < high; ++i) buffer[i] = sentinel;
    void *target = offset == 65 ? (void *)0 : (void *)(buffer + start);
    u64 abi = 0;
    void *returned = anvl_test_fill(target, value, length, &abi);
    u64 errors = returned != target ? 4 : 0;
    if (abi & 127) errors |= 8;
    if (abi & 1024) errors |= 16;
    for (u64 i = low; i < high; ++i) {
        unsigned char expected = i >= start && i < start + length ? expected_byte : sentinel;
        if (buffer[i] != expected) errors |= 1;
    }
    out[0] = 0; out[1] = errors;
}
