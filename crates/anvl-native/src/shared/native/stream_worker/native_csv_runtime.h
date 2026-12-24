/* Private, single-shot Windows stream runtime, included after the
   verified aggregate descriptors. Generated csv_meter_compact.h contains
   csv_events[][6] and ordered csv_indices[] into that dictionary.
   Occurrence-indexed shadow/self data correct recursive locals; group-indexed slow
   flags forbid aggregated or inline debits for the recursive function. */
#if !defined(_WIN64) || !defined(__x86_64__) || defined(ANVL_RT_TESTING) || defined(ANVL_MINIMAL_WORKER)
#error Private streaming requires the full Windows x64 AppContainer runtime
#endif
#include "csv_meter_compact.h"

#define CSV_LEN(array) (sizeof(array) / sizeof((array)[0]))
_Static_assert(sizeof(csv_events[0]) == 48, "event width");
_Static_assert(CSV_LEN(csv_events) > 0 && CSV_LEN(csv_events) <= CSV_LEN(csv_indices), "dictionary");
_Static_assert(CSV_LEN(csv_indices) <= UINT32_MAX && sizeof(csv_indices[0]) == 4, "event indices");
_Static_assert(CSV_LEN(csv_offsets) >= 2 && sizeof(csv_offsets[0]) == 4, "group offsets");
_Static_assert(CSV_LEN(csv_shadow) == CSV_LEN(csv_indices) && sizeof(csv_shadow[0]) == 4, "shadow rows");
_Static_assert(CSV_LEN(csv_self) == CSV_LEN(csv_indices) && sizeof(csv_self[0]) == 1, "self-enter rows");
_Static_assert(CSV_LEN(csv_slow) == CSV_LEN(csv_offsets) - 1 && sizeof(csv_slow[0]) == 1, "slow groups");

enum { CSV_FRAMES = 16384, CSV_STACK = 65536, CSV_CHUNK = 4096 };
struct { uint32_t cont, locals; } csv_base[CSV_FRAMES + 1];
uint32_t csv_level, csv_max_level;
static uint8_t csv_recursive[CSV_FRAMES + 1] = {0};
static uint64_t csv_calls;
enum { CSV_TRANSITION_LIMIT = 16000000 };
/* Shared with the private inline meter. Remaining lanes: transitions,
   elements, bytes, zero. High and active lanes: cont, locals, zero, zero. */
_Alignas(16) __m128i csv_left = {0};
_Alignas(16) __m128i csv_high = {0};
_Alignas(16) __m128i csv_active = {0};
static __m128i csv_frame_base(uint32_t level) {
    return _mm_setr_epi32((int)csv_base[level].cont, (int)csv_base[level].locals, 0, 0);
}
#define csv_transitions (CSV_TRANSITION_LIMIT - (uint32_t)_mm_cvtsi128_si32(csv_left))

static void csv_metrics(unsigned char *p) {
    put64(p, csv_transitions);
    put64(p + 8, value_limit_elements - (uint32_t)_mm_extract_epi32(csv_left, 1));
    put64(p + 16, value_limit_bytes - (uint32_t)_mm_extract_epi32(csv_left, 2));
    put64(p + 24, (uint32_t)_mm_cvtsi128_si32(csv_high));
    put64(p + 32, (uint32_t)_mm_extract_epi32(csv_high, 1));
    put64(p + 40, csv_max_level);
}

static _Noreturn void csv_stop(uint32_t cause) {
    put32(report, cause);
    csv_metrics(report + 4);
    send_report(52, 13);
    finish(125);
}

/* One indivisible charge, including when only the byte debit fails. */
static void csv_charge(uint64_t elements, uint64_t bytes) {
    /* Check full-width arguments before narrowing, including live lengths. */
    if (elements > (uint32_t)_mm_extract_epi32(csv_left, 1)) csv_stop(2);
    if (bytes > (uint32_t)_mm_extract_epi32(csv_left, 2)) csv_stop(3);
    csv_left = _mm_sub_epi32(csv_left, _mm_setr_epi32(0, (int)elements, (int)bytes, 0));
}

/* Ordered Shape event. The verified site supplies a live text byte length
   or a zero-extended tag. The stream response itself is charged separately. */
void anvl_shape(uint64_t kind, uint64_t x) {
    if (kind == 1) {
        csv_charge(1, x);
    } else if (kind == 2 && x <= 1) { /* Option<char>: Some, None */
        csv_charge(x == 0 ? 2 : 1, x == 0 ? 4 : 0);
    } else if (kind == 3 && x <= 1) { /* WriteResult: Accepted, Failed */
        csv_charge(2, x == 0 ? 4 : 0);
    } else {
        infrastructure(51);
    }
}

