# Self

Screened 2026-09-29: object/message uniformity, optimized debugging and live-change
invalidation for B4/B8/B10 (F12/F13/F27/F32/F34). Versioned reference and historical
implementation-study evidence, not a recommendation for a prototype runtime/JIT.

[Index](README.md) · [Shared comparison and replay](../../experiments/process-018/interactive-screening.md)

## Primary evidence and contrary search

[Self Handbook 2024.1 language reference](https://handbook.selflanguage.org/2024.1/langref.html),
selected 3.1 code/blocks and 3.2 slots. Slots/messages give uniform access to stored
and computed values; arguments evaluate left-to-right. Blocks have lexical scope,
but evaluating a block after its enclosing activation returned is an error in
this reference, with stack allocation given as the reason. Non-local return exits
the enclosing ordinary method. Assignment returns the receiver. These are concrete
semantic limits, not interchangeable with unrestricted escaping closures.

Hölzle, Chambers and Ungar,
[Debugging Optimized Code with Dynamic Deoptimization](https://bibliography.selflanguage.org/_static/dynamic-deoptimization.pdf)
(PLDI 1992): inspected 2.1-2.2, the start of 3.1, selected 3.4-5, 6 and 7.1-7.2;
not a full reproduction or complete table audit. Source-state reconstruction uses
debug metadata and interrupt points. Changed inlined methods need invalidation
and active-frame handling. That implementation avoids tail-call elimination to
preserve reconstructible stacks. Long-lived loops can remain unoptimized after
debugging. The authors discuss non-JIT implementations carrying unoptimized code.
The cost comparison cannot entirely remove debug support without major redesign;
GC-related constraints complicate attribution. Historical hardware/workloads do
not establish present ANVL overhead, nor does the dated tail-call policy describe
every current Self implementation.

The same authors' [polymorphic inline cache study](https://bibliography.selflanguage.org/_static/pics.pdf),
selected 3.1-3.3, supplies a serious alternative for polymorphic dispatch: guarded
receiver-specific lookup entries with fallback. Contrary evidence matters: their
benchmarks did not contain megamorphic sites, some graphics primitives were
disabled, and improvements to the ordinary miss path could reduce the advantage.
An artificial test was excluded from reported averages. No published speedup is
reused as an ANVL estimate. The whole compiler, collector and current VM were not
inspected or executed.

## Overlap and improvement hypothesis

[Pharo/Smalltalk](pharo-smalltalk.md)/RI-LIVE-ENVIRONMENT share live inspection;
[JavaScript](javascript.md) supplies a prototype comparison; [Scheme](scheme.md)
supplies a contrasting tail-space contract. Uniform syntax does not imply uniform
cost/effects. Receiver profiles are observations, not a closed type universe.

Our hypothesis: identity-bound rebuild/invalidation captures a useful part of
interactive development without immediately adding mutable live native code.
Compare rebuild/restart, incremental rebuild, and isolated replayable live state.
Change an inlined provider: old assumptions must not survive incorrectly. Add a
previously unseen receiver and force fallback. The shared dossier supplies source
observations, resource/cost axes and stopping rules; benchmark all relevant receiver
distributions rather than optimizing only a favorable monomorphic sample.

Before any debugger promise, specify whether tail frames, optimized-away values
and active changes are observable. Modern backends/agents may improve tooling,
but cannot make reconstruction information or dependent-code invalidation free.

## Disposition and next evidence

**Reuse invalidation/source-observation lessons; retain direct LLVM and ordinary
rebuild; defer live deoptimization and dynamic-dispatch machinery until needed.**
PROCESS-018 owns screening; B4 owns a real two-provider/two-axis abstraction port,
B8 owns cold replay/stale change, B10 owns optimizer/debugger correspondence.

The shared ANVL service replay does not exercise machine-code invalidation, Self
or a debugger. Reopen when a real dispatch or debugging workload exposes a gap;
pin current implementations, receiver distributions, source-observation contract
and budgets before comparing. Native live-state/architecture changes require
approval. C1 is scoped; these historical studies do not close B4/B8/B10.

## 2026-10-12 check

No corrections. Self 2024.1 (August 2024) is still the latest release according to
[selflanguage.org](https://selflanguage.org/); the 2024.1 language reference
(3.1.7) still states that evaluating a block after its lexically enclosing
activation has returned is an error (non-LIFO blocks), as summarized above. The
matrix details add default-world collection and hash/equality-convention claims.
