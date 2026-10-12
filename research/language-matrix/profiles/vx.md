# Vx research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/vx.md) · [Research method](../README.md)

State: **partial_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling official website and GitHub main read 2026-10-05; README labels v0.0.2. Pages are not pinned to one compiler revision and the roadmap and README disagree in places. 2026-10-12 check: re-read S1-S4 and read the Vx Book chapters (tour, control flow, ownership, generics, comptime, contracts, unsafe/FFI, topologies, stdlib reference, compiler, editors, print view) and the releases page (S5-S18). The raw main README now shows a v0.0.3 badge while the releases page lists v0.0.2 (2449328, 21 Sep) as latest; the README still calls while loops and RAII destructors 'in development' although the book documents both. Still partial: v0.0.x research compiler without a specification; README/book/roadmap conflicts unresolved; F14, F26, F27, F29 and F34 undocumented. No execution.

[Source record](../records/vx.json)

## Design

Treat residency and execution location as checked program properties, with explicit movement and external machine descriptions [S1](#source-s1), [S3](#source-s3).

## Implementation

Describes a Rust frontend and MLIR/LLVM path. Flat identifiers/arrays and parallel phases are candidates, not measured ANVL speedups [S1](#source-s1), [S2](#source-s2). The book now documents a Rust-like core (traits, generics, ownership with error codes, z3-checked contracts, comptime) and a vxc driver with JIT default, object output, .vxlib interfaces and JSON admission records [S5](#source-s5), [S7](#source-s7), [S8](#source-s8), [S10](#source-s10), [S14](#source-s14).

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

Partial source review: the 2026-10-12 pass read the Vx Book chapters and release notes, but the project is a v0.0.x research compiler without a specification. README, book and roadmap disagree on while loops, Drop/RAII, autodiff and version labels (v0.0.3 badge versus v0.0.2 latest release); resolve each against pinned code before using it. Concurrency primitives, recovery, reflection and agent-facing contracts are undocumented; broad soundness, lifecycle, target execution and performance remain unqualified [S2](#source-s2), [S4](#source-s4), [S7](#source-s7), [S16](#source-s16), [S17](#source-s17).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | let (immutable) and let mut bindings, typed top-level const, if as an expression, fn with mandatory parameter/return types, early return and a bare final expression; shadowing and evaluation order are not documented. | [S5](#source-s5), [S6](#source-s6) |
| [F02](../features/f02.md) | language | loop, break/continue, for over half-open ranges or Iterator values, and loop invariant clauses; the book documents while as loop shorthand while the README says there is no while loop. Sources disagree (2026-10-12). | [S2](#source-s2), [S5](#source-s5), [S6](#source-s6), [S10](#source-s10) |
| [F03](../features/f03.md) | language | Structs, 2-6 element tuples, enums with payload and unit variants, nested destructuring and match over literals, tuples and variants; the general exhaustiveness rule is not stated, there is no if let, and recursive types need Box. | [S5](#source-s5), [S6](#source-s6), [S7](#source-s7) |
| [F04](../features/f04.md) | language | Array literals are shaped Tensor<T, [dims]> values (? for run-time dimensions, reshape without copy), plus std Vec, HashMap and HashSet; index bounds behaviour and sorting/searching APIs are not documented. | [S1](#source-s1), [S5](#source-s5), [S13](#source-s13) |
| [F05](../features/f05.md) | partial | std::string String is listed and core::fmt formats integers with width/fill/alignment; encoding, slicing and text operations are not documented in the inspected pages. | [S13](#source-s13), [S16](#source-s16) |
| [F06](../features/f06.md) | language | i8-i64, u8-u64, f16/f32/f64 with no implicit conversions (explicit as) and correctly rounded core::libm functions including f16/bf16 variants; run-time overflow behaviour is not documented. | [S5](#source-s5), [S13](#source-s13) |
| [F07](../features/f07.md) | partial | Closure literals exist (core::ops callable types, comptime closures, iterator adaptors take closures); a closure holding a reference cannot be returned or stored (E4005) and closure literals cannot yet return void. Capture modes are not documented. | [S7](#source-s7), [S9](#source-s9), [S13](#source-s13) |
| [F08](../features/f08.md) | library | core::iter Iterator/IntoIterator/DoubleEndedIterator with map, filter, fold, zip, enumerate and collect adaptors; for walks any Iterator; Range is i64-only. | [S6](#source-s6), [S13](#source-s13) |
| [F09](../features/f09.md) | partial | Tuples carry multiple results (divmod example); named, default and variadic Vx parameters are not documented. | [S5](#source-s5) |
| [F10](../features/f10.md) | partial | Structs with impl methods and associated functions and single-owner Box; field visibility and opaque types are not documented. | [S5](#source-s5), [S7](#source-s7) |
| [F11](../features/f11.md) | language | Methods in impl blocks with explicit self receivers (&T, &mut T or by value) and Type::fn associated functions; there is no implicit self. Operator overloading is not documented. | [S5](#source-s5), [S7](#source-s7) |
| [F12](../features/f12.md) | language | Traits with required and default methods, impl Trait for Type, inline bounds combined with +, most-specific impl selection; no supertraits yet. | [S8](#source-s8), [S13](#source-s13) |
| [F13](../features/f13.md) | partial | Generics are monomorphized with no dynamic dispatch 'unless you ask for it', but no syntax is shown and the roadmap describes traits as purely static dispatch; dynamic loading is not documented. | [S4](#source-s4), [S8](#source-s8) |
| [F14](../features/f14.md) | unknown | No class or implementation-inheritance construct appears in the inspected book pages, and the stdlib reference states Vx has no supertraits or subtraits yet; implementation inheritance is documentation silence, not established absence. | [S5](#source-s5), [S13](#source-s13) |
| [F15](../features/f15.md) | language | Generic structs, enums, impls and functions, trait bounds, const generic parameters, associated-type bindings and monomorphization. | [S5](#source-s5), [S8](#source-s8) |
| [F16](../features/f16.md) | partial | Placement-qualified types make the same tensor in different memory spaces distinct types; Option for absence. Structural, union and flow-narrowing typing are not documented. | [S1](#source-s1), [S12](#source-s12), [S13](#source-s13) |
| [F17](../features/f17.md) | partial | Associated types, const generics and linear values that must be consumed exactly once; dependent types are an unchecked roadmap item and GADT/higher-kinded features are not documented. | [S4](#source-s4), [S7](#source-s7), [S8](#source-s8), [S16](#source-s16) |
| [F18](../features/f18.md) | language | One file per module with import, std:: resolution against the toolchain library, local declarations shadowing imports, and .vxlib interfaces for separate compilation (version-coupled). | [S5](#source-s5), [S14](#source-s14) |
| [F19](../features/f19.md) | language | Moves with E4001, any number of & or one &mut borrow, region/variance tracking so borrows cannot outlive referents (E4005), and linear values that cannot be silently dropped; raw pointers opt out. | [S1](#source-s1), [S2](#source-s2), [S7](#source-s7), [S16](#source-s16) |
| [F20](../features/f20.md) | partial | The book documents impl Drop with reverse-declaration drop order, while the README says RAII destructors are in development and automatic freeing is unfinished; explicit free() remains documented. | [S2](#source-s2), [S7](#source-s7) |
| [F21](../features/f21.md) | absent | The ownership chapter states Vx has no garbage collector and no mandatory reference counting; memory is managed by ownership and explicit or Drop-based freeing. | [S7](#source-s7) |
| [F22](../features/f22.md) | language | *const/*mut raw pointers outside borrow checking, unsafe blocks and unsafe fn types, extern "C" blocks (unsafe by default, opt-in safe) and std::libc bindings; exporting a C ABI is an unchecked roadmap item. | [S4](#source-s4), [S11](#source-s11), [S13](#source-s13) |
| [F23](../features/f23.md) | library | core Option and Result with expect, panic/abort/todo/unreachable and never-returning -> ! functions; a ? propagation operator is not documented. | [S5](#source-s5), [S13](#source-s13) |
| [F24](../features/f24.md) | partial | requires/ensures and loop invariants are proved per function with z3 (E8xxx), seams with --verify-seams, and Verified<T> marks checked values; the prover ignores some conditions, needs z3 installed, and effect tracking is not implemented. | [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S10](#source-s10) |
| [F25](../features/f25.md) | partial | spawn on is a statement that runs a block on a topology; the README calls it sequential by design and there is no Future type or await yet. | [S2](#source-s2), [S12](#source-s12) |
| [F26](../features/f26.md) | unknown | core::sync::atomic is listed without contents and no thread, channel or lock API is documented in the inspected pages. Documentation silence, not established absence. | [S13](#source-s13) |
| [F27](../features/f27.md) | unknown | Remote regions over a wire protocol are described, but no failure, retry, supervision or replay semantics are documented. Documentation silence, not established absence. | [S1](#source-s1), [S2](#source-s2) |
| [F28](../features/f28.md) | partial | comptime blocks and closures with stated restrictions, if comptime branch pruning and Topology::Current; v0.0.2 notes add macro_rules in item position; derive is not documented. | [S5](#source-s5), [S9](#source-s9), [S17](#source-s17) |
| [F29](../features/f29.md) | unknown | Runtime reflection, annotations and dynamic evaluation are not documented in the inspected book pages. Documentation silence, not established absence. | [S9](#source-s9), [S13](#source-s13) |
| [F30](../features/f30.md) | library | std fs, io, mmap, net (TCP/UDP), time, rand (seeded PRNG per Rng) and libc modules are listed; their item-level contracts were not in the inspected excerpts. | [S13](#source-s13) |
| [F31](../features/f31.md) | absent | No package manager: the README says it is in progress, the book describes none, and several packages/ directories are empty placeholders. | [S2](#source-s2), [S14](#source-s14), [S16](#source-s16) |
| [F32](../features/f32.md) | tooling | vx-format, the vx-analyzer LSP server, coded diagnostics with spans, versioned --diagnostics-json admission records, std::googletest assertions and cargo vx-bench; incremental-build correctness is not established. | [S2](#source-s2), [S3](#source-s3), [S14](#source-s14), [S15](#source-s15), [S16](#source-s16) |
| [F33](../features/f33.md) | tooling | vxc defaults to JIT and emits native objects through MLIR/LLVM; NVIDIA PTX and Apple CoreML routes and remote workers are documented with what has run; prebuilt toolchains only for macOS Apple Silicon and Linux x86_64. | [S1](#source-s1), [S2](#source-s2), [S14](#source-s14), [S16](#source-s16) |
| [F34](../features/f34.md) | unknown | No agent-facing contract or AI task evaluation is documented; structured diagnostics are general tooling and hardware-for-AI positioning is not authoring evidence. Documentation silence, not established absence. | [S1](#source-s1), [S14](#source-s14) |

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