/* After csv_check_meter all deltas are nonnegative and all offsets bounded.
   Only a final enter or an initial exit leaves a single base for all
   regular events. All other frame patterns require ordered replay. */
enum { CSV_PLAIN, CSV_ENTER, CSV_EXIT, CSV_REPLAY };
struct csv_sum {
    uint64_t elements, bytes;
    uint32_t transitions, cont, locals;
    int kind, frame_cont, frame_locals;
};
struct csv_group { __m128i debit, peak; };
_Static_assert(sizeof(struct csv_group) == 32, "CSV group storage");
static struct csv_group csv_groups[CSV_LEN(csv_offsets) - 1];

static void csv_prepare_groups(void) {
    for (size_t group = 0; group < CSV_LEN(csv_groups); ++group) {
        struct csv_sum sum = {0};
        uint32_t end = csv_offsets[group + 1];
        if (csv_slow[group] || csv_offsets[group] == end) sum.kind = CSV_REPLAY;
        for (uint32_t i = csv_offsets[group]; i < end && sum.kind != CSV_REPLAY; ++i) {
            const int64_t *e = csv_events[csv_indices[i]];
            if (e[5]) {
                if (sum.kind != CSV_PLAIN ||
                    (e[5] == CSV_ENTER && i != end - 1) ||
                    (e[5] == CSV_EXIT && i != csv_offsets[group])) {
                    sum.kind = CSV_REPLAY;
                    break;
                }
                sum.kind = (int)e[5];
                sum.frame_cont = (int)e[3];
                sum.frame_locals = (int)e[4];
                continue;
            }
            /* Check against the actual ceilings before adding. A group too
               large even from zero must stop at its first failing event. */
            if ((uint32_t)e[0] > CSV_TRANSITION_LIMIT - sum.transitions ||
                (uint64_t)e[1] > value_limit_elements - sum.elements ||
                (uint64_t)e[2] > value_limit_bytes - sum.bytes) {
                sum.kind = CSV_REPLAY;
                break;
            }
            sum.transitions += (uint32_t)e[0];
            sum.elements += (uint64_t)e[1];
            sum.bytes += (uint64_t)e[2];
            if ((uint32_t)e[3] > sum.cont) sum.cont = (uint32_t)e[3];
            if ((uint32_t)e[4] > sum.locals) sum.locals = (uint32_t)e[4];
        }
        /* Debit lane 3 routes nonplain groups off the ordinary fast path.
           The upper peak lanes hold the frame event's own relative offsets. */
        csv_groups[group].debit = _mm_setr_epi32((int)sum.transitions, (int)sum.elements,
                                               (int)sum.bytes, sum.kind);
        csv_groups[group].peak = _mm_setr_epi32((int)sum.cont, (int)sum.locals,
                                              sum.frame_cont, sum.frame_locals);
    }
}

/* Root frame is not a call. Relative high waters include the function's
   CallScope. Enter offsets exclude the callee's own CallScope and parameters.
   Exit events still describe the outgoing frame. */
static __attribute__((noinline)) void csv_ordered(uint64_t group) {
    uint32_t end = csv_offsets[group + 1];
    for (uint32_t i = csv_offsets[group]; i < end; ++i) {
        const int64_t *e = csv_events[csv_indices[i]];
        uint32_t cont = csv_base[csv_level].cont + (uint32_t)e[3];
        uint32_t locals = csv_base[csv_level].locals +
            ((uint32_t)e[4] - (csv_recursive[csv_level] ? csv_shadow[i] : 0));
        /* No wire cause encodes a violated frame, continuation, local or
           value-depth proof. The verified graph must fit these bounds. */
        if (e[5] == 1 && csv_level == CSV_FRAMES) infrastructure(52);
        if (locals > CSV_STACK || cont > CSV_STACK) infrastructure(52);
        if (e[5] == 1) {
            if (cont == CSV_STACK) infrastructure(52);
            csv_recursive[++csv_level] = csv_self[i];
            csv_base[csv_level].cont = cont;
            csv_base[csv_level].locals = locals;
            csv_active = csv_frame_base(csv_level);
            if (csv_level > csv_max_level) csv_max_level = csv_level;
            ++cont;
        }
        csv_high = _mm_max_epi32(csv_high, _mm_setr_epi32((int)cont, (int)locals, 0, 0));
        if (e[5] == 2) {
            if (!csv_level) infrastructure(52);
            --csv_level;
            csv_active = csv_frame_base(csv_level);
        } else if (e[0]) {
            if (!_mm_cvtsi128_si32(csv_left)) csv_stop(1);
            csv_left = _mm_sub_epi32(csv_left, _mm_cvtsi32_si128(1));
        } else if (e[5] == 0) {
            csv_charge((uint64_t)e[1], (uint64_t)e[2]);
        }
    }
}

