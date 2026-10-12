# Zig

Catalogued 2026-09-29 from the 2026-09-06 inventory/2026-09-25 routing review.
Deepened 2026-09-29: allocation, cleanup, safety modes, staging and C integration.
F19/F20/F22/F23/F24/F28/F31/F33; B1/B5/B6/B7/B9/B10. Selected questions only.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Primary evidence and contrary limits

[Zig 0.15.2 reference](https://ziglang.org/documentation/0.15.2/), selected
errdefer, allocation/lifetime, build mode, branch quota and translate-c sections:

- Allocation failure is conventionally an error value; errdefer handles error
  exit while defer also covers normal exit. They support explicit acquisition
  policy, not general rollback or an automatic guarantee against every leak.
- Pointer/slice lifetime remains the programmer's responsibility. Safety-checked
  operations and unchecked illegal behavior are distinct; build modes and local
  overrides can disable runtime checks.
- The backwards-branch quota can be raised and ignores smaller requested values.
  It is not a complete memory/output/authority budget.
- C translation requires matching target and C flags; a translated declaration
  can still carry ABI or pointer-safety obligations.

This version is a research baseline, not a recommended executable/latest release.
The reference contains historical recursion notes and future aspirations; they
are not delivered stack-overflow protection. No Zig command was found on the
checked Windows or Ubuntu PATH, and none was installed or executed.

Upstream [issue 25553](https://github.com/ziglang/zig/issues/25553), report dated
2025-10-12 and shown closed when inspected, describes a 0.15.2 build-script hang/
memory-growth regression versus 0.15.1, including help/list invocations. Its body
is report evidence, not our reproduction. Activity/comments were unavailable in
the retrieved page; exact root cause, fix and whether later same-version artifacts
are affected are unresolved here. Do not infer current release withdrawal from a
search excerpt. Pin executable/source identity before any compatibility conclusion.

This supplies a concrete distinction between compile-time evaluation and executing
the build program, plus a patch-upgrade/cost control for B9. It does not prove all
Zig builds are unbounded or that ANVL needs another build system. Historical design
motivation/adoption causation and a full allocator/build implementation audit remain
outside scope. Current tooling/AI cannot remove lifetime or host-authority obligations.

## Overlap, hypothesis and development route

[C](c.md)/[Fortran](fortran.md) interop, [C++](cpp.md)/[Rust](rust.md) resource
handling and [Racket](racket.md)/[Scheme](scheme.md) staging route into the same
existing comparisons. Reuse [constant-engine research](../../experiments/constant-engine-001/research.json)
and [native boundary evidence](../../experiments/native-backend-001/closeout/research.md);
their original dates and scope remain intact. No new source-support status follows.

Our hypothesis: explicit allocator/resource contracts and bounded generated
adapters can improve inspectability without making every caller manage raw
pointers. Compare an ordinary library/owned-value baseline, allocator-aware scoped
API and generated checked adapter on one binary operation. Fail each allocation,
invalidate a retained view, vary target/C flags and deny build access. Preserve
identical checked behavior across optimization settings; then measure memory,
startup/runtime, code size and total repair work. No safety-off speed credit.

**Reuse explicit allocation/error/target lessons; retain current constants and
checked semantics; defer broad comptime and new build machinery.** PROCESS-018
owns screening; B5/B6 before allocator/cleanup contracts, B7 before a native ABI,
B9 before build/upgrade authority, B10 before specialization/cost promises.
The [shared dossier](../../experiments/process-018/systems-screening.md) supplies
falsifiers and prerequisites. Freeze consumer, toolchain/SDK and resource budgets;
new dependency/unsafe/compile-time semantics requires approval. Reopen for an
actual unsupported consumer or measured benefit. Source facts and the upstream
bug report do not count as executed Zig or ANVL qualification.

## 2026-10-12 check

No statement above needed correction; its 0.15.2 pin stands. Context added from
the [download page](https://ziglang.org/download/): 0.17.0 (2026-10-01) is now
current, after 0.16.0 (2026-04-13). The [0.16.0 notes](https://ziglang.org/download/0.16.0/release-notes.html)
deliver the std.Io interface (io.async/io.concurrent Futures with await/cancel),
which the matrix had recorded as only a roadmap. The [0.17.0 notes](https://ziglang.org/download/0.17.0/release-notes.html)
remove `**` array repetition (use `@splat`), `errdefer` captures and `@cImport`
(C translation moves to an external package). Implicit closure capture remains
rejected upstream ([issue 229](https://github.com/ziglang/zig/issues/229)).
Allocator and translate-c conclusions above apply to 0.15.2 and must be
rechecked before any 0.17.0 use. No Zig was executed.
