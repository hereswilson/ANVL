# Clojure research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/clojure.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling Clojure reference; 1.12-specific interop behavior distinguished from historical design rationale. 2026-10-12 check: stable release is 1.12.6 (2026-09-02) and 1.13.0-alpha9 is in development [S12]; no support changes.

[Source record](../records/clojure.json)

## Design

Separates immutable values from identities whose state evolves; protocols and macros keep the surface extensible while JVM interop supplies ecosystem reach. [S1](#source-s1), [S5](#source-s5), [S6](#source-s6), [S8](#source-s8)

## Implementation

Protocols generate JVM interfaces; unresolved overloaded method values can use reflection. Refs coordinate immutable snapshots through MVCC transactions and retries. [S4](#source-s4), [S5](#source-s5), [S8](#source-s8)

## Strengths

Persistent data makes snapshots/replay naturally comparable, and coordinated state has explicit transaction boundaries. Open protocols decouple data ownership from operation ownership. [S1](#source-s1), [S2](#source-s2), [S4](#source-s4), [S5](#source-s5)

## Tradeoffs

Dynamic type errors and macro expansion remain runtime/tooling concerns. STM helps in-memory invariants but retries make external side effects hazardous. [S4](#source-s4), [S6](#source-s6), [S8](#source-s8)

## Worked boundary

A transaction that sends external mail can send it again after a retry. Two unrelated protocol extensions can yield unspecified dispatch selection; neither is fixed by persistent collections. Deserializing untrusted content with the default full reader can execute code; source-as-data does not imply inert data. [S4](#source-s4), [S5](#source-s5), [S11](#source-s11)

## Alternatives

Compare immutable snapshots plus a single owner/actor with STM; compare closed variants with open protocols when extension coherence matters.

## ANVL implications

B4/B5/B8/B9: test persistent revision snapshots and explicit state owners first; consider STM only if multi-object invariants justify retries. Reuse F12/F26/F28 rather than create new feature families.

## Experiment

Unrun proposal: use an independently specified two-account invariant with conflict schedules, an external counter forbidden during retries, and an ambiguous protocol fixture. Any duplicate irreversible effect or inconsistent selection falsifies the chosen transfer model.

## AI native considerations

Hypothesis: immutable state snapshots aid bounded repair and reproducible traces; macro-generated names and dynamic dispatch can erase that advantage unless tools expose resolved expansions. [S1](#source-s1), [S4](#source-s4), [S6](#source-s6)

## Open questions

F27 distributed supervision remains an unselected library contract, not a Clojure promise. Structured cancellation and host deployment/performance are workload validation questions; documentary JVM/AOT/test/reader authority boundaries are now covered.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Lexical let bindings and expression-valued special forms support direct functional computation. | [S3](#source-s3) |
| [F02](../features/f02.md) | language | loop/recur provides explicit tail-position iteration without growing recursive frames; other traversal uses collection functions. | [S3](#source-s3) |
| [F03](../features/f03.md) | partial | Destructured maps/sequences and records/protocol objects; exhaustive algebraic matching not established. | [S2](#source-s2), [S3](#source-s3), [S5](#source-s5) |
| [F04](../features/f04.md) | language | Persistent lists/vectors/maps/sets integrate with Java collection interfaces. | [S2](#source-s2) |
| [F05](../features/f05.md) | partial | JVM strings and host interop; binary/Unicode edge policies need separate library review. | [S2](#source-s2), [S8](#source-s8) |
| [F06](../features/f06.md) | partial | Primitive numeric operations, explicit promoting operators, ratios and big decimals; not all vector domains. | [S2](#source-s2) |
| [F07](../features/f07.md) | language | fn creates lexical closures; functions are ordinary values usable by higher-order collection APIs. | [S3](#source-s3) |
| [F08](../features/f08.md) | partial | Lazy-sequence macros and collection sequencing; resource-lifetime implications need explicit treatment. | [S2](#source-s2), [S6](#source-s6) |
| [F09](../features/f09.md) | partial | Multiple arities, rest arguments and destructuring support flexible calls; arbitrary named/default parameters are not inferred. | [S3](#source-s3) |
| [F10](../features/f10.md) | partial | Lexical closures and JVM classes hide state; ordinary maps remain open data representations. | [S3](#source-s3), [S8](#source-s8) |
| [F11](../features/f11.md) | partial | Protocol operations and Java member access provide method-style APIs without requiring all data to become classes. | [S5](#source-s5), [S8](#source-s8) |
| [F12](../features/f12.md) | language | Protocols describe open sets of operations and can extend existing types; extension coherence must be controlled. | [S5](#source-s5) |
| [F13](../features/f13.md) | language | Protocol calls dispatch on receiver type, including implementations supplied separately from the data definition. | [S5](#source-s5) |
| [F14](../features/f14.md) | partial | Host class extension exists; composition/protocol extension differs from a native class hierarchy. | [S8](#source-s8) |
| [F15](../features/f15.md) | partial | Dynamic function reuse and Java type hints support generic operations, not a proved static specialization contract. | [S3](#source-s3), [S8](#source-s8) |
| [F16](../features/f16.md) | partial | Dynamic heterogeneous values and nil model alternatives; static union narrowing is not established by those mechanisms. | [S2](#source-s2), [S8](#source-s8) |
| [F17](../features/f17.md) | partial | Historical core.typed documents type functions and union difference. This is optional checker evidence, not a current Clojure language guarantee. | [S14](#source-s14) |
| [F18](../features/f18.md) | language | Namespaced vars and private metadata provide module-level organization. | [S3](#source-s3) |
| [F19](../features/f19.md) | partial | Persistent values reduce alias mutation; mutable Java objects remain reachable. | [S1](#source-s1), [S8](#source-s8) |
| [F20](../features/f20.md) | partial | with-open and try/finally scope cleanup; lazy work must not outlive resources. | [S3](#source-s3), [S6](#source-s6) |
| [F21](../features/f21.md) | partial | Managed JVM objects support shared references; detailed collector behavior depends on JVM. | [S8](#source-s8) |
| [F22](../features/f22.md) | partial | Java arrays/primitives and host interop, not a freestanding ownership/layout contract. | [S8](#source-s8) |
| [F23](../features/f23.md) | language | Thrown exceptions, try/catch/finally and nil-based absence. | [S2](#source-s2), [S3](#source-s3) |
| [F24](../features/f24.md) | partial | Runtime pre/post conditions depend on assertions; io! guards marked side effects, not global effect safety. | [S3](#source-s3), [S4](#source-s4) |
| [F25](../features/f25.md) | partial | Agents provide asynchronous state actions; a complete structured cancellation model not established. | [S1](#source-s1) |
| [F26](../features/f26.md) | language | Refs/transactions and agents distinguish coordinated state from independent asynchronous updates. | [S1](#source-s1), [S4](#source-s4) |
| [F27](../features/f27.md) | partial | The external Temporal Clojure SDK documents version-aware branching and continuing a workflow in a new run. Neither is Clojure-level supervision or arbitrary live upgrade. | [S13](#source-s13) |
| [F28](../features/f28.md) | language | Macros transform forms and macroexpand exposes results; compile/load and reader evaluation can execute code, so generated forms are authority-bearing. | [S6](#source-s6), [S9](#source-s9), [S11](#source-s11) |
| [F29](../features/f29.md) | language | Metadata and JVM reflective access enable dynamic adaptation. | [S3](#source-s3), [S8](#source-s8) |
| [F30](../features/f30.md) | partial | Java interoperability exposes host libraries; concrete driver/security API semantics not inspected. | [S8](#source-s8) |
| [F31](../features/f31.md) | tooling | deps.edn resolves Maven/git/local dependencies; commit identity is not a trust policy. | [S7](#source-s7) |
| [F32](../features/f32.md) | tooling | REPL/macroexpand plus clojure.test deftest and composable fixtures support feedback; enabled test loading is explicit configuration. | [S10](#source-s10), [S6](#source-s6) |
| [F33](../features/f33.md) | partial | AOT emits JVM classfiles per namespace/functions, can omit delivered source and generate Java-facing classes; it still requires Clojure/JVM runtime closure. | [S9](#source-s9) |
| [F34](../features/f34.md) | partial | Data-shaped code and explicit dependencies aid tooling; read-eval defaults to executable reader features and must not consume untrusted agent content. | [S11](#source-s11), [S7](#source-s7) |

## Source S1

[State design](https://clojure.org/about/state)

Inspected: Values versus identity, persistent state, refs versus agents; design argument not comparative benchmark.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[Data structures](https://clojure.org/reference/data_structures)

Inspected: Persistent collections, nil, numeric overflow/promotion, ratios and JVM text.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Special forms](https://clojure.org/reference/special_forms)

Inspected: Lexical binding, variadic functions, destructuring, recur, pre/post conditions and exceptions.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Refs and transactions](https://clojure.org/reference/refs)

Inspected: MVCC, retry, commute, ensure and prohibition on side effects in retried transactions.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Protocols](https://clojure.org/reference/protocols)

Inspected: Open type extension, generated JVM interfaces and ambiguous unrelated-interface extension.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[Macros](https://clojure.org/reference/macros)

Inspected: Compiler extension, macroexpand, lexical expansion environment and standard macros.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[Dependency configuration](https://clojure.org/reference/deps_edn)

Inspected: Maven/git/local coordinates, aliases, commit selection and divergent git failure.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S8

[Java interop](https://clojure.org/reference/java_interop)

Inspected: Members, method values, reflection fallback, primitives, arrays and host interface implementation.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S9

[Compilation](https://clojure.org/reference/compilation)

Inspected: Namespace AOT/class generation, load-time effects and runtime closure.

Limits: Selected documentary review, no runtime execution.

## Source S10

[Clojure test API](https://clojure.github.io/clojure/clojure.test-api.html)

Inspected: deftest metadata, test composition and fixture function interface.

Limits: 1.12.4 API; no executed test/framework performance comparison.

## Source S11

[Core reader authority](https://clojure.github.io/clojure/clojure.core-api.html)

Inspected: read-eval default, untrusted-source warning, disabled eval/record reading and explicit unknown mode.

Limits: Selected documentary review, no runtime execution.

## Source S12

[Clojure downloads](https://clojure.org/releases/downloads)

Inspected: Stable 1.12.6 (2026-09-02); development 1.13.0-alpha9.

Limits: Release listing only.

## Source S13

[Temporal Clojure workflow contracts](https://github.com/manetu/temporal-clojure-sdk/blob/master/doc/workflows.md)

Inspected: Reused D103 from the detailed review; not a new release check. History-driven recovery, determinism restrictions, workflow-ID conflict/reuse, get-version and continue-as-new.

Limits: External Manetu SDK rolling master plus Temporal Java SDK/server; not a release-pinned chapter or blanket side-effect deduplication guarantee.

## Source S14

[Historical core.typed type grammar](https://clojure.github.io/core.typed/)

Inspected: Reused D68 from the detailed review; not a new release check. 0.3.25 in-development reference: All, I, U, HMap, TFn, Val, CountRange/ExactCount, Difference/Assoc/Get.

Limits: Historical provider evidence only; no current 1.3.0/1.4.0 or Clojure 1.12 compatibility inferred.
