# Dhall research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/dhall.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling Dhall standard/tutorial/safety material and Haskell implementation documentation; GHC 9.12.2 runtime reference is a selected host example, not every interpreter. Rolling standard additions are not certified across released implementations. No implementation executed. 2026-10-12 check: latest tagged standard release is v23.1.0 (year not shown on the releases page) [S11]; docs.dhall-lang.org could not be fetched (provenance approval timed out), so safety claims were rechecked from the repository source [S12]; no corrections.

[Source record](../records/dhall.json)

## Design

A deliberately restricted typed functional configuration language trades unrestricted computation for normalization and early schema checking.

## Implementation

The standard separates import/type/normalization judgments from host representations [S6](#source-s6). Import resolution rejects cycles, checks transitive authority conditions and validates cached hashes; an unhashed import need not already be normalized [S7](#source-s7). Haskell builds use a GHC-managed heap; totality does not imply bounded allocation [S8](#source-s8), [S9](#source-s9).

## Strengths

Canonical meaning and explicit import identity are useful ingredients for auditable agent-produced configuration.

## Tradeoffs

The restricted calculus cannot replace a general-purpose application language. Totality is a mathematical termination property, not an affordable time/memory bound.

## Worked boundary

A total expression may still exhaust practical resources [S3](#source-s3). A normalized hash verifies expression identity, not permission to deploy its settings. Two reads of one canonical import must agree or resolution fails; neither a warm cache nor valid types waive that rule [S7](#source-s7).

## Alternatives

Compare schema-validated JSON with typed total expressions and Nix's more powerful lazy build language. Simpler data may win when configuration computation is unnecessary.

## ANVL implications

B6/B8/B9: test a restricted configuration/policy boundary, canonical semantic identity and explicit imports under F24/F31/F34; do not constrain ANVL's whole runtime to total computation.

## Experiment

Unrun B6/B8/B9 proposal: independently specified configs, cold/warm imports, one changed duplicate import, corrupted cache bytes, remote-to-local attempts and expensive terminating expressions. Compare schema-only data versus typed expressions; reject wrong values/authority before measuring repair effort, latency and peak memory. Freeze interpreter/version and enforce external budgets rather than assuming totality supplies them.

## AI native considerations

Hypothesis: typed normalized configuration makes reviews and safe rewrites more deterministic. Compare token/repair cost against ordinary schema validation and include valid-but-dangerous values.

## Open questions

The scoped standard/host/tooling review is documented. Cross-implementation conformance, selected binary resource cutoffs, importer enforcement and rolling-standard feature delivery remain unexecuted qualification questions; no proof audit or host-binding equivalence claim.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Typed let bindings, functions, arithmetic and conditionals. | [S2](#source-s2) |
| [F02](../features/f02.md) | partial | Terminating folds replace unrestricted recursion/loops. | [S3](#source-s3), [S4](#source-s4) |
| [F03](../features/f03.md) | language | Typed records/unions and explicit handling of alternatives. | [S2](#source-s2), [S4](#source-s4) |
| [F04](../features/f04.md) | partial | Typed lists/records; not mutable arrays and every general container. | [S4](#source-s4) |
| [F05](../features/f05.md) | partial | Text/interpolation and exporters; rolling standard also describes Bytes, not a general regex/packing library or every release's delivery. | [S2](#source-s2), [S5](#source-s5), [S6](#source-s6), [S7](#source-s7) |
| [F06](../features/f06.md) | partial | Natural/Integer/Double values; no universal numeric precision/vector claim. | [S4](#source-s4) |
| [F07](../features/f07.md) | language | First-class typed functions. | [S2](#source-s2) |
| [F08](../features/f08.md) | partial | Folds/building typed lists; no suspended effectful generators. | [S3](#source-s3), [S4](#source-s4) |
| [F09](../features/f09.md) | partial | Curried/record arguments; record completion fills defaults under a declared schema. No general variadic call mechanism claimed. | [S2](#source-s2) |
| [F10](../features/f10.md) | partial | Function/record composition, not mutable object classes. | [S2](#source-s2) |
| [F11](../features/f11.md) | partial | Named function fields and record projection; not mutable methods or extension-method resolution. | [S1](#source-s1), [S2](#source-s2) |
| [F12](../features/f12.md) | partial | Explicit typed function/record interfaces; no automatic type-class search claimed. | [S1](#source-s1), [S2](#source-s2) |
| [F13](../features/f13.md) | partial | First-class function selection; native integration is needed to call functions from the host, unlike plain JSON export. | [S1](#source-s1), [S2](#source-s2), [S10](#source-s10) |
| [F14](../features/f14.md) | partial | Record merge, override and completion support composition, not mutable class inheritance. | [S1](#source-s1), [S2](#source-s2) |
| [F15](../features/f15.md) | language | Polymorphic typed functions/lists are part of the configuration calculus. | [S2](#source-s2), [S4](#source-s4) |
| [F16](../features/f16.md) | language | Structural records, unions and explicit Optional values. | [S2](#source-s2), [S4](#source-s4) |
| [F17](../features/f17.md) | partial | Type-level abstraction exists; do not equate it with unrestricted dependent theorem proving. | [S2](#source-s2) |
| [F18](../features/f18.md) | language | Local/remote imports and lexical binding compose configuration. | [S2](#source-s2) |
| [F19](../features/f19.md) | partial | Immutable pure values prevent mutation; no borrow-based application lifetime checking. | [S1](#source-s1), [S3](#source-s3) |
| [F20](../features/f20.md) | not_applicable | Application resource handles/raw pointers are not configuration-language facilities. | [S1](#source-s1), [S3](#source-s3) |
| [F21](../features/f21.md) | partial | Haskell implementation uses its GHC runtime's managed heap; collector configuration varies. Other interpreters need separate accounting. | [S8](#source-s8), [S9](#source-s9), [S10](#source-s10) |
| [F22](../features/f22.md) | not_applicable | Application resource handles/raw pointers are not configuration-language facilities. | [S1](#source-s1), [S3](#source-s3) |
| [F23](../features/f23.md) | partial | Optional/union modeling and import alternatives; well-typed expressions are documented never to throw or crash, so there is no exception mechanism. Recoverable host runtime failures are separate. | [S2](#source-s2), [S3](#source-s3), [S12](#source-s12) |
| [F24](../features/f24.md) | partial | Restricted effects and checked schemas; importer authority and resource budgets still matter. | [S3](#source-s3), [S12](#source-s12) |
| [F25](../features/f25.md) | not_applicable | Application task/channel/supervision contracts are outside the total configuration evaluator. | [S1](#source-s1), [S3](#source-s3) |
| [F26](../features/f26.md) | not_applicable | Application task/channel/supervision contracts are outside the total configuration evaluator. | [S1](#source-s1), [S3](#source-s3) |
| [F27](../features/f27.md) | not_applicable | Application task/channel/supervision contracts are outside the total configuration evaluator. | [S1](#source-s1), [S3](#source-s3) |
| [F28](../features/f28.md) | partial | Typed functions compute configuration; not unrestricted executable compiler plugins. | [S2](#source-s2), [S3](#source-s3) |
| [F29](../features/f29.md) | not_applicable | Runtime object reflection is outside the configuration data model. | [S1](#source-s1), [S4](#source-s4) |
| [F30](../features/f30.md) | partial | Import file/HTTP/environment data and export configuration; application host APIs remain outside. | [S2](#source-s2), [S3](#source-s3), [S5](#source-s5) |
| [F31](../features/f31.md) | partial | Normalized-expression hashes pin imports and verify cache hits; duplicate paths must remain consistent within one resolution. Not a version solver. | [S2](#source-s2), [S3](#source-s3), [S7](#source-s7) |
| [F32](../features/f32.md) | tooling | Type/normalization/hash tools, REPL, Haskell LSP/doc/export packages; exact editor behavior remains unqualified. | [S2](#source-s2), [S3](#source-s3), [S5](#source-s5), [S8](#source-s8) |
| [F33](../features/f33.md) | partial | Native bindings, external converters and pure renderers are distinct embedding paths; not a general application backend. | [S1](#source-s1), [S5](#source-s5), [S10](#source-s10) |
| [F34](../features/f34.md) | partial | Typed normalization and semantic identity support reviewable changes; machine resource bounds are separate. | [S2](#source-s2), [S3](#source-s3) |

## Source S1

[Language overview](https://dhall-lang.org/)

Inspected: Typed configuration, imports and host integration goals.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[Language tour](https://docs.dhall-lang.org/tutorials/Language-Tour.html)

Inspected: Functions, records/unions/options, import hashes, diagnostics and recursion rejection.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Safety guarantees](https://docs.dhall-lang.org/discussions/Safety-guarantees.html)

Inspected: Restricted imports, transitive CORS, semantic hashes, totality and pathological finite evaluation warning.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Built-in types](https://docs.dhall-lang.org/references/Built-in-types.html)

Inspected: Primitive types, typed lists/options and record/union forms.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[JSON/YAML generation](https://docs.dhall-lang.org/tutorials/Getting-started_Generate-JSON-or-YAML.html)

Inspected: Typed configuration to host data export; no host application correctness claim.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[Language semantics and implementation freedom](https://github.com/dhall-lang/dhall-lang/blob/master/standard/README.md)

Inspected: Expression/type forms, explicit type abstraction, normalization judgments, interchangeable data representations and implementation-specific marshalling.

Limits: Rolling standard, not a proof audit or implementation-conformance result.

## Source S7

[Import resolution and semantic cache contract](https://github.com/dhall-lang/dhall-lang/blob/master/standard/imports.md)

Inspected: Duplicate-import consistency, cycle rejection, remote/local and CORS boundaries, normalized cache encoding and hash failure rules.

Limits: Selected formal rules, not executed importer or cache-security tests.

## Source S8

[Haskell implementation and tool suite](https://github.com/dhall-lang/dhall-haskell)

Inspected: GHC build variants, native distributions, LSP/export tooling, integration tests and profiling workflow.

Limits: Current repository documentation; no build, compiler-pin or runtime qualification.

## Source S9

[Selected GHC runtime memory controls](https://downloads.haskell.org/ghc/9.12.2/docs/users_guide/runtime_control.html)

Inspected: Generational copying/compaction options, heap limits and post-limit exception-handler allocation quota.

Limits: Conditional on the GHC-built implementation/configuration; not a language-wide Dhall collector or process-RSS guarantee.

## Source S10

[Integration alternatives](https://docs.dhall-lang.org/howtos/How-to-integrate-Dhall.html)

Inspected: Native bindings versus external format converters versus pure text rendering; higher-order functions need native integration.

Limits: Documents alternatives, not equal maturity or security of all host bindings.

## Source S11

[dhall-lang standard releases](https://github.com/dhall-lang/dhall-lang/releases)

Inspected: Fetched 2026-10-12: latest tagged standard v23.1.0 (dated 16 Jan; binary Natural/Integer literals, Prelude.Function.composeList, grammar fixes), preceded by v23.0.0, v22.0.0, v21.1.0.

Limits: The releases page shows day and month but not the year; implementation adoption of each standard version is not qualified.

## Source S12

[Safety guarantees (repository source)](https://github.com/dhall-lang/dhall-lang/blob/master/docs/discussions/Safety-guarantees.md)

Inspected: Fetched 2026-10-12 as the source of S3: not Turing-complete, type-checking and evaluation of well-typed expressions finish, finite is not fast, no language support for recursion, imports as the only outside interaction, normal-form integrity hashes, remote/CORS import limits, well-typed files should never throw or crash.

Limits: Design guarantees as documented; no implementation conformance or resource-bound test.