/* Only proven insufficient inline debits may use this entry. */
_Noreturn void anvl_tick_cold(uint64_t group) {
    if (group >= CSV_LEN(csv_groups) || csv_slow[group] || csv_recursive[csv_level])
        infrastructure(51);
    csv_ordered(group);
    infrastructure(51);
}

static int csv_frame_tick(const struct csv_group *sum, __m128i left) {
    int kind = _mm_extract_epi32(sum->debit, 3);
    if (kind != CSV_ENTER && kind != CSV_EXIT) return 0;
    int enter = kind == CSV_ENTER;
    if (enter ? csv_level == CSV_FRAMES : csv_level == 0) return 0;

    /* The frame event always uses the outgoing base. Only the observed
       enter peak includes CallScope; the new base must exclude it. */
    __m128i edge = _mm_add_epi32(csv_active, _mm_srli_si128(sum->peak, 8));
    __m128i base = enter ? csv_active : csv_frame_base(csv_level - 1);
    __m128i regular = _mm_add_epi32(base, _mm_unpacklo_epi64(sum->peak, _mm_setzero_si128()));
    __m128i peak = _mm_max_epi32(regular, _mm_add_epi32(edge, _mm_cvtsi32_si128(enter)));
    __m128i room = _mm_sub_epi32(_mm_set1_epi32(CSV_STACK), peak);
    left = _mm_insert_epi32(left, 0, 3);
    if (_mm_movemask_ps(_mm_castsi128_ps(_mm_or_si128(left, room)))) return 0;

    if (enter) {
        csv_recursive[++csv_level] = 0;
        csv_base[csv_level].cont = (uint32_t)_mm_cvtsi128_si32(edge);
        csv_base[csv_level].locals = (uint32_t)_mm_extract_epi32(edge, 1);
        if (csv_level > csv_max_level) csv_max_level = csv_level;
        csv_active = edge;
    } else {
        --csv_level;
        csv_active = base;
    }
    csv_high = _mm_max_epi32(csv_high, peak);
    csv_left = left;
    return 1;
}

void anvl_tick(uint64_t group) {
    if (group >= CSV_LEN(csv_groups)) infrastructure(51);
    if (csv_slow[group]) {
        csv_ordered(group);
        return;
    }
    if (csv_recursive[csv_level]) infrastructure(51);
    const struct csv_group *sum = &csv_groups[group];
    __m128i peak = _mm_add_epi32(csv_active, sum->peak);
    __m128i room = _mm_sub_epi32(_mm_set1_epi32(CSV_STACK), peak);
    __m128i left = _mm_sub_epi32(csv_left, sum->debit);
    /* All debit differences fit [-2^30,2^30], stack room [-65536,65536].
       A negative sentinel selects the frame check or ordered replay. */
    if (_mm_movemask_ps(_mm_castsi128_ps(_mm_or_si128(left, room)))) {
        if (!csv_frame_tick(sum, left)) csv_ordered(group);
        return;
    }
    csv_left = left;
    csv_high = _mm_max_epi32(csv_high, peak);
}

static void csv_check_meter(void) {
    if (csv_offsets[0] || csv_offsets[CSV_LEN(csv_offsets) - 1] != CSV_LEN(csv_indices))
        infrastructure(51);
    for (size_t i = 1; i < CSV_LEN(csv_offsets); ++i)
        if (csv_offsets[i] < csv_offsets[i - 1]) infrastructure(51);
    for (size_t group = 0; group < CSV_LEN(csv_slow); ++group) {
        if (csv_slow[group] > 1) infrastructure(51);
        for (uint32_t i = csv_offsets[group]; i < csv_offsets[group + 1]; ++i)
            if (csv_self[i] && !csv_slow[group]) infrastructure(51);
    }
    for (size_t i = 0; i < CSV_LEN(csv_indices); ++i) {
        if (csv_indices[i] >= CSV_LEN(csv_events)) infrastructure(51);
        const int64_t *e = csv_events[csv_indices[i]];
        if (e[0] < 0 || e[0] > 1 || e[1] < 0 || e[2] < 0 ||
            e[3] < 0 || e[3] > CSV_STACK || e[4] < 0 || e[4] > CSV_STACK ||
            e[5] < 0 || e[5] > 2 || (e[0] && (e[1] || e[2])) ||
            (e[5] && (e[0] || e[1] || e[2])) ||
            csv_shadow[i] > (uint32_t)e[4] || csv_self[i] > 1 ||
            (csv_self[i] && e[5] != 1)) infrastructure(51);
    }
}

