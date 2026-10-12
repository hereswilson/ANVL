# Self research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/self.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Handbook 2024.1 with historical 1991/1992 optimization papers; stale embedded VM examples distinguished. Self 2024.1 (August 2024) is still the latest release per selflanguage.org on 2026-10-12. 2026-10-12 check: release status confirmed, block extent rule re-read (langref 3.1.7); no record cell changed; no execution.

[Source record](../records/self.json)

## Design

Uniform messages cover stored and computed properties; parent slots express delegation [S1](#source-s1). Dynamic behavior is a deliberate model, not a static trait system.

## Implementation

Inline caches specialize observed receiver shapes with fallback; deoptimization reconstructs source-level state [S3](#source-s3), [S4](#source-s4). Foreign proxies contain seals and explicit liveness [S2](#source-s2).

## Strengths

Interactive objects and debugger reconstruction preserve meaningful development feedback even with optimized execution [S3](#source-s3), [S5](#source-s5).

## Tradeoffs

Blocks have extent limits; historical debugging retained frames instead of eliminating tail calls [S1](#source-s1), [S3](#source-s3). Cache evidence excluded important megamorphic coverage, so no universal dispatch win follows [S4](#source-s4).

## Worked boundary

Snapshot restore kills foreign proxies because the referenced external objects were not restored. Reusing a saved file/socket pointer as if the world were unchanged must fail [S2](#source-s2).

## Alternatives

Rebuild/restart and identity-bound incremental rebuild are ANVL controls; static dispatch and tagged provider dispatch are controls for speculative caches.

## ANVL implications

B7/B8/P06 preserve revocation of external handles across recovery; B4/B10 compare dispatch only for a real polymorphic consumer. Do not adopt mutable live native code by implication.

## Experiment

Change an inlined provider and restore a snapshot with stale foreign handles. Independent expected values and denied-handle operations must hold in warm/cold paths; measure invalidation, memory and repair cost after correctness.

## AI native considerations

Observed receiver shapes are incomplete evidence, not a closed type universe. Tooling should expose snapshot identity and invalidation rather than let agents extrapolate authority [S2](#source-s2), [S3](#source-s3), [S4](#source-s4).

## Open questions

Current VM target support, collector implementation, package deployment and production hot-upgrade behavior need pinned follow-up. Fresh documentary review reuses no historical speedup as an ANVL estimate.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Messages, scalar objects and method bodies. | [S1](#source-s1) |
| [F02](../features/f02.md) | partial | Block-driven control and returns; iteration library breadth unreviewed. | [S1](#source-s1), [S6](#source-s6) |
| [F03](../features/f03.md) | partial | Objects/slots; algebraic matching not established. | [S1](#source-s1) |
| [F04](../features/f04.md) | partial | Collection prototypes and vectors; exact capacity contracts unreviewed. | [S2](#source-s2), [S6](#source-s6) |
| [F05](../features/f05.md) | partial | Strings/byte vectors; Unicode/regex suite unreviewed. | [S2](#source-s2) |
| [F06](../features/f06.md) | partial | Integer/float prototypes; broad numeric policy unreviewed. | [S2](#source-s2), [S6](#source-s6) |
| [F07](../features/f07.md) | partial | Lexical blocks cannot outlive enclosing activation in this reference. | [S1](#source-s1) |
| [F08](../features/f08.md) | unknown | No sufficient fresh evidence for the complete lazy/generator traversal family in the inspected scope. | unverified |
| [F09](../features/f09.md) | partial | Keyword messages; not arbitrary named/default function arguments. | [S1](#source-s1) |
| [F10](../features/f10.md) | language | Prototype construction and composition. | [S1](#source-s1) |
| [F11](../features/f11.md) | language | Uniform data/method slot access. | [S1](#source-s1) |
| [F12](../features/f12.md) | partial | Behavioral protocols by messages, not static conformance. | [S1](#source-s1) |
| [F13](../features/f13.md) | language | Runtime message dispatch. | [S1](#source-s1), [S4](#source-s4) |
| [F14](../features/f14.md) | language | Parent-slot delegation and dynamic inheritance. | [S1](#source-s1) |
| [F15](../features/f15.md) | partial | JIT receiver specialization, not source static generics. | [S4](#source-s4) |
| [F16](../features/f16.md) | partial | Dynamic object shape/protocols, not static narrowing. | [S1](#source-s1) |
| [F17](../features/f17.md) | unknown | No sufficient fresh evidence for the complete advanced type relations family in the inspected scope. | unverified |
| [F18](../features/f18.md) | partial | World/module organization; separate static abstraction not established. | [S6](#source-s6) |
| [F19](../features/f19.md) | partial | Block extent and proxy liveness checks; no general borrow checker. | [S1](#source-s1), [S2](#source-s2) |
| [F20](../features/f20.md) | unknown | No sufficient fresh evidence for the complete resource cleanup family in the inspected scope. | unverified |
| [F21](../features/f21.md) | partial | Managed object world; current collector cycles unqualified. | [S2](#source-s2) |
| [F22](../features/f22.md) | partial | C/C++ glue and typed foreign proxies; freestanding/atomics unreviewed. | [S2](#source-s2) |
| [F23](../features/f23.md) | partial | Message/primitive failures; some process errors nonrecoverable. | [S2](#source-s2) |
| [F24](../features/f24.md) | unknown | No sufficient fresh evidence for the complete contracts/effects/authority family in the inspected scope. | unverified |
| [F25](../features/f25.md) | partial | Processes/scheduler present; structured cancellation unreviewed. | [S6](#source-s6) |
| [F26](../features/f26.md) | partial | Process facilities; full race/isolation contract unreviewed. | [S6](#source-s6) |
| [F27](../features/f27.md) | partial | Snapshot/restart facilities are not distributed recovery guarantees. | [S2](#source-s2) |
| [F28](../features/f28.md) | unknown | No sufficient fresh evidence for the complete staging family in the inspected scope. | unverified |
| [F29](../features/f29.md) | language | Mirrors and slot annotations support reflection. | [S1](#source-s1), [S6](#source-s6) |
| [F30](../features/f30.md) | partial | IO/Unix/foreign library mechanisms; broad ecosystem unreviewed. | [S6](#source-s6) |
| [F31](../features/f31.md) | unknown | No sufficient fresh evidence for the complete packages family in the inspected scope. | unverified |
| [F32](../features/f32.md) | tooling | Live object inspection, debugger and optimization-aware reconstruction. | [S3](#source-s3), [S5](#source-s5) |
| [F33](../features/f33.md) | partial | VM and foreign glue; historical platform details require requalification. | [S2](#source-s2) |
| [F34](../features/f34.md) | partial | Live semantic inspection helps context; safe authorized edits remain separate. | [S3](#source-s3), [S5](#source-s5) |

## Source S1

[Language reference](https://handbook.selflanguage.org/2024.1/langref.html)

Inspected: Blocks, non-local returns, slots, assignment, delegation and lookup.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[VM reference](https://handbook.selflanguage.org/2024.1/vmref.html)

Inspected: Error classes, snapshots, proxies, glue conversion and stale-version warnings.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Dynamic deoptimization](https://bibliography.selflanguage.org/_static/dynamic-deoptimization.pdf)

Inspected: Source reconstruction, invalidation and tail-call/debug tradeoff; historical experiment.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Polymorphic inline caches](https://bibliography.selflanguage.org/_static/pics.pdf)

Inspected: Guarded receiver caches and benchmark limitations; no current speed transfer.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Morphic](https://handbook.selflanguage.org/2024.1/morphic.html)

Inspected: Live graphical object environment; no UI execution.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S6

[Self world](https://handbook.selflanguage.org/2024.1/selfwrld.html)

Inspected: Library organization, collections, mirrors, processes and foreign objects.

Limits: The unavailable objects.html link was corrected on 2026-10-03 to the official Self World chapter map, selfwrld.html. Narrow linked control/collection pages are cited in the granular record; this map alone is not proof of every subfeature. No compiler execution or performance qualification.

## Source S7

[Self project home page](https://selflanguage.org/)

Inspected: States the latest version is Self 2024.1, released August 2024, with the 2024.1 handbook.

Limits: Project status page only.
