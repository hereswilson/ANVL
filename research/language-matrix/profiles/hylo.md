# Hylo research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/hylo.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling Hylo specification/tour, 2022 mutable-value-semantics paper, former compiler and active hylo-new README/generics/ABI/projection notes retrieved 2026-10-03. Specification, implementation design and experimentally verified delivery remain separate. 2026-10-12 check: hylo-lang.org still says the compiler and standard library are in early stages and marks the specification "quite outdated"; hylo-new README still requires Swift 6.3.2+ and LLVM 23 (634 commits on main; latest commit date not retrievable), and the former hylo repository README still directs work to hylo-new (its latest listed release v-old-0.0.42 is dated 2026-05-14). F03/F04/F23 notes extended from tour pages; no execution.

[Source record](../records/hylo.json)

## Design

Mutable value semantics aims to preserve understandable independent values while permitting efficient localized mutation; traits supply generic abstraction [S1](#source-s1), [S4](#source-s4), [S5](#source-s5).

## Implementation

Former implementation and active hylo-new rewrite are separate [S6](#source-s6), [S7](#source-s7). Current generics uses contextual witnesses [S8](#source-s8). The ABI mixes small direct values with indirect storage and omits zero-sized parameters [S9](#source-s9). Projection lowering uses ramp/slide/plateau functions and pointer environments to avoid heap allocation; dominance/reachability governs extracted regions and loop back edges [S10](#source-s10).

## Strengths

Explicit let/inout/sink conventions make read, mutation and consumption distinguishable. Projections can hide representation while maintaining a local mutation interface [S3](#source-s3), [S4](#source-s4). The projection strategy aims to handle nonlexical/overlapping lifetimes with stack storage, a concrete alternative to allocating suspended frames [S10](#source-s10).

## Tradeoffs

Value independence trades copying/uniqueness checks against alias reasoning [S5](#source-s5). Local conformance witnesses provide flexibility but associated types are no longer globally determined solely by the nominal type [S8](#source-s8). Lowering uses unsafe internal constructs where the illustrative high-level closure rewrite would violate access rules; compiler correspondence becomes part of trust [S10](#source-s10). C thunks simplify one boundary but require truthful layouts and lifetime management [S9](#source-s9).

## Worked boundary

Worked projection case: converted-property writeback must survive nested access without leaking its temporary beyond the owner [S1](#source-s1), [S2](#source-s2). Worked generic boundary: a constrained generic struct is presently disallowed; two local conformances for the same type cannot silently be assumed identical across call sites [S8](#source-s8). Additional falsifier: a projection ends in different branches or overlaps a second projection without nesting. The slide must execute at the correct last-use boundary without an escaping stack pointer or unintended loop unrolling. This is a source-derived test obligation, not a reproduced compiler failure [S10](#source-s10).

## Alternatives

Compare explicit borrowing or copy-in/copy-out for projections [S3](#source-s3), [S5](#source-s5). Compare globally coherent conformances against explicitly passed witnesses where local implementations are essential [S8](#source-s8). These are alternatives to test, not new ANVL policy.

## ANVL implications

F11/F19/F20 route B2/B4/B5/B7 without reopening approved access decisions automatically [S3](#source-s3), [S5](#source-s5). F12/F15/F17 route B4 witness/coherence comparisons; B8 distinguishes specification claims from active implementation evidence [S6](#source-s6), [S8](#source-s8). B5/B7 compare projection decomposition against the existing explicit access/copy baseline only at the consumer gate; B10 must check the unsafe lowering preserves source access rules [S9](#source-s9), [S10](#source-s10).

## Experiment

B5 tests nested projections, overlap, consumption and writeback against explicit copies [S3](#source-s3), [S5](#source-s5). B4 passes competing local witnesses through a generic boundary and checks ambiguity/selection; B8 invalidates stale conformance facts after edits [S8](#source-s8). Add branch-dependent last use, overlapping projections, loop back edges, zero-sized and large-return C thunks; use independent writeback/event traces and clean-rebuild comparisons, measuring peak stack/heap and generated code size [S9](#source-s9), [S10](#source-s10).

## AI native considerations

Readable access modes are an unmeasured editing hypothesis [S3](#source-s3), [S4](#source-s4). P02/P09 must pin compiler generation and witness scope; old-spec summaries cannot safely imply current delivery [S6](#source-s6), [S7](#source-s7), [S8](#source-s8). Revision-bound context must distinguish language rules from one lowering strategy and incomplete ABI design [S9](#source-s9), [S10](#source-s10).

## Open questions

The blocked ABI/projection bodies were recovered, closing the material documentary gap. This is a bounded design/implementation-architecture review, not a delivered-feature checklist. Closure representation is TODO; slide return example/text disagree; full unwinding, FFI layout/lifetime conformance, concurrency, services and packages need pinned consumer-specific review/experiments. No current compiler was executed [S6](#source-s6), [S8](#source-s8), [S9](#source-s9), [S10](#source-s10).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, operators and functions in specification. | [S2](#source-s2) |
| [F02](../features/f02.md) | language | while/for, return/break/continue specified. | [S2](#source-s2) |
| [F03](../features/f03.md) | partial | Products/labeled tuples/destructuring and Union<...> sum types; match/narrowing semantics unspecified (outdated spec). | [S2](#source-s2), [S11](#source-s11) |
| [F04](../features/f04.md) | partial | Buffer T[n], resizable Array and range slicing in tour; map literals specified; costs, invalidation and library breadth unresolved. | [S2](#source-s2), [S11](#source-s11) |
| [F05](../features/f05.md) | partial | Strings/Unicode literals; library behavior unreviewed. | [S2](#source-s2) |
| [F06](../features/f06.md) | partial | Int/Float64 literal rules; broad numerics unreviewed. | [S2](#source-s2) |
| [F07](../features/f07.md) | partial | Functions/capture lists; runtime coverage unresolved. Active ABI note still leaves general closure representation TODO. | [S2](#source-s2), [S9](#source-s9) |
| [F08](../features/f08.md) | partial | Iterable filtering/projections, not lazy generators guaranteed. | [S2](#source-s2) |
| [F09](../features/f09.md) | partial | Labels/default arguments; variadics unreviewed. | [S3](#source-s3) |
| [F10](../features/f10.md) | language | Product construction, private/public access specified. | [S2](#source-s2) |
| [F11](../features/f11.md) | language | Methods/properties/extensions specified. | [S2](#source-s2) |
| [F12](../features/f12.md) | language | Traits/conformances specified; active generics design uses contextual witnesses and permits local conformances. | [S2](#source-s2), [S8](#source-s8) |
| [F13](../features/f13.md) | partial | Existential types specified; dispatch implementation unresolved. | [S2](#source-s2) |
| [F14](../features/f14.md) | partial | Trait refinement; class inheritance not established. | [S2](#source-s2) |
| [F15](../features/f15.md) | partial | Generic functions/witness resolution documented; current note disallows constraints on parameters of generic type definitions. | [S8](#source-s8) |
| [F16](../features/f16.md) | partial | Existentials/conditional bindings; delivery unresolved. | [S2](#source-s2) |
| [F17](../features/f17.md) | partial | Associated types can depend on conformance witnesses; higher-kinded parameters described, not full dependent typing. | [S8](#source-s8) |
| [F18](../features/f18.md) | language | Modules, namespaces and imports specified. | [S2](#source-s2) |
| [F19](../features/f19.md) | language | Mutable value semantics and exclusive projections. | [S3](#source-s3), [S4](#source-s4), [S5](#source-s5) |
| [F20](../features/f20.md) | partial | Projection lowering schedules a slide after the projected value's last use and can write changes back; arbitrary failure/cancellation cleanup is not established. | [S10](#source-s10) |
| [F21](../features/f21.md) | partial | Copy-on-write implementation strategy; general cycles unreviewed. | [S5](#source-s5) |
| [F22](../features/f22.md) | partial | Active ABI describes extern_c_indirect thunks passing nonzero-sized arguments/results via pointers; matching host type layout is assumed, not automatically proved. General atomics/freestanding support remains unestablished. | [S9](#source-s9) |
| [F23](../features/f23.md) | partial | Optional<T> is Union<T, Nil<T>>; stdlib has fatal_error/precondition/trap; recoverable error/unwinding semantics unspecified. | [S11](#source-s11), [S13](#source-s13) |
| [F24](../features/f24.md) | partial | Access conventions constrain mutation, not ambient authority. | [S3](#source-s3) |
| [F25](../features/f25.md) | partial | Async/await and consuming await specified; runtime scheduling/cancellation delivery unresolved. | [S2](#source-s2) |
| [F26](../features/f26.md) | unknown | Thread/actor memory contract not established. | unverified |
| [F27](../features/f27.md) | unknown | Durable supervision/upgrade not established. | unverified |
| [F28](../features/f28.md) | partial | Generic specialization research; macros unestablished. | [S5](#source-s5) |
| [F29](../features/f29.md) | unknown | General reflection not established. | unverified |
| [F30](../features/f30.md) | unknown | Service standard-library coverage unresolved. | unverified |
| [F31](../features/f31.md) | unknown | Package resolution/publishing contract unresolved. | unverified |
| [F32](../features/f32.md) | partial | Former compiler and active rewrite have separate build contexts; new README documents toolchain/cache setup, not mature IDE/diagnostic coverage. | [S6](#source-s6), [S7](#source-s7) |
| [F33](../features/f33.md) | partial | Former implementation uses LLVM; active rewrite requires LLVM 23 and clang. Target/embedding compatibility not established. | [S6](#source-s6), [S7](#source-s7) |
| [F34](../features/f34.md) | unknown | Agent editing/recovery evidence not established. | unverified |

## Source S1

[Hylo project/design overview](https://hylo-lang.org/)

Inspected: Mutable value semantics, generic programming, projection example and compiler state.

Limits: Experimental project; no production/benchmark qualification.

## Source S2

[Language specification](https://hylo-lang.org/docs/reference/specification/)

Inspected: Bindings/types, traits, declarations, access, loops, captures, projections, async/await consuming rules and buffer/map literal grammar.

Limits: Rolling specification; runtime and implementation completeness are unresolved.

## Source S3

[Functions and methods tour](https://hylo-lang.org/docs/user/language-tour/functions-and-methods/)

Inspected: Calling conventions, method variants and argument use.

Limits: Tour examples are not tested compiler behavior here.

## Source S4

[Bindings tour](https://hylo-lang.org/docs/user/language-tour/bindings/)

Inspected: Value independence and mutable versus immutable bindings.

Limits: Not a complete unsafe/FFI model.

## Source S5

[Mutable Value Semantics](https://www.jot.fm/issues/issue_2022_02/article2.pdf)

Inspected: Semantics, implementation choices, stack/value representation and copy-on-write motivation.

Limits: 2022 research paper; author experiments not reproduced.

## Source S6

[Former Hylo compiler repository](https://github.com/hylo-lang/hylo)

Inspected: README identifies this as former implementation and directs current development to hylo-new; old compiler/build/backend context.

Limits: Historical implementation, not proof of rewritten compiler capabilities.

## Source S7

[Active Hylo compiler README](https://raw.githubusercontent.com/hylo-lang/hylo-new/main/README.md)

Inspected: Swift 6.3.2 and LLVM 23 prerequisites, Swift Package Manager build, clang and cache-root setup.

Limits: Build instructions establish toolchain scope, not delivered language features or a Hylo package registry.

## Source S8

[Hylo-new state of generics](https://github.com/hylo-lang/hylo-new/blob/main/Docs/State-of-Generics.md)

Inspected: Contextual witnesses, local conformances, associated types, implicit resolution and limitations on generic type definitions.

Limits: Rolling implementation-design note; not every specification feature or ABI/lifetime lowering.

## Source S9

[Hylo-new ABI design](https://raw.githubusercontent.com/hylo-lang/hylo-new/main/Docs/ABI.md)

Inspected: Complete document: small direct values, indirect parameters/results, zero-size erasure and indirect C FFI thunk convention; closure representation TODO.

Limits: Web fetches failed; approved read-only direct HTTP retrieval recovered the body. Rolling design, not compiled conformance or stable ABI. FFI layout equality is assumed.

## Source S10

[Hylo-new subscript decomposition](https://raw.githubusercontent.com/hylo-lang/hylo-new/main/Docs/SubscriptDecomposition.md)

Inspected: Complete document: ramp/slide/plateau transformation, dominance/reachability regions, LLVM lowering and stack environments/capture filtering.

Limits: Recovered by approved direct public HTTP read after web fetch failures. Explicit implementation strategy, not specification; illustrative high-level transformation is illegal Hylo. Slide-return example/text differ, so pin and verify source before ABI claims.

## Source S11

[Hylo language tour: basic types](https://hylo-lang.org/docs/user/language-tour/basic-types/)

Inspected: Read 2026-10-12: labeled tuples and destructuring, structures, Buffer T[n]/Buffer<T, n> with per-index initializer closure, nested buffers, resizable Array with append, range slicing, Union<...> sum types (a union is a supertype of its element types), Optional<T> = Union<T, Nil<T>>.

Limits: Tour examples, not tested compiler behavior; union inspection/narrowing and collection costs are not described.

## Source S12

[Hylo language tour: subscripts](https://hylo-lang.org/docs/user/language-tour/subscripts/)

Inspected: Read 2026-10-12: subscripts yield (project) values with exactly one yield per path; let/inout/set/sink variants; yielded parameters; sink variant returns a value and can be synthesized from let.

Limits: Tour text; projection non-escape is implied by examples rather than stated as a general rule; no execution.

## Source S13

[Hylo standard library documentation index](https://hylodoc.web.app/Sources/index.html)

Inspected: Read 2026-10-12: lists Optional (typealias), None, Hashable, Comparable, Copyable, Deinitializable, MutableCollection traits and fatal_error/precondition/trap/halt functions, among others.

Limits: Generated index of the current standard library; retrieved page appeared truncated, so absence of a name is not evidence of absence. No execution.
