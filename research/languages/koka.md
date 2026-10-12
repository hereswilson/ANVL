# Koka

C1 selected-mechanism screening: 2026-09-29. Selected rolling book and historical
Perceus technical-report sections; no compiler, collector or handler execution.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources, strengths and limits

- [Koka book](https://koka-lang.github.io/koka/doc/book.html), handler/resource
  sections: library-defined control can resume zero, one or multiple times.
  Cleanup on normal return misses non-resumption; multiple resumption can repeat
  cleanup. Raw control transfers finalization responsibility to the programmer.
  Linear-effect details retain a TODO. The page announces 3.2.8 (2026-09-17) while
  retaining a research/not-production-ready caveat; this is not a toolchain pin.
- [Perceus report](https://www.microsoft.com/en-us/research/wp-content/uploads/2020/11/perceus-tr-v1.pdf),
  retrieved title v2, 2020-11-29 despite v1 URL; selected sections 2.7 and 3:
  precise counting/reuse is developed for an eager functional setting. Its
  garbage-freedom calculus excludes mutable references; the then-implementation
  leaves mutable cycles to explicit breaking. That historical limit is not a
  verified statement about every current release.

Strength: inferred effects and handlers can factor reusable control; reuse
analysis can connect functional structure to in-place implementation. Contrary
boundaries: effect typing alone is neither OS authority nor a bound on retained
continuations, repeated effects or cyclic memory. A core theorem and real resource
cleanup are different scopes. No universal collector or handler winner follows.

## ANVL hypothesis and overlap

F07/F19/F21/F23/F24/F25; B3/B5/B6/B10, P01/P03/P08. Reuse
[effect research](../../experiments/effect-contract-resource-001/research.json),
[concurrency/memory comparison](../../experiments/memory-model-001/concurrency-comparison-plan.md)
and [shared screening](../../experiments/process-018/evaluation-abstraction-screening.md).
RI-EFFECT-POLYMORPHISM and RI-PERSISTENT-STRUCTURES own the historical links;
Scheme/Common Lisp/Haskell supply control/recovery alternatives, Rust/Futhark
supply ownership/reuse. No new runtime portfolio.

**Hypothesis:** explicit callbacks/closed effects plus restricted single-use
control and checker-visible lifetime summaries may capture common handler
benefits with less resource ambiguity. Compare against general handlers under
equal effect and completion contracts; use zero/one/repeated/escaped resumption,
body/cleanup failure and a denied host operation. A duplicated irreversible
effect or missing/double release rejects the candidate before cost comparisons.
Compare owned update versus persistent reuse separately, with shared versions
and mutable cycles where actually supported.

**Disposition/owner:** B3/B5/B6 before effect identity/handler/resource API change;
B10 audits theorem assumptions and production mapping. Prerequisites: resumption/
ownership rules, literal histories and pinned implementation. Runtime/effect
changes, new tools and expanded proofs require existing gates. Reopen for actual
API duplication or measured allocation/retention issues.

## Remaining evidence

No current Koka cycle-policy, benchmark or async-library qualification. The book's
research/TODO boundaries and historical model limits are retained explicitly.
C3 can compare current callbacks, completion records and owned/shared updates;
it must not call a truth-table model a real handler or collector implementation.

## B6 decision-focused follow-through — 2026-09-29

[The B6 review](../../experiments/process-018/failure-effects-review.md) rechecks
the rolling book's initially/finally/raw-control boundaries alongside OCaml's
one-shot discipline. Effect polymorphism/control inversion remain useful candidates;
zero/one/multiple resumption and abandoned-resource obligations are not interchangeable.
ANVL retains closed summaries now. B3/B5/B6 must compare a real callback/task/search
consumer before admitting rows/handlers. New host cleanup witnesses are Java,
not Koka execution, Perceus measurements or evidence of ANVL handler support.

## 2026-10-12 check

No corrections to existing statements. Version detail added: the rolling book
announces v3.2.8 (2026-09-17, initial `std/async`), but the GitHub README and
Releases sidebar still listed v3.2.3 (2026-03-17) as the latest published
release on 2026-10-12. The book's linear-effect and named/scoped-handler
sections are still TODO; the spec grammar still lists `interface`, `break`,
`continue` and `unsafe` as future reserved words. New detail claims cover
match guards, copy-constructor update, run-time pattern-match failure
(`ExnPattern`), fixed-length vectors with `at` returning `maybe`, and
compiler-resolved implicit parameters (`?cmp`) with unique-solution resolution
(PLDI'26). No execution.
