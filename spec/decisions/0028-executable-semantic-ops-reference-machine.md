# Decision 0028: executable semantic operations and explicit reference machine

- Status: accepted
- Date: 2026-08-16
- Scope: M1C-002 executable typed-semantic-graph payload, reference
  interpreter, runtime values, panic and resource outcomes, allocator and host
  transcripts, deterministic limits, and arithmetic NaN normalization
- Core source semantics changed: yes; this closes previously deferred runtime
  schemas without adding new source constructs
- Experiment: `reference-interpreter-001`
- Owner authorization: approved by repository owner `hereswilson` on
  2026-08-16

## Outcome

Preserve Decision 0027's v1 arena, exact identities, provenance, recursive
subjects, source-interface fingerprints, and source fallback. V1 remains an
inspection projection, but it is not sufficient interpreter input. Add a
versioned `anvl-tsg-exec/0.2` complete elaborated build projection with one
closed, kind-specific `SemanticOp` per executable node. Operands use named
roles and checked node, binder, definition, field, variant, arm, parameter, and
contract ordinals. Unknown versions, operations, fields, roles, indexes, or
identities reject before machine creation.

Parameter and lexical `BinderId` values derive from the owning exact definition
subject plus structural scope and binder ordinals. They do not depend on source
spelling, byte positions, map order, allocation identity, or process identity.
Shadowed bindings remain distinct; trivia edits and local alpha-renaming leave
executable binding unchanged.

Match arms remain in source order and carry closed checked patterns, exact
variant and field ordinals, binder actions, optional guards, and bodies. The
interpreter checks arms and structural components in normative order; an
optimized decision tree is not part of this representation. Every `requires`
and `ensures` condition executes in the primary interpreter, including a
condition separately marked statically discharged. Removing such a check needs
later differential-equivalence evidence.

## Reference machine

Execute the validated graph directly in safe Rust with an iterative abstract
machine: explicit expression control, continuations, call frames,
environments, a value/place store, live-value cleanup entries, allocator and
host cursors, traces, and checked limits. Rust recursion and panic are not
language control, and no second bytecode or future SSA interpreter is the
primary oracle.

Language panic is explicit, noncatchable abrupt control. Unwinding drops each
completed live affine value exactly once in the accepted reverse completion
order. `ResourceAbort` is separate and makes no cleanup promise.

`PanicInfo` semantic equality contains the exact definition subject, exact node
subject, and exactly one payload:

- `Explicit{text}`
- `Overflow`
- `DivideByZero`
- `InvalidShift`
- `Bounds`
- `AssertionFailed`
- `ContractViolation{phase, ordinal}`

Only explicit panic text is semantic. Formatted or localized messages, source
spans, backtraces, and provenance-derived locations are report metadata.

The source `AllocError` variants are exactly `OutOfMemory` and
`CapacityOverflow`. Checked logical-size overflow in a fallible operation
returns `CapacityOverflow` without an allocator request. A matching allocator
failure returns `OutOfMemory`. Infallible exhaustion produces
`ResourceAbort::OutOfMemory`, not an ordinary value or `PanicInfo`.

## Deterministic inputs, limits, and observations

Allocation uses a bounded ordered transcript. Each request binds an ordinal,
the exact operation (`Box`, `TextClone`, or `TextConcat`), fallibility, and
logical extent. Box extent is one logical object; text extent is the checked
UTF-8 result byte count. Missing, extra, or mismatched responses are invalid
execution input and never shift the stream.

Host effects use typed capabilities and exact bounded request/response
transcripts, absent by default. Conformance never reads ambient time,
randomness, environment, files, network, locale, or process state. A live
adapter is conformance-ineligible until it materializes the transcript used.

Separately checked counters limit transitions, frames, continuations, locals,
heap objects, value bytes, trace events, allocator requests, host requests, and
report frames. Counters charge with checked arithmetic before consumption.
Exhaustion yields `complete = false` with an `EvaluationLimit`; it is not a
return, panic, or resource abort. Wall-clock cancellation does not select a
semantic result.

Preserve exact IEEE input bits, signed zero, infinities, subnormals, and
round-to-nearest-ties-to-even basic operations. Canonicalize every arithmetic
NaN result to the positive canonical quiet-NaN bit pattern for its width.

The closed bounded internal `RuntimeValue` forms are unit, bool, Unicode
scalar, signed and unsigned integers with exact widths (and target width where
applicable), floats as exact IEEE bits, UTF-8 text, ordered tuples and arrays,
nominal records identified by exact definition subject and declaration-order
fields, nominal variants identified by exact definition subject and variant
ordinal, and logical boxes without observable host addresses. Depth, element,
and byte limits apply before construction.

A completed observation contains exactly one of return, `PanicInfo`, or
`ResourceAbort`, plus ordered host events, final `inout` outputs, allocation
requests and responses, and nonsemantic audit counters. Incomplete and invalid
input observations cannot masquerade as a language result.

## Evidence and tradeoffs

The frozen experiment compared five engines, four executable graph shapes,
five allocator models, three panic models, three host models, three limit
models, and three float models over 63 cases and 22 mutations. Fifty-two
primary, official, mechanized, research, and local sources cover fourteen
strata with 46 contrary findings. The selected combination is the only hard
pass and remains first when each soft-score axis is removed independently. A
separately written recursive natural evaluator and iterative abstract machine
agree on 203 bounded programs and deterministic replays; eight seeded
transition faults have concrete counterexamples.

The versioned executable payload and explicit machine are larger than a
recursive tree walk. They buy closed interpretation without compiler-private
state, deterministic suspension and replay, portable stack behavior, testable
panic cleanup, exact effect inputs, and independence from future lowering.
Canonical NaNs trade arithmetic payload preservation for exact portable
results. Dimensional limits cost several fields but identify the exhausted
resource without freezing a weighted gas schedule.

The implementation remains dependency-free and safe Rust. It uses fallible
reservation before untrusted growth where stable Rust permits it, but does not
claim total host-OOM containment: hidden runtime and standard-library
allocations may still abort. The recursive natural evaluator remains bounded
experiment evidence only; later SSA and backend evaluators join differential
conformance and do not replace the source-level oracle.

## Deferred scope, migration, and reopen triggers

This decision does not authorize SSA, optimization, ABI or layout, packages,
persistent caches, an M1E protocol, ambient live-host conformance, a general
sandbox, a total host-OOM guarantee, or performance-superiority claims.

Rollback removes executable v2 and the interpreter while retaining v1 source,
syntax, semantic checks, exact graph identities, provenance, interface hashes,
and full source rechecking. Reopen if v2 still needs compiler-private state;
the independent evaluator or a later SSA interpreter disagrees; panic cleanup
cannot be expressed under deterministic limits; cross-platform observations
differ; transcript schemas conflate live and conformance behavior; security
review finds request substitution, limit, identity, or downgrade ambiguity; or
a simpler implementation passes every frozen and production obligation.
