# Evaluation, abstraction and evidence strength

2026-09-29, PROCESS-018 C1. Selected records: [Haskell](../../research/languages/haskell.md),
[Scala](../../research/languages/scala.md), [Julia](../../research/languages/julia.md),
[APL](../../research/languages/apl.md), [Koka](../../research/languages/koka.md),
[Idris 2](../../research/languages/idris2.md). Primary sources/version boundaries
are in those records. **No foreign execution or new ANVL behavior in this pass.**
These obligations deepen existing comparisons; C1 is not a completed B deep review.

## Concrete discriminators

The following are worked deductions/proposed cases, not executed test results.
They distinguish promises often conflated by attractive feature names.

| Boundary | Case and expected distinction | Existing comparison |
| --- | --- | --- |
| Demand versus evaluation | A consumer requests the first good result while a later input would fail. Eager traversal and a pull iterator need not fail at the same point. Separately, an unevaluated lookup may retain a large source structure. | B3/B5/B6: identical requested semantics before comparing traversal/cleanup/retention; no global evaluation-policy reversal. |
| Interface shape versus behavioral law | Two default equality operations each invoke the other; the interface can look complete while providing no terminating primitive. | B4/B10: required primitive, laws and termination are separate obligations; an accepted declaration alone is not useful behavior. |
| Abstraction identity versus representation | Two domain values share the same machine representation but must not be interchangeable. Nested implicit/provider contexts and definition-site transparency can change lookup. | B4/B8/B9: cross-domain negative, checked construction, chosen provider and rebuilt-client behavior; do not erase semantic identity in the name of zero cost. |
| Open extension versus coherent selection | Define specialized operations for (A, any) and (any, B); (A, B) needs a declared intersection/ambiguity policy. Empty or otherwise intersecting cases must not be ignored. | B4/B8/B9: independent and combined provider extensions, diagnostics and invalidation. Registration order is not an acceptable hidden tie-break unless explicitly contracted. |
| Compact reshape versus size policy | A 2-by-3 result drawn cyclically from [1,2,3,4] is [[1,2,3],[4,1,2]], not a size error. Zero-size, scalar and empty-fill cases differ. Origin 0 versus 1 changes the generated/indexed domain. | B2/B3/B8: Dyalog-like repetition and exact-count reshape are different contracts; compare density only after fixing the intended one. |
| Fusion versus total work | For R rows and C columns, a pure row-invariant calculation inside a fully fused element loop can run R*C times; caching it per row can use R evaluations plus R stored values. | B2/B10: same numeric outputs and failure/effect order; compare operation counts, allocations and elapsed cost. Neither no-temporaries nor maximal fusion is a universal objective. |
| Handler expressiveness versus lifetime | Zero, one and repeated resumption affect which continuations run; a raw escaped continuation needs explicit ownership and eventual cleanup. | B3/B5/B6: acquire/use/finalize histories, duplicated external action and body/cleanup failure; effect names do not grant capabilities. |
| Resource theorem versus real graph | A theorem about an immutable, acyclic core does not establish reclamation of a mutable cycle or process RSS. A retained prior version also changes reuse eligibility. | B5/B10: unique/shared/cyclic inputs, explicit unsupported cells, reclamation events and actual retained memory; preserve the theorem's premises. |
| Usage/totality versus trustworthy proof | Attempt to duplicate a one-use input or return an erased value; separately supply an assumed-termination/unchecked-cast witness to an apparent proof. | B4/B5/B8/B10: reject usage violations and disclose trusted assumptions rather than reporting every well-typed/total item as verified. Bound elaboration and preserve unknowns. |

The array example uses an independently chosen literal input and source-derived
policy. The fusion count is a loop-nesting deduction, not a Julia timing result.
Neither is evidence that ANVL currently implements those features. Haskell's
semantic/implementation references, Scala's proposal/current semantics, Koka's
rolling book/historical calculus and Idris's warnings have different scopes.

## Decision-oriented handoff

All alternatives preserve approved ANVL arithmetic, source observations, identity,
authority and completion rules unless an explicit future owner decision changes
them. The comparison integrator is PROCESS-018; execution uses the existing B
consumer, not one new task per language. No candidate wins on sources alone.

