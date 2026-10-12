# APL research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/apl.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Iverson 1979 design essay and Dyalog 20.0 documentation (site build 662a331439); Dyalog 20.0 is still the latest Dyalog release per dyalog.com news (dated there 2025-11-11) and the only documentation set on docs.dyalog.com on 2026-10-12. Dialects are kept distinct: ISO/IEC 13751:2001 Extended APL (published, confirmed 2024) is a separate standard not reviewed here. Tatin ecosystem distinguished from core. 2026-10-12 check: version and standard status added; no record cell changed; no execution.

[Source record](../records/apl.json)

## Design

APL's array vocabulary compresses recurring transformations, while Dyalog adds structured control, lexical dfns and classes. Iverson's case is about expressive composition and reasoning, not character count alone. [S1](#source-s1)[S4](#source-s4)[S7](#source-s7)

## Implementation

The workspace collector can reclaim cycles, squeeze arrays and compact memory. Ordinary APL threads are multiplexed; external native calls may use system threads. Native association requires accurate widths, direction and alignment. [S11](#source-s11)[S13](#source-s13)[S14](#source-s14)

## Strengths

Uniform shape-aware operations remove scalar bookkeeping, while explicit loops remain available. Default arguments and scoped dfns support reusable abstractions; Tatin supplies ecosystem packaging rather than requiring a second ANVL mechanism. [S2](#source-s2)[S6](#source-s6)[S8](#source-s8)[S15](#source-s15)

## Tradeoffs

Namespace index origin is an implicit semantic input; glyph familiarity and shape reasoning can move complexity rather than remove it. Native declarations bypass runtime type safety, and concurrency names must not be confused with CPU parallelism. [S3](#source-s3)[S11](#source-s11)[S13](#source-s13)

## Worked boundary

Reshaping four elements to six repeats values rather than rejecting size mismatch; an empty input fills the output. Changing origin from one to zero changes index results without changing expression text. Independent output/shape oracles must freeze these policies. [S2](#source-s2)[S3](#source-s3)

## Alternatives

B2/B3 compare scalar loops, readable named array pipelines and compact operators on identical transforms. B5 compares structured task lifetimes with workspace-thread adoption; ANVL need not inherit implicit origin or global mutable token pools. [S1](#source-s1)[S11](#source-s11)[S12](#source-s12)

## ANVL implications

F04/F06/F08/F09/F34 remain owned by B2/B3/B8/B10. Test dense operations under ANVL's explicit semantics rather than copy glyphs or Dyalog's shape coercions wholesale. Native/cleanup ideas route to B5/B7. [S2](#source-s2)[S10](#source-s10)[S13](#source-s13)

## Experiment

Pending: independent hand-derived empty/ragged/axis/reshape outputs and metamorphic identities under fixed numeric/origin policy; compare correctness, total repair tokens, review comprehension, allocations and throughput across loop/named/compact alternatives. Add wrong-axis and changed-origin mutants. No fresh APL execution occurred. [S1](#source-s1)[S2](#source-s2)[S3](#source-s3)

## AI native considerations

Higher information density may reduce some source volume but novel glyph tokenization, implicit context and native bindings can raise repair cost. Freeze models/tokenizers and count full task cost; source brevity is not the success criterion. [S1](#source-s1)[S3](#source-s3)

## Open questions

Numeric edge semantics, regex/Unicode normalization, static type-family comparisons and full package provenance need deeper qualification. Collector pause costs and native callback lifetime need measurement; this broad documentary review does not reproduce commercial-runtime performance. [S13](#source-s13)[S14](#source-s14)[S15](#source-s15)

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Assignment, arithmetic and function forms. | [S1](#source-s1), [S4](#source-s4) |
| [F02](../features/f02.md) | language | Array operations plus explicit while/repeat/for and leave/continue/return. | [S8](#source-s8) |
| [F03](../features/f03.md) | partial | Nested arrays and class fields provide structured data; static exhaustive ADTs not established. | [S2](#source-s2), [S7](#source-s7) |
| [F04](../features/f04.md) | partial | Ranked/nested arrays and reshape; complete map/set library inventory not reviewed. | [S2](#source-s2) |
| [F05](../features/f05.md) | partial | Character vectors and native Unicode encoding conversions; regex/normalization policies not fully inspected. | [S1](#source-s1), [S13](#source-s13) |
| [F06](../features/f06.md) | partial | Vectorized arithmetic and compact numeric storage; decimal/native numeric encodings documented, full range rules unreviewed. | [S1](#source-s1), [S13](#source-s13), [S14](#source-s14) |
| [F07](../features/f07.md) | language | Anonymous/nested dfns and operator operands; lexical dfn scope differs from traditional dynamic scope. | [S4](#source-s4), [S5](#source-s5) |
| [F08](../features/f08.md) | partial | Reduction/scan/each and higher-order composition; laziness/generators not established. | [S1](#source-s1), [S4](#source-s4) |
| [F09](../features/f09.md) | partial | Monadic/dyadic calls and lazily evaluated default left argument. | [S6](#source-s6) |
| [F10](../features/f10.md) | language | Class constructors, public/private/shared members and composition. | [S7](#source-s7) |
| [F11](../features/f11.md) | language | Methods, properties and fields. | [S7](#source-s7) |
| [F12](../features/f12.md) | partial | NET interface interoperability via IDisposable established; general constrained generic protocols not inspected. | [S10](#source-s10) |
| [F13](../features/f13.md) | partial | Dynamic class methods and native loaded functions; full plugin lifecycle not established. | [S7](#source-s7), [S13](#source-s13) |
| [F14](../features/f14.md) | language | Base-class inheritance and same-name member replacement. | [S7](#source-s7) |
| [F15](../features/f15.md) | partial | Generic array operations over values; static type-parameter inference/specialization not established. | [S1](#source-s1), [S2](#source-s2) |
| [F16](../features/f16.md) | unknown | No sufficient fresh evidence for the structural/nullable typing family in the inspected scope. | unverified |
| [F17](../features/f17.md) | unknown | No sufficient fresh evidence for the advanced type relations family in the inspected scope. | unverified |
| [F18](../features/f18.md) | partial | Namespaces and class encapsulation; full module export policy not inspected. | [S3](#source-s3), [S7](#source-s7) |
| [F19](../features/f19.md) | partial | Call-by-value arrays; native input/output directions with copied in/out buffers, not borrow checking. | [S13](#source-s13) |
| [F20](../features/f20.md) | partial | Disposable enforces NET IDisposable on block exits; not universal finalization of arbitrary resources. | [S10](#source-s10) |
| [F21](../features/f21.md) | language | Workspace automatic memory management includes unreachable reference cycles and compaction. | [S14](#source-s14) |
| [F22](../features/f22.md) | partial | Declared native FFI and layouts; incorrect declarations can corrupt/crash workspace. | [S13](#source-s13) |
| [F23](../features/f23.md) | language | Event-code traps and propagation with stack cutback. | [S9](#source-s9) |
| [F24](../features/f24.md) | partial | Encapsulation and runtime checks; static effect/capability or contract proofs not established. | [S7](#source-s7), [S9](#source-s9) |
| [F25](../features/f25.md) | partial | Asynchronous spawn and thread termination; parent completion adopts rather than cancels children. | [S11](#source-s11) |
| [F26](../features/f26.md) | language | Workspace threading and token-pool synchronization; ordinary APL threads execute one at a time. | [S11](#source-s11), [S12](#source-s12) |
| [F27](../features/f27.md) | partial | Workspace persistence restricted while non-base threads run; no distributed supervision guarantee. | [S11](#source-s11) |
| [F28](../features/f28.md) | unknown | No sufficient fresh evidence for the staging family in the inspected scope. | unverified |
| [F29](../features/f29.md) | partial | Native name association establishes functions dynamically; complete introspection inventory unreviewed. | [S13](#source-s13) |
| [F30](../features/f30.md) | partial | Native library/NET access plus file-error examples; full networking/database/crypto libraries unreviewed. | [S9](#source-s9), [S13](#source-s13) |
| [F31](../features/f31.md) | tooling | Tatin supplies reusable libraries/dependency management; assets can include native binaries. | [S15](#source-s15) |
| [F32](../features/f32.md) | partial | Interactive functions, tracing and monitoring documented; diamondized control syntax has observability limits. | [S4](#source-s4), [S8](#source-s8) |
| [F33](../features/f33.md) | partial | Dyalog runtime on multiple hosts and native/NET integration; no freestanding/AOT portability claim. | [S13](#source-s13) |
| [F34](../features/f34.md) | partial | Dense compositional notation is a candidate for task-efficiency trials, not evidence of tokenizer or agent superiority. | [S1](#source-s1) |

## Source S1

[Notation as a Tool of Thought](https://www.jsoftware.com/papers/tot1.htm)

Inspected: Section 1: economy, suggestivity, arrays, scan/reduction and executable mathematical examples.

Limits: Historical design rationale, not contemporary AI evaluation.

## Source S2

[Reshape](https://docs.dyalog.com/20.0/language-reference-guide/primitive-functions/reshape/)

Inspected: Whole semantic definition and empty/cyclic fill examples.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Index origin](https://docs.dyalog.com/20.0/language-reference-guide/system-functions/io/)

Inspected: Namespace-scoped zero/one origin and affected primitives.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Dfns and Dops](https://docs.dyalog.com/20.0/programming-reference-guide/defined-functions-and-operators/dfns-and-dops/dynamic-functions-and-operators/)

Inspected: Function expressions, operands and nested definitions.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Lexical name scope](https://docs.dyalog.com/20.0/programming-reference-guide/defined-functions-and-operators/dfns-and-dops/static-name-scope/)

Inspected: Outward lexical lookup contrasted with traditional dynamic scope.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S6

[Default left argument](https://docs.dyalog.com/20.0/programming-reference-guide/defined-functions-and-operators/dfns-and-dops/default-left-argument/)

Inspected: Lazy default evaluation and ambivalent calls.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S7

[Classes](https://docs.dyalog.com/20.0/programming-reference-guide/object-oriented-programming/introducing-classes/introducing-classes/)

Inspected: Public/private/shared members, inheritance and replacement.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S8

[Control structures](https://docs.dyalog.com/20.0/programming-reference-guide/defined-functions-and-operators/traditional-functions-and-operators/control-structures/control-structures-summary/)

Inspected: Loops, conditions, leave/continue/return and diagnostic/profiling warning.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S9

[Trap](https://docs.dyalog.com/20.0/programming-reference-guide/defined-functions-and-operators/traditional-functions-and-operators/control-structures/trap/)

Inspected: Event selection, stack cutback, nested handlers and disabled trapping in handler.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S10

[Disposable](https://docs.dyalog.com/20.0/programming-reference-guide/defined-functions-and-operators/traditional-functions-and-operators/control-structures/disposable/)

Inspected: NET IDisposable normal/branch/trapped-error cleanup boundary.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S11

[APL threads](https://docs.dyalog.com/20.0/programming-reference-guide/threads/multithreading-overview/)

Inspected: Cooperative workspace threads, parent adoption and workspace-save restriction.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S12

[Thread synchronization](https://docs.dyalog.com/20.0/programming-reference-guide/threads/synchronising-threads/)

Inspected: Typed/value tokens, consuming positive tokens and persistent negative-token wakeup.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S13

[Native association](https://docs.dyalog.com/20.0/language-reference-guide/system-functions/na/)

Inspected: ABI declaration, ownership direction, explicit padding, Unicode widths and external thread option.

Limits: Inspected through threading section; whole native interface not audited.

## Source S14

[Workspace available](https://docs.dyalog.com/20.0/language-reference-guide/system-functions/wa/)

Inspected: Cycle collection, numeric compaction, memory movement and OS return behavior.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S15

[Tatin](https://aplteam.github.io/Tatin/)

Inspected: Package/dependency scope and non-code package assets.

Limits: Community package tooling, not an APL language standard.

## Source S16

[ISO/IEC 13751:2001 Extended APL catalogue entry](https://www.iso.org/standard/22817.html)

Inspected: Title Programming language Extended APL, edition 1, published 2001, status Published, reviewed and confirmed 2024-09-24.

Limits: Catalogue metadata only; the standard text was not read and Dyalog behavior is not assumed to match it.

## Source S17

[Dyalog news](https://www.dyalog.com/news.htm)

Inspected: Latest release announcement: Dyalog version 20.0 now available (news item dated 2025-11-11).

Limits: News page; release notes not audited.
