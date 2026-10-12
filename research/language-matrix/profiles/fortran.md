# Fortran research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/fortran.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Fortran 2023 (ISO/IEC 1539-1:2023, published November 2023; Corrigendum 1 is WG5 N2244), with clause text read from the J3/23-007r1 draft; next revision (Fortran 202Y, labelled Fortran 2028 on the WG5 site; committee draft N2258 July 2026, not public) not yet a standard. Rolling Flang/GNU/fpm/stdlib implementation documentation, with dated and inconsistent support notes retained. 2026-10-12 check: publication status corrected from draft-only wording, F03/F15 notes updated for enumeration types and accepted 202Y templates; no execution.

[Source record](../records/fortran.json)

## Design

Array-level expression and procedure contracts offer numerical structure without prescribing every physical execution strategy [S1](#source-s1), [S2](#source-s2).

## Implementation

Flang must preserve alias/locality assumptions through lowering; OpenMP mapping has explicit support boundaries and inconsistent TODO prose [S2](#source-s2), [S3](#source-s3), [S4](#source-s4).

## Strengths

Shape/stride descriptors and whole-array semantics give an interface richer than a raw pointer; fpm provides a project workflow [S1](#source-s1), [S6](#source-s6).

## Tradeoffs

Hidden temporaries, compiler flags and foreign descriptor lifetimes can change costs or semantics. INTENT(IN) is not deep immutability [S4](#source-s4), [S5](#source-s5).

## Worked boundary

Worked case: a(2:n)=a(1:n-1) uses pre-assignment RHS values, not a left-to-right smear. A copied snapshot can be correct but expensive; a strided foreign view needs lifetime and bounds, not just shape [S1](#source-s1).

## Alternatives

Compare copied contiguous adapters, checked strided views and generated descriptors; Chapel locality and Futhark consuming arrays address different contracts [S7](#source-s7).

## ANVL implications

F04/F06/F19/F22/F25/F33 route B2/B5/B6/B7/B10; prefer numerical interop before cloning an ecosystem or adding coarray syntax [S7](#source-s7).

## Experiment

B2/B7 transpose/overlap/empty/oversized arrays and escaped-temporary controls precede copies, memory and call-cost measurements; B10 pins flags and checks strict arithmetic [S7](#source-s7).

## AI native considerations

B8 should expose shape, alias and numeric assumptions in machine-readable interfaces; model-generated parallel loops require independent legality and numerical validation [S2](#source-s2), [S4](#source-s4).

## Open questions

Scoped source semantics now include failure detection and reflection subsets. Processor-dependent image failure detection, compiler feature delivery, legacy migration and numeric library reproducibility require target qualification, not inferred guarantees [S1](#source-s1), [S3](#source-s3), [S5](#source-s5).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, numeric expressions, procedures. | [S1](#source-s1) |
| [F02](../features/f02.md) | language | DO, concurrent iterations, exits. | [S1](#source-s1) |
| [F03](../features/f03.md) | partial | Derived records and Fortran 2023 enumeration types; SELECT TYPE/SELECT CASE dispatch, but no closed payload-carrying variants or exhaustiveness checking established. | [S1](#source-s1), [S8](#source-s8) |
| [F04](../features/f04.md) | partial | Arrays, allocatables, shapes; maps/sets library-specific. | [S1](#source-s1) |
| [F05](../features/f05.md) | partial | Character operations; Unicode/regex unreviewed. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | Numeric kinds/IEEE; big/decimal unreviewed. | [S1](#source-s1), [S5](#source-s5) |
| [F07](../features/f07.md) | partial | Procedure arguments/pointers; capture semantics unreviewed. | [S1](#source-s1) |
| [F08](../features/f08.md) | partial | Implied-do array constructors; general lazy generators unestablished. | [S1](#source-s1) |
| [F09](../features/f09.md) | partial | Optional/keyword arguments; variadic facility unestablished. | [S1](#source-s1) |
| [F10](../features/f10.md) | partial | Derived-type encapsulation; construction detail unreviewed. | [S1](#source-s1) |
| [F11](../features/f11.md) | partial | Type-bound operations; extensions/properties differ. | [S1](#source-s1) |
| [F12](../features/f12.md) | partial | Abstract interfaces; full constrained polymorphism unreviewed. | [S1](#source-s1) |
| [F13](../features/f13.md) | partial | Polymorphic derived types; plugins unreviewed. | [S1](#source-s1) |
| [F14](../features/f14.md) | partial | Type extension; full mixin/delegation unestablished. | [S1](#source-s1) |
| [F15](../features/f15.md) | partial | Generic interfaces/kind and length parameters, not general templates; template-based generic programming with requirements is an accepted Fortran 202Y work item (N2261), not part of Fortran 2023. | [S1](#source-s1), [S9](#source-s9) |
| [F16](../features/f16.md) | partial | Type/rank selection; nullable safety unreviewed. | [S1](#source-s1) |
| [F17](../features/f17.md) | partial | Kind/length type parameters; GADTs unestablished. | [S1](#source-s1) |
| [F18](../features/f18.md) | language | Modules/submodules and visibility. | [S1](#source-s1) |
| [F19](../features/f19.md) | partial | Argument alias contracts, not universal ownership proof. | [S4](#source-s4) |
| [F20](../features/f20.md) | partial | Finalization on defined events, not every shutdown. | [S1](#source-s1) |
| [F21](../features/f21.md) | partial | Allocatable reclamation; arbitrary cycle GC unestablished. | [S1](#source-s1) |
| [F22](../features/f22.md) | partial | C descriptors/representation; broader atomics target-dependent. | [S1](#source-s1), [S4](#source-s4) |
| [F23](../features/f23.md) | partial | Status/error termination; exception hierarchy unestablished. | [S1](#source-s1) |
| [F24](../features/f24.md) | partial | PURE/INTENT/locality obligations; explicit authority unestablished. | [S2](#source-s2), [S4](#source-s4) |
| [F25](../features/f25.md) | partial | Concurrent iterations not structured task cancellation. | [S2](#source-s2), [S3](#source-s3) |
| [F26](../features/f26.md) | partial | Coarrays/locality; detailed distributed ordering unreviewed. | [S1](#source-s1) |
| [F27](../features/f27.md) | partial | Failed-image status/teams; failure detection processor-dependent. | [S1](#source-s1) |
| [F28](../features/f28.md) | partial | Specification expressions; general macro system unestablished. | [S1](#source-s1) |
| [F29](../features/f29.md) | partial | Type inquiry/SELECT TYPE; general reflective enumeration absent from reviewed scope. | [S1](#source-s1) |
| [F30](../features/f30.md) | partial | File/numeric intrinsics; full service suite unreviewed. | [S1](#source-s1) |
| [F31](../features/f31.md) | tooling | fpm builds/packages/tests and registry. | [S6](#source-s6) |
| [F32](../features/f32.md) | partial | fpm/test/compiler workflow; complete debugger/REPL unreviewed. | [S6](#source-s6) |
| [F33](../features/f33.md) | partial | Native/C integration and optional offload. | [S1](#source-s1), [S3](#source-s3) |
| [F34](../features/f34.md) | unknown | AI workflow advantage not established. | unverified |

## Source S1

[Fortran 2023 working draft](https://j3-fortran.org/doc/year/23/23-007r1.pdf)

Inspected: Core/type/module vocabulary; assignment, finalization, concurrent iteration and C descriptors. Added implied-do array construction, SAME_TYPE_AS and failed-image/segment rules.

Limits: Selected clauses, not installed compiler support.

## Source S2

[DO CONCURRENT analysis](https://flang.llvm.org/docs/DoConcurrent.html)

Inspected: Automatic localization and alias/effect obstacles.

Limits: Historical compiler-status claims not current certification.

## Source S3

[DO CONCURRENT OpenMP conversion](https://flang.llvm.org/docs/DoConcurrentConversionToOpenMP.html)

Inspected: Mapping, usage and limitations.

Limits: Support/TODO sections not fully consistent.

## Source S4

[Fortran aliasing](https://flang.llvm.org/docs/Aliasing.html)

Inspected: Argument association, INTENT(IN), inlining obligations.

Limits: Not proof of all optimizer transformations.

## Source S5

[GNU IEEE modules](https://gcc.gnu.org/onlinedocs/gfortran/IEEE-modules.html)

Inspected: Platform and option requirements.

Limits: Numeric availability is target-specific.

## Source S6

[Fortran package manager](https://fpm.fortran-lang.org/)

Inspected: Build/test/package and registry scope.

Limits: Not supply-chain or ABI certification.

## Source S7

[Inherited Fortran record](../../languages/fortran.md)

Inspected: Descriptor/shape/numeric comparison routes.

Limits: No Fortran execution.

## Source S8

[WG5 Fortran 2023 page](https://wg5-fortran.org/f2023.html)

Inspected: States Fortran 2023, ISO/IEC 1539-1:2023, is the current standard, published November 2023; links Corrigendum 1 (N2244) and Reid N2212.

Limits: Status page; the ISO text itself was not purchased or read.

## Source S9

[WG5 N2261 Fortran 202Y work item list](https://wg5-fortran.org/N2251-N2300/N2261.txt)

Inspected: June 2026 list: US17 generic programming templates with strong requirements ACCEPTED, JP01 generic subprograms, enumeration I/O/scoped access, non-blocking collectives; polymorphic coarrays removed.

Limits: Work items are plans for the next revision, not standardized features or compiler support.
