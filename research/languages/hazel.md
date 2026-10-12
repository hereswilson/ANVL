# Hazel

C1 selected-mechanism screening: 2026-09-29. Selected 2024 contextualization and
2025 material-obligation paper sections plus current project scope; no Hazel
runtime, model-completion trial or paper artifact reproduction.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources, strengths and limits

- [Typed-hole contextualization, arXiv v1, 2024-09-02](https://arxiv.org/html/2409.00921v1),
  sections 2.8-2.9, 3-5: static types/headers and error feedback help selected
  MVU completion tasks. Limits include five small applications, helper availability,
  a close TypeScript translation and simplistic retrieval. The authors cannot
  significantly distinguish selected from exhaustive context here. The rendered
  HTML section 2.8.2 says 320 trials but lists 8 x 5 x 20 = 800; reconcile with
  the artifact before reusing any aggregate rate. The PDF fetch exceeded the
  tool's size limit; this is a rendering/source discrepancy, not a verified
  error in the experiment data.
- [Material obligations, arXiv v2, 2025-09-11](https://arxiv.org/pdf/2508.16848v2),
  introduction and sections 5.1-5.3: exposing unresolved syntax can retain editor
  structure without selecting a concrete repair. Nine participants reported mixed
  usability; modification tasks and hard-to-dismiss placeholders caused trouble.
  Small/self-selected sampling, unfamiliar syntax and prototype bugs limit transfer.
  This was not a proof audit or full appendix review.
- [Project scope](https://hazel.org/) defines meaningful incomplete states, including
  partial execution. Its 2025 incremental-typing paper is a lead, not reviewed
  implementation/performance evidence in this screening.

**Boundary:** syntactic structure, type consistency, intended behavior, completed
build and authority are different properties. No partial ANVL build or inferred
repair is approved here. The research dates must not become present-model
performance promises.

## ANVL hypothesis and overlap

F07/F32/F34; B1/B8/B10, P01/P02/P09. Reuse
[type research](../../experiments/type-system-001/research.json),
[verified-change research](../../experiments/verified-change-001/research.json)
and the [shared comparison/replay](../../experiments/process-018/live-tooling-screening.md).
Interlisp assistance and existing bounded semantic slices are overlapping
capabilities; material obligations are a possible presentation, not another parser
implementation mandate. HC-VIEW-UPDATE and HC-ASSUMPTION-MAINTENANCE apply.

**Hypothesis:** exact-source-bound type/effect/obligation context plus ordinary
diagnostics improves total verified repair versus realistic lexical/search
context; a combined bounded view is a serious challenger. Include same-name
confounders, wrong/stale contexts, absent useful helpers and deletion/reordering
edits. Both wrong and right same-typed candidates are required; acceptance by the
typechecker alone cannot score intended behavior. Allow read-only obligations to
be revised/dismissed without silently accepting repairs.

**Disposition/owner:** retain current incomplete-analysis/complete-build boundary;
compare at B8/P01/P09 before context or editor API expansion. Prerequisites:
frozen representative tasks, hidden behavioral oracles, equal model/tutorial/
budgets and explicit context identity. Reject authority/build/snapshot failures
before token/time scores. New grammar, runtime or model usage needs applicable
approval. Reopen for a real repair bottleneck or stale-context counterexample.

## Remaining evidence

Three current ANVL service tests are registered in the shared dossier, with
limits separating build-path checks from independent semantics or user intent.
No broad AI productivity, human study, current retrieval ranking or executable
hole semantics result is established for ANVL.

## 2026-10-12 check

Re-read hazel.org, the dev README/releases, the dev basic reference and module
notes, the OOPSLA 2026 Hazel Lab paper, the OOPSLA 2023 pattern-matching paper,
and the term grammar, transition rules and builtin modules at the already-pinned
commit 9b3f183. No execution. The broad record is now a documented review: all
cells are classified except package management (F31), which the inspected
material does not document.

- Corrections (detail claims): loop forms unknown → absent (no loop/exit
  constructor in the pinned grammar); records partial → language (labeled tuples
  with `.label` projection); fixed/growable arrays unknown → absent;
  `F15.generic_types` language → partial (no type-application constructor, so
  user-declared parameterized types are not established; implicit polymorphism
  is stated as not yet supported); exceptions partial → absent (failures become
  error holes, there is no handler form); structured diagnostics tooling →
  partial (CLI `analyze` prints text locations; JSON is documented only for
  grading); resource scope, FFI and structured tasks unknown → absent.
- Broad cells F14, F20, F22, F26, F27 and F30 moved from unknown to absent,
  bounded to the pinned grammar and builtin registry; Hazel is described by its
  authors as a pure language.
- The 2025-07 GitHub tag "Hazel 3 (V1)" is a record-keeping snapshot; the rolling
  dev build remains the subject. The `docs/overview.md` architecture page still
  describes the older hazelcore/hazelweb layout and is historical context only.
- Left alone and flagged: `F24.contracts` (partial) cites typed-hole obligations,
  which do not establish pre/postconditions; the S2 trial-count discrepancy.
