# OCaml

Initial catalogue entry: 2026-09-29. Imported source summary from the 2026-09-06 inventory and its 2026-09-25 routing review. The separately dated screening below adds fresh selected-source evidence, not a compiler review.
This is a selected-question record, not a complete language assessment.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Recorded knowledge

OCaml: [5.4 manual](https://ocaml.org/manual/5.4/index.html)

Inference, algebraic variants, modules, objects, labeled arguments, polymorphic variants, GADTs and parallel-programming semantics.

**Source boundary:** Module abstraction and object abstraction solve overlapping but distinct problems; runtime facilities need separate testing.

## Candidate integration

**Hypothesis, not a feature decision:** Inference and strong abstraction without exposing representations.

- Shared capabilities: F03/F09/F15/F17/F18. Reuse B3/B4/B9 in the [batch audit](../feature-design-evidence-audit-2026.md#shared-comparison-batches-routing-labels-not-new-tasks).
- Existing context/evidence: [owning research or workload](../../experiments/type-system-001/research.json); its historical scope and limitations still apply.
- **Discriminating comparison:** Compare a private-invariant module and labelled API with current records/functions. Probe representation escape, ambiguous inference and incompatible interfaces; measure diagnostic/annotation cost and separate compilation.
- **Disposition:** candidate comparison; unrun in this record, not approved integration.
- **Activation / owner:** the named batch's existing owner at this trigger: Before public module/type abstraction or call-resolution freeze.

## 2026-09-29 scoped screening: abstraction and labelled application

Fresh primary-source inspection: OCaml **5.4** [module-system chapter](https://ocaml.org/manual/5.4/moduleexamples.html),
structures/signatures/functors/type abstraction/separate compilation, and
[expression reference](https://ocaml.org/manual/5.4/expr.html), function application
and exception handling. The separate labelled-arguments tutorial timed out on
repeated access; the reference supplies the application rules. No OCaml compiler
was installed/run; no claim to have reviewed all 5.4 or a newer release.

Strength: abstract signatures let clients use operations without depending on
private representation; functor parameters can carry a comparison operation and
associated type. The module chapter also gives a useful contrary example: hiding
an element-type equality makes a valid string-set client fail. Restoring the
equality fixes the interface without exposing its internal set representation.
Module opens can also obscure identifier origins. These are abstraction/ergonomic
tradeoffs, not a reason to reject modularity.

Labels match parameters independently of position (with exceptions for repeated
or absent labels); expression-evaluation order is unspecified. Optional defaults,
partial application and known function types interact. That is not ANVL's
accepted left-to-right call contract. Copying labelled syntax must not silently
copy the surrounding semantics. The searched contrary evidence is these official
examples/rules, not a comprehensive bug-tracker or usability-study review.

Overlap: abstract signatures, [CLU](clu.md) clusters and [Gleam](gleam.md) opaque
constructors pursue related encapsulation goals. Module functors are not simply
another spelling for every trait, class or runtime dispatch mechanism. Labels
overlap with options-record readability, but introduce call-resolution questions.

Hypothesis: retain explicit public type relationships while hiding representation;
use current private records/functions as the control. For ergonomic calls compare
options records, labels and a compact semantic view under the **same ANVL order**.
The [shared comparison](../../experiments/process-018/callable-screening.md)
supplies the valid/invalid-client and side-effect-order falsifiers. Track rejected
valid programs, annotation/repair cost, separate compilation and code size before
selecting a richer abstraction. Better tooling might explain lost equalities;
it cannot make two intentionally distinct invariant-bearing types interchangeable.

**Disposition: reuse explicit abstraction contracts; defer functors/labels and
decline importing unspecified evaluation order.** PROCESS-018 owns screening;
B4 owns the two-provider/type-equality witness before interface/type-identity
freeze, B3 owns defaults/call-resolution tests, B9 owns separate-build validation.
Required prerequisites are a consumer port and versioned candidate implementations;
new semantics need owner approval. Reopen on an actual insufficient interface or
a measured equal-contract ergonomic benefit. Detailed variance, generativity and
effect-handler comparisons remain later scoped research, not C1 completion claims.

## Remaining evidence and upkeep

2026-09-29 B4 follow-through: [the abstraction review](../../experiments/process-018/abstraction-review.md)
rechecks 5.4 public type equality/generative functors and selected GADT evaluator,
inference and refutation sections. The Rust host port demonstrates a valid public
equality and rejects its omission; it does not execute OCaml or select functors/
GADTs. Advanced relations remain gated by a typed evaluator/pipeline consumer,
annotation/escape/budget evidence and existing semantic/proof approvals.

2026-09-29 B3 follow-through: [the shared review](../../experiments/process-018/callable-screening.md#b3-research-synthesis-and-review-disposition--2026-09-29)
reuses these 5.4 label/currying/order findings alongside C#/Python contrasts.
The current ANVL record-source-order replay passed, but no OCaml execution,
label/default adoption or ergonomic improvement was measured. B3 retains the
once-only written-order baseline; B4 still owns variance/type-identity review.

The inherited findings are evidence of documented mechanisms, not of ANVL benefit.
The dated screening adds selected 5.4 semantics and contrary examples; compiler
implementation inspection and fair ANVL measurements remain open. Follow the
[index's evidence workflow](README.md#evidence-and-disposition) before promotion;
link exact results and decisions here rather than copying them. Existing accepted
ANVL mechanisms remain the baseline. Update feature support only in the inventory
when production-path evidence changes.

## B6 effects follow-through — 2026-09-29

[The B6 review](../../experiments/process-018/failure-effects-review.md) examines
the 5.4 implementation description of fibers/control inversion and its contrary
boundaries: unhandled effects, at-most versus at-least-once continuation use,
and crossing C callbacks. No OCaml execution or measured cost result follows.
B3/B5/B6 retains a zero/one/repeated/abandoned-resumption comparison against explicit
state/callbacks before any ANVL handler or continuation-layout approval.

## 2026-10-12 check

No corrections to the statements above; they remain dated 5.4 findings. Version
context: OCaml 5.5.1 (2026-09-05) is the current release. OCaml 5.5.0 added
module-dependent functions ("modular explicits"). They take modules as explicit
arguments, and only statically known ones; the release notes do not mention
implicit resolution. Deep-handler `match ... with effect` syntax has existed
since 5.3. The 5.5 manual still says the compiler does not statically ensure
that effects are handled. Polymorphic `compare`/`=` are now documented as
aliases of the `Repr` module (since 5.4). They raise `Invalid_argument` on
functional values, `compare` orders `nan` below all other floats, and `=` treats
`nan` as unequal to itself. Detail claims are in
`language-matrix/details/ocaml.json`.
