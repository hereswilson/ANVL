# Unison research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/unison.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Official rolling language/tooling docs re-read 2026-10-12. Latest stable release is release/1.3.0 (GitHub Releases 'Latest', dated 20 May, year not shown; 1.0 shipped in Nov 2025 per the official 1.0 page, release/1.0.0 dated 25 Nov). Release 1.1.1 notes and development runtime a1652e3ada28924cb9e75ff1d62408ee8df6b78f remain the separately pinned evidence from the 2026-10-03 review. The 2022 JIT article is retained as historical rationale, not current native-backend qualification. 2026-10-12 check: corrected the current-release statement and F03 exhaustiveness/enum coverage; rechecked F03/F04/F07/F12/F15/F23/F24; no execution.

[Source record](../records/unison.json)

## Design

Content-addressed typed definitions separate identity from names; structural versus unique data types make domain identity explicit. Abilities expose effect requirements and resumptions. This is a coherent alternative to text-first build systems, not merely a package hash bolted onto one. [S1](#source-s1)[S2](#source-s2)[S3](#source-s3)

## Implementation

UCM stores immutable content-addressed definitions and repairs dependency changes. Current pinned runtime inspection adds concrete tagged boxed/unboxed closures, captured continuations, managed arrays, libffi call metadata retention, and local thread bookkeeping with forkFinally; portable deployment documentation specifies .uc bytecode run by UCM. The older ANF/JIT account is historical rationale rather than a current backend-status claim. [S1](#source-s1), [S6](#source-s6), [S10](#source-s10), [S11](#source-s11), [S12](#source-s12), [S14](#source-s14), [S15](#source-s15)

## Strengths

Dependency-aware repair and coexisting versions are useful migration mechanisms. Explicit handler boundaries, eager collections, currying and type-aware MCP queries provide relatively small, composable programmer/agent surfaces. [S2](#source-s2)[S7](#source-s7)[S8](#source-s8)[S9](#source-s9) Bracketed resource use, portable dependency-inclusive bytecode and typed dynamic FFI provide practical mechanisms alongside code identity; release notes show FFI is no longer merely the older FAQ's future plan. [S11](#source-s11), [S12](#source-s12), [S16](#source-s16), [S18](#source-s18)

## Tradeoffs

Content-addressed code changes repository/tool expectations; effect availability and immutable hashes are not resource authorization. FFI reintroduces host ABI and lifetime obligations: call metadata must outlive each call, and typed preparation cannot establish that a foreign implementation matches its declared signature. Hosting privacy is separate from language abstraction. [S1](#source-s1), [S2](#source-s2), [S5](#source-s5), [S12](#source-s12), [S17](#source-s17)

## Worked boundary

Two structural four-constructor types can identify directions with card suits; unique identity prevents that confusion. Separately, replacing a function with a same-typed wrong answer remains type-compatible: update propagation cannot prove application correctness. [S3](#source-s3)[S6](#source-s6) A wrong C signature can violate the foreign-call contract despite a valid Unison function type; a private Share project does not itself make a record constructor opaque to code already holding its definition. A .uc file is not a standalone native binary. [S11](#source-s11), [S12](#source-s12), [S17](#source-s17)

## Alternatives

Compare ordinary source/lockfile plus dependency graph and explicit migration patches before adopting semantic identity. Compare typed capability records with handlers where resumption power is unnecessary. These are ANVL alternatives, not claims of equivalent Unison behavior. [S1](#source-s1)[S2](#source-s2)

## ANVL implications

B8/B9 own F18/F31/F34: preserve ANVL accepted identity rules while testing source-bound evidence keys and guided repair. B6 owns effect comparison. Hash integrity must remain distinct from publisher authorization and runtime configuration. No codebase-storage redesign is approved. [S1](#source-s1)[S6](#source-s6) Keep B5/B7/B10 resource lifetime, explicit FFI signatures and portable-artifact requirements separate from B8/B9 semantic identity; benchmark neither bytecode nor native backends by label alone.

## Experiment

Pending independent trial: freeze rename-only, changed dependency, same-type behavior change, incompatible schema, coexistence and revoked-permission cases. Compare text/lockfile baseline with structured identities; judge outputs with separately written application oracles and authority checks, counting stale acceptance and repair effort. Earlier finite ANVL identity trials are inherited, not a UCM benchmark. [S3](#source-s3)[S6](#source-s6) Add interrupted bracketed IO, failing cleanup, wrong FFI signatures in an isolated harness, stale library visibility assumptions and bytecode-runtime version mismatches; lifetime/authority escapes or silently accepted stale results falsify transfer. These are proposed tests, not executed here.

## AI native considerations

MCP provides actual structured query/typecheck tools, not just marketing. Test relevance/token/repair gains on isolated tasks while preserving approval boundaries and including wrong-but-well-typed changes; a model's successful tool invocation is not correctness. [S7](#source-s7)

## Open questions

The scoped documentary review now includes current pinned runtime/FFI/threading and deployment/hosting sources. Remaining qualifications: exact cancellation/masking behavior of the inaccessible bracket implementation, application-level structured lifetimes, source-level opacity (not inferred from hosting ACLs), full numeric overflow policy and native-backend parity. Selected FFI/GC evidence is not a whole-runtime security or performance audit; no new runtime or MCP runs occurred. 2026-10-12: current stable release is 1.3.0 (1.0 in Nov 2025) [S19](#source-s19), [S20](#source-s20); the language-reference match page still describes run-time match failure while the fundamentals page documents typechecker rejection [S21](#source-s21); bounded polymorphism remains a FAQ design question [S5](#source-s5).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Lexical definitions, arithmetic, conditional expressions and functions. | [S4](#source-s4), [S9](#source-s9) |
| [F02](../features/f02.md) | partial | Recursion/tail calls and folds provide iteration; no imperative-loop inventory claimed. | [S9](#source-s9), [S10](#source-s10) |
| [F03](../features/f03.md) | language | Parameterized variants, payload-less unique types, records, tuples and constructor/guard matching; non-exhaustive matches are rejected by the typechecker. | [S3](#source-s3), [S4](#source-s4), [S21](#source-s21), [S22](#source-s22) |
| [F04](../features/f04.md) | partial | Eager List/Map/Set plus runtime-backed mutable/immutable arrays and byte arrays with selected bounds checks; complete slice/alias invariants remain unqualified. | [S8](#source-s8), [S13](#source-s13) |
| [F05](../features/f05.md) | partial | Text, Bytes, UTF-8 file APIs and Pattern text matching; full normalization/binary codec policies uninspected. | [S4](#source-s4) |
| [F06](../features/f06.md) | partial | Nat arithmetic and explicit Int conversion examples; precision/overflow/vector semantics not established. | [S6](#source-s6), [S9](#source-s9) |
| [F07](../features/f07.md) | language | Lexically scoped lambdas, currying and higher-order functions. | [S9](#source-s9) |
| [F08](../features/f08.md) | partial | Explicit delayed computations and map/filter/fold; ordinary lists remain eager. | [S4](#source-s4), [S8](#source-s8) |
| [F09](../features/f09.md) | partial | Currying, application pipelines and tuple arguments; named/default/variadic forms not established. | [S9](#source-s9) |
| [F10](../features/f10.md) | partial | Algebraic constructors and record composition; visibility-enforced representation hiding not established. | [S3](#source-s3), [S4](#source-s4) |
| [F11](../features/f11.md) | partial | Record accessor/update helpers generated; not a class-method system. | [S4](#source-s4) |
| [F12](../features/f12.md) | partial | No type classes 'or at least, not yet' (FAQ); abilities declare operations implemented by handlers, and records of functions can be passed explicitly. | [S2](#source-s2), [S5](#source-s5) |
| [F13](../features/f13.md) | partial | Handlers supply runtime-selected interpretations; general plugin ABI not established. | [S2](#source-s2) |
| [F14](../features/f14.md) | unknown | No sufficient fresh evidence for the inheritance/delegation family in the inspected scope. | unverified |
| [F15](../features/f15.md) | language | Parametric data/functions and ability polymorphism with inference. | [S2](#source-s2), [S5](#source-s5) |
| [F16](../features/f16.md) | partial | Structural/unique identity and Optional variants; not arbitrary structural subtyping. | [S3](#source-s3), [S4](#source-s4) |
| [F17](../features/f17.md) | unknown | No sufficient fresh evidence for the advanced type relations family in the inspected scope. | unverified |
| [F18](../features/f18.md) | partial | Namespaces map names to hashed definitions; projects/branches and private Share hosting organize and restrict distribution. This does not establish source-level private constructors or opaque module seals. | [S1](#source-s1), [S6](#source-s6), [S17](#source-s17) |
| [F19](../features/f19.md) | partial | Immutable values support sharing; linear borrow checking not established. | [S1](#source-s1) |
| [F20](../features/f20.md) | partial | The base bracket idiom acquires a handle, runs work and closes it; runtime forkFinally/finally also clean internal bookkeeping. Full masking, cancellation and failing-release semantics remain unverified. | [S16](#source-s16), [S15](#source-s15) |
| [F21](../features/f21.md) | partial | Pinned GHC runtime uses managed boxed closures/arrays, references and captured continuations, with explicit Keep retention. Shared/cyclic representation is supported in design; GC timing and resource release are not language guarantees. | [S10](#source-s10), [S14](#source-s14) |
| [F22](../features/f22.md) | partial | Pinned runtime implements libffi dynamic calls with typed C signatures, fixed/variadic preparation and retained ForeignPtr metadata. FFI exists, but pointer lifetime, callback/ABI portability and freestanding operation are separate qualifications. | [S12](#source-s12), [S18](#source-s18) |
| [F23](../features/f23.md) | language | Exception abilities/handlers and Optional/Either data. | [S2](#source-s2), [S4](#source-s4) |
| [F24](../features/f24.md) | language | Type-level ability requirements constrain effect availability; not OS authorization or resource bounds. | [S2](#source-s2) |
| [F25](../features/f25.md) | partial | Remote fork/await and runtime local Fork are accompanied by killThread-based cancellation and forkFinally bookkeeping. These do not establish universal scoped-task cancellation or cleanup guarantees. | [S4](#source-s4), [S13](#source-s13), [S15](#source-s15) |
| [F26](../features/f26.md) | library | MVar and STM/TVar operations are backed by host concurrency primitives; unsafe internal STM bridging is implementation machinery, not a user guarantee that arbitrary side effects are transactional. | [S4](#source-s4), [S13](#source-s13), [S15](#source-s15) |
| [F27](../features/f27.md) | partial | Remote computation and dependency transfer; general supervisor/restart/hot-upgrade guarantees not established. | [S1](#source-s1), [S5](#source-s5) |
| [F28](../features/f28.md) | partial | Generated record operations and structured code management; macro system not established. | [S4](#source-s4), [S6](#source-s6) |
| [F29](../features/f29.md) | partial | Type/term links and code metadata; broad reflective mutation not claimed. | [S1](#source-s1), [S4](#source-s4) |
| [F30](../features/f30.md) | partial | Selected builtins cover files, sockets, processes, clocks, TLS and cryptographic operations; broad integration is implemented, not merely planned. Database drivers and full protocol/security properties are outside this review. | [S4](#source-s4), [S13](#source-s13) |
| [F31](../features/f31.md) | tooling | UCM/Share support dependency namespaces, releases, contributor branches, coexistence and guided upgrades; project privacy is a hosting policy distinct from package semantic correctness. | [S1](#source-s1), [S6](#source-s6), [S17](#source-s17) |
| [F32](../features/f32.md) | tooling | UCM watches, type feedback, editor/LSP and dependency-aware repair. | [S5](#source-s5), [S6](#source-s6) |
| [F33](../features/f33.md) | partial | compile emits dependency-inclusive .uc bytecode run by UCM. Content-addressed distribution is distinct from machine-code compilation; the 2022 Chez/JIT work is historical and does not prove current native-target parity. | [S10](#source-s10), [S11](#source-s11) |
| [F34](../features/f34.md) | tooling | Structured code/dependency identity and MCP inspection/typecheck tools; no measured AI superiority. | [S1](#source-s1), [S7](#source-s7) |

## Source S1

[The big idea](https://www.unison-lang.org/docs/the-big-idea/)

Inspected: Content-addressed definitions, dependency hashing, names, coexistence and code movement.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Abilities and handlers](https://www.unison-lang.org/docs/language-reference/abilities-and-ability-handlers/)

Inspected: Ability inclusion rule, inference, top-level purity, handlers and resumptions.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Unique types](https://www.unison-lang.org/docs/language-reference/unique-types/)

Inspected: Structural identity and domain-confusion example; generated unique identity.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Syntax at a glance](https://www.unison-lang.org/docs/at-a-glance/)

Inspected: Core forms, records, Text/Pattern, IO, Remote fork/await and STM examples.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[General FAQ](https://www.unison-lang.org/docs/usage-topics/general-faqs/)

Inspected: Type classes, strictness, developing FFI, distributed security questions, update propagation and runtime FAQ.

Limits: Rolling FAQ includes plans and historical descriptions; not proof all planned security/runtime capabilities ship.

## Source S6

[Updating code](https://www.unison-lang.org/docs/usage-topics/workflow-how-tos/update-code/)

Inspected: Temporary repair branches, transitive impacted terms, deletions, library upgrade workflow.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S7

[MCP setup](https://www.unison-lang.org/docs/usage-topics/mcp-setup/)

Inspected: Tool surface for definition/dependency/type search, typechecking and project context; process isolation recommendations.

Limits: Tool availability is documented, not an evaluated AI productivity or security guarantee.

## Source S8

[Common collections](https://www.unison-lang.org/docs/fundamentals/values-and-functions/common-collection-types/)

Inspected: Homogeneous eager lists, Map and Set constructors and operations.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S9

[Functions](https://www.unison-lang.org/docs/fundamentals/values-and-functions/functions/)

Inspected: Currying, lexical blocks, lambdas, higher-order functions and unused-expression checking.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S10

[JIT early progress report](https://www.unison-lang.org/blog/jit-announce/)

Inspected: 2022 rationale: GHC runtime, ANF, native-code target requirements, delimited continuations and Chez prototype.

Limits: Historical implementation explanation, not current JIT completion or reproduced speed comparison.

## Source S11

[Running Unison programs: portable bytecode packaging](https://www.unison-lang.org/docs/usage-topics/running-programs/)

Inspected: run main signatures, IO/Exception handling and command-line arguments; compile emits .uc dependency-inclusive bytecode consumed by ucm run.compiled.

Limits: Current documentation, not a claim that portable bytecode is native machine code or tested on all platforms.

## Source S12

[Unison dynamic FFI implementation](https://github.com/unisonweb/unison/blob/a1652e3ada28924cb9e75ff1d62408ee8df6b78f/unison-runtime/src/Unison/Runtime/Foreign/Dynamic.hs)

Inspected: Selected FFType encodings, CSpec ForeignPtr lifetimes, prepareSpec fixed/variadic libffi calls and callForeign lifetime retention.

Limits: Pinned development source, not universal FFI ABI/callback correctness or a release compatibility guarantee.

## Source S13

[Unison foreign runtime function implementations](https://github.com/unisonweb/unison/blob/a1652e3ada28924cb9e75ff1d62408ee8df6b78f/unison-runtime/src/Unison/Runtime/Foreign/Function.hs)

Inspected: Selected filesystem/socket close operations, killThread mapping, MVar/TVar/STM, bound-checked arrays/byte arrays, crypto imports and foreign-memory helpers.

Limits: Selected function bodies, not every builtin or full standard library audit; no executable security claim.

## Source S14

[Unison runtime value/stack representations](https://github.com/unisonweb/unison/blob/a1652e3ada28924cb9e75ff1d62408ee8df6b78f/unison-runtime/src/Unison/Runtime/Stack.hs)

Inspected: Selected tagged boxed/unboxed values, data closures, captured continuations, managed arrays, host IORef references, and Keep constructor retaining values from GC.

Limits: GHC-hosted representation and retention evidence; collector latency and cyclic workload behavior not benchmarked.

## Source S15

[Unison machine threading and exception boundaries](https://github.com/unisonweb/unison/blob/a1652e3ada28924cb9e75ff1d62408ee8df6b78f/unison-runtime/src/Unison/Runtime/Machine.hs)

Inspected: Selected Fork/Atomically/TryForce sandbox checks, asynchronous exception conversion, forkEval with forkFinally and thread tracking, profiler cleanup with finally.

Limits: Internal lifetime handling is not evidence of a universal application structured-concurrency guarantee.

## Source S16

[Unison Wordle file reader: bracketed cleanup](https://www.unison-lang.org/docs/labs/wordle/docs/game-loop/)

Inspected: The basic.readFile implementation acquires a handle and calls bracket with Handle.close around chunked reads and UTF-8 conversion.

Limits: Tutorial usage establishes a library cleanup idiom; linked Share definition was inaccessible, so masking/async failure semantics are not asserted.

## Source S17

[Unison Share projects, visibility and library conventions](https://www.unison-lang.org/docs/tooling/unison-share/)

Inspected: Primary documentation on project privacy defaults, contributor branches, release/library conventions and namespaces as name mappings.

Limits: Host access control is not source-language private constructor or abstract-type enforcement.

## Source S18

[Unison release 1.1.1 changes](https://github.com/unisonweb/unison/releases)

Inspected: Release 1.1.1 entries for FFI null pointers, Integer/Natural serialization and sandboxed tests; distinguishes implementation updates from older FAQ roadmap statements.

Limits: Release-specific notes, not evidence that all trunk FFI additions belong to that release.

## Source S19

[Unison 1.0 announcement page](https://www.unison-lang.org/unison-1-0/)

Inspected: 2026-10-12: timeline places the 1.0 release in Nov 2025; 1.0 marks a point where 'the language, distributed runtime, and developer workflow have stabilized'.

Limits: Announcement page; no formal compatibility guarantee is spelled out.

## Source S20

[Unison GitHub releases](https://github.com/unisonweb/unison/releases)

Inspected: 2026-10-12: release/1.3.0 marked Latest (20 May; ECDSA P-256 builtins, Bytes-literal patterns, reaping IO.process.start children, TLS ALPN), 1.2.0 (17 Apr), 1.1.1 (24 Feb), 1.1.0, 1.0.2, 1.0.1, 1.0.0 (25 Nov); trunk development build (07 Aug).

Limits: Release list without years on recent entries; individual binaries not run.

## Source S21

[Pattern matching (fundamentals)](https://www.unison-lang.org/docs/fundamentals/control-flow/pattern-matching)

Inspected: 2026-10-12: 'It's required to handle all possible values when pattern matching'; a non-exhaustive match 'will not typecheck' with 'Pattern match doesn't cover all possible cases'; `|` guards.

Limits: Tutorial page; the language-reference match page still says the no-match error occurs at runtime, which this page supersedes for current UCM.

## Source S22

[Unique and structural types (fundamentals)](https://www.unison-lang.org/docs/fundamentals/data-types/unique-and-structural-types/)

Inspected: 2026-10-12: 'A type is "unique" by default'; `structural` keyword for structurally identified types; payload-less constructors (Genre).

Limits: Tutorial page; equality/ordering of user values not covered.
