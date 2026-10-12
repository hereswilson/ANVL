# Scala research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/scala.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Scala 3 rolling reference displayed 3.9.0; Native page displayed snapshot 0.5.12-20260520-67dadf2. Experimental features stay explicitly separate. 2026-10-12 check: Scala 3.10.0 released 2026-10-12 and 3.9.0 is the current LTS line (S18); reference pages now display 3.10.0; capture and separation checking remain experimental; F19/F23 notes updated; no execution.

[Source record](../records/scala.json)

## Design

Scala integrates object/functional abstraction with expressive type relations and contextual parameter selection. Opaque types distinguish domain identities without exposing representation everywhere. [S1](#source-s1), [S2](#source-s2), [S3](#source-s3)

## Implementation

Inline expansion occurs in compiler typing; quotations/splices generate code and TASTy supports inspection. Contextual values may initialize once or produce fresh conditional instances; backend semantics cannot be inferred from source alone. [S3](#source-s3), [S4](#source-s4), [S6](#source-s6)

## Strengths

Powerful reusable typed APIs, domain abstraction and compiler-visible derivation without a custom generator for every operation. [S2](#source-s2), [S3](#source-s3), [S4](#source-s4)

## Tradeoffs

Resolution and type-level complexity increase explanation/build costs; macro execution and experimental capability systems need authority/version boundaries. Native interoperability changes some semantics. [S1](#source-s1), [S4](#source-s4), [S6](#source-s6)

## Worked boundary

An opaque representation is transparent inside its owner but not clients. A conditional given can create fresh instances, affecting resource identity; long-blocking futures can exhaust an unsuitable execution context. [S2](#source-s2), [S3](#source-s3), [S5](#source-s5)

## Alternatives

Compare nominal wrappers and explicit provider parameters before erased opaque representations/contextual search; ordinary generated source before macros; simple scoped tasks before effect-library concurrency.

## ANVL implications

B4/B8/B9 compare abstraction identity and explain provider selection; B6/B7 track generated-code/build authority; B10 measures actual allocation/artifact cost. ZIO/Cats Effect stay ecosystem comparators, not language guarantees.

## Experiment

Unrun: same-shaped domain misuse, two nested providers, repeated conditional instance construction and independently evolved client. Fixed provider/identity/error histories reject semantic drift before measuring source size, build time or agent repairs.

## AI native considerations

Hypothesis: typed semantic trees plus explained resolution improve agent context. A model must not invent missing implicit capabilities; compare with explicit wiring under an independent oracle. [S3](#source-s3), [S4](#source-s4)

## Open questions

Capture-checking experiments and Native/JS semantic parity need exact release/source follow-through; JVM/CLI/actor profile is documented. Supply-chain verification policy must be chosen per build tool; no package identifier proves safety.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, methods and expression-based computation form a mixed functional/imperative core. | [S1](#source-s1), [S8](#source-s8) |
| [F02](../features/f02.md) | partial | Iteration and for forms coexist with recursion; collection choices affect eager versus lazy work. | [S1](#source-s1), [S7](#source-s7) |
| [F03](../features/f03.md) | language | Enums/ADTs, tuples and pattern matching. | [S1](#source-s1) |
| [F04](../features/f04.md) | library | Immutable List/Vector and mutable ArrayBuffer/Array coexist with maps/sets; linked-list indexing and appending have traversal costs. | [S7](#source-s7) |
| [F05](../features/f05.md) | partial | String interpolation and printf-like formatting are available; Unicode grapheme and binary codec boundaries need task-specific selection. | [S9](#source-s9) |
| [F06](../features/f06.md) | partial | Fixed numeric primitives plus library BigInt/BigDecimal; decimal construction/precision and SIMD remain separate contracts. | [S8](#source-s8) |
| [F07](../features/f07.md) | language | Contextual/polymorphic function forms support reusable callbacks; contextual arguments require resolved provider identity. | [S1](#source-s1), [S3](#source-s3) |
| [F08](../features/f08.md) | library | LazyList delays elements; eager and lazy collections have different evaluation/retention behavior. | [S7](#source-s7) |
| [F09](../features/f09.md) | partial | Varargs and contextual parameter lists offer call convenience; their precise default/evaluation behavior must be pinned per API. | [S1](#source-s1), [S3](#source-s3) |
| [F10](../features/f10.md) | language | Classes contain per-instance private state and constructors; companion access is part of the visibility model. | [S14](#source-s14) |
| [F11](../features/f11.md) | partial | Methods, value members and extension facilities offer object-style access; discovery/resolution must remain explainable. | [S14](#source-s14), [S1](#source-s1) |
| [F12](../features/f12.md) | language | Traits declare abstract/concrete methods, values, types and givens; implementations discharge those requirements. | [S14](#source-s14) |
| [F13](../features/f13.md) | language | Subtype views let one instance satisfy multiple trait APIs and dispatch implementation behavior. | [S14](#source-s14) |
| [F14](../features/f14.md) | language | Classes extend one superclass and multiple traits; mixin composition combines required and provided members. | [S14](#source-s14) |
| [F15](../features/f15.md) | language | Parameterized types and contextual instances provide generic reuse; specialization/erasure costs depend on compilation/backend. | [S1](#source-s1), [S3](#source-s3) |
| [F16](../features/f16.md) | language | Union/intersection constructs represent combined static possibilities; opaque aliases provide a different abstraction boundary. | [S1](#source-s1), [S2](#source-s2) |
| [F17](../features/f17.md) | partial | Bounded abstract type members express relations within trait APIs; wider match/dependent-type behavior needs concrete qualification. | [S14](#source-s14) |
| [F18](../features/f18.md) | language | Imports/exports, opaque representations and compatibility boundaries. | [S1](#source-s1), [S2](#source-s2) |
| [F19](../features/f19.md) | partial | Experimental capture checking, plus separately imported and 'less mature' separation checking for un-aliased capability access, address reference capture; neither is a stable universal ownership guarantee. | [S1](#source-s1), [S15](#source-s15) |
| [F20](../features/f20.md) | partial | Host/resource-library cleanup must be compared separately from asynchronous Future completion. | [S5](#source-s5), [S6](#source-s6) |
| [F21](../features/f21.md) | partial | JVM deployments inherit reachability-based HotSpot GC and shared object graphs; Native/JS collectors are separate backend choices. | [S10](#source-s10) |
| [F22](../features/f22.md) | partial | Scala Native unsafe extensions support C interoperability; no freestanding/safe-pointer guarantee. | [S6](#source-s6) |
| [F23](../features/f23.md) | language | Exceptions (not reflected in types by default; CanThrow checking is experimental) plus standard Option/Try/Either values chained with for-expressions; Future failure interacts with execution contexts. 2026-10-12: raised from partial because Option/Try/Either are standard, not separate libraries. | [S5](#source-s5), [S16](#source-s16), [S17](#source-s17) |
| [F24](../features/f24.md) | partial | Experimental capability/CanThrow directions address effects; they do not supply an established complete authority contract. | [S1](#source-s1) |
| [F25](../features/f25.md) | library | Futures/Promises use an ExecutionContext; not automatic structured cancellation. | [S5](#source-s5) |
| [F26](../features/f26.md) | library | Akka Typed supplies message-oriented actors with explicit protocol/error handling; not a language-isolated mutable object guarantee. | [S11](#source-s11) |
| [F27](../features/f27.md) | partial | Akka Typed defaults to stopping failures; explicit supervision can restart and normally stops children. Restart does not imply durable external effects. | [S11](#source-s11) |
| [F28](../features/f28.md) | language | Inline expansion and typed quotations/splices generate code; compiler execution requires explicit trust/version bounds. | [S4](#source-s4) |
| [F29](../features/f29.md) | partial | TASTy/quoted reflection exposes typed program structure; it is not unrestricted runtime reflection on every backend. | [S4](#source-s4), [S6](#source-s6) |
| [F30](../features/f30.md) | library | Scala Toolkit supplies OS-Lib files/processes, uPickle JSON and sttp HTTP; dependencies/backend coverage remain individually pinned. | [S13](#source-s13) |
| [F31](../features/f31.md) | tooling | Scala CLI encodes versioned dependencies, JVM and compiler/plugin inputs; source directives are build authority, not purely inert comments. | [S12](#source-s12) |
| [F32](../features/f32.md) | tooling | Compiler/TASTy diagnostics plus CLI test-framework configuration, REPL/IDE worksheets and MUnit support development workflows. | [S4](#source-s4), [S12](#source-s12), [S13](#source-s13) |
| [F33](../features/f33.md) | partial | JVM/native profiles differ, particularly at C interop boundaries. | [S6](#source-s6) |
| [F34](../features/f34.md) | partial | Typed-tree access can support exact semantic context; no agent advantage measured. | [S4](#source-s4) |

## Source S1

[Scala reference](https://docs.scala-lang.org/scala3/reference/)

Inspected: Capability inventory, type constructs, compatibility and experimental classification.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[Opaque aliases](https://docs.scala-lang.org/scala3/reference/other-new-features/opaques.html)

Inspected: Defining-scope transparency and abstraction boundaries.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Givens](https://docs.scala-lang.org/scala3/reference/contextual/givens.html)

Inspected: Contextual providers, initialization and naming/conflict limits.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Metaprogramming](https://docs.scala-lang.org/scala3/reference/metaprogramming/index.html)

Inspected: Inline expansion, quotes/splices, staging, reflection and TASTy inspection.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Futures](https://docs.scala-lang.org/overviews/core/futures.html)

Inspected: ExecutionContext, blocking-pool limits and scheduling behavior.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[Native semantics](https://scala-native.org/en/stable/user/lang.html)

Inspected: C interop semantic extensions and backend compatibility differences.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[Collection classes](https://docs.scala-lang.org/scala3/book/collections-classes.html)

Inspected: Immutable List/Vector, mutable Array/ArrayBuffer, maps/sets and lazy collection behavior.

Limits: Selected documentary review, no runtime execution.

## Source S8

[First types](https://docs.scala-lang.org/scala3/book/first-look-at-types.html)

Inspected: Primitive numeric hierarchy plus BigInt and BigDecimal.

Limits: Selected documentary review, no runtime execution.

## Source S9

[Scala for JavaScript developers](https://docs.scala-lang.org/scala3/book/scala-for-javascript-devs.html)

Inspected: String literals, interpolation, formatting and basic numeric representation.

Limits: Selected documentary review, no runtime execution.

## Source S10

[HotSpot GC](https://docs.oracle.com/en/java/javase/25/gctuning/introduction-garbage-collection-tuning.html)

Inspected: Dynamic heap allocation, reachability/reclamation and collector tuning scope.

Limits: Inherited JVM25 runtime evidence; not Scala Native/JS collector behavior.

## Source S11

[Akka typed faults](https://doc.akka.io/libraries/akka-core/current/typed/fault-tolerance.html)

Inspected: Default stopping versus explicit supervision, validation protocol and parent/child restart boundaries.

Limits: Selected ecosystem library; not Scala language guarantee or durability proof.

## Source S12

[Scala CLI directives](https://scala-cli.virtuslab.org/docs/reference/directives/)

Inspected: Dependency coordinates, source/JVM/compiler/test configurations and compiler plugin declarations.

Limits: Selected documentary review, no runtime execution.

## Source S13

[Scala Toolkit](https://docs.scala-lang.org/toolkit/introduction.html)

Inspected: Library roles: files/processes, JSON, HTTP and MUnit; JVM/JS/Native target scope.

Limits: Catalogue-level host integration; individual DB/crypto protocols not audited.

## Source S14

[Object and trait modeling](https://docs.scala-lang.org/scala3/book/domain-modeling-oop.html)

Inspected: Private instance state, abstract/concrete trait members, bounded abstract types, mixin composition and subtype views.

Limits: Selected documentary review, no runtime execution.

## Source S15

[Scala 3 experimental separation checking](https://scala-lang.org/api/3.x/docs/experimental/capture-checking/separation-checking.html)

Inspected: Separation checking as an experimental, separately imported extension of capture checking enforcing un-aliased capability access; page shows 3.10.0.

Limits: Fetched 2026-10-12; selected documentary sections; no compiler/runtime execution.

## Source S16

[Scala 3 reference: CanThrow capabilities](https://docs.scala-lang.org/scala3/reference/experimental/canthrow.html)

Inspected: Exceptions not reflected in types by default; experimental saferExceptions CanThrow/throws checking; page shows 3.10.0.

Limits: Fetched 2026-10-12; selected documentary sections; no compiler/runtime execution.

## Source S17

[Scala 3 book: functional error handling](https://docs.scala-lang.org/scala3/book/fp-functional-error-handling.html)

Inspected: Option, Try and Either as standard error/absence values and for-expression chaining.

Limits: Fetched 2026-10-12; selected documentary sections; no compiler/runtime execution.

## Source S18

[Scala all-versions download page](https://www.scala-lang.org/download/all.html)

Inspected: 3.10.0 released 2026-10-12; 3.9.0 current 3.9.x LTS; 3.3.8 current 3.3.x LTS.

Limits: Fetched 2026-10-12; selected documentary sections; no compiler/runtime execution.
