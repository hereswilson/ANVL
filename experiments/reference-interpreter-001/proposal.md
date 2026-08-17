# M1C-002 owner proposal: executable semantic operations and explicit reference machine

Status: approved by repository owner `hereswilson` on 2026-08-16; promoted as
accepted Decision 0028 before authority or production runtime behavior changes.

Proposed authority record: Decision 0028.

## Why a decision is required

Decision 0027's arena, exact identities, provenance, SCC handling, public
interface projection, and source fallback are sound and implemented. Its v1
generic `kind + property + children` node envelope is not sufficient to execute
all Core-0 programs independently: it does not close binder identities, child
roles, field and variant ordinals, checked patterns, call access modes, contract
phases, or exact allocation operations. Executing it would require guessing or
consulting compiler-private state, which is the explicit reopen trigger recorded
by Decision 0027.

The experiment compared five interpreter engines, four executable-graph shapes,
five allocator models, three panic models, three host models, three limit models,
and three float models against 63 frozen cases and 22 mutations. Fifty-two
primary, official, mechanized, research, and local sources cover fourteen
strata, including 46 contrary findings. The selected combination is the only
hard pass and stays first when each scoring axis is removed individually. A
separately written recursive natural evaluator and iterative abstract machine
agree on 203 bounded programs and 203 deterministic replays; eight seeded
transition errors produce concrete counterexamples.

## Proposed Decision 0028

1. Preserve the accepted v1 arena, digest descriptors, provenance, recursive
   subjects, source-interface fingerprints, and source fallback. Keep v1
   inspection readable, but reject it as interpreter input.
2. Add `anvl-tsg-exec/0.2`, a complete elaborated build projection whose node
   retains the accepted type, closed effects, value category, access transition,
   exact subject, and provenance but carries one closed, kind-specific
   `SemanticOp`. Every operand has a named role and checked node, binder,
   definition, field, variant, arm, parameter, or contract ordinal. Unknown
   versions, operations, fields, roles, indexes, or identities reject before
   machine creation.
3. Derive parameter and lexical `BinderId` values from the owning exact
   definition subject plus structural scope and binder ordinals. Do not use
   source spelling, byte coordinates, map order, allocation identity, or process
   identity. Shadowed names are distinct; trivia and local alpha-renaming do not
   alter executable binding.
4. Represent match arms in source order with closed checked patterns, exact
   variant/field ordinals, binder actions, optional guards, and bodies. The
   reference interpreter tests arms and structural components in normative
   order. Do not freeze an optimized decision tree. Every `requires` and
   `ensures` check executes in the reference interpreter even when a separate
   proof-status annotation says it was statically discharged; erasure requires
   later differential-equivalence evidence.
5. Execute the validated graph directly with a safe-Rust iterative abstract
   machine: explicit expression control, continuations, call frames,
   environments, value/place store, live-value cleanup entries, allocator and
   host cursors, traces, and checked limits. Do not use Rust recursion or Rust
   panic for language control, create a second bytecode, or reuse future SSA as
   the primary oracle.
6. Treat language panic as explicit noncatchable abrupt control. Unwind machine
   frames and drop every completed live affine value exactly once in the
   accepted reverse completion order. `ResourceAbort` remains distinct and
   makes no cleanup promise.
7. Define host observations with separate semantic and report layers.
   `PanicInfo` semantic equality contains an exact definition subject, exact
   node subject, and one closed payload: `Explicit{text}`, `Overflow`,
   `DivideByZero`, `InvalidShift`, `Bounds`, `AssertionFailed`, or
   `ContractViolation{phase, ordinal}`. Only explicit panic text is semantic;
   localized or formatted messages, source spans, backtraces, and
   provenance-derived locations are report metadata and do not change semantic
   equality.
8. Promote source `AllocError` from opaque placeholder to the exact variants
   `OutOfMemory` and `CapacityOverflow`. Checked logical-size overflow in a
   fallible operation returns `CapacityOverflow` without an allocator request;
   a matching host failure returns `OutOfMemory`. Infallible exhaustion remains
   `ResourceAbort::OutOfMemory`, outside ordinary value/`PanicInfo` equivalence.
