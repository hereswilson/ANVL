# Roc research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/roc.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-03 UTC. Scope: Current main/new Zig-compiler docs, explicitly pre-0.1; alpha4 examples are separate and not assumed compatible.

[Source record](../records/roc.json)

## Design

A small inferred functional/value language separates application logic from a single domain-specific platform; explicit failure tags preserve error meaning [S1](#source-s1), [S2](#source-s2), [S4](#source-s4).

## Implementation

The new compiler is in Zig. Host code controls entry, allocation and I/O; public docs distinguish it from alpha4 and acknowledge unfinished concurrent scheduling [S2](#source-s2), [S5](#source-s5).

## Strengths

Coherent platform APIs can eliminate inapplicable operations, while explicit imports and method constraints make source dependencies more inspectable [S2](#source-s2), [S4](#source-s4).

## Tradeoffs

One platform cannot simply compose with another. Native hosts remain trusted, and version/content identity constrains platform-specific packages. Stronger advanced type systems are deliberately outside scope [S2](#source-s2), [S4](#source-s4).

## Worked boundary

Worked case: a package tied to platform version/hash A cannot silently use B's differently authorized file API. Also roc may run reachable code despite type errors and exit nonzero; an execution-authorizing workflow must gate with roc check first [S1](#source-s1), [S2](#source-s2).

## Alternatives

Compare one domain host, explicit capability adapters and separately sandboxed plugins. ANVL need not copy Roc's single-platform rule to obtain visible authority boundaries [S6](#source-s6).

## ANVL implications

F18/F23/F24/F30/F31/F33 route B6/B7/B8/B9/B10; reuse platform/host-identity gates. New host runtime or compatibility commitments still require approval [S6](#source-s6).

## Experiment

Proposed B7/B9: swap host identity, omit authority, mismatch package hash, fail allocation and inject invalid source. Require fail-closed approval and independently checked outcomes before scoring wrapper overhead [S6](#source-s6).

## AI native considerations

P02/P09 can borrow explicit error/type context and deterministic formatting. Type errors that do not stop evaluation are a concrete reason to separate exploration from authorized execution [S1](#source-s1).

## Open questions

Current main is evolving, not production-qualified. Concurrent scheduling and host construction documentation remain incomplete; these are documented product limits. No stability, universal safety or AI-performance claim follows [S2](#source-s2), [S5](#source-s5).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, expressions and functions. | [S1](#source-s1) |
| [F02](../features/f02.md) | language | for, mutable locals and early return. | [S1](#source-s1) |
| [F03](../features/f03.md) | language | Records, tag unions and exhaustive match. | [S1](#source-s1) |
| [F04](../features/f04.md) | partial | Lists and collection builtins; individual contracts unreviewed. | [S1](#source-s1), [S3](#source-s3) |
| [F05](../features/f05.md) | partial | UTF-8 Str; advanced Unicode via libraries. | [S4](#source-s4) |
| [F06](../features/f06.md) | partial | Fixed integers/floats/decimal; builtin bigints excluded. | [S4](#source-s4) |
| [F07](../features/f07.md) | language | First-class closures/functions. | [S1](#source-s1) |
| [F08](../features/f08.md) | partial | fold/iteration; general lazy generators unestablished. | [S1](#source-s1) |
| [F09](../features/f09.md) | partial | Fixed-arity calls; named/default facilities unreviewed. | [S4](#source-s4) |
| [F10](../features/f10.md) | partial | Records/type modules; class construction unestablished. | [S1](#source-s1), [S3](#source-s3) |
| [F11](../features/f11.md) | partial | Type-associated method syntax, not class dispatch. | [S1](#source-s1) |
| [F12](../features/f12.md) | language | Method requirements constrain type variables. | [S1](#source-s1) |
| [F13](../features/f13.md) | partial | Functions/tagged alternatives; plugin host controls integration. | [S1](#source-s1), [S2](#source-s2) |
| [F14](../features/f14.md) | absent | Value/type-module model has no class inheritance. | [S3](#source-s3) |
| [F15](../features/f15.md) | language | Parameterized types and inference. | [S1](#source-s1) |
| [F16](../features/f16.md) | language | Structural records/tag unions; no null. | [S1](#source-s1) |
| [F17](../features/f17.md) | partial | Type parameters; higher-kinded/dependent types excluded. | [S4](#source-s4) |
| [F18](../features/f18.md) | language | Explicit modules/imports; no wildcard imports. | [S4](#source-s4) |
| [F19](../features/f19.md) | partial | Value semantics; user ownership annotations deliberately excluded. | [S4](#source-s4) |
| [F20](../features/f20.md) | partial | Host allocation lifecycle; general deterministic cleanup unreviewed. | [S2](#source-s2) |
| [F21](../features/f21.md) | partial | Automatic host-managed allocation; cycles unreviewed. | [S2](#source-s2) |
| [F22](../features/f22.md) | partial | Foreign access only through selected platform. | [S2](#source-s2) |
| [F23](../features/f23.md) | language | Try with explicit error tags and propagation. | [S1](#source-s1) |
| [F24](../features/f24.md) | partial | Pure/effectful distinction and platform I/O boundary. | [S1](#source-s1), [S2](#source-s2) |
| [F25](../features/f25.md) | partial | Platform scheduling architecture incomplete. | [S2](#source-s2) |
| [F26](../features/f26.md) | partial | Immutable values; practical task scheduling incomplete. | [S1](#source-s1), [S2](#source-s2) |
| [F27](../features/f27.md) | partial | Crash response host-defined, not durable recovery guaranteed. | [S1](#source-s1) |
| [F28](../features/f28.md) | partial | Constant evaluation; macros unestablished. | [S1](#source-s1) |
| [F29](../features/f29.md) | unknown | General reflection contract not established. | unverified |
| [F30](../features/f30.md) | library | Domain platform supplies service primitives. | [S2](#source-s2) |
| [F31](../features/f31.md) | partial | Platform/package identity by version/hash. | [S2](#source-s2) |
| [F32](../features/f32.md) | tooling | check/test/fmt/repl with explicit exit statuses. | [S1](#source-s1) |
| [F33](../features/f33.md) | partial | Native/Wasm design; actual target matrix not qualified. | [S4](#source-s4) |
| [F34](../features/f34.md) | partial | Structured CLI outputs helpful; checked agent edits unestablished. | [S1](#source-s1) |

## Source S1

[New-compiler mini tutorial](https://raw.githubusercontent.com/roc-lang/roc/main/docs/mini-tutorial-new-compiler.md)

Inspected: Current syntax, loops, records/tags, Try, inference, effects, tests and nonblocking checking.

Limits: Work in progress; source tutorial is not a compiler conformance run.

## Source S2

[Platforms](https://www.roc-lang.org/docs/main/langref/platforms/)

Inspected: Single platform, host I/O/allocation, exact version/hash identity and scheduling limits.

Limits: Native host is trusted; concurrent scheduling still has missing pieces.

## Source S3

[Language reference](https://www.roc-lang.org/docs/main/langref/)

Inspected: Declaration/type/module organization and current builtin reference navigation.

Limits: Rolling documentation; individual library implementations not audited.

## Source S4

[FAQ rationale](https://www.roc-lang.org/faq)

Inspected: Explicit errors, no wildcard imports, type-system limits, platform noncomposition and target choices.

Limits: Author reasoning, not comparative productivity or universal type-theory proof.

## Source S5

[Compiler repository README](https://raw.githubusercontent.com/roc-lang/roc/main/README.md)

Inspected: Project/compiler state and contribution/build context.

Limits: Not a stable-release guarantee.

## Source S6

[Inherited Roc screening](../../languages/roc.md)

Inspected: 2026-09-29 platform/authority and migration comparisons.

Limits: No Roc runtime execution.