/* Check the concrete layouts, not just the tag names. The compiler separately
   authenticates nominal identity and the destination at each call site. */
static const struct anvl_native_type *csv_layout(uint64_t id) {
    uint64_t index = id ^ UINT64_C(0x80000000);
    return index < anvl_native_type_count ? &anvl_native_types[index] : NULL;
}

static int csv_failure_type(uint64_t id) {
    const struct anvl_native_type *v = csv_layout(id);
    if (!v || v->kind != 3 || v->alignment != 4 || v->size != 4 || v->b != 3)
        return 0;
    const struct anvl_native_field *f = &anvl_native_fields[v->a];
    return f[0].type == UINT64_MAX && f[1].type == UINT64_MAX && f[2].type == UINT64_MAX;
}

static int csv_data_type(uint64_t id) {
    const struct anvl_native_type *tuple = csv_layout(id);
    if (!tuple || tuple->kind != 1 || tuple->alignment != 4 ||
        tuple->size != 4100 || tuple->b != 2) return 0;
    const struct anvl_native_field *f = &anvl_native_fields[tuple->a];
    const struct anvl_native_type *a = csv_layout(f[1].type);
    return f[0].type == 32 && !f[0].offset && f[1].offset == 4 &&
           a && a->kind == 4 && a->alignment == 1 && a->size == CSV_CHUNK &&
           a->a == 8 && a->b == CSV_CHUNK && a->c == 1;
}

/* The closed CSV layouts are acyclic and child-first. Bound every static
   shape before execution. Reuse the idle frame as depth-minus-one scratch. */
static unsigned csv_child_depth(uint64_t id, uint64_t parent) {
    if (id == UINT64_MAX) return 0;
    if (id < UINT64_C(0x80000000)) {
        (void)scalar_bytes(id);
        return 1;
    }
    uint64_t index = id ^ UINT64_C(0x80000000);
    if (index >= parent) infrastructure(53);
    return 1u + report[index];
}

static uint64_t csv_child_size(uint64_t id, uint64_t parent) {
    if (id == UINT64_MAX) return 0;
    if (id < UINT64_C(0x80000000)) return scalar_bytes(id);
    uint64_t index = id ^ UINT64_C(0x80000000);
    if (index >= parent) infrastructure(53);
    return anvl_native_types[index].size;
}

static void csv_check_layouts(void) {
    if (anvl_native_type_count > 20u + CSV_CHUNK ||
        anvl_native_type_count > sizeof report_frame - FRAME_HEADER) infrastructure(53);
    unsigned found = 0;
    for (uint64_t i = 0; i < anvl_native_type_count; ++i) {
        const struct anvl_native_type *t = &anvl_native_types[i];
        unsigned deepest = 0;
        if (!t->alignment || (t->alignment & (t->alignment - 1)) ||
            t->size % t->alignment) infrastructure(53);
        if (t->kind >= 1 && t->kind <= 3) {
            if (t->a > anvl_native_field_count || t->b > anvl_native_field_count - t->a)
                infrastructure(53);
            for (uint64_t j = 0; j < t->b; ++j) {
                const struct anvl_native_field *field = &anvl_native_fields[t->a + j];
                if (field->type == UINT64_MAX && t->kind != 3) infrastructure(53);
                unsigned d = csv_child_depth(field->type, i);
                if (field->offset > t->size ||
                    csv_child_size(field->type, i) > t->size - field->offset)
                    infrastructure(53);
                if (d > deepest) deepest = d;
            }
        } else if (t->kind == 4) {
            if (t->a == UINT64_MAX) infrastructure(53);
            deepest = csv_child_depth(t->a, i);
            if (csv_child_size(t->a, i) > t->c ||
                (t->b && t->c > t->size / t->b)) infrastructure(53);
        } else if (t->kind == 5) {
            if (t->size != 24 || t->alignment != 8 || t->b)
                infrastructure(53);
        } else if (t->kind == 7) {
            if (t->size != 8 || t->alignment != 8 || t->b)
                infrastructure(53);
        } else infrastructure(53);
        if (deepest >= value_limit_depth) infrastructure(53);
        report[i] = (unsigned char)deepest;
        if (t->kind != 3 || t->alignment != 4 || (t->b != 2 && t->b != 3)) continue;
        const struct anvl_native_field *f = &anvl_native_fields[t->a];
        if (f[0].offset != 4 || f[1].offset != 4) continue;
        if (t->size == 4104 && t->b == 3 && f[2].offset == 4 &&
            f[1].type == UINT64_MAX && csv_failure_type(f[2].type) &&
            csv_data_type(f[0].type)) found |= 1;
        if (t->size == 8 && t->b == 2 && csv_failure_type(f[1].type)) {
            if (f[0].type == 32) found |= 2;
            if (f[0].type == UINT64_MAX) found |= 4;
        }
    }
    if (found != 7) infrastructure(53);
}

