# Pharo/Smalltalk research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/pharo-smalltalk.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Pharo 9 reference chapters, dated 2020 uFFI/2021 concurrency/2023 deep-reference books, rolling VM pharo-12 branch and July 2026 completion study; not all Smalltalk or a single qualified binary. Release context rechecked 2026-10-12: current stable line is Pharo 13 (released 2025-05-21; 13.1 on 2025-06-26) and Pharo 14 is announced but not yet released (delay notice 2026-06-29); the cited book chapters predate both. 2026-10-12 check: version context added; no record cell changed; no execution.

[Source record](../records/pharo-smalltalk.json)

## Design

Uniform objects/messages combine language and inspectable environment [S1](#source-s1). Smalltalk-family grouping does not imply every dialect shares current Pharo behavior.

## Implementation

The VM combines bytecode, a baseline JIT and generational collection [S6](#source-s6); source-level processes share memory and coordinate with synchronization objects [S13](#source-s13). Implementation routes are inspected, not measured costs or an audit of the moving collector.

## Strengths

Integrated tests, debugger and object views connect behavior to source; traits and libraries supply reuse without many core forms [S2](#source-s2), [S3](#source-s3).

## Tradeoffs

Broad reflection and live mutation enlarge the trusted surface [S2](#source-s2). A saved image is not independently reproducible source/dependency state; this is our engineering inference.

## Worked boundary

A C pointer to a pinned Pharo object can still dangle when no Pharo reference retains it: address stability is not liveness [S7](#source-s7). Separately, the exception examples run a selected handler before unwind cleanup [S14](#source-s14); a port assuming the reverse order changes observable behavior.

## Alternatives

Cold rebuild/restart, identity-bound incremental rebuild and isolated replayable sessions; compare against Self/Interlisp mechanisms without adopting an image runtime.

## ANVL implications

B8/RI-LIVE-ENVIRONMENT studies inspection first; B9 requires declared cold-build provenance; B7 must revoke foreign handles across restores. New live authority remains gated.

## Experiment

B7/B8 baseline: cold rebuild and explicit owned foreign handle versus warm image/edit and pinned-but-unretained handle. Freeze expected cleanup order, state identity and single external write; inject stale closures, collection and duplicate callbacks. Measure latency, retained memory and failure detection. Trigger on live-inspection/interop consumers; reopen only if isolation survives the faults and total workflow cost improves. Separate B10 context trials compare relevant bodies, signatures and equal-budget irrelevant context using held-out executable outcomes, not similarity alone.

## AI native considerations

The 2026 study separates tested method completions from untested repository similarity; recent changed-method context helped the latter, but contamination and simulated rather than live use limit transfer [S15](#source-s15). ANVL inference: compare structured context strategies under executable correctness, latency and authority checks before considering specialization. Custom printOn: methods execute code [S8](#source-s8), so inspection is not automatically passive.

## Open questions

Core data, cleanup, VM, FFI and concurrency gaps were narrowed using recovered primary sources. Current image/package reproducibility, structured cancellation, static effect/authority extensions and exact foreign layouts still need targeted research/qualification. Dated source variants are explicit; no Pharo execution, binary conformance or completion-study reproduction occurred.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Objects/messages and scalar evaluation. | [S1](#source-s1) |
| [F02](../features/f02.md) | partial | Boolean/block messages implement branching and whileTrue:/whileFalse: loops; non-local return and unwind behavior are explicit, not C-style loop syntax. | [S10](#source-s10), [S14](#source-s14) |
| [F03](../features/f03.md) | partial | Objects, not a static ADT guarantee. | [S1](#source-s1) |
| [F04](../features/f04.md) | partial | Fixed Array, growable OrderedCollection, hashed Dictionary/Set and immutable Interval; protocols supply map/filter/fold across representations. | [S9](#source-s9) |
| [F05](../features/f05.md) | library | String/Character containers differ from ByteArray; shared stream APIs support text/binary representations. Encoding components exist; grapheme and malformed-input policy remain target tests. | [S9](#source-s9), [S12](#source-s12), [S16](#source-s16) |
| [F06](../features/f06.md) | partial | Automatic small/large Integer representation changes, exact Fraction and Float with infinity/NaN; this is not fixed-width checked arithmetic. | [S8](#source-s8) |
| [F07](../features/f07.md) | language | Closures with non-local return. | [S2](#source-s2) |
| [F08](../features/f08.md) | partial | Collection do:/collect:/select:/inject:into: and positionable ReadStream/WriteStream; streaming traversal avoids modifying a collection during do:. | [S9](#source-s9), [S12](#source-s12) |
| [F09](../features/f09.md) | partial | Keyword selector parts bind positional arguments; alternate selectors can supply convenience APIs. Not C# named/default parameter checking. | [S10](#source-s10) |
| [F10](../features/f10.md) | language | Class/instance composition and encapsulation. | [S1](#source-s1), [S2](#source-s2) |
| [F11](../features/f11.md) | language | Methods and mutable slots. | [S2](#source-s2) |
| [F12](../features/f12.md) | partial | Traits/protocols; not static interface checking. | [S1](#source-s1), [S2](#source-s2) |
| [F13](../features/f13.md) | language | Dynamic message dispatch and proxies. | [S2](#source-s2) |
| [F14](../features/f14.md) | language | Single inheritance and traits. | [S2](#source-s2) |
| [F15](../features/f15.md) | partial | Dynamic reuse; static inference not claimed. | [S1](#source-s1) |
| [F16](../features/f16.md) | partial | Dynamically checked message protocols and nil objects, without static nullability or structural-row proofs. | [S1](#source-s1), [S11](#source-s11) |
| [F17](../features/f17.md) | absent | The described core has no static type declarations/interfaces; dependent/refinement proofs are not provided by its dynamic class model. This does not rule out external extensions. | [S1](#source-s1), [S11](#source-s11) |
| [F18](../features/f18.md) | partial | Packages/classes organize code, but methods are public; a protocol named private is a convention, not an access boundary. | [S11](#source-s11), [S16](#source-s16) |
| [F19](../features/f19.md) | partial | Reference sharing and shallowCopy/postCopy/deepCopy APIs; shallow copies retain nested aliases, not exclusive ownership or borrow checking. | [S8](#source-s8) |
| [F20](../features/f20.md) | library | Block ensure: runs cleanup on normal/non-local exits; ifCurtailed: is abnormal-exit-only. Foreign finalization is separate from deterministic scope cleanup. | [S14](#source-s14), [S7](#source-s7) |
| [F21](../features/f21.md) | partial | VM generational GC uses nursery/semi-space young collection and mark-compact old space. Foreign retention is a separate lifetime obligation. | [S6](#source-s6), [S7](#source-s7) |
| [F22](../features/f22.md) | partial | uFFI marshals C calls/structures; current VM uses libFFI and worker-thread non-blocking calls. Pinning prevents movement, not collection; external buffers can lose bounds safety. | [S6](#source-s6), [S7](#source-s7) |
| [F23](../features/f23.md) | partial | on:do: handlers can return, resume or pass; handler execution can precede ensure: unwinding. Not equivalent to ordinary stack-unwinding-only exceptions. | [S14](#source-s14) |
| [F24](../features/f24.md) | unknown | No sufficient fresh evidence for the complete contracts/effects/authority family in the inspected scope. | unverified |
| [F25](../features/f25.md) | partial | Green Process lifecycle and Promise/SharedQueue mechanisms; the reviewed low-level system does not establish structured task cancellation. | [S13](#source-s13) |
| [F26](../features/f26.md) | partial | Shared-memory green processes interleave; priorities can preempt and peers yield. Semaphore/Mutex coordinate access; no static race-freedom guarantee follows. | [S13](#source-s13) |
| [F27](../features/f27.md) | partial | Images and method restart; not distributed rollback. | [S2](#source-s2) |
| [F28](../features/f28.md) | partial | Compiler customization; hygienic staging contract unreviewed. | [S2](#source-s2) |
| [F29](../features/f29.md) | language | Metaclasses, reflective objects and AST instrumentation. | [S2](#source-s2) |
| [F30](../features/f30.md) | partial | Filesystem, HTTP(S), TCP/UDP, JSON and encoding components supplement collections/streams; full cryptographic and parser-hardening audits remain outside this inventory. | [S16](#source-s16), [S12](#source-s12) |
| [F31](../features/f31.md) | partial | Metacello records versioned project/package dependencies as methods; Iceberg supplies Git integration. Neither saved images nor metadata-as-code alone prove reproducible, sandboxed builds. | [S14](#source-s14), [S3](#source-s3) |
| [F32](../features/f32.md) | tooling | Live debugger, inspectors, SUnit and Git integration. | [S1](#source-s1), [S3](#source-s3) |
| [F33](../features/f33.md) | partial | VM bytecode plus baseline JIT, with Windows/macOS/Linux and ARM build routes. No current target binary or cold-deployment closure qualified here. | [S6](#source-s6) |
| [F34](../features/f34.md) | partial | Live semantic inspection and a 2026 low-resource completion study; method tests differ from repository code-similarity scores. No general agent safety or ANVL advantage established. | [S1](#source-s1), [S15](#source-s15) |

## Source S1

[Pharo project](https://pharo.org/)

Inspected: Object/message model and live debugger capabilities; marketing performance claims not adopted.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Pharo features](https://pharo.org/features)

Inspected: Reflection, traits, process management, FFI, images, compiler and Git mechanisms.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Pharo 9 book](https://books.pharo.org/pharo-by-example9/)

Inspected: 2022 edition scope: core libraries, traits, SUnit, Iceberg and metaclasses.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Pharo documentation](https://pharo.org/documentation)

Inspected: Maintained tooling/library/reference routes; no claim every linked source read.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Pharo 9 full text](https://books.pharo.org/pharo-by-example9/pdf/2022-03-26-index.pdf)

Inspected: Fresh access attempted; inherited selected excerpt remains in old dossier.

Limits: Fetch timeout; not newly inspected. Recovered selected reference chapters separately below, not this complete edition.

## Source S6

[Pharo VM implementation overview](https://github.com/pharo-project/pharo-vm)

Inspected: Bytecode, baseline JIT, collector and non-blocking foreign-call mechanisms in pharo-12 branch README.

Limits: Rolling implementation description, not measured latency or audit of generated machine code.

## Source S7

[Unified FFI, February 2020, chapters 4 and 6](https://books.pharo.org/booklet-uffi/pdf/2020-02-12-uFFI-V1.0.1.pdf)

Inspected: Pharo/C allocation, array bounds, pinning, retention and external-object finalization.

Limits: Dated binding contract; current layouts and callbacks require version-specific tests.

## Source S8

[Pharo 9: Basic classes](https://github.com/SquareBracketAssociates/NewPharoByExample9/blob/master/Chapters/BasicClasses/BasicClasses.pillar)

Inspected: Equality/hash versus identity, shallow/deep copying, numbers and object printing.

Limits: Recovered primary book source; dated examples, not all current library behavior.

## Source S9

[Pharo 9: Collections](https://github.com/SquareBracketAssociates/NewPharoByExample9/blob/master/Chapters/Collections/Collections.md)

Inspected: Fixed/growable collections, hashing, mutability, character/byte containers and enumeration protocols.

Limits: Documentary reference; complexity and Unicode edge cases not benchmarked.

## Source S10

[Pharo 9: Syntax in a nutshell](https://github.com/SquareBracketAssociates/NewPharoByExample9/blob/master/Chapters/SyntaxNutshell/SyntaxNutshell.pillar)

Inspected: Literals, message selectors and block-controlled loops.

Limits: Pharo 9 syntax scope, not static-typing extension research.

## Source S11

[Pharo 9: Object model](https://github.com/SquareBracketAssociates/NewPharoByExample9/blob/master/Chapters/PharoObjectModel/PharoObjectModel.md)

Inspected: Instance state, dynamic method lookup, public methods, private-protocol convention, inheritance and doesNotUnderstand: delegation.

Limits: Protocols organize methods; their names are not access-control enforcement.

## Source S12

[Pharo 9: Streams](https://github.com/SquareBracketAssociates/NewPharoByExample9/blob/master/Chapters/Streams/Streams.md)

Inspected: Read/write streams, positioning, collection mutation boundaries and stream construction.

Limits: No reuse of dated timing examples as current performance evidence.

## Source S13

[Concurrent Programming in Pharo, September 2021](https://books.pharo.org/booklet-ConcurrentProgramming/pdf/ConcurrentProgramming.pdf)

Inspected: Shared-memory green processes, scheduling, semaphores, Mutex and Promise/SharedQueue examples.

Limits: Low-level concurrency reference; not proof of race freedom, parallel execution or structured cancellation.

## Source S14

[Deep Into Pharo, September 2023 build](https://books.pharo.org/deep-into-pharo/pdf/2023-09-02-DeepIntoPharo.pdf)

Inspected: Selected exception/unwind implementation and Metacello versioned-dependency chapters.

Limits: Historical examples remain in this build; complete book and current package ecosystem not audited.

## Source S15

[Teaching LLMs a Low-Resource Language, v1 July 2026](https://arxiv.org/html/2607.04939v1)

Inspected: Method-level executable tests versus repository similarity metrics, context treatments, data split and explicit study limitations.

Limits: Published study not reproduced; repository completions lack executable tests, contamination not excluded, and no live developer or authority-safety evaluation.

## Source S16

[Pharo delivery components](https://pharo.org/aboutWhatIsPharo)

Inspected: Filesystem, network, encoding, JSON, test/refactoring tools and packaging component inventory.

Limits: Inventory establishes named components, not security or compatibility qualification.

## Source S17

[Pharo news](https://pharo.org/news)

Inspected: Pharo 13 released 2025-05-21, Pharo 13.1 2025-06-26, Pharo 14 timeline/delay notice 2026-06-29 and Pharo 14 VM beta 2026-06-12.

Limits: News index; release notes themselves not audited.
