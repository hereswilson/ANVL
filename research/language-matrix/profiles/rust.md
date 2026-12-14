# Rust research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/rust.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling stable Reference and std page identified 1.99.0; earlier executed Rust 1.96.0 probes inherited, not conflated. 2026-10-12 check: 1.99.0 (2026-10-01) confirmed current stable; F03 and F09 notes updated for 1.95 if-let guards and 1.99 C-variadic definitions; other cells unchanged; no execution.

[Source record](../records/rust.json)

## Design

Ownership, trait-constrained abstraction and explicit error values divide correctness obligations between language and libraries [S1](#source-s1), [S2](#source-s2), [S4](#source-s4). ANVL bootstrap choice does not transfer Rust guarantees to ANVL.

## Implementation

Red-green queries reuse unchanged compiler facts with stable identities [S7](#source-s7). Rustc's dependency DAG is not automatically a solution to ANVL recursive analysis; prior experiments remain inherited [S12](#source-s12).

## Strengths

Capture/call traits, generic boundaries and library containers expose useful semantic structure with controlled access [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S4](#source-s4).

## Tradeoffs

Dyn compatibility and capture precision add API constraints; specialized code/build costs, unsafe dependencies and retained cycles remain separate concerns [S2](#source-s2), [S3](#source-s3), [S5](#source-s5), [S6](#source-s6).

## Worked boundary

Worked case: a move closure can still implement Fn when its body only reads captures; FnOnce is permission to consume, not an exactly-once invocation guarantee [S1](#source-s1). A two-Rc strong cycle can retain memory while remaining memory-safe [S6](#source-s6). A procedural macro can read files with compiler authority; memory-safe Rust source does not make its build hermetic. Missing build-script input declarations can leave stale generated output [S13](#source-s13), [S14](#source-s14).

## Alternatives

Compare ANVL scoped explicit-state callbacks with escaping captures; compare worklist analysis with demand queries and copied codecs with foreign borrowed views [S12](#source-s12).

## ANVL implications

B3/B4/B5/B6 own callable/type/resource lessons; B7 owns native boundaries; B8/B9 own semantic identity and reproducibility. F07/F12/F19/F20/F22/F34 changes require their existing consumer gates [S12](#source-s12).

## Experiment

Reuse dated Rust 1.96 witnesses without recounting them. Next B3/B5 consumer compares semantic equivalence, rejected misuse, retained bytes, repair effort and runtime; B8 uses fresh-snapshot and stale-query negatives [S12](#source-s12).

## AI native considerations

Precise machine-accessible obligations and invalidation are promising inputs, not evidence of model productivity. P02/P09 must measure secure verified task outcomes with independent review [S7](#source-s7), [S12](#source-s12). B8 must distinguish compiler-checked edits from build-script/macro execution, and include declared build inputs in context identity [S13](#source-s13), [S14](#source-s14).

## Open questions

Documentation covers the scoped type, memory, library, staging and build boundaries. Cross-model repair success, complete debugger support and durable recovery remain consumer-specific questions; no additional Rust execution occurred [S12](#source-s12), [S13](#source-s13), [S14](#source-s14), [S15](#source-s15).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, arithmetic, branching and functions illustrated. | [S1](#source-s1), [S10](#source-s10) |
| [F02](../features/f02.md) | language | loop/while/for, break and continue. | [S10](#source-s10) |
| [F03](../features/f03.md) | language | Structs/enums/tuples and binding-aware patterns; if-let match guards since 1.95. | [S15](#source-s15), [S16](#source-s16) |
| [F04](../features/f04.md) | library | Arrays/slices, Vec, maps and sets. | [S4](#source-s4) |
| [F05](../features/f05.md) | partial | UTF-8 text/bytes/formatting; regex requires separate library. | [S4](#source-s4) |
| [F06](../features/f06.md) | partial | Fixed scalars and architecture intrinsics; big/decimal external. | [S4](#source-s4) |
| [F07](../features/f07.md) | language | Closures with explicit call-trait and capture rules. | [S1](#source-s1) |
| [F08](../features/f08.md) | library | Lazy iterator abstraction; generator syntax not inferred. | [S4](#source-s4) |
| [F09](../features/f09.md) | partial | C variadics (calls; C-ABI definitions stable since 1.99); named/default ordinary calls unestablished. | [S2](#source-s2), [S5](#source-s5), [S16](#source-s16) |
| [F10](../features/f10.md) | language | Module/type encapsulation and composition. | [S9](#source-s9), [S12](#source-s12) |
| [F11](../features/f11.md) | partial | Trait/inherent methods; no general property syntax established. | [S2](#source-s2) |
| [F12](../features/f12.md) | language | Traits and constrained generic APIs. | [S2](#source-s2), [S3](#source-s3) |
| [F13](../features/f13.md) | partial | dyn-compatible traits; plugins need ABI/lifetime contract. | [S2](#source-s2), [S5](#source-s5) |
| [F14](../features/f14.md) | partial | Supertraits/default methods, not class inheritance. | [S2](#source-s2) |
| [F15](../features/f15.md) | language | Type/lifetime/const generics and bounded inference. | [S3](#source-s3) |
| [F16](../features/f16.md) | partial | Option and enum patterns; structural subtyping unestablished. | [S4](#source-s4), [S12](#source-s12) |
| [F17](../features/f17.md) | partial | Associated types/const generics; full dependent types unestablished. | [S2](#source-s2), [S3](#source-s3) |
| [F18](../features/f18.md) | language | Modules and source abstraction boundaries. | [S9](#source-s9) |
| [F19](../features/f19.md) | language | Ownership/borrows govern captures and scoped views. | [S1](#source-s1), [S5](#source-s5) |
| [F20](../features/f20.md) | language | Drop scopes; abort/forget prevent universal cleanup guarantee. | [S8](#source-s8) |
| [F21](../features/f21.md) | partial | Rc/Arc/Weak shared ownership; strong cycles can leak. | [S4](#source-s4), [S6](#source-s6) |
| [F22](../features/f22.md) | partial | Unsafe FFI/layout/atomics; freestanding target requires qualification. | [S4](#source-s4), [S5](#source-s5) |
| [F23](../features/f23.md) | library | Option/Result and error APIs; panic differs from recovery. | [S4](#source-s4), [S8](#source-s8) |
| [F24](../features/f24.md) | partial | Safety/trait obligations; general effects/authority not established. | [S2](#source-s2), [S5](#source-s5) |
| [F25](../features/f25.md) | partial | Async capture/Future; executor and cancellation policies separate. | [S1](#source-s1), [S4](#source-s4) |
| [F26](../features/f26.md) | library | Threads, channels, locks and atomics. | [S4](#source-s4) |
| [F27](../features/f27.md) | partial | The external ractor-supervisor crate offers restart strategies with limits. This is not a Rust standard-library supervision or durable replay guarantee. | [S17](#source-s17) |
| [F28](../features/f28.md) | language | Declarative/procedural macros; compile-time host authority remains. | [S13](#source-s13), [S14](#source-s14) |
| [F29](../features/f29.md) | partial | Any/metadata facilities, not complete runtime reflection. | [S4](#source-s4) |
| [F30](../features/f30.md) | partial | Files/network/process/time; database/crypto not full std suite. | [S4](#source-s4) |
| [F31](../features/f31.md) | tooling | Cargo dependency/publishing/workspace workflows. | [S11](#source-s11) |
| [F32](../features/f32.md) | partial | Compiler queries and Cargo workflow; full debugger/REPL unreviewed. | [S7](#source-s7), [S11](#source-s11) |
| [F33](../features/f33.md) | partial | Native/host boundaries; target support remains platform-scoped. | [S5](#source-s5) |
| [F34](../features/f34.md) | partial | Structured compiler facts can support tools; secure AI workflow unproved. | [S7](#source-s7), [S12](#source-s12) |

## Source S1

[Closure types](https://doc.rust-lang.org/reference/types/closure.html)

Inspected: Capture precision, call traits, async capture and drop interactions.

Limits: Selected language rules.

## Source S2

[Traits](https://doc.rust-lang.org/reference/items/traits.html)

Inspected: Associated items, supertraits and dyn-compatibility restrictions.

Limits: Not behavioral-law verification.

## Source S3

[Generics](https://doc.rust-lang.org/reference/items/generics.html)

Inspected: Type/lifetime/const parameters and restrictions.

Limits: No compile-size benchmark.

## Source S4

[Standard library tour](https://doc.rust-lang.org/std/index.html)

Inspected: Collections, text, I/O, threads, synchronization and initialization limits.

Limits: Library availability not all application packages.

## Source S5

[FFI](https://doc.rust-lang.org/nomicon/ffi.html)

Inspected: Callbacks, retained pointers, layout and unwinding obligations.

Limits: Unsafe boundary remains trusted.

## Source S6

[Reference cycles](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html)

Inspected: Strong-cycle leak and Weak alternative.

Limits: Memory safety not leak freedom.

## Source S7

[Incremental compiler queries](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation-in-detail.html)

Inspected: Red-green invalidation and stable identity design.

Limits: Not a complete rustc audit.

## Source S8

[Destructors](https://doc.rust-lang.org/reference/destructors.html)

Inspected: Drop scopes, partial initialization and non-guaranteed destruction.

Limits: Not resource rollback.

## Source S9

[Modules](https://doc.rust-lang.org/reference/items/modules.html)

Inspected: Module declarations and source organization.

Limits: Package management separate.

## Source S10

[Loop expressions](https://doc.rust-lang.org/reference/expressions/loop-expr.html)

Inspected: Loop/while/for and break semantics.

Limits: Not general generator implementation.

## Source S11

[Cargo guide](https://doc.rust-lang.org/cargo/guide/index.html)

Inspected: Dependency/publishing/workspace guide routes.

Limits: No dependency-security audit.

## Source S12

[Inherited Rust screening](../../languages/rust.md)

Inspected: Earlier callable, abstraction, memory, boundary and tooling probes.

Limits: Dated scoped executions, not rerun.

## Source S13

[Procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html)

Inspected: Token-stream interfaces, hygiene and compiler-equivalent file/resource authority.

Limits: Not a sandbox; compile-time termination not guaranteed.

## Source S14

[Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html)

Inspected: Generated outputs, rerun-if-changed/env, mtime invalidation and native links.

Limits: A declared dependency set is not automatically complete.

## Source S15

[Patterns](https://doc.rust-lang.org/reference/patterns.html)

Inspected: Destructuring, refutability, binding modes and move/reference interactions.

Limits: Targeted rules, not an exhaustiveness algorithm proof.

## Source S16

[Rust 1.95.0-1.99.0 release announcements](https://blog.rust-lang.org/releases/)

Inspected: Read 2026-10-12: release index (1.99.0 dated 2026-10-01 is newest) and the 1.95.0-1.99.0 posts: if-let guards and cfg_select! (1.95), Range types (1.96), no language changes in 1.97/1.98, C-variadic definitions (1.99).

Limits: Announcements summarize stabilizations; normative rules remain the Reference/std pages. No execution.

## Source S17

[Ractor configured supervision policies](https://docs.rs/ractor-supervisor/latest/ractor_supervisor/)

Inspected: Reused D158 from the detailed review; not a new release check. ractor-supervisor 0.2.0: static/dynamic/task supervisors, OneForOne/OneForAll/RestForOne, restart modes, max_restarts/max_window meltdown and named spawn requirements.

Limits: Provider policy; meltdown is abnormal shutdown, not recovery from arbitrary corrupted persistent state.
