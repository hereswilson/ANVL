# Haskell research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/haskell.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Haskell 2010 semantics; GHC 9.12.2 selected extensions/profiling; base 4.21.0.0, async 2.2.5, containers 0.7; Cabal stable 3.18.1 documentation inspected 2026-10-03. 2026-10-12 check: current GHC releases are 9.14.1 (LTS series) and 9.12.4; GHC2021 is still the default edition (GHC2024 recommended); LinearTypes still experimental; record cells unchanged, detail-level corrections only; no execution.

[Source record](../records/haskell.json)

## Design

Non-strict evaluation, algebraic data and typeclasses separate composition from IO sequencing [S1](#source-s1), [S2](#source-s2), [S4](#source-s4), [S5](#source-s5). GADTs refine indexed data; experimental linear arrows add conditional usage constraints rather than changing every existing function [S8](#source-s8), [S9](#source-s9).

## Implementation

GHC profiling exposes closure retention and its own observation limits [S7](#source-s7). Map/Set use balanced trees; strict maps evaluate values only to weak head normal form and generic instances can reintroduce thunks [S15](#source-s15), [S16](#source-s16). FFI callbacks obey safe/unsafe call contracts [S6](#source-s6).

## Strengths

Abstract exports and parametric APIs support reusable reasoning [S2](#source-s2), [S3](#source-s3). Scoped concurrency and exception-aware resource combinators provide stronger defaults than raw thread creation [S10](#source-s10), [S11](#source-s11). Cabal records solver inputs independently of source-level abstractions [S13](#source-s13).

## Tradeoffs

Laziness moves retention/failure timing [S1](#source-s1), [S7](#source-s7). A missing class method without a default becomes undefined (bottom when demanded), not C-style undefined behavior or necessarily a compile rejection [S2](#source-s2). Linear inference remains incomplete [S9](#source-s9); cancellation and interruptible cleanup are not unconditional progress guarantees [S10](#source-s10), [S11](#source-s11).

## Worked boundary

Worked counterexample: map values containing an unevaluated failing field can reach WHNF without forcing that field; selecting it later fails, so 'strict map' is not deep validation [S15](#source-s15). Likewise, starting two raw async children then throwing while waiting for the first can leave the second alive; withAsync scopes that lifetime [S11](#source-s11).

## Alternatives

Compare explicit pull cursors/eager loops with non-strict demand [S1](#source-s1); compare scoped tasks plus bracket with explicit handle state machines, and typed GADT state with simpler variants plus validation [S8](#source-s8), [S10](#source-s10), [S11](#source-s11). Simpler representations may reduce repair burden at the cost of static precision; that is an experiment hypothesis.

## ANVL implications

B3/F08 and B5/F20/F25 own demand, cleanup and cancellation contracts; B4/F12/F17 owns law and pattern-order diagnostics. B9/F31 should distinguish frozen resolution from artifact trust [S8](#source-s8), [S10](#source-s10), [S11](#source-s11), [S13](#source-s13). These are comparison candidates, not authorization for lazy-core or linear-type adoption.

## Experiment

Proposed B3/B5 probe: freeze demand/failure traces for an early-stopped transform, then compare eager, pull and lazy forms; measure retained heap, RSS and repair cost [S1](#source-s1), [S7](#source-s7). Add separate interrupted acquisition/release and child-failure traces with literal no-leak outcomes [S10](#source-s10), [S11](#source-s11). B4 mutation swaps GADT pattern order to test diagnostic repair [S8](#source-s8). No execution added.

## AI native considerations

Type refinements and usage constraints can constrain generated candidates but do not establish laws, scheduling progress or safe external calls [S4](#source-s4), [S6](#source-s6), [S8](#source-s8), [S9](#source-s9). B8/P02 should score independent task outcomes, assumption changes and repair cost rather than source brevity; no measured Haskell/ANVL AI advantage claimed.

## Open questions

Bounded documentary review now covers the previously missing types, cleanup, concurrency and dependency-configuration basics [S8](#source-s8), [S9](#source-s9), [S10](#source-s10), [S11](#source-s11), [S12](#source-s12), [S13](#source-s13). Distributed recovery, full text/network/crypto libraries, target portability and publishing/provenance still need workload-specific qualification. No Haskell execution or adoption decision is implied.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, arithmetic, conditions and recursive direct functions. | [S1](#source-s1), [S2](#source-s2) |
| [F02](../features/f02.md) | partial | Recursive iteration and comprehension; imperative early-exit syntax is not equivalent. | [S1](#source-s1) |
| [F03](../features/f03.md) | partial | Algebraic data, records, tuples and matching; exhaustiveness is not guaranteed by every match. | [S1](#source-s1), [S2](#source-s2) |
| [F04](../features/f04.md) | partial | Lists plus library ordered maps/sets; strict-map APIs force only WHNF and share lazy instances. Mutable/growable-array alternatives not reviewed. | [S1](#source-s1), [S15](#source-s15), [S16](#source-s16) |
| [F05](../features/f05.md) | partial | Character-list strings; broad Unicode/regex/binary library not inspected. | [S4](#source-s4) |
| [F06](../features/f06.md) | partial | Integer, rational and floating classes; vector/decimal package coverage unreviewed. | [S4](#source-s4) |
| [F07](../features/f07.md) | language | Curried first-class functions and closures. | [S1](#source-s1) |
| [F08](../features/f08.md) | language | Non-strict lists and comprehensions; demand affects failure and retention. | [S1](#source-s1), [S7](#source-s7) |
| [F09](../features/f09.md) | partial | Currying and record construction, not general named/default call parameters. | [S1](#source-s1) |
| [F10](../features/f10.md) | language | Abstract datatypes via export boundaries. | [S3](#source-s3) |
| [F11](../features/f11.md) | partial | Class operations and field selectors; not a full object-property/extension system. | [S2](#source-s2) |
| [F12](../features/f12.md) | language | Typeclasses constrain polymorphism; instance laws need separate validation. | [S2](#source-s2), [S4](#source-s4) |
| [F13](../features/f13.md) | partial | Function records and existential GADT packaging support heterogeneous operations; dynamic plugin ABI not reviewed. | [S1](#source-s1), [S8](#source-s8) |
| [F14](../features/f14.md) | partial | Superclass constraints differ from class-instance inheritance. | [S2](#source-s2) |
| [F15](../features/f15.md) | partial | Parametric inference documented; specialization costs not evaluated. | [S2](#source-s2) |
| [F16](../features/f16.md) | partial | Closed algebraic alternatives; no broad structural narrowing claim. | [S2](#source-s2) |
| [F17](../features/f17.md) | partial | GADTs refine constructor result types; existential constraints supported. Pattern order/annotations matter; full type-family calculus not reviewed. | [S8](#source-s8) |
| [F18](../features/f18.md) | language | Modules, imports, exports and abstract type boundaries. | [S3](#source-s3) |
| [F19](../features/f19.md) | partial | Experimental linear arrows constrain use when the result is consumed once; not a general inferred borrow checker or unconditional resource guarantee. | [S9](#source-s9) |
| [F20](../features/f20.md) | library | bracket/finally pair cleanup with IO actions; asynchronous masking still permits interruptible release operations, so cleanup completion needs its own contract. | [S10](#source-s10) |
| [F21](../features/f21.md) | partial | GHC managed heap and thunks documented; no whole collector qualification. | [S7](#source-s7) |
| [F22](../features/f22.md) | partial | C FFI and pointer marshaling; freestanding/atomics not established. | [S6](#source-s6) |
| [F23](../features/f23.md) | partial | Algebraic absence and IO exception handling; pure bottom, asynchronous exceptions and catch-all cancellation swallowing require distinct treatment. | [S1](#source-s1), [S5](#source-s5), [S10](#source-s10) |
| [F24](../features/f24.md) | partial | IO sequencing and typeclass contracts; not OS authority or proof of laws. | [S4](#source-s4), [S5](#source-s5) |
| [F25](../features/f25.md) | library | async provides lexically scoped children and cancellation; raw async is unscoped, cancellation waits for termination, and task fan-out can exhaust resources. | [S11](#source-s11) |
| [F26](../features/f26.md) | library | MVar, channels, semaphores and threaded execution APIs; these alone do not provide actor isolation or distributed recovery. | [S12](#source-s12) |
| [F27](../features/f27.md) | unknown | No selected distributed supervisor/restart protocol reviewed; scoped local child lifetime is not distributed recovery. | unverified |
| [F28](../features/f28.md) | language | Derived instances plus Template Haskell quotations/splices; declaration groups affect reification and instance visibility. | [S2](#source-s2), [S14](#source-s14) |
| [F29](../features/f29.md) | partial | Template Haskell reify inspects compile-time declarations subject to staging; complete runtime type/reflection capability not reviewed. | [S14](#source-s14) |
| [F30](../features/f30.md) | partial | File/handle IO; network/database/crypto ecosystem not reviewed. | [S5](#source-s5) |
| [F31](../features/f31.md) | tooling | Cabal project/freeze files, index-state and resolver controls capture dependency choices; publishing/provenance policy remains separate. | [S13](#source-s13) |
| [F32](../features/f32.md) | partial | GHC cost/heap/retainer profiling and Cabal project controls; full IDE/property-test framework comparison remains unreviewed. | [S7](#source-s7), [S13](#source-s13) |
| [F33](../features/f33.md) | partial | Foreign-call integration documented; portable target portfolio not qualified. | [S6](#source-s6) |
| [F34](../features/f34.md) | partial | Typed interfaces and profiling can guide repair; safe AI edits and advantage unproven. | [S2](#source-s2), [S7](#source-s7) |

## Source S1

[Haskell expressions](https://www.haskell.org/onlinereport/haskell2010/haskellch3.html)

Inspected: Applications, comprehension desugaring, matching and bottom.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Haskell declarations](https://www.haskell.org/onlinereport/haskell2010/haskellch4.html)

Inspected: Datatypes, classes, required/default methods and inferred bindings.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Haskell modules](https://www.haskell.org/onlinereport/haskell2010/haskellch5.html)

Inspected: Exports, abstract datatypes and separate compilation.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Haskell standard types](https://www.haskell.org/onlinereport/haskell2010/haskellch6.html)

Inspected: Numbers, lists, strictness and class laws.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Haskell IO](https://www.haskell.org/onlinereport/haskell2010/haskellch7.html)

Inspected: Sequencing and IO exception handling.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S6

[Haskell FFI](https://www.haskell.org/onlinereport/haskell2010/haskellch8.html)

Inspected: Foreign imports, marshaling, safe/unsafe callbacks.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S7

[GHC profiling](https://downloads.haskell.org/ghc/9.12.2/docs/users_guide/profiling.html)

Inspected: Cost centres, heap and retainer profiling limitations.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S8

[GHC 9.12.2 GADTs](https://downloads.haskell.org/ghc/9.12.2/docs/users_guide/exts/gadt.html)

Inspected: Constructor result refinement, existential constraints, rigid annotations, left-to-right pattern checking and deriving restrictions.

Limits: Version-pinned extension semantics, not a review of every type-family extension.

## Source S9

[GHC 9.12.2 LinearTypes](https://downloads.haskell.org/ghc/9.12.2/docs/users_guide/exts/linear_types.html)

Inspected: Conditional single-consumption meaning, multiplicity annotations, strict patterns and experimental limitations.

Limits: Experimental feature; not automatic resource cleanup, complete inference or a production adoption recommendation.

## Source S10

[base 4.21.0.0 Control.Exception](https://hackage.haskell.org/package/base-4.21.0.0/docs/Control-Exception.html)

Inspected: Pure/synchronous/asynchronous exceptions; catch-all risk; bracket, finally, mask and interruptible cleanup.

Limits: Selected exception/resource sections, not every exception instance or all runtime failure modes.

## Source S11

[async 2.2.5 scoped concurrency](https://hackage-content.haskell.org/package/async-2.2.5/docs/Control-Concurrent-Async.html)

Inspected: High-level withAsync versus low-level async, cancellation waiting, race and resource-exhaustion warning.

Limits: Package semantics; cancellation may wait on blocked delivery. No latency or resource benchmark run.

## Source S12

[base 4.21.0.0 Control.Concurrent](https://hackage.haskell.org/package/base-4.21.0.0/docs/Control-Concurrent.html)

Inspected: forkIO/forkOS, MVar, Chan and semaphore interface; scheduler/foreign-thread organization.

Limits: Basic synchronization inventory; not a distributed actor/supervision protocol review.

## Source S13

[Cabal 3.18.1 project configuration](https://cabal.readthedocs.io/en/stable/cabal-project-description-file.html)

Inspected: Configuration precedence, freeze/local files, index-state, repository ordering and reject-unconstrained-dependencies.

Limits: Stable page version observed at review; config closure is not proof of trusted source, reproducible binaries or registry provenance.

## Source S14

[GHC 9.12.2 Template Haskell](https://downloads.haskell.org/ghc/9.12.2/docs/users_guide/exts/template_haskell.html)

Inspected: Quotation/splicing, reify visibility, declaration groups and stage-sensitive instance visibility.

Limits: Selected staging rules; no full build-time authority/sandbox or runtime reflection audit.

## Source S15

[containers 0.7 strict maps](https://hackage.haskell.org/package/containers-0.7/docs/Data-Map-Strict.html)

Inspected: Finite ordered map API, WHNF strictness, shared lazy instances, balanced-tree rationale and size limit.

Limits: Data.Map.Strict does not imply deep evaluation; package operation claims not independently benchmarked.

## Source S16

[containers 0.7 ordered sets](https://hackage-content.haskell.org/package/containers-0.7/docs/Data-Set.html)

Inspected: Strict elements, ordering, left bias, balanced-tree representation and unchecked sorted-constructor preconditions.

Limits: No qualification of arbitrary Ord instances, hash containers or mutable/vector alternatives.
