# Pharo/Smalltalk

C1 selected-mechanism screening: 2026-09-29. Pharo represents selected Smalltalk
live-development ideas, not all Smalltalk implementations. Historical Pharo 9
book sections and rolling project description; no VM/image execution.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources, strengths and limits

- [Pharo 9 by Example, 2022-03-26](https://books.pharo.org/pharo-by-example9/pdf/2022-03-26-index.pdf),
  sections 2.2, 6.15 and 7.8-7.9: image state, change history and source files have
  different roles. The debugger permits inspection and edits in a real execution
  context. Its game example specifically needs a fresh instance after fixing
  initialization because existing blocks retain old logic. The image and Git
  working copy are distinct; Iceberg coordinates them, and Metacello supports
  loading declared project dependencies into a fresh image.
- [Project overview](https://pharo.org/) describes live development and method
  restart. That is a capability statement, not measured productivity or safe
  production rollback. The older book's concrete mechanisms are not a complete
  description or qualification of today's release.

**Boundary/inference:** source edits, existing object state, captured code,
external effects and deployment artifacts can diverge. Restarting an activation
does not undo an external operation. Saving an image is not proof of a clean,
reproducible build, nor permission to alter production.

## ANVL hypothesis and overlap

F27/F32/F34; B8/B9/B10. RI-LIVE-ENVIRONMENT owns the existing M7/proof-application
route; Interlisp/Self/Julia offer overlapping history, invalidation and code-
visibility lessons. Reuse
[recovery evidence](../../experiments/recovery-closure-001/results.json) and the
[shared comparison](../../experiments/process-018/live-tooling-screening.md).
Recovery and live development remain different questions.

**Hypothesis:** replayable isolated inspection with immutable source/state
generations can shorten feedback while retaining cold rebuild as the authority
baseline. Compare rebuild/restart, identity-bound incremental rebuild and isolated
live sessions. Seed a retained old closure, changed initialization, dependent
edits and forbidden mutation. Require declared warm-state and cold-replay results,
plus separate external-effect accounting, before latency/retention/repair scoring.

**Disposition/owner:** retain current read-only analysis and checked edits; compare
at B8/RI-LIVE-ENVIRONMENT before new live-state authority. B9/B10 qualify package
and optimized-observation interactions. Prerequisites: pinned runtime/source/
configuration, capture/migration policy and independent output/effect oracle.
New image runtime, live code replacement or production mutation needs approval.
Reopen for a concrete interactive consumer, cold/warm mismatch or stale state.

## Remaining evidence

No current Pharo VM, state-migration, image-security or deployment benchmark.
The initialization example is documented contrary evidence, not an allegation
that all live systems fail. ANVL service replay below is in-memory source-tooling
evidence, not a Pharo image or native hot-reload test.

## 2026-10-12 check

- Release context: Pharo 13 was released on 2025-05-21 (13.1 on 2025-06-26); Pharo
  14 had a delay notice on 2026-06-29 and is not yet released
  ([Pharo news](https://pharo.org/news)). The Pharo 9 book sections cited above
  predate both releases; their mechanisms are not re-qualified for Pharo 13/14.
- Matrix correction: `F23.conditions_restarts` is now `partial` rather than
  `language`. Deep into Pharo's handler actions (return:, retry, resume: for
  resumable exceptions, pass, outer, resignalAs:) are fixed protocol choices; the
  signaling site does not publish named recovery choices as Common Lisp restarts do.
- No corrections to the prose above.
