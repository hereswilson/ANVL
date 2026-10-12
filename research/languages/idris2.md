# Idris 2

C1 selected-mechanism screening: 2026-09-29. Selected official tutorial and
generated prelude documentation, with the inherited ECOOP 2021 design reference.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources and assurance boundaries

- [Multiplicities](https://idris2.readthedocs.io/en/latest/tutorial/multiplicities.html):
  erased, exactly-once and unrestricted variables distinguish runtime availability
  and usage. Hole contexts show quantities; erased inputs cannot be directly
  inspected at runtime. The exactly-once guarantee is conditional on the enclosing
  linear computation itself being used once, not a blanket OS cleanup theorem.
- [Totality tutorial](https://idris2.readthedocs.io/en/latest/tutorial/theorems.html):
  partial/diverging definitions cannot serve as unrestricted proofs. The page
  documents conservative checking and explicitly warns about incomplete
  implementation/possible false positives. These undated rolling warnings need
  pinned implementation inspection, not an inference that a particular release
  is broken or fully fixed.
- [Prelude builtins](https://idris-lang.org/Idris2/prelude/docs/Builtin.html):
  assert_total is an assertion of termination, not a generated termination proof;
  believe_me can subvert checking despite the API listing it as total.
- [2021 QTT design](https://arxiv.org/abs/2104.00480) remains an inherited reference,
  not a newly completed full-paper or compiler review.

Strength: value relationships and usage can become explicit, machine-checkable
interfaces with useful interactive context. Cost: elaboration/termination and
trusted escape hatches become part of the evidence story. Runtime inputs still
need decoding into the claimed indexed value; erased evidence is not a hidden
runtime validator. Interactive assistance can help construction but cannot
establish that the chosen property is the one the application needs.

## ANVL hypothesis and action

F15/F17/F19/F24; B4/B5/B8/B10, P08. Reuse
[type research](../../experiments/type-system-001/research.json),
[Bend/Lean assurance](../../experiments/process-018/bend-lean.md) and
[shared screening](../../experiments/process-018/evaluation-abstraction-screening.md).
RI-LINEAR-RESOURCES, Rust affine access and Bend quantities cover overlapping
usage problems; Lean/Dafny/SPARK cover assurance boundaries, not interchangeable
proof engines.

**Hypothesis:** opt-in indexed/one-use wrappers with explicit checked construction
and machine-readable remaining obligations may improve critical protocols without
making dependent proofs mandatory for ordinary code. Compare current affine
types/runtime checks, length-indexed data and a bounded checker-backed wrapper.
Reject length mismatch, duplication, erased-data use and weakened/assumed proof
controls; report unsupported/timeout separately. Measure elaboration, annotations,
repair and migration effort only after the same behavior is established.

**Disposition/owner:** B4/B5 at richer type/resource selection, B8 for bounded
context experiments, B10 before any assurance claim. Prerequisites: frozen actual
property and trust closure, pinned checker and production connection. New type
semantics or proof scope/tooling require approval. Reopen for a concrete defect
missed by affine/runtime checks or excessive protocol repair burden.

## Limits

No Idris compiler/proof run. Rolling tutorial and API snapshots disagree in detail
with some older simplified signatures; pin the source before replay. A function
marked total is not automatically a trustworthy theorem, resource-release proof
or finite memory/time budget. General adoption causes remain unknown.

## 2026-10-12 check

No corrections. Rechecked against the
[GitHub releases page](https://github.com/idris-lang/Idris2/releases) (latest
v0.8.0, 2025-10-31), the README (`Type : Type` cumulativity warning still listed
under "Things still missing"), the multiplicities tutorial (0 erased, 1 exactly
once, unannotated unrestricted) and the 0.8.0-b6cbc25d5 Builtin API
(`believe_me` and `assert_total` still labelled total). The detail record now
also cites Control.App's typed error lists, `DecEq` proofs, base `Deriving.*`
(Show/Functor/Foldable/Traversable only) and Data.List search/sort/dedup APIs.
