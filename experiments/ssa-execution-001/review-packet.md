# M1D-002 owner review packet

## Decision requested

Approve or reject `proposal.md` as Decision 0031. Approval authorizes the
compiler-private Core SSA 0.2 repair, direct iterative SSA interpreter,
semantic-path differential generator, and production M1D-002 evidence only.

## What the audit changed

This is not just approval to "write an interpreter." Core SSA 0.1 cannot
represent the full observation the guide already requires. It loses parameter
modes, updated `inout` values, definition contracts, target pointer width,
fallible-allocation nominal identities, and a closed exact-subject callee map.
Most importantly, the accepted source machine propagates `inout` mutation even
when a callee panics. A restricted interpreter would produce misleading
agreement.

The proposal fixes this without changing source semantics:

- private Core SSA version 0.2 and deterministic regeneration from TSG;
- explicit function/call modes and access-token relation;
- normal and panic call exits carry updated `inout` values;
- Return and Panic carry ordered entry `inout` outputs;
- requires and ensures lower as explicit checked operations around every normal
  return;
- a verified program closes exact callees, entry, target width, and nominal
  identities; and
- ResourceAbort remains an immediate no-cleanup outcome.

## Recommended execution design

Use a separate direct iterative safe-Rust SSA machine. Share immutable value,
event, and observation data types only. Do not share operation evaluation or
control helpers with the primary interpreter, reverse-translate to TSG, recurse
through the Rust stack, or use a JIT/backend.

Use semantic-path templates plus bounded systematic combinations. Record rule,
feature-pair, intended-path, abrupt-path, call-mode, ownership-state, effect,
and resource coverage. Reopen solver-backed semantic reification only after a
measured named coverage plateau.

## Evidence snapshot

- Frozen before scoring or implementation: 40 exact cases and 24 linked
  mutations.
- Research: 30 sources; 22 non-local primary/official/research sources; eight
  research or mechanized publications; 17 contrary findings.
- Alternatives: six execution architectures, four call-state encodings, four
  generation strategies, and two observation boundaries.
- Sensitivity: the recommended component remains first when any single scoring
  axis is removed.
- Independent state probe: normal, panic, ResourceAbort, and ensure-panic
  terminal rules produce the same signature under two separately written
  models.
- Supply chain: the proposal adds no dependency and no unsafe code.

## Main cost

Core SSA gets more explicit results and edge operands, and ANVL will maintain a
second implementation of Core-0 operation semantics. Both costs are deliberate:
hidden mutation cannot be verified, and shared semantic computation would make
source/SSA agreement weak evidence.

## Approval boundary

Approval does not authorize source-language changes, optimizer behavior,
out-of-SSA lowering, JIT or backend execution, public SSA serialization, ABI,
unsafe/FFI, concurrency, formal-proof claims, M1F completion, or performance
superiority. Any such expansion requires its own existing roadmap gate.
