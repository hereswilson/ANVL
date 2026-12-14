# Lean

C1 selected-mechanism screening: 2026-09-29. Verification companion, separate
from the **49** language/family comparators. ANVL's test-only pin is Lean 4.33.1.

[Language index](README.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources and actual assurance boundary

Read [Decision 0037](../../spec/decisions/0037-bounded-mechanized-assurance-bridge.md)
and all seven existing statements, premises, crosschecks and mutation-test logic.
The [statement audit and bounded replay record](../../experiments/process-018/assurance-screening.md)
owns exact findings/results; the
[historical checkpoint](../../experiments/mechanized-assurance-001/mechanization-results.json)
is not rewritten.

Fresh selected [validation guidance](https://lean-lang.org/doc/reference/latest/ValidatingProofs/)
distinguishes meaning from kernel acceptance, discusses axiom dependencies and
protecting trusted statements/definitions against misleading builds. Latest
external-checker tooling is not automatically approved or available at our pin.

The actual model captures narrow policy facts: cleanup is defined as reversal,
commit is a Boolean, capacity returns flags and fuel exhaustion is a constant.
These can be valid unbounded statements without proving production transitions.
The correspondence unit test does not itself execute its stored Rust/Python
claims. The separate aggregate has an actual Rust corpus replay; keep the scopes
distinct. The audit did not establish a compiler soundness defect.

## December 14, 2026 UTC: what to formalize next

The [release index](https://lean-lang.org/doc/reference/latest/releases/)
lists 4.36.0 and 4.37.0-rc2. Neither changes our pin. The
[current model](../../experiments/mechanized-assurance-001/lean/Anvl/MechanizedAssurance.lean)
and [focused suite](../../experiments/mechanized-assurance-001/test_mechanization.py)
cover seven policy statements, a 72-state comparison, mutation rejection and
correspondence metadata. This does not prove the compiler or its native code.

1. **First close the value gap.** The [backend review](../../experiments/process-018/backend-assurance-review.md)
   found that a true commit flag can accompany the wrong value. Compare the
   actual post-call inout value and trace with an independently specified
   transition on normal and panic paths. Reuse the [existing interpreter
   tests](../../crates/anvl-elaborate/tests/source_contracts.rs): input 3
   becomes 7 on normal return in one case and 4 before panic in another.
   A mutant that keeps the flag and writes 3 must fail. If the ordinary
   tests suffice, keep them without adding a theorem.
2. **Candidate for a later proof:** for the admitted subset of
   [scan plans](../../crates/anvl-native/src/shared/native/codegen/scan/proof/whole.rs),
   relate one source step to one table transition, then induct over decoded
   input and check the final result under explicit counter limits. Swap two
   output fields or change a final increment: the statement must detect it.
   Bytes-to-scalars decoding, extraction from SSA and the actual launcher
   need separate checks; proof of a hand-written table is not proof of those.

[Vx](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/formal/memory_model/README.md)
compares its formal model with another tool on selected programs. That is
useful as a translation check, not a substitute for validating the model.
These are proposals, not new obligations under Decision 0037.

## Overlap, hypothesis and disposition

F24/F34; P02/P04; B10, with B6/B7/B8 interactions.
[SPARK](ada-spark.md), [Dafny](dafny.md), [Idris](idris2.md) and
[Bend 2](bend2.md) offer related but nonidentical assurance mechanisms.
Reuse the [existing dossier](../../experiments/process-018/bend-lean.md).

**Hypothesis:** a narrow implementation-linked checker may justify its cost
where it rules out faults beyond literal/property/differential tests. A synthetic
requirement-bound evidence bundle is another candidate, not a theorem-count goal.
Proof automation does not resolve weak specifications or an unproved exporter.

- Retain accepted test-only assurance and explicit limits; no runtime dependency,
  new theorem scope or independent-review claim.
- Owner: B10 assurance owner. First qualify mutation reasons and bind current
  observations; the source review now supplies that actionable prerequisite.
- Acceptance probe: invalid proof, weakened law, altered definition, setup
  failure, stale implementation and corrupted observation must remain distinct.
  Record additional defect detection, maintained guarantees, effort and cost.
- New numeric/Rust-to-Lean obligations need an owner-approved Decision 0037
  amendment. No Aeneas install, Lean upgrade or hidden native oracle.
- Reopen on changed statement/definition, correspondence, toolchain or trust.
  A fresh model replay cannot establish current two-host timing, production
  completeness or assurance outside the encoded scope.

## B10 follow-through

[The completed finite review](../../experiments/process-018/backend-assurance-review.md)
now executes the eight approved mutants with classified theorem errors and two
actual setup-failure controls. Concrete current Rust graph observations show that
T03's Boolean commitment label can miss an incorrect value; exact finite checks
catch it. This complements the unchanged theorem rather than strengthening it.
Diagnostic maintenance failures are retained. The broader implementation-linked
numeric/checker trial still needs the existing approval and correspondence gates.

## 2026-10-12 check

No corrections; the verification-companion role and the ANVL 4.33.1 test-only
pin are unchanged. The [release notes index](https://lean-lang.org/doc/reference/latest/releases/)
lists 4.34.1 (2026-09-24) as the latest stable release and 4.35.0-rc4
(2026-10-06) as a pre-release, so the pin is one minor release behind; this is
recorded, not acted on. The matrix detail record now also cites the rolling
reference for `deriving` handlers (BEq, DecidableEq, Hashable, Ord, Repr,
LawfulBEq, ReflBEq and others), Std hash/tree maps and sets, Array
sorting/searching, stable `List.mergeSort`, `Subtype` invariants, `EIO`/`BaseIO`
error typing and `partial`/`unsafe` definitions. The broad record's F04 cell
moved from partial to library on the strength of the Std map/set reference.
