# Oberon research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/oberon.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Oberon-07 report revised 2013/2016; Project Oberon implementation account. Not Oberon-2 or teaching Oberon-0. 2026-10-12 check: the report still reads 'Revision 1.10.2013 / 3.5.2016' (language of 1988/90 revised 2007/2016); grammar-scoped absences rechecked; no execution.

[Source record](../records/oberon.json)

## Design

A small module-based language with type extension targets a comprehensible whole system, not maximum isolated feature count [S1](#source-s1), [S2](#source-s2).

## Implementation

The compiler separates scanning, symbols, parsing and code generation; loader relocation handles imported objects [S4](#source-s4). The concrete system uses tracing collection [S3](#source-s3).

## Strengths

Explicit visibility and compact compiler structure make dependencies inspectable; type extension supports incremental data designs [S2](#source-s2), [S4](#source-s4).

## Tradeoffs

Restricted procedure values and result shapes simplify implementation but constrain APIs. Small language size can shift effort into libraries or unsafe system modules [S1](#source-s1), [S4](#source-s4).

## Worked boundary

Worked case: exporting a read-only pointer variable does not make its reachable record immutable; importing SYSTEM can bypass types rather than grant safe containment. Module-load effects must be accounted separately [S1](#source-s1).

## Alternatives

Compare records/free functions, checked interfaces and type extension for two providers. Prefer composition if it preserves client behavior after representation changes [S5](#source-s5).

## ANVL implications

F10/F13/F18/F22/F31 route B4/B7/B9; B10 assesses total compiler plus application complexity, not compiler lines alone [S5](#source-s5).

## Experiment

Change provider representation and initialization effects; reject private-state leaks and undeclared host authority, then measure compiler/client/adapter costs. Proposed, unrun [S5](#source-s5).

## AI native considerations

Compact syntax is not proof of low repair cost. B8/P09 should compare source plus exact module/initialization summaries and test stale facts [S5](#source-s5).

## Open questions

Modern ecosystem packaging, deployment profiles and AI results remain unknown; historical GC/compiler mechanisms are not portability, realtime or security qualifications [S3](#source-s3), [S4](#source-s4).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, scalar operations, functions. | [S1](#source-s1) |
| [F02](../features/f02.md) | partial | while/repeat/for; procedure-final return, not arbitrary early-return statements. | [S1](#source-s1) |
| [F03](../features/f03.md) | partial | Records, record extension with type tests/guards and type CASE; no enumeration, tuple or closed variant declarations. | [S1](#source-s1) |
| [F04](../features/f04.md) | partial | Fixed/open arrays and bounded integer sets. | [S1](#source-s1) |
| [F05](../features/f05.md) | partial | Character arrays/strings; Unicode/regex unestablished. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | Integer/real/byte; broad numerics unestablished. | [S1](#source-s1) |
| [F07](../features/f07.md) | partial | Procedure values exclude nested local procedures. | [S1](#source-s1) |
| [F08](../features/f08.md) | absent | Oberon-07 expression/statement grammar has no generator or comprehension construct. | [S1](#source-s1) |
| [F09](../features/f09.md) | partial | Positional/VAR parameters; defaults/variadics unestablished. | [S1](#source-s1) |
| [F10](../features/f10.md) | language | Private fields, modules and composition. | [S1](#source-s1) |
| [F11](../features/f11.md) | absent | Oberon-07 declaration grammar has no receiver methods/properties/extensions; free procedures and record extension are separate. | [S1](#source-s1) |
| [F12](../features/f12.md) | absent | Oberon-07 has no trait/interface or constrained-generic declarations; record subtyping is recorded separately. | [S1](#source-s1) |
| [F13](../features/f13.md) | partial | Type extension/guards; dynamic plugins require system contracts. | [S1](#source-s1), [S3](#source-s3) |
| [F14](../features/f14.md) | partial | Record extension, not full class inheritance. | [S1](#source-s1) |
| [F15](../features/f15.md) | absent | Oberon-07 type/procedure grammar has no generic parameterization or generic inference. | [S1](#source-s1) |
| [F16](../features/f16.md) | partial | NIL and type guards; failures can abort. | [S1](#source-s1) |
| [F17](../features/f17.md) | absent | Oberon-07 has no associated-type, GADT or type-computation declarations. | [S1](#source-s1) |
| [F18](../features/f18.md) | language | Explicit imports/exports and initialization. | [S1](#source-s1) |
| [F19](../features/f19.md) | partial | VAR aliasing; ownership checking unestablished. | [S1](#source-s1) |
| [F20](../features/f20.md) | absent | Oberon-07 defines no destructor/defer construct; explicit cleanup calls and system GC are separate. | [S1](#source-s1) |
| [F21](../features/f21.md) | partial | Project-system tracing GC; policy not universal. | [S3](#source-s3) |
| [F22](../features/f22.md) | partial | SYSTEM bypasses typing, implementation-dependent. | [S1](#source-s1) |
| [F23](../features/f23.md) | partial | Checks/assertions abort; recoverable hierarchy unestablished. | [S1](#source-s1) |
| [F24](../features/f24.md) | partial | ASSERT; general effect/authority contracts unestablished. | [S1](#source-s1) |
| [F25](../features/f25.md) | absent | Oberon-07 source grammar has no async/tasks or structured cancellation; system task facility is separate. | [S1](#source-s1) |
| [F26](../features/f26.md) | partial | System task mechanism; source concurrency not established. | [S3](#source-s3) |
| [F27](../features/f27.md) | unknown | Not established in this source review; see open_questions before relying on this capability. | unverified |
| [F28](../features/f28.md) | partial | Constant expressions, not general macros. | [S1](#source-s1) |
| [F29](../features/f29.md) | partial | Runtime type tags; general reflection unestablished. | [S3](#source-s3) |
| [F30](../features/f30.md) | partial | Project files/drivers; full service suite unreviewed. | [S3](#source-s3) |
| [F31](../features/f31.md) | partial | Module identity/loading; dependency solver unestablished. | [S3](#source-s3) |
| [F32](../features/f32.md) | tooling | Integrated compiler/system commands. | [S3](#source-s3), [S4](#source-s4) |
| [F33](../features/f33.md) | partial | Native RISC implementation; cross-target costs unqualified. | [S4](#source-s4) |
| [F34](../features/f34.md) | unknown | AI repair or authority workflow not studied. | unverified |

## Source S1

[Oberon-07 report](https://people.inf.ethz.ch/wirth/Oberon/Oberon07.Report.pdf)

Inspected: Complete 17-page Oberon-07 core report: types/control, records/extensions, procedure values and final returns, declaration/expression/statement grammar, imports/exports and SYSTEM.

Limits: Core-language absence claims are scoped to this complete Oberon-07 grammar, not Oberon-2 or every library; report intentionally leaves implementation choices.

## Source S2

[Wirth project history](https://people.inf.ethz.ch/wirth/projects.html)

Inspected: Type extension and complete-system simplicity rationale.

Limits: Participant history, not causal productivity evidence.

## Source S3

[Project Oberon system](https://people.inf.ethz.ch/wirth/ProjectOberon/PO.System.pdf)

Inspected: Module loading, memory reclamation, file roots and drivers.

Limits: Concrete historical system, not all Oberon implementations.

## Source S4

[Project Oberon compiler/applications](https://people.inf.ethz.ch/wirth/ProjectOberon/PO.Applications.pdf)

Inspected: Compiler phases/code patterns, imported-object relocation and type layout.

Limits: Implementation explanation, no current execution.

## Source S5

[Inherited Oberon screening](../../languages/oberon.md)

Inspected: Abstraction/unsafe-import comparisons and gates.

Limits: Earlier source review only.
