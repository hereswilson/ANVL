# Racket research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/racket.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-12-14 UTC. Scope: Racket 9.3 (August 2026 release; download page and 9.3-labelled rolling Guide/Reference rechecked 2026-10-12) and selected Typed Racket dialect docs; Racket CS is the only distributed implementation since 8.18, BC distinctions retained for documentation/embedding; no executable release pin. 2026-10-12 check: version and implementation status updated, F26/implementation text extended for 8.18.0.2+ parallel thread pools; no execution. 2026-12-14: reconciled F17 and F27 with the Typed Racket, distributed-places and serialization manuals; no general release refresh.

[Source record](../records/racket.json)

## Design

Racket combines lexical procedures, rich dynamic data, class/interface/mixin composition and modules with explicit expansion phases [S1](#source-s1), [S3](#source-s3), [S4](#source-s4). Required/rest/default/keyword calls and sequence-based comprehensions supply ordinary programming ergonomics [S13](#source-s13), [S16](#source-s16). Exact/inexact numerics and Unicode-character versus byte strings make representation distinctions visible [S8](#source-s8), [S9](#source-s9). Typed Racket is a separate dialect: occurrence typing refines unions from predicate propositions but rejects refinements invalidated by mutation [S12](#source-s12).

## Implementation

The default CS implementation uses Chez Scheme; BC uses a different runtime/JIT, and cached compiled forms may be machine-specific. Both ordinary variants use generational GC; IDE instrumentation can distort measurements [S15](#source-s15). Threads, futures and places differ in isolation/parallelism [S5](#source-s5), [S6](#source-s6); since 8.18.0.2 threads can also be placed in parallel thread pools on CS [S21](#source-s21). As of 8.18 the website distributes only Racket CS bundles, so BC is a source/embedding variant rather than a downloadable default [S22](#source-s22). FFI declarations are unsafe: movable objects retained by C, allocation mode and callback/thread behavior need explicit ownership handling [S10](#source-s10).

## Strengths

Contract blame exposes boundary responsibility, while phase-aware hygienic expansion supports DSLs [S2](#source-s2), [S3](#source-s3). Generator and sequence APIs separate traversal from collection shape [S13](#source-s13), [S14](#source-s14). Typed-untyped interop can select Deep contracts or Shallow local shape checks, making enforcement costs explicit; Optional typing is deliberately unenforced [S18](#source-s18). Package metadata identifies sources/checksums and dependency relationships independently of collection paths [S11](#source-s11).

## Tradeoffs

Expansion adds executable dependencies. A sandbox-produced value may execute custom printing/equality behavior in the recipient [S3](#source-s3), [S7](#source-s7). Exact numeric precision can incur substantial allocation, and string locale choices affect reproducibility [S8](#source-s8), [S9](#source-s9). Deep higher-order boundaries can be expensive; Shallow checks accumulate inside computational modules and Optional checks provide no runtime protection [S18](#source-s18). FFI finalizers do not replace custodian management of scarce resources [S10](#source-s10).

## Worked boundary

A macro importing its helper only at runtime fails during batch expansion despite an apparently successful interactive session [S3](#source-s3). A custom printer returned from sandbox evaluation must not execute with diagnostic-host authority [S7](#source-s7). An untyped function annotated Integer-to-Integer can return a string: Deep rejects the interface, Shallow checks local use, Optional does not enforce it [S18](#source-s18). A generator's repeated terminal value must not be mistaken for replay of its input sequence [S14](#source-s14).

## Alternatives

Ordinary libraries and checked generators remain controls for DSL proposals; isolated process/component adapters are stronger containment comparators than in-process evaluation. Compare explicit tagged values and mandatory boundary decoding with gradual typing, and compare fixed pull-state iterators with continuation-backed generators.

## ANVL implications

B6/F24/F28 and B9/F18/F31 require a concrete schema consumer before adding staging, with expansion dependencies in build identity. B7/F20/F22 keeps foreign authority/cleanup explicit. B8/F32/F34 preserves source mappings and data-only diagnostics; B4/F16 examines mutation-safe refinement. This is candidate evidence, not approval of a new ANVL dialect or runtime.

## Experiment

Freeze one schema adapter with name capture, duplicate argument effects, wrong phase, denied IO and hostile-printer faults; independent outputs/effect traces judge behavior before usability. Add a lying typed import, mutable refinement and generator terminal/abandonment cases. Compare plain libraries, checked generators and macros under the same frozen oracle; measure clean versus warm builds outside the instrumented IDE [S3](#source-s3), [S7](#source-s7), [S12](#source-s12), [S14](#source-s14), [S15](#source-s15), [S18](#source-s18).

## AI native considerations

Task-specific notation can reduce repeated glue, but context must include phase, package identity and enforcement mode. An agent must not infer that typed code, catalog publication or sandbox-returned values are universally trusted [S7](#source-s7), [S11](#source-s11), [S18](#source-s18). B8 uses separate semantic/authority oracles; no model or Racket-to-ANVL productivity win is claimed.

## Open questions

Broad documentary review now covers core data/control/objects, phases, contracts, Typed Racket boundary choices, GC/FFI, concurrency, packages and testing. Full dependent/type-family facilities, crash-durable workflow recovery, all library costs and backend-specific embedding/security audits remain bounded follow-ups. The October pages were labelled 9.3 but no runtime/version artifact was executed; documentary support is not production or AI performance qualification.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Expression evaluation, definitions and procedure application. | [S1](#source-s1) |
| [F02](../features/f02.md) | language | For/for* traverse sequences together or nested; filters, folds and break/final clauses have explicit early-stop behavior. | [S13](#source-s13) |
| [F03](../features/f03.md) | partial | Structures, list/vector/pair patterns and ordered destructuring; base dynamic matching is not a static exhaustiveness guarantee. | [S4](#source-s4), [S17](#source-s17) |
| [F04](../features/f04.md) | partial | Lists/vectors/hash tables and strings participate in sequence iteration; complete collection cost/immutability surface not audited. | [S13](#source-s13), [S17](#source-s17) |
| [F05](../features/f05.md) | partial | Unicode-character strings, bytes/encoding distinction, formatting and regex operations; grapheme/normalization and all packing APIs unqualified. | [S9](#source-s9), [S15](#source-s15) |
| [F06](../features/f06.md) | partial | Arbitrary exact integers/rationals/complex plus IEEE inexact reals/complex; no specialized decimal/SIMD portfolio claim. | [S8](#source-s8) |
| [F07](../features/f07.md) | language | First-class procedures and lexical locations. | [S1](#source-s1) |
| [F08](../features/f08.md) | library | Stateful yielding generators and sequence/comprehension traversal; repeated post-completion calls return final values rather than restarting. | [S13](#source-s13), [S14](#source-s14) |
| [F09](../features/f09.md) | language | Required/rest, optional defaults and keywords for procedures; generator formals separately disallow keyword/optional arguments. | [S16](#source-s16), [S14](#source-s14) |
| [F10](../features/f10.md) | language | Classes, modules and contracts support composition. | [S2](#source-s2), [S4](#source-s4) |
| [F11](../features/f11.md) | language | Methods, fields and class extension. | [S4](#source-s4) |
| [F12](../features/f12.md) | language | Interfaces and mixin constraints. | [S4](#source-s4) |
| [F13](../features/f13.md) | language | Runtime object dispatch and dynamic class values. | [S4](#source-s4) |
| [F14](../features/f14.md) | language | Inheritance, mixins and traits. | [S4](#source-s4) |
| [F15](../features/f15.md) | partial | Dynamic reusable abstractions; selected Typed Racket parameterized structures/inference are separate dialect mechanisms, not automatic base-Racket checking. | [S4](#source-s4), [S12](#source-s12) |
| [F16](../features/f16.md) | partial | Typed Racket supports unions and predicate-driven occurrence narrowing; mutable variables and open REPL bindings restrict refinement. | [S12](#source-s12) |
| [F17](../features/f17.md) | partial | Experimental Typed Racket dependent arrows can relate a vector index to its length. This is not unrestricted dependent typing in base Racket. | [S25](#source-s25) |
| [F18](../features/f18.md) | language | Modules and phase-specific imports. | [S1](#source-s1), [S3](#source-s3) |
| [F19](../features/f19.md) | partial | Immutable data and place/resource isolation offer alias boundaries; Typed Racket disables refinements invalidated by mutation, not a general borrow checker. | [S5](#source-s5), [S6](#source-s6), [S9](#source-s9), [S12](#source-s12) |
| [F20](../features/f20.md) | partial | Custodians and FFI allocator/deallocator wrappers handle resources; GC finalization is not deterministic release of scarce resources. | [S5](#source-s5), [S10](#source-s10) |
| [F21](../features/f21.md) | partial | CS and ordinary BC use generational GC; closure reachability and foreign-held addresses still affect lifetime/safety. | [S10](#source-s10), [S15](#source-s15) |
| [F22](../features/f22.md) | partial | Unsafe C FFI exposes layout, pointers and manual/GC allocation; incorrect declarations/retained movable pointers are programmer hazards. | [S10](#source-s10) |
| [F23](../features/f23.md) | partial | Exceptions in sandbox and contract violations; full failure surface unreviewed. | [S2](#source-s2), [S7](#source-s7) |
| [F24](../features/f24.md) | partial | Contracts and sandbox controls; Typed Racket Deep/Shallow/Optional enforce different boundaries, not identical static authority guarantees. | [S2](#source-s2), [S7](#source-s7), [S18](#source-s18) |
| [F25](../features/f25.md) | partial | Threads/custodians; structured cancellation policy requires library-specific review. | [S5](#source-s5) |
| [F26](../features/f26.md) | library | Channels, synchronizable events and places; since base 8.18.0.2 (Racket 9.0 announcement) threads may join parallel thread pools on CS, while BC runs them as coroutine threads. Shared memory still needs explicit synchronization. | [S5](#source-s5), [S6](#source-s6), [S21](#source-s21), [S22](#source-s22) |
| [F27](../features/f27.md) | partial | Distributed places supports bounded restarts and a final failure action. Versioned structure readers can migrate saved data. Neither establishes durable workflow replay, idempotent effects or live upgrade. | [S23](#source-s23), [S24](#source-s24) |
| [F28](../features/f28.md) | language | Macros with phase-specific bindings and expansion. | [S3](#source-s3) |
| [F29](../features/f29.md) | partial | Class adaptation and impersonator/custom behavior; full reflection unreviewed. | [S4](#source-s4), [S7](#source-s7) |
| [F30](../features/f30.md) | partial | Resource-managed IO examples; broad system suite unreviewed. | [S5](#source-s5), [S7](#source-s7) |
| [F31](../features/f31.md) | tooling | Raco packages/catalogs/source archives, checksum identities, linked development and dependencies; compatibility is policy, not proof. | [S11](#source-s11) |
| [F32](../features/f32.md) | tooling | Interactive/compiled modules, DrRacket instrumentation, raco compile/setup and RackUnit located failures; no verified AI edit transactions. | [S1](#source-s1), [S15](#source-s15), [S19](#source-s19) |
| [F33](../features/f33.md) | partial | CS/Chez machine code versus BC/JIT and separate portable intermediate format; FFI differs, with no measured cross-target equivalence here. | [S15](#source-s15) |
| [F34](../features/f34.md) | partial | Language-aware transformations possible; sandbox output itself remains untrusted. | [S3](#source-s3), [S7](#source-s7) |

## Source S1

[Evaluation model](https://docs.racket-lang.org/reference/eval-model.html)

Inspected: Evaluation, locations, procedures, modules and compilation model.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Contracts and boundaries](https://docs.racket-lang.org/guide/contract-boundaries.html)

Inspected: Boundary checks, blame and module contracts.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Compile/run phases](https://docs.racket-lang.org/guide/stx-phases.html)

Inspected: Phase imports, helper bindings and failing expansion example.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Classes and objects](https://docs.racket-lang.org/guide/classes.html)

Inspected: Interfaces, classes, methods, mixins and traits.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Concurrency](https://docs.racket-lang.org/guide/concurrency.html)

Inspected: Threads, channels, events and custodians.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S6

[Parallelism](https://docs.racket-lang.org/guide/parallelism.html)

Inspected: Futures and places; concurrency not identical to parallel execution.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S7

[Sandboxed evaluation](https://docs.racket-lang.org/reference/Sandboxed_Evaluation.html)

Inspected: Returned-value hazards, resource limits and OS-containment boundary.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S8

[Numbers](https://docs.racket-lang.org/guide/numbers.html)

Inspected: Exact integers/rationals/complex, inexact IEEE numbers, conversion/equality and allocation/performance tradeoffs; timing examples not reproduced.

Limits: Primary documentary source; no Racket execution, benchmark reproduction or all-package security audit.

## Source S9

[Unicode strings](https://docs.racket-lang.org/guide/strings.html)

Inspected: Character-array strings, literal immutability versus mutable construction, indexing, locale-independent and locale-sensitive operations, separate byte encodings.

Limits: Primary documentary source; no Racket execution, benchmark reproduction or all-package security audit.

## Source S10

[Foreign interface overview](https://docs.racket-lang.org/foreign/intro.html)

Inspected: Unsafe declarations, struct/pointer/buffer distinctions, manual versus movable GC allocation, retention hazards, allocator/deallocator finalizers and custodian guidance; thread/place caveats.

Limits: Primary documentary source; no Racket execution, benchmark reproduction or all-package security audit.

## Source S11

[Packages](https://docs.racket-lang.org/pkg/getting-started.html)

Inspected: Collection versus package mapping, checksum identities, sources/catalogs, dependencies, linked development, publishing and additive-compatibility policy.

Limits: Primary documentary source; no Racket execution, benchmark reproduction or all-package security audit.

## Source S12

[Typed Racket occurrence typing](https://docs.racket-lang.org/ts-guide/occurrence-typing.html)

Inspected: Union refinement and predicate propositions, one-sided predicates, runtime assertions, mutable/REPL restrictions and immutable-field/let aliasing.

Limits: Primary documentary source; no Racket execution, benchmark reproduction or all-package security audit.

## Source S13

[Iterations and comprehensions](https://docs.racket-lang.org/guide/for.html)

Inspected: Sequence family, parallel versus nested traversal, list/vector aggregation, break/final behavior and specialized fast-clause rationale.

Limits: Primary documentary source; no Racket execution, benchmark reproduction or all-package security audit.

## Source S14

[Generators](https://docs.racket-lang.org/reference/Generators.html)

Inspected: Generator creation, yield/resumption arguments, final results and repeat calls, restricted argument forms; not abandoned-resource safety.

Limits: Primary documentary source; no Racket execution, benchmark reproduction or all-package security audit.

## Source S15

[Performance/runtime guide](https://docs.racket-lang.org/guide/performance.html)

Inspected: DrRacket instrumentation caveats, CS/Chez versus BC/JIT compilation, cached machine/portable formats, regex compilation, generational GC, closure allocation and reachability.

Limits: Primary documentary source; no Racket execution, benchmark reproduction or all-package security audit.

## Source S16

[Procedure arguments](https://docs.racket-lang.org/guide/lambda.html)

Inspected: Fixed/rest, optional defaults and keyword parameters with arity errors and default expressions referring to earlier arguments.

Limits: Primary documentary source; no Racket execution, benchmark reproduction or all-package security audit.

## Source S17

[Pattern matching](https://docs.racket-lang.org/guide/match.html)

Inspected: Ordered matching over literals/lists/pairs/vectors/structs, bound variables and equality patterns, else-shadowing counterexample.

Limits: Primary documentary source; no Racket execution, benchmark reproduction or all-package security audit.

## Source S18

[Typed-untyped interactions](https://docs.racket-lang.org/ts-guide/typed-untyped-interaction.html)

Inspected: Typed imports/opaque predicates; Deep contracts, Shallow local shape checks and Optional unchecked interactions; costs and optimization distinctions.

Limits: Primary documentary source; no Racket execution, benchmark reproduction or all-package security audit.

## Source S19

[RackUnit quick start](https://docs.racket-lang.org/rackunit/quick-start.html)

Inspected: Independent expected-value checks, failure locations, test cases and per-case early stop. Examples are documentation, not this pass executing tests.

Limits: Primary documentary source; no Racket execution, benchmark reproduction or all-package security audit.

## Source S20

[Racket download page](https://download.racket-lang.org/)

Inspected: Current release heading Version 9.3 (August 2026); installer names are CS builds.

Limits: Download index, not a feature reference; CS-default reading of file names is an inference backed by S22.

## Source S21

[Racket threads reference](https://docs.racket-lang.org/reference/threads.html)

Inspected: thread #:pool (coroutine thread when #f; parallel thread pools from make-parallel-thread-pool), added in base 8.18.0.2; BC runs parallel threads as coroutine threads.

Limits: Rolling 9.3-labelled reference; no measured parallel speedup or race-freedom claim.

## Source S22

[Racket blog release announcements](https://blog.racket-lang.org/)

Inspected: v8.18 (20 Aug 2025: website no longer distributes Racket BC bundles), v9.0 (22 Nov 2025: parallel threads), v9.1 (Feb 2026), v9.2 (27 May 2026: match checks repeated ...-variables for equal values) and v9.3 (13 Aug 2026).

Limits: Release-note summaries; detailed semantics come from the reference pages.

## Source S23

[Distributed places and restarters](https://docs.racket-lang.org/distributed-places/index.html)

Inspected: 2026-12-14 targeted recheck (D124): Distributed-place restarter retry count, delay, reset interval and final failure action.

Limits: Component restart alone says nothing about durable effects or replay.

## Source S24

[Racket serializable structures and migrations](https://docs.racket-lang.org/reference/serialization.html)

Inspected: 2026-12-14 targeted recheck (D127): Version-specific deserializers and point conversion, not live process upgrade.

Limits: Selected rolling reference only. No release-wide recheck or execution.

## Source S25

[Typed Racket experimental refinements](https://docs.racket-lang.org/ts-reference/Experimental_Features.html)

Inspected: 2026-12-14 focused check: Refinement, Refine propositions, linear arithmetic, dependent arrows and safe-ref example; define-new-subtype.

Limits: Explicitly experimental; restricted logical language and no runtime discrimination for new subtypes.
