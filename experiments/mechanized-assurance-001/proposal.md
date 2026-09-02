# M1F mechanized-assurance bridge proposal

## Recommendation

Keep the completed dependency-free 72-state checker as a phase-zero design
control, then add one narrow, test-only Lean 4 model after explicit owner
approval. Do not formalize all of ANVL yet.

The first model should cover only the critical state transitions that ordinary
examples are least able to generalize: terminal partition and determinism,
normal-only `ensures`, complete-outcome active `inout` commit, reverse
exactly-once panic cleanup over arbitrary live lists, host mismatch cursor
preservation, capacity failure before allocation, and fuel exhaustion as an
incomplete result.

This is the best current fit because it combines fast exhaustive feedback with
unbounded structural theorems, a small proof-checking kernel, strong
AI-assisted proof tooling, no generated production code, and a contained
rollback. Rocq plus QuickChick and effect libraries is the strongest fallback
if Lean cannot express the abrupt/effect model cleanly, but its immediate
toolchain and maintenance cost is materially larger.

## What the wider research changed

- Pretty-big-step and flag-based big-step semantics sharpened the abrupt-state
  design; the Lean model should factor propagation instead of duplicating it.
- SmallCheck, FuzzChick, specification mutation, and mCoq show why exhaustive
  small models and mutations of the formal statement belong beside proofs.
- Resource-semantics work supports explicit cost/allocation events and later
  preservation, while rejecting portable time or memory claims now.
- TLA+, Alloy, SPIN, and Maude remain named later tools for protocols,
  concurrency, graphs, and rewrite exploration; they are not the best first
  fit for exact sequential evaluator observations.
- Kani, Verus, and Creusot remain later Rust implementation checks, not an
  independent definition of ANVL.
- LFSC, SMTCoq, and LRAT support future untrusted-producer/small-checker
  receipts, but only after a sound ANVL-to-logic reduction exists.
- LeanDojo and AlphaProof validate the AI strategy: let agents search broadly,
  but accept only kernel-checked proofs. They also reinforce that proving the
  wrong formal statement remains possible.

## Cost and boundary

The proposed experiment allows one pinned test toolchain, zero Lean external
libraries, zero Rust or runtime dependencies, zero axioms, zero `sorry`/admit,
at most 700 nonblank Lean lines and 500 bridge/test lines, seven named theorems,
all eight negative controls, and reproduction on Windows and locked/offline
Ubuntu/WSL. It stops on correspondence disagreement, hidden trust, budget
failure, or pressure to expand into a full-language proof before unique value
appears.

Approval would authorize only the pinned Lean experiment and its TDD evidence.
It would not change Decision 0036, complete M1F-001, install a production
dependency, promise full mechanization, or replace the pending independent
person review.

## Owner decision requested

Approve or reject the owner-gated C02 experiment in `preregistration.json`.
If approved, freeze the exact stable Lean release and distribution hashes,
write theorem statements and their failing negative controls before proofs,
then implement and measure the bounded layer.
