# Ada/SPARK

C1 selected-mechanism screening: 2026-09-29. Ada remains broader than SPARK;
this is not a whole-language review or compiler qualification.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources, strengths and limits

Read the [SPARK User's Guide](https://docs.adacore.com/spark2014-docs/html/ug/en/usage_scenarios.html),
retrieved **28.0w**, sections 8.1 and 8.3.1.4 on assurance levels and runtime
checking. This selected current review supplements the inherited 27.0w
introduction. Staged flow/contract verification permits selective adoption.
Proof still depends on valid inputs, noninterference and unproved-boundary
contracts; storage exhaustion is outside the stated analysis.

Cost/contrary evidence: restricted aliasing/tasking and annotation effort constrain
generality. Removing checks from a proved routine does not validate an unproved
caller. The [shared assurance review](../../experiments/process-018/assurance-screening.md)
records the specific boundary and worked counterexample. No Ada/SPARK build,
solver timing, safety certification or adoption-history explanation is claimed.

## Overlap and improvement hypothesis

F19/F24; P02/P04/P08; B5/B6/B7/B10. Compare with [Dafny](dafny.md),
[Eiffel](eiffel.md), [Rust](rust.md) and [Lean](lean.md). Contracts overlap in intent,
but runtime monitoring, static proof and ownership analysis are complementary,
not interchangeable. Retain the existing
[access](../../experiments/access-model-001/research.json) and
[effect/contract](../../experiments/effect-contract-resource-001/research.json) homes.

**Hypothesis:** selective implementation-linked contracts could catch important
boundary defects without requiring every program to carry proofs. Simpler
alternative: explicit runtime checks plus independent property tests. AI may help
write annotations, but does not establish assumptions or make proof maintenance free.

## Disposition and next evidence

- Reuse staged assurance and explicit premise accounting as review lessons;
  defer any new language contract/ownership policy to existing approvals.
- Owner: B5/B6 access/contract owner; activate before assurance expansion.
- Prerequisite: one frozen alias-sensitive operation and its actual foreign/
  unproved caller, valid and invalid inputs, agreed failure behavior.
- Compare tests, selective contracts and a requirement-bound evidence bundle.
  Check aliasing, invalid values, weak postconditions and unchecked callers;
  measure annotation effort, rejection of valid cases and missed faults.
- Accept only a useful additional guarantee with justified premises and bounded
  cost. Reopen when an adapter, alias rule, effect or claim changes.
- Current evidence is source/analytical screening. No ANVL improvement or proof
  of host behavior follows from a SPARK citation. Follow the
  [existing evidence workflow](README.md#evidence-and-disposition).

## 2026-10-12 check

One correction in the matrix detail record: Pre/Post and Type_Invariant are
Ada 2022 language aspects (RM 6.1.1, 7.3.2) with call-site/boundary run-time
checks under the assertion policy, so the `F24.contracts` and `F24.invariants`
claims moved from SPARK-only "tooling" to "language" (SPARK still proves them
for its subset). The SPARK User's Guide is still 28.0w; its pointer chapter
confirms the Rust-like move/borrow/observe ownership policy for access types.
Newly cited: case-statement coverage, delta aggregates, slices, predefined
equality/ordering (RM 4.5.2), array/vector/list sorting contracts, priority
queues, accessibility of subprogram access values (downward closures only),
exceptions and SPARK `Exceptional_Cases`. The broad record's F23 cell moved
from partial to language.
