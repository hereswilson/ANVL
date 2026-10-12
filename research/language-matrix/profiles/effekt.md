# Effekt research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/effekt.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling Effekt tour/concept docs and main-branch compiler/library source re-read 2026-10-12; npm dist-tag latest is 0.82.0, while the GitHub Releases page showed v0.79.0 (31 Aug) as Latest at fetch time; not a release pin. Earlier scope (2026-10-03 retrieval) retained: the 2022 implementation diagram is historical and cross-checked against current source; research-level project, not production qualification. 2026-10-12 check: rechecked F03/F04/F07/F12/F15/F23/F24 and version statements; added collection, implicits, contextual-effect-polymorphism, bidirectional-effect and exception/result sources (S20-S33); no execution.

[Source record](../records/effekt.json)

## Design

Effects describe contextual requirements; captures constrain where computation can be used. Second-class blocks and explicit boxes make lexical capability lifetimes visible [S2](#source-s2), [S3](#source-s3). Scalar values include Unicode Char, Int, Double and String; tuple/record/ADT matching and generic functions provide ordinary data modeling. Native while combines with library control effects, and uniform function calls/nested namespaces improve API organization [S9](#source-s9), [S10](#source-s10), [S11](#source-s11), [S12](#source-s12), [S13](#source-s13).

## Implementation

Historical architecture explains capability passing and Core/Machine IR [S16](#source-s16). Current source schedules naming, typing, wellformedness, explicit capabilities and capture annotation before lowering; input hooks permit non-filesystem environments [S17](#source-s17). Regions and global references have different state-management rules [S4](#source-s4). Tour filesystem access is stubbed in the browser and Node-specific in the library [S14](#source-s14).

## Strengths

Lexical resource escape rejection and reusable control handlers let APIs expose important boundaries [S2](#source-s2), [S4](#source-s4). The scheduler demonstrates user-level control composition [S6](#source-s6). Handler ordering lets a pull lexer and backtracking parser reuse direct-style operations while restoring local input state; the case study is an application of the language rather than a description of its compiler backend [S15](#source-s15).

## Tradeoffs

Empty effect requirements do not make callbacks referentially transparent; repeating a call can repeat observations [S3](#source-s3). FFI needs truthful capture declarations [S5](#source-s5). Concurrent file swaps are not atomic [S14](#source-s14). Cache reuse also has a semantic obligation: source nodes and symbols are identity-linked, so reparsing while retaining mismatched analysis can break lookup [S17](#source-s17).

## Worked boundary

Worked case: state allocated inside a nondeterministic handler is restored on resumption; state outside carries mutation forward, and escaping captured capabilities are rejected [S2](#source-s2), [S4](#source-s4). Backend probe candidate, not a confirmed defect: compare negative remainder and conversion edge cases because the library selects different host primitives [S18](#source-s18).

## Alternatives

Compare explicit state/callbacks and one-shot versus resumable handler APIs; the scheduler and region examples expose their differing control/state requirements [S4](#source-s4), [S6](#source-s6). ANVL's current closed summaries remain the baseline, not automatically replaced.

## ANVL implications

F19/F20/F24 route B3/B5/B6 capture and resumption comparisons; B7 separates requirements from grants [S2](#source-s2), [S3](#source-s3), [S5](#source-s5). B2 compares backend numerics; B8 tests semantic-cache invalidation before reusing analysis in agent edits [S17](#source-s17), [S18](#source-s18).

## Experiment

B5/B6 freeze zero/one/two/abandoned resumptions and denied actions; independent traces check state and cleanup [S4](#source-s4), [S6](#source-s6). B2 tests signed remainder, range and nonfinite conversions. B8 reparses after edits and compares reused analysis with a clean rebuild [S17](#source-s17), [S18](#source-s18).

## AI native considerations

Empty effects alone are unsafe optimization context [S3](#source-s3). B8/P02 should expose requirements, captures, host grants and revision-bound analysis, not assume successful cache lookup certifies an edit [S2](#source-s2), [S5](#source-s5), [S17](#source-s17).

## Open questions

Documented bounded language/library and compiler-architecture review, independently of execution. Inheritance, advanced type relations and distributed recovery remain unestablished; external finalization and cancellation need consumer-specific contracts [S4](#source-s4), [S6](#source-s6), [S14](#source-s14). Numeric equivalence and per-pass correctness are future tests, not current claims [S17](#source-s17), [S18](#source-s18). The project itself warns of research-level change; no production or AI advantage is certified [S19](#source-s19). 2026-10-12: collections are library-level; Map/Set store a first-class `at {}` comparison, and generic structural equality/compare are backend-limited (genericEquals not on LLVM, genericCompare JS-only), so derived equality/ordering is not a cross-backend contract [S18](#source-s18), [S29](#source-s29).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Functions, bindings, scalar expressions and conditionals. | [S3](#source-s3), [S7](#source-s7) |
| [F02](../features/f02.md) | partial | Native while/else; library loop, each and repeat handle Control break/continue. Not a claim of all syntactic loop forms. | [S11](#source-s11) |
| [F03](../features/f03.md) | partial | Tuples, named records and ADTs with matching, `and` guards, `is` partial matches and irrefutable bindings; the tour states an exhaustivity check (severity undocumented). No record update syntax documented. | [S7](#source-s7), [S12](#source-s12), [S17](#source-s17) |
| [F04](../features/f04.md) | partial | Library collections: immutable List (stable mergesort sortBy; get raises Exception[OutOfBounds]), mutable fixed-size Array (in-place unstable quicksort; get/set abort out of bounds), ordered balanced-tree Map/Set storing a comparison, and Dequeue. Hash map and priority queue not established. | [S6](#source-s6), [S27](#source-s27), [S28](#source-s28), [S29](#source-s29) |
| [F05](../features/f05.md) | partial | String/Char including Unicode literals, concatenation, generated display, substring/split and regex lexer example; byte/normalization guarantees unqualified. | [S10](#source-s10), [S15](#source-s15) |
| [F06](../features/f06.md) | partial | Int/Double and conversions have backend-specific bodies: remainder uses JS %, Chez modulo and LLVM srem. Full cross-backend edge equivalence unqualified. | [S9](#source-s9), [S10](#source-s10), [S18](#source-s18) |
| [F07](../features/f07.md) | partial | Functions/blocks are second-class by default: passed in braces, not returned. `box` makes a first-class value whose type records a capture set (`at {...}`), checked on unbox. | [S2](#source-s2), [S20](#source-s20), [S26](#source-s26) |
| [F08](../features/f08.md) | partial | Handlers can suspend computations; not a complete generator library claim. | [S6](#source-s6) |
| [F09](../features/f09.md) | partial | Typed positional and separate block arguments, uniform function call syntax and inferred type arguments; defaults/variadic/named parameters not established. | [S9](#source-s9) |
| [F10](../features/f10.md) | partial | Interfaces/objects compose behavior; invariant/access surface not fully reviewed. | [S8](#source-s8) |
| [F11](../features/f11.md) | partial | Object operations and record field access plus uniform free-function call syntax; no claim of subclass extension precedence. | [S8](#source-s8), [S9](#source-s9), [S12](#source-s12) |
| [F12](../features/f12.md) | language | Interfaces declare operations implemented by objects or handlers; name-based implicit parameters (?compare) are filled from same-named bindings, not type-class instances. | [S8](#source-s8), [S23](#source-s23) |
| [F13](../features/f13.md) | partial | Objects and boxed behavior support runtime choice; plugin lifecycle unreviewed. | [S2](#source-s2), [S8](#source-s8) |
| [F14](../features/f14.md) | unknown | No sufficient fresh evidence for the complete inheritance/delegation family in the inspected scope. | unverified |
| [F15](../features/f15.md) | partial | Explicit generic type parameters with inferred call type arguments; recursive return types and all value parameters need annotations. No bounded type parameters documented; operations are passed as (implicit) block parameters. | [S9](#source-s9), [S23](#source-s23) |
| [F16](../features/f16.md) | partial | Algebraic alternatives; broad structural narrowing not established. | [S7](#source-s7) |
| [F17](../features/f17.md) | unknown | No sufficient fresh evidence for the complete advanced type relations family in the inspected scope. | unverified |
| [F18](../features/f18.md) | partial | Nested namespaces and compiler module dependency aggregation; full export/visibility rules unqualified. | [S13](#source-s13), [S17](#source-s17) |
| [F19](../features/f19.md) | partial | Capture/region escape checks, not general exclusive borrowing. | [S2](#source-s2), [S4](#source-s4) |
| [F20](../features/f20.md) | partial | Regions bound state lifetime; external-resource finalization needs separate rules. | [S4](#source-s4) |
| [F21](../features/f21.md) | partial | Global references are GC-managed; collector/cycles behavior not qualified. | [S4](#source-s4) |
| [F22](../features/f22.md) | partial | Backend-specific FFI; honest capture annotations remain programmer responsibility. | [S5](#source-s5) |
| [F23](../features/f23.md) | language | Exception[E] effect with raise and report/ignore/default/finalize handlers; Result[A, E] reifies it (result/value); panic is a fatal error that cannot be caught. | [S3](#source-s3), [S18](#source-s18), [S30](#source-s30), [S31](#source-s31) |
| [F24](../features/f24.md) | partial | Effect sets are capability requirements. Contextual effect polymorphism lets block arguments use effects handled where the block is written, with no effect variables in documented signatures; bidirectional operations may require effects at their call site. Not OS authorization; an empty effect set does not imply purity. | [S2](#source-s2), [S3](#source-s3), [S21](#source-s21), [S22](#source-s22), [S25](#source-s25) |
| [F25](../features/f25.md) | partial | Promise/await library composes direct-style asynchronous IO; scheduler demonstrates cooperative fork/yield. Cancellation and fail-fast sibling cleanup unqualified. | [S6](#source-s6), [S14](#source-s14) |
| [F26](../features/f26.md) | partial | Yield/fork queue example; multicore synchronization/backpressure unreviewed. | [S6](#source-s6) |
| [F27](../features/f27.md) | unknown | No sufficient fresh evidence for the complete distributed recovery family in the inspected scope. | unverified |
| [F28](../features/f28.md) | partial | Generated display plus interpolation elaborated through write/splice effects; general macro/staging system not established. | [S10](#source-s10), [S18](#source-s18) |
| [F29](../features/f29.md) | partial | Compiler-supplied SourcePosition call-site metadata; general reflection not established. | [S18](#source-s18) |
| [F30](../features/f30.md) | partial | Node filesystem and typed IO errors with direct-style/promise APIs; browser tour uses a stub, not real filesystem access. Database/crypto breadth unqualified. | [S14](#source-s14) |
| [F31](../features/f31.md) | partial | Compiler npm distribution; not evidence of an Effekt package ecosystem. | [S1](#source-s1) |
| [F32](../features/f32.md) | partial | REPL/LSP and shared frontend; cache design explicitly preserves identity-dependent symbol associations through typing. | [S1](#source-s1), [S17](#source-s17) |
| [F33](../features/f33.md) | partial | Current pipeline selects JS, Chez variants and LLVM, with backend validation hooks; portability/performance unmeasured. | [S17](#source-s17) |
| [F34](../features/f34.md) | partial | Capture/type diagnostics offer machine context; safe edits and AI advantage untested. | [S1](#source-s1), [S2](#source-s2) |

## Source S1

[Getting started](https://effekt-lang.org/docs)

Inspected: Scala compiler, JS output, REPL and LSP workflow.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Captures](https://effekt-lang.org/tour/captures)

Inspected: Second-class blocks, boxing, captures versus effects, escaping capabilities.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Effect safety](https://effekt-lang.org/docs/concepts/effect-safety)

Inspected: Required/provided effects, relative purity and callback counterexample.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Regions](https://effekt-lang.org/tour/regions)

Inspected: Resumption state restoration, scoped allocation, global GC references.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Foreign interface](https://effekt-lang.org/tour/ffi)

Inspected: Extern capture declarations and backend implementations.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S6

[Scheduler](https://effekt-lang.org/docs/casestudies/scheduler)

Inspected: Yield/fork/exit queue and continuation-scoped scheduling.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S7

[Data and objects](https://effekt-lang.org/tour/adts)

Inspected: Algebraic data, recursive constructors and matching.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S8

[Objects](https://effekt-lang.org/tour/objects)

Inspected: Interfaces, implementations and block/object distinction.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S9

[Functions](https://effekt-lang.org/tour/functions)

Inspected: Typed positional parameters, inferred/explicit generic arguments, uniform function call syntax, nested functions and top-level-only mutual recursion.

Limits: Rolling primary documentation, not release-pinned execution or universal library/backend guarantee.

## Source S10

[Values](https://effekt-lang.org/tour/values)

Inspected: Scalar literals including Unicode chars; string concatenation, display and generated show fallback.

Limits: Rolling primary documentation, not release-pinned execution or universal library/backend guarantee.

## Source S11

[Loops](https://effekt-lang.org/tour/loops)

Inspected: Native while/else and standard-library loop/each/repeat with handler-based Control break/continue.

Limits: Rolling primary documentation, not release-pinned execution or universal library/backend guarantee.

## Source S12

[Tuples and records](https://effekt-lang.org/tour/records)

Inspected: Tuple/named record construction, matching, irrefutable bindings and field access.

Limits: Rolling primary documentation, not release-pinned execution or universal library/backend guarantee.

## Source S13

[Namespaces](https://effekt-lang.org/tour/namespaces)

Inspected: Nested function/type/effect namespaces and qualification; scope-ending shorthand.

Limits: Rolling primary documentation, not release-pinned execution or universal library/backend guarantee.

## Source S14

[Asynchronous IO](https://effekt-lang.org/tour/io)

Inspected: Direct-style filesystem calls, typed IO errors, promise boxing/await and interleaved swaps; explicit browser stub versus Node-only filesystem.

Limits: Rolling primary documentation, not release-pinned execution or universal library/backend guarantee.

## Source S15

[Compiler frontend case studies](https://effekt-lang.org/docs/casestudies/frontend)

Inspected: Pull lexer, regex/string processing, parser combinators and backtracking through handler order; pretty-printer introduction explicitly disclaims linear/bounded behavior. Not the compiler implementation itself.

Limits: Rolling primary documentation, not release-pinned execution or universal library/backend guarantee.

## Source S16

[Effekt implementation overview](https://effekt-lang.org/docs/implementation)

Inspected: 2022 architecture diagram: shared frontend, capability passing, Core and Machine IR.

Limits: Historical diagram; backend availability cross-checked with current Compiler.scala, not inferred from the diagram.

## Source S17

[Effekt compiler pipeline source](https://raw.githubusercontent.com/effekt-lang/effekt/main/effekt/shared/src/main/scala/effekt/Compiler.scala)

Inspected: Frontend/middle/backend phases, wellformedness, capability/capture elaboration, module aggregation, cache identity comments and virtualized input hooks.

Limits: One orchestration file, not proof of every pass or backend correctness; rolling main.

## Source S18

[Effekt common core library source](https://raw.githubusercontent.com/effekt-lang/effekt/main/libraries/common/effekt.effekt)

Inspected: Backend-specific arithmetic/conversions, SourcePosition, string interpolation effects, C extern declarations and loop helpers.

Limits: Selected definitions, not host numeric specifications or executed backend equivalence.

## Source S19

[Effekt project repository](https://github.com/effekt-lang/effekt)

Inspected: Research-language status, build and documentation entry points, changing implementation warning.

Limits: Project scope evidence, not benchmark or production maturity certification.

## Source S20

[Computations tour](https://effekt-lang.org/tour/computation)

Inspected: 2026-10-12: Values versus computations; all functions second-class; block parameters in braces; box/unbox and `at {...}` types; contextual effect polymorphism of myMap.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.

## Source S21

[Effect polymorphism concept page](https://effekt-lang.org/docs/concepts/effect-polymorphism)

Inspected: 2026-10-12: Contextual effect polymorphism: `{ f: String => Unit / {} }` imposes no requirement on the callee; effects used by the block are handled in its lexical scope; unhandled effects do not type-check.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.

## Source S22

[Bidirectional effects concept page](https://effekt-lang.org/docs/concepts/bidirectional)

Inspected: 2026-10-12: Operations declared with their own effects (def port(): Int / { exc }); the handler may trigger exc at the operation's call site.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.

## Source S23

[Name-based implicits tour](https://effekt-lang.org/tour/name-based-implicits)

Inspected: 2026-10-12: `?compare` style implicit block/value parameters filled from a same-named binding at the call site; explicit override; propagation; sourcePosition/callId special names.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.

## Source S24

[Effects tour](https://effekt-lang.org/tour/effects)

Inspected: 2026-10-12: interface/effect declarations, do, try/with, resume zero/one/many times, inferred `/ { Exception }` result effects, filter forwarding to an outer handler.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.

## Source S25

[Effects as Capabilities (OOPSLA 2020)](https://2020.splashcon.org/details/splash-2020-oopsla/2/Effects-as-Capabilities-Effect-Handlers-and-Lightweight-Effect-Polymorphism)

Inspected: 2026-10-12: Abstract (Brachthäuser, Schuster, Ostermann): effect types as required capabilities, all functions second-class for effect safety, simplified effect polymorphism, System Xi capability-passing semantics.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.

## Source S26

[Effects, Capabilities, and Boxes (OOPSLA 2022)](https://pl.cs.uni-tuebingen.de/publications/brachthaeuser22effects/)

Inspected: 2026-10-12: Abstract: second-class functions by default; boxed values lift the restriction at the cost of tracking degree-of-impurity in types; System C soundness and implementation.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.

## Source S27

[Effekt list library source](https://github.com/effekt-lang/effekt/blob/main/libraries/common/list.effekt)

Inspected: 2026-10-12: List Nil/Cons definition, stable mergesort sortBy (not stack-safe), find, indexOf with eq block, partition, filter, map, foreach, get raising Exception[OutOfBounds], take/drop, zip.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.

## Source S28

[Effekt array library source](https://github.com/effekt-lang/effekt/blob/main/libraries/common/array.effekt)

Inspected: 2026-10-12: Mutable 0-indexed fixed-size Array; array(size, init), unsafeAllocate (undefined values), get/set abort out of bounds, resize/sliced return new arrays, in-place unstable quicksort, copy.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.

## Source S29

[Effekt map library source](https://github.com/effekt-lang/effekt/blob/main/libraries/common/map.effekt)

Inspected: 2026-10-12: Ordered finite immutable Map backed by balanced binary trees; stored `?compare: (K, K) => Ordering at {}`; in-order traversal; genericCompare variants JS-only.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.

## Source S30

[Effekt exception library source](https://github.com/effekt-lang/effekt/blob/main/libraries/common/exception.effekt)

Inspected: 2026-10-12: Exception[E] interface with raise(exception, msg); MissingValue/OutOfBounds/RuntimeError/WrongFormat records; report/ignore/default/finalize handlers and on[E] proxy.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.

## Source S31

[Effekt result library source](https://github.com/effekt-lang/effekt/blob/main/libraries/common/result.effekt)

Inspected: 2026-10-12: Result[A, E] (Error(exception, msg) / Success(a)) as reification of Exception[E]; result{...} reifies, value(r) re-raises, toOption.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.

## Source S32

[npm registry metadata for @effekt-lang/effekt](https://registry.npmjs.org/@effekt-lang/effekt/latest)

Inspected: 2026-10-12: Latest dist version 0.82.0 on 2026-10-12.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.

## Source S33

[Effekt GitHub releases](https://github.com/effekt-lang/effekt/releases)

Inspected: 2026-10-12: Weekly v0.7x releases; v0.79.0 (31 Aug, year not shown) marked Latest at fetch time, notes include map/set/dictionary speed-ups and AArch64 extern calling-convention fix.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.
