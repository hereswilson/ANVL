# Hazel research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/hazel.md) · [Research method](../README.md)

State: **partial_review**. Reviewed: 2026-10-03 UTC. Scope: 2024/2025 published calculi plus rolling Hazel dev documentation inspected 2026-10-03; Tylr study distinguished from Hazel production facilities. Selected development implementation pinned to 9b3f18323a4cdd4b07d9d63f77c0df166d2b215b, including newer string/evaluator/CLI facilities; not a shipped-version parity claim.

[Source record](../records/hazel.json)

## Design

Hazel gives incomplete expressions, patterns and types formal meaning so editor services keep working during edits. Gradual holes and inserted casts are explicit semantic objects, not silently accepted completed programs. [S1](#source-s1)[S3](#source-s3)

## Implementation

The core elaborates external edit syntax into internal expressions with casts and closure data; the UI is distinct from the pure OCaml semantics. Current modules lower to labeled tuples, with documented abstraction limitations. [S5](#source-s5)[S6](#source-s6) The pinned evaluator exposes yield/resume and step-limit APIs backed by an explicit trampoline, while the CLI compiles through js_of_ocaml to Node. Builtin registration constructs the semantic environment; selected numeric failures become error holes. These are inspected implementations, not rerun experiments. [S9](#source-s9), [S10](#source-s10), [S12](#source-s12), [S13](#source-s13), [S14](#source-s14)

## Strengths

Version-bound expected types and relevant bindings can supply useful agent context; the study tests behavior rather than token similarity. Explicit polymorphism extends the incomplete-program model beyond simply typed examples. [S2](#source-s2)[S3](#source-s3) Text operations explicitly reconcile grapheme-facing editor positions with JS UTF-16 and regex code-point units; evaluator slices and machine-readable grading offer further ANVL tooling hypotheses. [S11](#source-s11), [S12](#source-s12), [S14](#source-s14)

## Tradeoffs

Rich editing has its own interaction cost: Tylr users liked some insertion help but often struggled during modification or ghost removal. Its small-program performance/user study does not establish suitability for large codebases. [S4](#source-s4) A slice budget counts trampoline work, not time spent inside a builtin or total heap: the CLI documents heap exhaustion, and code-point regex matches can still select part of a grapheme. [S11](#source-s11), [S13](#source-s13), [S14](#source-s14)

## Worked boundary

A hole with type Model can be filled with the unchanged input even when the action should alter state. Type acceptance alone misses that bug. Likewise a module's parsed type declaration is not necessarily an enforced abstraction, as the current module limitations demonstrate. [S2](#source-s2)[S6](#source-s6) A multi-code-point emoji can be one slicing unit but several regex matches, and Node heap exhaustion remains possible despite a stack-safe trampoline. [S11](#source-s11), [S13](#source-s13), [S14](#source-s14)

## Alternatives

For ANVL compare conventional error-tolerant AST plus source-bound diagnostics/context queries against full structural editing. A strict complete-build gate can coexist with helpful incomplete editor analysis; adopting Hazel's whole evaluation model is not required. [S3](#source-s3)[S5](#source-s5)

## ANVL implications

B1/B8/B10 own F03/F15/F32/F34: investigate typed context and explicit repair obligations while keeping accepted ANVL compilation strict. Do not add a second feature register or treat a hole as released code. [S2](#source-s2)[S4](#source-s4) Under B2/B8/B10, compare explicit text-index units and cooperative evaluator budgets with ANVL's current diagnostics/host bounds; do not import editor acceptance of holes into release compilation.

## Experiment

Pending controlled trial: lexical context, exhaustive context and type/dependency-selected context on identical frozen tasks and budgets. Include same-type wrong answers, missing helpers, stale source hashes, malformed syntax and incomplete proofs; independent behavior tests decide success, with tokens, latency and repair effort recorded. Existing small ANVL screening is inherited, not Hazel benchmark reproduction. [S2](#source-s2) Add combining marks/ZWJ emoji, malicious regex inputs, deep recursion, allocation-heavy shallow computations, and slow builtins; independent oracles must distinguish grapheme offsets, wall-clock deadlines and memory rather than merely counting steps.

## AI native considerations

One of the stronger direct research precedents for an agent-oriented language-server interface, but the five-app study, model vintage and translated TypeScript tasks bound conclusions. No universal retrieval superiority or current-model gain is claimed. [S2](#source-s2)

## Open questions

The pass now includes pinned builtin, string, evaluator and CLI implementation, not only papers. Remaining material documentary gaps are a program-facing cleanup/FFI/IO/package contract and concurrency/distributed APIs beyond the editor's evaluation machinery; retain unknowns rather than infer absence from a selected registry. The S2 trial-count inconsistency still blocks quantitative reuse, and module opacity/proposed polymorphism must remain separate from demonstrated behavior. No new binaries or studies were run.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, arithmetic, conditions and direct functions. | [S7](#source-s7) |
| [F02](../features/f02.md) | partial | Recursive/mutually recursive functions and list recursion; imperative loop controls not established. | [S7](#source-s7) |
| [F03](../features/f03.md) | language | ADTs, tuples/labeled tuples, destructuring and pattern matching. | [S6](#source-s6), [S7](#source-s7) |
| [F04](../features/f04.md) | partial | Lists and recent table research; complete arrays/maps/slice facilities not reviewed. | [S1](#source-s1), [S7](#source-s7) |
| [F05](../features/f05.md) | partial | Pinned implementation uses grapheme-indexed length/slicing and Unicode case mapping; regexes operate on code points with offsets converted back to graphemes. Binary/text codec policy remains unqualified. | [S10](#source-s10), [S11](#source-s11) |
| [F06](../features/f06.md) | partial | Int/Nat helpers use Bigint; SInt bounds derive from host Int and Float uses host floating operations. Zero divisor becomes a dynamic error hole; fixed cross-host width/overflow guarantees need separate validation. | [S7](#source-s7), [S10](#source-s10) |
| [F07](../features/f07.md) | language | Lexical closures and higher-order functions. | [S3](#source-s3), [S5](#source-s5), [S7](#source-s7) |
| [F08](../features/f08.md) | partial | Recursive list processing; no lazy/generator protocol established. | [S7](#source-s7) |
| [F09](../features/f09.md) | partial | Single argument plus tuples and explicit type application; named/default/variadic forms not established. | [S7](#source-s7) |
| [F10](../features/f10.md) | partial | Constructors and labeled-tuple/module composition; opaque ML module abstraction not established. | [S6](#source-s6) |
| [F11](../features/f11.md) | partial | Labeled tuple field access and type-directed dot completion, not OOP methods. | [S6](#source-s6) |
| [F12](../features/f12.md) | partial | Structural signatures currently reduce to precise tuple types; not trait constraint resolution. | [S6](#source-s6) |
| [F13](../features/f13.md) | partial | First-class functions permit selected behavior; production plugin mechanism unreviewed. | [S7](#source-s7) |
| [F14](../features/f14.md) | unknown | No sufficient fresh evidence for the inheritance/delegation family in the inspected scope. | unverified |
| [F15](../features/f15.md) | language | Explicit System F-style polymorphism with typed holes; implicit insertion is distinguished as proposed. | [S3](#source-s3), [S7](#source-s7) |
| [F16](../features/f16.md) | partial | Structural types, sum types and gradual type holes; not ordinary unchecked any. | [S2](#source-s2), [S3](#source-s3) |
| [F17](../features/f17.md) | partial | Higher-rank polymorphism examples; dependent/GADT family not established. | [S3](#source-s3), [S7](#source-s7) |
| [F18](../features/f18.md) | partial | Module syntax/qualified aliases available; no width subtyping and signature type declarations currently dropped. | [S6](#source-s6) |
| [F19](../features/f19.md) | partial | Pure functional semantic core and captured lexical environments allow sharing; this is not ownership, borrow checking or uniqueness enforcement for arbitrary host extensions. | [S5](#source-s5), [S9](#source-s9) |
| [F20](../features/f20.md) | unknown | No sufficient fresh evidence for the resource cleanup family in the inspected scope. | unverified |
| [F21](../features/f21.md) | partial | The inspected CLI is js_of_ocaml code running under Node's managed heap; large analysis inputs can exhaust default old-space. Trampolining does not imply bounded memory. | [S5](#source-s5), [S13](#source-s13), [S14](#source-s14) |
| [F22](../features/f22.md) | unknown | No sufficient fresh evidence for the low-level/FFI family in the inspected scope. | unverified |
| [F23](../features/f23.md) | partial | Failed casts and incomplete values remain explicit; numeric zero division and invalid slicing produce dynamic error holes. No general source-level resource-exception protocol is established. | [S3](#source-s3), [S10](#source-s10), [S11](#source-s11) |
| [F24](../features/f24.md) | partial | Pure functional core and executable tests; capability/effect typing not established. | [S5](#source-s5), [S7](#source-s7) |
| [F25](../features/f25.md) | partial | Evaluator tooling supports yieldable continuations, per-slice budgets and step-limit results; these mechanisms keep evaluation interruptible by its host, not proof of source-language structured tasks/cancellation. | [S12](#source-s12), [S13](#source-s13) |
| [F26](../features/f26.md) | unknown | No sufficient fresh evidence for the synchronization family in the inspected scope. | unverified |
| [F27](../features/f27.md) | unknown | No sufficient fresh evidence for the distributed recovery family in the inspected scope. | unverified |
| [F28](../features/f28.md) | partial | Editor elaboration inserts casts/closure context and module expansion; user macro system unreviewed. | [S3](#source-s3), [S6](#source-s6) |
| [F29](../features/f29.md) | partial | Semantic inspectors, closure inspection and live literals; broad reflection not established. | [S1](#source-s1), [S5](#source-s5) |
| [F30](../features/f30.md) | unknown | Inspected builtin registry covers numeric/text/data/color operations, and the print implementation is a probe stub; a general program-facing filesystem/network/process API remains unestablished. | [S9](#source-s9), [S10](#source-s10) |
| [F31](../features/f31.md) | unknown | No sufficient fresh evidence for the packages family in the inspected scope. | unverified |
| [F32](../features/f32.md) | tooling | Live syntax/type recovery and typed-hole context are complemented by CLI AST formatting, located diagnostics, JSON grading, incremental reuse and streamed evaluator results. | [S1](#source-s1), [S2](#source-s2), [S12](#source-s12), [S14](#source-s14) |
| [F33](../features/f33.md) | partial | Browser environment plus js_of_ocaml CLI under Node; standalone native compilation, embedded runtime ABI and deployment support matrix are not established. | [S8](#source-s8), [S14](#source-s14) |
| [F34](../features/f34.md) | tooling | Typed-hole retrieval plus error-feedback ablations and visible obligations; transfer to ANVL remains unmeasured. | [S2](#source-s2), [S4](#source-s4) |

## Source S1

[Hazel project](https://hazel.org/)

Inspected: Research scope, typed holes, partial evaluation, current publication chronology.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Static contextualization with typed holes](https://arxiv.org/html/2409.00921v1)

Inspected: Sections 2.1, 2.5-2.9, 3-5: context retrieval, ablation, MVUBench, threats and proposed API.

Limits: Five small MVU applications; helper availability and weak baselines limit generality; HTML trial-count inconsistency not reconciled.

## Source S3

[Polymorphism with Typed Holes](https://hazel.org/papers/polymorphism-tfp24.pdf)

Inspected: Sections 1-2 and implementation/implicit-application distinction: System F extension, holes/casts and weakened parametricity.

Limits: Selected sections, no independent Agda replay; proposed editor service not assumed shipped.

## Source S4

[Material obligations](https://arxiv.org/html/2508.16848v2)

Inspected: Introduction, 4.3 and 5.1-5.3: visible repair obligations, performance scope and usability study.

Limits: Tylr prototype, nine self-selected participants; not enterprise-scale usability evidence.

## Source S5

[Implementation overview](https://github.com/hazelgrove/hazel/blob/dev/docs/overview.md)

Inspected: Pure OCaml semantics core, external/internal forms, elaboration, closures, web frontend and js_of_ocaml.

Limits: Explicitly WIP architectural description; not a current whole-code audit.

## Source S6

[Module documentation](https://github.com/hazelgrove/hazel/blob/dev/docs/modules.md)

Inspected: Module expansion, signatures, qualified types, ID preservation and known limitations.

Limits: Rolling docs: signature type entries dropped, no width subtyping; independently executing witnesses remains pending.

## Source S7

[Core quick reference](https://github.com/hazelgrove/hazel/blob/dev/hazel-programs/docs/reference/basic-reference.hz)

Inspected: Whole reference: literals, numerics, functions, recursion, lists, ADTs, explicit polymorphism and tests.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S8

[Repository README](https://github.com/hazelgrove/hazel)

Inspected: OCaml/opam/npm implementation requirements, browser hosting and CLI scope.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S9

[Hazel builtin registry and semantic environment construction](https://github.com/hazelgrove/hazel/blob/9b3f18323a4cdd4b07d9d63f77c0df166d2b215b/src/language/builtins/Builtins.re)

Inspected: Full source: numeric/string/list/ADT/tuple/color builtin assembly, duplicate checking, initial context and environment.

Limits: Pinned development implementation, not a stable release or evidence of every possible extension.

## Source S10

[Hazel numeric, text and error-hole builtins](https://github.com/hazelgrove/hazel/blob/9b3f18323a4cdd4b07d9d63f77c0df166d2b215b/src/language/builtins/BuiltinsBase.re)

Inspected: Numeric constants and helpers, Bigint versus host SInt, zero-divisor error holes, string wrapper functions, print stub.

Limits: Raw dev source contains newer material than cached browser view; reviewed snapshot identified explicitly; no runtime replay.

## Source S11

[Hazel grapheme-aware string implementation](https://github.com/hazelgrove/hazel/blob/9b3f18323a4cdd4b07d9d63f77c0df166d2b215b/src/util/HazelString.re)

Inspected: Full helpers: grapheme length/slices, UTF-16 boundary conversion, Unicode case mapping, regex u flag, literal replacement and separator handling.

Limits: Source inspection only; Unicode conformance, regex denial-of-service and host-version differences not measured.

## Source S12

[Hazel evaluator interface and bounded evaluation API](https://github.com/hazelgrove/hazel/blob/9b3f18323a4cdd4b07d9d63f77c0df166d2b215b/src/language/dynamics/Evaluator.rei)

Inspected: Full interface: completed/yielded and step-limit results, incremental reuse inputs and streaming outbox.

Limits: Runtime/editor interface, not evidence for source-language task or cancellation syntax.

## Source S13

[Hazel yieldable evaluator trampoline](https://github.com/hazelgrove/hazel/blob/9b3f18323a4cdd4b07d9d63f77c0df166d2b215b/src/language/dynamics/evaluation/Trampoline.re)

Inspected: Full source: Bind/Next/Done stack machine, explicit continuations, cumulative counters and per-slice budgets.

Limits: Avoids use of the OCaml call stack for represented evaluator continuations; not a proof of bounded heap or bounded individual builtin cost.

## Source S14

[Hazel CLI documentation](https://github.com/hazelgrove/hazel/blob/9b3f18323a4cdd4b07d9d63f77c0df166d2b215b/src/CLI/README.md)

Inspected: Full README: run/format/analyze, JSON grading, slide tooling, js_of_ocaml/Node runtime and old-space heap warning.

Limits: CLI instructions inspected, not executed; browser and Node hosts distinguished from independent native applications.
