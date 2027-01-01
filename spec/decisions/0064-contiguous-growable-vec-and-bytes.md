# Decision 0064: built-in contiguous growable `Vec<T>` and byte buffers

- Status: accepted; awaiting implementation
- Date: 2026-12-30
- Owner: Wilson (hereswilson)
- Changes: OWN-001, ACC-002, ACC-003, ALC-001, ALC-002, ALC-004, ARR-001, OP-003, PRE-001, and the prelude.
- Scope: built-in affine `Vec<T>` and contiguous byte/text interop. No first-class slices, iterators, references, custom allocators, or `inout` through `Box<T>`.

Owner approval: on 2026-12-30, choosing between mutable `inout unbox(b)` projections and a built-in contiguous growable collection, Wilson approved a built-in contiguous growable `Vec<T>` / byte buffer so ANVL programs do not have to emulate dynamic arrays with boxed binary trees or oversized fixed stack arrays.

## Contract

### Prelude type and byte buffers

1. `Vec<T>` is a built-in opaque nominal type in `spec/prelude.json` (`kind: "opaque"`, generic arity `1`). It is always affine (`copy: "never"`), even when `T` is `Copy` (OWN-001).
2. A growable byte buffer is `Vec<u8>`. There is no separate built-in byte-buffer type. Arbitrary bytes remain distinct from validated UTF-8 `text` (PORT-005), with explicit conversion functions below.

### Core operations and effects

```text
vec::new<T>() -> Vec<T> !{}
vec::with_capacity<T>(cap: usize) -> Vec<T> !{alloc}
vec::try_with_capacity<T>(cap: usize) -> Result<Vec<T>, AllocError> !{alloc}
vec::len<T>(v: Vec<T>) -> usize !{}
vec::capacity<T>(v: Vec<T>) -> usize !{}
vec::push<T>(inout v: Vec<T>, take item: T) !{alloc}
vec::try_push<T>(inout v: Vec<T>, take item: T) -> Result<unit, AllocError> !{alloc}
vec::pop<T>(inout v: Vec<T>) -> Option<T> !{}
vec::reserve<T>(inout v: Vec<T>, additional: usize) !{alloc}
vec::try_reserve<T>(inout v: Vec<T>, additional: usize) -> Result<unit, AllocError> !{alloc}
vec::clear<T>(inout v: Vec<T>) !{}
vec::swap<T>(inout v: Vec<T>, a: usize, b: usize) !{panic}

text::to_bytes(value: text) -> Vec<u8> !{alloc}
text::try_to_bytes(value: text) -> Result<Vec<u8>, AllocError> !{alloc}
text::from_utf8(bytes: Vec<u8>) -> Result<text, usize> !{alloc}
text::try_from_utf8(bytes: Vec<u8>) -> Result<Result<text, usize>, AllocError> !{alloc}
```

3. `vec::new` produces an empty vector (`len == 0`, `capacity == 0`) and makes no allocation request. `vec::with_capacity(0)` and `vec::try_with_capacity(0)` likewise make no allocation request.
4. `vec::push` and `vec::try_push` append `item` to the end of `v`. When `len == capacity`, the vector grows using the pinned growth rule below before storing `item`. If `try_push` returns `Err(AllocError)`, `v` is unchanged and `item` is dropped, matching `try_box`.
5. `vec::pop` removes and returns the last element as `Option::Some(item)`, or `Option::None` if `v` is empty, without shrinking capacity or requesting memory.
6. `vec::reserve` and `vec::try_reserve` ensure `capacity >= len + additional` using checked `usize` arithmetic. When current capacity is already sufficient, no allocation request occurs.
7. `vec::clear` drops all live elements in reverse index order (`len - 1` down to `0`) and sets `len = 0`, preserving capacity and making no allocation request.
8. `vec::swap` checks `a < len` and `b < len` (panicking `Bounds` if either is out of range) and exchanges `v[a]` and `v[b]` in place without allocating (`a == b` is a no-op once in bounds).
9. `text::to_bytes` copies the UTF-8 bytes of `value` into a fresh `Vec<u8>` of exact length `text::byte_len(value)` (making no allocation request if empty). `text::from_utf8` validates `bytes` as UTF-8: on invalid UTF-8 it returns `Result::Err(offset)` with the first invalid byte index and requests no memory; on valid UTF-8 it allocates one `text` of exact byte length `vec::len(bytes)` (zero requests if empty) and returns `Result::Ok(text)`.
10. Like other allocating prelude functions ([Decision 0061](0061-copy-part-of-a-text.md)), allocating `vec::*` and `text::*` operations cannot be used as function values, in contracts, or in constants.

### Indexing, assignment, and `inout` places

11. `v[i]` extends ARR-001 and [Decision 0025](0025-bounded-second-class-access.md) to `Vec<T>`: designate `v` without reading its contents, check `i` contextually as `usize`, perform a runtime bounds check `i < len` (panicking `Bounds` otherwise), and yield a `Copy` value or a non-escaping `read`/`inout` projection. Because `len` is dynamic, indexing a `Vec<T>` always contributes `!{panic}`.
12. `v[i] = rhs` follows the same evaluation, bounds-check, and replacement order as fixed-array assignment (EXP-002, ARR-001): an out-of-bounds index panics `Bounds` without mutating `v`, and replacing an affine element drops the old element only after the new value succeeds.
13. `inout v[i]` lends element `i` exclusively under ACC-002 and ACC-003. Disjointness follows [Decision 0025](0025-bounded-second-class-access.md): unequal constant indices (such as `inout v[0]` and `inout v[1]`) are statically disjoint while still performing runtime bounds checks; two dynamic indices on the same vector conservatively overlap (O4004 — use `vec::swap` for runtime-index swaps).
14. Moving a single element out of a vector (`take v[i]`) remains rejected (O4006, OWN-004); callers remove elements with `vec::pop` or replace them in place.

