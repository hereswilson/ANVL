# Haskell

C1 selected-mechanism screening: 2026-09-29. Haskell 2010 semantics plus selected
GHC 9.12.2 implementation guidance; not a whole-GHC-extension assessment.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources and findings

- [2010 report, chapter 6](https://www.haskell.org/onlinereport/haskell2010/haskellch6.html):
  application is non-strict; seq exposes definedness and therefore weakens some
  parametric reasoning. The report also warns that the mutually defined Eq
  defaults loop if neither equality operation is supplied.
- [GHC 9.12.2 profiling guide, 8.5](https://downloads.haskell.org/ghc/9.12.2/docs/users_guide/profiling.html):
  an unevaluated lookup can retain an entire map. Retainer profiles can reveal
  chains but need interpretation; profiled live heap is not process residency.

Strength: compositional demand-driven computation and typed interfaces let
libraries express useful pipelines. Contrary boundary: mathematical-looking
composition does not establish termination, bounded retention or the laws of a
user-supplied instance. Forcing work early can release references sooner but
also evaluates work that an early-stopped consumer may never need.

Historical constraint: the 2010 report is a stable semantic baseline, not a
description of every modern compiler extension or numeric runtime policy. The
versioned profiler guide is implementation evidence, not a performance result.
No broad adoption/obscurity explanation is established here.

## ANVL hypothesis, overlap and next comparison

F07/F08/F12/F15/F23/F24; B3/B4/B5/B6/B8/B10. Reuse
[effect/contract research](../../experiments/effect-contract-resource-001/research.json)
and [evaluation/abstraction screening](../../experiments/process-018/evaluation-abstraction-screening.md).
Python/JavaScript/CLU provide traversal overlap; Koka covers effects; Rust/OCaml
cover constrained abstraction. No new lazy language core is selected.

**Hypothesis:** explicit pull pipelines plus inspectable demand/retention
information can capture most useful composition while keeping ANVL's accepted
evaluation and resource rules. Compare eager loops, explicit lazy library
pipelines and an effect/ownership-aware pipeline view on the same early-stopped
transform. Include an unneeded failing tail, an accumulator retaining old input,
and an instance missing its required primitive. Freeze outputs, demanded elements,
failure/effect order and cleanup; then measure live retention, RSS, total time
and diagnosis/repair cost. Neither eager nor lazy wins by default.

**Disposition/owner:** library-first B3/B5/B6 comparison before iterator/cleanup
contracts freeze; B4 checks required-method/law obligations, B10 checks lowering.
Prerequisites: bounded workload, explicit demand semantics and independent
observations. New evaluation/typeclass/effect semantics need approval. Reopen
for real retention, composition or diagnostic failures, not a fashionable paradigm.

## Evidence limits

No Haskell execution or memory profile was produced. Source/worked cases remain
unrun, including the distinction between seq and deeper evaluation. C3 can
compare current-host loop/pull designs now; a GHC replay requires a pinned
compiler and profiling configuration. Existing numeric/effect authority stays put.

## 2026-10-12 check

No corrections to this note. Rechecked against the 2010 Report chapter 6: the
mutually defined Eq defaults do loop when neither `==` nor `/=` is supplied.
Version context only: the current GHC releases are 9.14.1 (the first LTS series)
and 9.12.4. GHC2021 is still the default edition, and GHC2024 is recommended.
The 9.12.2 profiling statement above was not re-fetched. Detail-level
corrections (pattern guards are in Haskell 2010; class laws can be proved by
third-party LiquidHaskell) are recorded in `language-matrix/details/haskell.json`.
