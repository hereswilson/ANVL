# Buk research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/buk.md) · [Research method](../README.md)

State: **partial_review**. Reviewed: 2026-12-23 UTC. Scope: Buk at RtlZeroMemory/Buk e6e83b7431d1c49beddfce4b589f64f4fb4e74fa. Selected documentation on borrowing, API comparison and incremental compilation only.

[Source record](../records/buk.json)

## Design

Public access is a bound: an implementation can use less but may not exceed it. [S1](#source-s1)

## Implementation

The solver design separates origins from Look, Change, Take, Invalidate and Retain over public places. [S2](#source-s2)

## Strengths

A consumer can distinguish a changed interface from edits to a body it does not inspect. [S3](#source-s3)

## Tradeoffs

A stable public contract does not establish equality of specialization, constant or generated code inputs. [S3](#source-s3)

## Worked boundary

An API comparison must account for origin and cleanup changes as well as access. [S4](#source-s4)

## Alternatives

Compare explicit public bounds with inferred facts and a conservative fresh check. [S1](#source-s1), [S3](#source-s3)

## ANVL implications

Keep F19 call-site review separate from F32 proof and code reuse. ANVL read and inout do not escape.

## Experiment

Change which of two inputs supplies a view, then mutate the other while the view is live. Check the consumer against a fresh analysis and test narrowing inside the declared bound. [S1](#source-s1), [S2](#source-s2), [S4](#source-s4)

## AI native considerations

Ask a repair tool to name the changed parameter and the affected caller separately, and to explain why a stale fact was rejected. [S4](#source-s4)

## Open questions

Does the implementation invalidate every consumer of a changed origin? No Buk program or compiler was executed.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | unknown | Basic expressions and bindings unreviewed. | unverified |
| [F02](../features/f02.md) | unknown | Ordinary iteration unreviewed. | unverified |
| [F03](../features/f03.md) | unknown | Records and pattern matching unreviewed. | unverified |
| [F04](../features/f04.md) | unknown | Collection APIs unreviewed. | unverified |
| [F05](../features/f05.md) | unknown | Text and binary data unreviewed. | unverified |
| [F06](../features/f06.md) | unknown | Numeric operations unreviewed. | unverified |
| [F07](../features/f07.md) | unknown | Closures and higher-order calls unreviewed. | unverified |
| [F08](../features/f08.md) | unknown | Lazy sequences unreviewed. | unverified |
| [F09](../features/f09.md) | unknown | Argument conventions unreviewed. | unverified |
| [F10](../features/f10.md) | unknown | Encapsulation unreviewed. | unverified |
| [F11](../features/f11.md) | unknown | Methods and extensions unreviewed. | unverified |
| [F12](../features/f12.md) | unknown | Traits and protocols unreviewed. | unverified |
| [F13](../features/f13.md) | unknown | Runtime dispatch unreviewed. | unverified |
| [F14](../features/f14.md) | unknown | Inheritance unreviewed. | unverified |
| [F15](../features/f15.md) | unknown | Generic specialization unreviewed. | unverified |
| [F16](../features/f16.md) | unknown | Type narrowing unreviewed. | unverified |
| [F17](../features/f17.md) | unknown | Advanced type relations unreviewed. | unverified |
| [F18](../features/f18.md) | unknown | Module boundaries unreviewed. | unverified |
| [F19](../features/f19.md) | partial | Shared and exclusive views have distinct access rules. The declared public bound may exceed the implementation's access. Origins are tracked separately. | [S1](#source-s1), [S2](#source-s2) |
| [F20](../features/f20.md) | unknown | Resource cleanup unreviewed. | unverified |
| [F21](../features/f21.md) | unknown | Automatic memory management unreviewed. | unverified |
| [F22](../features/f22.md) | unknown | FFI and atomics unreviewed. | unverified |
| [F23](../features/f23.md) | unknown | Recoverable errors unreviewed. | unverified |
| [F24](../features/f24.md) | unknown | Effects and authority unreviewed. | unverified |
| [F25](../features/f25.md) | unknown | Task cancellation unreviewed. | unverified |
| [F26](../features/f26.md) | unknown | Concurrency unreviewed. | unverified |
| [F27](../features/f27.md) | unknown | Supervision unreviewed. | unverified |
| [F28](../features/f28.md) | unknown | Compile-time computation unreviewed. | unverified |
| [F29](../features/f29.md) | unknown | Reflection unreviewed. | unverified |
| [F30](../features/f30.md) | unknown | I/O unreviewed. | unverified |
| [F31](../features/f31.md) | unknown | Package resolution unreviewed. | unverified |
| [F32](../features/f32.md) | partial | Dependent binding uses public contract identity. Body, constant, specialization and code generation inputs have separate invalidation rules. | [S3](#source-s3), [S4](#source-s4) |
| [F33](../features/f33.md) | unknown | General deployment and interop unreviewed. | unverified |
| [F34](../features/f34.md) | unknown | Agent workflows unreviewed. | unverified |

## Source S1

[Borrowed views and public access](https://github.com/RtlZeroMemory/Buk/blob/e6e83b7431d1c49beddfce4b589f64f4fb4e74fa/language/borrowing.md#L397-L414)

Inspected: Lines 7–9 and 38–41 on shared and exclusive views; lines 397–414 on normalized public bounds.

Limits: No compilation or enforcement tests.

## Source S2

[Borrow solver](https://github.com/RtlZeroMemory/Buk/blob/e6e83b7431d1c49beddfce4b589f64f4fb4e74fa/compiler/borrow-solver.md#L85-L99)

Inspected: Access summaries over public places, distinct from origins.

Limits: Solver implementation and completeness unverified.

## Source S3

[Incremental compilation](https://github.com/RtlZeroMemory/Buk/blob/e6e83b7431d1c49beddfce4b589f64f4fb4e74fa/compiler/incremental-compilation.md#L25-L52)

Inspected: Public contract identity for dependent binding; distinct body, specialization, constant and code generation inputs.

Limits: No cache replay or performance measurements.

## Source S4

[Projection interface](https://github.com/RtlZeroMemory/Buk/blob/e6e83b7431d1c49beddfce4b589f64f4fb4e74fa/compiler/projection-interface.md#L603-L613)

Inspected: API comparison of access, origins and cleanup.

Limits: No independent API diff run.
