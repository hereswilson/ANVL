# C# research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/csharp.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling C# specification and tour; .NET Native AOT and CLR documentation inspected 2026-10-03. Baseline is not a claim about every historical compiler. 2026-10-12 check: C# 14 with .NET 10 is the current released language (extension members, field-backed properties, null-conditional assignment, implicit span conversions, partial constructors/events, user-defined compound assignment) [S18]; C# 15 is a preview with the .NET 11 preview SDK (union types, closed hierarchies, collection-expression arguments, extension indexers, labeled break/continue, memory-safety changes) [S19]. Preview features are noted, not credited as released support. F03 note extended; no compiler executed.

[Source record](../records/csharp.json)

## Design

C# combines component-oriented objects, generic/functional conveniences and managed robustness. Historical design goals emphasize familiar syntax and portability, not a promise to replace C for every size-sensitive target [S7](#source-s7). [S7](#source-s7)

## Implementation

CLR collection reclaims managed memory [S4](#source-s4); Native AOT changes the deployment contract rather than removing all runtime machinery [S5](#source-s5). The CLI gives ordinary build/test/package entry points [S6](#source-s6). This pass did not run Roslyn or audit collector code. [S4](#source-s4), [S5](#source-s5), [S6](#source-s6)

## Strengths

Typed APIs, familiar control flow and integrated lifecycle tools offer a coherent application-development baseline. Scoped disposal and nullable diagnostics make important obligations visible. [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S6](#source-s6)

## Tradeoffs

Nullability warnings have analysis gaps; GC does not release arbitrary external resources at a chosen time. Dynamic reflection/loading and generic specialization can complicate AOT compatibility or size. [S3](#source-s3), [S4](#source-s4), [S5](#source-s5)

## Worked boundary

An array of non-nullable references can initially contain null without the expected warning [S3](#source-s3). A trim/AOT-incompatible plugin cannot be treated as equivalent to a dynamic managed build [S5](#source-s5). [S3](#source-s3), [S5](#source-s5)

## Alternatives

Compare explicit Option plus checked decoders with nullable flow; compare Result plus a completion record with finally-based disposal; compare library-generated binding with runtime reflection.

## ANVL implications

B2/B4/B6/B7 retain explicit boundary validation and compare disposal diagnostics; B8/B9 reuse unified workflow lessons; B10 measures deployment profiles. Do not import classes, GC or reflection merely for parity.

## Experiment

Unrun: use malformed/null inputs, two resources and simultaneous body/cleanup failures, then a reflection-dependent plugin under two deployment profiles. Freeze literal value/error/release histories; any accepted malformed value, lost primary failure or missing functionality falsifies equivalence before size/startup measurements.

## AI native considerations

Hypothesis: typed symbols, version-bound diagnostics and a consistent CLI reduce repair effort. F34 is partial for these semantic hooks; an AI advantage remains unestablished until independently scored change tasks demonstrate safe outcomes. Annotations and generated code never confer authority. [S11](#source-s11), [S6](#source-s6)

## Open questions

Pinned compiler/framework and workload choices remain necessary for native/GC/cancellation performance; NuGet source mapping can be ignored by older tools. No AI productivity or runtime benchmark is claimed.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Typed variable bindings, arithmetic and method calls form the imperative core. | [S1](#source-s1), [S2](#source-s2) |
| [F02](../features/f02.md) | language | For/while/foreach loops and jump statements have definite-assignment and control-flow rules. | [S1](#source-s1), [S2](#source-s2) |
| [F03](../features/f03.md) | partial | Records synthesize equality; tuples group individually typed fields and patterns inspect values. This is not unrestricted algebraic variants; C# 15 preview union types and closed hierarchies are not yet released. | [S1](#source-s1), [S19](#source-s19) |
| [F04](../features/f04.md) | partial | Arrays and range/collection expressions coexist with generic List, Dictionary, HashSet and Queue libraries; representation costs differ. | [S1](#source-s1), [S15](#source-s15) |
| [F05](../features/f05.md) | partial | Immutable strings support escape/interpolation/formatting syntax; byte decoding, regex and grapheme policy are separate library contracts. | [S17](#source-s17) |
| [F06](../features/f06.md) | partial | Core int/double and related value types coexist with generic arithmetic interfaces; wider decimal/big-number/vector APIs require library-specific semantics. | [S1](#source-s1), [S10](#source-s10) |
| [F07](../features/f07.md) | language | Delegates and lambda-oriented programming are part of the language surface. | [S1](#source-s1) |
| [F08](../features/f08.md) | partial | Iterator blocks provide yield; library/query semantics need consumer-specific checks. | [S2](#source-s2) |
| [F09](../features/f09.md) | language | Named/optional/params arguments; evaluation follows source argument order, not parameter order. | [S8](#source-s8), [S9](#source-s9) |
| [F10](../features/f10.md) | language | Classes have shared reference identity, access-controlled members, constructors and required/init properties; structs offer value semantics. | [S14](#source-s14) |
| [F11](../features/f11.md) | language | Methods allow overloads; properties have accessors and events notify subscribers. These are distinct member contracts. | [S1](#source-s1) |
| [F12](../features/f12.md) | language | Interfaces define implemented member contracts; where constraints bound generic operations, including static abstract operators. | [S1](#source-s1), [S15](#source-s15), [S10](#source-s10) |
| [F13](../features/f13.md) | language | Virtual calls choose the runtime receiver's override; member hiding with new instead follows the declared reference type. | [S16](#source-s16) |
| [F14](../features/f14.md) | language | A class has one base class and may implement several interfaces; virtual overrides and sealed control specialization. | [S14](#source-s14), [S16](#source-s16) |
| [F15](../features/f15.md) | language | Generic types/methods retain runtime type identity; method arguments can be inferred and constraints/variance govern permitted reuse. | [S15](#source-s15) |
| [F16](../features/f16.md) | partial | Nullable flow analysis is not external-value validation. | [S3](#source-s3) |
| [F17](../features/f17.md) | partial | Self-constrained static interface members express generic operators; not full associated/GADT/dependent-type machinery. | [S10](#source-s10) |
| [F18](../features/f18.md) | partial | Namespaces organize declarations; package identities are separate. | [S1](#source-s1), [S6](#source-s6) |
| [F19](../features/f19.md) | partial | Scoped/ref rules constrain selected escapes, not general ownership of every object. | [S2](#source-s2) |
| [F20](../features/f20.md) | language | using/finally establishes scoped disposal on ordinary and exceptional exits; it is distinct from GC. | [S2](#source-s2) |
| [F21](../features/f21.md) | language | Managed object graphs use CLR GC; retained references still consume memory. | [S4](#source-s4) |
| [F22](../features/f22.md) | partial | Unsafe and fixed statements exist; freestanding/ABI safety is not implied. | [S2](#source-s2) |
| [F23](../features/f23.md) | language | throw/try/catch propagates or handles exceptions; finally participates in completion and may change the pending outcome. | [S2](#source-s2) |
| [F24](../features/f24.md) | partial | Nullable pre/postcondition attributes inform static warnings; they do not prove implementations or restrict all effects/authority. | [S11](#source-s11) |
| [F25](../features/f25.md) | partial | Async support is available; cancellation and structured lifetime need library contracts. | [S1](#source-s1) |
| [F26](../features/f26.md) | partial | Lock statements provide synchronization; actor/distributed semantics are separate. | [S2](#source-s2) |
| [F27](../features/f27.md) | partial | Orleans supplies distributed activation/fault-tolerance services as a framework; not automatic language-wide durability or upgrade safety. | [S13](#source-s13) |
| [F28](../features/f28.md) | partial | Constant evaluation is compile-time work; general hygienic macros are not established by the reviewed language surface. | [S2](#source-s2) |
| [F29](../features/f29.md) | partial | Runtime reflection/code generation can support dynamic adapters, but NativeAOT restricts loading/generation and requires retained metadata. | [S5](#source-s5) |
| [F30](../features/f30.md) | partial | Framework namespaces provide application facilities; complete database/crypto behavior not audited. | [S1](#source-s1) |
| [F31](../features/f31.md) | tooling | NuGet restore/package workflow and source mapping; tool version and feed policy are security-relevant. | [S12](#source-s12), [S6](#source-s6) |
| [F32](../features/f32.md) | tooling | Unified CLI exposes restore/build/test/publish/pack/format; supply-chain qualification is separate. | [S6](#source-s6) |
| [F33](../features/f33.md) | partial | Managed and Native AOT profiles have different compatibility and artifact costs. | [S5](#source-s5) |
| [F34](../features/f34.md) | partial | API semantic/null-state annotations expose machine-checkable intent; agent-safe edits and repair success require measurements. | [S11](#source-s11), [S6](#source-s6) |

## Source S1

[C# overview](https://learn.microsoft.com/en-us/dotnet/csharp/tour-of-csharp/overview)

Inspected: Control flow, namespaces, records/tuples, properties/events, managed-platform and async overview.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[C# statements](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/statements)

Inspected: Statement grammar, definite assignment, iterator blocks and scoped disposal.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Nullable reference types](https://learn.microsoft.com/en-us/dotnet/csharp/fundamentals/null-safety/nullable-reference-types)

Inspected: Analysis versus runtime enforcement and known initialization pitfalls.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[CLR garbage collection](https://learn.microsoft.com/en-us/dotnet/standard/garbage-collection/fundamentals)

Inspected: Managed heap, generations, collection and unmanaged resource distinction.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Native AOT](https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/)

Inspected: Dynamic loading/code-generation restrictions, trimming, runtime closure, generic code size and debugging limits.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[.NET CLI](https://learn.microsoft.com/en-us/dotnet/core/tools/)

Inspected: Build, restore, test, publish, pack, format and watch command surface.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[C# design introduction](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/introduction)

Inspected: Historical goals: component engineering, source portability and managed robustness.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S8

[Named and optional arguments](https://learn.microsoft.com/en-us/dotnet/csharp/programming-guide/classes-and-structs/named-and-optional-arguments)

Inspected: Named/default syntax and source-order argument evaluation.

Limits: Selected documentary review, no runtime execution.

## Source S9

[Method parameters](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/keywords/method-parameters)

Inspected: Ref/in parameter distinctions and C#13 params collection types.

Limits: Selected documentary review, no runtime execution.

## Source S10

[Static interface members](https://learn.microsoft.com/en-us/dotnet/csharp/advanced-topics/interface-implementation/static-virtual-interface-members)

Inspected: Static abstract/virtual members, self-constrained generic math and overflow caveat.

Limits: Selected documentary review, no runtime execution.

## Source S11

[Nullable contract annotations](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/attributes/nullable-analysis)

Inspected: Pre/post null-state annotations and explicit lack of extra implementation checks.

Limits: Selected documentary review, no runtime execution.

## Source S12

[NuGet source mapping](https://learn.microsoft.com/en-us/nuget/consume-packages/package-source-mapping)

Inspected: Mapping restore identities to trusted feeds; older tool versions ignore mapping.

Limits: Selected documentary review, no runtime execution.

## Source S13

[Orleans distributed runtime](https://learn.microsoft.com/en-us/dotnet/orleans/overview)

Inspected: Virtual actors, cluster/persistence ecosystem and framework scope.

Limits: Selected documentary review, no runtime execution.

## Source S14

[Class identity and initialization](https://learn.microsoft.com/en-us/dotnet/csharp/fundamentals/types/classes)

Inspected: Reference assignment, access modifiers, constructors/required initializers and single-base/multiple-interface relationships.

Limits: Selected documentary review, no runtime execution.

## Source S15

[Generics and constraints](https://learn.microsoft.com/en-us/dotnet/csharp/fundamentals/types/generics)

Inspected: Runtime generic type identity, inferred method arguments, checked constraints and collection/interface variance.

Limits: Selected documentary review, no runtime execution.

## Source S16

[Virtual dispatch versus member hiding](https://learn.microsoft.com/en-us/dotnet/csharp/fundamentals/object-oriented/polymorphism)

Inspected: Virtual/override dispatch, new member hiding by declared type and sealed overrides.

Limits: Selected documentary review, no runtime execution.

## Source S17

[String semantics](https://learn.microsoft.com/en-us/dotnet/csharp/programming-guide/strings/)

Inspected: Immutable string operations, escaping and interpolation/formatting syntax.

Limits: Selected documentary review, no runtime execution.

## Source S18

[What is new in C# 14](https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-14)

Inspected: C# 14 ships with and is supported on .NET 10: extension blocks/members, field keyword, null-conditional assignment, implicit span conversions, partial constructors/events, user-defined compound assignment, lambda parameter modifiers without types, nameof unbound generics.

Limits: Fetched 2026-10-12; documentary review only, no compiler or runtime execution.

## Source S19

[What is new in C# 15 (preview)](https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-15)

Inspected: Page updated 2026-09-14: C# 15 is the latest preview, requiring the .NET 11 preview SDK or Visual Studio 2026 Insiders; union types (runtime types from .NET 11 Preview 5, some specification features not yet implemented), closed hierarchies, collection-expression arguments, extension indexers, labeled break/continue, memory-safety changes.

Limits: Fetched 2026-10-12; documentary review only, no compiler or runtime execution. Preview features can change before release.
