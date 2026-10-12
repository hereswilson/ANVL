# Dafny

C1 selected-mechanism screening: 2026-09-29. Rolling official documentation;
no exact current binary version, compiler execution or whole-language review.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources, strengths and limits

The inherited [2014 design report](https://arxiv.org/abs/1412.4395) remains historical,
not newly fully reviewed. Fresh selected reading:
[reference](https://dafny.org/dafny/DafnyRef/DafnyRef), sections 11.2.4, 11.2.22 and
13.6.1.8; [verification optimization](https://dafny.org/dafny/VerificationOptimization/VerificationOptimization),
variability, difficult assertions and encapsulation.

Useful mechanism: auditable assumptions beside modular specifications.
Skipped/assumed/foreign bodies require different confidence than checked ones.
An audit can exit successfully while reporting findings; this is not a clean
verification result. The tool is documented as under development.

Contrary evidence: solver search can be brittle under small edits and upgrades;
the optimization guide gives a Z3-upgrade regression addressed with explicit
lemmas. No reproduction, current defect prevalence or ANVL proof-cost estimate
is claimed. Resource variation and unresolved goals matter alongside wall time.

## Overlap and improvement hypothesis

F02/F24/F34; P02/P04/P08; B6/B8/B10. [SPARK](ada-spark.md),
[Eiffel](eiffel.md), [Bend 2](bend2.md) and [Lean](lean.md) share specification
concerns but differ in checking, execution and trust. Use the
[shared audit](../../experiments/process-018/assurance-screening.md) and existing
[mechanized research](../../experiments/mechanized-assurance-001/research.json),
not another verification feature.

**Hypothesis:** a requirement-bound assumption/result view can improve repairs
without demanding full proofs. Test-only acceptance and reviewed explicit
contracts are serious simpler alternatives. Automatically completing a proof is
not success if the requirement was weakened.

## Disposition and next evidence

- Reuse assumption accounting and honest unknown/timeout reporting; no Dafny
  dependency, new ANVL proof syntax or solver choice.
- Owner: B6/B10 assurance owner, B8 for user feedback; before assurance promotion.
- Prerequisite: freeze one loop/operation, intended result and frame/failure
  obligations independently of its implementation.
- Compare weak and adequate specifications: sortedness alone accepts an empty
  sorting result, whereas multiset preservation rejects it. Include duplicate
  inputs, an assumed foreign body and deliberate setup failure.
- Record correct-task effort, missed faults, unsupported goals and (if SMT is
  separately selected) repeated seed/resource sensitivity. Timeout is not proof;
  an audit exit code is not a substitute for reading its findings.
- Reopen on changed assumptions, proof strategy or implementation mapping.
  Decision 0037 amendment remains required for expanded formal scope; no new
  proof run is authorized by this language record.

## 2026-10-12 check

No corrections. The GitHub releases page marks Dafny 4.11.0 as the latest
release (nightlies continue); the rendered reference is labelled "Development
version" and still names Dafny 4.0 (February 2023) as the latest major language
version. The matrix detail record now also cites the reference sources for
`T(==)` equality support and variance annotations, the statements chapter for
`:-` propagation, `expect` halting and the absence of try/catch, `Std.Wrappers`
and the quick reference for implicit datatype discriminators, destructors and
structural equality. Two GitHub documentation fetches were rate-limited, so
datatype update, lambda capture and standard-library sorting were not rechecked.
