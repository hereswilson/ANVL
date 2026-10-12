# Idris 2 research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/idris2.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling Idris 2 docs/README retrieved 2026-10-03; selected generated APIs identify 0.8.0-1c630e67c or 0.8.0-0fb7253b8. Backend binaries unpinned/unexecuted; API snapshots are not assumed identical. 2026-10-12 check: latest release v0.8.0 (2025-10-31) confirmed; generated APIs now 0.8.0-b6cbc25d5; README Type:Type warning still present; no record corrections.

[Source record](../records/idris2.json)

## Design

Dependent types express value relationships; quantities separate erased evidence, one-use values and unrestricted inputs [S1](#source-s1), [S2](#source-s2). Interfaces supply ordinary reuse [S4](#source-s4).

## Implementation

TTImp elaborates to scoped quantitative TT; a separate linearity check follows elaboration [S11](#source-s11). Scheme/JavaScript and experimental RefC have different runtime/FFI paths [S5](#source-s5), [S8](#source-s8), [S10](#source-s10). Totality tutorial warnings and README Type:Type/cumulativity limitations are explicit trust caveats, not a newly reproduced bug [S3](#source-s3), [S16](#source-s16).

## Strengths

A vector append signature expresses output length, while interactive holes expose remaining contextual obligations [S1](#source-s1), [S2](#source-s2). Protocol transitions can consume the previous state [S2](#source-s2).

## Tradeoffs

Public export can expose reduction behavior needed by downstream proofs [S6](#source-s6). FFI signatures/effects remain author obligations [S8](#source-s8); typed state/errors do not imply portable cancellation [S12](#source-s12), [S13](#source-s13), [S15](#source-s15). Package constraints and hooks do not provide hermeticity by themselves [S7](#source-s7).

## Worked boundary

Worked falsifiers: dependent append length rejects some errors but not incorrect equal-length content [S1](#source-s1); the official Readline example double-frees callback strings until C-side ownership is repaired [S9](#source-s9); an IORef read/modify/write can lose an update without universal use of one lock [S14](#source-s14). The theorem statement, implementation assumptions and external lifetime boundary each need separate checks [S3](#source-s3), [S16](#source-s16).

## Alternatives

Compare ordinary bounded indices plus runtime checks, ANVL affine wrappers and dependent vectors. Lean/Dafny provide different assurance workflows rather than interchangeable syntax.

## ANVL implications

B4/B5 keep opt-in relation/protocol candidates; B6/B7 compare typed failures with actual cleanup, concurrency and foreign ownership. B9/B10 distinguish package/compiler trust from checked terms. Preserve Decision 0037 scope and runtime decoding boundaries.

## Experiment

Before a consumer adopts dependent APIs or typed resource protocols, compare ordinary checked indices/affine wrappers with indexed vectors: freeze independent wrong-length and wrong-content fixtures. Add callback double-free, lost-update, cancellation-during-cleanup and proof-assumption fault controls. Measure repair/annotation cost, compile resources, runtime retention and backend agreement; no timeout/unsupported result counts as passed.

## AI native considerations

Hole/goal/type information can constrain agent proposals, but goals must remain fixed and elaborator file access constrained externally [S2](#source-s2), [S17](#source-s17). Inference for B8: compare held-out complete task outcomes and total repair cost against ordinary diagnostics; do not count a weakened theorem or inserted assumption as success [S3](#source-s3), [S16](#source-s16).

## Open questions

Distributed recovery remains unknown; broad networking/Unicode, backend cancellation and allocation/retention behavior are not qualified. Before using proofs as acceptance authority, pin and audit totality/universes/escape hatches and compiler correspondence. Bounded documentary review only; no Idris execution.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, arithmetic, conditionals and recursive functions. | [S1](#source-s1) |
| [F02](../features/f02.md) | partial | Recursive traversal; all imperative early-exit forms unreviewed. | [S1](#source-s1) |
| [F03](../features/f03.md) | language | Indexed algebraic data, records and dependent matching. | [S1](#source-s1) |
| [F04](../features/f04.md) | library | Lists/indexed vectors and SortedMap with optional lookup, caller-selected duplicate merging and left-map ordering on merge; no measured collection-cost claim. | [S1](#source-s1), [S18](#source-s18) |
| [F05](../features/f05.md) | partial | Characters/strings plus byte-buffer file APIs; FFI describes UTF-8 Idris strings versus C encoding/nullability. Unicode normalization and regex breadth unreviewed. | [S1](#source-s1), [S8](#source-s8), [S19](#source-s19) |
| [F06](../features/f06.md) | partial | Nat/Int and numeric abstractions; broad decimal/vector performance unreviewed. | [S1](#source-s1), [S4](#source-s4) |
| [F07](../features/f07.md) | language | Higher-order functions and captures subject to quantities. | [S1](#source-s1), [S2](#source-s2) |
| [F08](../features/f08.md) | partial | Library list traversal; generator/lazy resource lifetime not qualified. | [S1](#source-s1) |
| [F09](../features/f09.md) | partial | Implicit arguments; named/default/variadic API breadth not reviewed. | [S1](#source-s1) |
| [F10](../features/f10.md) | language | Records/interfaces compose APIs; export hides definitions or constructors whereas public export exposes them. Public type-level reduction makes implementation part of a client-visible contract. | [S1](#source-s1), [S4](#source-s4), [S6](#source-s6) |
| [F11](../features/f11.md) | partial | Interface operations; object properties/extensions not equivalent. | [S4](#source-s4) |
| [F12](../features/f12.md) | language | Interfaces constrain polymorphism and supply methods/defaults; one unnamed implementation per type (no overlap), with explicitly selected named implementations. | [S4](#source-s4) |
| [F13](../features/f13.md) | partial | Callable/interface implementations; dynamic plugin ABI unreviewed. | [S4](#source-s4) |
| [F14](../features/f14.md) | partial | Interface constraints/default implementations and record/function composition provide reuse; no class-state inheritance equivalence established. | [S1](#source-s1), [S4](#source-s4) |
| [F15](../features/f15.md) | language | Dependent generic functions and inferred implicit inputs. | [S1](#source-s1) |
| [F16](../features/f16.md) | partial | Optional algebraic values; broad structural/union narrowing unreviewed. | [S1](#source-s1) |
| [F17](../features/f17.md) | language | Value-indexed types, equality rewriting and type-level computation. | [S1](#source-s1), [S3](#source-s3) |
| [F18](../features/f18.md) | language | Namespaces, qualified disambiguation, private/export/public export, public imports and parameter blocks; package resolution is a separate tool contract. | [S6](#source-s6), [S7](#source-s7) |
| [F19](../features/f19.md) | partial | Erased, exactly-once and unrestricted use; not universal borrowing. | [S2](#source-s2) |
| [F20](../features/f20.md) | partial | Linear resource protocols express usage; total OS cleanup not entailed. | [S2](#source-s2) |
| [F21](../features/f21.md) | partial | Scheme/JavaScript managed runtimes versus experimental reference-counted C backend; cycles, pause distribution and FFI retention need backend measurements. | [S5](#source-s5), [S10](#source-s10) |
| [F22](../features/f22.md) | partial | Backend-specific foreign declarations, callbacks and pointers; author must match external types and mark effects. C string ownership/nullability require wrappers beyond dependent typing. | [S8](#source-s8), [S9](#source-s9) |
| [F23](../features/f23.md) | library | Maybe/Either results and Control.App error lists with typed handlers; removing a handled error does not establish exception-safe foreign cleanup. | [S1](#source-s1), [S12](#source-s12), [S19](#source-s19) |
| [F24](../features/f24.md) | partial | Propositions, quantities and typed application errors/state; compiler totality and README universe warnings constrain proof trust. None grants or confines OS authority. | [S2](#source-s2), [S3](#source-s3), [S12](#source-s12), [S16](#source-s16) |
| [F25](../features/f25.md) | partial | Linear-library fork1/concurrently/par expose thread/receiver/join patterns; portable structured cancellation and deadline cleanup are not established by these APIs. | [S15](#source-s15), [S13](#source-s13) |
| [F26](../features/f26.md) | library | Scheme-related recursive mutexes, conditions, semaphores, barriers and channels. IORef modify is non-atomic; lock protection requires every access to use the same mutex. Some channel APIs are Chez-specific. | [S13](#source-s13), [S14](#source-s14) |
| [F27](../features/f27.md) | unknown | No sufficient fresh evidence for the complete distributed recovery family in the inspected scope. | unverified |
| [F28](../features/f28.md) | language | Erasure/type-level computation plus Elab checking, quotation, declaration and generated unique names; elaboration scripts can read/write project files, so typed expansion is not sandboxed by implication. | [S1](#source-s1), [S2](#source-s2), [S17](#source-s17) |
| [F29](../features/f29.md) | partial | Elaborator reflection exposes goals, local variables, types, constructors and definition references. This is compile-time reflection, not a claim of universal runtime object inspection. | [S17](#source-s17) |
| [F30](../features/f30.md) | partial | HasIO file-buffer reads/writes return typed errors; partial writes report byte count and caller must respect buffer bounds. Networking/database breadth remains unreviewed. | [S19](#source-s19) |
| [F31](../features/f31.md) | tooling | ipkg libraries/executables, dependency constraints, build/install/clean/docs; local dependencies precede global and highest matching version wins. Support-file hooks and Pack are not a reproducibility or sandbox guarantee. | [S7](#source-s7), [S16](#source-s16) |
| [F32](../features/f32.md) | tooling | Interactive holes/totality diagnostics, package documentation generation and elaborator goal/type queries support development; LSP mentioned by README, not an executed IDE-quality result. | [S2](#source-s2), [S3](#source-s3), [S7](#source-s7), [S16](#source-s16), [S17](#source-s17) |
| [F33](../features/f33.md) | partial | Documented Scheme, JavaScript and C-reference-counting routes; no target qualification. | [S5](#source-s5) |
| [F34](../features/f34.md) | partial | Typed holes expose obligations; no evidence that AI proposals preserve intended laws. | [S2](#source-s2), [S3](#source-s3) |

## Source S1

[Types and functions](https://idris2.readthedocs.io/en/latest/tutorial/typesfuns.html)

Inspected: Dependent vectors, matching, functions, records and library examples.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Multiplicities](https://idris2.readthedocs.io/en/latest/tutorial/multiplicities.html)

Inspected: Erasure, exactly-once usage, holes and resource protocol example.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Theorem proving](https://idris2.readthedocs.io/en/latest/tutorial/theorems.html)

Inspected: Rewriting, totality conditions and explicit implementation warnings.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Interfaces](https://idris2.readthedocs.io/en/latest/tutorial/interfaces.html)

Inspected: Constrained polymorphism, default methods and implementations.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Executable backends](https://idris2.readthedocs.io/en/latest/backends/index.html)

Inspected: Scheme/JavaScript/reference-counting backends and profiling dependence.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S6

[Modules and namespaces](https://idris2.readthedocs.io/en/latest/tutorial/modules.html)

Inspected: Visibility, reexports, namespace resolution and parameter blocks.

Limits: Bounded primary documentation/API review, not compiler execution. Rolling/tutorial and generated API snapshots may differ; no performance or portability qualification.

## Source S7

[Package reference](https://idris2.readthedocs.io/en/latest/reference/packages.html)

Inspected: Version constraints, local-first lookup, compiler commands and foreign support-file hooks.

Limits: Bounded primary documentation/API review, not compiler execution. Rolling/tutorial and generated API snapshots may differ; no performance or portability qualification.

## Source S8

[FFI overview](https://idris2.readthedocs.io/en/latest/ffi/ffi.html)

Inspected: Backend specifiers, programmer-declared types/effects, pointer and string ownership.

Limits: Bounded primary documentation/API review, not compiler execution. Rolling/tutorial and generated API snapshots may differ; no performance or portability qualification.

## Source S9

[Readline binding example](https://idris2.readthedocs.io/en/latest/ffi/readline.html)

Inspected: Nullable results and callback string double-free example with C-copy repair.

Limits: Bounded primary documentation/API review, not compiler execution. Rolling/tutorial and generated API snapshots may differ; no performance or portability qualification.

## Source S10

[RefC backend](https://idris2.readthedocs.io/en/latest/backends/refc.html)

Inspected: Experimental reference-counted C route, compilation and shared-library deployment.

Limits: Bounded primary documentation/API review, not compiler execution. Rolling/tutorial and generated API snapshots may differ; no performance or portability qualification.

## Source S11

[Implementation overview](https://idris2.readthedocs.io/en/latest/implementation/overview.html)

Inspected: TTImp elaboration to scoped TT and separate post-elaboration linearity check.

Limits: Bounded primary documentation/API review, not compiler execution. Rolling/tutorial and generated API snapshots may differ; no performance or portability qualification.

## Source S12

[Exceptions and State](https://idris2.readthedocs.io/en/latest/app/exceptionsstate.html)

Inspected: Control.App typed error lists, handlers and tagged state.

Limits: Bounded primary documentation/API review, not compiler execution. Rolling/tutorial and generated API snapshots may differ; no performance or portability qualification.

## Source S13

[System.Concurrency](https://idris-lang.org/Idris2/base/docs/System.Concurrency.html)

Inspected: Scheme-related mutexes, conditions, semaphores, barriers and channels; selected Chez-only operations.

Limits: Bounded primary documentation/API review, not compiler execution. Rolling/tutorial and generated API snapshots may differ; no performance or portability qualification.

## Source S14

[Data.IORef](https://idris-lang.org/Idris2/base/docs/Data.IORef.html)

Inspected: Non-atomic modify, ordering and mutex-based atomicity conditions.

Limits: Bounded primary documentation/API review, not compiler execution. Rolling/tutorial and generated API snapshots may differ; no performance or portability qualification.

## Source S15

[Linear concurrency](https://idris-lang.org/Idris2/linear/docs/System.Concurrency.Linear.html)

Inspected: fork1, receivers, concurrent computations and joins; not cancellation qualification.

Limits: Bounded primary documentation/API review, not compiler execution. Rolling/tutorial and generated API snapshots may differ; no performance or portability qualification.

## Source S16

[Idris 2 README](https://github.com/idris-lang/Idris2)

Inspected: Pack workflow, implementation links and explicit current Type:Type/cumulativity warning.

Limits: Bounded primary documentation/API review, not compiler execution. Rolling/tutorial and generated API snapshots may differ; no performance or portability qualification.

## Source S17

[Elaborator reflection API](https://idris-lang.org/Idris2/base/docs/Language.Reflection.html)

Inspected: Goals, local types, checking/quotation, unique names, declaration and compile-time file APIs.

Limits: Bounded primary documentation/API review, not compiler execution. Rolling/tutorial and generated API snapshots may differ; no performance or portability qualification.

## Source S18

[SortedMap API](https://idris-lang.org/Idris2/base/docs/Data.SortedMap.html)

Inspected: Optional lookup, duplicate merge callbacks, traversals and left-ordering merge.

Limits: Bounded primary documentation/API review, not compiler execution. Rolling/tutorial and generated API snapshots may differ; no performance or portability qualification.

## Source S19

[File buffer API](https://idris-lang.org/Idris2/base/docs/System.File.Buffer.html)

Inspected: Byte-buffer I/O, caller size preconditions and partial-write counts.

Limits: Bounded primary documentation/API review, not compiler execution. Rolling/tutorial and generated API snapshots may differ; no performance or portability qualification.
