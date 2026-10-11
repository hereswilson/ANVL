# Sun research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/sun.md) · [Research method](../README.md)

State: **partial_review**. Reviewed: 2026-10-05 UTC. Scope: Rolling Sun documentation inspected 2026-10-05; selected design/toolchain/library sections, plus namo_complete's historical migration report naming fda0b191180f (author verification 2026-09-25). Website content is not bound to that compiler revision.

[Source record](../records/sun.json)

## Design

Systems/robotics language aiming for readable ownership, explicit compound moves/allocation and familiar classes. The homepage marks its headline properties as goals, not verified capability claims [S1](#source-s1), [S2](#source-s2), [S8](#source-s8).

## Implementation

Documents an LLVM pipeline, JIT/native output and precompiled code/type bundles. Optional libraries separate matrices/GPU services from ordinary programs; no compiler or application was built in this screening [S1](#source-s1), [S4](#source-s4), [S5](#source-s5), [S6](#source-s6).

## Strengths

Concrete examples for conservative borrowing, exact compiled dependency identity, explicit accelerator transfers and a cohesive toolchain. A real application records upgrade friction and platform failures rather than hiding workarounds [S2](#source-s2), [S4](#source-s4), [S6](#source-s6), [S7](#source-s7).

## Tradeoffs

Conservative borrows can reject useful operations or encourage copying; lifetime relationships return for escaping callbacks. Joining owned threads can block, 8MiB OS-thread stacks have scaling cost, and scoped lifetimes do not prove race/deadlock freedom. Exact artifact identity and bundled native archives create rebuild/version/linker obligations [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S7](#source-s7).

## Worked boundary

Source-derived falsifiers: helper stores a callback beyond its captured owner; a borrowed worker blocks while parent exits; same-name/layout type from another bundle reaches a client; a matrix view outlives its owner or an into operation aliases an input. Expected safety/progress contracts must be frozen before any execution; these are unrun checks, not discovered compiler vulnerabilities [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S5](#source-s5), [S6](#source-s6).

## Alternatives

Keep ANVL's accepted short-lived read/inout contract as ownership control; compare ordinary scoped joins and explicit cancellation/guarded sharing. Compare source builds/cached interfaces with precompiled packages, and ordinary CPU arrays with optional accelerators. No Sun syntax, GC policy, runtime or package format selected [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S6](#source-s6).

## ANVL implications

See research/languages/sun.md for consumer routing: B3/B5/B6 ownership/task cleanup; B9/B7/B10 bundle/target integrity; B2/B7 numerical storage/transfer; B8 and existing LOG/Performance Lab/FORGE path for diagnostics and version-bound application feedback. Preserve accepted decisions and LOG005 priority; no new prerequisite [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S5](#source-s5), [S6](#source-s6), [S7](#source-s7).

## Experiment

At the existing consumer gate freeze outputs/event histories, a conservative baseline and a fault that the oracle must detect. Measure annotation/repair effort and rejected-valid cases; join/lock cancellation and resources; cold/rebuild/ABI costs and substituted bundles; numeric shape/alias/transfer costs. Stop on semantic/security failure or no worthwhile outcome; detailed routes and reopen triggers are in the dossier [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S5](#source-s5), [S6](#source-s6), [S7](#source-s7).

## AI native considerations

Readable conventions, small dependency surfaces and inspectable lowering are hypotheses for lower correct-change cost. Compare version-pinned human/agent tasks under existing approval, counting repair attempts, total tokens, compiler time and review effort. Neither AI application code nor marketing proves agent authoring benefit [S1](#source-s1), [S7](#source-s7), [S8](#source-s8).

## Open questions

Partial documentary review only: full compiler semantics/soundness, scheduler/cancellation/races, ABI/cache integrity, complete library coverage and current performance remain open. Resolve contradictory lifetime/type-annotation/scoped-thread wording against a pinned implementation before using it as a contract. A changed relevant release or activated ANVL consumer triggers a bounded recheck, not repeated blanket surveys [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S7](#source-s7), [S8](#source-s8).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | partial | Bindings, primitive operations and direct functions documented; full evaluation/initialization rules outside the inspected scope. | [S8](#source-s8), [S2](#source-s2) |
| [F02](../features/f02.md) | partial | While and counted-for examples occur in threading/ownership documentation; all loop/exit contracts not reviewed. | [S2](#source-s2), [S3](#source-s3) |
| [F03](../features/f03.md) | partial | Value classes and moved payload enums appear in ownership rules; complete pattern/variant semantics unreviewed. | [S2](#source-s2) |
| [F04](../features/f04.md) | partial | Library Matrix/MatrixView and selected Vec ownership operations documented; not a complete collections inventory. | [S2](#source-s2), [S5](#source-s5) |
| [F05](../features/f05.md) | unknown | Not established in this bounded Sun screening; unknown is not absence. | unverified |
| [F06](../features/f06.md) | partial | Fixed integer/float types listed; advanced arithmetic, numeric safety and accelerator arithmetic equivalence unqualified. | [S8](#source-s8), [S6](#source-s6) |
| [F07](../features/f07.md) | partial | Functions and explicit closure captures described, with owned versus borrowed capture and escape distinctions. | [S2](#source-s2), [S3](#source-s3) |
| [F08](../features/f08.md) | unknown | Not established in this bounded Sun screening; unknown is not absence. | unverified |
| [F09](../features/f09.md) | unknown | Not established in this bounded Sun screening; unknown is not absence. | unverified |
| [F10](../features/f10.md) | partial | Value classes, construction and field replacement described; complete encapsulation/object model unreviewed. | [S2](#source-s2) |
| [F11](../features/f11.md) | partial | Methods and explicit library indexing hooks documented; broader property/extension semantics unreviewed. | [S5](#source-s5), [S8](#source-s8) |
| [F12](../features/f12.md) | unknown | Not established in this bounded Sun screening; unknown is not absence. | unverified |
| [F13](../features/f13.md) | unknown | Not established in this bounded Sun screening; unknown is not absence. | unverified |
| [F14](../features/f14.md) | unknown | Not established in this bounded Sun screening; unknown is not absence. | unverified |
| [F15](../features/f15.md) | partial | Generic Matrix/Shared and callable spawn signatures documented; no solver, specialization or complexity audit. | [S3](#source-s3), [S5](#source-s5) |
| [F16](../features/f16.md) | unknown | Not established in this bounded Sun screening; unknown is not absence. | unverified |
| [F17](../features/f17.md) | unknown | Not established in this bounded Sun screening; unknown is not absence. | unverified |
| [F18](../features/f18.md) | partial | Source manifests, modules and exact bundle-qualified exported identities documented; full module semantics unreviewed. | [S4](#source-s4) |
| [F19](../features/f19.md) | partial | Move ownership and scoped/inferred access with optional named lifetime relationships; conservative exclusions and scalar-owner mutation require independent assessment. | [S2](#source-s2) |
| [F20](../features/f20.md) | partial | Field replacement, deinit, path-dependent drop flags and owned thread/guard cleanup described; all abort/cancellation paths unqualified. | [S2](#source-s2), [S3](#source-s3) |
| [F21](../features/f21.md) | partial | Shared uses an atomic owner count plus a mutex; no general cycles/weak-reference/GC claims. | [S3](#source-s3) |
| [F22](../features/f22.md) | partial | Explicit unsafe pointer/atomic and native-linkage boundaries described, not audited general FFI/ABI/freestanding support. | [S2](#source-s2), [S3](#source-s3), [S1](#source-s1) |
| [F23](../features/f23.md) | unknown | Not established in this bounded Sun screening; unknown is not absence. | unverified |
| [F24](../features/f24.md) | unknown | Not established in this bounded Sun screening; unknown is not absence. | unverified |
| [F25](../features/f25.md) | partial | Owned thread handles join on drop and borrowed captures restrict escape; not general async, cancellation or deadline support. | [S3](#source-s3) |
| [F26](../features/f26.md) | partial | OS threads, Mutex and guarded Shared storage documented; no demonstrated data-race freedom or lightweight-task scaling. | [S3](#source-s3) |
| [F27](../features/f27.md) | unknown | Not established in this bounded Sun screening; unknown is not absence. | unverified |
| [F28](../features/f28.md) | partial | Overview explicitly excludes macros; ordinary constant evaluation is mentioned but no complete staging review. | [S8](#source-s8), [S2](#source-s2) |
| [F29](../features/f29.md) | unknown | Not established in this bounded Sun screening; unknown is not absence. | unverified |
| [F30](../features/f30.md) | unknown | Not established in this bounded Sun screening; unknown is not absence. | unverified |
| [F31](../features/f31.md) | partial | Config-owned dependencies and SHA256-pinned target bundles documented; future Moon manager and full sandbox/offline/reproducibility scope unqualified. | [S4](#source-s4) |
| [F32](../features/f32.md) | partial | Run/build/test, installed LSP and AST/scope/IR inspection documented; cached unchanged builds are not a complete incremental compiler. | [S1](#source-s1) |
| [F33](../features/f33.md) | partial | Documented JIT/native output, target configuration, conditional static linkage and optional CUDA; no local cross-target/hardware execution. | [S1](#source-s1), [S4](#source-s4), [S6](#source-s6) |
| [F34](../features/f34.md) | partial | Human/agent intelligibility is a stated goal, not a measured agent advantage; application feedback offers version-bound counterevidence. | [S1](#source-s1), [S7](#source-s7) |

## Source S1

[Sun introduction and toolchain workflow](https://namo-robotics.github.io/sun/)

Inspected: Introduction, explicit goals disclaimer, JIT/native commands, compiler inspection artifacts, source manifests, target settings, cached builds and bundled-library distribution.

Limits: Rolling documentation read 2026-10-05, recovered through direct public HTTP after web-tool failures. No compiler execution, measured build speed, full platform support or safety claim verified.

## Source S2

[Sun ownership and memory-safety documentation](https://namo-robotics.github.io/sun/memory-safety/)

Inspected: Moves, primitive copies, field replacement and partial moves, scoped borrows, conservative returned-reference input relationships, ref-storing objects, named signature lifetimes and unsafe boundaries.

Limits: Selected sections, not a compiler audit or complete soundness model. Legacy comparison text says explicit lifetimes are never needed, while the named-lifetime section documents them. Scalar-owner writes during borrows differ from Rust-like exclusivity expectations; thread safety needs separate checks.

## Source S3

[Sun threads and shared ownership](https://namo-robotics.github.io/sun/threads/)

Inspected: OS-thread spawn, typed arguments/results, owned handles joining on drop, captured-frame restrictions versus moved arguments, 8MiB stacks, Shared/SharedGuard and mutex/atomic descriptions.

Limits: Documentation only. Scoped lifetime, data-race freedom, cancellation and progress are separate. Introductory all-threads-scoped wording is qualified by later movable capture-free handles; no throughput, deadlock or reclamation test run.

## Source S4

[Sun modules and precompiled Moon libraries](https://namo-robotics.github.io/sun/modules/)

Inspected: Manifest/path-resolution and compilation pipeline; precompiled code/type information, exact bundle identities, version aliases, compiler-format rebuild requirement and beginning of SHA256-pinned target-specific downloaded dependency section.

Limits: Partial page review, not full download/cache/archive validation, package-manager qualification or proof of portable binaries. The proposed safety-critical Moon package manager is not established as shipped.

## Source S5

[Sun matrix library](https://namo-robotics.github.io/sun/matrices/)

Inspected: Matrix allocator/shape API, contiguous storage, indexing, views with shape/strides, library indexing hooks and explicit owner-lifetime requirement.

Limits: Full documentation page, no runtime or bounds/alias audit. A non-owning element view need not allocate zero metadata and lifetime prose is not enforcement evidence.

## Source S6

[Sun optional NVIDIA GPU matrices](https://namo-robotics.github.io/sun/cuda/)

Inspected: Build/platform requirements, optional cuda.moon, explicit upload/allocation/copy APIs, synchronous operations, context retention, allocating versus into arithmetic forms and hardware-test caveats.

Limits: Selected first sections only. NVIDIA libraries/drivers remain external; documented first version excludes static/musl/cross-compiled GPU programs. No hardware run or performance comparison.

## Source S7

[namo_complete language and migration feedback](https://github.com/namo-robotics/namo_complete/blob/main/SUN_FEEDBACK.md)

Inspected: Full report retrieved from raw main: initial b70da5b9a992 observations and fda0b191180f migration verified by its authors on 2026-09-25; borrow-induced copying, checked-access workaround, platform FFI gaps, blocked-pipe tests and macOS linker-version boundary.

Limits: Author-reported application evidence at named builds, not independently reproduced or proof that every issue remains in current Sun. Its exception-era APIs differ from current Result-oriented documentation; do not merge versions.

## Source S8

[Sun language overview](https://namo-robotics.github.io/sun/overview/)

Inspected: Primitive types, binding/declaration forms, explicit arithmetic hooks, no-macro positioning and examples of captures/unsafe/packed classes.

Limits: Overview only, not full grammar or implementation qualification. Prose requiring explicit binding types conflicts with inferred-binding examples; no broad type-inference claim.
