# JavaScript research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/javascript.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling ECMAScript draft displayed 2027; selected stable mechanisms and Node v26.10.0 host docs, not universal engine support. Inherited Node 24 witnesses kept separate. 2026-10-12 check: rolling draft still displays ECMAScript 2027; the 2026 snapshot (17th edition) exists. TC39 finished-proposal list rechecked: explicit resource management and Temporal are Stage 4 for ES2027; Record & Tuple withdrawn; pattern matching Stage 1; decorators Stage 2.7 [S15,S16]. F20 corrected; F03 note extended; priority detail questions filled.

[Source record](../records/javascript.json)

## Design

ECMAScript separates a dynamic object/function language from host services. Object protocols enable concise libraries, while backward-compatible coercion and property behavior form observable semantics. [S1](#source-s1), [S2](#source-s2), [S3](#source-s3)

## Implementation

Node workers are a particular host implementation, not the definition of JavaScript concurrency. The language's CopyDataProperties operation invokes value reads rather than cloning descriptors. Prior 2026-09-29 Node 24 traces are inherited evidence for four specific cleanup/copy observations, not a new run. [S3](#source-s3), [S4](#source-s4)

## Strengths

Composable functions, iterators and object protocols; portable host integration and a broad surface for asynchronous application APIs. [S1](#source-s1), [S4](#source-s4), [S12](#source-s12)

## Tradeoffs

Property access can execute code; copying may retain aliases. Host/version differences affect resolution, authority and threading. Dynamic convenience increases runtime-validation obligations. [S3](#source-s3), [S4](#source-s4), [S5](#source-s5)

## Worked boundary

Object spread can invoke a getter and preserve a nested alias. Worker transfer versus shared memory are distinct histories. Node explicitly says its permissions do not contain malicious code [S5](#source-s5). [S3](#source-s3), [S4](#source-s4), [S5](#source-s5)

## Alternatives

Compare explicit copy/borrow operations, checked foreign adapters and constrained host grants; use TypeScript as a separate static-checking layer rather than assuming it changes runtime validation.

## ANVL implications

B2/B3/B6 reuse copy/consumption/cleanup cases; B7 separates host authority from language types; B8 compares deterministic semantic queries with text-only repair. Do not import coercion or unsound host security assumptions.

## Experiment

Unrun expansion: getter side effects, aliased nested updates, worker transfer-after-use and a denied host action. Independent literal traces must detect a descriptor-copy substitution, accidental shared mutation or authority bypass before measuring ergonomics.

## AI native considerations

Hypothesis: abundant tooling may aid agents, but protocol-hidden effects and multiple hosts require exact context. F34 remains unqualified; evaluate verified changes under a fixed host and permissions, not marketing labels. [S7](#source-s7), [S8](#source-s8), [S9](#source-s9)

## Open questions

This is a scoped ECMAScript/Node documentary profile, not universal engine conformance. A durable-supervision framework, advanced optional type-tool relations and native-addon isolation remain unqualified. Pin normative release, engine and host per experiment; no new runtime/AI measurements.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Lexical bindings, arithmetic, conditions and callable function objects form the dynamic core. | [S1](#source-s1), [S2](#source-s2) |
| [F02](../features/f02.md) | language | For/while and iterator loops support break/continue/return with specified abrupt-completion propagation. | [S2](#source-s2), [S3](#source-s3) |
| [F03](../features/f03.md) | partial | Object/array destructuring; exhaustive algebraic matching not established. Pattern matching is a Stage-1 proposal and the value-equality Record & Tuple proposal was withdrawn. | [S1](#source-s1), [S2](#source-s2), [S16](#source-s16) |
| [F04](../features/f04.md) | language | Arrays and keyed Map/Set collections; map identity follows SameValueZero rather than structural equality. | [S1](#source-s1), [S11](#source-s11) |
| [F05](../features/f05.md) | partial | UTF-16 string/code-point APIs and Unicode-regexp modes; byte/binary APIs additionally depend on host facilities. | [S10](#source-s10) |
| [F06](../features/f06.md) | partial | Number has a 53-bit safe-integer range; BigInt supplies arbitrary integers with distinct arithmetic rules, not implicit decimal precision. | [S14](#source-s14) |
| [F07](../features/f07.md) | language | First-class functions capture lexical environments; method definitions also record receiver/home-object behavior. | [S12](#source-s12) |
| [F08](../features/f08.md) | language | Generator functions and iterator protocols support demand-driven production; consuming loops have specified close behavior. | [S1](#source-s1), [S3](#source-s3) |
| [F09](../features/f09.md) | partial | Default/rest and destructured parameters support flexible positional APIs; object arguments provide named-field conventions rather than named-argument syntax. | [S12](#source-s12) |
| [F10](../features/f10.md) | language | Classes construct objects with instance/static fields and private-name encapsulation; field initializer failure is observable. | [S12](#source-s12) |
| [F11](../features/f11.md) | language | Instance/static methods and get/set accessors execute ordinary function bodies; property-like syntax can therefore invoke behavior. | [S12](#source-s12) |
| [F12](../features/f12.md) | tooling | Optional TypeScript/JSDoc checking can describe structural callable/object contracts; JavaScript execution does not enforce them. | [S9](#source-s9) |
| [F13](../features/f13.md) | language | Object/prototype property lookup provides runtime dispatch for heterogeneous receiver APIs; no static interface is required. | [S12](#source-s12), [S13](#source-s13) |
| [F14](../features/f14.md) | language | Class heritage constructs prototype/constructor inheritance chains; overriding uses ordinary method/property lookup. | [S12](#source-s12) |
| [F15](../features/f15.md) | tooling | Optional checker annotations relate generic arguments; the underlying JS function remains dynamically reused, not specialized. | [S9](#source-s9) |
| [F16](../features/f16.md) | tooling | Optional checker analysis describes union/nullable object shapes; runtime external values still need validation. | [S9](#source-s9) |
| [F17](../features/f17.md) | unknown | Optional JSDoc checking is established, but associated types, GADT-style refinement and advanced checker computation are not qualified in this JavaScript profile. | unverified |
| [F18](../features/f18.md) | partial | Modules exist; host resolution/package identity is separate. | [S1](#source-s1) |
| [F19](../features/f19.md) | partial | Host buffer transfer offers a narrow ownership operation, not general static borrowing. | [S4](#source-s4) |
| [F20](../features/f20.md) | language | using/await using declarations (Explicit Resource Management, full Stage 4 in 2026-05 after conditional Stage 4 in 2025-05, expected in ES2027 and present in the rolling draft) dispose scoped resources; iterator closure remains a separate cleanup rule. Engine/host support must be pinned. | [S15](#source-s15), [S3](#source-s3) |
| [F21](../features/f21.md) | language | Tracing GC collects unreachable object graphs, including cycles; V8 timing/heuristics are not universal JS guarantees. | [S6](#source-s6) |
| [F22](../features/f22.md) | partial | Typed/shared buffer surface is distinct from unrestricted native pointers or freestanding execution. | [S1](#source-s1), [S4](#source-s4) |
| [F23](../features/f23.md) | language | Throw/catch and completion propagation; cleanup can alter outcomes. | [S2](#source-s2), [S3](#source-s3) |
| [F24](../features/f24.md) | partial | Node process permissions restrict trusted-code accidents, not malicious-code containment. | [S5](#source-s5) |
| [F25](../features/f25.md) | partial | Async/promise surface; structured cancellation is host/library-dependent. | [S1](#source-s1) |
| [F26](../features/f26.md) | library | Node workers message, transfer buffers and share memory; synchronization still matters. | [S4](#source-s4) |
| [F27](../features/f27.md) | unknown | Selected sources do not establish this complete capability bundle; retain as an explicit review question, not absence. | unverified |
| [F28](../features/f28.md) | partial | Dynamic evaluation and reflective object surface are not compile-time macros. | [S1](#source-s1) |
| [F29](../features/f29.md) | language | Reflect exposes dynamic call/construct, property descriptors, gets and keys; reflective access is not automatically free of user-code execution. | [S13](#source-s13), [S3](#source-s3) |
| [F30](../features/f30.md) | partial | Node supplies host resources behind permissions; ECMAScript itself is not a complete I/O platform. | [S5](#source-s5) |
| [F31](../features/f31.md) | tooling | npm locks and ci support repeatable resolution; dependency scripts and host configuration still need authority policy. | [S7](#source-s7) |
| [F32](../features/f32.md) | tooling | Node has an integrated test runner with filtering and lifecycle hooks; formatter/editor choices are separate. | [S8](#source-s8) |
| [F33](../features/f33.md) | partial | Host-defined implementations support varied deployment; native/embedded costs unmeasured. | [S1](#source-s1), [S4](#source-s4) |
| [F34](../features/f34.md) | partial | Optional type diagnostics and frozen package resolution aid agents; neither proves trusted inputs or safe repairs. | [S9](#source-s9), [S7](#source-s7) |

## Source S1

[ECMAScript overview](https://tc39.es/ecma262/multipage/overview.html)

Inspected: Language/host separation and indexed object/type/module/memory surfaces; overview only.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[ECMAScript statements](https://tc39.es/ecma262/multipage/ecmascript-language-statements-and-declarations.html)

Inspected: Iteration grammar and abrupt-completion handling.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[ECMAScript abstract operations](https://tc39.es/ecma262/multipage/abstract-operations.html)

Inspected: CopyDataProperties and iterator closure; getter effects and value-copy boundaries.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Node worker threads](https://nodejs.org/api/worker_threads.html)

Inspected: Worker execution, message exchange and ArrayBuffer transfer/shared memory.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Node permissions](https://nodejs.org/api/permissions.html)

Inspected: Process permission modes and explicit non-containment of malicious code.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[V8 garbage collection](https://v8.dev/blog/trash-talk)

Inspected: Historical generational tracing, reachability and compaction tradeoffs.

Limits: Selected documentary review, no runtime execution.

## Source S7

[npm clean install](https://docs.npmjs.com/cli/v11/commands/npm-ci/)

Inspected: Locked manifest consistency and script-control configuration.

Limits: Selected documentary review, no runtime execution.

## Source S8

[Node test runner](https://nodejs.org/api/test.html)

Inspected: Test selection, subtests, hooks and CLI filter behavior.

Limits: Selected documentary review, no runtime execution.

## Source S9

[Type-checking JavaScript](https://www.typescriptlang.org/docs/handbook/type-checking-javascript-files.html)

Inspected: Optional TS/JSDoc analysis, inferred properties and differences from .ts checking.

Limits: Selected documentary review, no runtime execution.

## Source S10

[ECMAScript text](https://tc39.es/ecma262/multipage/text-processing.html)

Inspected: UTF-16 indexing/iteration, Unicode-regexp modes and non-inverse case conversion.

Limits: Selected documentary review, no runtime execution.

## Source S11

[ECMAScript Map/Set](https://tc39.es/ecma262/multipage/keyed-collections.html)

Inspected: Key identity and map/set operations.

Limits: Selected documentary review, no runtime execution.

## Source S12

[ECMAScript functions and classes](https://tc39.es/ecma262/multipage/ecmascript-language-functions-and-classes.html)

Inspected: Parameter-list grammar, method/accessor evaluation, field initializers and class/private-environment construction.

Limits: Selected documentary review, no runtime execution.

## Source S13

[ECMAScript reflection](https://tc39.es/ecma262/multipage/reflection.html)

Inspected: Reflect invocation/construction, property get/definition/descriptors and own-key operations.

Limits: Selected documentary review, no runtime execution.

## Source S14

[ECMAScript numbers](https://tc39.es/ecma262/multipage/numbers-and-dates.html)

Inspected: Safe integer limit and Number/BigInt arithmetic sections, shared documentary inspection with the TypeScript profile.

Limits: Selected documentary review, no runtime execution.

## Source S15

[TC39 finished proposals](https://github.com/tc39/proposals/blob/main/finished-proposals.md)

Inspected: Stage 4 list with expected publication years: ES2025 (Iterator helpers, Set methods, Promise.try, Float16, RegExp.escape, JSON modules/import attributes), ES2026 (upsert, Iterator sequencing, Uint8Array base64, Math.sumPrecise, Error.isError, Array.fromAsync, JSON.parse source text), ES2027 (Explicit Resource Management 2026-05, Temporal, iterator chunking/includes/join, Atomics.pause, joint iteration).

Limits: Fetched 2026-10-12; documentary review only, no runtime execution. Stage 4 means expected inclusion; engine/host support must be pinned separately.

## Source S16

[Withdrawn Record & Tuple proposal](https://github.com/tc39/proposal-record-tuple)

Inspected: Repository banner: proposal withdrawn; repository archived 2025-04-15.

Limits: Fetched 2026-10-12; documentary review only, no runtime execution. Archived proposal page; no successor named on this page.
