# Effekt research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/effekt.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-03 UTC. Scope: Rolling Effekt tour/case studies and main-branch compiler/core-library source retrieved 2026-10-03, not a release pin. The 2022 implementation diagram is historical and cross-checked against current source; research-level project, not production qualification.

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

Documented bounded language/library and compiler-architecture review, independently of execution. Inheritance, advanced type relations and distributed recovery remain unestablished; external finalization and cancellation need consumer-specific contracts [S4](#source-s4), [S6](#source-s6), [S14](#source-s14). Numeric equivalence and per-pass correctness are future tests, not current claims [S17](#source-s17), [S18](#source-s18). The project itself warns of research-level change; no production or AI advantage is certified [S19](#source-s19).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Functions, bindings, scalar expressions and conditionals. | [S3](#source-s3), [S7](#source-s7) |
| [F02](../features/f02.md) | partial | Native while/else; library loop, each and repeat handle Control break/continue. Not a claim of all syntactic loop forms. | [S11](#source-s11) |
| [F03](../features/f03.md) | partial | Tuples/records/variants and matching; compiler schedules exhaustivity/non-escape checking, but individual diagnostics not audited. | [S7](#source-s7), [S12](#source-s12), [S17](#source-s17) |
| [F04](../features/f04.md) | partial | Lists and scheduler deque; complete collection contracts unreviewed. | [S6](#source-s6), [S7](#source-s7) |
| [F05](../features/f05.md) | partial | String/Char including Unicode literals, concatenation, generated display, substring/split and regex lexer example; byte/normalization guarantees unqualified. | [S10](#source-s10), [S15](#source-s15) |
| [F06](../features/f06.md) | partial | Int/Double and conversions have backend-specific bodies: remainder uses JS %, Chez modulo and LLVM srem. Full cross-backend edge equivalence unqualified. | [S9](#source-s9), [S10](#source-s10), [S18](#source-s18) |
| [F07](../features/f07.md) | partial | Blocks are second-class; boxed computations become captured first-class values. | [S2](#source-s2) |
| [F08](../features/f08.md) | partial | Handlers can suspend computations; not a complete generator library claim. | [S6](#source-s6) |
| [F09](../features/f09.md) | partial | Typed positional and separate block arguments, uniform function call syntax and inferred type arguments; defaults/variadic/named parameters not established. | [S9](#source-s9) |
| [F10](../features/f10.md) | partial | Interfaces/objects compose behavior; invariant/access surface not fully reviewed. | [S8](#source-s8) |
| [F11](../features/f11.md) | partial | Object operations and record field access plus uniform free-function call syntax; no claim of subclass extension precedence. | [S8](#source-s8), [S9](#source-s9), [S12](#source-s12) |
| [F12](../features/f12.md) | language | Interfaces describe operations supplied by objects/capabilities. | [S8](#source-s8) |
| [F13](../features/f13.md) | partial | Objects and boxed behavior support runtime choice; plugin lifecycle unreviewed. | [S2](#source-s2), [S8](#source-s8) |
| [F14](../features/f14.md) | unknown | No sufficient fresh evidence for the complete inheritance/delegation family in the inspected scope. | unverified |
| [F15](../features/f15.md) | partial | Explicit generic type parameters with inferred call type arguments; recursive return types and all value parameters need annotations. | [S9](#source-s9) |
| [F16](../features/f16.md) | partial | Algebraic alternatives; broad structural narrowing not established. | [S7](#source-s7) |
| [F17](../features/f17.md) | unknown | No sufficient fresh evidence for the complete advanced type relations family in the inspected scope. | unverified |
| [F18](../features/f18.md) | partial | Nested namespaces and compiler module dependency aggregation; full export/visibility rules unqualified. | [S13](#source-s13), [S17](#source-s17) |
| [F19](../features/f19.md) | partial | Capture/region escape checks, not general exclusive borrowing. | [S2](#source-s2), [S4](#source-s4) |
| [F20](../features/f20.md) | partial | Regions bound state lifetime; external-resource finalization needs separate rules. | [S4](#source-s4) |
| [F21](../features/f21.md) | partial | Global references are GC-managed; collector/cycles behavior not qualified. | [S4](#source-s4) |
| [F22](../features/f22.md) | partial | Backend-specific FFI; honest capture annotations remain programmer responsibility. | [S5](#source-s5) |
| [F23](../features/f23.md) | language | User-defined exception effects and handlers. | [S3](#source-s3) |
| [F24](../features/f24.md) | partial | Effect requirements and captured capabilities; not OS authorization. | [S2](#source-s2), [S3](#source-s3) |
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
