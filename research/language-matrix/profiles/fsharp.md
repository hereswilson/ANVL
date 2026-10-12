# F# research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/fsharp.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling Microsoft F# language guides on .NET; docs include historical publication dates, not a pinned compiler trial. 2026-10-12 check: current language is F# 10 on .NET 10; F16 (F# 9 nullness) and F28 (generated structural equality) notes updated; no execution.

[Source record](../records/fsharp.json)

## Design

ML-style data and inference coexist with CLR object APIs. Computation expressions give a common syntax to library-defined sequencing rather than adding a separate keyword for each effect. [S1](#source-s1), [S2](#source-s2)

## Implementation

Builder methods determine translated behavior. Type providers expose external schema as compiler-visible types. Units are erased after static checking, so runtime reflection cannot validate them. [S2](#source-s2), [S3](#source-s3), [S6](#source-s6)

## Strengths

A small amount of checked domain information can rule out whole classes of unit/API mismatches without adding representation fields. [S3](#source-s3), [S6](#source-s6)

## Tradeoffs

Builder convenience does not guarantee identical cleanup/cancellation semantics across builders. Type providers improve discoverability while adding schema and design-time dependency concerns. List/array/sequence choice changes indexing, mutability and consumption cost; common syntax must not hide those representation differences. [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S13](#source-s13)

## Worked boundary

An erased unit annotation cannot verify an incoming untyped payload. F# async finally handlers are synchronous; a generic assumption that all async cleanup can await is invalid. inref is read-only through that reference, not exclusive access. NuGet source mapping does not prevent metadata queries from disclosing package names to configured sources. [S4](#source-s4), [S6](#source-s6), [S7](#source-s7), [S10](#source-s10)

## Alternatives

Compare generated ordinary code plus pinned schema with executable type providers; compare nominal wrappers with erased units where serialization identity matters.

## ANVL implications

B2/B4/B6/B8: evaluate unit-safe numeric wrappers, builder-like sequencing and generated schemas under F06/F17/F24/F28; keep authority and runtime validation explicit.

## Experiment

Unrun proposal: freeze dimensions, bad-unit arithmetic, changed provider schema, and disposal traces. Accepting a mismatched quantity or stale schema without rejection, or leaking across cancellation, falsifies the proposed transfer.

## AI native considerations

Hypothesis: inferred domain types and generated completions reduce schema hallucination. Measure generated-code review burden and repair accuracy with stale external schema as an adversarial case. [S3](#source-s3), [S6](#source-s6)

## Open questions

The scoped CLR language/core/tool workflow is documented, not a whole ecosystem audit. F#-specific NativeAOT closure, JavaScript targets and chosen durable supervision remain unqualified. Provider/compiler/inspector binaries were not executed; schema authority and library cancellation contracts need per-experiment pins.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Inferred let bindings, explicit mutable bindings, arithmetic and expression-valued conditionals form the basic core. | [S1](#source-s1), [S13](#source-s13) |
| [F02](../features/f02.md) | language | For/while iteration and functional recursion coexist; sequence expressions provide composable iteration. | [S1](#source-s1), [S13](#source-s13) |
| [F03](../features/f03.md) | language | Records and discriminated unions combine named data, pattern matching and structural equality; exhaustive case checking is a compiler facility. | [S1](#source-s1), [S13](#source-s13) |
| [F04](../features/f04.md) | partial | Lists are immutable linked homogeneous sequences; arrays are mutable fixed-size storage. Efficient indexing and concatenation depend on representation. | [S13](#source-s13) |
| [F05](../features/f05.md) | partial | CLR string/indexing APIs and statically checked formatting are available; grapheme, binary and regex policy remain chosen-library concerns. | [S13](#source-s13) |
| [F06](../features/f06.md) | partial | CLR numeric kinds require explicit conversion where types differ; erased units add dimensional checks without supplying every numeric/vector representation. | [S13](#source-s13), [S6](#source-s6) |
| [F07](../features/f07.md) | language | Functions are first-class and inferred; lambdas, composition and pipelines support higher-order API reuse. | [S1](#source-s1), [S13](#source-s13) |
| [F08](../features/f08.md) | language | Sequence expressions defer evaluation and can describe infinite streams; computation-expression builders supply other sequencing semantics. | [S13](#source-s13), [S2](#source-s2) |
| [F09](../features/f09.md) | partial | Curried/tuple functions and named method calls coexist; optional/default and ParamArray facilities are method-specific, not arbitrary module functions. | [S11](#source-s11) |
| [F10](../features/f10.md) | language | Classes encapsulate let-bound state; additional constructors call the primary constructor, which runs let/do initialization. | [S12](#source-s12) |
| [F11](../features/f11.md) | language | Classes expose instance/static members, properties and events; internal let-bound state is distinct from public properties. | [S12](#source-s12) |
| [F12](../features/f12.md) | language | Class member lists include interface declarations and abstract bindings; generic constraints are explicit rather than dynamic duck contracts. | [S12](#source-s12) |
| [F13](../features/f13.md) | language | CLR objects support interface/abstract-member dispatch; representations coexist with closed functional discriminated unions. | [S12](#source-s12), [S1](#source-s1) |
| [F14](../features/f14.md) | language | inherit selects a base class and constructor arguments; access to self before base construction finishes fails at runtime. | [S12](#source-s12) |
| [F15](../features/f15.md) | language | Generic inference and generic measure variables. | [S1](#source-s1), [S6](#source-s6) |
| [F16](../features/f16.md) | partial | Discriminated unions/options support explicit alternatives; F# 9 adds T \| null reference types with nullability warnings for .NET interop rather than a separate runtime representation. | [S1](#source-s1), [S17](#source-s17) |
| [F17](../features/f17.md) | partial | Units and generated provider types provide restricted type-level relations, not general dependent typing. | [S3](#source-s3), [S6](#source-s6) |
| [F18](../features/f18.md) | language | Modules/namespaces and access control organize code. | [S1](#source-s1) |
| [F19](../features/f19.md) | partial | Byref-like values have scope/noncapture checks, but inref does not prevent another alias or thread from writing the referenced object. | [S7](#source-s7) |
| [F20](../features/f20.md) | language | use/using deterministically dispose scoped resources. | [S5](#source-s5) |
| [F21](../features/f21.md) | partial | Scoped IDisposable coexists with .NET garbage collection; collector policies are runtime-specific. | [S5](#source-s5) |
| [F22](../features/f22.md) | partial | DllImport/extern crosses CLR/native boundaries with explicit marshalling/calling conventions; unmanaged pointers are outside managed-lifetime assurances. | [S8](#source-s8) |
| [F23](../features/f23.md) | language | Options/results and exception handling supply expected and exceptional paths. | [S1](#source-s1), [S4](#source-s4) |
| [F24](../features/f24.md) | partial | Builders encode computations and assertions exist; not a universal effect/authority proof. | [S1](#source-s1), [S2](#source-s2) |
| [F25](../features/f25.md) | partial | Async/task composition supports asynchronous work; reviewed guide does not fully establish structured cancellation. | [S4](#source-s4) |
| [F26](../features/f26.md) | library | MailboxProcessor queues typed messages with asynchronous reply and timeout APIs; Error reports failure and does not itself provide durable supervision. | [S9](#source-s9) |
| [F27](../features/f27.md) | unknown | Mailbox messaging is reviewed, but a selected durable supervision/distributed recovery framework is not qualified. | unverified |
| [F28](../features/f28.md) | partial | Type providers generate API types, and the compiler generates structural Equals/GetHashCode for records, unions and structs; provider staging trust/cache policy still needs review. | [S3](#source-s3), [S18](#source-s18) |
| [F29](../features/f29.md) | partial | Attributes/type providers support metadata-driven adaptation; runtime reflection of erased units cannot recover units. | [S3](#source-s3), [S6](#source-s6) |
| [F30](../features/f30.md) | partial | Interop with .NET I/O/network APIs is demonstrated; database/crypto APIs not individually reviewed. | [S4](#source-s4) |
| [F31](../features/f31.md) | tooling | NuGet restore can constrain all transitive package sources; older clients ignore mappings and existing global-cache packages bypass source lookup. | [S10](#source-s10) |
| [F32](../features/f32.md) | tooling | Compiler inference diagnostics, Fantomas formatting and dotnet test/xUnit workflows provide consistent authoring and regression tools. | [S14](#source-s14), [S15](#source-s15), [S1](#source-s1) |
| [F33](../features/f33.md) | partial | CLR deployment is established; NativeAOT trades dynamic loading/code generation for ahead-of-time closure and requires library compatibility. F#-specific closure/JS targets remain unqualified. | [S4](#source-s4), [S16](#source-s16) |
| [F34](../features/f34.md) | partial | Schema-generated types and unit checks aid safe edits; schema freshness/trust still require independent validation. | [S3](#source-s3), [S6](#source-s6) |

## Source S1

[Language guide](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/)

Inspected: Control, matching, type inference, OO/modules and collection/language catalogue.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[Computation expressions](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/computation-expressions)

Inspected: Builder translation including Bind, Using and TryFinally.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Type providers](https://learn.microsoft.com/en-us/dotnet/fsharp/tutorials/type-providers/)

Inspected: Compile-time type generation for external information sources.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Async expressions](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/async-expressions)

Inspected: Cold Async values, starting, let!, task interop and synchronous finally limitation.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Resource use](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/resource-management-the-use-keyword)

Inspected: Scoped IDisposable cleanup distinguished from GC.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[Units of measure](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/units-of-measure)

Inspected: Compile-time dimension checking, normalization, erasure and explicit boundary conversions.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[Byref restrictions](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/byrefs)

Inspected: Managed pointer lifetime/noncapture, inref aliases and F#9 limited generic interop.

Limits: Selected documentary review, no runtime execution.

## Source S8

[External functions](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/functions/external-functions)

Inspected: DllImport/extern, native calling conventions, automatic/manual marshalling.

Limits: Selected documentary review, no runtime execution.

## Source S9

[MailboxProcessor API](https://fsharp.github.io/fsharp-core-docs/reference/fsharp-control-fsharpmailboxprocessor-1.html)

Inspected: Post/reply queue API, optional timeout, Error event and disposal.

Limits: Official API documentation; no local pinned binary inspection under no-install scope.

## Source S10

[NuGet source mapping](https://learn.microsoft.com/en-us/nuget/consume-packages/package-source-mapping)

Inspected: Source selection, transitive pattern coverage, old-client/cache/metadata limitations.

Limits: Selected documentary review, no runtime execution.

## Source S11

[Parameters and arguments](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/parameters-and-arguments)

Inspected: Curried/tuple calls, method-only optional/parameter arrays and warning/ignore mismatched defaults.

Limits: Selected documentary review, no runtime execution.

## Source S12

[Classes](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/classes)

Inspected: Primary/additional constructors, let/do initialization, members, inherit and early-self initialization.

Limits: Selected documentary review, no runtime execution.

## Source S13

[F# language tour](https://learn.microsoft.com/en-us/dotnet/fsharp/tour)

Inspected: Selected numeric conversions, strings/typed formatting, immutable lists, mutable arrays, lazy sequences and record/union equality sections.

Limits: Selected documentary review, no runtime execution.

## Source S14

[F# formatting conventions](https://learn.microsoft.com/en-us/dotnet/fsharp/style-guide/formatting)

Inspected: Whitespace sensitivity and Fantomas guidance/default conventions.

Limits: Selected documentary review, no runtime execution.

## Source S15

[F# dotnet test workflow](https://learn.microsoft.com/en-us/dotnet/core/testing/unit-testing-fsharp-with-dotnet-test)

Inspected: Library/test project and xUnit Fact/dotnet test integration.

Limits: Runner tutorial inspected; its initial demonstration assertions are not adopted as ANVL test-quality examples.

## Source S16

[.NET Native AOT deployment](https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/)

Inspected: Runtime inclusion, dynamic-load/code-generation restrictions, trimming and generic-code-size constraints.

Limits: Host-platform guidance, not proof that every F# library/type provider is NativeAOT-compatible.

## Source S17

[What's new in F# 9](https://learn.microsoft.com/en-us/dotnet/fsharp/whats-new/fsharp-9)

Inspected: Nullable reference types (string | null) with nullability warnings and other F# 9 language changes.

Limits: Fetched 2026-10-12; selected documentary sections; no compiler/runtime execution.

## Source S18

[FSharp.Core StructuralEqualityAttribute](https://fsharp.github.io/fsharp-core-docs/reference/fsharp-core-structuralequalityattribute.html)

Inspected: Automatic Equals/GetHashCode override generation for record, union and struct types.

Limits: Fetched 2026-10-12; selected documentary sections; no compiler/runtime execution.

## Source S19

[What's new in F# 10](https://learn.microsoft.com/en-us/dotnet/fsharp/whats-new/fsharp-10)

Inspected: F# 10 ships with .NET 10; scoped warnings, computation-expression tail calls, and! in task expressions.

Limits: Fetched 2026-10-12; selected documentary sections; no compiler/runtime execution.
