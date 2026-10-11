# Futhark research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/futhark.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-03 UTC. Scope: Stable manual 0.27.0; dated 2022–2024 design corrections are historical rationale.

[Source record](../records/futhark.json)

## Design

Pure array kernels expose regularity and ownership to compilation while deliberately narrowing general-purpose expressiveness [S1](#source-s1), [S2](#source-s2).

## Implementation

Uniqueness permits destructive updates behind value semantics; backend fusion and nested-parallel lowering depend on work shape. Foreign values are tied to their creating context [S2](#source-s2), [S3](#source-s3), [S4](#source-s4).

## Strengths

Useful separation of algorithm, shape, memory reuse and host orchestration; package identity records expected commits [S2](#source-s2), [S7](#source-s7).

## Tradeoffs

Regular shapes exclude direct ragged representations. Higher-order restrictions aid defunctionalization; sparse operations on dense layouts can waste work. Copying can regain expressibility at a measurable cost [S1](#source-s1), [S2](#source-s2), [S3](#source-s3).

## Worked boundary

Worked case: passing a C array value from context A to context B is invalid even when C types match. An asynchronous call also requires completion before dependent cleanup; source purity does not protect a wrong host wrapper [S4](#source-s4).

## Alternatives

Compare scalar snapshots, consuming disjoint operations and a checked internal array plan; Chapel placement and Fortran descriptors are complementary rather than identical mechanisms [S8](#source-s8).

## ANVL implications

B2/B3/B5/B6/B7/B10 own F04/F07/F19/F24/F33. Preserve the current semantics; treat uniqueness syntax or GPU adoption as approval-gated [S8](#source-s8).

## Experiment

Proposed: scalar oracle, overlap, duplicate writes, shape mismatch and numeric reduction cases; ablate each optimization and count copies/transfers. Two documented withdrawn optimizations show why independent semantic oracles matter [S5](#source-s5), [S6](#source-s6), [S8](#source-s8).

## AI native considerations

B8/P04 should offer legality/cost evidence for a proposed fusion or reuse plan. Successful compilation alone cannot validate a numeric transformation or host lifecycle [S4](#source-s4), [S5](#source-s5), [S6](#source-s6).

## Open questions

No local backend/GPU or library benchmark was run. Test-runner page fetch failed, so tooling detail is limited; this does not block the bounded design/runtime review. Full service applications need a separately reviewed host [S3](#source-s3), [S4](#source-s4).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Functional bindings and scalar operations. | [S1](#source-s1) |
| [F02](../features/f02.md) | language | Loop expressions and iteration. | [S1](#source-s1) |
| [F03](../features/f03.md) | language | Records, tuples, sums and matching. | [S1](#source-s1) |
| [F04](../features/f04.md) | partial | Regular arrays; not ragged storage. | [S1](#source-s1) |
| [F05](../features/f05.md) | partial | UTF-8 byte strings; regex unreviewed. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | Fixed numerics/array operators; arbitrary precision unestablished. | [S1](#source-s1) |
| [F07](../features/f07.md) | partial | Higher-order functions prohibit function arrays. | [S1](#source-s1) |
| [F08](../features/f08.md) | partial | Comprehensions/maps; general lazy generators absent from reviewed grammar. | [S1](#source-s1) |
| [F09](../features/f09.md) | partial | Curried positional calls; named/default facilities unestablished. | [S1](#source-s1) |
| [F10](../features/f10.md) | partial | Abstract module types, not class construction. | [S1](#source-s1) |
| [F11](../features/f11.md) | partial | Module functions, not receiver properties. | [S1](#source-s1) |
| [F12](../features/f12.md) | partial | Module signatures/functors constrain abstraction. | [S1](#source-s1) |
| [F13](../features/f13.md) | partial | Sum-based runtime case selection; function arrays and general runtime closure selection are restricted. | [S1](#source-s1) |
| [F14](../features/f14.md) | absent | No class inheritance in reference type/declaration grammar. | [S1](#source-s1) |
| [F15](../features/f15.md) | language | Type/size polymorphism and inference. | [S1](#source-s1) |
| [F16](../features/f16.md) | partial | Structural records/sums; not nullable pointers. | [S1](#source-s1) |
| [F17](../features/f17.md) | partial | Sizes and module types; GADTs unestablished. | [S1](#source-s1) |
| [F18](../features/f18.md) | language | Imports, modules and signatures. | [S1](#source-s1) |
| [F19](../features/f19.md) | language | Consumption/uniqueness enables reuse. | [S2](#source-s2) |
| [F20](../features/f20.md) | not_applicable | Kernel values; host release governed separately. | [S4](#source-s4) |
| [F21](../features/f21.md) | partial | Compiler-managed arrays; arbitrary cyclic graphs unestablished. | [S2](#source-s2) |
| [F22](../features/f22.md) | partial | Generated C API; no source pointer programming. | [S4](#source-s4) |
| [F23](../features/f23.md) | partial | Assertions and API errors; general exceptions unestablished. | [S1](#source-s1), [S4](#source-s4) |
| [F24](../features/f24.md) | partial | Pure kernels/uniqueness; host authority remains external. | [S2](#source-s2), [S4](#source-s4) |
| [F25](../features/f25.md) | partial | Asynchronous backend work, not source task workflows. | [S4](#source-s4) |
| [F26](../features/f26.md) | partial | Data parallelism; actors not supplied. | [S3](#source-s3) |
| [F27](../features/f27.md) | not_applicable | Durable supervision belongs to embedding host. | [S4](#source-s4) |
| [F28](../features/f28.md) | partial | Specialization/defunctionalization; user macros unestablished. | [S1](#source-s1) |
| [F29](../features/f29.md) | unknown | General reflection not established. | unverified |
| [F30](../features/f30.md) | not_applicable | Kernel API delegates service I/O to host. | [S4](#source-s4) |
| [F31](../features/f31.md) | tooling | Minimal package manifests with commit hashes. | [S7](#source-s7) |
| [F32](../features/f32.md) | partial | Reference interpreter and compiler comparison; IDE unreviewed. | [S5](#source-s5) |
| [F33](../features/f33.md) | partial | Generated host/GPU backends with restrictions. | [S3](#source-s3), [S4](#source-s4) |
| [F34](../features/f34.md) | unknown | AI repair workflow not established. | unverified |

## Source S1

[Language reference](https://futhark.readthedocs.io/en/stable/language-reference.html)

Inspected: Core types, sums/records, arrays, higher-order restrictions, modules and size polymorphism.

Limits: Language contract; no type-soundness or compiler audit.

## Source S2

[Uniqueness rationale](https://futhark-lang.org/blog/2022-06-13-uniqueness-types.html)

Inspected: Consumption, copying and higher-order capture limitations.

Limits: 2022 design account; current reference controls syntax.

## Source S3

[Performance guide](https://futhark.readthedocs.io/en/stable/performance.html)

Inspected: Nested parallelism, histogram, fusion and layouts.

Limits: Backend-specific guidance, not reproduced speed claims.

## Source S4

[C API](https://futhark.readthedocs.io/en/stable/c-api.html)

Inspected: Context identity, array ownership, completion and errors.

Limits: Unsafe calls and host overcommit remain outside guarantees.

## Source S5

[Floating-point correction](https://futhark-lang.org/blog/2024-09-05-folding-floats.html)

Inspected: Closed-form sum transformation withdrawn after semantic disagreement.

Limits: Author-reported historical correction.

## Source S6

[Optimization removal](https://futhark-lang.org/blog/2023-12-04-end-of-an-optimisation.html)

Inspected: Complex copy optimization removed after correctness/benefit reassessment.

Limits: No general claim that optimization complexity is bad.

## Source S7

[Package management](https://futhark.readthedocs.io/en/stable/package-management.html)

Inspected: Manifest, commit identity, minimum-version selection and sync behavior.

Limits: Version compatibility relies on authors, not mechanical proof.

## Source S8

[Inherited Futhark review](../../languages/futhark.md)

Inspected: 2026-09-29 array/foreign-boundary screening and proposed comparisons.

Limits: No Futhark execution.
