# MoonBit research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/moonbit.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-12-14 UTC. Scope: November 26, 2026 MoonBit 1.0 release candidate announcement; December 14 UTC documentation cefdf211, core aeb356bf and Moon d0681e47. Selected implementation and source review, not one matched distribution. Async and proof support are version-sensitive. No MoonBit execution.

[Source record](../records/moonbit.json)

## Design

Put typed interfaces, predictable data processing and compiler-guided navigation close together. The November announcement is for a release candidate; the documentation index still says beta-preview. Neither describes an audited stable ABI [S1](#source-s1), [S31](#source-s31).

## Implementation

The viewed search narrows a half-open interval. Mutable-view sorts choose guarded quicksort helpers or TimSort helpers. The proof command discards previous reports before parallel proof jobs and tracks unknown, timeout and resource outcomes separately [S8](#source-s8), [S15](#source-s15), [S16](#source-s16).

## Strengths

Typed error propagation and a distinct cancellation signal clarify which cleanup can fail. A function contract next to the code and semantic references tagged as tests can make review more focused [S6](#source-s6), [S7](#source-s7), [S10](#source-s10), [S11](#source-s11), [S20](#source-s20).

## Tradeoffs

A stable sort can mutate the array yet consume linear temporary space. Different targets shift reference-counting and import obligations. Proof inputs, assumptions and solver time add costs; no compiler or runtime speed advantage measured [S7](#source-s7), [S9](#source-s9), [S16](#source-s16).

## Worked boundary

For sorted [1,3,3,7], searching for 3 converges on index 1 in the inspected source; 2 also converges on 1 but is missing. Reporting an index without the found/missing tag loses information. Search for 8 must not dereference index 4. A mismatched ordering invalidates the precondition [S14](#source-s14), [S15](#source-s15).

## Alternatives

Compare ANVL's checked execution and test-only Lean model with source-linked contracts and an independent executable oracle. For collections compare owned snapshots with views and stable sorting with an explicitly weaker order, not anonymous 'sort' timings [S3](#source-s3), [S7](#source-s7), [S16](#source-s16).

## ANVL implications

B2/F04: separate allocation cost from in-place mutation. B5/B6: exercise cleanup after failure and cancellation. B8/B10: compare semantic reference selection and fresh proof reports with existing impact/recheck and contract probes. No change to proof authority, arithmetic, host grants or target defaults [S7](#source-s7), [S8](#source-s8), [S11](#source-s11), [S20](#source-s20).

## Experiment

On the next proof or check-elision change, compare unchanged code with a stale success followed by a failing job and a checked MAX+1. Require the correct overflow panic, no stale pass and separate inconclusive results. Compare build latency and memory against ordinary checks; stop on false success or no additional defects caught at useful cost [S7](#source-s7), [S8](#source-s8).

## AI native considerations

Give a repair agent a same-named unrelated symbol and a hidden test reference. Compare semantic context against ordinary search at equal budgets, grading actual edits, missed uses and unrelated diffs. A test label does not authorize editing the oracle, and regenerated snapshots are not independent evidence [S19](#source-s19), [S20](#source-s20), [S21](#source-s21).

## Open questions

Reopen on the final release or a change to integer semantics, proof dependency checking, cancellation cleanup, reference indexing or target imports. Machine-integer soundness, cross-target costs, agent outcomes and released binary correspondence remain unverified [S1](#source-s1), [S7](#source-s7), [S9](#source-s9), [S11](#source-s11), [S20](#source-s20).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | let and let mut separate rebinding from mutability of the object. Functions and expression blocks return values. | [S2](#source-s2), [S3](#source-s3) |
| [F02](../features/f02.md) | language | while, counted and iterator loops; simultaneous state updates and nobreak distinguish normal exit. | [S3](#source-s3) |
| [F03](../features/f03.md) | language | Records, tuples and payload enums, guarded and alternative patterns. Outside matches on a non-exhaustive enum need a fallback. | [S3](#source-s3) |
| [F04](../features/f04.md) | library | Core Array, FixedArray, subviews and insertion-ordered Map. A read-only view need not be a snapshot. Binary search and sorting have distinct contracts. | [S3](#source-s3), [S14](#source-s14), [S15](#source-s15), [S16](#source-s16) |
| [F05](../features/f05.md) | partial | UTF-16 code units, Char iteration, immutable Bytes and byte views, regex matching. Do not equate offsets with UTF-8 bytes or grapheme indices. | [S3](#source-s3), [S17](#source-s17) |
| [F06](../features/f06.md) | language | Signed and unsigned widths, binary floating point and BigInt literals. Solver integers do not establish runtime overflow behavior. | [S3](#source-s3), [S7](#source-s7), [S17](#source-s17) |
| [F07](../features/f07.md) | language | First-class functions, anonymous local functions, captured iterator state and placeholders for partial application. Foreign closed callbacks are more restrictive. | [S3](#source-s3), [S9](#source-s9) |
| [F08](../features/f08.md) | language | Comprehensions can build collections or lazy iterators; map and filter can delay work. An array result does not have the same cost. | [S3](#source-s3), [S15](#source-s15) |
| [F09](../features/f09.md) | language | Labelled parameters and optional arguments, including values supplied by defaults. Not a general variadic claim. | [S3](#source-s3) |
| [F10](../features/f10.md) | language | Custom constructors plus abstract, read-only and fully public representations keep observation separate from construction. | [S3](#source-s3), [S5](#source-s5) |
| [F11](../features/f11.md) | language | Receiver-based dot lookup, local methods and operator overloads. Trait implementation and attaching methods are distinct. | [S4](#source-s4) |
| [F12](../features/f12.md) | language | Supertraits and defaults support constrained functions. A public callable trait need not admit implementations from other packages. | [S4](#source-s4), [S5](#source-s5) |
| [F13](../features/f13.md) | language | Trait objects erase concrete type for runtime dispatch. Experimental virtual packages substitute at build time instead. | [S4](#source-s4), [S5](#source-s5) |
| [F14](../features/f14.md) | unknown | Supertraits compose requirements and default methods can be replaced. Neither establishes class inheritance or its absence. | [S4](#source-s4) |
| [F15](../features/f15.md) | language | Generic functions and data, constraints and local inference. No inference about all backend specialization choices. | [S3](#source-s3), [S4](#source-s4) |
| [F16](../features/f16.md) | partial | Option and is-pattern binding narrow specific cases. Do not infer implicit nullability, structural records or unrestricted union types. | [S3](#source-s3) |
| [F17](../features/f17.md) | partial | Optional proof-specific predicates, lemmas and decrease arguments. Not evidence for dependent types or first-class proof values at runtime. | [S7](#source-s7) |
| [F18](../features/f18.md) | language | Packages in modules, internal packages, visibility and signatures for virtual packages; not a stable plugin ABI. | [S5](#source-s5), [S22](#source-s22) |
| [F19](../features/f19.md) | partial | Explicit borrowed versus owned FFI conventions on reference-counted targets. A view is not an exclusive access guarantee. | [S3](#source-s3), [S9](#source-s9) |
| [F20](../features/f20.md) | language | Reverse-order defer and failure-only errdefer; cleanup can fail. E0098 warns that asynchronous release may itself be cancelled. | [S3](#source-s3), [S11](#source-s11) |
| [F21](../features/f21.md) | partial | The FFI guide distinguishes counting on C and linear Wasm from host GC on JS and WasmGC. Cycle behavior and other backend versions unverified. | [S9](#source-s9) |
| [F22](../features/f22.md) | partial | External types, callbacks and native exports have target-specific representations. FuncRef requires a closed function. | [S9](#source-s9) |
| [F23](../features/f23.md) | language | Option and Result coexist with named or broad raised errors, catch and conversion to a value. Panic is not the recovery mechanism. | [S3](#source-s3), [S6](#source-s6) |
| [F24](../features/f24.md) | partial | Typed failure and cancellation effects, experimental function contracts and loop proofs. None substitutes for host grants or checked machine arithmetic. | [S6](#source-s6), [S7](#source-s7), [S8](#source-s8), [S10](#source-s10) |
| [F25](../features/f25.md) | library | Async syntax plus core task groups, cancellation protection, deadlines and retries. Joining tasks is not a deadline guarantee. | [S10](#source-s10), [S11](#source-s11), [S12](#source-s12), [S13](#source-s13) |
| [F26](../features/f26.md) | partial | Mutex and bounded fan-out options in core/async. Concurrency does not establish multicore parallelism, progress or race freedom. | [S12](#source-s12), [S13](#source-s13), [S29](#source-s29) |
| [F27](../features/f27.md) | partial | Bounded retry and selective failure propagation are local mechanisms. No durable reconciliation, restart policy or idempotency can be inferred. | [S12](#source-s12), [S13](#source-s13) |
| [F28](../features/f28.md) | language | Derived trait implementations, target filtering and a project report of Wasm macro execution. Pre-build actions have a distinct trust boundary. | [S1](#source-s1), [S18](#source-s18), [S23](#source-s23) |
| [F29](../features/f29.md) | partial | Attributes and generated JSON representations; no conclusion on general runtime reflection. Derivation options can change. | [S18](#source-s18), [S32](#source-s32) |
| [F30](../features/f30.md) | library | Core async exposes file, process, TCP/UDP and streaming HTTP interfaces; check target and version before use. No universal network policy inferred. | [S1](#source-s1), [S25](#source-s25), [S26](#source-s26), [S27](#source-s27), [S28](#source-s28) |
| [F31](../features/f31.md) | tooling | Moon manages modules and registry publishing, workspace-local dependencies and exclusions. Reproducibility and provenance are separate. | [S22](#source-s22), [S23](#source-s23), [S30](#source-s30) |
| [F32](../features/f32.md) | tooling | Formatting, test runner, generated and snapshot tests, semantic CLI navigation and structured check summaries with omitted-diagnostic counts. | [S19](#source-s19), [S20](#source-s20), [S21](#source-s21), [S24](#source-s24) |
| [F33](../features/f33.md) | tooling | Native, JS, Wasm and WasmGC have different data and import contracts. Even printing may require an external function. | [S9](#source-s9), [S23](#source-s23), [S31](#source-s31) |
| [F34](../features/f34.md) | tooling | Semantic lookup, references marked as tests, rename and check summaries. Nothing here proves atomic application, freshness of every edit or fewer agent mistakes. | [S1](#source-s1), [S8](#source-s8), [S20](#source-s20), [S21](#source-s21) |

## Source S1

[1.0 release candidate, November 26, 2026](https://www.moonbitlang.com/blog/moonbit-1-0-rc)

Inspected: Release boundaries, macro execution, compiler fixes and agent positioning.

Limits: Release candidate, not a final 1.0 or independent speed, security or productivity finding.

## Source S2

[Introduction](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/introduction.md)

Inspected: Binding mutability, constants, statements and expression results.

Limits: Binding immutability does not imply immutable data.

## Source S3

[Language fundamentals](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/fundamentals.md)

Inspected: Numbers, bytes, UTF-16 strings, views, loops, functions, patterns, defers, generics and regex matching.

Limits: Documentation at the cited revision. Syntax examples are not execution evidence.

## Source S4

[Methods, traits and trait objects](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/methods.md)

Inspected: Receiver lookup, local methods, defaults, constraints, trait hierarchy and erased trait objects.

Limits: No assumption of class inheritance, stable layout or devirtualization.

## Source S5

[Packages](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/packages.md)

Inspected: Representation hiding, internal packages, implementation visibility and virtual packages.

Limits: Virtual packages are experimental and build-time, not hot plugins.

## Source S6

[Error handling](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/error-handling.md)

Inspected: Typed raises, error polymorphism, catch, result conversion and panic.

Limits: A broad Error is less precise than a named error; cancellation is separate.

## Source S7

[Verification and trust model](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/verification.md)

Inspected: Loop proofs, Why3, dependency assumptions, mathematical integers and optional axioms.

Limits: Experimental. Success need not cover machine overflow, the selected backend or assumed contracts.

## Source S8

[Proof runner implementation](https://github.com/moonbitlang/moon/blob/d0681e477e65017526f64858125094cf7999be23/crates/moon/src/cli/prove.rs)

Inspected: Report invalidation before proof jobs, all-success aggregation, unknown and resource outcomes.

Limits: Removing stale output is not a proof of source-to-formula translation.

## Source S9

[FFI and targets](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/ffi.md)

Inspected: Native, JS, Wasm and WasmGC differences, exported functions, callbacks, caller and callee obligations.

Limits: Backend defaults are evolving. Use explicit conventions; a target name cannot certify imports or portability.

## Source S10

[Experimental async semantics](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/async-experimental.md)

Inspected: Task groups, ordinary failure versus cancellation, cancellation propagation.

Limits: No general parallelism or bounded progress claim.

## Source S11

[E0098 cancellable cleanup](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/error_codes/E0098.md)

Inspected: Why cleanup itself can be cancelled and why protection must be bounded.

Limits: A warning and a pattern, not a guarantee of cleanup.

## Source S12

[Task group implementation](https://github.com/moonbitlang/core/blob/aeb356bf252bf65566820f9d541579200b77529e/async/task_group.mbt)

Inspected: Child tracking, failure, sibling cancellation, spawn after cancellation and group exit.

Limits: Separate allowed-failure and background cases; not distributed recovery.

## Source S13

[Async operations](https://github.com/moonbitlang/core/blob/aeb356bf252bf65566820f9d541579200b77529e/async/async.mbt)

Inspected: Timeout and retry behavior, cancellation handling and protection.

Limits: A retry cannot make an external effect idempotent.

## Source S14

[Array growth implementation](https://github.com/moonbitlang/core/blob/aeb356bf252bf65566820f9d541579200b77529e/builtin/array.mbt)

Inspected: Doubling, exact-size fallback and the capacity helper's integer boundary tests.

Limits: Inspected tests, not executed. Do not transplant overflow behavior into checked arithmetic.

## Source S15

[Array view operations](https://github.com/moonbitlang/core/blob/aeb356bf252bf65566820f9d541579200b77529e/builtin/arrayview.mbt)

Inspected: Checked and unsafe lookup, linear search, half-open binary search and directional folds.

Limits: Duplicate position inferred from this implementation with a consistent comparator, not an API promise.

## Source S16

[Mutable view sorting](https://github.com/moonbitlang/core/blob/aeb356bf252bf65566820f9d541579200b77529e/builtin/array_sort.mbt)

Inspected: Comparator and key sorts, stable versus unstable mutation, documented asymptotic costs.

Limits: Not an allocation measurement or a claim about other collections.

## Source S17

[Builtin API declarations](https://github.com/moonbitlang/core/blob/aeb356bf252bf65566820f9d541579200b77529e/builtin/pkg.generated.mbti)

Inspected: Fixed arrays, bit shifts, UTF-16 code units, string iteration, search, split and views.

Limits: Signatures establish availability, not Unicode normalization, boundary policy or costs.

## Source S18

[Derivation](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/derive.md)

Inspected: Compiler-derived implementations and JSON representation choices.

Limits: No general reflection claim.

## Source S19

[Testing](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/tests.md)

Inspected: Test blocks, documentation and snapshot tests, generated cases, shrinking and retaining counterexamples.

Limits: Automatic snapshot updates are not an independent oracle.

## Source S20

[Semantic navigation](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/toolchain/moonide/index.md)

Inspected: Definitions, reference sites, test references, outlines, rename and JSON output.

Limits: Does not establish atomic edits, snapshot freshness, accuracy or a benefit for agents.

## Source S21

[Check command implementation](https://github.com/moonbitlang/moon/blob/d0681e477e65017526f64858125094cf7999be23/crates/moon/src/cli/check.rs)

Inspected: Machine reports include counts for hidden diagnostics as well as visible ones.

Limits: No compatibility promise for this output schema.

## Source S22

[Module configuration](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/toolchain/moon/module.md)

Inspected: Registry versions, local workspace dependencies and publish exclusions.

Limits: No proof of package provenance, hermetic builds or lockfile integrity.

## Source S23

[Package configuration](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/toolchain/moon/package.md)

Inspected: Conditional imports, file and target filters and pre-build configuration.

Limits: Compile-time selection is not runtime permission enforcement.

## Source S24

[Build command reference](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/toolchain/moon/commands.md)

Inspected: Build, check, formatting, tests, target selection, coverage and benchmarks.

Limits: Command availability is not correctness or timing evidence.

## Source S25

[Async file API](https://github.com/moonbitlang/core/blob/aeb356bf252bf65566820f9d541579200b77529e/async/fs/pkg.generated.mbti)

Inspected: Open modes, file close, directory-relative operations and walk options.

Limits: No inference of path confinement, atomicity or durability.

## Source S26

[Async process API](https://github.com/moonbitlang/core/blob/aeb356bf252bf65566820f9d541579200b77529e/async/process/pkg.generated.mbti)

Inspected: Environment, task-group spawning, cancellation handlers and pipe creation.

Limits: No proof of child termination or process isolation.

## Source S27

[Async socket API](https://github.com/moonbitlang/core/blob/aeb356bf252bf65566820f9d541579200b77529e/async/socket/pkg.generated.mbti)

Inspected: TCP operations and UDP client operations.

Limits: No TLS guarantees inferred.

## Source S28

[Async HTTP API](https://github.com/moonbitlang/core/blob/aeb356bf252bf65566820f9d541579200b77529e/async/http/pkg.generated.mbti)

Inspected: Client and server types, streaming responses, close and connection bounds.

Limits: No inference of pool, deadline, redirect or authentication policies.

## Source S29

[Async public surface](https://github.com/moonbitlang/core/blob/aeb356bf252bf65566820f9d541579200b77529e/async/pkg.generated.mbti)

Inspected: Mutex, task, retry and concurrency-limit declarations.

Limits: Not a fairness, synchronization or race-freedom proof.

## Source S30

[Package manager tour](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/toolchain/moon/package-manage-tour.md)

Inspected: Module publication, dependencies and registry.

Limits: Registry availability is not supply-chain verification.

## Source S31

[Language index](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/index.md)

Inspected: Backend list and documentation maturity wording.

Limits: Its beta-preview label differs from the dated RC announcement. Do not merge these moving sources into one binary version.

## Source S32

[Source attributes](https://github.com/moonbitlang/moonbit-docs/blob/cefdf211cf5231ba118e0c0f13aa8366ab0167d6/next/language/attributes.md)

Inspected: Attribute placement and named syntax.

Limits: Annotations alone do not imply runtime metadata.
