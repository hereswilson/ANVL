# Julia

C1 selected-mechanism screening: 2026-09-29. Rolling v1 method semantics and
selected versioned 1.11.1 performance guidance; no Julia runtime execution.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources and findings

- [Methods](https://docs.julialang.org/en/v1/manual/methods/): dispatch can be
  ambiguous when methods specialize different argument axes; an intersection
  method resolves the illustrated case. New method definitions are not
  immediately callable in an older executing world context. The reference links
  this visibility boundary to compilation/inference.
- [Performance tips, 1.11.1](https://docs.julialang.org/en/v1.11.1/manual/performance-tips/):
  concrete parameterized storage can expose specialization opportunities that
  abstract fields hide. Fusion can avoid temporary arrays yet repeat a
  subcomputation constant along an axis; selective unfusing trades storage for
  less repeated work. The source's timings are not reproduced ANVL measurements.

Strength: extensible numeric algorithms can specialize on more than one input
type, and array composition offers useful optimization opportunities. Cost:
method intersections, evolving definitions, specialization growth and whole-
pipeline work must be accounted for. Fewer allocations are not necessarily less
computation, and a warmed-up kernel is not a cold interactive workflow.

## ANVL hypothesis and overlap

F04/F06/F12/F13/F15/F32; B2/B4/B8/B9/B10. Reuse
[type alternatives](../../experiments/type-system-001/research.json),
[array screening](../../experiments/process-018/array-screening.md) and
[shared screening](../../experiments/process-018/evaluation-abstraction-screening.md).
Self supplies optimized-observation/evolution questions; Scala/Rust/OCaml supply
abstraction; Futhark/APL/Fortran supply array alternatives.

**Hypothesis:** explicit constrained operations plus bounded specialization and
visible invalidation may supply required numeric extensibility without a general
open runtime-dispatch system. Compare free functions, constrained interfaces and
multi-axis dispatch on a two-provider/two-input-type operation. Add both axes'
extensions independently and together; require stable selected behavior or an
honest ambiguity diagnostic. Separately compare fused versus cached pure
subexpressions with identical numeric outputs and no omitted failure/effect work.

**Disposition/owner:** B4/B8/B9 before public dispatch/extension commitments;
B2/B10 at actual array/kernel optimization. Prerequisites: common dispatch/
visibility contract, frozen numeric/effect rules, pinned compiler and cold/warm
measurement protocol. Report compilation, code growth, allocation and runtime
separately. New dispatch, live-update or backend policy requires approval.
Reopen for a required heterogeneous numeric API or measured specialization cost.

## Limits and next evidence

The methods manual and 1.11.1 advice are different source versions; neither is a
compiler pin. Historical world-age/optimization rationale is documented, not a
general adoption story. Worked dispatch/fusion cases are not executed results.
C3 must choose a feasible current Rust/ANVL representation or kernel comparison;
foreign compiler installation is not a blanket prerequisite for that comparison.

2026-09-29 B4 follow-through: [the shared abstraction review](../../experiments/process-018/abstraction-review.md)
executes a Rust two-provider query port and an overlapping two-axis trait rejection.
It does not execute Julia's multiple dispatch/world-age semantics. The port's
second client operation is derivable from an existing lookup primitive; general
independent extension, intersection selection and invalidation remain B4/B8/B9
consumer gates. Measured query costs do not establish a Julia/ANVL winner.

## 2026-10-12 check

No corrections. The current stable release is v1.13.1 (25 September 2026), and
the LTS release is v1.10.12 ([downloads](https://julialang.org/downloads/manual-downloads/)).
The rolling v1 manual pages read today were generated with Julia 1.13.0. Added
evidence: informal (unchecked) interfaces, invariant parametric types, the
sorting/searchsorted contracts (default stable since 1.9; `by` may run per
comparison; an invalid `lt` is undefined behavior) and the documented equality
contract (`isequal` must imply equal `hash`; `==` follows IEEE for NaN/-0.0 and
returns `missing` for missing). No execution.
