# Buk: public borrowing facts and incremental checks

Partial documentation review, 2026-12-23. [Buk revision](https://github.com/RtlZeroMemory/Buk/tree/e6e83b7431d1c49beddfce4b589f64f4fb4e74fa/) and [Blood revision](https://github.com/anomalyco/blood/tree/3c32c248338f836c627c5bd558314f4b1ff24e4b/). No execution or performance comparison.
See the [matrix record](../language-matrix/records/buk.json) for the scope of F19 and F32.

## Which changes reach a caller?

Buk distinguishes [shared and exclusive views](https://github.com/RtlZeroMemory/Buk/blob/e6e83b7431d1c49beddfce4b589f64f4fb4e74fa/language/borrowing.md#L38-L41).
Its [normalized public access bound](https://github.com/RtlZeroMemory/Buk/blob/e6e83b7431d1c49beddfce4b589f64f4fb4e74fa/language/borrowing.md#L397-L414)
allows narrower implementation access, not wider access. The [solver design](https://github.com/RtlZeroMemory/Buk/blob/e6e83b7431d1c49beddfce4b589f64f4fb4e74fa/compiler/borrow-solver.md#L85-L99)
records Look, Change, Take, Invalidate and Retain separately from where a view comes from.
The [API comparison](https://github.com/RtlZeroMemory/Buk/blob/e6e83b7431d1c49beddfce4b589f64f4fb4e74fa/compiler/projection-interface.md#L603-L613)
includes access, origins and cleanup.

Blood documents [inferred origins and optional `from`](https://github.com/anomalyco/blood/blob/3c32c248338f836c627c5bd558314f4b1ff24e4b/docs/features/ownership-spec.md#L6-L26).
An edit to the body can therefore change a caller's obligations without an obvious
textual signature change. Its [API comparison](https://github.com/anomalyco/blood/blob/3c32c248338f836c627c5bd558314f4b1ff24e4b/apps/bdev/ci/api_diff.blood#L1-L6)
compares signature snapshots. Coverage of inferred origins here is unverified.

**Two-source trial, not a language example.** A function reads left and right
and returns a view of left. The consumer mutates right before its last use of
the view. If the origin is known to be left alone, the mutation does not
overlap. Change the return to right: the same mutation now conflicts. Reject
a body exceeding an explicit left-only promise, or revisit the consumer if the
origin is inferred. With a public promise allowing either origin, the consumer
must already allow for both. As a control, remove an internal read without
changing the promised facts. Compare decisions and diagnostics with fresh checks.

## ANVL decision

ANVL's `read` and `inout` cannot escape. Test a parameter-mode edit with an
unchanged direct caller, a function-value user and an independent sibling.
Report public risk separately from possible callers. A fresh check and
`--verify-reuse` should catch a stale result. [Buk’s dependency distinctions](https://github.com/RtlZeroMemory/Buk/blob/e6e83b7431d1c49beddfce4b589f64f4fb4e74fa/compiler/incremental-compilation.md#L25-L52)
explain why a stable public contract may suffice for binding but cannot by
itself authorize reuse of bodies, specializations, constants or machine code.
See [incremental trials](../feature-comparison-and-prospects-2026.md#incremental-build-and-bootstrap-trials).
