# Goose research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/goose.md) · [Research method](../README.md)

State: **partial_review**. Reviewed: 2026-12-22 UTC. Scope: Goose at aardappel/goose 6a4acbf24437950c4b6351f7839840149f2415c6. Selected parallel loop documentation and upstream SPMD benchmark reports only.

[Source record](../records/goose.json)

## Design

Goose checks iteration independence before permitting lanes, threads or both. A write to the current element can qualify even when a computed scatter would be rejected. [S1](#source-s1)

## Implementation

Varying branches use masks. Remaining elements run in a scalar tail. Reductions pass to the C compiler for possible vectorization. [S1](#source-s1)

## Strengths

The loop report identifies scalar work inside a lowered loop and explains when values need wider lanes. [S1](#source-s1), [S3](#source-s3)

## Tradeoffs

Divergence keeps a vector busy until its slowest lane finishes. Emitting multiple instruction sets can increase build time and binary size. The particles results change direction across C compilers. [S1](#source-s1), [S3](#source-s3)

## Worked boundary

An inactive lane must suppress an invalid lookup. Several active failures may report any one of them in Goose. A malformed partition can fail before the first iteration. [S1](#source-s1)

## Alternatives

Compare a plain loop under identical C flags and inspect its generated instructions. For a histogram, try partition-local bins followed by a separate merge. [S1](#source-s1), [S2](#source-s2)

## ANVL implications

Use the F06 comparison when a real map over independent elements dominates runtime. Preserve checked arithmetic and observable faults. Keep F26 thread scheduling separate.

## Experiment

Compare complete outputs and faults against hand cases at one lane below, at and above a vector width. Record one-core time, build cost and package bytes. Keep regressions visible. [S1](#source-s1), [S2](#source-s2), [S3](#source-s3)

## AI native considerations

A proposed repair should identify the blocked write or scalar operation and preserve a failing input. A lowering report alone cannot establish a speed gain. [S1](#source-s1), [S3](#source-s3)

## Open questions

Which loops retain a gain across targets after build and launch costs? Can an ANVL lowering preserve every required fault and visible write?

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | unknown | Basic expressions and bindings unreviewed. | unverified |
| [F02](../features/f02.md) | unknown | Ordinary iteration unreviewed. | unverified |
| [F03](../features/f03.md) | unknown | Records and pattern matching unreviewed. | unverified |
| [F04](../features/f04.md) | unknown | Collection APIs unreviewed. | unverified |
| [F05](../features/f05.md) | unknown | Text and binary data unreviewed. | unverified |
| [F06](../features/f06.md) | partial | `simd for` exposes data parallelism in scalar arithmetic. The compiler chooses lane width. Numeric coverage beyond loop lowering remains open. | [S1](#source-s1) |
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
| [F19](../features/f19.md) | unknown | General alias and ownership rules unreviewed. | unverified |
| [F20](../features/f20.md) | unknown | Resource cleanup unreviewed. | unverified |
| [F21](../features/f21.md) | unknown | Automatic memory management unreviewed. | unverified |
| [F22](../features/f22.md) | unknown | FFI and atomics unreviewed. | unverified |
| [F23](../features/f23.md) | unknown | Recoverable errors unreviewed. | unverified |
| [F24](../features/f24.md) | unknown | Effects and authority unreviewed. | unverified |
| [F25](../features/f25.md) | unknown | Task cancellation unreviewed. | unverified |
| [F26](../features/f26.md) | language | `par for` distributes independent iterations across a thread pool and joins them. This finding covers array work only. | [S1](#source-s1) |
| [F27](../features/f27.md) | unknown | Supervision unreviewed. | unverified |
| [F28](../features/f28.md) | unknown | Compile-time computation unreviewed. | unverified |
| [F29](../features/f29.md) | unknown | Reflection unreviewed. | unverified |
| [F30](../features/f30.md) | unknown | I/O unreviewed. | unverified |
| [F31](../features/f31.md) | unknown | Package resolution unreviewed. | unverified |
| [F32](../features/f32.md) | unknown | General developer tooling unreviewed. | unverified |
| [F33](../features/f33.md) | unknown | General deployment and interop unreviewed. | unverified |
| [F34](../features/f34.md) | unknown | Agent workflows unreviewed. | unverified |

## Source S1

[Goose parallel loops](https://github.com/aardappel/goose/blob/6a4acbf24437950c4b6351f7839840149f2415c6/docs/parallel_loops.md)

Inspected: Sections 1–6, 9 and 10 on independence, masks, tails, faults, targets, partitions and build costs.

Limits: Documented rules and lowering. Compiler enforcement and runtime behavior were not tested locally.

## Source S2

[SPMD comparison method](https://github.com/aardappel/goose/blob/6a4acbf24437950c4b6351f7839840149f2415c6/bench/spmd/README.md)

Inspected: Plain and marked Goose loops, compiler flags, deterministic inputs, kernel timing and output checksums.

Limits: The C compiler may vectorize plain loops. Matching checksums can miss shared errors.

## Source S3

[SPMD results of 2026-12-19](https://github.com/aardappel/goose/blob/6a4acbf24437950c4b6351f7839840149f2415c6/bench/spmd/RESULTS.md)

Inspected: Test setup, Windows AVX2 particles and stencil rows, WSL comparisons and compiler reports.

Limits: Upstream spmd branch on one Ryzen 9 9950X3D. Best of three interleaved rounds with 15 timed repetitions each. The exact measured revision remains unverified.
