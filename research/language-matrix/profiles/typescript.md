# TypeScript research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/typescript.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling official handbook/design wiki inspected 2026-10-03; checker configuration and compiler version must be pinned for execution. JavaScript host features are inherited, not owned by TypeScript. 2026-10-12 check: current releases are TypeScript 6.0 (2026-03-23; last JavaScript-codebase compiler, strict on by default, ES5 target and downlevelIteration deprecated) and TypeScript 7.0 (2026-07-08; native Go port announced as 6.0-compatible checking with stated exceptions, no compiler API until 7.1) [S21,S22]; no compiler executed. Cells unchanged except F33/F16 notes; review implementation/open_questions updated for the shipped native port.

[Source record](../records/typescript.json)

## Design

An erasable structural checker deliberately fits JavaScript patterns and compatibility constraints. This is a valuable gradual-adoption strategy, not a claim of universally sound or runtime-validated types [S5](#source-s5).

## Implementation

Mapped and conditional types extend the checker; runtime semantics remain JavaScript. Options and type escape hatches matter. No compiler was run or performance inference made from the native compiler port, which shipped as TypeScript 7.0 on 2026-07-08 [S21](#source-s21). [S5](#source-s5), [S19](#source-s19), [S20](#source-s20)

## Strengths

Expressive descriptions of existing APIs, local inference and flow refinement can expose mistakes without requiring a new application runtime. [S1](#source-s1), [S2](#source-s2), [S9](#source-s9)

## Tradeoffs

Complex type expressions can impose diagnostic and maintenance costs. Structural compatibility admits deliberate unsound cases; any disables useful checking. A declaration file is not an input decoder. [S1](#source-s1), [S3](#source-s3), [S5](#source-s5)

## Worked boundary

A truthiness guard can discard valid empty strings. A structurally accepted value or asserted type can still violate live input expectations; Node permissions also do not become a hostile-code sandbox. ToArray<string | number> can produce string[] | number[], while a tuple-wrapped test produces (string | number)[]. infer over overloads observes the last signature rather than resolving a call. [S2](#source-s2), [S3](#source-s3), [S7](#source-s7), [S19](#source-s19)

## Alternatives

Compare nominal APIs and explicit variants with structural narrowing; compare handwritten decoders and generated checked adapters with declarations-only as an intentionally inadequate boundary control.

## ANVL implications

B2/B4/B7 retain actual input validation; B8 measures repair cost and type-computation diagnostics; B9 pins schema/config identities. Transfer ergonomic lessons only when they preserve approved ANVL invariants.

## Experiment

Unrun: missing/null/empty/zero/false/wrong-kind corpus, changed schema, incompatible callback and unchecked index. Freeze checker options and independent input oracle; accepting forbidden input or rejecting valid false-like input falsifies equivalence before measuring tokens/checker time. B4 adds union-distribution, overloaded-return and renamed-key fixtures with independently expected accepted/rejected clients.

## AI native considerations

Hypothesis: machine-readable API types improve agent context. Require independently correct runtime results and stale-schema negatives; optional Effect-like libraries remain libraries, not language-wide effect/authority proofs. [S1](#source-s1), [S5](#source-s5)

## Open questions

Runtime/declaration/schema versions and compiler options must be pinned; TypeScript 7.0 announces 6.0-compatible checking with stated exceptions (template-literal inference, removed options) [S21](#source-s21), but parity was not executed; durable supervision remains uninspected. Existing Effect/Convex research is separate evidence, not TypeScript-wide semantics.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | JavaScript bindings, expressions and calls receive static checking; emitted execution remains host JavaScript. | [S1](#source-s1), [S5](#source-s5) |
| [F02](../features/f02.md) | language | JavaScript loops and abrupt completion are inherited; annotations do not replace their runtime control-flow rules. | [S6](#source-s6) |
| [F03](../features/f03.md) | partial | Typed tuples/objects and discriminated unions; exhaustiveness depends on the encoded checks. | [S1](#source-s1), [S2](#source-s2) |
| [F04](../features/f04.md) | language | JS arrays plus generic typed Map/Set interfaces; indexed/collection mutation remains JavaScript behavior. | [S1](#source-s1), [S18](#source-s18) |
| [F05](../features/f05.md) | partial | JS UTF-16 strings and RegExp; byte-buffer operations are host/typed-array facilities. | [S16](#source-s16) |
| [F06](../features/f06.md) | partial | JS Number and BigInt, not arbitrary precision decimal or general SIMD types; safe Number integers stop at 2^53-1. | [S17](#source-s17) |
| [F07](../features/f07.md) | language | Typed functions over JS callables. | [S1](#source-s1) |
| [F08](../features/f08.md) | language | JS iterator/generator and async iteration forms are supported; no compiler-owned scheduler. | [S6](#source-s6), [S9](#source-s9) |
| [F09](../features/f09.md) | language | Default/optional/rest parameters and destructured option objects; no distinct named-argument call syntax. | [S9](#source-s9) |
| [F10](../features/f10.md) | language | Constructors and classes support encapsulation; TS private is soft while # fields retain runtime privacy. | [S8](#source-s8) |
| [F11](../features/f11.md) | language | Instance/static methods and get/set accessors; object extension follows JS semantics. | [S8](#source-s8) |
| [F12](../features/f12.md) | language | Structural interfaces constrain required members; assignability allows deliberate compatibility relaxations rather than universal soundness. | [S3](#source-s3) |
| [F13](../features/f13.md) | language | Interface-typed heterogeneous values dispatch to object methods; declarations add static checking, not new runtime dispatch. | [S8](#source-s8), [S3](#source-s3) |
| [F14](../features/f14.md) | language | Classes extend a base class and override methods; structural types coexist with prototype inheritance. | [S8](#source-s8) |
| [F15](../features/f15.md) | language | Generic function/type parameters preserve argument relationships and enable inference; constraints determine allowed operations, without runtime specialization. | [S9](#source-s9), [S4](#source-s4), [S5](#source-s5) |
| [F16](../features/f16.md) | language | Unions, narrowing and optional/null types with configuration-sensitive checking; strict checking is the default from 6.0. | [S1](#source-s1), [S2](#source-s2), [S22](#source-s22) |
| [F17](../features/f17.md) | language | Conditional types use extends/infer and can distribute over unions; mapped types transform keyed shapes and readonly/optional modifiers. | [S19](#source-s19), [S20](#source-s20) |
| [F18](../features/f18.md) | language | ESM import/export plus compile-time type-only structure; actual file resolution follows the configured host. | [S11](#source-s11) |
| [F19](../features/f19.md) | partial | readonly limits writes through one typed view, but mutable aliases can change it; no ownership/borrow guarantee. | [S15](#source-s15) |
| [F20](../features/f20.md) | language | using and await using invoke disposal at scope exit in reverse order; target support/polyfills must be pinned. | [S10](#source-s10) |
| [F21](../features/f21.md) | language | JS engines manage shared/cyclic object graphs by tracing reachability; V8 collector details are implementation-specific. | [S13](#source-s13) |
| [F22](../features/f22.md) | partial | Typed buffers/shared-memory worker interfaces exist; raw native ABI/freestanding access is outside TypeScript. | [S14](#source-s14) |
| [F23](../features/f23.md) | language | JS throw/try/finally plus explicit union results/absence; disposal failures preserve suppressed errors. | [S10](#source-s10), [S2](#source-s2), [S6](#source-s6) |
| [F24](../features/f24.md) | partial | Static annotations do not grant authority or validate runtime inputs; host enforcement is separate. | [S5](#source-s5), [S7](#source-s7) |
| [F25](../features/f25.md) | partial | Promises/async-await provide asynchronous sequencing; structured cancellation requires a host/library contract. | [S10](#source-s10), [S14](#source-s14) |
| [F26](../features/f26.md) | library | Node worker_threads provides parallel isolates, message channels and shared ArrayBuffers; not arbitrary shared JS objects. | [S14](#source-s14) |
| [F27](../features/f27.md) | unknown | Worker exit/error signals are documented; a chosen durable supervision/upgrade library has not been reviewed. | unverified |
| [F28](../features/f28.md) | partial | Checker-level conditional/mapped transformations are erased; they are not arbitrary compile-time execution or runtime optimization. | [S19](#source-s19), [S20](#source-s20), [S5](#source-s5) |
| [F29](../features/f29.md) | partial | JS classes/properties are introspectable; erased TS interfaces are not runtime schemas. | [S8](#source-s8), [S5](#source-s5) |
| [F30](../features/f30.md) | partial | Host APIs such as file IO and workers are available; external declarations do not verify their runtime contracts. | [S10](#source-s10), [S14](#source-s14) |
| [F31](../features/f31.md) | tooling | npm clean install enforces lock/manifest consistency; flags and script authority remain separate. | [S12](#source-s12), [S11](#source-s11) |
| [F32](../features/f32.md) | tooling | Checker diagnostics and module modeling support editors; host test tooling remains independent. | [S1](#source-s1), [S11](#source-s11) |
| [F33](../features/f33.md) | partial | Emits JS for chosen runtime; does not itself establish native/embedded support. The 7.0 compiler is itself a native Go port, but its output remains JavaScript. | [S5](#source-s5), [S21](#source-s21) |
| [F34](../features/f34.md) | partial | Structured types/checker feedback can assist repair; no safe-edit or agent-productivity guarantee. | [S1](#source-s1), [S5](#source-s5) |

## Source S1

[Everyday types](https://www.typescriptlang.org/docs/handbook/2/everyday-types.html)

Inspected: Arrays, object/function types, inference and any escape hatch.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[Narrowing](https://www.typescriptlang.org/docs/handbook/2/narrowing.html)

Inspected: Flow/equality/truthiness discrimination and empty-string counterexample.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Type compatibility](https://www.typescriptlang.org/docs/handbook/type-compatibility.html)

Inspected: Structural assignment and explicitly admitted unsoundness.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Types from types](https://www.typescriptlang.org/docs/handbook/2/types-from-types.html)

Inspected: Generic, indexed, mapped, conditional and template-literal type operations.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Design goals](https://github.com/microsoft/TypeScript/wiki/TypeScript-Design-Goals)

Inspected: Erasure, JS compatibility and deliberate non-goals for soundness/runtime/build pipeline.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[ECMAScript statements](https://tc39.es/ecma262/multipage/ecmascript-language-statements-and-declarations.html)

Inspected: Inherited loop/abrupt-completion semantics, not an independent TS runtime.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[Node permissions](https://nodejs.org/api/permissions.html)

Inspected: Host authority limitations inherited when deploying on Node.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S8

[Class semantics](https://www.typescriptlang.org/docs/handbook/2/classes.html)

Inspected: Construction, methods/getters, inheritance, TS private versus runtime # privacy.

Limits: Selected documentary review, no runtime execution.

## Source S9

[Function semantics](https://www.typescriptlang.org/docs/handbook/2/functions.html)

Inspected: Optional/default/rest parameters, generic functions and destructuring.

Limits: Selected documentary review, no runtime execution.

## Source S10

[Explicit resource management](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-5-2.html)

Inspected: using/await using, reverse disposal and SuppressedError; target polyfill caveat is release-era.

Limits: Selected documentary review, no runtime execution.

## Source S11

[Host-defined modules](https://www.typescriptlang.org/docs/handbook/modules/theory.html)

Inspected: ESM/CJS, module/moduleResolution and host-defined specifier resolution.

Limits: Selected documentary review, no runtime execution.

## Source S12

[npm clean install](https://docs.npmjs.com/cli/v11/commands/npm-ci/)

Inspected: Frozen lock mismatch errors, installation flags and script controls.

Limits: Selected documentary review, no runtime execution.

## Source S13

[V8 tracing collector](https://v8.dev/blog/trash-talk)

Inspected: Historical Orinoco reachability tracing, generations, sweeping/compaction.

Limits: Specific implementation design; other JS engines need their own runtime evidence.

## Source S14

[Node worker threads](https://nodejs.org/api/worker_threads.html)

Inspected: Parallel workers, clone/transfer/share modes and abrupt termination.

Limits: Selected documentary review, no runtime execution.

## Source S15

[Readonly and aliasing](https://www.typescriptlang.org/docs/handbook/2/objects.html)

Inspected: Shallow readonly checks and documented mutable-alias counterexample.

Limits: Selected documentary review, no runtime execution.

## Source S16

[ECMAScript text processing](https://tc39.es/ecma262/multipage/text-processing.html)

Inspected: UTF-16 code units/code points and Unicode-regexp modes.

Limits: Selected documentary review, no runtime execution.

## Source S17

[ECMAScript numbers](https://tc39.es/ecma262/multipage/numbers-and-dates.html)

Inspected: Safe integer limit and Number/BigInt arithmetic sections.

Limits: Selected documentary review, no runtime execution.

## Source S18

[ECMAScript keyed collections](https://tc39.es/ecma262/multipage/keyed-collections.html)

Inspected: Map/Set surface and SameValueZero key identity.

Limits: Selected documentary review, no runtime execution.

## Source S19

[Conditional type semantics](https://www.typescriptlang.org/docs/handbook/2/conditional-types.html)

Inspected: Conditional constraint branches, infer extraction, last-overload inference and distributivity with tuple-wrapped opt-out.

Limits: Selected documentary review, no runtime execution.

## Source S20

[Mapped type semantics](https://www.typescriptlang.org/docs/handbook/2/mapped-types.html)

Inspected: Key iteration, readonly/optional modifier addition/removal, as key remapping and never filtering.

Limits: Selected documentary review, no runtime execution.

## Source S21

[TypeScript 7.0 announcement](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/)

Inspected: 2026-07-08 release post: native Go port, 6.0-compatible checking claim and exceptions (template-literal code-point inference, reworked JS checking), removed options, changed defaults, no API until 7.1.

Limits: Fetched 2026-10-12; documentary review only, no compiler or runtime execution. Speed figures are author-reported; compatibility claims are not executed parity evidence.

## Source S22

[TypeScript 6.0 announcement](https://devblogs.microsoft.com/typescript/announcing-typescript-6-0/)

Inspected: 2026-03-23 release post: last JavaScript-codebase release, es2025 target/lib, Temporal and Map upsert declarations, strict default, deprecations (ES5 target, downlevelIteration, node10 resolution, alwaysStrict false).

Limits: Fetched 2026-10-12; documentary review only, no compiler or runtime execution. Deprecations can be silenced in 6.0 only; 7.0 rejects them.
