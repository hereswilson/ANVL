# Vx research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/vx.md) · [Research method](../README.md)

State: **partial_review**. Reviewed: 2026-10-05 UTC. Scope: Rolling official website and GitHub main read 2026-10-05; README labels v0.0.2. Pages are not pinned to one compiler revision and the roadmap and README disagree in places.

[Source record](../records/vx.json)

## Design

Treat residency and execution location as checked program properties, with explicit movement and external machine descriptions [S1](#source-s1), [S3](#source-s3).

## Implementation

Describes a Rust frontend and MLIR/LLVM path. Flat identifiers/arrays and parallel phases are candidates, not measured ANVL speedups [S1](#source-s1), [S2](#source-s2).

## Strengths

The memory analysis records failed assumptions and separates machine capability, chosen lowering and derived traffic/cost. This is useful counterevidence, not just a feature list [S3](#source-s3).

## Tradeoffs

Static placement adds model maintenance and annotation/checking cost. Missing startup latency and contention can invalidate performance estimates; source-level guarantees still depend on lowering and hardware [S3](#source-s3).

## Worked boundary

Proposed falsifiers: inaccessible-device read, absent transfer path, capacity exceeded, stale machine declaration and a lowering that omits synchronization. Independent transfer/event traces and real hardware obligations must remain separate [S1](#source-s1), [S3](#source-s3).

## Alternatives

Compare ordinary CPU storage and explicit host APIs before topology types; compare the current compiler layout with a flat arena/index representation only after profiling. No backend or memory-family replacement selected [S1](#source-s1), [S3](#source-s3).

## ANVL implications

research/languages/vx.md routes compiler layout to B8/B10 and placement/resource checks to B2/B5/B6/B7. Reuse existing consumers; LOG005 remains next, with no new prerequisite [S1](#source-s1), [S2](#source-s2), [S3](#source-s3).

## Experiment

Unrun proposals: unchanged-semantics frontend comparison with compile time/RSS and deterministic outputs; small transfer/capacity model with independent traces, hostile metadata and runtime checks. Include serial control and amortization costs; stop on safety failure or no useful total benefit [S1](#source-s1), [S3](#source-s3).

## AI native considerations

Structured diagnostics and visible costs may aid repair, but no comparative AI-authoring study was inspected. Hardware for AI workloads is distinct from evidence of better AI-assisted programming [S1](#source-s1), [S2](#source-s2).

## Open questions

Partial source review only; broad soundness, lifecycle, target execution and performance remain unqualified. Resolve README/roadmap disagreements at the next affected decision rather than choosing convenient wording [S2](#source-s2), [S4](#source-s4).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F02](../features/f02.md) | partial | README describes range loops and recursion but while remains in development; complete control-flow semantics unreviewed. | [S2](#source-s2) |
| [F03](../features/f03.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F04](../features/f04.md) | partial | Tensor shape and memory parameters appear in examples; not a complete collection or indexing contract. | [S1](#source-s1) |
| [F05](../features/f05.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F06](../features/f06.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F07](../features/f07.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F08](../features/f08.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F09](../features/f09.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F10](../features/f10.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F11](../features/f11.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F12](../features/f12.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F13](../features/f13.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F14](../features/f14.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F15](../features/f15.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F16](../features/f16.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F17](../features/f17.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F18](../features/f18.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F19](../features/f19.md) | partial | Linear buffers and use-after-move rejection are described; full borrow/lifetime soundness unreviewed. | [S1](#source-s1), [S2](#source-s2) |
| [F20](../features/f20.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F21](../features/f21.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F22](../features/f22.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F23](../features/f23.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F24](../features/f24.md) | partial | Documented Z3-backed transfer obligations and model admission; not a whole-program safety or resource theorem. | [S2](#source-s2), [S3](#source-s3) |
| [F25](../features/f25.md) | partial | Device dispatch exists in the description, but spawn-on is sequential; do not classify it as general asynchronous concurrency. | [S2](#source-s2) |
| [F26](../features/f26.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F27](../features/f27.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F28](../features/f28.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F29](../features/f29.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F30](../features/f30.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F31](../features/f31.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F32](../features/f32.md) | partial | Structured placement/traffic diagnostics and inspectable MLIR are documented; incremental-build correctness is not established. | [S2](#source-s2), [S3](#source-s3) |
| [F33](../features/f33.md) | partial | CPU AOT/JIT and accelerator routes documented, with target-specific restrictions and unverified local execution. | [S1](#source-s1), [S2](#source-s2) |
| [F34](../features/f34.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |

## Source S1

[Vx official overview](https://vxlang.org/)

Inspected: Placement types, explicit transfers, declared machines, flat parallel frontend and MLIR determinism claims.

Limits: Read through the browser after web retrieval failed. Author descriptions only; no source audit, timing or hardware execution.

## Source S2

[Vx repository overview and limitations](https://github.com/vx-lang/Vx)

Inspected: README architecture, diagnostics, backend table and current limitations.

Limits: README says spawn-on is sequential and RAII/while are unfinished. These dated claims need a pinned implementation before use as an oracle.

## Source S3

[Vx memory algebra analysis](https://github.com/vx-lang/Vx/blob/main/docs/memory_algebra.md)

Inspected: Sections 1-6: placement/cost separation, capability versus emitted mechanism, missing latency/contention terms, selected transfer-lowering status.

Limits: Selected sections only. Reported hardware measurements were not reproduced. Model admission does not establish actual allocation success, overall performance or complete backend correctness.

## Source S4

[Vx roadmap](https://github.com/vx-lang/Vx/blob/main/ROADMAP.md)

Inspected: Roadmap checklists for topology, checking, compilation, memory, interop and autodiff.

Limits: Some unchecked items overlap functionality advertised in the README. No latest-status resolution or inferred absence; compare exact versions/code before promotion.
