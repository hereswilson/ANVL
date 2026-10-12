# Datalog / Souffle

Screened 2026-09-29: finite recursive analysis, negation and explainable results
for B6/B8/B9/B10 (F24/F32/F34, P01/P02/P03). This family entry distinguishes the
restricted Datalog fragment from Souffle's more expressive implementation.

[Index](README.md) · [Comparison and ANVL replay](../../experiments/process-018/declarative-screening.md)

## Primary evidence and contrary search

Official rolling documentation accessed 2026-09-29; pages report site generation
July 12, 2026, not a compiler version. No Souffle command was found on the current
Windows PATH; no dependency was installed or foreign program run.

[Tutorial](https://souffle-lang.github.io/tutorial), introduction, transitive
closure, dataflow and arithmetic sections: the restricted finite, functor-free
setting is distinct from Souffle's arithmetic extensions, which can express
nonterminating generation. Recursive rules make dependency relations explicit,
but compact source is not a resource bound. Implementations differ; the tutorial
does not define one universal Datalog standard. We did not inspect every type,
component, backend or optimizer.

[Rules](https://souffle-lang.github.io/rules), negation section: negated literals
do not ground variables and negative dependency cycles must be stratifiable.
An explicit domain is needed for variables used only negatively.
[Aggregates](https://souffle-lang.github.io/aggregates), examples and restrictions:
an empty minimum can leave no satisfied result, the minimizing witness cannot
simply escape an aggregate scope, and nested aggregates are disallowed in this
reference. These are contract/expressiveness limits, not evidence that all
Datalog implementations have identical behavior.

[Provenance](https://souffle-lang.github.io/provenance), explanation interface
and internals: positive results can receive minimal-height proof trees, with
depth-limited expansion and retained evaluation metadata. Explaining absence
requires user-supplied rule/free-variable choices for a partial explanation.
This distinction prevents treating a short positive witness as a universal
proof of non-existence. We did not reproduce provenance overhead, audit all
supported value types or establish a canonical choice among equal-height trees.

Contrary evidence comes from the project's own termination, negation, aggregation
and explanation limits. HC-DECLARATIVE-FIXPOINTS preserves the earlier historical
lineage; this is not a fresh review of its entire foundational paper or a causal
account of adoption. Polonius is already a comparator in ANVL's memory research,
not proof that a declarative engine is the best implementation here.

## Overlap and improvement hypothesis

[Prolog](prolog.md) tabling is a goal-directed alternative; current Rust effect
and dependency analyses supply a baseline. Reuse one finite-analysis comparison,
not a public feature for each syntax. Provenance overlaps semantic-tool context,
but a derivation is not an authorization grant or proof of input authenticity.

Our hypothesis: make a narrow relation contract and independently checkable
explanations available while keeping execution strategy replaceable. Compare
Rust recomputation/worklist, finite stratified rules and demand-scoped checked
derivations. The shared dossier fixes the key counterexamples: alternate proof
removed versus last proof removed, a stale deny set, expanding values and a
truncated explanation. Measure demanded versus whole closure under equal outputs,
retained facts/bytes, update cost and repair clarity; reject silent incompleteness.

Modern code generation and agents can help author queries and inspect results,
but cannot remove join growth, domain/negation choices or provenance costs. Sparse
query speed must not hide the cost of building all inputs or proving completeness.

## Disposition and next evidence

**Reuse explicit finite facts and completeness/provenance boundaries; compare an
internal/library engine, not automatic core syntax adoption.** PROCESS-018 owns
screening; B6/B8 owns a real analysis query before interface freeze, B9 update
semantics, B10 independent correspondence. Current ANVL replay checks relevant
existing behavior, not Souffle execution or a new incremental engine.

Pin the rule fragment, compiler, fact domain/version, deletion/negation semantics,
explanation contract and numeric budgets before the larger comparison. No blanket
delay until language concurrency: a bounded compiler-analysis consumer already
exists and its next deep review must make an evidence-backed execute/defer choice.
Reopen on an actual cost/diagnostic gap; new dependencies/public semantics need
approval. C1 is scoped; no candidate win or full batch closure is claimed.

## B8 follow-through — 2026-09-29

[B8's finite-query review](../../experiments/process-018/tooling-query-review.md)
now executes worklist, specialized bottom-up rules and demanded checked derivations.
All4096 finite graphs agree with an independent oracle; current source summaries
also match. The small rule table wins tiny edit-rebuild fixtures but scans more
work on larger chains/rings. This is not a Souffle or optimized semi-naive benchmark.
Retain the production worklist; preserve finite input, provenance and explicit
absence boundaries. B8/B9 owns any indexed-engine or persistent-query follow-up.
The closed fragment rejects unsupported negative-recursive/growing program IDs;
it is not a general stratifier or termination checker.

## 2026-10-12 check

No corrections. The GitHub releases page marks Souffle 2.5 as the latest
release. The documentation site required an unanswered permission prompt, so
the same pages were re-read from their markdown sources in the
`souffle-lang.github.io` repository: Types (four primitive types; subtypes,
equivalence/union types, recursive records and ADTs; no function-valued
types), Components (parameterised, multiply inheriting, flattened at
instantiation), Aggregates (no nested aggregates; witness problem), Relations
(sets of ordered tuples; btree/brie/eqrel), Functors (purity and reentrancy
are unchecked obligations) and Subsumption (`<=` rules delete dominated tuples
under a declared partial order). The Rules page and its negation section were
not re-read.
