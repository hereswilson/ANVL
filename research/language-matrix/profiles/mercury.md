# Mercury research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/mercury.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Official doc-release reference and library, fetched 2026-10-03; runtime grade/backend distinctions retained. 2026-10-12 check: doc-release library labelled 22.01.9, the download index's current stable release (latest ROTD 2026-10-11 not reviewed); no record corrections.

[Source record](../records/mercury.json)

## Design

Mercury combines logic programming with static types, modes and determinism. The same relation can expose several input/output modes, while a higher-order value selects one procedure mode [S1](#source-s1), [S5](#source-s5).

## Implementation

Unique modes allow storage reuse only where aliases/backtracking permit it. C memory management varies by grade, and foreign references must remain visible to its collector [S2](#source-s2), [S8](#source-s8). Parallel execution likewise depends on backend/grade [S9](#source-s9).

## Strengths

Output cardinality and purity are explicit engineering information, not just prose. Phantom parameters distinguish compiler identifier domains without needing runtime payload differences [S1](#source-s1), [S3](#source-s3), [S6](#source-s6).

## Tradeoffs

Annotations and multiple execution modes add learning and debugging complexity. A det declaration concerns returning calls, not total termination. Purity promises and foreign ABI conversions remain trusted obligations [S1](#source-s1), [S6](#source-s6), [S7](#source-s7).

## Worked boundary

A value needed for a later backtracking branch cannot be destructively consumed as unique. Also, a C malloc block holding the only pointer to a Mercury allocation may not keep it alive; source-level uniqueness does not solve foreign rooting [S2](#source-s2), [S8](#source-s8).

## Alternatives

Compare explicit mode/cardinality annotations with Rust ownership, Prolog dynamic search and ordinary Result/Option APIs. Separate the useful analysis facts from wholesale adoption of relational execution [S1](#source-s1), [S2](#source-s2).

## ANVL implications

B4/F17 and B6/F24: trial typed identifier domains and machine-readable outcome cardinality. B5/F20 requires unconditional cleanup tests rather than assuming module finalizers suffice [S3](#source-s3), [S10](#source-s10).

## Experiment

Implement a bounded bidirectional relation plus a one-shot buffer transformation. Freeze all permitted modes and independent answer sets; deliberately reuse consumed aliases and vary foreign-root placement. Compare rejected errors, generated code size and repair cost. Declarative-debugging oracle answers must come from a separate specification, not implementation output [S1](#source-s1), [S2](#source-s2), [S11](#source-s11).

## AI native considerations

Modes can tell an agent which arguments must already exist and how many results to expect. Never classify nontermination or skipped finalization as success simply because a predicate is det [S1](#source-s1), [S10](#source-s10).

## Open questions

Current package policy and full structured cancellation are not established. Documentary mechanisms are broadly covered, but execution/ABI grades require a pinned discriminating trial before ANVL adoption.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Typed functions/predicates, unification and branching. | [S1](#source-s1), [S3](#source-s3) |
| [F02](../features/f02.md) | partial | Recursive relations and backtracking; imperative early-exit family not reviewed. | [S1](#source-s1) |
| [F03](../features/f03.md) | language | Discriminated unions, records/field selectors and constructors. | [S3](#source-s3) |
| [F04](../features/f04.md) | library | Standard lists, maps, sets, queues, bags and related containers. | [S4](#source-s4) |
| [F05](../features/f05.md) | partial | Character/string ABI; complete Unicode/regex library unreviewed. | [S7](#source-s7) |
| [F06](../features/f06.md) | partial | Fixed and pointer-width integers/floats; big/decimal/vector libraries unreviewed. | [S7](#source-s7) |
| [F07](../features/f07.md) | language | Currying, closures and lambda procedures. | [S5](#source-s5) |
| [F08](../features/f08.md) | partial | Multiple-solution procedures; stream/lazy API not inspected. | [S1](#source-s1) |
| [F09](../features/f09.md) | partial | Higher-order partial application; named/default arguments unreviewed. | [S5](#source-s5) |
| [F10](../features/f10.md) | language | Abstract types behind module interfaces. | [S4](#source-s4) |
| [F11](../features/f11.md) | partial | Generated field access/update functions; OO dispatch not established. | [S3](#source-s3) |
| [F12](../features/f12.md) | language | Type classes support constrained polymorphism. | [S12](#source-s12) |
| [F13](../features/f13.md) | partial | Existentially typed constructors; dynamic plugins not inspected. | [S3](#source-s3) |
| [F14](../features/f14.md) | unknown | Class inheritance/mixin mechanisms not inspected. | unverified |
| [F15](../features/f15.md) | language | Parametric union types and type-class constraints. | [S3](#source-s3), [S12](#source-s12) |
| [F16](../features/f16.md) | partial | Named union types; structural subtype/narrowing surface unreviewed. | [S3](#source-s3) |
| [F17](../features/f17.md) | partial | Phantom/existential parameters encode relationships; full dependent types unreviewed. | [S3](#source-s3) |
| [F18](../features/f18.md) | language | Explicit module interface/implementation and imports. | [S4](#source-s4) |
| [F19](../features/f19.md) | language | Unique/dead modes constrain aliasing and permit destructive reuse. | [S2](#source-s2) |
| [F20](../features/f20.md) | partial | Module finalizers can be skipped after uncaught exceptions; not unconditional scope cleanup. | [S10](#source-s10) |
| [F21](../features/f21.md) | partial | Conservative GC grade supports managed sharing; foreign root rules apply. | [S8](#source-s8) |
| [F22](../features/f22.md) | partial | C foreign types/ABI; exact memory representation is grade-dependent. | [S7](#source-s7), [S8](#source-s8) |
| [F23](../features/f23.md) | language | Deterministic/semidet/multi/nondet failure distinctions plus exceptions. | [S1](#source-s1), [S10](#source-s10) |
| [F24](../features/f24.md) | partial | Purity and mode/determinism assertions; purity promises are trust obligations. | [S1](#source-s1), [S6](#source-s6) |
| [F25](../features/f25.md) | partial | Thread spawn and grade-specific scheduling; structured cancellation not reviewed. | [S9](#source-s9) |
| [F26](../features/f26.md) | library | Channel/future/mvar/semaphore families; backend support differs. | [S9](#source-s9) |
| [F27](../features/f27.md) | unknown | Distributed supervision/restart protocols not inspected. | unverified |
| [F28](../features/f28.md) | partial | Cross-module higher-order specialization; macros not established. | [S4](#source-s4) |
| [F29](../features/f29.md) | partial | Compiler pragmas/foreign declarations; complete reflection not reviewed. | [S7](#source-s7) |
| [F30](../features/f30.md) | partial | IO, paths and randomness standard libraries; network/database/crypto unreviewed. | [S4](#source-s4) |
| [F31](../features/f31.md) | partial | Reusable module libraries; package solver/publishing unreviewed. | [S4](#source-s4) |
| [F32](../features/f32.md) | tooling | Trace/declarative debugging with an intended-behavior oracle. | [S11](#source-s11) |
| [F33](../features/f33.md) | partial | C/C#/Java-related runtime grades; cross-target parity requires qualification. | [S7](#source-s7), [S9](#source-s9) |
| [F34](../features/f34.md) | partial | Mode/purity diagnostics and declarative debugging expose obligations; AI repairs still need independent intent. | [S1](#source-s1), [S6](#source-s6), [S11](#source-s11) |

## Source S1

[Determinism categories](https://www.mercurylang.org/information/doc-release/mercury_ref/Determinism-categories.html)

Inspected: Solution-count/failure lattice, mode examples and optimization consequences.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Destructive update](https://www.mercurylang.org/information/doc-release/mercury_ref/Destructive-update.html)

Inspected: Unique/dead insts and ui/uo/di modes; backtracking caveat.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Discriminated unions](https://www.mercurylang.org/information/doc-release/mercury_ref/Discriminated-unions.html)

Inspected: Named union types, field selectors, polymorphism, phantom and existential parameters.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Modules](https://www.mercurylang.org/information/doc-release/mercury_ref/The-module-system.html)

Inspected: Interface/implementation sections, abstract types, imports and library facilities.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Higher-order programming](https://www.mercurylang.org/information/doc-release/mercury_ref/Higher_002dorder.html)

Inspected: Closures/currying/lambdas capture one procedure mode, not every mode.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S6

[Impurity](https://www.mercurylang.org/information/doc-release/mercury_ref/Impurity.html)

Inspected: Explicit impure definitions/calls and purity promises.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S7

[C data passing](https://www.mercurylang.org/information/doc-release/mercury_ref/C-data-passing-conventions.html)

Inspected: Numeric/string/tuple ABI mappings and float/word conversion obligations.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S8

[C memory management](https://www.mercurylang.org/information/doc-release/mercury_ref/Memory-management-for-C.html)

Inspected: Boehm versus no-GC grades, visible roots, malloc and interior-pointer limits.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S9

[Threads](https://www.mercurylang.org/information/doc-release/mercury_library/thread.html)

Inspected: Spawn results, channels/futures, grade-dependent parallelism and native-thread rationale.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S10

[Module finalization](https://www.mercurylang.org/information/doc-release/mercury_ref/Module-finalisation.html)

Inspected: Ordering and uncaught-exception cases that skip finalizers.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S11

[Declarative debugger](https://www.mercurylang.org/information/doc-release/mercury_user_guide/Declarative-debugging.html)

Inspected: Intended-interpretation oracle model; implementation limitations.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S12

[Type classes](https://www.mercurylang.org/information/doc-release/mercury_ref/Type-classes.html)

Inspected: Constrained polymorphism overview.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.
