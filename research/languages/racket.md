# Racket

C1 selected-mechanism screening: 2026-09-29. Selected rolling official guide and
reference sections; no pinned Racket compiler, macro or sandbox execution.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources, strengths and limits

- [Pattern macros, section 16.1.2](https://docs.racket-lang.org/guide/pattern-macros.html):
  lexical scope distinguishes macro-introduced bindings from caller bindings.
  Its swap example exposes the wrong result from naive textual capture.
- [Compile/run phases, section 16.2.5](https://docs.racket-lang.org/guide/stx-phases.html):
  a runtime helper is not automatically available to an expansion; explicit
  phase imports are needed. Interactive interleaving is not the same as module
  compilation. The documentation supplies a failing helper example.
- [Sandbox evaluation, section 14.12](https://docs.racket-lang.org/reference/Sandboxed_Evaluation.html):
  returned values or exceptions can execute behavior during printing/equality;
  the host must handle them safely. Shallow limits do not cover all descendant
  work. Runtime/package vulnerabilities remain a trust boundary and the guide
  recommends additional OS containment.
- [Language ecosystem](https://www.racket-lang.org/languages.html) is breadth
  context for DSL reuse, not evidence that any particular extension is worthwhile.

**Boundary:** hygiene, phase correctness, bounded execution and authorization are
separate. Scheme supplies historical macro lineage; this pass did not establish
comparative historical adoption, a universal DSL advantage or a security audit.

## ANVL hypothesis and overlap

F18/F28/F29/F34; B3/B6/B7/B8/B9/B10, P07/P09. Reuse
[constant-engine research](../../experiments/constant-engine-001/research.json),
RI-TYPED-STAGING and the
[shared tooling comparison](../../experiments/process-018/live-tooling-screening.md).
Scheme/CLU library abstraction and Zig/C++ staging are serious alternatives.
No second macro portfolio or changed build-authority rule.

**Hypothesis:** ordinary libraries or checked generators plus an inspectable,
source-mapped expansion may provide useful DSL ergonomics before core syntax
extension is justified. Same validation workload; compare library/generated/
bounded-extension candidates. Include name capture, duplicated effectful input,
wrong phase, malformed generated source, denied host I/O and descendant work.
A data-only diagnostic must not invoke untrusted printers in the trusted host.

**Disposition/owner:** library/generated baseline first; B6/B8/B9 before repeated
notation friction or macro authority, B7/B10 for host/resource guarantees.
Prerequisites: common source/effect contract, exact expansion/phase inputs,
source mappings and independently expected outputs/events. Accept preserved
bindings and effects, bounded work and useful source diagnostics before measuring
total source/repair/compile cost. New syntax, dependencies or build authority
requires approval. Reopen on demonstrated library friction or lost diagnostics.

## Remaining evidence

No macro benchmark, runtime containment qualification or agent usability result.
Current generated-source/diagnostic boundaries are feasible C3 inputs; general
Racket syntax machinery and inspector-based security are not automatically ANVL's.

## 2026-10-12 check

No corrections to the statements above. Version context: the current release is
Racket 9.3 (August 2026, [download page](https://download.racket-lang.org/)); since
8.18 the website distributes only Racket CS bundles, and threads can join parallel
thread pools on CS ([threads reference](https://docs.racket-lang.org/reference/threads.html)).
The matrix record/details carry these updates; no Racket execution.
