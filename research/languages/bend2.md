# Bend 2

C1 selected-mechanism screening: 2026-09-29. Rolling main, not Bend 1/HVM.
Selected guide/implementation review; no Bend build, benchmark or proof replay.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources, strengths and limits

The [dossier](../../experiments/process-018/bend-lean.md) owns the earlier selected
checker/translation inspection and unavailable-paper limits. Fresh reading of
the [guide](https://github.com/bendlang/bend/blob/main/guide/GUIDE.md) covers
quantities, templates and laws/proofs. Its human-owned law/separate-proof workflow
is interesting; its translation to the secondary checker is explicitly unproved.
No broad bug-free claim transfers to unstated requirements or machine behavior.

The earlier CLI 2.0.34 / website 2.0.32 observation was not a frozen release.
Pin a commit, dependency closure and target before any execution. We have not
established language-wide correctness, performance or usability.

## Overlap and improvement hypothesis

Routes remain F01/F04/F06/F07/F15/F18/F19/F22-F28/F30-F34;
P01/P02/P04/P05/P09; existing B1-B10. The dossier groups quantities with
[Idris](idris2.md), packages with [Unison](unison.md), effects with [Koka](koka.md)
and proofs with [Lean](lean.md)/[Dafny](dafny.md); no duplicate feature queue.

**Hypothesis:** protected requirements plus checkable implementation evidence
could outperform ordinary reviewed tests for selected critical operations.
The simpler baseline keeps independent tests and literal oracles. Protecting
only the law filename is insufficient if a referenced definition can change.
AI can propose proofs; it cannot silently own the requirement being proved.

## Disposition and next evidence

- Reuse the workflow and resource-aware API ideas as bounded comparisons, not
  adoption of Bend's theory, execution policy or mandatory proof model.
- The [seven-statement audit](../../experiments/process-018/assurance-screening.md)
  is now recorded. Existing Lean policy proofs do not establish actual cleanup
  events, concrete inout values or compiler translation correctness.
- Owner: existing B10 mechanized/certified-lowering owner; B2-B9 retain the
  dossier's activation points for other mechanisms.
- Before extension, freeze actual operation/target identity, independent
  requirement and assumptions; amend Decision 0037 for the proposed Decision
  0048 numeric trial. No Aeneas installation or Lean upgrade is authorized.
- Compare tests, a narrow implementation-linked checker and requirement-bound
  evidence. Reject weak laws, altered definitions/translations and stale results;
  measure unsupported scope and total correct-task cost, not proof count.
- Reopen on changed backend, primitive model, law, exporter or trusted build path.
  The existing Rust/direct-LLVM direction and accepted ANVL semantics remain.

[B10's completed follow-through](../../experiments/process-018/backend-assurance-review.md)
tests failure attribution and concrete-observation quality using the unchanged
ANVL model and current graph interpreters. It supports protecting requirements
and binding evidence, not Bend execution, a new proof scope or erased-runtime gain.

## 2026-10-12 check

Identity: "Bend 2" is the [bendlang/bend](https://github.com/bendlang/bend)
repository ("Bend 2: a fast language that blocks AI mistakes via proof"). It is
a new language, separate from [HigherOrderCO/Bend](https://github.com/HigherOrderCO/Bend)
(Bend 1, powered by HVM2), whose README does not mention Bend 2. Its README says
Bend 1 programs and HVM do not carry over. The CHANGELOG lists 2.0.0 (17
September 2026) through 2.0.25 (21 September 2026), and no GitHub release object
exists. The earlier CLI 2.0.34 / website 2.0.32 observation does not appear in
that changelog and remains unexplained.

Correction: packages are content hashes only. The README says the hub has no
names, versions, accounts or search yet. Also recorded from the README: no type
classes or traits; nothing is inferred; the compiler (not the kernel) is 99%
AI-written and not fully audited; the Lean formalization and bend.ts mismatch.
The guide could not be refetched today (client error, then rate limit), so
guide-only statements were not re-verified. No execution.
