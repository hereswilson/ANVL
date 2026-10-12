# Eiffel

Screened 2026-09-29: behavioral interfaces, inheritance and failure contracts.
F10/F12-F14/F16/F23/F24/F32; P03/P08/P09; B4/B6/B8/B9/B10.
[Index](README.md) · [Shared comparison](../../experiments/process-018/representation-contract-screening.md)

## Primary evidence and limits

The official [inheritance tutorial](https://www.eiffel.org/doc/eiffel/ET-_Inheritance)
was inspected at assertion redeclaration, abstract preconditions and catcalls.
Inherited preconditions combine through disjunction, postconditions/invariants
through conjunction. This protects a client-facing contract shape, but helper
queries can change concrete behavior: the tutorial's bounded-list example makes
`full` a dynamic abstraction. The same text therefore need not mean the same
admissible concrete states. Covariant argument narrowing with polymorphic calls
has separate catcall hazards; adding assertions alone does not settle type safety.
The tutorial presents non-conforming inheritance as a way to reuse without that
polymorphic attachment. This is not a measured statement about current compiler
rejection coverage.

The [contract tutorial](https://www.eiffel.org/doc/eiffelstudio/I2E-_Design_by_Contract_and_Assertions)
describes generated client-facing contract views, including inherited interfaces,
and configurable runtime monitoring. [Assertion options](https://www.eiffel.org/doc/eiffelstudio/Assertion_Options)
exposes independently selectable check categories. Our inference: documentation,
runtime checks, untrusted-input validation and proofs need separate evidence;
release settings belong in a reproducible assurance claim.

The [exception mechanism](https://www.eiffel.org/doc/solutions/Exception_Mechanism)
explains rescue/retry: retry restarts the routine without reinitializing locals;
leaving rescue without retry fails the routine. Our boundary consequence is to
check repeated effects and an explicit retry budget, not infer transactional undo.
Do not reuse that page's historical library-occurrence count as current telemetry.

These are rolling official tutorials with a served 25.12 selector, not a pinned
source revision, full ECMA-standard review or executed toolchain. The longer
Design-by-Contract and void-safety pages hit redirect loops; the accessible short
tutorial is the alternative for contracts, not evidence for full void-safety
initialization rules. No estudio command was found on the current Windows PATH.
No installation, assertion test or compiler validity trial ran. SCOOP/concurrency,
full inheritance validity, generics and null-safety remain outside this screening.
These sources show an older integrated contract tradition; they do not establish
that social/hardware constraints caused its adoption trajectory.

## Overlap, hypothesis and development route

[CLU](clu.md)/[OCaml](ocaml.md) abstraction, [Ada/SPARK](ada-spark.md)/[Dafny](dafny.md)
contracts and [Common Lisp](common-lisp.md) recovery are overlapping research homes,
not identical semantics. Reuse RI-ADT/RI-REFINEMENTS in the
[historical portfolio](../recovered-ideas-portfolio-2026.json) and B4/B6.

Our hypothesis: a generated behavioral API view plus checked provider substitution
can help human/AI callers more than another object model. Compare free-function
modules/composition, constrained interfaces and the proposed behavioral view with
two providers. Include narrowing, changed helper meaning, disabled monitoring and
stale views. Measure rejected invalid clients, valid-client losses, diagnostic/
repair effort and checking cost; assertions that merely repeat implementation
results are not an independent oracle.

**Reuse behavioral documentation/substitution tests; compare composition first;
defer class inheritance and new assertion syntax.** PROCESS-018 owns screening;
B4 before public provider/interface freeze, B6 before contract/recovery changes,
B8/P03/P09 before interface-view claims, B9 for versioned provider replacement,
B10 for any optimizer/proof claim. Shared worked cases and stop rules define the
handoff. Pin compiler/check settings and validate the actual accepted contract
before execution. New semantics and formal-scope changes still require approval.
Reopen for a concrete invalid substitution, consumer need or demonstrated view
benefit; this screening does not approve Eiffel's whole object/type system.

## B4 follow-through — 2026-09-29

The [shared abstraction review](../../experiments/process-018/abstraction-review.md)
adds selected Liskov/Wing behavioral-history evidence and a Rust provider probe.
Signature-correct wrong lookup/capacity behavior was caught by independent literal
clients, reinforcing the distinction between interface shape and substitutability.
No Eiffel execution, mutable-history theorem, inheritance choice or measured API-view
benefit follows. B4/B6 still require a genuine hierarchy/cleanup consumer before
those stronger decisions; composition is a baseline, not universal OOP equivalence.

## 2026-10-12 check

No corrections to this note. EiffelStudio 25.12 is still the latest stable
release on the download channel, and ECMA-367 2nd edition (June 2006, ISO/IEC
25436) is still the current standard. The eiffel.org `/doc/` pages returned
navigation only to the fetch tool today, so the tutorial claims above were not
re-read and stay as dated 2026-09-29 statements. In the matrix detail record,
`F24.contracts` and `F24.invariants` moved from partial to language on the
strength of ECMA-367 7.5 (contracts and invariants are language constructs
with configurable run-time monitoring, not static proof); behavioral laws stay
partial.
