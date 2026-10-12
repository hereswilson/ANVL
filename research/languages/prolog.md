# Prolog

Screened 2026-09-29: tabled relational search, changing facts and bounded answers
for B6/B8/B9/B10 (F23/F24/F32/F34, P01/P02/P03). SWI-Prolog is the selected
implementation reference, not a specification of all Prolog systems or ISO Prolog.

[Index](README.md) · [Comparison and ANVL replay](../../experiments/process-018/declarative-screening.md)

## Primary evidence, scope and contrary cases

Rolling official SWI-Prolog manual, accessed on the screening date; inspected the
following sections, not the full compiler, constraint libraries or ecosystem.
The served pages identify a 10.1.16 site runtime; this is not an executed compiler
pin. No Prolog command was found on the current Windows PATH; none was installed.

- [Tabled execution overview](https://www.swi-prolog.org/pldoc/man?section=tabling):
  memoized answers and suspended recursive calls avoid repeated work and ordinary
  left-recursion loops. Costs include stored tables and stale answers after facts
  change without the relevant update mechanism. Goal-directed work can avoid facts
  an eager closure would compute. This does not establish a universal speed winner.
- [Impure programs](https://www.swi-prolog.org/pldoc/man?section=tnotpure): the
  documented correctness/termination conditions exclude unbounded terms, effects
  and pruning. Cutting an incomplete tabled goal can leave incomplete answers.
  Dynamic SCC scheduling reduces some interactions but does not make arbitrary
  impure search declaratively safe.
- [Incremental tabling](https://www.swi-prolog.org/pldoc/man?section=tabling-incremental):
  designated dynamic and tabled predicates participate in a dependency graph.
  Updates invalidate dependent tables; demand triggers reevaluation, and unchanged
  answers can prevent further work. Invalidation remains table-granular in this
  documented scheme; incremental does not mean free or tuple-local updates.
- [Restraints](https://www.swi-prolog.org/pldoc/man?section=tabling-restraints),
  including answer-count and tripwire behavior: bounded answers can retain an
  undefined condition rather than silently pretending to be complete. Warning
  or a handled tripwire may continue computation; a configured warning is not
  a hard resource cap. General terms/numbers still permit unbounded search.
- [Well-founded semantics](https://www.swi-prolog.org/pldoc/man?section=WFS),
  introductory algorithm: tabled negation supports conditional/undefined answers.
  It is not equivalent to declaring an unresolved goal false. No broad inference
  is drawn from outdated comments attached to these live manual pages.

These documented restrictions supply contrary evidence. No controlled adoption
history, implementation defect survey, foreign-runtime benchmark or new proof
was completed. Relational clarity and search completeness are different questions.

## Overlap and falsifiable improvement

Reuse HC-DECLARATIVE-FIXPOINTS and RI-DECLARATIVE-ADVICE with
[Datalog/Souffle](datalog-souffle.md), ANVL's effect worklist and semantic graph.
[Common Lisp](common-lisp.md) offers a different recovery mechanism; neither an
error handler nor a proof of a proposition grants permission to act.

Our hypothesis: demand-scoped queries with explicit completeness and derivation
metadata can improve semantic-tool explanations without moving public language
authority into a general search engine. Baseline: ordinary bounded Rust analysis
with full recomputation. Serious alternative: finite stratified rule evaluation.
Synthesized alternative: demanded finite queries whose derivations are checked
against the bound input/rules. Compare the same requested answers, not a partial
search against a full closure. The shared dossier's alternate-path deletion,
negative-cycle and exhaustion cases can falsify stale or falsely complete results.

Agents may propose predicates or queries; input modes, terms, premises, fact
versions and denied external effects still need validation. A confidence score
does not turn an unresolved result into false, safe or authorized.

## Disposition and next evidence

**Retain current bounded analysis; compare an internal finite/query layer only
at an actual consumer; defer public logic syntax and general search runtime.**
PROCESS-018 owns screening; B6 owns fragment/effect/completeness semantics, B8
owns explanations, B9 owns invalidation, B10 owns independent correspondence.
The shared six-test replay concerns current ANVL analyses, not Prolog behavior.

Before analysis-interface freeze, pin an implementation and input fragment,
update/negation policy and numeric budgets; use literal graph answers and an
independent recomputation control. Reopen on a measured analysis/diagnostic need,
not a claim that memoization solves all recursion. Dependency, public semantic
and formal-scope changes retain approval gates. C1 is scoped; deeper batch work,
deletion correctness and comparative resource costs remain open.

## B8 follow-through — 2026-09-29

[B8's finite-query review](../../experiments/process-018/tooling-query-review.md)
executes the shared current-analysis comparison without installing Prolog.
Demanded answers with exact snapshot/derivation checks are correct on the bounded
corpus but costly for whole-graph queries; a sparse result does not remove input
admission and binding cost. Deletion histories use fresh recomputation, not an
incremental table algorithm. Keep this distinction when applying the documented
invalidation lessons. Retain current ANVL worklists; B8/B9 may compare shared
snapshot and demanded explanation designs at the actual tooling consumer.
No general search/negation semantics or human repair benefit is established.

## 2026-10-12 check

No corrections. The swi-prolog.org manual pages cited above could not be
re-read today (the fetch tool's permission prompt went unanswered), so the
2026-09-29 statements stand as dated. Recorded separately: the swipl-devel
master `VERSION` file reads 10.1.18 (development series), and ISO/IEC
13211-1:1995 (Part 1, general core) was confirmed in 2024 with corrigenda
Cor 1:2007, Cor 2:2012 and Cor 3:2017. The matrix detail record now also
cites SWI library sources for `yall` lambdas (explicit `{Free}` sharing,
copy at call time), `library(apply)` partial application and `partition/4`,
`list_to_set/2` and `predsort/3`. These are SWI-Prolog libraries, not ISO.
