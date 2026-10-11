/* Test-only batched fill driver; qualification and timing are separate. */
typedef unsigned long long u64;
_Static_assert(sizeof(u64) == 8 && sizeof(long) == 8 && __CHAR_BIT__ == 8, "private benchmark ABI");
enum { CAPACITY = 1179648 };
static unsigned char buffers[2][CAPACITY + 64];
extern void *memset(void *, int, u64);

void anvl_entry_v1(u64 out[3], u64 scenario, u64 iterations, u64 rotate) {
    static const u64 lengths[9] = {0,16,16,256,256,264,264,4096,CAPACITY};
    static const unsigned char values[9] = {7,0,7,0,7,7,0,7,0};
    static const u64 offsets[9] = {0,0,63,0,7,0,63,7,0};
    static const u64 mixed_lengths[3] = {16,256,264};
    static const unsigned char mixed_values[3] = {0,7,7};
    static const u64 mixed_offsets[3] = {0,7,63};
    out[0] = 2; out[1] = 0; out[2] = 0;
    if (scenario > 9 || iterations > 8388608 || rotate > 1) return;
    /* Volatile initialization cannot secretly use the candidate fill itself. */
    volatile unsigned char *initial = (volatile unsigned char *)buffers;
    for (u64 i = 0; i < sizeof(buffers); ++i) initial[i] = 0xA7;
    u64 sum = 0;
    for (u64 i = 0; i < iterations; ++i) {
        u64 index = i % 3;
        u64 length = scenario == 9 ? mixed_lengths[index] : lengths[scenario];
        unsigned char value = scenario == 9 ? mixed_values[index] : values[scenario];
        u64 offset = scenario == 9 ? mixed_offsets[index] : offsets[scenario];
        unsigned char *destination = buffers[rotate ? i & 1 : 0] + offset;
        void *returned = memset(destination, value, length);
        sum += returned == (void *)destination;
        if (length) sum += destination[0] + destination[length - 1];
    }
    out[0] = 0; out[1] = sum; out[2] = sizeof(buffers);
}
