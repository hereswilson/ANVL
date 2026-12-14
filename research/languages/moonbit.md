# MoonBit

**Documentary review complete for the cited snapshots, December 14, 2026 UTC.**
[Source map](../language-matrix/profiles/moonbit.md) ·
[Individual questions](../language-matrix/detail-profiles/moonbit.md) ·
[Watch](watch.md). The [November 26 announcement](https://www.moonbitlang.com/blog/moonbit-1-0-rc)
is a release candidate. The later docs, Moon build tool and core library
are separate pinned inputs, not evidence about one binary. No MoonBit run.

## Prove the operation the program actually performs

[MoonBit Proof](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/verification.md)
can put contracts and loop invariants beside source and send obligations
through Why3. A targeted proof assumes dependencies. Axioms, imported theories
and translation remain trusted. Its mathematical integers do not overflow.
For ANVL, a proof that adding one increases an integer is insufficient reason
to remove a checked addition: at the maximum value the program must panic.

**B10, next check-elision change.** Reuse the [unsigned boundary cases](../../crates/anvl-elaborate/tests/source_unsigned.rs)
and [Lean comparison](lean.md). Require MAX−1 + 1 to return MAX and MAX + 1
to panic, including after an edit to the range guard. Compare the checked
implementation with the proposed optimization. A deliberately stale range
fact must fail. If proof is unavailable retain the check. Measure proof
time, peak memory and generated-code benefit; decline extra machinery if it
adds no useful coverage or speed. New proof obligations still need approval.

The [proof driver](https://github.com/moonbitlang/moon/blob/d0681e477e65017526f64858125094cf7999be23/crates/moon/src/cli/prove.rs)
clears prior job reports before launch. Borrow the **freshness property**,
not necessarily file deletion: warm the cache, change a dependency and
interrupt verification before a report is produced. Preserve old results as
history, never current success. Unknown, failure and timeout are not proof.

## Find the actual cost of an edit

[Semantic navigation](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/toolchain/moonide/index.md)
distinguishes references in tests. [Check summaries](https://github.com/moonbitlang/moon/blob/d0681e477e65017526f64858125094cf7999be23/crates/moon/src/cli/check.rs)
can report hidden diagnostics. B8: compare source search and current
[caller impact](../../README.md#see-which-callers-might-change) against a
focused report with definition location, reference kind, revision and
omitted counts. Include a namesake, an indirect caller and an affected test.
Count a missed use, unauthorized test rewrite or stale result as failure.
Grade independent outcomes, tokens across retries, latency and review time.
Keep the simpler report unless correct edits improve. See [Poly](poly.md).

## Library and runtime boundaries

- **B2, next collection change.** In the [view implementation](https://github.com/moonbitlang/core/blob/aeb356bf252bf65566820f9d541579200b77529e/builtin/arrayview.mbt)
  a search for 3 in [1, 3, 3, 7] yields a hit at 1; 2 yields a miss at
  insertion point 1. A shortcut that returns just 1 hides the difference.
  Check empty, end and duplicate cases separately. For [sorting](https://github.com/moonbitlang/core/blob/aeb356bf252bf65566820f9d541579200b77529e/builtin/array_sort.mbt),
  equal-key tags must remain ordered only when stability is promised. Count
  live bytes as well as copies: mutation does not imply constant workspace.
  [Growth](https://github.com/moonbitlang/core/blob/aeb356bf252bf65566820f9d541579200b77529e/builtin/array.mbt)
  falls back to the required capacity when doubling stops increasing.
  In ANVL check the limit **before** doubling; do not rely on wraparound.
- **B5/B6, future cancellation boundary.** [E0098](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/error_codes/E0098.md)
  points out that asynchronous cleanup itself may be cancelled. Compare
  synchronous release and bounded protected cleanup. Inject cancellation
  just after acquisition and a cleanup failure. Check one release, visible
  failure order and bounded completion. Do not import error replacement
  rules or unbounded shielding implicitly.
- **B7/B9, target changes.** [FFI conventions](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/ffi.md)
  distinguish owned and borrowed arguments, host GC and reference counting.
  Check imports and retention on the actual target, not a shared source
  signature. For an omitted grant require zero host events.

Reopen affected findings on the final 1.0 release, changed proof arithmetic,
new diagnostics or reference semantics, async cleanup or target ABI changes.
A new source date alone is not reason to rerun an unchanged experiment.
