# Hazel research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/hazel.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: 2024/2025 published calculi plus rolling Hazel dev documentation inspected 2026-10-03; Tylr study distinguished from Hazel production facilities. Selected development implementation pinned to 9b3f18323a4cdd4b07d9d63f77c0df166d2b215b, including newer string/evaluator/CLI facilities; not a shipped-version parity claim. 2026-10-12 check: re-read hazel.org (publication list through OOPSLA 2026), dev README/releases (latest tagged snapshot 'Hazel 3 (V1)', haz3l-july-6-2025, commit bfae450d, marked as a record-keeping snapshot), dev basic reference and modules doc, and at the same pin the term grammar map functions, transition rules and builtin list/ADT/operator/atom modules (S15-S23); 34 cells now classified except F31 (documented unknown); no execution.

[Source record](../records/hazel.json)

## Design

Hazel gives incomplete expressions, patterns and types formal meaning so editor services keep working during edits. Gradual holes and inserted casts are explicit semantic objects, not silently accepted completed programs. [S1](#source-s1)[S3](#source-s3) The language is pure: bindings are immutable, repetition is recursive and runtime faults become visible error holes rather than exceptions. [S15](#source-s15)[S16](#source-s16)[S17](#source-s17)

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

2026-10-12: all cells except package management (F31, undocumented) are now classified from the pinned term grammar, transition rules and builtin registry plus the OOPSLA 2026 paper; absences are bounded to commit 9b3f183 and may change on the rolling dev branch. Remaining gaps: sort stability/complexity, SInt overflow, exhaustiveness diagnostic severity in current dev, the evaluation order of tuple components, and any future package/import mechanism. The S2 trial-count inconsistency still blocks quantitative reuse, and module opacity/proposed polymorphism must remain separate from demonstrated behavior. No new binaries or studies were run. [S2](#source-s2)[S15](#source-s15)[S16](#source-s16)[S17](#source-s17)[S18](#source-s18)

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Immutable let bindings with pattern destructuring, lexical scope, if-then-else, short-cutting && / \|\|, single-argument functions and annotated (mutual) recursion; the pinned grammar has no assignment or return form. | [S7](#source-s7), [S16](#source-s16), [S17](#source-s17) |
| [F02](../features/f02.md) | partial | Repetition is by (mutual) recursion and builtin list functions; the pinned expression grammar has no while/for/loop, break/continue or goto form, and no tail-call guarantee is documented. | [S7](#source-s7), [S16](#source-s16), [S18](#source-s18) |
| [F03](../features/f03.md) | language | Labeled and unlabeled tuples, payload sum types, recursive types, destructuring let and case with (pattern, expression) rules; exhaustiveness/redundancy checking with holes (OOPSLA 2023); no or-patterns or guards in the pinned pattern grammar. | [S6](#source-s6), [S7](#source-s7), [S15](#source-s15), [S16](#source-s16), [S22](#source-s22) |
| [F04](../features/f04.md) | partial | Builtin immutable lists ([] / :: / literals) with a broad list library (map/filter/folds, comparator merge sort, find, assoc lists, unique, partition); no array, hash map or set type in the pinned grammar/registry. head/nth/find produce holes on failure; *_opt variants return Option. | [S7](#source-s7), [S9](#source-s9), [S15](#source-s15), [S16](#source-s16), [S18](#source-s18) |
| [F05](../features/f05.md) | partial | Pinned implementation uses grapheme-indexed length/slicing and Unicode case mapping; regexes operate on code points with offsets converted back to graphemes. Builtins cover split/join/search/replace and string conversions; no byte-string type or normalization API. Binary/text codec policy remains unqualified. | [S10](#source-s10), [S11](#source-s11), [S21](#source-s21) |
| [F06](../features/f06.md) | partial | Int/Nat helpers use Bigint; SInt bounds derive from host Int and Float uses host floating operations with IEEE ==. kept separate from polymorphic equality. Zero divisor becomes a dynamic error hole; no bitwise/shift, decimal, rational or complex atoms. Fixed cross-host width/overflow guarantees need separate validation. | [S7](#source-s7), [S10](#source-s10), [S20](#source-s20), [S21](#source-s21) |
| [F07](../features/f07.md) | language | Lexical closures, higher-order functions, explicit polymorphic function values and deferred partial application f(_, x); the pure core has no mutable captured state. | [S3](#source-s3), [S5](#source-s5), [S7](#source-s7), [S15](#source-s15), [S16](#source-s16), [S17](#source-s17) |
| [F08](../features/f08.md) | partial | Eager builtin list map/filter/fold_left/fold_right and recursion; no iterator protocol, generator, comprehension or lazy-sequence form in the pinned grammar/registry. | [S7](#source-s7), [S16](#source-s16), [S18](#source-s18) |
| [F09](../features/f09.md) | partial | Single argument plus (labeled) tuples and explicit type application; no default, variadic or keyword-only parameter form in the pinned grammar. | [S7](#source-s7), [S16](#source-s16) |
| [F10](../features/f10.md) | partial | Constructors, labeled tuples and module composition; modules lower to labeled tuples without opaque sealing, and the pinned grammar has no class construct. | [S6](#source-s6), [S16](#source-s16) |
| [F11](../features/f11.md) | partial | Labeled tuple field access and type-directed dot completion, not OOP methods; operator set is fixed by the implementation (no user operator overloading). | [S6](#source-s6), [S20](#source-s20) |
| [F12](../features/f12.md) | partial | Structural module signatures reduce to precise labeled-tuple types; the pinned type grammar has no trait, type-class or constraint form, and polymorphism is explicit System F style. | [S3](#source-s3), [S6](#source-s6), [S16](#source-s16) |
| [F13](../features/f13.md) | partial | First-class functions permit selected behavior; no runtime type test/downcast, dynamic loading or plugin form appears in the pinned grammar. | [S7](#source-s7), [S16](#source-s16) |
| [F14](../features/f14.md) | absent | Pinned term grammar has no class, inheritance, mixin or delegation form; reuse is through functions, sum types and labeled-tuple modules. Classified 2026-10-12 from unknown. | [S16](#source-s16) |
| [F15](../features/f15.md) | language | Explicit System F-style polymorphic functions (typfun / @<T>) with typed holes. The pinned type grammar has no user type-constructor application (only builtin list types), there are no constraints, and implicit polymorphism is not yet supported. | [S3](#source-s3), [S7](#source-s7), [S15](#source-s15), [S16](#source-s16) |
| [F16](../features/f16.md) | partial | Structural products/sums, gradual unknown type with inserted casts and a builtin Option for absence; not ordinary unchecked any. Row polymorphism is stated as unsupported. | [S2](#source-s2), [S3](#source-s3), [S15](#source-s15), [S19](#source-s19) |
| [F17](../features/f17.md) | partial | Higher-rank polymorphism examples; no dependent types (stated) and no type-level application, GADT or type-level computation form in the pinned type grammar. | [S3](#source-s3), [S7](#source-s7), [S15](#source-s15), [S16](#source-s16) |
| [F18](../features/f18.md) | partial | Module syntax/qualified aliases available; no width subtyping and signature type declarations currently dropped. The CLI loads one file or stdin; no import or separate-compilation mechanism is documented. | [S6](#source-s6), [S14](#source-s14) |
| [F19](../features/f19.md) | partial | Pure functional semantic core and captured lexical environments allow sharing; this is not ownership, borrow checking or uniqueness enforcement for arbitrary host extensions. | [S5](#source-s5), [S9](#source-s9) |
| [F20](../features/f20.md) | absent | Pure language with no program-facing resources; the pinned grammar has no destructor, defer, finally or resource-scope form. Classified 2026-10-12 from unknown. | [S15](#source-s15), [S16](#source-s16) |
| [F21](../features/f21.md) | partial | The inspected CLI is js_of_ocaml code running under Node's managed heap; large analysis inputs can exhaust default old-space. Trampolining does not imply bounded memory. | [S5](#source-s5), [S13](#source-s13), [S14](#source-s14) |
| [F22](../features/f22.md) | absent | No raw pointers, layout control, foreign declarations, unsafe blocks or inline assembly in the pinned term grammar; builtins are implemented by the host OCaml/JS implementation, not a user FFI. Classified 2026-10-12 from unknown. | [S9](#source-s9), [S16](#source-s16) |
| [F23](../features/f23.md) | partial | Builtin Option/Either sums and *_opt list helpers; no raise/try/handler form in the pinned grammar. Zero division, out-of-range slicing, failed casts and unmatched cases become error holes or indeterminate results that stay visible in the result rather than unwinding. | [S3](#source-s3), [S10](#source-s10), [S11](#source-s11), [S16](#source-s16), [S17](#source-s17), [S18](#source-s18), [S19](#source-s19) |
| [F24](../features/f24.md) | partial | Pure functional language with executable test blocks; no effect, capability, handler or pre/postcondition annotation form in the pinned grammar. | [S5](#source-s5), [S7](#source-s7), [S15](#source-s15), [S16](#source-s16) |
| [F25](../features/f25.md) | partial | Evaluator tooling supports yieldable continuations, per-slice budgets and step-limit results; these mechanisms keep evaluation interruptible by its host, not proof of source-language structured tasks/cancellation. | [S12](#source-s12), [S13](#source-s13) |
| [F26](../features/f26.md) | absent | No thread, channel, actor, lock or shared mutable state form in the pinned grammar or builtin registry; the pure core has nothing to synchronize. Classified 2026-10-12 from unknown. | [S9](#source-s9), [S15](#source-s15), [S16](#source-s16) |
| [F27](../features/f27.md) | absent | No supervision, durable-workflow, replay or migration construct for programs in the pinned grammar or builtin registry; editor incremental re-analysis is tooling, not program recovery. Classified 2026-10-12 from unknown. | [S9](#source-s9), [S16](#source-s16) |
| [F28](../features/f28.md) | partial | No macro or derivation form in the pinned grammar; elaboration inserts casts and expands modules, `use` selects the default number format, and livelits/projectors generate expressions from editor GUIs. | [S1](#source-s1), [S3](#source-s3), [S6](#source-s6), [S7](#source-s7), [S16](#source-s16) |
| [F29](../features/f29.md) | partial | Semantic inspectors, closure inspection and live literals; broad reflection not established. | [S1](#source-s1), [S5](#source-s5) |
| [F30](../features/f30.md) | absent | Pinned builtin registry has no file, process, network, clock, randomness or cryptography operation; print is a probe-study stub returning (). A JSON sum type is declared but no parse/emit builtin was found; CSV data enters through an editor livelit that inserts source. Classified 2026-10-12 from unknown. Builtins.re also includes Operators, BuiltinsList, Color and Livelit modules that were not inspected individually; none indicates I/O. | [S9](#source-s9), [S10](#source-s10), [S15](#source-s15), [S19](#source-s19) |
| [F31](../features/f31.md) | unknown | No Hazel-program package or dependency mechanism is documented: README/INSTALL describe building the implementation with opam/npm, and the CLI loads one file or stdin. Documentation silence, not established absence. | [S8](#source-s8), [S14](#source-s14) |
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

Limits: Explicitly WIP architectural description; not a current whole-code audit. 2026-10-12: the page still names the older hazelcore/hazelweb modules (UHExp/DHExp, Incr_dom), not the current src/language tree, so it is historical architecture context only.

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

## Source S15

[Interactive Data Analysis with Lively Typed Tables (OOPSLA 2026)](https://hazel.org/papers/hazel-lab-oopsla2026.pdf)

Inspected: Hazel Lab design and implementation sections: labeled tuples, projection and extension, tables as lists of labeled tuples, gradual unknown type, explicit-only polymorphism, CSV livelit, probes, interpreter/performance limits, seven-participant study and stated limitations (no row polymorphism, no first-class labels, no dependent types, no implicit polymorphism).

Limits: Paper describes a Hazel extension and its archived artifact builds, not every dev commit; seven-participant study; read 2026-10-12, no artifact replay.

## Source S16

[Hazel term grammar traversal (TermBase.re)](https://github.com/hazelgrove/hazel/blob/9b3f18323a4cdd4b07d9d63f77c0df166d2b215b/src/language/term/TermBase.re)

Inspected: Map functions that match every expression, pattern and type constructor (constructors defined in Grammar): Let/If/Match rules as (pattern, expression) pairs, Fun/TypFun/TypAp, Deferral/DeferredAp, TupLabel/Dot/TupleExtension, Test/HintedTest, Module, Use, Filter, Projector, DynamicErrorHole; types List/Prod/Sum/Rec/Poly/Arrow/Unknown/Sig with no type-application constructor; no loop, return, assignment, raise/try or foreign-declaration constructor.

Limits: Pinned dev source read through a summarizing fetch 2026-10-12; absence is limited to this commit's grammar, not future branches; Grammar.re itself not separately read.

## Source S17

[Hazel evaluator transition rules (Transition.re)](https://github.com/hazelgrove/hazel/blob/9b3f18323a4cdd4b07d9d63f77c0df166d2b215b/src/language/dynamics/transition/Transition.re)

Inspected: Boolean && / || short-cutting, polymorphic equality via ty_comparable/poly_equal (Indet when not comparable), call-by-value application (function before argument), Seq, unmatched case becoming Indet, deferred application filling Deferral slots.

Limits: Pinned source, selected rules only; cast rules live in other modules; no runtime replay.

## Source S18

[Hazel builtin list library (BuiltinsList.re)](https://github.com/hazelgrove/hazel/blob/9b3f18323a4cdd4b07d9d63f77c0df166d2b215b/src/language/builtins/BuiltinsList.re)

Inspected: Full registry: length/map/filter/fold_left/fold_right/flat_map, take/drop/slice/range/init, find/find_opt/find_index, mem, assoc lists, partition, unique, sort with an Ord-returning comparator (merge sort), head/tail/nth returning holes and *_opt variants returning Option.

Limits: Pinned source; sort stability, complexity and comparator-misuse behaviour are not documented contracts; no runtime replay.

## Source S19

[Hazel builtin ADTs (BuiltinsADT.re)](https://github.com/hazelgrove/hazel/blob/9b3f18323a4cdd4b07d9d63f77c0df166d2b215b/src/language/builtins/BuiltinsADT.re)

Inspected: Builtin Ord (Lt/Eq/Gt), Option (None/Some), Either (Left/Right), JSON, KeyMod, Shortcut and ColorValue sums; option_map/option_bind/option_to_list and per-atom compare builtins.

Limits: Pinned source; Option/Either payloads are declared with unknown types rather than type parameters; JSON type only, no parser found here.

## Source S20

[Hazel operator definitions (Operators.re)](https://github.com/hazelgrove/hazel/blob/9b3f18323a4cdd4b07d9d63f77c0df166d2b215b/src/language/term/Operators.re)

Inspected: Int/SInt/Nat/Float arithmetic and comparison operators, Float ==. separate from polymorphic equality, Bool && / ||, String ++, Nat minus undefined (use monus), zero-divisor and negative-exponent checks.

Limits: Pinned source; surface spellings live elsewhere; SInt overflow behaviour not stated.

## Source S21

[Hazel atom kinds and converters (Atom.re)](https://github.com/hazelgrove/hazel/blob/9b3f18323a4cdd4b07d9d63f77c0df166d2b215b/src/language/term/Atom.re)

Inspected: Atom kinds Int/SInt/Nat/Float/Bool/String with Bigint/int/float/bool/string payloads; generated <to>_of_<from> converters with InvalidOfString, IntegerTooBig and NegativeNat errors; int/sint/nat/float/string compare builtins.

Limits: Pinned source; Float-to-integer range/NaN handling not shown.

## Source S22

[Live Pattern Matching with Typed Holes (OOPSLA 2023)](https://hazel.org/papers/peanut-oopsla2023.pdf)

Inspected: Abstract and sections 4-5: exhaustiveness/redundancy checking with pattern holes, indeterminate matches, Agda mechanization and statement that the mechanisms are implemented within Hazel.

Limits: 2023 paper; current dev diagnostic severity and coverage not re-verified; mechanization excludes the inconsistency procedure.

## Source S23

[Hazel labeled-tuple builtins (BuiltinsTupleOperations.re)](https://github.com/hazelgrove/hazel/blob/9b3f18323a4cdd4b07d9d63f77c0df166d2b215b/src/language/builtins/BuiltinsTupleOperations.re)

Inspected: group_by_label, to_lvs/from_lvs, project_labels, select_labels, omit_labels, omit_all_labels.

Limits: Pinned source; unknown-typed results; no runtime replay.

## Source S24

[Hazel GitHub releases](https://github.com/hazelgrove/hazel/releases)

Inspected: Three tagged snapshots: Hazel 3 (V1) haz3l-july-6-2025 (bfae450d, 'for UM record-keeping purposes'), and two POPL 2019 artifact tags.

Limits: Tags are snapshots, not supported releases; the rolling dev build remains the primary product.
