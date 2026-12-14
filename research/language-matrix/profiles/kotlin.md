# Kotlin research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/kotlin.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling Kotlin guides; Native GC and kotlinx.coroutines are separate implementation/library contracts. JVM/JS/Native parity was not assumed. 2026-10-12 check: current stable release is Kotlin 2.4.21 (2026-10-08; 2.4.0 language release 2026-06-03) [S17]. Feature-status page: context parameters stable since 2.4.0 (explicit context arguments and callable references remain Experimental), when guards/non-local break-continue/multi-dollar interpolation stable since 2.2, data-flow exhaustiveness stable since 2.3, explicit backing fields stable since 2.4, name-based destructuring and collection literals Experimental, rich errors only in KEEP discussion [S18,S19]. kotlin.contracts remain experimental. No cell changed; no compiler executed.

[Source record](../records/kotlin.json)

## Design

Kotlin combines familiar objects with concise nullable/function APIs. Smart casts rely on stable observations; generic variance aids API composition while runtime erasure constrains reflective tests. [S2](#source-s2), [S3](#source-s3), [S4](#source-s4)

## Implementation

Suspension syntax and kotlinx.coroutines scopes are distinct layers. Native GC is an evolving managed implementation, not ownership semantics or proof of equivalent behavior on JVM and JS. [S5](#source-s5), [S7](#source-s7)

## Strengths

Concise optional handling, interoperable nominal APIs and explicit parent/child coroutine conventions. [S2](#source-s2), [S4](#source-s4), [S5](#source-s5)

## Tradeoffs

Interop can introduce null into apparently non-null containers. Cooperative cancellation requires participation; an acquired resource may need protection before delivery to the caller. Backend GC/runtime costs differ. [S2](#source-s2), [S6](#source-s6), [S7](#source-s7)

## Worked boundary

A Java mutation can insert null into MutableList<String>; a coroutine that never suspends/checks cancellation can ignore a cancel request. A generic runtime cast cannot generally recover erased parameters. A C callback using a disposed StableRef violates the native lifetime contract; KSP cannot implement a whole-function rewrite. [S2](#source-s2), [S3](#source-s3), [S6](#source-s6), [S9](#source-s9), [S12](#source-s12) Default expressions run when omitted; readonly parameter binding still permits receiver mutation, and generic NaN equality can differ from direct Float/Double equality. [S14](#source-s14), [S16](#source-s16)

## Alternatives

Compare explicit Option/Result plus checked adapters with nullable sugar; explicit acquire/transfer records with coroutine-return convenience; free functions with extension-style discovery.

## ANVL implications

B2/B7 retain foreign input checks; B3/B4 compare API density; B5/B6 keep ownership between acquisition and delivery explicit; B10 measures real deployment closure before any parity claim.

## Experiment

Unrun: foreign null injection, cancel after acquire before delivery, repeated cancel and blocking cleanup. Independent final values and exactly specified release histories reject leak/lost-result cases before annotation, repair or latency metrics.

## AI native considerations

Hypothesis: clear nullable diagnostics help agents, but unsafe assertions and target-specific hidden contracts can erase that benefit. Evaluate repair tasks with the precise library/compiler configuration. [S2](#source-s2), [S8](#source-s8), [S13](#source-s13)

## Open questions

Version compatibility across rolling 2.4 contracts/reflection and KSP 2.3.10 must be pinned before experiments; no multiplatform parity claim. F27 durable recovery remains framework-specific, not inferred from coroutines.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | val/var bindings, typed functions and expression-valued conditions form the ordinary core. | [S1](#source-s1) |
| [F02](../features/f02.md) | language | For/while loops and range/collection iteration complement explicit return control. | [S1](#source-s1) |
| [F03](../features/f03.md) | partial | Class/destructuring/when surface; full ADT exhaustiveness needs sealed-type contract. | [S1](#source-s1), [S4](#source-s4) |
| [F04](../features/f04.md) | partial | Collection APIs and array forms support common storage; read-only views must not be confused with exclusive ownership. | [S1](#source-s1), [S3](#source-s3) |
| [F05](../features/f05.md) | partial | String literals/templates provide text construction; binary packing and precise Unicode operations are library/target contracts. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | Fixed-width integers can wrap or truncate; floating comparison differs between statically floating operands and generic views. | [S16](#source-s16) |
| [F07](../features/f07.md) | language | Functions accept and return other callables; receiver-style member/extension calls coexist with top-level functions. | [S14](#source-s14) |
| [F08](../features/f08.md) | partial | Collection traversal is documented; generator/lazy retention and cancellation require a selected sequence/coroutine API. | [S1](#source-s1), [S5](#source-s5) |
| [F09](../features/f09.md) | language | Named/default/vararg calls and trailing lambdas aid API use. Defaults evaluate when needed; Java JVM calls cannot use named syntax. | [S14](#source-s14) |
| [F10](../features/f10.md) | language | Primary/secondary constructors and properties organize nominal objects and initialization. | [S4](#source-s4), [S15](#source-s15) |
| [F11](../features/f11.md) | partial | Properties and member/extension functions offer receiver-style APIs; extension syntax alone does not imply virtual dispatch. | [S4](#source-s4), [S14](#source-s14) |
| [F12](../features/f12.md) | language | Interfaces/class constraints and generic variance describe permissible provider relationships. | [S3](#source-s3), [S4](#source-s4) |
| [F13](../features/f13.md) | language | Inherited object APIs enable runtime dispatch; erased type parameters limit checked generic casts. | [S3](#source-s3), [S15](#source-s15) |
| [F14](../features/f14.md) | language | Classes are final by default; open admits subclassing and base construction must be explicit. | [S15](#source-s15) |
| [F15](../features/f15.md) | language | Declaration/use-site variance and projections support generic reuse; runtime checks generally cannot recover erased type arguments. | [S3](#source-s3) |
| [F16](../features/f16.md) | language | Nullable types and flow-sensitive smart casts with foreign-boundary exceptions. | [S2](#source-s2) |
| [F17](../features/f17.md) | partial | Variance/projections/reification boundaries; not general dependent computation. | [S3](#source-s3) |
| [F18](../features/f18.md) | partial | Packages/imports and visibility; Gradle dependency identity separate. | [S1](#source-s1), [S4](#source-s4), [S8](#source-s8) |
| [F19](../features/f19.md) | partial | Native managed references are not universal static borrow checking. | [S7](#source-s7) |
| [F20](../features/f20.md) | partial | Coroutine cleanup is possible but acquire/return cancellation needs explicit ownership. | [S6](#source-s6) |
| [F21](../features/f21.md) | language | Native GC documented; JVM/JS use different runtime machinery. | [S7](#source-s7) |
| [F22](../features/f22.md) | partial | Native C interop offers scoped allocation, pinning and StableRef callbacks; disposing a StableRef invalidates future use, and raw pointers retain foreign hazards. | [S9](#source-s9) |
| [F23](../features/f23.md) | partial | Exceptions/nullability and cancellation failure paths; broader typed errors library-dependent. | [S2](#source-s2), [S6](#source-s6) |
| [F24](../features/f24.md) | partial | Experimental contracts describe calls-in-place and conditional facts; this is not a universal I/O-effect or authority system. | [S10](#source-s10) |
| [F25](../features/f25.md) | library | Structured coroutine scopes and cooperative cancellation through kotlinx.coroutines. | [S5](#source-s5), [S6](#source-s6) |
| [F26](../features/f26.md) | partial | Concurrent execution available; shared-state/isolation contracts not guaranteed by suspend. | [S5](#source-s5) |
| [F27](../features/f27.md) | partial | On the JVM, Apache Pekko’s Java DSL supplies configurable child restart limits. This is an external actor library, not a Kotlin-wide recovery contract. | [S20](#source-s20) |
| [F28](../features/f28.md) | tooling | KSP inspects declarations/types and generates new source; it cannot inspect function bodies or rewrite existing source. | [S12](#source-s12) |
| [F29](../features/f29.md) | partial | Class/callable reflection is available; JVM needs kotlin-reflect for full facilities and JS coverage is limited. | [S11](#source-s11) |
| [F30](../features/f30.md) | partial | Host libraries available through target/build integration; no complete multi-target parity claim. | [S8](#source-s8) |
| [F31](../features/f31.md) | tooling | Gradle manages target dependencies and can verify artifacts/metadata; automatic trust bootstrapping can record an already-compromised artifact. | [S8](#source-s8), [S13](#source-s13) |
| [F32](../features/f32.md) | tooling | Gradle integration provides build/dependency workflows; editor/profile details need pins. | [S8](#source-s8) |
| [F33](../features/f33.md) | partial | Native managed runtime documented; all-target binary equivalence unqualified. | [S7](#source-s7), [S8](#source-s8) |
| [F34](../features/f34.md) | partial | Null/variance diagnostics provide agent feedback, not verified edit/authority guarantees. | [S2](#source-s2), [S3](#source-s3) |

## Source S1

[Basic syntax](https://kotlinlang.org/docs/basic-syntax.html)

Inspected: Bindings, expressions, loops, classes, functions and collections.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[Null safety](https://kotlinlang.org/docs/null-safety.html)

Inspected: Nullable types, smart casts and Java/platform/initialization exceptions.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Generics](https://kotlinlang.org/docs/generics.html)

Inspected: Variance, projections and erased runtime parameters.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Classes](https://kotlinlang.org/docs/classes.html)

Inspected: Construction, properties, visibility and object organization.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Coroutine basics](https://kotlinlang.org/docs/coroutines-basics.html)

Inspected: Language suspension versus kotlinx.coroutines scopes/jobs.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[Cancellation](https://kotlinlang.org/docs/coroutines-cancellation.html)

Inspected: Cooperative cancellation, cleanup and timeout/resource boundaries.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[Native memory](https://kotlinlang.org/docs/native-memory-manager.html)

Inspected: Current concurrent mark/sweep profile, tuning and observability.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S8

[Gradle](https://kotlinlang.org/docs/gradle.html)

Inspected: Official build-tool integration and target-specific routing.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S9

[C interop](https://kotlinlang.org/docs/native-c-interop.html)

Inspected: memScoped native allocations, StableRef callback lifetime and usePinned normal/exception unpinning.

Limits: Selected documentary review, no runtime execution.

## Source S10

[Contracts API](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.contracts/)

Inspected: 2.4 API: experimental calls-in-place, return conditions and extended HoldsIn contracts.

Limits: Selected documentary review, no runtime execution.

## Source S11

[Reflection](https://kotlinlang.org/docs/reflection.html)

Inspected: KClass/callable references, separate JVM reflection artifact and limited JS reflection.

Limits: Selected documentary review, no runtime execution.

## Source S12

[Symbol processing](https://kotlinlang.org/docs/ksp-overview.html)

Inspected: Declaration model, generated files and explicit no-expression/no-source-modification limits.

Limits: KSP2.3.10 compatibility table differs from rolling2.4 API docs; pin together before execution.

## Source S13

[Gradle dependency verification](https://docs.gradle.org/current/userguide/dependency_verification.html)

Inspected: Checksums/signatures, metadata coverage, strict modes and trust-on-first-bootstrap caveat.

Limits: Selected documentary review, no runtime execution.

## Source S14

[Function calls](https://kotlinlang.org/docs/functions.html)

Inspected: Higher-order parameters, shared references, call-time defaults, named arguments, vararg and Java named-call restriction.

Limits: Selected documentary review, no runtime execution.

## Source S15

[Inheritance rules](https://kotlinlang.org/docs/inheritance.html)

Inspected: Final-by-default classes, open inheritance and primary/secondary base-constructor requirements.

Limits: Selected documentary review, no runtime execution.

## Source S16

[Numeric representations](https://kotlinlang.org/docs/numbers.html)

Inspected: Overflow/narrowing, IEEE floating behavior versus generic equality and JVM boxing.

Limits: Selected documentary review, no runtime execution.

## Source S17

[Kotlin releases](https://kotlinlang.org/docs/releases.html)

Inspected: Release table: 2.4.21 (2026-10-08), 2.4.20, 2.4.10, 2.4.0 (2026-06-03), 2.3.x and 2.2.x dates and release types.

Limits: Fetched 2026-10-12; documentary review only, no compiler or runtime execution.

## Source S18

[Kotlin language features and proposals](https://kotlinlang.org/docs/kotlin-language-features-and-proposals.html)

Inspected: Status table: context parameters Stable since 2.4.0; context receivers Revoked; rich errors KEEP discussion; guards, non-local break/continue, multi-dollar interpolation Stable since 2.2.0; explicit backing fields Stable 2.4.0; nested type aliases and data-flow exhaustiveness Stable 2.3.0; name-based destructuring (2.3.20), collection literals (2.4.0) and unused-return checker (2.3.0) in preview.

Limits: Fetched 2026-10-12; documentary review only, no compiler or runtime execution. Status labels are rolling.

## Source S19

[What is new in Kotlin 2.4.0](https://kotlinlang.org/docs/whatsnew24.html)

Inspected: Language feature stability table (context parameters stable except context arguments and callable references; explicit context arguments, collection literals, improved constants and returnsResultOf contract Experimental); stdlib Uuid stable; Wasm incremental compilation stable.

Limits: Fetched 2026-10-12; documentary review only, no compiler or runtime execution.

## Source S20

[Apache Pekko 1.7.0 typed supervision](https://pekko.apache.org/docs/pekko/current/typed/fault-tolerance.html)

Inspected: Reused D148 from the detailed review; not a new release check. Page identifies 1.7.0: Java DSL restart/resume/stop, withLimit, child shutdown, PreRestart/PostStop and watch/ChildFailed escalation.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.
