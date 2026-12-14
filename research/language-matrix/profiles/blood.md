# Blood research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/blood.md) · [Research method](../README.md)

State: **partial_review**. Reviewed: 2026-12-14 UTC. Scope: Selected documentation for Kit Langton's Blood (anomalyco/blood), not similarly named projects. Rolling project pages and CLI excerpts: bgrep 0.1.7, bfd 0.1.2, bdu/bjq/bawk 0.1.1. No pinned language release, compiler source review or execution in this pass.

[Source record](../records/blood.json)

## Design

Compare three separate questions: which services a program needs, how it can fail, and which work is safe to skip after an edit [S1](#source-s1), [S8](#source-s8), [S9](#source-s9).

## Implementation

The visible artifacts are tools and selected excerpts. An AWK interpreter recognizes common program shapes; a JSON query planner admits only simple field chains. These are application algorithms, not automatic Blood compiler optimizations [S4](#source-s4), [S5](#source-s5).

## Strengths

The project exposes fallback conditions, output checks and losing cases as well as throughput. These can inform ANVL tests before a compiler is available [S3](#source-s3), [S4](#source-s4), [S5](#source-s5).

## Tradeoffs

A reported parallel filter saved time but nearly quadrupled peak RSS. Tiny invocations can lose on startup. Matching sorted output or a disk total can hide ordering or attribution errors [S4](#source-s4), [S7](#source-s7), [S8](#source-s8).

## Worked boundary

For an object with two occurrences of the same key, reading the first match may give a different answer from the full evaluator. An optional selector can also change which errors are observable. Check both before timing [S5](#source-s5).

## Alternatives

Use the full evaluator as a control plus independent literal answers. Compare selective checks to clean rebuilds and explicit service parameters to typed requirements; no new ANVL semantics implied [S1](#source-s1), [S5](#source-s5), [S8](#source-s8), [S9](#source-s9).

## ANVL implications

Reuse the existing B2/B10 data and native comparisons, B5/B6 resource and failure cases, and B8 incremental edit controls. See research/languages/blood.md. Keep the current checked path until a consumer shows a benefit [S4](#source-s4), [S5](#source-s5), [S6](#source-s6), [S8](#source-s8), [S9](#source-s9).

## Experiment

At the next scan optimization, compare a qualifying scan and a near miss against independent outputs and an unoptimized run. Force an incorrect plan in the test control. Reject mismatches, memory regressions outside budget or gains lost to startup [S4](#source-s4), [S5](#source-s5).

## AI native considerations

On the next incremental compiler comparison, change a callee's required effects without changing its return type. A fast recheck that misses the caller fails. Measure correct edits through acceptance, not the published recheck alone [S1](#source-s1), [S9](#source-s9), [S10](#source-s10).

## Open questions

Recheck at a pinned compiler and library release: ownership rejection examples, refinement handling at boundaries, invalidation keys, self-hosting reproducibility and Wasm host imports. No evidence here of superiority to Rust or ANVL [S1](#source-s1), [S2](#source-s2), [S6](#source-s6), [S9](#source-s9).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Named functions, branches, local mutation and early returns in the planners and vector search. Arithmetic policy unknown. | [S4](#source-s4), [S5](#source-s5), [S6](#source-s6) |
| [F02](../features/f02.md) | language | Condition-controlled repetition and loops with value-bearing exits. No general iterator protocol inferred. | [S4](#source-s4), [S5](#source-s5), [S7](#source-s7) |
| [F03](../features/f03.md) | language | Named record, tuple destructuring and variant matches with payloads; exhaustiveness requirements not shown. | [S5](#source-s5), [S7](#source-s7), [S8](#source-s8) |
| [F04](../features/f04.md) | partial | The path planner pushes keys onto a standard vector. No growth, aliasing or invalidation guarantees established. | [S5](#source-s5) |
| [F05](../features/f05.md) | partial | bfd names std.bytes.find for literal byte searches but pkg/regex for regular expressions. Do not assume both ship in the standard library or have uniform Unicode semantics. | [S4](#source-s4), [S6](#source-s6), [S7](#source-s7) |
| [F06](../features/f06.md) | partial | Fixed-width unsigned operands and vector masks in search; integer overflow and scalar fallback rules not established. | [S6](#source-s6), [S8](#source-s8) |
| [F07](../features/f07.md) | partial | Directory code passes a no-argument callback. Escape and capture rules unknown. | [S7](#source-s7) |
| [F08](../features/f08.md) | unknown | On-demand field splitting in an AWK evaluator does not establish Blood lazy sequences. | [S4](#source-s4) |
| [F09](../features/f09.md) | partial | A tuple result carries two values. No named, default or variadic argument rules inferred. | [S8](#source-s8) |
| [F10](../features/f10.md) | partial | Value semantics are advertised; copying costs and alias rules are unspecified here. | [S1](#source-s1) |
| [F11](../features/f11.md) | partial | Receiver-style calls on vectors and workers; method lookup and extension rules not shown. | [S5](#source-s5), [S7](#source-s7) |
| [F12](../features/f12.md) | partial | A walker parameter is constrained by WalkSink. Its conformance and dispatch model is unclear. | [S8](#source-s8) |
| [F13](../features/f13.md) | unknown | No runtime polymorphism or plugin contract established by a generic constraint. | [S8](#source-s8) |
| [F14](../features/f14.md) | unknown | Inheritance and delegation not established in the inspected excerpts. | unverified |
| [F15](../features/f15.md) | partial | Parameterized types and a bounded generic walker are visible; code sharing and specialization are unverified. | [S5](#source-s5), [S8](#source-s8) |
| [F16](../features/f16.md) | unknown | A payload match does not establish structural typing or general flow refinement. | [S7](#source-s7) |
| [F17](../features/f17.md) | partial | Compile-time bounds refinements and linear OS handles are claimed; proof limits and enforcement unknown. | [S2](#source-s2), [S6](#source-s6) |
| [F18](../features/f18.md) | partial | Private declarations and qualified standard names appear; package and export rules unresolved. | [S5](#source-s5), [S8](#source-s8) |
| [F19](../features/f19.md) | partial | Explicit ownership transfer through a worker loop; borrow and lifetime rules unverified. | [S1](#source-s1), [S7](#source-s7) |
| [F20](../features/f20.md) | partial | The descriptor example requires consumption on every path. This alone does not establish cleanup after a panic. | [S6](#source-s6) |
| [F21](../features/f21.md) | partial | The project describes a runtime without GC. Cycle handling and reclamation costs are open. | [S1](#source-s1) |
| [F22](../features/f22.md) | partial | Relaxed load in a worker and typed OS primitives in a directory walk. No general ABI, memory ordering or unsafe-boundary proof. | [S7](#source-s7), [S8](#source-s8) |
| [F23](../features/f23.md) | partial | Typed absence, success/error alternatives, propagation and a local error handler appear. Panic behavior not derived. | [S5](#source-s5), [S7](#source-s7), [S8](#source-s8) |
| [F24](../features/f24.md) | partial | Services and possible failures are separate declarations. Tests substitute a filesystem; this is not an OS isolation guarantee. | [S1](#source-s1), [S6](#source-s6), [S8](#source-s8) |
| [F25](../features/f25.md) | unknown | Polling a stop flag is not evidence of structured task cancellation. | [S7](#source-s7) |
| [F26](../features/f26.md) | partial | Parallel directory traversal with work stealing, shared stop state and coordinated output; not a race-freedom claim. | [S6](#source-s6), [S7](#source-s7) |
| [F27](../features/f27.md) | unknown | No supervised restart or convergence semantics established. | unverified |
| [F28](../features/f28.md) | unknown | A query planner written in Blood does not demonstrate compile-time metaprogramming. | [S5](#source-s5) |
| [F29](../features/f29.md) | unknown | Running AWK bytecode does not imply reflection or dynamic evaluation of Blood. | [S4](#source-s4) |
| [F30](../features/f30.md) | partial | Named OS and filesystem services and a JSON value API are visible, not a full portability or library contract. | [S5](#source-s5), [S6](#source-s6), [S8](#source-s8) |
| [F31](../features/f31.md) | unknown | Application checksums address one distribution step, not a source dependency resolver or a compiler bootstrap chain. | [S1](#source-s1), [S3](#source-s3) |
| [F32](../features/f32.md) | partial | Project claims selective checks and tests by definition plus profiling tools. Invalidation and timing unverified. | [S1](#source-s1), [S6](#source-s6), [S9](#source-s9) |
| [F33](../features/f33.md) | partial | Native CLI distributions advertised for five target variants; Wasm is a separate target claim without a tested host here. | [S2](#source-s2), [S3](#source-s3) |
| [F34](../features/f34.md) | unknown | The Markdown index still listed bfd 0.1.1 and bdu 0.1.0 when the changelog showed 0.1.2 and 0.1.1. Neither agent-readable pages nor definition hashes guarantee freshness or better task outcomes. | [S3](#source-s3), [S9](#source-s9), [S10](#source-s10) |

## Source S1

[Blood project repository](https://github.com/anomalyco/blood/tree/5a34411bb54248d821159028fedd37de91f726ec)

Inspected: Public tree, compiler publication notice, lexical ownership, service and failure declarations and definition-addressed builds.

Limits: Project statements, not the compiler, standard library or validation of the self-hosting claim.

## Source S2

[Language overview](https://blood-lang.org/)

Inspected: Native and Wasm target, bounds, typed effects and memory claims; links to the five tools.

Limits: Not a specification. A tool's target list cannot establish the language's portability or safety.

## Source S3

[Release history](https://blood-lang.org/changelog.md)

Inspected: December 10–11 tool versions, Windows path handling, nested input fixes and packaging.

Limits: Application releases, not a version of the language. Earlier benchmarks and later fixes are not the same build.

## Source S4

[bawk: execution plans and limits](https://blood-lang.org/bawk)

Inspected: Fast-plan excerpt, VM fallback, lazy fields, compatibility, memory and startup notes.

Limits: AWK facilities are not Blood language constructs. Timings and equivalence are author reports.

## Source S5

[bjq: selecting a field path](https://blood-lang.org/bjq)

Inspected: FastPath and planner excerpt, duplicate keys, optional steps, input limits and buffering.

Limits: Partial program; headline timing uses 0.1.0 and selected inputs, not the displayed 0.1.1 release.

## Source S6

[bgrep: prefilter and ordering](https://blood-lang.org/bgrep)

Inspected: Vector tail loop, linear descriptor, test providers, bounded output ordering and profiler description.

Limits: No compiler proof inspected. Search table uses 0.1.5; the 0.1.7 release fixes a Windows Unicode failure.

## Source S7

[bfd: directory workers](https://blood-lang.org/bfd)

Inspected: Work-stealing loop excerpt, transfer, relaxed stop check, output and file matching.

Limits: Omitted branches; not an atomic memory model or cancellation guarantee. Sorted parity hides order.

## Source S8

[bdu: directory metadata](https://blood-lang.org/bdu)

Inspected: Typed OS boundary, constrained function, tuple result, error handling and hard-link accounting.

Limits: Excerpts only. Equal aggregate sizes need not imply equal per-directory results.

## Source S9

[Blood project Markdown overview](https://blood-lang.org/index.md)

Inspected: One hash per definition and advertised single-edit recheck latency.

Limits: No reproducible graph, invalidation contract, cold cost or missed-dependency control in this overview.

## Source S10

[Blood documentation index](https://blood-lang.org/llms.txt)

Inspected: Agent-readable links, versions and update feed.

Limits: Discoverability only; not evidence of a semantic edit protocol or measured agent benefit.
