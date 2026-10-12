# Roc research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/roc.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Current main/new Zig-compiler docs as fetched 2026-10-12: docs/mini-tutorial-new-compiler.md and the docs/langref markdown on the roc-lang/roc main branch (the fetch does not pin a docs commit); newest new-compiler nightly at check time nightly-2026-10-11-7d256b9 (roc commit 7d256b9). Explicitly pre-0.1 with no numbered release; the author reported feature parity with the Rust compiler in July 2026 and plans 0.1.0 later in 2026. Old Rust-compiler facts (last release alpha4-rolling, commit d73ea10; the roc-lang.org abilities page) and items the langref marks unimplemented are labelled separately; alpha4 examples are not assumed compatible. 2026-10-12 check: an earlier same-day attempt was blocked by HTTP 429; this pass rechecked all 34 cells and the review, refined F02/F04/F07/F09/F12/F14/F23/F24/F25/F28 notes and sources, corrected the implementation citation, no support value changed, no execution.

[Source record](../records/roc.json)

## Design

A small inferred functional/value language separates application logic from a single domain-specific platform; explicit failure tags preserve error meaning [S1](#source-s1), [S2](#source-s2), [S4](#source-s4). Ad hoc polymorphism is compile-time static dispatch on methods with where clauses, which replaced the old compiler's abilities, and purity is inferred as a binary pure/effectful distinction [S7](#source-s7), [S8](#source-s8), [S16](#source-s16).

## Implementation

The new compiler is a Zig rewrite of the original Rust compiler; its author reported feature parity in July 2026 but there is still no numbered release [S13](#source-s13). Nightlies are new-compiler builds, while alpha4-rolling remains the last old-compiler release [S14](#source-s14), [S15](#source-s15). Host code controls entry, allocation and I/O, and the platforms reference acknowledges unfinished concurrent scheduling [S2](#source-s2), [S17](#source-s17). 2026-10-12 correction: this sentence previously cited only [S2](#source-s2), [S5](#source-s5), which do not state the Zig rewrite.

## Strengths

Coherent platform APIs can eliminate inapplicable operations, while explicit imports and method constraints make source dependencies more inspectable [S2](#source-s2), [S4](#source-s4).

## Tradeoffs

One platform cannot simply compose with another. Native hosts remain trusted, and version/content identity constrains platform-specific packages. Stronger advanced type systems are deliberately outside scope [S2](#source-s2), [S4](#source-s4). With no effect polymorphism, higher-order APIs come in pure and effectful pairs such as map_ok and map_ok! [S8](#source-s8).

## Worked boundary

Worked case: a package tied to platform version/hash A cannot silently use B's differently authorized file API. Also roc may run reachable code despite type errors and exit nonzero; an execution-authorizing workflow must gate with roc check first [S1](#source-s1), [S2](#source-s2).

## Alternatives

Compare one domain host, explicit capability adapters and separately sandboxed plugins. ANVL need not copy Roc's single-platform rule to obtain visible authority boundaries [S6](#source-s6).

## ANVL implications

F18/F23/F24/F30/F31/F33 route B6/B7/B8/B9/B10; reuse platform/host-identity gates. New host runtime or compatibility commitments still require approval [S6](#source-s6). For derived equality/hashing and effect forwarding, compare Roc's compiler-derived is_eq/to_hash with nominal opt-in, its unchecked hash-equality agreement rule and its pure/effectful API pairs [S7](#source-s7), [S8](#source-s8).

## Experiment

Proposed B7/B9: swap host identity, omit authority, mismatch package hash, fail allocation and inject invalid source. Require fail-closed approval and independently checked outcomes before scoring wrapper overhead [S6](#source-s6).

## AI native considerations

P02/P09 can borrow explicit error/type context and deterministic formatting. Type errors that do not stop evaluation are a concrete reason to separate exploration from authorized execution [S1](#source-s1).

## Open questions

Current main is evolving, not production-qualified. Concurrent scheduling and host construction documentation remain incomplete; these are documented product limits. The langref is heavily WIP and marks only some gaps as unimplemented (continue, subscript, alias modules) [S18](#source-s18), [S19](#source-s19). No stability, universal safety or AI-performance claim follows [S2](#source-s2), [S5](#source-s5).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, expressions and functions. | [S1](#source-s1) |
| [F02](../features/f02.md) | language | for and while loops, break, var locals and early return; tail calls guaranteed; continue not yet implemented. | [S1](#source-s1), [S8](#source-s8), [S10](#source-s10), [S19](#source-s19) |
| [F03](../features/f03.md) | language | Records, tuples, tag unions and match with guards, alternatives and exhaustiveness errors. | [S1](#source-s1) |
| [F04](../features/f04.md) | partial | Builtin contiguous refcounted List, insertion-ordered hash Dict, Set and lazy Iter; no sorted map, deque or priority queue documented; sort/search contracts unread. | [S1](#source-s1), [S3](#source-s3), [S12](#source-s12) |
| [F05](../features/f05.md) | partial | UTF-8 Str; advanced Unicode via libraries. | [S4](#source-s4) |
| [F06](../features/f06.md) | partial | Fixed integers/floats/decimal; builtin bigints excluded. | [S4](#source-s4) |
| [F07](../features/f07.md) | language | First-class closures/functions; no currying or partial application. | [S1](#source-s1), [S8](#source-s8) |
| [F08](../features/f08.md) | partial | fold/iteration; general lazy generators unestablished. | [S1](#source-s1) |
| [F09](../features/f09.md) | partial | Fixed-arity calls; no currying or partial application; named/default facilities not established. | [S4](#source-s4), [S8](#source-s8) |
| [F10](../features/f10.md) | partial | Records/type modules; class construction unestablished. | [S1](#source-s1), [S3](#source-s3) |
| [F11](../features/f11.md) | partial | Type-associated method syntax, not class dispatch. | [S1](#source-s1) |
| [F12](../features/f12.md) | language | Static dispatch: where clauses require methods, satisfied structurally and resolved at compile time; replaces the old compiler's abilities. | [S1](#source-s1), [S7](#source-s7), [S16](#source-s16) |
| [F13](../features/f13.md) | partial | Functions/tagged alternatives; plugin host controls integration. | [S1](#source-s1), [S2](#source-s2) |
| [F14](../features/f14.md) | absent | Value/type-module model has no class inheritance; no type is a subtype of another. | [S3](#source-s3), [S11](#source-s11) |
| [F15](../features/f15.md) | language | Parameterized types, Hindley-Milner inference and per-type specialization. | [S1](#source-s1), [S11](#source-s11) |
| [F16](../features/f16.md) | language | Structural records/tag unions; no null. | [S1](#source-s1) |
| [F17](../features/f17.md) | partial | Type parameters; higher-kinded/dependent types excluded. | [S4](#source-s4) |
| [F18](../features/f18.md) | language | Explicit modules/imports; no wildcard imports. | [S4](#source-s4) |
| [F19](../features/f19.md) | partial | Value semantics; user ownership annotations deliberately excluded. | [S4](#source-s4) |
| [F20](../features/f20.md) | partial | Host allocation lifecycle; general deterministic cleanup unreviewed. | [S2](#source-s2) |
| [F21](../features/f21.md) | partial | Automatic host-managed allocation; cycles unreviewed. | [S2](#source-s2) |
| [F22](../features/f22.md) | partial | Foreign access only through selected platform. | [S2](#source-s2) |
| [F23](../features/f23.md) | language | Try with explicit error tags and ? propagation; crash for bugs; no exceptions. | [S1](#source-s1), [S9](#source-s9) |
| [F24](../features/f24.md) | partial | Inferred pure/effectful (-> / =>) distinction, no effect polymorphism, platform I/O boundary. | [S1](#source-s1), [S2](#source-s2), [S8](#source-s8) |
| [F25](../features/f25.md) | partial | Platform scheduling architecture incomplete. | [S2](#source-s2), [S17](#source-s17) |
| [F26](../features/f26.md) | partial | Immutable values; practical task scheduling incomplete. | [S1](#source-s1), [S2](#source-s2) |
| [F27](../features/f27.md) | partial | Crash response host-defined, not durable recovery guaranteed. | [S1](#source-s1) |
| [F28](../features/f28.md) | partial | Constant evaluation and compiler-derived methods; macros unestablished. | [S1](#source-s1), [S7](#source-s7) |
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

## Source S7

[Language reference: Static Dispatch (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/static-dispatch.md)

Inspected: Methods in nominal types' .{ } blocks, value.method = Type.method, special method names (is_eq, to_hash, is_lt..., iter), compiler-derived is_eq/to_hash/parser_for/encoder_for/map/map! for structural types and nominal opt-in, where clauses and where aliases, structural satisfaction, no runtime method tables, per-type compilation, hash/equality agreement obligation.

Limits: Langref is marked heavily WIP; describes the new-compiler language design and does not mark every unimplemented part. The rendered roc-lang.org page could not be read past its builtin navigation.

## Source S8

[Language reference: Functions (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/functions.md)

Inspected: Lambda-only syntax, closures and make_adder, function-value representation, no currying/partial application, pure -> versus effectful =>, ! suffix warning, purity inference, no either-pure-or-effectful syntax (map_ok/map_ok!), side effects only via platform functions, dbg/expect/crash allowed in pure code, guaranteed tail calls.

Limits: WIP reference; it says purity warnings are not fully implemented and wrong purity annotations are currently reported as type mismatch errors.

## Source S9

[Language reference: Errors (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/errors.md)

Inspected: Try Ok/Err, ? early return, automatic union of error tags across ? uses, expr ? Tag wrapping, map_err, ??, crash versus Try, 'Roc doesn't have exceptions'.

Limits: WIP reference; no execution.

## Source S10

[Language reference: Loops (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/loops.md)

Inspected: for over iterators and ranges, for! over streams, while, break, while True infinite loops, return inside loops.

Limits: WIP reference; notes the dedicated exhaustiveness error for for-patterns and compile-time infinite-loop handling are unfinished.

## Source S11

[Language reference: Types (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/types.md)

Inspected: Hindley-Milner inference of most general types, only functions generalized, var never generalized, type variables and parameterized nominal types, where clauses, no subtyping, no higher-kinded or higher-rank variables, per-type copies (monomorphization) and experimental --specialize=no, alias/nominal/opaque declarations.

Limits: WIP reference; const generics and dependent types not discussed.

## Source S12

[Language reference: Lists (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/lists.md)

Inspected: Contiguous refcounted heap array, capacity and growth factor, in-place update when unshared and copy when shared, get returning Try with OutOfBounds, non-copying slices that keep the original alive, flat-list advice for grids.

Limits: Individual List function contracts (sort stability, search) are not in this page.

## Source S13

[How our Rust-to-Zig rewrite is going (Richard Feldman)](https://rtfeldman.com/rust-to-zig)

Inspected: Dated 2026-07-15: new Zig compiler reached feature parity with the original Rust compiler; not a formal release; 0.1.0 targeted later in 2026; expect bugs, incomplete features and unfinished docs.

Limits: Language author's personal blog, not roc-lang.org; does not list remaining gaps or individual language changes.

## Source S14

[roc-lang/nightlies latest release](https://github.com/roc-lang/nightlies/releases/latest)

Inspected: nightly-2026-10-11-7d256b9: 'Nightly build of new Roc compiler from roc-lang/roc commit 7d256b9'.

Limits: Release metadata only; binaries not downloaded or run.

## Source S15

[roc-lang/roc releases (alpha1 to alpha4 rolling)](https://github.com/roc-lang/roc/releases)

Inspected: Old-compiler releases: alpha2 migration (Task removed for effectful ! functions, snake_case, ? on Result, Result.map_ok); alpha4-rolling (commit d73ea10, published 26 Aug, year not displayed) points to roc-lang/nightlies for the new compiler with limited platform support.

Limits: Old Rust compiler only; release notes, not a language reference.

## Source S16

[Abilities (roc-lang.org, old compiler)](https://www.roc-lang.org/abilities)

Inspected: Old-compiler abilities: Eq, Hash, Inspect, Encoding, Decoding builtin abilities; automatic derivation for numbers, records and tags; opaque types opt in with implements [Eq, Hash]; Eq not derived for F32/F64; Sort ability a proposal not started.

Limits: Page still served but uses older camelCase naming and no compiler notice; the new langref says static dispatch is Roc's only ad hoc polymorphism, so this describes the old compiler only.

## Source S17

[Language reference: Platforms (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/platforms.md)

Inspected: Exactly one platform per application, platform-provided I/O and allocation, host starts first, identical platform version and content hash for packages, foreign calls only through the platform, security benefits ('no escape hatches'), concurrent scheduling pieces not yet built.

Limits: Markdown source of S2; contains no alpha4/nightly wording on 2026-10-12. Does not discuss host trust.

## Source S18

[Language reference README (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/README.md)

Inspected: Section list (26 pages) and status: 'This is heavily WIP!'; missing sections and outdated information become bugs only once complete.

Limits: Status statement only.

## Source S19

[Language reference: Statements (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/statements.md)

Inspected: var reassignment, return, crash (after-crash behaviour platform-defined), top-level and inline expect (inline omitted from optimized builds; failure does not stop the program), dbg, import, continue marked 'This has not been implemented yet.'

Limits: WIP reference; its inline-expect failure rule differs from the mini tutorial's wording (S1).