### Structural equality and drop order

15. Under OP-003, `Vec<T>` supports `==` and `!=` exactly when `T` is equality-comparable. Comparison checks `len` first and then elements `0 .. len` in index order, stopping at the first unequal element, with no hidden allocation. Capacity is not observable by equality.
16. Under LIFE-002 and LIFE-003, dropping a live `Vec<T>` drops initialized elements in deterministic reverse index order (`len - 1` down to `0`) and then releases its backing buffer once if `capacity > 0`.

### Deterministic growth schedule and allocation accounting

17. To keep differential allocation transcripts identical across Reference, Core SSA, Lowered, WebAssembly, and Native engines (ALC-004, BACKEND-001), capacity growth uses one pinned, type-uniform formula independent of backend or host allocator:
    - When `vec::with_capacity(cap)` or `vec::try_with_capacity(cap)` allocates for `cap > 0`, requested capacity is `cap`.
    - When `vec::push`, `vec::try_push`, `vec::reserve`, or `vec::try_reserve` needs `required > capacity`, requested capacity is `max(4, max(capacity * 2, required))`, computed with checked `usize` arithmetic and checked against the target's element byte stride (`new_cap * stride <= isize::MAX`).
18. Overflowing the checked capacity or byte-size computation produces `AllocError::CapacityOverflow` (fallible) or `ResourceAbort::OutOfMemory` (infallible) before any allocator request is issued (ALC-002).
19. Each allocation or reallocation emits one ordered `VecAlloc` / `VecGrow` transcript entry recording fallibility and the exact logical element count and byte extent (ALC-004). Capacity never shrinks implicitly.

### Representation across engines

20. Reference and Core SSA interpreters model `Vec<T>` as a logical contiguous sequence with tracked `len`, `capacity`, element affinity, and storage identity.
21. Shared native lowering ([Decision 0054](0054-shared-native-lowering.md)) represents `Vec<T>` as three target words `(data_ptr, len, capacity)` with explicit checked element stride, pinned alloc/grow/free helpers, and memory-safety oracle verification in the lowered interpreter. A zero-sized `T` still tracks `len`, `capacity`, and logical allocation identity using an aligned non-null sentinel pointer with no physical free, matching `Box<T>`.
22. WebAssembly lowers `Vec<T>` onto linear memory under the same growth schedule, bounds checks, and drop order.

## Evidence and alternatives

| Choice | Alternative | Reason |
| --- | --- | --- |
| Built-in contiguous `Vec<T>` | Add `inout unbox(b)` and keep `library/vec.anvl` as a boxed binary tree | A boxed tree still pays O(log n) pointer hops and allocations on mutation, poor cache locality, and awkward helper signatures (`vec_get` requiring a copy callback). Contiguous storage gives O(1) indexing, amortized O(1) push, and direct `v[i]` / `inout v[i]` ergonomics without complicating `Box<T>` projections. |
| Byte buffers as `Vec<u8>` | A separate built-in `Bytes` primitive | `Vec<u8>` reuses every rule for indexing, ownership, growth, drop order, and equality while keeping raw bytes distinct from validated UTF-8 `text` (PORT-005). |
| One pinned doubling schedule (`max(4, max(cap * 2, required))`) | Let each backend or host allocator choose capacity | ALC-004 and BACKEND-001 require exact allocation-transcript agreement across Reference, SSA, Lowered, Wasm, and Native. Uniform growth also preserves generic uniformity across `T`. |
| `vec::swap(inout v, a, b)` for runtime-index swaps | Dynamic runtime alias tracking on `inout v[i]` | Preserves zero-overhead static exclusivity ([Decision 0025](0025-bounded-second-class-access.md)) while covering the primary runtime-index mutation pattern. |
| `text::from_utf8` returns `Result<text, usize>` | Panic or return `Option<text>` | PORT-005 requires fallible byte-to-text conversions to return `Result`; returning the first invalid byte offset needs no extra prelude error type. |

## Consequences

Once implemented, built-in `Vec<T>` replaces the boxed-tree `library/vec.anvl` and carry-tree `library/string_builder.anvl` implementations, removes fixed-size stack array ceilings in `examples/bootstrap/`, and supplies the contiguous `Vec<u8>` buffer needed for streaming file and stdio I/O ([Decision 0065](0065-native-release-and-capability-services.md)).

This decision records approved design authority and does not claim implementation. Implementation exit requires updating `spec/prelude.json`, `spec/spec-graph.json`, and all execution engines (Reference, Core SSA, shared native lowering with memory-safety oracle, Cranelift, LLVM, and Wasm), plus differential tests covering indexing, projected `inout`, drop order on panic, `CapacityOverflow` / `OutOfMemory` replay transcripts, and zero-sized element types.
