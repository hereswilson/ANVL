# Sun research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/sun.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-12-14 UTC. Scope: S1-S28: rolling documentation and repository inspected 2026-10-05/12, including namo_complete's older fda0b191180f report. S29 onward: targeted 2026-12-14 source check at namo-robotics/sun e92b06ee277a87f64250d2aa8d500a4c1de399a0; where the accounts differ the pinned notes supersede October. Unrevisited cells remain dated, not validated for this commit. No Sun execution.

[Source record](../records/sun.json)

## Design

Sun aims for familiar syntax with explicit ownership and allocation. At the pin, ordinary arithmetic can wrap or abort while recoverable errors use checked throws and unwinding, superseding October's Result-first documentation [S1](#source-s1), [S17](#source-s17), [S29](#source-s29), [S30](#source-s30), [S31](#source-s31), [S33](#source-s33), [S35](#source-s35).

## Implementation

LLVM lowering separates semantic types from context-local LLVM state. Upstream fixtures check context identity, wide then narrow layouts and concurrent contexts. Source inspected, not compiled or run; no measured cost or correctness guarantee [S46](#source-s46), [S47](#source-s47). Specialization queues preserve definition-site lookup; code generation consumes checked decisions. Reusing bodies can save work but risks retaining stale dependencies [S61](#source-s61), [S62](#source-s62).

## Strengths

Concrete examples for conservative borrowing, separating compiled content from compatibility, explicit accelerator transfers and a cohesive toolchain. A real application records upgrade friction and platform failures rather than hiding workarounds [S2](#source-s2), [S6](#source-s6), [S7](#source-s7), [S52](#source-s52), [S53](#source-s53), [S54](#source-s54), [S55](#source-s55).

## Tradeoffs

Conservative borrows can reject useful operations or encourage copying; lifetime relationships return for escaping callbacks. Joining owned threads can block, 8MiB OS-thread stacks have scaling cost, and scoped lifetimes do not prove race/deadlock freedom. Bundled native archives create linker obligations. Git branches can move, local workspace providers can override remote sources and preparation steps execute tools; checksums do not authorize their behavior [S2](#source-s2), [S3](#source-s3), [S7](#source-s7), [S53](#source-s53), [S56](#source-s56). Fixed arrays are not bounds-checked at run time, unmatched integer matches fall through silently, traps skip cleanup and only acquire/release atomics are offered [S9](#source-s9), [S12](#source-s12), [S17](#source-s17), [S21](#source-s21). Exception storage is bounded but catch and destructor records can still cost stack space on nonthrowing paths [S29](#source-s29).

## Worked boundary

An explicit child interface owner moves to a parent; the upstream program expects 42 from dispatch and 100 from exactly one drop, not 42 or 242. An implicit concrete conversion is a different negative case. An arena cannot reset while an owner or view survives. These are test expectations, not local results [S41](#source-s41), [S42](#source-s42), [S43](#source-s43), [S44](#source-s44).

## Alternatives

Keep ANVL's accepted short-lived read/inout contract as ownership control; compare ordinary scoped joins and explicit cancellation/guarded sharing. Compare source builds/cached interfaces with precompiled packages, and ordinary CPU arrays with optional accelerators. No Sun syntax, GC policy, runtime or package format selected [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S6](#source-s6).

## ANVL implications

See research/languages/sun.md for consumer routing: B3/B5/B6 ownership/task cleanup; B9/B7/B10 bundle/target integrity; B2/B7 numerical storage/transfer; B8 and existing LOG/Performance Lab/FORGE path for diagnostics and version-bound application feedback. Preserve accepted decisions and LOG005 priority; no new prerequisite [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S5](#source-s5), [S6](#source-s6), [S7](#source-s7). At B10, check context and layout isolation before sharing lowering state [S46](#source-s46), [S47](#source-s47).

## Experiment

B10: reuse one semantic payload under distinct LLVM contexts/layouts, both orders and concurrent. Compare against independently derived sizes, alignment and offsets; force a type-only cache hit across layouts to verify detection. Track wall time and peak memory versus fresh contexts. Stop on mismatches or no useful benefit; see research/languages/sun.md for activation and other controls [S46](#source-s46), [S47](#source-s47).

## AI native considerations

Readable conventions, small dependency surfaces and inspectable lowering are hypotheses for lower correct-change cost. Compare version-pinned human/agent tasks under existing approval, counting repair attempts, total tokens, compiler time and review effort. Neither AI application code nor marketing proves agent authoring benefit [S1](#source-s1), [S7](#source-s7), [S8](#source-s8). Declaration-aware rename is useful, but a resolved site can go stale. Compare against textual edits with a shadowed identifier and an intervening change; require revalidation before applying [S57](#source-s57), [S58](#source-s58), [S59](#source-s59), [S60](#source-s60).

## Open questions

Older conflicts on class moves, explicit lifetimes, single-parent interfaces and frame-bound handles now have more specific pinned evidence. The remaining gaps include general contracts, advanced typing, recovery, cancellation and race analysis; ABI decisions, deployment and editor changes were inspected but not exercised. Reopen on relevant source change or consumer activation [S35](#source-s35), [S36](#source-s36), [S38](#source-s38), [S39](#source-s39), [S40](#source-s40), [S41](#source-s41), [S42](#source-s42), [S45](#source-s45), [S51](#source-s51), [S54](#source-s54), [S57](#source-s57).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | var variables, const values never assigned or changed in place, if/else and match, function declarations with explicit returns on every path and self recursion; short-circuit and evaluation order are not documented. | [S2](#source-s2), [S8](#source-s8), [S10](#source-s10), [S11](#source-s11), [S12](#source-s12) |
| [F02](../features/f02.md) | language | while, C-style for, for-in over IIterator/IIterable, for(;;), break and continue on the innermost loop; labeled break is 'Not yet' and loops are not expressions. | [S11](#source-s11) |
| [F03](../features/f03.md) | language | Classes as named-field value types, payload enums as tagged unions, payload-free enums with discriminants, match with enum exhaustiveness; guards, range and nested patterns are planned, and unmatched integer matches fall through silently. | [S12](#source-s12), [S13](#source-s13), [S14](#source-s14) |
| [F04](../features/f04.md) | language | Fixed array<T, N> (size in the type, moved, not bounds-checked at run time) and unsized array<T> views behind ref; library Vec, hash Map (i32/i64/String keys), LinkedList, Matrix/MatrixView and StringView. Sets, deques, priority queues and sorting/searching APIs are not documented. | [S2](#source-s2), [S5](#source-s5), [S9](#source-s9), [S19](#source-s19) |
| [F05](../features/f05.md) | library | UTF-8 String indexed by byte (invalid bytes decode as U+FFFD), char as one Unicode scalar, Chars iteration, find/split/join/trim/replace/parse, StringView slices and backtick interpolation; graphemes, normalization and regex are not documented. | [S9](#source-s9), [S19](#source-s19) |
| [F06](../features/f06.md) | language | i8-i64, u8-u64, f32/f64; + - * wrap, shifts mask the count, / and % abort on zero or signed MIN/-1. Checked helpers now throw ArithmeticError. BigUint, SIMD and optional accelerators are separate library comparisons. | [S6](#source-s6), [S19](#source-s19), [S33](#source-s33), [S34](#source-s34) |
| [F07](../features/f07.md) | language | Function pointers and higher-order lambdas; scalar copies, explicit borrowed and owned captures. Captured environments can bind a worker handle to its frame even when a value was moved into the closure. | [S36](#source-s36), [S37](#source-s37), [S39](#source-s39), [S49](#source-s49) |
| [F08](../features/f08.md) | partial | for-in drives IIterator/IIterable whose next returns Option<T>; generators, lazy sequences and map/filter/fold adaptors are not documented. Partial (2026-10-12 independent check): the roadmap lists iterator adapters and ranges-as-iterables as planned. | [S11](#source-s11), [S19](#source-s19), [S23](#source-s23) |
| [F09](../features/f09.md) | partial | Overloads selected by expected function-pointer type and per-type print/assert overloads; generic trailing parameter packs and extern-only C variadics. Named, default and multiple-return forms are not documented. | [S10](#source-s10), [S16](#source-s16), [S19](#source-s19), [S20](#source-s20) |
| [F10](../features/f10.md) | language | Classes with fields, composition, init (including throws) and deinit. Passing an owning class by value moves it; the older copied wording is superseded. | [S35](#source-s35), [S36](#source-s36) |
| [F11](../features/f11.md) | language | method receivers with this, partial class extension methods, __add__/__multiply__ and __index__/__setindex__ hooks, overloads; other arithmetic operators are not overloadable yet. | [S5](#source-s5), [S10](#source-s10), [S14](#source-s14) |
| [F12](../features/f12.md) | language | Explicit interface conformance, requirements and defaults, generic bounds and one parent. Inheritance analysis and test cases outweigh an unchecked roadmap item. | [S41](#source-s41), [S42](#source-s42), [S45](#source-s45), [S51](#source-s51) |
| [F13](../features/f13.md) | partial | Borrowed interface views and explicitly allocated move-only owners both dispatch dynamically. Implicit concrete-to-owner conversion and parent-to-child downcast are unsupported. No general dynamic-loader finding. | [S41](#source-s41), [S42](#source-s42), [S43](#source-s43) |
| [F14](../features/f14.md) | partial | Single-parent interface inheritance, overrides and inherited lifetime requirements have analysis and fixtures. This does not establish class implementation inheritance. | [S41](#source-s41), [S42](#source-s42), [S51](#source-s51) |
| [F15](../features/f15.md) | language | Generic functions, classes, interfaces and enums; constraints checked at use sites. Concrete signatures precede queued bodies resolved at definition scope. Repeated specializations can reuse work; generic value parameters remain planned. | [S45](#source-s45), [S61](#source-s61), [S63](#source-s63) |
| [F16](../features/f16.md) | partial | Nominal classes/enums (an enum with a u8 storage type stays distinct from u8) and library Option<T> for absence; structural, union, flow-narrowing and gradual typing are not documented. | [S13](#source-s13), [S15](#source-s15), [S19](#source-s19) |
| [F17](../features/f17.md) | unknown | The reviewed generic constraints, interfaces and signature lifetimes do not establish associated types, GADTs, higher-kinded, dependent or refinement types. Silence is not absence. | [S41](#source-s41), [S49](#source-s49), [S61](#source-s61), [S63](#source-s63) |
| [F18](../features/f18.md) | language | Nested modules, scoped using and public visibility. Package and entrypoint names select providers; aliases do not change type identity. Distinct revisions can be ABI-compatible. The driver validates imports, deduplicates content and checks visible name collisions. | [S52](#source-s52), [S53](#source-s53), [S54](#source-s54), [S55](#source-s55) |
| [F19](../features/f19.md) | partial | Owning classes move; named signature lifetimes constrain escaping references despite blanket comparison wording. Borrowed scalar writes remain legal. Arena owners and views restrict reset. | [S36](#source-s36), [S38](#source-s38), [S43](#source-s43), [S44](#source-s44) |
| [F20](../features/f20.md) | language | Normal ownership cleanup and native exception unwinding differ from integer aborts. A destructor can handle a nested failure without replacing the outer one; an escaping nested failure terminates. A thread join can block destruction. | [S29](#source-s29), [S32](#source-s32), [S33](#source-s33), [S50](#source-s50) |
| [F21](../features/f21.md) | library | Ownership frees values at scope exit; library Unique<T> and Shared<T> (atomic owner count plus mutex). No tracing GC, weak references or cycle handling is documented. | [S2](#source-s2), [S3](#source-s3), [S19](#source-s19) |
| [F22](../features/f22.md) | language | raw_ptr/static_ptr, unsafe blocks and methods, extern "C" calls, packed_class and C layout assertions, acquire/release atomic intrinsics and _target_is; borrow checking does not follow pointers into C. | [S2](#source-s2), [S8](#source-s8), [S20](#source-s20), [S21](#source-s21) |
| [F23](../features/f23.md) | language | Recoverable errors now unwind: throws, try blocks, typed catch and rethrow. The parser rejects October's prefix try. Payload enums can still encode alternatives; not evidence for the old built-in _Result API. | [S29](#source-s29), [S30](#source-s30), [S31](#source-s31), [S32](#source-s32), [S48](#source-s48) |
| [F24](../features/f24.md) | partial | The compiler checks whether a throwing call is handled or may propagate. A throws marker does not specify a checked set of exception families or constrain general I/O or allocation; broader contracts and effects remain unverified. | [S29](#source-s29), [S30](#source-s30), [S42](#source-s42) |
| [F25](../features/f25.md) | partial | Capturing workers can be frame-bound. A capture-free worker can receive moved arguments and its handle can live in a field. Drop joins; event loops are separate. Cancellation and progress remain unverified. | [S19](#source-s19), [S39](#source-s39), [S40](#source-s40), [S50](#source-s50) |
| [F26](../features/f26.md) | partial | OS threads with 8MiB stacks, Mutex, AtomicBool, Shared/SharedGuard and futex intrinsics; mutable captures are exclusive, but the testing docs call unsynchronized writes to a shared module variable a data race, so no blanket race freedom is claimed. | [S3](#source-s3), [S18](#source-s18), [S19](#source-s19), [S21](#source-s21) |
| [F27](../features/f27.md) | unknown | Library error handling and joins are not supervision, durable replay or self-stabilization. DDS is a roadmap item; no recovery guarantee established. | [S29](#source-s29), [S45](#source-s45), [S50](#source-s50) |
| [F28](../features/f28.md) | partial | Target selection, protobuf generation and constant evaluation. The roadmap describes pure-function evaluation but marks some array-size call contexts and generic value parameters incomplete. | [S8](#source-s8), [S21](#source-s21), [S27](#source-s27), [S45](#source-s45) |
| [F29](../features/f29.md) | partial | Compile-time type queries (_is<T>, _sizeof, _return_type_of) only; protobuf support explicitly avoids runtime reflection, and runtime reflection, annotations and eval are not documented. | [S21](#source-s21), [S27](#source-s27) |
| [F30](../features/f30.md) | library | Files, processes, events, JSON, UTF-8 XML without DTDs, IPv4 networking, sequential HTTP/1.1 without request-body parsing. Separate OpenSSL bundle for HTTPS, compiler support for proto3. | [S27](#source-s27), [S44](#source-s44), [S64](#source-s64) |
| [F31](../features/f31.md) | partial | sun-config.json workspaces, Git sources and checksum-pinned remote artifacts; local providers take precedence. Hashing declared inputs cannot ensure hermetic builds. General lockfile, offline closure and sandbox guarantees remain unverified. | [S52](#source-s52), [S56](#source-s56) |
| [F32](../features/f32.md) | tooling | sun test, sun fmt, build reuse and structured editor diagnostics. Source supports semantic hover, definition, references and rename; autocomplete remains planned. Stable diagnostic codes not established. | [S18](#source-s18), [S22](#source-s22), [S45](#source-s45), [S56](#source-s56), [S57](#source-s57), [S58](#source-s58), [S59](#source-s59), [S60](#source-s60) |
| [F33](../features/f33.md) | tooling | Documented JIT and native output sharing one frontend, --target configuration, static musl linkage on Linux and optional CUDA; WebAssembly is a roadmap item. No local cross-target/hardware execution. The pinned backend isolates LLVM type resolution by context; upstream fixtures vary synthetic layouts separately from concurrent contexts. | [S1](#source-s1), [S6](#source-s6), [S45](#source-s45), [S46](#source-s46), [S47](#source-s47), [S56](#source-s56), [S62](#source-s62) |
| [F34](../features/f34.md) | partial | Declaration-aware rename can refuse unavailable definitions, but returned edits carry no document versions. Publishing versioned diagnostics is distinct from validating stale edits. No human or agent productivity advantage measured. | [S1](#source-s1), [S7](#source-s7), [S57](#source-s57), [S58](#source-s58), [S59](#source-s59), [S60](#source-s60) |

## Source S1

[Sun introduction and toolchain workflow](https://namo-robotics.github.io/sun/)

Inspected: Introduction, explicit goals disclaimer, JIT/native commands, compiler inspection artifacts, source manifests, target settings, cached builds and bundled-library distribution.

Limits: Rolling documentation read 2026-10-05, recovered through direct public HTTP after web-tool failures. No compiler execution, measured build speed, full platform support or safety claim verified. Re-read 2026-10-12; inspected claims still present.

## Source S2

[Sun ownership and memory-safety documentation](https://namo-robotics.github.io/sun/memory-safety/)

Inspected: Moves, primitive copies, field replacement and partial moves, scoped borrows, conservative returned-reference input relationships, ref-storing objects, named signature lifetimes and unsafe boundaries.

Limits: Selected sections, not a compiler audit or complete soundness model. Legacy comparison text says explicit lifetimes are never needed, while the named-lifetime section documents them. Scalar-owner writes during borrows differ from Rust-like exclusivity expectations; thread safety needs separate checks. Re-read 2026-10-12; inspected claims still present. The comparison table still marks explicit lifetimes 'Never needed'.

## Source S3

[Sun threads and shared ownership](https://namo-robotics.github.io/sun/threads/)

Inspected: OS-thread spawn, typed arguments/results, owned handles joining on drop, captured-frame restrictions versus moved arguments, 8MiB stacks, Shared/SharedGuard and mutex/atomic descriptions.

Limits: Documentation only. Scoped lifetime, data-race freedom, cancellation and progress are separate. Introductory all-threads-scoped wording is qualified by later movable capture-free handles; no throughput, deadlock or reclamation test run. Re-read 2026-10-12; inspected claims still present. The 'Threads Are Scoped' section still says a thread never outlives the spawning scope.

## Source S4

[Sun modules and precompiled Moon libraries](https://namo-robotics.github.io/sun/modules/)

Inspected: Manifest/path-resolution and compilation pipeline; precompiled code/type information, exact bundle identities, version aliases, compiler-format rebuild requirement and beginning of SHA256-pinned target-specific downloaded dependency section.

Limits: Partial page review, not full download/cache/archive validation, package-manager qualification or proof of portable binaries. The proposed safety-critical Moon package manager is not established as shipped. Re-read 2026-10-12; inspected claims still present.

## Source S5

[Sun matrix library](https://namo-robotics.github.io/sun/matrices/)

Inspected: Matrix allocator/shape API, contiguous storage, indexing, views with shape/strides, library indexing hooks and explicit owner-lifetime requirement.

Limits: Full documentation page, no runtime or bounds/alias audit. A non-owning element view need not allocate zero metadata and lifetime prose is not enforcement evidence. Re-read 2026-10-12; inspected claims still present.

## Source S6

[Sun optional NVIDIA GPU matrices](https://namo-robotics.github.io/sun/cuda/)

Inspected: Build/platform requirements, optional cuda.moon, explicit upload/allocation/copy APIs, synchronous operations, context retention, allocating versus into arithmetic forms and hardware-test caveats.

Limits: Selected first sections only. NVIDIA libraries/drivers remain external; documented first version excludes static/musl/cross-compiled GPU programs. No hardware run or performance comparison. Re-read 2026-10-12; inspected claims still present.

## Source S7

[namo_complete language and migration feedback](https://github.com/namo-robotics/namo_complete/blob/main/SUN_FEEDBACK.md)

Inspected: Full report retrieved from raw main: initial b70da5b9a992 observations and fda0b191180f migration verified by its authors on 2026-09-25; borrow-induced copying, checked-access workaround, platform FFI gaps, blocked-pipe tests and macOS linker-version boundary.

Limits: Author-reported application evidence at named builds, not independently reproduced or proof that every issue remains in current Sun. Its exception-era APIs differ from current Result-oriented documentation; do not merge versions. Re-read 2026-10-12; inspected claims still present.

## Source S8

[Sun language overview](https://namo-robotics.github.io/sun/overview/)

Inspected: Primitive types, binding/declaration forms, explicit arithmetic hooks, no-macro positioning and examples of captures/unsafe/packed classes.

Limits: Overview only, not full grammar or implementation qualification. Prose requiring explicit binding types conflicts with inferred-binding examples; no broad type-inference claim. Re-read 2026-10-12; inspected claims still present.

## Source S9

[Sun builtin types](https://namo-robotics.github.io/sun/builtin-types/)

Inspected: Integer/float/bool/char types, wrapping + - *, trapping / and %, checked_div/checked_rem, masked shifts, literal range errors, UTF-8 byte-indexed String, char_of/_convert, fixed array<T, N> moves, unsized array<T> views behind ref, no run-time array bounds checks, pointer kinds.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S10

[Sun functions and lambdas](https://namo-robotics.github.io/sun/functions/)

Inspected: function/method declarations, ref/const ref parameters, no implicit returns, overload selection by expected pointer type, lambdas, by-value/ref/const ref captures, escape restrictions and named lifetimes, function-pointer types, generic-function limits.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S11

[Sun control flow](https://namo-robotics.github.io/sun/control-flow/)

Inspected: if/else if, while, C-style for, for-in over IIterator/IIterable returning Option, for(;;), break/continue on the innermost loop, comparison table marking labeled break 'Not yet' and loop expressions unsupported.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S12

[Sun match expressions](https://namo-robotics.github.io/sun/match/)

Inspected: match as expression and statement, literal/enum/payload/typed-binding patterns, enum exhaustiveness, silent fall-through for unmatched integers, unreachable-arm warnings, planned ranges/guards/nested destructuring.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S13

[Sun enums](https://namo-robotics.github.io/sun/enums/)

Inspected: Payload-free and payload enums, explicit discriminants and storage types, _enum_from_int, generic Option<T>, builtin _Result<T, E>, moves and exactly-once payload drop, rejected recursive payloads without indirection, no == on payload enums.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S14

[Sun classes](https://namo-robotics.github.io/sun/classes/)

Inspected: Fields, private-by-default members, init and fallible init with try, methods and this, __add__/__multiply__ and index hooks, deinit, packed_class, generic classes, partial class extension, 'Classes are value types' copy wording.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S15

[Sun interfaces](https://namo-robotics.github.io/sun/interfaces/)

Inspected: Required/default methods, explicit implements, borrowed ref Interface values with per-class dispatch tables, generic interfaces and bounds, single-parent interface extension, rejected downcasts, removed owning interface values.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S16

[Sun generics](https://namo-robotics.github.io/sun/generics/)

Inspected: Generic functions/classes, trait and interface bounds checked at use sites, type-argument inference from parameters, monomorphization, parameter packs and stated limitations.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S17

[Sun error handling](https://namo-robotics.github.io/sun/errors/)

Inspected: Builtin _Result<T, E>, library Result types, IError, prefix try propagation and owner drops, removed throws/throw/try-catch, traps that terminate without cleanup, error types.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S18

[Sun testing](https://namo-robotics.github.io/sun/testing/)

Inspected: test_function, inline and test_files discovery, sun test parallel threads per test, --test-sequential, filters, assertions and exit codes, shared mutable globals described as data races.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S19

[Sun standard library](https://namo-robotics.github.io/sun/stdlib/)

Inspected: Allocators, Unique/Shared, Vec, Map, Matrix, LinkedList, String/StringView/Chars, Option and result types, iterators, safe_convert, BigUint, byte order, threads/Mutex/AtomicBool, std.io files/streams/directories/event loops, signals, terminal, env/args, Command/Child, time, TCP/UDP/IPv4, HttpServer, JSON, std.test, print functions and backtick interpolation.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S20

[Sun C FFI](https://namo-robotics.github.io/sun/c-ffi/)

Inspected: extern "C" declarations, unsafe calls, bindgen scope, type mapping, C layout and _assert_c_layout, callbacks from named functions only, no lifetime tracking across C, static/dynamic linking, extern-only C variadics, supported ABIs.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S21

[Sun compiler intrinsics](https://namo-robotics.github.io/sun/intrinsics/)

Inspected: Memory, pointer, conversion, thread, acquire/release atomics (no relaxed/seq_cst), bit, futex, file/socket syscall wrappers, SIMD and _target_is conditional compilation intrinsics.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S22

[Sun source formatter](https://namo-robotics.github.io/sun/formatting/)

Inspected: sun fmt in-place/--check, no configuration, unparsable files untouched, LSP Format Document.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S23

[Sun roadmap](https://namo-robotics.github.io/sun/roadmap/)

Inspected: Planned items: remote .moon fetch client, lldb stepping and payload-enum debug info, WebAssembly, DDS, LLVM Offload, interface inheritance, constraint-only generic overloads, generic value parameters, nested patterns.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S24

[Sun compiler architecture](https://namo-robotics.github.io/sun/architecture/)

Inspected: Loading/parsing, semantic analysis, borrow checking and LLVM code generation boundaries; JIT and AOT share the frontend; moon bundles carry code, metadata, generic templates and stable declaration identities.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S25

[Sun SIMD](https://namo-robotics.github.io/sun/simd/)

Inspected: F32x4/F32x8 inline classes, add/sub/mul/fma/mul_add, checked load/store with AccessResult, no runtime CPU dispatch, no double/mask/shuffle/reduction support.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S26

[Sun TLS and HTTPS](https://namo-robotics.github.io/sun/tls/)

Inspected: Optional tls.moon embedding static OpenSSL, mandatory certificate/hostname verification, system CA store and overrides, HttpsClient get/post, one connection per request, no redirects/reuse/compressed bodies, IPv4 only.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S27

[Sun protobuf](https://namo-robotics.github.io/sun/protobuf/)

Inspected: Compiler-synthesized proto3 message classes, encode/encode_delimited and M_decode functions with ProtoResult, preserved unknown fields, no proto2/groups/extensions.

Limits: Rolling documentation read 2026-10-12 through a summarizing fetch; not bound to a compiler revision; no compiler execution.

## Source S28

[Sun repository](https://github.com/namo-robotics/sun)

Inspected: Repository landing page 2026-10-12: MIT license, 706 commits on main, no published releases, top-level src/stdlib/tests/docs/extensions directories and CMake build.

Limits: Landing page only; no commit pinned or source audited.

## Source S29

[Sun Error contract](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/errors.mdx)

Inspected: throws, first matching catch, rethrow, bounded payloads, nested cleanup and termination.

Limits: Native unwinding and resource costs are platform-sensitive.

## Source S30

[Sun Throwing call analysis](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/src/semantic_analysis/call_analysis/call_analyzer.cpp)

Inspected: Checks whether a throwing call requires a try block or throws declaration.

Limits: Not a checked set of exception families.

## Source S31

[Sun Parser migration diagnostic](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/src/parsing/parser.cpp)

Inspected: Rejects prefix try with guidance to use a try block or throws.

Limits: Not proof of absence of every Result type.

## Source S32

[Sun Exception lowering](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/src/codegen/exceptions/exception_lowering.cpp)

Inspected: Native invoke, cleanup and catch paths.

Limits: Source inspection, not unwind testing.

## Source S33

[Sun Numeric and array semantics](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/builtin-types.mdx)

Inspected: Integer traps versus checked helpers, masked shifts, fixed array indexing.

Limits: Not verified at each optimization level.

## Source S34

[Sun SIMD access](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/simd.mdx)

Inspected: Checked ranges, failed store and IndexOutOfBoundsError.

Limits: No hardware run.

## Source S35

[Sun Classes](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/classes.mdx)

Inspected: By-value ownership transfer, throwing init and operator calls.

Limits: Does not validate all construction paths.

## Source S36

[Sun Ownership](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/memory-safety.mdx)

Inspected: Primitive copies, class moves, scalar writes, named lifetimes and capture examples.

Limits: Comparison table oversimplifies lifetime needs.

## Source S37

[Sun Capture analysis](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/src/semantic_analysis/declaration_analysis/captures.cpp)

Inspected: Separate owned and borrowed names; rejects double listing.

Limits: No whole-program escape proof.

## Source S38

[Sun Lifetime fixtures](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/tests/lambdas/test_lifetime_checking.cpp)

Inspected: Valid and escaping callback stores and named returns.

Limits: Test expectations only.

## Source S39

[Sun Frame-bound handle fixtures](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/tests/lambdas/test_frame_bound_handles.cpp)

Inspected: Rejects captured handles in fields, returns, collections and other escaping contexts.

Limits: Negative cases, not a race analysis.

## Source S40

[Sun Thread library fixtures](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/stdlib/std/thread/thread_tests.sun)

Inspected: Scoped borrowed join versus capture_free_thread_may_live_in_a_field.

Limits: Does not establish scheduler progress.

## Source S41

[Sun Interface views and owners](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/interfaces.mdx)

Inspected: Single parent, borrowed views and explicit create_interface factory; owned upcasts.

Limits: Ownership and allocation differ by representation.

## Source S42

[Sun Interface semantic fixtures](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/tests/interfaces/test_interfaces.cpp)

Inspected: Inherited requirements, parent lifetimes, cycles, multiple parents, borrowed escapes and throws compatibility.

Limits: Some rejection tests have multiple possible causes.

## Source S43

[Sun Owning interface fixtures](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/tests/interfaces/test_owned_interfaces.cpp)

Inspected: Heterogeneous vector, explicit upcast with one destructor, arena escape, exhaustion and reset with live views.

Limits: Expected behavior, not a local allocator test.

## Source S44

[Sun Library contracts](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/stdlib.mdx)

Inspected: Arena capacity, retained borrows and reset, collection lookup and optional values. XML, IPv4 resolver and HTTP server limits.

Limits: No allocator performance or thread-safety claim.

## Source S45

[Sun Dated roadmap](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/roadmap.mdx)

Inspected: Interface inheritance unchecked despite fixtures; constant evaluation and array-size limitations. Editor navigation, generic values, WebAssembly and DDS.

Limits: Planning status alone cannot establish support.

## Source S46

[Sun LLVM type resolver](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/include/codegen/llvm_type_resolver.h)

Inspected: Context-local lowering state separate from semantic types.

Limits: No assumption of shared LLVM object safety.

## Source S47

[Sun Backend isolation fixtures](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/tests/tooling/backend/test_type_lowering.cpp)

Inspected: Independent contexts, 64- then 32-bit synthetic layouts and concurrent contexts.

Limits: Concurrent test does not mix layouts; neither is target execution.

## Source S48

[Sun Enum payloads](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/enums.mdx)

Inspected: Payload alternatives, match and Option example.

Limits: Does not establish a current built-in Result.

## Source S49

[Sun Function signatures](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/functions.mdx)

Inspected: Lifetime binders, frame-bound callbacks and by-reference captures.

Limits: Reference-only compound wording conflicts with owned captures in S36-S37.

## Source S50

[Sun Thread lifetime contract](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/threads.mdx)

Inspected: Scoped capture versus capture-free lambda with moved arguments.

Limits: Introductory scope claim is too broad.

## Source S51

[Sun Interface analysis](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/src/semantic_analysis/interface_analysis/interface_analyzer.cpp)

Inspected: Resolves and merges a parent and checks cycles.

Limits: Not a proof of every dispatch or conversion path.

## Source S52

[Sun Module identities](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/modules.mdx)

Inspected: Package and entrypoint identity; names, aliases and labels versus compatibility.

Limits: Renaming or hashing is not ABI qualification.

## Source S53

[Sun Compatibility contract](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/abi/compatibility.mdx)

Inspected: Reader, target and layout checks; advisory provenance versus required rules.

Limits: Producer contract, not a promise of cross-version support.

## Source S54

[Sun Import compatibility checker](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/src/abi/abi_compatibility_checker.cpp)

Inspected: Import sets, compatible revisions, required capabilities, target mismatch and experimental fingerprints.

Limits: Not a proof of native-link compatibility or trust.

## Source S55

[Sun Import pipeline](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/src/driver/pipeline/analysis.cpp)

Inspected: Validation before scope import; content deduplication, hidden dependencies and name collisions.

Limits: Not a runtime loader or audit of every link path.

## Source S56

[Sun Build and distribution](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/build-system.mdx)

Inspected: Workspace providers, artifacts, Git, preparation steps, host tools, target selection and cache reuse.

Limits: Configuration contract; no installation, cache or sandbox test.

## Source S57

[Sun Editor navigation](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/src/lsp/server/navigation.cpp)

Inspected: Hover, definition, references and WorkspaceEdit changes grouped by URI.

Limits: No document versions in this returned edit.

## Source S58

[Sun Symbol rename](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/src/lsp/rename.cpp)

Inspected: Resolved member groups, site selection, identifier validation and refusal for library declarations and builtin interfaces.

Limits: Not proof of post-edit resolution or collision safety.

## Source S59

[Sun Editor diagnostics](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/src/lsp/server/analysis.cpp)

Inspected: Structured diagnostics, fallback ranges and path/content cache.

Limits: No stable diagnostic code contract established.

## Source S60

[Sun Editor document events](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/src/lsp/server/documents.cpp)

Inspected: Clears caches on changes and saves and publishes diagnostics with document version.

Limits: Does not establish freshness for every out-of-band dependency change.

## Source S61

[Sun Semantic analysis](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/architecture/semantic-analysis.mdx)

Inspected: Concrete signatures, pending bodies, definition-site visibility and specialization reuse.

Limits: Architecture description, not correctness evidence for every instantiation.

## Source S62

[Sun Code generation](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/architecture/codegen.mdx)

Inspected: Checked decisions into LLVM IR, JIT or native linking.

Limits: Shared IR is not independent evidence of backend parity.

## Source S63

[Sun Generics](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/generics.mdx)

Inspected: Type-parameter inference, constraints and examples.

Limits: No conclusion on advanced type systems from missing examples.

## Source S64

[Sun TLS and HTTPS](https://github.com/namo-robotics/sun/blob/e92b06ee277a87f64250d2aa8d500a4c1de399a0/docs/pages/tls.mdx)

Inspected: Client framing, verification, lack of redirect and pooling support; separate TLS server operations.

Limits: Not a transport audit or target run.
