# Swift research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/swift.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling official Swift book sources (book main declares Swift 6.4; Swift 6.4 released 2026-09-15 and confirmed current on 2026-10-12); SE-0306 implementation baseline Swift 5.5, not a claim that proposal text covers all current isolation modes. 2026-10-12 check: F04/F19 notes extended for Span and noncopyable UniqueArray; no cell support changed; no execution.

[Source record](../records/swift.json)

## Design

Value-oriented APIs and protocols coexist with reference objects and actors; safety rules must be considered across these boundaries [S2](#source-s2), [S3](#source-s3), [S4](#source-s4).

## Implementation

ARC and actor scheduling impose different lifetime/interleaving contracts; cancellation handlers can run while work is still active [S3](#source-s3), [S4](#source-s4).

## Strengths

Argument labels, constrained protocols and explicit absence expose intent; structured child tasks provide lifecycle structure [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S6](#source-s6).

## Tradeoffs

Closure cycles, cooperative cancellation and reentrant actors leave application invariants to deliberate design. Inout is not unrestricted aliasing [S4](#source-s4), [S5](#source-s5), [S6](#source-s6).

## Worked boundary

Worked case: an actor checks balance, awaits authorization, then debits. Another request can change balance during suspension; data-race freedom does not prevent overspending. Revalidate/version state or use a short synchronous commit [S5](#source-s5). Independently, calling a mutating method with the same value as its inout argument conflicts. A foreign annotation claiming a view is independent is trusted and can misdescribe lifetime [S13](#source-s13), [S15](#source-s15).

## Alternatives

Compare sequential owner, bounded message ownership and checked state phases. Non-reentrant actors can instead introduce cyclic waits [S5](#source-s5), [S10](#source-s10).

## ANVL implications

F07/F12/F19/F21/F25/F26 route B3/B4/B5/B6/B7; defer mandatory actors/ARC until a consumer justifies them [S10](#source-s10).

## Experiment

B5: reproduce overspend and A-to-B-to-A waits against independent histories; charge retained captures, cancellation completion and queue capacity before latency claims [S10](#source-s10).

## AI native considerations

B8/P02 may expose suspension and state-validity boundaries to agents; suggestions cannot authorize retries or equate isolation with transactionality [S5](#source-s5), [S10](#source-s10).

## Open questions

Source access gaps are resolved for packages, macros, exclusivity and C++ bridging. Every noncopyable extension, macro sandbox configuration, platform-specific ABI and model performance remains outside this bounded review; no Swift execution claimed [S11](#source-s11), [S12](#source-s12), [S13](#source-s13), [S15](#source-s15).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, functions, checked arithmetic. | [S1](#source-s1), [S6](#source-s6) |
| [F02](../features/f02.md) | language | Loops, guard and early exits. | [S7](#source-s7) |
| [F03](../features/f03.md) | language | Tuples/enum patterns and exhaustive switch. | [S1](#source-s1), [S7](#source-s7) |
| [F04](../features/f04.md) | library | Array/Set/Dictionary; Span views (6.2) and noncopyable UniqueArray (6.4); detailed cost unreviewed. | [S1](#source-s1), [S17](#source-s17) |
| [F05](../features/f05.md) | partial | String/interpolation; regex/packing library unreviewed. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | Fixed numerics; decimal/big-number bundle unreviewed. | [S1](#source-s1) |
| [F07](../features/f07.md) | language | Function values and capturing closures. | [S4](#source-s4), [S6](#source-s6) |
| [F08](../features/f08.md) | partial | Async sequences; full generator bundle unreviewed. | [S3](#source-s3) |
| [F09](../features/f09.md) | language | Labels, defaults and variadic calls. | [S6](#source-s6) |
| [F10](../features/f10.md) | partial | Class/value composition; full access-control chapter unreviewed. | [S2](#source-s2), [S4](#source-s4) |
| [F11](../features/f11.md) | language | Methods/properties/protocol extensions. | [S2](#source-s2) |
| [F12](../features/f12.md) | language | Protocols and constrained conformance. | [S2](#source-s2), [S8](#source-s8) |
| [F13](../features/f13.md) | partial | Protocol values; plugin boundary separate. | [S2](#source-s2) |
| [F14](../features/f14.md) | partial | Class/protocol inheritance; complete override rules unreviewed. | [S2](#source-s2) |
| [F15](../features/f15.md) | language | Generics, inference and constraints. | [S8](#source-s8) |
| [F16](../features/f16.md) | partial | Optionals and pattern narrowing; structural unions unestablished. | [S1](#source-s1), [S7](#source-s7) |
| [F17](../features/f17.md) | partial | Associated types/where constraints; dependent types unestablished. | [S8](#source-s8) |
| [F18](../features/f18.md) | language | Module/package/file access levels. | [S14](#source-s14) |
| [F19](../features/f19.md) | partial | Value semantics, inout exclusivity; noncopyable types, Span and 6.4 noncopyable containers documented, coverage separate. | [S6](#source-s6), [S15](#source-s15), [S17](#source-s17) |
| [F20](../features/f20.md) | language | defer cleanup on scope exits. | [S9](#source-s9) |
| [F21](../features/f21.md) | partial | ARC with explicit weak/unowned cycle management. | [S4](#source-s4) |
| [F22](../features/f22.md) | partial | C/C++ bridging with view/lifetime obligations. | [S13](#source-s13) |
| [F23](../features/f23.md) | language | Optional absence and throw/try/catch. | [S1](#source-s1), [S9](#source-s9) |
| [F24](../features/f24.md) | partial | Assertions/preconditions; full effects/authority system unestablished. | [S1](#source-s1) |
| [F25](../features/f25.md) | language | Async/task groups; cooperative cancellation. | [S3](#source-s3) |
| [F26](../features/f26.md) | language | Actors and isolation; reentrancy remains. | [S3](#source-s3), [S5](#source-s5) |
| [F27](../features/f27.md) | partial | Apple SwiftData can migrate persistent schemas in ordered stages. This platform mechanism is neither live code upgrade nor a general supervision policy. | [S18](#source-s18) |
| [F28](../features/f28.md) | language | Typed macro expansion via SwiftSyntax. | [S12](#source-s12) |
| [F29](../features/f29.md) | partial | Compile-time syntax structure; runtime reflection unreviewed. | [S12](#source-s12) |
| [F30](../features/f30.md) | partial | Foundation service/data libraries; platform coverage differs. | [S16](#source-s16) |
| [F31](../features/f31.md) | tooling | SwiftPM dependency and build workflow. | [S11](#source-s11) |
| [F32](../features/f32.md) | partial | Compiler diagnostic examples; full workflow unreviewed. | [S1](#source-s1) |
| [F33](../features/f33.md) | partial | Native cross-platform foundation/interop; ABI target-specific. | [S13](#source-s13), [S16](#source-s16) |
| [F34](../features/f34.md) | partial | Structured SwiftSyntax edits; agent correctness unestablished. | [S12](#source-s12) |

## Source S1

[Swift basics](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/TheBasics.md)

Inspected: Bindings, tuples, optional values, checked conversions and assertions.

Limits: Rolling source includes editorial/test material.

## Source S2

[Protocols](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Protocols.md)

Inspected: Requirements, properties, methods, extensions and conformance.

Limits: No complete ABI or optimizer audit.

## Source S3

[Concurrency](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Concurrency.md)

Inspected: Async tasks, groups, actor isolation and cooperative cancellation.

Limits: Runtime scheduling costs unmeasured.

## Source S4

[ARC](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/AutomaticReferenceCounting.md)

Inspected: Reference counting, closure cycles and weak/unowned captures.

Limits: Not general cycle collection.

## Source S5

[SE-0306](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0306-actors.md)

Inspected: Actor reentrancy rationale and non-reentrant alternatives.

Limits: Historical proposal, not blanket FIFO guarantee.

## Source S6

[Functions](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Functions.md)

Inspected: Argument labels/defaults/variadics, function values and inout.

Limits: No general foreign ABI contract.

## Source S7

[Control flow](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/ControlFlow.md)

Inspected: Iteration, pattern switch, guard and early exits.

Limits: Selected core mechanisms.

## Source S8

[Generics](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Generics.md)

Inspected: Generic constraints and associated types.

Limits: No specialization benchmark.

## Source S9

[Error handling](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/ErrorHandling.md)

Inspected: Throw/try/catch and deferred cleanup.

Limits: No external-effect rollback.

## Source S10

[Inherited Swift dossier](../../languages/swift.md)

Inspected: Prior actor/ARC comparison and ANVL routing.

Limits: No Swift execution; package-doc access gap resolved via repository source S11.

## Source S11

[Swift Package Manager](https://raw.githubusercontent.com/swiftlang/swift-package-manager/main/README.md)

Inspected: Dependency/build workflow and toolchain integration.

Limits: Repository overview; no resolver security audit.

## Source S12

[Macros](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Macros.md)

Inspected: Freestanding/attached expansion, SwiftSyntax and expansion tests.

Limits: AST transformation contract, not a complete authority/sandbox analysis.

## Source S13

[C++ interoperability](https://www.swift.org/documentation/cxx-interop/)

Inspected: Bidirectional bridging, dependent views and safe-mode annotations.

Limits: Swift6.2 safe-mode notes distinct from legacy bridging; foreign annotations are trusted.

## Source S14

[Access control](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/AccessControl.md)

Inspected: Module/package/file/private access and export boundaries.

Limits: Source visibility is not ambient authority containment.

## Source S15

[Memory safety](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/MemorySafety.md)

Inspected: Exclusive access conflicts and overlapping inout/self examples.

Limits: Unsafe interop and all noncopyable extensions not covered.

## Source S16

[Corelibs Foundation](https://raw.githubusercontent.com/swiftlang/swift-corelibs-foundation/main/README.md)

Inspected: Foundation portability and split Foundation ecosystem.

Limits: Platform library availability differs; not every Apple API portable.

## Source S17

[Swift 6.4 release announcement](https://www.swift.org/blog/swift-6.4-released/)

Inspected: Read 2026-10-12: Swift 6.4 released 2026-09-15; ownership/noncopyable additions (UniqueArray, UniqueBox, Ref/MutableRef, noncopyable Equatable/Comparable/Hashable), async defer, cancellation shields, Embedded Swift existentials and untyped throws.

Limits: Release summary; proposal texts carry the normative detail. No Swift execution.

## Source S18

[Apple WWDC25 SwiftData migration examples](https://developer.apple.com/videos/play/wwdc2025/291/)

Inspected: Reused D145 from the detailed review; not a new release check. Transcript custom willMigrate/didMigrate, VersionedSchema, ordered SchemaMigrationPlan and iOS 26 lightweight stage.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.