static void csv_init(const unsigned char *start) {
    if (get64(start + 16) != 65536 || get64(start + 24) != 65536 ||
        get64(start + 32) != 65536 || value_limit_bytes != 1073741824 ||
        owned_limit != 65536 || value_limit_elements != 768000000 ||
        value_limit_depth != 256) infrastructure(4);
    csv_left = _mm_setr_epi32(CSV_TRANSITION_LIMIT, (int)value_limit_elements,
                              (int)value_limit_bytes, 0);
    csv_high = _mm_setr_epi32(1, 0, 0, 0);
    csv_active = _mm_setzero_si128();
    csv_check_meter();
    csv_prepare_groups();
    csv_check_layouts();
}

/* The sealed compiler result supplies exact original SSA site/op pairs. */
#include "stream_sites.h"

static int csv_site(uint64_t site, uint64_t op) {
    for (size_t i = 0; i < CSV_LEN(stream_sites); ++i)
        if (stream_sites[i].site == site) return stream_sites[i].op == op;
    return 0;
}

void anvl_stream(uint64_t site, uint64_t op, uint64_t a, const unsigned char *data,
                 uint64_t used, unsigned char *result) {
    if (!result || !csv_site(site, op) || !a || a > (op == 1 ? CSV_CHUNK : 2) ||
        (op == 2 ? (!data || !used || used > CSV_CHUNK) : (data || used)))
        infrastructure(54);
    /* HostRequests precedes TraceEvents. Both ceilings are 65536 here. */
    if (csv_calls == 65536) csv_stop(5);
    put64(report, site);
    put32(report + 8, (uint32_t)op);
    put32(report + 12, (uint32_t)a);
    put32(report + 16, (uint32_t)used);
    if (op == 2) memcpy(report + 20, data, CSV_CHUNK);
    send_report(20 + (op == 2 ? CSV_CHUNK : 0), HOST_REQUEST);

    uint32_t length = response(HOST_RESPONSE);
    uint32_t reply = get32(report), tag = get32(report + 4), count = get32(report + 8);
    if (reply == 0 && length == 12 && count == 0 && (tag == 4 || tag == 5))
        csv_stop(tag);
    if (reply != op || length != (op == 1 && tag == 0 ? 12 + CSV_CHUNK : 12))
        infrastructure(55);
    uint64_t elements = 1, bytes = 0;
    if (op == 1 && tag == 0) {
        if (!count || count > a) infrastructure(55);
        for (uint32_t i = count; i < CSV_CHUNK; ++i)
            if (report[12 + i]) infrastructure(55);
        /* Data variant, payload tuple, used, array, and all 4096 leaves. */
        elements = 4 + CSV_CHUNK;
        bytes = 4 + CSV_CHUNK;
    } else if (op == 2 && tag == 0) {
        if (!count || count > used) infrastructure(55);
        elements = 2;
        bytes = 4;
    } else if ((op == 1 && tag == 1) || (op == 3 && tag == 0)) {
        if (count) infrastructure(55);
    } else if (tag == (op == 1 ? 2u : 1u) && count <= 2) {
        elements = 2; /* Failed plus the nested unit error variant. */
    } else infrastructure(55);

    ++csv_calls;
    csv_charge(elements, bytes);
    put32(result, tag);
    put32(result + 4, count);
    if (op == 1) {
        if (!tag) memcpy(result + 8, report + 12, CSV_CHUNK);
        else memset(result + 8, 0, CSV_CHUNK);
    }
}
