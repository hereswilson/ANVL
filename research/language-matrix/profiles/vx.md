# Vx research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/vx.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-12-14 UTC. Scope: Oct 5 and Oct 12 rolling S1-S18 findings retained where not superseded. Dec 14 UTC documentary review: Nov 13 report (v0.0.4), v0.0.6 release notes and Vx source b6742579c91d394e434c0f532d1858e8ae7bce90 (README v0.0.7; not a tag or binary check). No execution.

[Source record](../records/vx.json)

## Design

Treat residency and execution location as checked program properties, with explicit movement and external machine descriptions [S1](#source-s1), [S3](#source-s3).

## Implementation

Rust frontend and MLIR/LLVM; source confirms while, Drop and Enzyme wrapper integration. Default solver written in Vx; VX_SOLVER=both uses Z3 and warns on disagreement, not consensus [S19](#source-s19), [S21](#source-s21), [S28](#source-s28), [S29](#source-s29), [S34](#source-s34), [S35](#source-s35).

## Strengths

The memory analysis records failed assumptions and separates machine capability, chosen lowering and derived traffic/cost. This is useful counterevidence, not just a feature list [S3](#source-s3).

## Tradeoffs

Static placement adds model maintenance and annotation/checking cost. Missing startup latency and contention can invalidate performance estimates; source-level guarantees still depend on lowering and hardware [S3](#source-s3).

## Worked boundary

Proposed falsifiers: inaccessible-device read, absent transfer path, capacity exceeded, stale machine declaration and a lowering that omits synchronization. Independent transfer/event traces and real hardware obligations must remain separate [S1](#source-s1), [S3](#source-s3).

## Alternatives

Compare ordinary CPU storage and explicit host APIs before topology types; compare the current compiler layout with a flat arena/index representation only after profiling. No backend or memory-family replacement selected [S1](#source-s1), [S3](#source-s3).

## ANVL implications

research/languages/vx.md routes frontend and proof checks to B8/B10, placement checks to B2/B5/B6/B7 and interface omission controls to B8/B9. Reuse existing consumers; no implementation prerequisite [S3](#source-s3), [S27](#source-s27), [S43](#source-s43), [S46](#source-s46).

## Experiment

Unrun proposals: unchanged-semantics frontend comparison with compile time/RSS and deterministic outputs; small transfer/capacity model with independent traces, hostile metadata and runtime checks. Include serial control and amortization costs; stop on safety failure or no useful total benefit [S1](#source-s1), [S3](#source-s3). Before eliminating a contract check, mutate the value after establishing its fact. A stale proof must not turn a failing check into success [S27](#source-s27), [S28](#source-s28).

## AI native considerations

B8: compare ordinary diagnostics against revision-bound results under equal edit and token budgets. Force analysis failure after a bad edit; an empty IDE list must never count as admission. Measure correct repairs, stale accepts, retries and latency. No comparative study or agent advantage established [S45](#source-s45), [S46](#source-s46).

## Open questions

Scoped review only. Dynamic trait dispatch, inheritance, reflection, durable recovery and AI productivity remain unestablished. Recheck on concrete syntax, an implemented recovery contract or comparable trials. Lean checks a model, not compiler correctness [S8](#source-s8), [S23](#source-s23), [S30](#source-s30), [S36](#source-s36), [S41](#source-s41), [S42](#source-s42), [S46](#source-s46).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | let (immutable) and let mut bindings, typed top-level const, if as an expression, fn with mandatory parameter/return types, early return and a bare final expression; shadowing and evaluation order are not documented. | [S5](#source-s5), [S6](#source-s6) |
| [F02](../features/f02.md) | language | loop, while, break/continue and for over ranges or iterators. The December status and semaphore implementation agree on while, superseding October's conflict. | [S6](#source-s6), [S19](#source-s19), [S21](#source-s21) |
| [F03](../features/f03.md) | language | Structs, tuples, enums and nested patterns. E3020 requires enum variant coverage or a wildcard even in statement position; other scrutinees need a fallback in value position. Recursive data needs indirection. | [S5](#source-s5), [S6](#source-s6), [S7](#source-s7), [S39](#source-s39) |
| [F04](../features/f04.md) | language | Array literals are shaped Tensor<T, [dims]> values (? for run-time dimensions, reshape without copy), plus std Vec, HashMap and HashSet; index bounds behaviour and sorting/searching APIs are not documented. | [S1](#source-s1), [S5](#source-s5), [S13](#source-s13) |
| [F05](../features/f05.md) | partial | std::string String is listed and core::fmt formats integers with width/fill/alignment; encoding, slicing and text operations are not documented in the inspected pages. | [S13](#source-s13), [S16](#source-s16) |
| [F06](../features/f06.md) | language | i8-i64, u8-u64, f16/f32/f64 with no implicit conversions (explicit as) and correctly rounded core::libm functions including f16/bf16 variants; run-time overflow behaviour is not documented. | [S5](#source-s5), [S13](#source-s13) |
| [F07](../features/f07.md) | language | Named function pointers and closures are distinct. Captures copy scalar reads, borrow aggregate reads or mutably borrow updates; moving a struct restricts repeat calls. Only closures without captured locals can be returned. | [S37](#source-s37), [S38](#source-s38) |
| [F08](../features/f08.md) | library | core::iter Iterator/IntoIterator/DoubleEndedIterator with map, filter, fold, zip, enumerate and collect adaptors; for walks any Iterator; Range is i64-only. | [S6](#source-s6), [S13](#source-s13) |
| [F09](../features/f09.md) | partial | Tuples carry multiple results (divmod example); named, default and variadic Vx parameters are not documented. | [S5](#source-s5) |
| [F10](../features/f10.md) | partial | Structs with impl methods, associated functions and single-owner Box. The API comparison counts types without visibility levels; field hiding and general opaque types remain unverified. | [S5](#source-s5), [S7](#source-s7), [S33](#source-s33) |
| [F11](../features/f11.md) | language | Explicit self receivers and associated functions. Implement core::ops traits such as Add for user-defined arithmetic; equality uses PartialEq. | [S5](#source-s5), [S7](#source-s7), [S40](#source-s40) |
| [F12](../features/f12.md) | language | Traits with required and default methods, impl Trait for Type, inline bounds combined with +, most-specific impl selection; no supertraits yet. | [S8](#source-s8), [S13](#source-s13) |
| [F13](../features/f13.md) | partial | Generic dispatch specializes statically. Named function pointers can be passed and called indirectly, but the generic chapter’s opt-in aside does not establish dynamic trait objects. Device dispatch uses a separate library. | [S8](#source-s8), [S36](#source-s36), [S37](#source-s37), [S47](#source-s47) |
| [F14](../features/f14.md) | unknown | The pinned parser and Program represent structs, traits and impls. Copying a default method into an impl is not class inheritance; no base-class relation established. | [S13](#source-s13), [S41](#source-s41), [S42](#source-s42) |
| [F15](../features/f15.md) | language | Generic structs, enums, impls and functions, trait bounds, const generic parameters, associated-type bindings and monomorphization. | [S5](#source-s5), [S8](#source-s8) |
| [F16](../features/f16.md) | partial | Placement-qualified types make the same tensor in different memory spaces distinct types; Option for absence. Structural, union and flow-narrowing typing are not documented. | [S1](#source-s1), [S12](#source-s12), [S13](#source-s13) |
| [F17](../features/f17.md) | partial | Associated types, const generics and linear values that must be consumed exactly once; dependent types are an unchecked roadmap item and GADT/higher-kinded features are not documented. | [S4](#source-s4), [S7](#source-s7), [S8](#source-s8), [S16](#source-s16) |
| [F18](../features/f18.md) | language | One file per module. Functions default to file-private; pkg and pub widen visibility. Explicit package paths and version-coupled .vxlib interfaces. | [S5](#source-s5), [S14](#source-s14), [S31](#source-s31), [S33](#source-s33) |
| [F19](../features/f19.md) | language | Moves with E4001, any number of & or one &mut borrow, region/variance tracking so borrows cannot outlive referents (E4005), and linear values that cannot be silently dropped; raw pointers opt out. | [S1](#source-s1), [S2](#source-s2), [S7](#source-s7), [S16](#source-s16) |
| [F20](../features/f20.md) | language | Drop hooks run at block exit before fields; memory-only values may drop at last use. Permit implements Drop. Task cancellation is masked during cleanup, with bounded channel waits. | [S20](#source-s20), [S21](#source-s21), [S22](#source-s22) |
| [F21](../features/f21.md) | library | No tracing GC is claimed. Opt-in Arc shares ownership; the final drop releases the value. No mandatory reference counting. | [S7](#source-s7), [S22](#source-s22) |
| [F22](../features/f22.md) | language | *const/*mut raw pointers outside borrow checking, unsafe blocks and unsafe fn types, extern "C" blocks (unsafe by default, opt-in safe) and std::libc bindings; exporting a C ABI is an unchecked roadmap item. | [S4](#source-s4), [S11](#source-s11), [S13](#source-s13) |
| [F23](../features/f23.md) | library | Option and Result, expect and aborting panic; language-level ? propagates Result with the same error type, not Option. | [S5](#source-s5), [S13](#source-s13), [S25](#source-s25) |
| [F24](../features/f24.md) | partial | Contracts and loop facts go to a solver written in Vx by default, not necessarily Z3. Struct invariants restrict external mutation but the declaring module still owes preservation. Root conveys safe API rights, not an OS sandbox. | [S26](#source-s26), [S28](#source-s28), [S29](#source-s29), [S31](#source-s31), [S32](#source-s32) |
| [F25](../features/f25.md) | language | Scoped tasks join at block exit; fallible tasks require handling, with cooperative cancellation. Device spawn on is a separate statement without source-level futures. | [S22](#source-s22), [S24](#source-s24) |
| [F26](../features/f26.md) | language | Checked task captures, atomic orders, standard channels, select, mutexes and semaphores. Source-level race rules and model results are not backend qualification. | [S20](#source-s20), [S21](#source-s21), [S22](#source-s22), [S23](#source-s23), [S30](#source-s30) |
| [F27](../features/f27.md) | unknown | Host stops on detected worker loss but can wait on a live, stuck worker. Cancellation or stopping is not demonstrated supervision, restart or durable recovery. | [S22](#source-s22), [S23](#source-s23) |
| [F28](../features/f28.md) | partial | comptime, branch pruning and item macros. The parser rejects #[derive(...)]; field-based Send/Sync derivation is a narrower, compiler-provided mechanism. | [S9](#source-s9), [S17](#source-s17), [S39](#source-s39), [S41](#source-s41), [S42](#source-s42) |
| [F29](../features/f29.md) | unknown | The parser explicitly rejects #[...] item attributes. Runtime reflection and dynamic evaluation remain unverified; serialized compiler interfaces do not imply either. | [S41](#source-s41), [S44](#source-s44) |
| [F30](../features/f30.md) | library | Root-based files, network and process APIs, command-line words, monotonic time and seeded randomness. Unsafe file APIs need not take Files. | [S13](#source-s13), [S31](#source-s31), [S32](#source-s32) |
| [F31](../features/f31.md) | absent | The pinned README says no package manager. --package maps a name to a directory. A .vxlib format version is not a lockfile or a publisher identity. | [S19](#source-s19), [S33](#source-s33), [S44](#source-s44) |
| [F32](../features/f32.md) | tooling | Versioned admission JSON and trusted-code audits, formatter, LSP and interface diff. Empty editor diagnostics are not a verdict. Opaque library bodies and changes to generic bounds escape these source or interface checks. | [S14](#source-s14), [S15](#source-s15), [S33](#source-s33), [S43](#source-s43), [S45](#source-s45), [S46](#source-s46) |
| [F33](../features/f33.md) | tooling | vxc defaults to JIT and emits native objects through MLIR/LLVM; NVIDIA PTX and Apple CoreML routes and remote workers are documented with what has run; prebuilt toolchains only for macOS Apple Silicon and Linux x86_64. Native linking may still require runtime and dispatch libraries. | [S1](#source-s1), [S2](#source-s2), [S14](#source-s14), [S16](#source-s16), [S47](#source-s47) |
| [F34](../features/f34.md) | unknown | A CLI verdict, a partial API comparison and editor analysis are distinct. None demonstrates a revision-bound agent workflow or better repairs. | [S33](#source-s33), [S43](#source-s43), [S45](#source-s45), [S46](#source-s46) |

## Source S1

[Vx official overview](https://vxlang.org/)

Inspected: Placement types, explicit transfers, declared machines, flat parallel frontend and MLIR determinism claims.

Limits: Read through the browser after web retrieval failed. Author descriptions only; no source audit, timing or hardware execution. Re-read 2026-10-12: placement types, explicit transfer, machine files, flat 256-bit identifiers and frontend MLIR determinism claims still present.

## Source S2

[Vx repository overview and limitations](https://github.com/vx-lang/Vx)

Inspected: README architecture, diagnostics, backend table and current limitations.

Limits: README says spawn-on is sequential and RAII/while are unfinished. These dated claims need a pinned implementation before use as an oracle. 2026-10-12: raw main README shows a v0.0.3 badge and a status table ('while' loops in development, 'spawn on' sequential by design, core modules working with package manager in progress, RAII destructors in development); a GitHub-rendered copy read the same day showed different wording (v0.0.1, 'There is no while loop', 'Vec has no destructor; free() is manual') and could not be re-fetched (HTTP 429), so README wording is treated as unstable.

## Source S3

[Vx memory algebra analysis](https://github.com/vx-lang/Vx/blob/main/docs/memory_algebra.md)

Inspected: Sections 1-6: placement/cost separation, capability versus emitted mechanism, missing latency/contention terms, selected transfer-lowering status.

Limits: Selected sections only. Reported hardware measurements were not reproduced. Model admission does not establish actual allocation success, overall performance or complete backend correctness. Re-read 2026-10-12: capability/choice/derived-cost split, the unemitted cp.async failure and missing alpha/contention terms confirmed.

## Source S4

[Vx roadmap](https://github.com/vx-lang/Vx/blob/main/ROADMAP.md)

Inspected: Roadmap checklists for topology, checking, compilation, memory, interop and autodiff.

Limits: Some unchecked items overlap functionality advertised in the README. No latest-status resolution or inferred absence; compare exact versions/code before promotion. Re-read 2026-10-12: autodiff items remain unchecked although the book documents Enzyme-based grad/vjp/jvp; traits are 'purely static dispatch'; C-ABI export unchecked.

## Source S5

[Vx Book: A tour of Vx](https://vxlang.org/docs/tour.html)

Inspected: let/let mut/const, integer and float types, no implicit conversions, fn signatures, if expressions, while/for/loop, structs and impl methods, tuples, enums, match, tensors and Vec, std collections list, panic/abort/expect, modules and imports, raw pointers and extern "C", if comptime.

Limits: Vx Book page read 2026-10-12 through a summarizing fetch; rolling site not bound to a tagged compiler; no execution.

## Source S6

[Vx Book: Control flow](https://vxlang.org/docs/control-flow.html)

Inspected: if/else with mandatory braces, loop/break/continue, while as loop shorthand, half-open for ranges and Iterator, ordered match arms, loop invariant clauses, no if let/while let.

Limits: Vx Book page read 2026-10-12 through a summarizing fetch; rolling site not bound to a tagged compiler; no execution.

## Source S7

[Vx Book: Ownership and borrowing](https://vxlang.org/docs/ownership.html)

Inspected: No GC or mandatory reference counting, moves and E4001, & and &mut exclusivity, regions/variance, E4005 escapes, linear values, Drop order, core::mem, Box for recursive types, unfinished automatic freeing and view type.

Limits: Vx Book page read 2026-10-12 through a summarizing fetch; rolling site not bound to a tagged compiler; no execution.

## Source S8

[Vx Book: Generics and traits](https://vxlang.org/docs/generics.html)

Inspected: Generic structs/enums/impls, most-specific impl selection, traits with default bodies, inline bounds, associated-type bindings, const generics, monomorphization with opt-in dynamic dispatch.

Limits: Vx Book page read 2026-10-12 through a summarizing fetch; rolling site not bound to a tagged compiler; no execution.

## Source S9

[Vx Book: Compile-time evaluation](https://vxlang.org/docs/comptime.html)

Inspected: comptime blocks and restrictions, comptime closures, if comptime pruning, scalar-only compile-time arrays, evaluation failure as an error.

Limits: Vx Book page read 2026-10-12 through a summarizing fetch; rolling site not bound to a tagged compiler; no execution.

## Source S10

[Vx Book: Contracts and verification](https://vxlang.org/docs/contracts.html)

Inspected: requires/ensures and loop invariants proved per function with z3, E8xxx diagnostics, ignored conditions such as division, run-time assert, Verified<T>, open prover gaps (Vx#1352, #1353).

Limits: Vx Book page read 2026-10-12 through a summarizing fetch; rolling site not bound to a tagged compiler; no execution.

## Source S11

[Vx Book: Unsafe and FFI](https://vxlang.org/docs/unsafe-and-ffi.html)

Inspected: *const/*mut raw pointers outside borrow checking, unsafe blocks and unsafe fn types, extern "C" blocks unsafe by default with opt-in safe, placement not overridden by unsafe.

Limits: Vx Book page read 2026-10-12 through a summarizing fetch; rolling site not bound to a tagged compiler; no execution.

## Source S12

[Vx Book: Topologies and memory](https://vxlang.org/docs/heterogeneous.html)

Inspected: Memory/Topology declarations, Pinned types, explicit transfer, reachability and capacity admission, spawn on as a statement with no Future or await, E6001 host calls from device regions.

Limits: Vx Book page read 2026-10-12 through a summarizing fetch; rolling site not bound to a tagged compiler; no execution.

## Source S13

[Vx Book: Standard library reference](https://vxlang.org/docs/stdlib-reference.html)

Inspected: core modules (cmp, clone, convert, default, hash, fmt, iter traits and adaptors, libm) and the std module list (alloc, box, fs, googletest, hash_map, hash_set, io, libc, mmap, net, rand, simd, string, tensor, time, vec); noted gaps such as no supertraits and closure literals that cannot return void.

Limits: Vx Book page read 2026-10-12 through a summarizing fetch; rolling site not bound to a tagged compiler; no execution.

## Source S14

[Vx Book: The compiler](https://vxlang.org/docs/tooling.html)

Inspected: vxc actions (default run-jit, -c, --emit-mlir/--emit-llvm, --emit-interface/--link-interface), --machine/--host, versioned --diagnostics-json admission records, --verify-seams, vx-format, vx-analyzer, vx-opt, cargo vx-bench, .vxlib version coupling and placeholder packages.

Limits: Vx Book page read 2026-10-12 through a summarizing fetch; rolling site not bound to a tagged compiler; no execution.

## Source S15

[Vx Book: Editor support](https://vxlang.org/docs/editors.html)

Inspected: vx-analyzer speaks LSP, VS Code extension built from source, Neovim example, vx-format with no configuration.

Limits: Vx Book page read 2026-10-12 through a summarizing fetch; rolling site not bound to a tagged compiler; no execution.

## Source S16

[Vx Book print view](https://vxlang.org/docs/print.html)

Inspected: Chapter list; install (macOS Apple Silicon and Linux x86_64 glibc 2.35+, LLVM 22, VX_VERSION pin example v0.0.3), first program, linear types, autodiff via Enzyme, machine files and capacity admission; page truncated in the NUMA chapter.

Limits: Vx Book page read 2026-10-12 through a summarizing fetch; rolling site not bound to a tagged compiler; no execution.

## Source S17

[Vx GitHub releases](https://github.com/vx-lang/Vx/releases)

Inspected: v0.0.2 (24493283, 21 Sep; integer operators, trait default bodies, macro_rules in item position, multiple bounds, Copy marker trait, Iterator trait, rand module, -j N parallel compilation; LLVM 22 and z3 requirements) and v0.0.1 (a451364, 10 Sep).

Limits: Release notes are author changelogs; the page did not show years; no binaries run.

## Source S18

[Vx Book introduction](https://vxlang.org/docs/)

Inspected: Chapter index and status statement that Vx is young, under active development, with the language, type checker and MLIR pipeline 'all still moving'.

Limits: Vx Book page read 2026-10-12 through a summarizing fetch; rolling site not bound to a tagged compiler; no execution.

## Source S19

[Vx project status](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/README.md)

Inspected: v0.0.7 label, while, Enzyme, package manager not built and architecture.

Limits: Source snapshot, not necessarily the latest release or proof of stability.

## Source S20

[Vx language semantics](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/docs/lang/semantics.md)

Inspected: Sections 2.4-2.6: data races, atomic orders, last use, Drop order and moved parts.

Limits: Language rules, not proof both code generators follow them.

## Source S21

[Vx semaphore implementation](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/stdlib/std/sync/semaphore.vx)

Inspected: while loops, SeqCst waits and updates; impl Drop for Permit returns a permit.

Limits: Library source is not a fairness proof or an executed cleanup test.

## Source S22

[Vx Book: tasks](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/www/book/src/tasks.md)

Inspected: Scoped spawn, failure joins, cancellation and drop limits, channels, select, mutex, Arc, race detection, no async.

Limits: Task rules are not a general termination or supervision guarantee.

## Source S23

[Vx Book: guarantees](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/www/book/src/guarantees.md)

Inspected: Safe subset, scheduler assumptions and host/worker failures, including live but stuck workers.

Limits: Project-reported models and tests; network failures are not all covered.

## Source S24

[Vx device dispatch](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/docs/spawn_on.md)

Inspected: Statement semantics, synchronization at observable use and rejection of source-level futures.

Limits: Backend overlap depends on the device and implementation.

## Source S25

[Vx Book: errors](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/www/book/src/errors.md)

Inspected: Result propagation, E3063, explicit conversion, map_err issue.

Limits: Book caveat, not a reproduced compiler bug.

## Source S26

[Vx Book: contracts](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/www/book/src/contracts.md)

Inspected: Loop entry, back edges and breaks; module responsibilities for struct invariants.

Limits: Declaring a type invariant is not proof it is preserved.

## Source S27

[What compiling against z3 taught us about trusting provers](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/www/blog/what-compiling-against-z3-taught-us-about-trusting-provers.html)

Inspected: Nov 13, vxc 0.0.4 and Z3 4.15.4: missing solver, malformed queries, stale facts and repeated process starts.

Limits: Author retrospective, not current defect prevalence or independent timing.

## Source S28

[Vx solver and answer checking](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/docs/solver/README.md)

Inspected: Bit-vector and integer queries, evidence checks, per-worker caching, differential mode.

Limits: Solver evidence cannot establish correctness of the query translation.

## Source S29

[Vx compiler solver selection](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/src/hir/vx_solver.rs)

Inspected: Choice for default, z3 and both; disagreement reporting and cache path.

Limits: The checking code and native library are trusted components.

## Source S30

[Vx formal memory model](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/formal/memory_model/README.md)

Inspected: Lean 4.35 DRF-SC scope, herd7 comparisons and bounded counterexamples.

Limits: No equivalence theorem for fastData; not a compiler proof. No proofs rerun.

## Source S31

[Vx 0.0.6 release notes](https://github.com/vx-lang/Vx/releases/tag/v0.0.6)

Inspected: Nov 27 afb0f45 via GitHub releases: Root, private functions, pkg, audit and select.

Limits: Historical release notes, not a release inventory.

## Source S32

[Vx Book: files, input and time](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/www/book/src/files-input-time.md)

Inspected: Root rights, unsafe raw APIs, command line, monotonic clocks, TCP, UDP and processes.

Limits: Safe call requirements are not a host sandbox.

## Source S33

[Vx Book: tooling](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/www/book/src/tooling.md)

Inspected: Package paths, trusted-code audits and exclusions, JSON admission output, API diff limits and test programs.

Limits: An opaque library cannot be audited as source.

## Source S34

[Vx Book: autodiff](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/www/book/src/autodiff.md)

Inspected: grad, jvp, vjp and the Enzyme dependency.

Limits: Restricted domain, no derivative oracle run.

## Source S35

[Vx code generation](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/src/codegen/mod.rs)

Inspected: Forward/reverse Enzyme wrapper names and libm mappings.

Limits: Codegen integration does not establish numerical correctness.

## Source S36

[Vx generics design](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/docs/generics_design.md)

Inspected: Static specialization rationale.

Limits: Not evidence that an opt-in dynamic dispatch syntax works.

## Source S37

[Vx Book: closures](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/www/book/src/closures.md)

Inspected: Copy and borrow rules, consuming closures, E4001/E4005/E4017, named function pointers, unsafe values and task restrictions.

Limits: No general escaping environment or dynamic trait dispatch inferred.

## Source S38

[Vx capture example](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/tests/backend/pass/book_closures_capture.vx)

Inspected: FileCheck expectations for default and legacy lowering: read, update and copy captured locals.

Limits: Inspected expected outputs only; neither compiler was run.

## Source S39

[Vx Book: diagnostic index](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/www/book/src/error-index.md)

Inspected: E3020 distinguishes enum coverage from non-enum value positions. E3053 describes field-derived Send and Sync and unsafe overrides.

Limits: Not a proof of arbitrary nested pattern coverage or thread safety.

## Source S40

[Vx Book: operators and standard traits](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/www/book/src/operators-and-traits.md)

Inspected: Add, Neg and PartialEq mapping, Money example and generic bounds.

Limits: Not arbitrary operator creation or unconstrained overload selection.

## Source S41

[Vx declaration parser](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/src/parser/decl.rs)

Inspected: Item dispatch for struct, enum, trait and impl. Attribute rejection and special guidance for derive(Clone) and derive(Copy).

Limits: Rules out this attribute syntax at this pin, not all generation mechanisms.

## Source S42

[Vx declaration representation](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/src/syntax/decl.rs)

Inspected: Program declaration lists, ImplBlock.copied_defaults and MethodSignature.default_body.

Limits: Trait defaults are not evidence of a class hierarchy.

## Source S43

[Vx library interface comparison](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/src/api_diff.rs)

Inspected: Name matching versus path-sensitive GIDs, unsafe transitions and explicit NOT_COMPARED list.

Limits: The result cannot establish that existing consumers still compile.

## Source S44

[Vx library metadata](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/src/metadata.rs)

Inspected: Registry interface serialization and decoding: magic, format version and return provenance.

Limits: Format checks do not authenticate a publisher or qualify an opaque binary.

## Source S45

[Vx diagnostics renderer](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/src/diagnostics_json.rs)

Inspected: vx-diagnostics-v1 verdict from error count, optional file and span, nullable code, traffic and resident sets.

Limits: An admitted warning is possible. Counts and projected traffic do not measure latency.

## Source S46

[Vx editor analysis](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/src/ide/mod.rs)

Inspected: Analysis snapshots, hover, definition lookup and diagnostics staging; no text or no scratch file can return an empty list.

Limits: This helper is not the admission renderer. No end-to-end IDE failure observed.

## Source S47

[Vx Book: linking](https://github.com/vx-lang/Vx/blob/b6742579c91d394e434c0f532d1858e8ae7bce90/www/book/src/linking.md)

Inspected: Runtime, dispatch and libffi dependencies; link failures versus runtime loader lookup.

Limits: Linking an object is not evidence of a standalone executable or a general plugin ABI.
