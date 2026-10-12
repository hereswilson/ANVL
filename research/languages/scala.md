# Scala

C1 selected-mechanism screening: 2026-09-29. Selected Scala 3 references and
historical SIP-35 rationale; no compiler, ABI or zero-overhead qualification.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources and documented tradeoffs

- [Opaque aliases](https://docs.scala-lang.org/scala3/reference/other-new-features/opaques.html):
  the representation is transparent in its defining scope and abstract outside.
  Per-instance opaque members can have distinct identities. Inside the defining
  scope ordinary members can take precedence over extension methods.
- [Implicit resolution changes](https://docs.scala-lang.org/scala3/reference/changed-features/implicit-resolution.html):
  Scala 3 considers nesting and changes implicit search scope from Scala 2;
  deeper nesting can select a candidate instead of reporting the old ambiguity.
  Migration/source settings therefore belong in a reproducible comparison.
- [SIP-35](https://docs.scala-lang.org/sips/35.html), 2017 proposal:
  wrapper/value-class allocation and accidental interchange of aliases motivated
  compile-time abstraction. Its page explicitly says Scala 3 implemented changes;
  proposal-wide performance assertions are not measured guarantees for every use.

Strength: domain distinctions and contextual APIs can reduce repetitive plumbing.
Cost: abstraction visibility, resolution context and generated representation
interact. A useful opaque name is not a validating constructor by itself, and a
source-compatible implicit-context edit can change selected behavior. These are
focused objections, not a rejection of contextual abstraction.

## ANVL hypothesis and action

F12/F15/F16/F28/F29; B4/B6/B8/B9/B10. Reuse
[type research](../../experiments/type-system-001/research.json),
RI-ADT and the [shared screening](../../experiments/process-018/evaluation-abstraction-screening.md).
Overlap: OCaml/CLU representation hiding, Rust constrained APIs, Ruby lexical
lookup and Julia extension ambiguity. One two-provider corpus covers these.

**Hypothesis:** nominal wrappers with explicit ordinary operations are a strong
baseline; opaque erasure and compiler-explained contextual selection may reduce
cost without hiding provider identity. Compare wrappers, opaque abstractions and
explicit/generated capability passing. Use two same-representation domain types,
a rejected cross-domain call, a checked constructor, nested providers and an
independently rebuilt client. Correct identity/selection and validation precede
measurement of code size, allocations, build/repair time and annotation burden.

**Disposition/owner:** compare B4/B8/B9 at abstraction/resolution freeze, with B10
observing actual lowered costs. Prerequisites are accepted identity rules, pinned
compiler/target/options and agreed provider visibility. New opaque/contextual or
derivation semantics need approval; no change to ANVL nominal identity is implied.
Reopen on measured wrapper burden or a real evolution/ambiguity failure.

## Limits

The October 1 [ZIO and Cats Effect comparison](../../experiments/process-018/ecosystem-comparison.md#zio-and-cats-effect)
deepens ecosystem-level construction, typed/scoped errors and resource lifetimes.
Its shared comparison retains explicit wiring and Result-style errors as baselines;
library/runtime mechanisms are not Scala language guarantees or adopted ANVL
semantics. Source research only; execution and cost qualification remain open.

No Scala program compiled. The rolling reference includes experimental features;
capture checking and other experimental material are not implicitly screened or
adopted here. The documented Scala 2-to-3 change is historical evidence; general
adoption causes and all backend costs remain unknown.

2026-09-29 B4 follow-through: [the shared abstraction review](../../experiments/process-018/abstraction-review.md)
executes same-shaped nominal-domain rejection, public type-equality boundaries and
explicit provider wiring in Rust, not Scala opaque/implicit lowering. Four query
forms and client footprints provide bounded comparison evidence. Nested implicit
selection, version replacement and actual Scala costs remain unqualified; retain
nominal identity and an explicit provider baseline before new resolution policy.

## 2026-10-12 check

No corrections to the statements above. Rechecked the implicit-resolution
reference, which now displays 3.10.0: Scala 3 still prefers more deeply nested
candidates, drops package prefixes from the implicit scope, and reports
remaining ambiguity as an error. It also documents a most-general-given rule
since 3.5. Version context: Scala 3.10.0 was released on 2026-10-12, and 3.9.0
is the current LTS line. Capture checking and the newer, separately imported
separation checking are still documented as experimental. SIP-35 and the
opaque-alias page were not re-fetched. Detail claims are in
`language-matrix/details/scala.json`.