| Recommendation / alternatives | Prerequisite and acceptance probe | Gate / reopen |
| --- | --- | --- |
| Library-first demand and array APIs: scalar/explicit loop baseline, pull/named combinators, inspectable shape/demand expansion | B2/B3/B8: freeze transform, shape/origin/size policy, demanded inputs and token/context budget. Literal outputs, early failures, overflow and retained-input negatives; measure actual tokens, repairs, allocation and time. | Before collection/callable API freeze. New syntax/evaluation policy needs approval. Reopen on a real consumer's complexity, unexpected work or measured retention. |
| Retain nominal boundaries; compare low-cost abstractions: ordinary wrappers/free functions, opaque/constrained APIs, explicit generated provider wiring | B4/B8/B9: two providers and two argument axes, checked constructors, representation escape and ambiguous extension. Preserve accepted identity/behavior, then compare build/code-size/repair cost and allocations. | Before public abstraction/resolution commitments. New dispatch/opaque/implicit policy needs approval. Reopen on wrapper cost or evolution failure. |
| Compare restricted control before general handlers: current closed effects/callbacks, library-scoped completion, single-use checker-visible resumptions | B3/B5/B6: freeze effect/authority and cleanup ownership. Zero/one/repeated/escaped control plus denied operations and literal irreversible-effect histories. General handlers remain a serious comparator, not automatic adoption. | Before effect/resource-control changes. Existing authority gate remains. Reopen for actual duplication/expressivity need or a control/lifetime defect. |
| Compare costs under equal observations: ordinary update/copy, persistent/unique reuse, selectively cached/fused specialization | B2/B5/B10: retain shared versions and include cycles only where supported. Same answers/failures/effects first; operation counts, live/peak/RSS and cold/warm/code growth separately. | Existing memory/kernel consumer. No new collector, scheduler or backend selection here. Reopen on a measured allocation, recomputation or compile-growth bottleneck. |
| Use selective assurance: affine/runtime-checked baseline, indexed/one-use wrappers, bounded checker-backed evidence | B4/B5/B8/B10: freeze property, trusted primitives/axioms and production mapping. Length/usage/erasure negatives, assumed-proof control, timeout and stale evidence. Measure obligations and repair effort. | Existing Decision 0037 scope gate before expanded proofs/tools; new type semantics separately approved. Reopen only for unique defect detection or demonstrated maintenance benefit. |

The synthesized alternatives above are hypotheses: an explicit baseline with a
machine-readable demand/shape/provider/obligation view could improve AI repairs
without hiding the underlying operation. Compare against the same baseline with
ordinary docs and equal context budgets. A view that merely duplicates information,
becomes stale or costs more to maintain should lose. Do not claim novelty, grant
authority to suggestions, or assume smarter agents remove semantic obligations.

Historical overlap remains under RI-ADT, RI-EFFECT-POLYMORPHISM,
RI-LINEAR-RESOURCES and RI-PERSISTENT-STRUCTURES in the
[existing portfolio](../../research/recovered-ideas-portfolio-2026.json).
Reuse the [array](array-screening.md), [callable](callable-screening.md),
[concise API](dynamic-api-screening.md), [memory](../memory-model-001/concurrency-comparison-plan.md)
and [proof](bend-lean.md) comparisons. No catalogue or frontier identifiers added.

## Execution, access and next evidence

Read-only current Windows PATH query returned no ghc/ghci/scala/scalac/julia/
dyalog/apl/koka/idris2 executable. This is not a machine-wide absence claim or
reason to defer all relevant work. No compiler or dependency was installed.
The initial Iverson essay wrapper returned no text; the linked chapter supplied
usable primary content. Large reference pages were inspected by selected section,
not claimed as line-by-line whole-language audits.

No redundant host truth-table test or unrelated regression replay is counted as
new language evidence. During C3, B2/B3 must select an actual current-host pipeline/
shape/fusion comparison, B4 must choose a two-provider/identity probe, and B5/B6
must decide a feasible ownership/control comparison under the already available
toolchains. Freeze inputs, budgets, oracles and meaningful fault controls before
execution. A foreign replay still needs a pinned implementation; real collector,
handler or proof claims cannot be replaced by a simulation. Existing approved
numeric/effect tests and earlier witnesses remain reusable at their exact scopes.
