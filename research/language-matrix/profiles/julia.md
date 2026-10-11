# Julia research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/julia.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-03 UTC. Scope: Rolling v1 documentation (some generated with Julia 1.13), separate from inherited 1.11.1 measurements advice.

[Source record](../records/julia.json)

## Design

Extensible multiple dispatch and parametric types target interactive scientific composition without restricting algorithms to one receiver hierarchy [S1](#source-s1), [S2](#source-s2).

## Implementation

Specialization links type information to native-code quality; evolving methods have world-age visibility. Generated functions and eval introduce distinct staging costs [S1](#source-s1), [S3](#source-s3), [S5](#source-s5).

## Strengths

Numeric extensibility, concise broadcast and explicit project environments form a useful whole workflow; foreign libraries remain accessible [S3](#source-s3), [S6](#source-s6), [S9](#source-s9).

## Tradeoffs

Cold compilation, specialization growth and allocations matter alongside warmed kernels. Thread migration makes per-thread mutable buffers unsafe if tasks yield; data-race freedom remains the author’s obligation [S3](#source-s3), [S4](#source-s4).

## Worked boundary

Worked case: f(x::Float64,y) and f(x,y::Float64) leave f(1.0,2.0) ambiguous until an intersection method is supplied. A fused broadcast can also recompute an axis-constant expression; fewer temporaries need not mean less work [S1](#source-s1), [S3](#source-s3).

## Alternatives

Compare free functions, constrained interfaces and bounded multi-axis dispatch, plus cached versus fused array subexpressions. Reuse the shared B4/array campaigns [S12](#source-s12).

## ANVL implications

F04/F06/F12/F13/F15/F28/F32 route B2/B4/B8/B9/B10; no open runtime dispatch or unrestricted eval is approved by this review [S12](#source-s12).

## Experiment

Proposed: add each provider extension separately and jointly; demand stable behavior or ambiguity. Measure cold/warm time, invalidation, code size, allocations and numeric correctness; no Julia run claimed [S12](#source-s12).

## AI native considerations

Official contribution guidance makes the contributor responsible for understanding generated code [S11](#source-s11). B8 should expose dispatch candidates and environment identity, not assume an agent understands implicit specialization [S1](#source-s1), [S6](#source-s6).

## Open questions

Production deployment/latency, complete standard-library behavior and agent success rates need consumer-specific validation. Documentary mechanisms are covered; no universal adoption, performance or correctness conclusion follows [S3](#source-s3), [S11](#source-s11).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, expressions and functions. | [S7](#source-s7) |
| [F02](../features/f02.md) | language | Loops, break/continue and return. | [S8](#source-s8) |
| [F03](../features/f03.md) | partial | Structs/tuples; exhaustive ADT matching unestablished. | [S2](#source-s2) |
| [F04](../features/f04.md) | partial | Arrays and broadcast; maps/sets not separately reviewed. | [S3](#source-s3), [S7](#source-s7) |
| [F05](../features/f05.md) | partial | Strings shown in APIs; complete Unicode/regex unreviewed. | [S7](#source-s7) |
| [F06](../features/f06.md) | partial | Extensible numeric types; decimal contracts unreviewed. | [S2](#source-s2), [S3](#source-s3) |
| [F07](../features/f07.md) | language | Functions, closures and higher-order calls. | [S7](#source-s7) |
| [F08](../features/f08.md) | partial | Generators/comprehensions; streaming costs workload-dependent. | [S7](#source-s7) |
| [F09](../features/f09.md) | language | Keyword/default/variadic arguments. | [S7](#source-s7) |
| [F10](../features/f10.md) | partial | Composite constructors; encapsulation conventions differ. | [S2](#source-s2) |
| [F11](../features/f11.md) | partial | Generic methods; receiver/property details unreviewed. | [S1](#source-s1) |
| [F12](../features/f12.md) | partial | Abstract/parametric protocols via dispatch, not declared interfaces. | [S1](#source-s1), [S2](#source-s2) |
| [F13](../features/f13.md) | language | Runtime multiple dispatch. | [S1](#source-s1) |
| [F14](../features/f14.md) | partial | Abstract subtyping; no concrete-type inheritance. | [S2](#source-s2) |
| [F15](../features/f15.md) | language | Parametric types, inference and specialization. | [S2](#source-s2), [S3](#source-s3) |
| [F16](../features/f16.md) | language | Unions and type tests. | [S2](#source-s2) |
| [F17](../features/f17.md) | partial | Type/value parameters; arbitrary dependent proofs unestablished. | [S2](#source-s2) |
| [F18](../features/f18.md) | language | Modules, import and export. | [S10](#source-s10) |
| [F19](../features/f19.md) | partial | Pass-by-sharing; no ownership proof inferred. | [S7](#source-s7) |
| [F20](../features/f20.md) | partial | try/finally; GC finalizers differ. | [S8](#source-s8), [S9](#source-s9) |
| [F21](../features/f21.md) | language | GC-managed shared values. | [S9](#source-s9) |
| [F22](../features/f22.md) | partial | C/Fortran FFI and pointers; safety manual. | [S9](#source-s9) |
| [F23](../features/f23.md) | language | Exceptions and catch/finally. | [S8](#source-s8) |
| [F24](../features/f24.md) | partial | Assertions; effect/authority containment unestablished. | [S8](#source-s8) |
| [F25](../features/f25.md) | partial | Tasks; cancellation scope needs separate contract. | [S4](#source-s4) |
| [F26](../features/f26.md) | partial | Threads/locks; data races programmer responsibility. | [S4](#source-s4) |
| [F27](../features/f27.md) | unknown | Durable supervision/hot upgrade contract not established. | unverified |
| [F28](../features/f28.md) | language | Macros and generated functions. | [S5](#source-s5) |
| [F29](../features/f29.md) | language | Expression objects and runtime evaluation. | [S5](#source-s5) |
| [F30](../features/f30.md) | partial | Host calls possible; full service suite unreviewed. | [S9](#source-s9) |
| [F31](../features/f31.md) | tooling | Project/Manifest environment workflow. | [S6](#source-s6) |
| [F32](../features/f32.md) | partial | Interactive/code-inspection workflow; full IDE unreviewed. | [S3](#source-s3), [S5](#source-s5) |
| [F33](../features/f33.md) | partial | Native execution/FFI; deployment latency varies. | [S3](#source-s3), [S9](#source-s9) |
| [F34](../features/f34.md) | partial | Project agent guidance; safe-edit guarantees unestablished. | [S11](#source-s11) |

## Source S1

[Methods](https://docs.julialang.org/en/v1/manual/methods/)

Inspected: Multiple dispatch, ambiguity and world-age visibility.

Limits: No method-invalidation benchmark.

## Source S2

[Types](https://docs.julialang.org/en/v1/manual/types/)

Inspected: Parametric, composite/abstract, union and value types.

Limits: Concrete types cannot subclass concrete types.

## Source S3

[Performance tips](https://docs.julialang.org/en/v1/manual/performance-tips/)

Inspected: Type stability, allocation, fusion/unfusion and compilation cost.

Limits: Advice not a workload-independent speed result.

## Source S4

[Multithreading](https://docs.julialang.org/en/v1/manual/multi-threading/)

Inspected: Tasks, shared-state races, locks and task migration.

Limits: Programmer must ensure data-race freedom.

## Source S5

[Metaprogramming](https://docs.julialang.org/en/v1/manual/metaprogramming/)

Inspected: Expressions, eval, macro hygiene and generated functions.

Limits: Staging is not a security boundary.

## Source S6

[Package environments](https://pkgdocs.julialang.org/v1/environments/)

Inspected: Project/Manifest, activation and instantiation.

Limits: Identity pinning does not establish trust.

## Source S7

[Functions](https://docs.julialang.org/en/v1/manual/functions/)

Inspected: Closures, argument passing, keywords/defaults/varargs and broadcast.

Limits: Pass-by-sharing and alias obligations remain.

## Source S8

[Control flow](https://docs.julialang.org/en/v1/manual/control-flow/)

Inspected: Loops, exceptions and finally cleanup.

Limits: Task cancellation semantics not separately assessed.

## Source S9

[Calling C/Fortran](https://docs.julialang.org/en/v1/manual/calling-c-and-fortran-code/)

Inspected: ccall conversion, pointers and GC preservation.

Limits: Foreign safety obligations remain explicit.

## Source S10

[Modules](https://docs.julialang.org/en/v1/manual/modules/)

Inspected: Namespaces, import/export, initialization and loading.

Limits: Not a whole ecosystem compatibility audit.

## Source S11

[AI-agent contribution guidance](https://docs.julialang.org/en/v1/devdocs/contributing/aiagents/)

Inspected: Project-specific agent setup and contributor responsibility.

Limits: Environment examples not current universal Codex claims or productivity evidence.

## Source S12

[Inherited Julia screening](../../languages/julia.md)

Inspected: 2026-09-29 dispatch/fusion rationale and shared comparison routes.

Limits: Rust witnesses were not Julia execution.
