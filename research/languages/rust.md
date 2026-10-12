# Rust

Initial catalogue entry: 2026-09-29. Imported source summary from the 2026-09-06 inventory and its 2026-09-25 routing review. The separately dated screening below adds fresh source/compiler evidence with its own limits.
This is a selected-question record, not a complete language assessment.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Recorded knowledge

Rust: [Reference](https://doc.rust-lang.org/reference/), [ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html), [loops](https://doc.rust-lang.org/reference/expressions/loop-expr.html); rolling

Ownership/borrowing, enums and matching, traits, generics, closures, iterator loops, macros, async expressions.

**Source boundary:** Syntax, trait libraries and async executor support are separate questions.

## Candidate integration

**Hypothesis, not a feature decision:** Ownership and explicit failure with ergonomic generic APIs.

- Shared capabilities: F03/F07/F12/F15/F19/F23/F28. Reuse B3/B4/B5/B6 in the [batch audit](../feature-design-evidence-audit-2026.md#shared-comparison-batches-routing-labels-not-new-tasks).
- Existing context/evidence: [owning research or workload](../../experiments/access-model-001/research.json); its historical scope and limitations still apply.
- **Discriminating comparison:** Compare owned buffers and generic callbacks against the current access model. Reject use-after-move; account for implicit copies and measure annotation/repair effort, allocations, code size and runtime.
- **Disposition:** full ANVL candidate comparison unrun, not approved integration; the later Rust witness probe below has narrower scope.
- **Activation / owner:** the named batch's existing owner at this trigger: Before ownership/capture or public generic API freeze.

## 2026-09-29 scoped screening: capture is not invocation policy

Fresh inspection: the rolling [Reference closure chapter](https://doc.rust-lang.org/reference/types/closure.html#call-traits-and-coercions),
call traits/coercions, capture precision examples and drop order. This is not a
complete rustc borrow-checker audit. The public reference is rolling; the executed
probe separately pins installed Rust 1.96.0 and Windows/MSVC.

Source facts: callable traits distinguish consuming, mutable and shared calls.
Capture-by-move need not make a closure consuming-only: what the body does matters.
Precise field capture can change which fields survive until closure destruction.
The chapter's packed-field, special Box handling, unique-borrow and async examples
are contrary cases to any claim that all captures obey one trivial rule. They
represent semantic/diagnostic complexity, not evidence of a compiler bug.

[Option::map](https://doc.rust-lang.org/std/option/enum.Option.html#method.map)
accepts FnOnce but absence does not require running its callback. Thus a call
capability is not an invocation obligation. Nor does an FnOnce bound mean a
concrete closure cannot also support repeated calls through richer capabilities.

The [shared screening and local witnesses](../../experiments/process-018/callable-screening.md)
record six runtime cases, a deliberately false exactly-once assumption, and two
rejected programs. They exercise the actual installed compiler/standard library;
they are not ANVL capture implementation or a generalized soundness proof.
Versioned online 1.96.0 std pages were unavailable in this access attempt; rolling
std docs identified 1.98.1. Documentation and executable pins are not conflated.

Overlap: CLU/Gleam callback flow and Rust closures may express related client work,
but invocation policy, suspension and capture ownership differ. The accepted
ANVL second-class access contract is the simpler baseline, not a partial promise
of Rust lifetimes. Hypothesis: scoped non-escaping callbacks plus explicit state
could handle a useful initial workload with less diagnostic/retention burden than
general escaping closures. Falsify with the dossier's required escaping/lockstep
consumer or an equal-contract repair/cost comparison; do not hide copies to win.

**Disposition: retain the current access contract; defer new capture semantics
until B3/B5's consumer gate.** PROCESS-018 owns this screening. Before callable ABI
freeze, B3 must compare explicit state, scoped captures and the compact-view
candidate; B5 owns retained bytes/cleanup. Acceptance requires the positive and
negative event/lifetime observations, with budgets frozen before measurements.
Public lifetime/capture changes require owner approval under Decision 0025.
Reopen for a real callback port, demonstrated diagnostic cost or failing boundary.
AI-assisted explanations are a P09/B8 hypothesis, not a substitute for these rules.

## Remaining evidence and upkeep

2026-09-29 B4 follow-through: [the abstraction review](../../experiments/process-018/abstraction-review.md)
adds trait/associated-equality, coherence, variance and monomorphization evidence.
Two private providers and four API forms pass literal client checks; six misuse
controls and two behavioral faults discriminate type shape from useful behavior.
240 query samples and four client footprints show bounded costs, not universal
zero overhead or an ANVL trait/ABI selection. Owned/mutable/foreign views remain
separate B5/B6/B7/B9 qualifications.

2026-09-29 B3 follow-through: [the shared review](../../experiments/process-018/callable-screening.md#b3-research-synthesis-and-review-disposition--2026-09-29)
adds selected closure/Iterator reference evidence and an executed Rust 1.96
loop/pull/scoped-push comparison. Five tests and 120 samples passed; intended
filter-first/double-call faults were caught, and eager materialization failed
the frozen logical-consumption history. Overlapping timings and zero additional
allocation in the borrowed phase do not qualify escaping capture, async cleanup
or ANVL performance. Earlier six witnesses are reused, not counted again. B4/B5/B6
retain variance, layout, retention and failure/cancellation qualification gates.

The inherited findings are evidence of documented mechanisms, not of ANVL benefit.
The dated screening adds selected contrary cases and a pinned compiler probe;
broader capture/variance/async implementation inspection and fair ANVL cost
measurements remain open. Follow the
[index's evidence workflow](README.md#evidence-and-disposition) before promotion;
link exact results and decisions here rather than copying them. Existing accepted
ANVL mechanisms remain the baseline. Update feature support only in the inventory
when production-path evidence changes.

## B6 staging/effects follow-through — 2026-09-29

[The B6 review](../../experiments/process-018/failure-effects-review.md) separates
target-aware constant computation from executable macro authority and hygiene.
ANVL's bounded constants/closed effects remain the accepted baseline; eight
current checker/IR replays do not establish a macro sandbox or source contracts.
B6/B7/B9 compares explicit and typed generated adapters before reflection/macros,
with capture, denied-access, source-map and expansion-limit controls. No new Rust
macro experiment or ANVL semantic expansion is claimed.

## B5 real-thread cache follow-through — 2026-09-29

[The B5 review](../../experiments/process-018/memory-concurrency-review.md)
adds a rustc1.96.0 stdlib-only four-candidate cache comparison and independent
completed-operation history checks. An executed split-lock lost update shows
that data-race-free code can still violate the application contract. General
linearizability, weak memory and cancellation remain unqualified.

The original cold resource check failed with48 additional bytes. Pinned1.96
channel-context source plus a native-channel-only diagnostic support a cached
caller-lifetime explanation; child context disappears at joined thread exit.
The distinct initialized-caller measurements charge those bytes separately.
Neither source review nor these host measurements implement ANVL sharing or
justify changing Decision0023. The finite B5 review now also executes native
queue/commit/cancellation, lock-order/poisoning, strong/weak-cycle and phase-owner
boundaries. Its 13 literal tests, two caught behavioral faults and four rejected
clients support narrow lifecycle/API findings, not a production concurrency proof.
Consuming handles reject reuse; safe Rust still permits retained cycles and
deliberately forgotten destructors. ANVL's resource guarantees need their own
semantics and production correspondence, not inference from the bootstrap language.

## B7 follow-through — 2026-09-29

[The host-boundary review](../../experiments/process-018/host-boundary-review.md)
adds selected Nomicon callback/foreign-thread/unwind obligations and a Rust1.96.0
owned-codec comparison. Ten checks pass; two intended faults fail; 45 measured
cells show reusable-plan benefits over repeated schema work, not a consistent win
over fixed decoding. These are safe byte-slice adapters, not executed native FFI
or proven provenance. Callback teardown, retained views, allocator pairing and
foreign unwind require actual consumer-specific tests under B3/B5/B6/B7.
Current ANVL grant/worker replays do not certify OS containment after dependency
changes. Retain explicit wrapper contracts; no bootstrap-language safety inference.

## B8 follow-through — 2026-09-29

[The tooling review](../../experiments/process-018/tooling-query-review.md) adds
selected rustc red-green/stable-identity/persistence guidance and an independently
checked finite-query comparison. Rustc's pure-query DAG is not by itself ANVL's
recursive effect fixed point. Current ANVL source checks agree with the finite
contract, while per-query full-snapshot evidence is costly in whole analysis.
Retain the bounded worklist; reuse explicit invalidation/binding lessons and
measure total setup, update, explanation and retention before persistent-query
adoption. No rustc implementation audit or production incremental cache follows.

## 2026-10-12 check

No corrections to the statements above. Rust 1.99.0 (released 2026-10-01; std
build b940084d7 2026-09-28) is the current stable release; the 2026-09-29 remark
that rolling std docs then showed 1.98.1 was correct for that date and is kept.
The 1.95-1.99 [release announcements](https://blog.rust-lang.org/releases/) add
if-let match guards and `cfg_select!` (1.95), C-ABI variadic function
definitions (1.99) and no language changes in 1.97/1.98; the never type,
`generic_const_exprs` and specialization remain unstable. The current
[closure chapter](https://doc.rust-lang.org/reference/types/closure.html) still
separates capture mode from call trait (a `move` closure can implement `Fn`),
and also documents `AsyncFn`/`AsyncFnMut`/`AsyncFnOnce` for async closures.
Matrix record/details carry the corresponding claim updates; no execution.
