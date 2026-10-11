# C++ research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/cpp.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-03 UTC. Scope: Established C++20/23 mechanisms; rolling working-draft pages may contain later proposals. Earlier executable evidence G++ 13.3 C++20 is inherited.

[Source record](../records/cpp.json)

## Design

Object lifetime, generic programming and direct representation offer composable abstractions, but language capability is distinct from a safe API contract [S1](#source-s1), [S6](#source-s6).

## Implementation

Clang separates reusable constant-function bytecode from one-use evaluation [S7](#source-s7). Four prior cleanup cases at O0/O2 and negative controls remain inherited evidence [S9](#source-s9).

## Strengths

Partial-construction cleanup and explicit ownership transfer address resources beyond memory; constrained APIs can expose assumptions [S1](#source-s1), [S4](#source-s4), [S6](#source-s6).

## Tradeoffs

Overload/constraint identity can make apparently equivalent APIs differ. Specialization, compiler work, unsafe aliasing and ABI evolution need separate measurements [S6](#source-s6), [S7](#source-s7), [S9](#source-s9).

## Worked boundary

Worked case: constructing field A succeeds and field B throws. A is destroyed although the containing object's destructor never runs. If a destructor throws during unwinding, termination replaces normal recovery; neither case rolls back external writes [S4](#source-s4), [S5](#source-s5). A string_view borrows storage; owning string mutation/destruction can invalidate it even though the view type still exists [S13](#source-s13). A stop request is not forced termination [S15](#source-s15).

## Alternatives

Compare explicit Result plus cleanup, scope-bound owners, and generated cleanup plans. Compare shared implementations to specialization instead of assuming zero overhead [S9](#source-s9).

## ANVL implications

B3/B4/B5/B6 own F07/F12/F15/F19/F20/F23/F28 before public callable/resource APIs; B7 contains foreign unwinding. Retain accepted ANVL contracts pending evidence [S9](#source-s9).

## Experiment

B6 resource consumer: independent acquire/release history with partial initialization, callback escape, failed release and supported cancellation; B10 measures code/build/runtime costs only for matching behavior [S9](#source-s9).

## AI native considerations

B8: diagnostic specificity and visible resource contracts can help repair, but an agent must not infer safety from valid templates or hide specialization cost [S6](#source-s6), [S7](#source-s7). No comparative AI study here.

## Open questions

Narrow container pages resolved full-page fetch failure. Scoped core/library/tooling coverage is documented. Contracts and later reflection need version/compiler gates; complete package ABI compatibility, recovery and agent productivity remain consumer-specific validation [S10](#source-s10), [S17](#source-s17), [S19](#source-s19).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Expressions, declarations, functions and control. | [S1](#source-s1), [S2](#source-s2) |
| [F02](../features/f02.md) | language | Loops and early exits. | [S2](#source-s2) |
| [F03](../features/f03.md) | partial | Struct/union records; variant/matching library details unreviewed. | [S1](#source-s1) |
| [F04](../features/f04.md) | library | Vector, ordered map and unordered set families. | [S10](#source-s10), [S11](#source-s11), [S12](#source-s12) |
| [F05](../features/f05.md) | partial | Owning strings/views; Unicode algorithms not implied. | [S13](#source-s13) |
| [F06](../features/f06.md) | partial | Numeric library families; arbitrary precision unreviewed. | [S14](#source-s14) |
| [F07](../features/f07.md) | language | Capturing and generic lambdas. | [S3](#source-s3) |
| [F08](../features/f08.md) | partial | Coroutine yield machinery; complete range library unreviewed. | [S2](#source-s2) |
| [F09](../features/f09.md) | partial | Lambda defaults/packs; full call ergonomics unreviewed. | [S3](#source-s3) |
| [F10](../features/f10.md) | language | Construction, private members and composition. | [S1](#source-s1) |
| [F11](../features/f11.md) | partial | Member functions; property/extension bundle incomplete. | [S1](#source-s1) |
| [F12](../features/f12.md) | partial | Abstract classes and constraints; behavioral laws unchecked. | [S1](#source-s1), [S6](#source-s6) |
| [F13](../features/f13.md) | partial | Virtual dispatch; plugin ABI needs separate qualification. | [S1](#source-s1) |
| [F14](../features/f14.md) | language | Multiple inheritance and overriding. | [S1](#source-s1) |
| [F15](../features/f15.md) | language | Templates/generic lambdas and constraints. | [S3](#source-s3), [S6](#source-s6) |
| [F16](../features/f16.md) | partial | Nullable pointers/unions; narrowing not automatically safe. | [S1](#source-s1) |
| [F17](../features/f17.md) | partial | Constraint/type computation mechanisms; no general proof solver. | [S6](#source-s6), [S7](#source-s7) |
| [F18](../features/f18.md) | language | Modules/import/export and class access. | [S8](#source-s8), [S1](#source-s1) |
| [F19](../features/f19.md) | partial | Move/owner idioms; aliases not generally checked. | [S1](#source-s1), [S9](#source-s9) |
| [F20](../features/f20.md) | language | Destructors clean completed objects during ordinary unwinding. | [S4](#source-s4), [S5](#source-s5) |
| [F21](../features/f21.md) | partial | Owned/shared idioms; arbitrary cycle collection unqualified. | [S9](#source-s9) |
| [F22](../features/f22.md) | partial | Layout/native controls; complete atomics/FFI review outstanding. | [S1](#source-s1), [S9](#source-s9) |
| [F23](../features/f23.md) | language | Exception propagation and handlers; terminal exceptions differ. | [S2](#source-s2), [S4](#source-s4), [S5](#source-s5) |
| [F24](../features/f24.md) | partial | Constraints are type predicates, not effect/authority proofs. | [S6](#source-s6) |
| [F25](../features/f25.md) | partial | Coroutines plus jthread stop/join; universal scheduler absent. | [S2](#source-s2), [S15](#source-s15) |
| [F26](../features/f26.md) | library | Threads, locks and synchronization; races remain possible. | [S15](#source-s15) |
| [F27](../features/f27.md) | unknown | Not established in this source review; see open_questions before using this capability. | unverified |
| [F28](../features/f28.md) | partial | Constant interpreter/templates; full reflection version split unreviewed. | [S6](#source-s6), [S7](#source-s7) |
| [F29](../features/f29.md) | partial | RTTI/type traits; broader reflection only later rolling draft. | [S16](#source-s16), [S17](#source-s17) |
| [F30](../features/f30.md) | partial | Streams/files/filesystem; network/DB integrations separate. | [S18](#source-s18) |
| [F31](../features/f31.md) | partial | External build/package tools; ABI ecosystem not unified. | [S19](#source-s19) |
| [F32](../features/f32.md) | partial | Constant-evaluation diagnostics/probes; full workflow unreviewed. | [S7](#source-s7), [S9](#source-s9) |
| [F33](../features/f33.md) | partial | Native control inherited; target/ABI matrix not qualified. | [S9](#source-s9) |
| [F34](../features/f34.md) | unknown | Not established in this source review; see open_questions before using this capability. | unverified |

## Source S1

[C++ class model](https://eel.is/c++draft/class)

Inspected: Construction, destruction, access, inheritance, virtual functions and layout.

Limits: Rolling draft, selected mechanisms, not release-support certification.

## Source S2

[C++ statements](https://eel.is/c++draft/stmt)

Inspected: Selection, iteration, return and coroutine statement grammar.

Limits: No scheduler or cancellation policy inferred.

## Source S3

[Lambda expressions](https://eel.is/c++draft/expr.prim.lambda)

Inspected: Capture, closure objects and generic lambdas.

Limits: No lifetime safety for arbitrary reference captures.

## Source S4

[Exception cleanup](https://eel.is/c++draft/except.ctor)

Inspected: Completed subobject destruction and unwinding order.

Limits: Not rollback of effects or cleanup on all exits.

## Source S5

[Termination](https://eel.is/c++draft/except.terminate)

Inspected: Second exception and terminal paths.

Limits: Implementation choices remain on some paths.

## Source S6

[Atomic constraints](https://eel.is/c++draft/temp.constr.atomic)

Inspected: Constraint identity and no-diagnostic cases.

Limits: Not general logical implication.

## Source S7

[Clang constant interpreter](https://clang.llvm.org/docs/ConstantInterpreter.html)

Inspected: Bytecode/direct evaluation architecture and limitations.

Limits: Implementation design, no benchmark here.

## Source S8

[Modules](https://eel.is/c++draft/module)

Inspected: Module units, imports and export boundaries.

Limits: Not dependency solver or ABI stability.

## Source S9

[Inherited C++ screening](../../languages/cpp.md)

Inspected: Dated cleanup, unique ownership and constexpr probes.

Limits: Not rerun; broader runtime/library surface unresolved.

## Source S10

[Vector overview](https://eel.is/c++draft/vector.overview)

Inspected: Contiguous sequence, dynamic storage and operation complexity.

Limits: Rolling draft; allocator/lifetime details require per-API review.

## Source S11

[Map overview](https://eel.is/c++draft/map.overview)

Inspected: Ordered associative container and comparator contract.

Limits: Not all containers.

## Source S12

[Unordered set overview](https://eel.is/c++draft/unord.set.overview)

Inspected: Hash-based unique keys and container requirements.

Limits: Hash complexity is workload-sensitive.

## Source S13

[Strings](https://eel.is/c++draft/strings)

Inspected: Character traits, owning strings, nonowning views and overlap preconditions.

Limits: Code-unit storage not complete Unicode processing.

## Source S14

[Numerics overview](https://eel.is/c++draft/numerics.general)

Inspected: Numeric-library families and precision components.

Limits: No arbitrary-precision or reproducibility guarantee inferred.

## Source S15

[Threads](https://eel.is/c++draft/thread)

Inspected: Threads, jthread stop requests/join, locks and synchronization.

Limits: Stop request is cooperative; no runtime benchmark.

## Source S16

[Type information](https://eel.is/c++draft/type.info)

Inspected: Runtime type identity interface.

Limits: Not arbitrary runtime source evaluation.

## Source S17

[Metaprogramming](https://eel.is/c++draft/meta)

Inspected: Type traits, reflection-query families and compile-time construction.

Limits: Later rolling-draft reflection is not assumed in C++20/23 or every compiler.

## Source S18

[I/O overview](https://eel.is/c++draft/input.output.general)

Inspected: Stream/file and filesystem library scope.

Limits: Networking/database integrations separate.

## Source S19

[CMake tutorial](https://cmake.org/cmake/help/latest/guide/tutorial/index.html)

Inspected: Build/test/install/package workflow.

Limits: External tooling, not one universal C++ dependency resolver.
