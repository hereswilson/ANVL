# Pony research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/pony.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling official tutorial/runtime docs; current ponyc release 0.75.0 (2026-10-11) [S18]; some tutorial pages have older publication metadata. 2026-10-12 check: F03 exhaustiveness now reviewed, equality boundary added, F20 unknown -> partial (try/then cleanup, S11).

[Source record](../records/pony.json)

## Design

Combine actors with reference capabilities so mutable data can move or remain isolated while immutable data can be shared [S1](#source-s1).

## Implementation

Actor-local object collection and inter-actor collection cooperate with asynchronous messages. Behaviors are not preempted; backpressure can mute sending actors [S2](#source-s2), [S3](#source-s3), [S6](#source-s6).

## Strengths

A type-level sharing vocabulary addresses data races without forbidding every shared reference; structural interfaces and constrained generics support API abstraction [S1](#source-s1), [S7](#source-s7), [S9](#source-s9).

## Tradeoffs

Capability reasoning increases type/API complexity. Long-running behavior or blocking FFI can monopolize a scheduler thread; backpressure is not a hard byte budget or proof of progress [S2](#source-s2), [S3](#source-s3).

## Worked boundary

Worked case: box gives this reference read-only access, not global immutability; val supplies the stronger shared guarantee. Sending work to an actor whose behavior blocks in C can still stall progress despite well-typed sharing [S1](#source-s1), [S2](#source-s2), [S4](#source-s4). A captured numeric count is a separate field: count = count + 1 inside the lambda does not rebind the outer count; mutation through a captured object reference is a different operation [S15](#source-s15). Equality is opt-in: == calls eq, whose default is identity (is), so two distinct objects with equal fields are unequal until the class defines eq; collections offer Map/Set (eq/hash) and MapIs/SetIs (identity) variants. [S17](#source-s17)

## Alternatives

Compare owned-message queues, actor capabilities and structured task libraries. Erlang-style supervision and Pony memory safety address different failure dimensions [S14](#source-s14).

## ANVL implications

F19/F21/F24/F25/F26 route B5/B6/B7; B4 owns constrained interfaces. Keep recovery, scheduling and authority obligations separate within the existing concurrency portfolio [S14](#source-s14).

## Experiment

Proposed B5/B7: transfer/reuse rejection, immutable sharing, busy actor, blocking FFI, overload and shutdown. Check operation histories before measuring scheduler fairness, retained memory and latency [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S14](#source-s14).

## AI native considerations

B8 should surface why a capability changes across aliases and messages. Partial-call markers illustrate explicit control-flow context, but no evidence shows model-generated programs are correct by default [S1](#source-s1), [S11](#source-s11).

## Open questions

Deterministic external-resource cleanup, dependency lock policy, durable recovery and AI outcomes remain individual gaps. The documented review covers source safety/runtime boundaries, not a whole-system assurance certification [S4](#source-s4), [S6](#source-s6).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, expressions and methods. | [S5](#source-s5), [S10](#source-s10) |
| [F02](../features/f02.md) | language | Loops and early exits. | [S10](#source-s10) |
| [F03](../features/f03.md) | partial | Tuples/classes/union types with match; a match is exhaustive only when type-only patterns cover the operand type, otherwise a used result gets an implicit else None unless annotated \exhaustive\. | [S5](#source-s5), [S8](#source-s8), [S16](#source-s16) |
| [F04](../features/f04.md) | library | Standard collections; details remain API-specific. | [S12](#source-s12) |
| [F05](../features/f05.md) | partial | String/byte APIs; full Unicode contract unreviewed. | [S12](#source-s12) |
| [F06](../features/f06.md) | partial | Fixed numeric primitives; decimal/bigints unreviewed. | [S8](#source-s8), [S12](#source-s12) |
| [F07](../features/f07.md) | language | Lambdas/object closures with capability-qualified captures; rebinding a captured local does not rebind the outer binding. | [S15](#source-s15) |
| [F08](../features/f08.md) | partial | Iteration supported; lazy/generator breadth unreviewed. | [S10](#source-s10) |
| [F09](../features/f09.md) | partial | Named arguments and type defaults; full varargs unreviewed. | [S7](#source-s7) |
| [F10](../features/f10.md) | language | Classes, construction and composition. | [S5](#source-s5) |
| [F11](../features/f11.md) | language | Methods and capability-qualified receivers. | [S5](#source-s5) |
| [F12](../features/f12.md) | language | Traits/interfaces and constraints. | [S7](#source-s7), [S9](#source-s9) |
| [F13](../features/f13.md) | language | Interface/trait dispatch and heterogeneous unions. | [S8](#source-s8), [S9](#source-s9) |
| [F14](../features/f14.md) | partial | Trait method reuse, not class inheritance. | [S9](#source-s9) |
| [F15](../features/f15.md) | language | Generic types/methods with bounded inference. | [S7](#source-s7) |
| [F16](../features/f16.md) | language | Structural interfaces, unions and intersections. | [S8](#source-s8), [S9](#source-s9) |
| [F17](../features/f17.md) | partial | Capability viewpoint types; GADTs unestablished. | [S1](#source-s1), [S7](#source-s7) |
| [F18](../features/f18.md) | partial | Packages/use workflow; complete visibility unreviewed. | [S12](#source-s12) |
| [F19](../features/f19.md) | language | Reference capabilities and consume/recovery discipline. | [S1](#source-s1) |
| [F20](../features/f20.md) | language | try ... then runs its then-block on every exit (normal, error and return), and with-blocks call dispose() on their resources whether the body succeeds or raises an error: a language acquire/release scope. No general destructor protocol was reviewed. Corrected partial → language in the 2026-10-12 independent check. | [S11](#source-s11) |
| [F21](../features/f21.md) | language | Actor-local GC and inter-actor collection. | [S6](#source-s6) |
| [F22](../features/f22.md) | partial | C FFI; native trust boundary. | [S4](#source-s4) |
| [F23](../features/f23.md) | language | Partial functions/try with checked call markers. | [S11](#source-s11) |
| [F24](../features/f24.md) | partial | Object capabilities; native escapes remain trusted. | [S4](#source-s4) |
| [F25](../features/f25.md) | partial | Actor behaviors; structured cancellation unestablished. | [S2](#source-s2), [S11](#source-s11) |
| [F26](../features/f26.md) | language | Actors and safe reference sharing. | [S1](#source-s1), [S6](#source-s6) |
| [F27](../features/f27.md) | unknown | Durable supervision/hot upgrade unestablished. | unverified |
| [F28](../features/f28.md) | unknown | General compile-time metaprogramming unreviewed. | unverified |
| [F29](../features/f29.md) | unknown | General reflection contract unreviewed. | unverified |
| [F30](../features/f30.md) | partial | Platform service packages; individual API contracts unreviewed. | [S12](#source-s12) |
| [F31](../features/f31.md) | partial | Package/use layout; registry/locking unreviewed. | [S12](#source-s12) |
| [F32](../features/f32.md) | partial | PonyTest including async tests; IDE breadth unreviewed. | [S13](#source-s13) |
| [F33](../features/f33.md) | partial | Native runtime/FFI; target portability unqualified. | [S4](#source-s4), [S6](#source-s6) |
| [F34](../features/f34.md) | unknown | Measured AI editing/recovery not established. | unverified |

## Source S1

[Passing and sharing references](https://tutorial.ponylang.io/reference-capabilities/passing-and-sharing.html)

Inspected: iso/val/tag/box permission distinctions and message passing.

Limits: Reference capability does not certify liveness or foreign code.

## Source S2

[Scheduling gotchas](https://tutorial.ponylang.io/gotchas/scheduling.html)

Inspected: Non-preemptive behavior and blocking/long FFI effects.

Limits: No throughput/latency benchmark reproduced.

## Source S3

[Backpressure](https://tutorial.ponylang.io/runtime-basics/backpressure)

Inspected: Actor muting and overload behavior.

Limits: Not a hard application-byte quota or delivery guarantee.

## Source S4

[Trust boundary](https://tutorial.ponylang.io/object-capabilities/trust-boundary)

Inspected: Trusted FFI and safe-package restrictions.

Limits: Native code remains trusted, not sandboxed.

## Source S5

[Classes](https://tutorial.ponylang.io/types/classes.html)

Inspected: Fields, methods, construction and reference capabilities.

Limits: Not class inheritance.

## Source S6

[Garbage collection](https://tutorial.ponylang.io/runtime-basics/garbage-collection)

Inspected: Actor-local object collection and inter-actor ORCA.

Limits: Collector implementation not audited.

## Source S7

[Generics](https://tutorial.ponylang.io/generics/using-generics.html)

Inspected: Generic classes/methods, capability constraints, inference and exceptions.

Limits: Inference is explicitly limited in several cases.

## Source S8

[Type expressions](https://tutorial.ponylang.io/types/type-expressions.html)

Inspected: Tuples, unions and intersections.

Limits: Pattern-exhaustiveness not separately proved.

## Source S9

[Traits and interfaces](https://tutorial.ponylang.io/types/traits-and-interfaces)

Inspected: Nominal traits, structural interfaces and shared method behavior.

Limits: Does not supply unrestricted class hierarchy.

## Source S10

[Control structures](https://tutorial.ponylang.io/expressions/control-structures)

Inspected: Loops, branching and control results.

Limits: Complete iterator-library inventory not inspected.

## Source S11

[Errors](https://tutorial.ponylang.io/expressions/errors)

Inspected: Partial-call annotations, try and async behavior boundary.

Limits: Pony error handling is not containment of native faults.

## Source S12

[Standard library overview](https://tutorial.ponylang.io/packages/standard-library)

Inspected: Core/container and platform packages.

Limits: Index coverage, not each service API's correctness.

## Source S13

[PonyTest](https://tutorial.ponylang.io/testing/ponytest)

Inspected: Test helper, lifecycle and async tests.

Limits: No local test execution.

## Source S14

[Inherited Pony screening](../../languages/pony.md)

Inspected: Earlier capability, scheduling and authority comparison routes.

Limits: Inherited documentary evidence only.

## Source S15

[Object literals and lambda captures](https://tutorial.ponylang.io/expressions/object-literals)

Inspected: Anonymous types, trait/interface fulfillment, explicit and free-variable captures, object/reference capabilities, lambdas as apply methods and capture-rebinding example.

Limits: Tutorial semantics; no closure allocation/capture cost measurements executed.

## Source S16

[Match expressions](https://tutorial.ponylang.io/pattern-matching/match.html)

Inspected: Type/value patterns, guards, implicit else None and the \exhaustive\ annotation.

Limits: Tutorial semantics; no compiler execution.

## Source S17

[Equality in Pony](https://tutorial.ponylang.io/expressions/equality.html)

Inspected: is identity versus == via eq; default eq is identity.

Limits: Tutorial semantics; no compiler execution.

## Source S18

[ponyc releases](https://github.com/ponylang/ponyc/releases)

Inspected: 0.75.0 (2026-10-11) marked latest when fetched 2026-10-12.

Limits: Release list only.
