# Forth research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/forth.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Forth 2012 standard as published on forth-standard.org (the official Forth 2012 / Forth200x committee site); later Forth200x drafts (e.g. forth19-1) are not a newer published standard. Gforth: latest numbered release 0.7.3 per gforth.org, online manual labelled 0.7.9_20180815; vendor extensions not treated as portable core. 2026-10-12 check: standard/implementation versions pinned; no record cell changed; no execution.

[Source record](../records/forth.json)

## Design

Stack composition and extensible compilation make a compact core, with explicit environmental dependencies rather than one universal runtime [S1](#source-s1), [S6](#source-s6).

## Implementation

Gforth explains direct/indirect threaded dispatch using GNU C; this is interpreter dispatch, not OS threading. Object packages add method maps/selectors atop extensible words. Optional pthread facilities are a separate layer [S8](#source-s8), [S9](#source-s9), [S11](#source-s11), [S14](#source-s14).

## Strengths

Stack-effect notation can summarize compositional interfaces and encourage small factored words [S4](#source-s4).

## Tradeoffs

The standard does not require checking operand types. Compact source shifts reasoning into stack state; comments or AI summaries may be stale [S1](#source-s1), [S4](#source-s4).

## Worked boundary

Worked case: CATCH saves a stack depth, a word overwrites stack slots and THROW restores depth. Restored slots need not hold original values; a file write remains committed despite control recovery [S2](#source-s2), [S3](#source-s3). A queued string sends its address, not an isolated copy; the sender must keep it valid and read-only. The cooperative no-switch interval is not an exclusion guarantee under pthreads [S15](#source-s15).

## Alternatives

Compare typed named-value calls, library composition and generated semantic summaries. Keep the typed baseline if fewer tokens increase diagnosis effort [S7](#source-s7).

## ANVL implications

F07/F20/F23/F28/F34/P09 route B3/B5/B6/B8; B7/B10 own actual embedded ABI/footprint study. Do not adopt an unchecked public stack [S7](#source-s7). Optional objects show why matrix cells must distinguish library expressiveness from core syntax; B4/B8 should compare total API/diagnostic cost [S10](#source-s10), [S11](#source-s11).

## Experiment

B8 equal-budget transformation/repair with mismatched stack types and stale summaries; B6 compile-time host-effect/throw controls; B10 measures actual target footprint only after matching behavior [S7](#source-s7).

## AI native considerations

Machine-checked stack/effect summaries could improve compact composition, but generated comments are not semantic authority or an independent oracle [S4](#source-s4), [S7](#source-s7).

## Open questions

Core and scoped Gforth object/memory/concurrency extensions are documented. Lazy-sequence libraries, ecosystem package resolution, durable recovery and AI outcomes remain unknown; standard portability does not imply a safe sandbox or uniform object/task implementation [S6](#source-s6), [S9](#source-s9), [S10](#source-s10), [S15](#source-s15).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Words, constants, arithmetic and conditional execution. | [S1](#source-s1) |
| [F02](../features/f02.md) | language | Core looping and execution control. | [S1](#source-s1) |
| [F03](../features/f03.md) | partial | Library structures/fields; checked variants unestablished. | [S12](#source-s12) |
| [F04](../features/f04.md) | partial | Memory-address sequences; container libraries unreviewed. | [S1](#source-s1) |
| [F05](../features/f05.md) | partial | Character/string word sets; Unicode/regex optional/unreviewed. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | Cells/double numbers/optional floats; representation-dependent. | [S1](#source-s1) |
| [F07](../features/f07.md) | partial | Execution tokens; typed captures not established. | [S1](#source-s1), [S2](#source-s2) |
| [F08](../features/f08.md) | unknown | Not established in this source review; see open_questions before relying on this capability. | unverified |
| [F09](../features/f09.md) | partial | Stack effects determine inputs; named/default APIs unestablished. | [S4](#source-s4) |
| [F10](../features/f10.md) | library | Optional object construction and composition. | [S10](#source-s10), [S11](#source-s11) |
| [F11](../features/f11.md) | library | Selectors and methods via object packages. | [S11](#source-s11) |
| [F12](../features/f12.md) | partial | Library interfaces, not static trait proofs. | [S11](#source-s11) |
| [F13](../features/f13.md) | partial | Execution-token dispatch; plugin lifecycle unreviewed. | [S1](#source-s1) |
| [F14](../features/f14.md) | library | Class extension and method override. | [S11](#source-s11) |
| [F15](../features/f15.md) | partial | Stack-polymorphic words, not enforced generic types. | [S1](#source-s1), [S4](#source-s4) |
| [F16](../features/f16.md) | partial | Manual address/tag representations; no core static narrowing. | [S1](#source-s1), [S12](#source-s12) |
| [F17](../features/f17.md) | absent | Standard cell/word model supplies no associated-type/GADT checker. | [S1](#source-s1) |
| [F18](../features/f18.md) | partial | Dictionaries/search order; checked module visibility unestablished. | [S1](#source-s1) |
| [F19](../features/f19.md) | partial | Explicit addresses; ownership checking not required. | [S1](#source-s1) |
| [F20](../features/f20.md) | partial | Explicit free; library critical-section unlock on exception. | [S13](#source-s13), [S15](#source-s15) |
| [F21](../features/f21.md) | partial | Shared/manual heap and optional GC; cycle policy unreviewed. | [S13](#source-s13), [S16](#source-s16) |
| [F22](../features/f22.md) | partial | Addresses/cells; ABI and target properties environmental. | [S1](#source-s1), [S6](#source-s6) |
| [F23](../features/f23.md) | language | Optional CATCH/THROW and error-result conventions. | [S2](#source-s2), [S3](#source-s3) |
| [F24](../features/f24.md) | partial | Stack-effect descriptions, not checked effects/authority. | [S4](#source-s4) |
| [F25](../features/f25.md) | partial | Optional multitaskers, not structured cancellation. | [S14](#source-s14) |
| [F26](../features/f26.md) | library | Gforth pthreads, locks and event queues. | [S15](#source-s15) |
| [F27](../features/f27.md) | unknown | Not established in this source review; see open_questions before relying on this capability. | unverified |
| [F28](../features/f28.md) | language | Distinct compilation/interpretation/execution and defining words. | [S1](#source-s1) |
| [F29](../features/f29.md) | partial | Dictionary introspection varies; typed reflection unestablished. | [S1](#source-s1), [S6](#source-s6) |
| [F30](../features/f30.md) | partial | Optional file/facility words; broad service libraries unreviewed. | [S1](#source-s1) |
| [F31](../features/f31.md) | unknown | Modern package/version workflow unreviewed. | unverified |
| [F32](../features/f32.md) | partial | Interactive execution and programming tools; debugger scope varies. | [S1](#source-s1), [S5](#source-s5) |
| [F33](../features/f33.md) | partial | Portable engine design; actual target assumptions required. | [S5](#source-s5), [S6](#source-s6) |
| [F34](../features/f34.md) | unknown | Token density/repair advantage unmeasured. | unverified |

## Source S1

[Forth usage requirements](https://forth-standard.org/standard/usage)

Inspected: Data types, interpretation/compilation/execution, stacks and environmental dependencies.

Limits: No required static type checking; optional word sets separate.

## Source S2

[CATCH](https://forth-standard.org/standard/exception/CATCH)

Inspected: Execution-token invocation and exception frame.

Limits: Optional word set.

## Source S3

[THROW](https://forth-standard.org/standard/exception/THROW)

Inspected: Stack restoration and caveat on restored slot contents.

Limits: Not memory/resource/effect rollback.

## Source S4

[Stack-effect comments](https://gforth.org/manual/Stack_002dEffect-Comments-Tutorial.html)

Inspected: Input/output stack notation and factoring guidance.

Limits: Comments do not enforce types.

## Source S5

[Gforth engine](https://gforth.org/manual/Engine.html)

Inspected: Implementation organization and threaded-engine references.

Limits: Overview only; no complete engine audit.

## Source S6

[Documentation requirements](https://forth-standard.org/standard/doc)

Inspected: Implementation-defined behavior and environmental documentation.

Limits: Portability depends on recorded environment.

## Source S7

[Inherited Forth review](../../languages/forth.md)

Inspected: Composition/density/recovery comparisons and gates.

Limits: No execution or footprint measurement.

## Source S8

[Gforth threading engine](https://gforth.org/manual/Threading.html)

Inspected: Direct/indirect interpreter dispatch and GNU C labels-as-values.

Limits: Threaded-code dispatch is distinct from concurrent tasks.

## Source S9

[Gforth portability](https://gforth.org/manual/Portability.html)

Inspected: Historical GNU C tradeoffs and compiler-sensitive register optimization.

Limits: Historical implementation rationale, not modern cross-target benchmark.

## Source S10

[Object-oriented Forth](https://gforth.org/manual/Object_002doriented-Forth.html)

Inspected: Three optional object packages and inclusion model.

Limits: Libraries, not universally preloaded core language.

## Source S11

[Objects glossary](https://gforth.org/manual/Objects-Glossary.html)

Inspected: Classes, interfaces, selectors, construction and override words.

Limits: No static object-type checking inferred.

## Source S12

[Structure usage](https://gforth.org/manual/Structure-Usage.html)

Inspected: Fields, nested records, extension, alignment and allocation.

Limits: Alignment requirements are explicit and environment-dependent.

## Source S13

[Heap allocation](https://gforth.org/manual/Heap-Allocation.html)

Inspected: Allocate/free/resize and standard-versus-Gforth behavior.

Limits: Manual lifetime, no ownership checker.

## Source S14

[Gforth multitaskers](https://gforth.org/manual/Multitasker.html)

Inspected: Cooperative and pthread-based execution options.

Limits: Implementation extension, not Standard Forth concurrency.

## Source S15

[Pthreads](https://gforth.org/manual/Pthreads.html)

Inspected: Tasks, semaphores, exception-safe critical sections and message queues.

Limits: Shared messages contain addresses; atomics marked experimental.

## Source S16

[Memory tutorial](https://gforth.org/manual/Memory-Tutorial.html)

Inspected: Dictionary stack allocation, manual heap and optional GC mention.

Limits: GC availability only; collector behavior not investigated.

## Source S17

[Forth standard home page](https://forth-standard.org/)

Inspected: Describes itself as the official website of the Forth 2012 Standard and the Forth200x committee; links forth-2012.pdf.

Limits: Status/landing page; no newer published standard is announced there.

## Source S18

[Gforth home page and manual front page](https://gforth.org/)

Inspected: Lists 0.7.3 as the latest release; the online manual (gforth.org/manual/) states it documents version 0.7.9_20180815.

Limits: Release labels only; the snapshot date and current development state were not otherwise verified.