9. Supply allocation as a bounded ordered transcript. Each request binds its
   ordinal, exact operation (`Box`, `TextClone`, or `TextConcat`), fallibility,
   and logical extent. Box extent is one logical object because ABI layout is
   deferred; text extent is checked result UTF-8 bytes. Missing, extra, or
   mismatched responses make execution input invalid rather than shifting the
   stream.
10. Supply host effects through typed capabilities and exact bounded
    request/response transcripts, absent by default. Ambient time, randomness,
    environment, files, network, locale, and process state are never read by
    conformance. A live adapter is conformance-ineligible until it materializes
    the transcript it used.
11. Use separately checked limits for transitions, frames, continuations,
    locals, heap objects, value bytes, trace events, allocator requests, host
    requests, and report frames. Charge before consumption with checked
    arithmetic. Exhaustion produces `complete = false` with an
    `EvaluationLimit`; it is not a return, `PanicInfo`, or `ResourceAbort`.
    Wall-clock cancellation never selects a semantic outcome.
12. Preserve exact IEEE input bits, signed zero, infinities, subnormals, and
    round-to-nearest-ties-to-even basic operations. Canonicalize every arithmetic
    NaN result to the positive canonical quiet NaN bit pattern for its width.
13. Keep the production implementation dependency-free and safe Rust. Use
    fallible reservation before untrusted collection growth where stable Rust
    permits it. Explicitly disclaim total host-OOM containment because hidden
    runtime and standard-library allocations may still abort.
14. Keep the bounded recursive natural evaluator as independent experiment
    evidence only. M1D SSA and every later backend must join differential
    conformance; none replaces the primary source-level oracle.
15. Define one closed, bounded internal `RuntimeValue` schema for differential
    conformance: unit; bool; Unicode scalar; signed and unsigned integers with
    exact width and target width where applicable; floats as exact IEEE bits;
    UTF-8 text bytes; ordered tuples and arrays; nominal records by exact
    definition subject and declaration-order fields; nominal variants by exact
    definition subject, variant ordinal, and payload; and logical boxes whose
    host address is never observable. Checked depth, element, and byte limits
    apply before construction. A completed observation records exactly one of
    return, `PanicInfo`, or `ResourceAbort`, plus ordered host events, final
    `inout` outputs, allocation requests/responses, and nonsemantic audit
    counters; incomplete and invalid-input observations cannot masquerade as a
    language result.

## Tradeoffs

The main cost is a versioned executable payload and a larger explicit machine
than a recursive tree walk. That cost buys closed interpretation without private
compiler state, deterministic suspension and replay, portable stack behavior,
testable panic cleanup, exact allocator/effect inputs, and an oracle independent
of future lowering. The design deliberately declines a new bytecode, formal-tool
dependency, persistent runtime format, scalar gas schedule, or host sandbox.

Canonical NaNs trade payload preservation after arithmetic for exact portable
results. Exact transcripts add schema and test data but prevent missing inputs
from silently shifting all later outcomes. Dimensional limits add fields but
identify the exhausted resource and avoid freezing a cost-weight schedule.

## Approval boundary

Approval authorizes an accepted Decision 0028, the narrow generated-authority
repairs for executable TSG v2, `RuntimeValue`, `AllocError`, `PanicInfo`, runtime
outcomes, and float determinism, followed by fail-first M1C-002 production
implementation.

It does not approve M1D SSA or optimization, ABI/layout, packages, persistent
caches, M1E protocol formats, live ambient host access, an end-user sandbox, a
total host-OOM guarantee, performance superiority, or M1C-003 workflow behavior.

Rollback removes executable v2 and the interpreter while retaining v1 source,
syntax, semantic checks, graph identities, provenance, interface hashes, and
full source rechecking. Reopen if v2 still needs private compiler state, the
independent or later SSA interpreter disagrees, panic cleanup cannot be expressed
within deterministic limits, cross-platform observations differ, transcript
schemas conflate live and conformance behavior, or a simpler design passes every
frozen and production obligation.
