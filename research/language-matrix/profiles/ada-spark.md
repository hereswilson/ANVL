# Ada/SPARK research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/ada-spark.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: AdaCore rolling introductory/advanced guidance; SPARK User Guide 28.0w. Ada language facilities do not all belong to the SPARK analyzable subset. 2026-10-12 check: SPARK User's Guide still 28.0w; Ada 2022 RM pages re-read; F23 raised from partial to language after the exceptions review [S17].

[Source record](../records/ada-spark.json)

## Design

Ada emphasizes explicit program units and strong types; SPARK deliberately restricts a subset to support scalable flow/proof work [S1](#source-s1), [S4](#source-s4), [S9](#source-s9).

## Implementation

GNATprove assurance tiers distinguish legality, flow, runtime errors and functional requirements. Bronze analysis and later proof have different exceptions and costs [S1](#source-s1).

## Strengths

Global/Depends and pre/postconditions make implicit state assumptions reviewable; private packages support abstraction while generics reuse checked interfaces [S2](#source-s2), [S4](#source-s4), [S6](#source-s6).

## Tradeoffs

Alias/task restrictions, annotations and solver maintenance trade expressiveness and effort for stronger guarantees. Full functional proof is not an automatic consequence of compiling SPARK [S1](#source-s1).

## Worked boundary

Worked case: a verified division routine assumes divisor nonzero. Calling it from unchecked foreign code with zero invalidates its premise; removing runtime checks does not make the caller safe. Storage exhaustion is separately outside the stated analysis [S1](#source-s1), [S8](#source-s8). Controlled assignment can finalize the old value and adjust the new copy; it is not a raw byte overwrite. Including such Ada code does not by itself extend a SPARK proof to its resource behavior [S1](#source-s1), [S11](#source-s11).

## Alternatives

Compare runtime checks plus property tests with selective contracts and a requirement-bound proof bundle. Dafny/Lean can study proof boundaries without forcing every ANVL program to prove all behavior [S10](#source-s10).

## ANVL implications

F19/F24/P02/P04/P08 route to B5/B6/B7/B10; preserve premise accounting and consumer-led selective assurance, not blanket certification claims [S10](#source-s10).

## Experiment

Freeze one alias-sensitive operation and unproved caller; test invalid values, weak postconditions and incorrect aliases. Measure rejected valid programs, missed faults and annotation/proof maintenance cost [S10](#source-s10).

## AI native considerations

An agent can suggest contracts but an independent checker and human requirement review must establish their strength and premises [S2](#source-s2). No productivity or soundness transfer to ANVL.

## Open questions

Scoped core, concurrency, contracts, containers, controlled lifetime and package mechanisms are documented. Runtime profile schedulability, proof/compiler correspondence and external dependency trust need consumer-specific evidence; no certification or new execution [S1](#source-s1), [S7](#source-s7), [S11](#source-s11), [S14](#source-s14).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Typed bindings/functions/branches. | [S3](#source-s3), [S9](#source-s9) |
| [F02](../features/f02.md) | partial | Iterative examples; full iterator surface unreviewed. | [S3](#source-s3) |
| [F03](../features/f03.md) | partial | Records, discriminated variant records and exhaustive case statements over discrete values; no structural pattern matching over composite values. (2026-10-12: variants reviewed.) | [S5](#source-s5), [S15](#source-s15), [S18](#source-s18) |
| [F04](../features/f04.md) | library | Standard generic vectors, maps and sets. | [S12](#source-s12) |
| [F05](../features/f05.md) | partial | Fixed/bounded/unbounded/wide strings; regex unreviewed. | [S13](#source-s13) |
| [F06](../features/f06.md) | partial | Constrained scalar/subtypes; full numeric bundle unreviewed. | [S9](#source-s9) |
| [F07](../features/f07.md) | partial | Access-to-subprogram values and generic formal subprograms; nested subprograms pass only as downward closures because accessibility rules stop them outliving their scope. | [S3](#source-s3), [S16](#source-s16) |
| [F08](../features/f08.md) | partial | Container traversal; lazy generator breadth unreviewed. | [S12](#source-s12) |
| [F09](../features/f09.md) | partial | Named/default parameters; variadics separate. | [S3](#source-s3) |
| [F10](../features/f10.md) | language | Private package boundaries and construction idioms. | [S4](#source-s4), [S5](#source-s5) |
| [F11](../features/f11.md) | partial | Primitive operations/prefixed calls; properties unestablished. | [S5](#source-s5) |
| [F12](../features/f12.md) | language | Interfaces and generic formal requirements. | [S5](#source-s5), [S6](#source-s6) |
| [F13](../features/f13.md) | language | Tagged/class-wide dispatch. | [S5](#source-s5) |
| [F14](../features/f14.md) | language | Type extension and overriding. | [S5](#source-s5) |
| [F15](../features/f15.md) | language | Generic package/subprogram instantiation. | [S6](#source-s6) |
| [F16](../features/f16.md) | partial | Subtypes/class-wide tests; nullable boundary incomplete. | [S5](#source-s5), [S9](#source-s9) |
| [F17](../features/f17.md) | partial | Generic formal types; GADTs/dependent types unestablished. | [S6](#source-s6) |
| [F18](../features/f18.md) | language | Package specifications/bodies and visibility. | [S4](#source-s4) |
| [F19](../features/f19.md) | partial | SPARK ownership restrictions; full Ada permits more. | [S1](#source-s1) |
| [F20](../features/f20.md) | language | Controlled Initialize/Adjust/Finalize; SPARK subset distinct. | [S11](#source-s11) |
| [F21](../features/f21.md) | partial | Pointer use possible; SPARK restricts aliasing, GC unestablished. | [S1](#source-s1) |
| [F22](../features/f22.md) | partial | C interface/representation; full atomics/freestanding unreviewed. | [S8](#source-s8) |
| [F23](../features/f23.md) | language | Language exceptions with handlers and implicit propagation, plus contract failures (Assertion_Error); Ada does not require subprograms to declare raised exceptions, while SPARK assumes none propagate unless Exceptional_Cases says so. | [S1](#source-s1), [S2](#source-s2), [S17](#source-s17) |
| [F24](../features/f24.md) | language | Ada contracts plus SPARK flow/proof obligations. | [S1](#source-s1), [S2](#source-s2) |
| [F25](../features/f25.md) | partial | Task lifetimes/abort; modern structured-cancellation equivalence unestablished. | [S7](#source-s7) |
| [F26](../features/f26.md) | language | Task rendezvous/protected synchronization. | [S7](#source-s7) |
| [F27](../features/f27.md) | unknown | Distributed recovery/upgrade unreviewed. | unverified |
| [F28](../features/f28.md) | partial | Generic instantiation; general macro staging unestablished. | [S6](#source-s6) |
| [F29](../features/f29.md) | partial | Attributes/contracts metadata; full reflection unreviewed. | [S2](#source-s2), [S9](#source-s9) |
| [F30](../features/f30.md) | partial | Text/file services shown; full network/crypto suite unreviewed. | [S13](#source-s13) |
| [F31](../features/f31.md) | tooling | Alire crates, resolution and explicit pins. | [S14](#source-s14) |
| [F32](../features/f32.md) | tooling | GNATprove CLI/IDE assurance workflows. | [S1](#source-s1) |
| [F33](../features/f33.md) | partial | Native/C integration; deployment certification separate. | [S8](#source-s8) |
| [F34](../features/f34.md) | partial | Machine-checked contracts useful to agents; productivity unmeasured. | [S1](#source-s1), [S2](#source-s2) |

## Source S1

[SPARK assurance levels](https://docs.adacore.com/spark2014-docs/html/ug/en/usage_scenarios.html)

Inspected: Assurance tiers, restricted pointers/tasking, runtime checks and storage limits.

Limits: Proof applies to stated premises and analyzed subset.

## Source S2

[Subprogram contracts](https://docs.adacore.com/spark2014-docs/html/ug/en/source/how_to_write_subprogram_contracts.html)

Inspected: Pre/postconditions, Global and Depends contracts.

Limits: Contract strength and boundary assumptions need review.

## Source S3

[Ada subprograms](https://learn.adacore.com/courses/intro-to-ada/chapters/subprograms.html)

Inspected: Functions/procedures, parameter modes, named/default arguments.

Limits: Tutorial not full normative standard.

## Source S4

[Ada modules](https://learn.adacore.com/courses/intro-to-ada/chapters/modular_programming.html)

Inspected: Package spec/body, visibility and dependencies.

Limits: Not ecosystem package resolution.

## Source S5

[Ada object orientation](https://learn.adacore.com/courses/intro-to-ada/chapters/object_oriented_programming.html)

Inspected: Tagged types, extension, dispatch and interfaces.

Limits: SPARK restrictions separately apply.

## Source S6

[Ada generics](https://learn.adacore.com/courses/intro-to-ada/chapters/generics.html)

Inspected: Generic units, formals and instantiation.

Limits: No code-size/time qualification.

## Source S7

[Ada tasking](https://learn.adacore.com/courses/intro-to-ada/chapters/tasking.html)

Inspected: Tasks, rendezvous/protected objects and synchronization.

Limits: SPARK task profiles narrower.

## Source S8

[Ada C integration](https://learn.adacore.com/courses/intro-to-ada/chapters/interfacing_with_c.html)

Inspected: Import/export and representation mapping.

Limits: Foreign code not automatically proved.

## Source S9

[More about types](https://learn.adacore.com/courses/intro-to-ada/chapters/more_about_types.html)

Inspected: Derived types/subtypes and constraints.

Limits: Numeric/container library completeness unreviewed.

## Source S10

[Inherited assurance screening](../../languages/ada-spark.md)

Inspected: Dated premise-bound selective-assurance comparison.

Limits: No solver/compiler run.

## Source S11

[Controlled types](https://learn.adacore.com/courses/advanced-ada/parts/resource_management/controlled_types.html)

Inspected: Initialize/Adjust/Finalize, assignment and scope-exit lifecycle.

Limits: Ada controlled types are not automatically fully SPARK-provable.

## Source S12

[Standard containers](https://learn.adacore.com/courses/intro-to-ada/chapters/standard_library_containers.html)

Inspected: Generic vectors/maps/sets and indefinite element examples.

Limits: Per-container complexity/alias contracts not audited.

## Source S13

[Strings](https://learn.adacore.com/courses/advanced-ada/parts/data_types/strings.html)

Inspected: Fixed/bounded/unbounded and wide string families plus Text_IO.

Limits: Full Unicode normalization/regex ecosystem unreviewed.

## Source S14

[Alire](https://alire.ada.dev/docs/)

Inspected: Crates, dependency solver, explicit pins and lockfile policy.

Limits: Documentation includes dated release sections; pins not complete trust proof.

## Source S15

[Ada 2022 RM 5.4 case statements](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-5-4.html)

Inspected: Coverage of every value (or others), no overlapping choices, | choice lists, Constraint_Error for uncovered values.

Limits: Ada 2022 normative text read 2026-10-12; not a compiler/profile conformance run.

## Source S16

[Ada 2022 RM 3.10.2 accessibility](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-3-10-2.html)

Inspected: P'Access accessibility rule for subprograms and downward closures through anonymous access-to-subprogram parameters.

Limits: Ada 2022 normative text read 2026-10-12; not a compiler/profile conformance run.

## Source S17

[Ada exceptions (AdaCore)](https://learn.adacore.com/courses/intro-to-ada/chapters/exceptions.html)

Inspected: Exception declaration, raise with message, handlers, propagation, predefined exceptions, no required exception declarations.

Limits: Current AdaCore tutorial read 2026-10-12; the Ada 2022 RM owns normative scope; no execution.

## Source S18

[More about records (AdaCore)](https://learn.adacore.com/courses/intro-to-ada/chapters/more_about_records.html)

Inspected: Discriminants, variant records and Constraint_Error on absent variant components.

Limits: Current AdaCore tutorial read 2026-10-12; the Ada 2022 RM owns normative scope; no execution.
