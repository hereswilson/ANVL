# Elixir research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/elixir.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Elixir/Mix docs displayed 1.20.4 (released 2026-08-28; v1.20.0 on 2026-06-03 made every program gradually type checked by inference, with user signatures still future); OTP is a separately pinned runtime. Typespecs and set-theoretic checking must not be conflated. 2026-10-12 check: versions confirmed, F16/F17 notes updated for the v1.20 stage, no support changes.

[Source record](../records/elixir.json)

## Design

Elixir combines BEAM fault-oriented execution with concise functional APIs, protocols and hygienic macros. Its evolving type system must be read separately from traditional Erlang-compatible typespecs. [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S5](#source-s5)

## Implementation

Compiler/macros and Mix release sit above OTP. BEAM GC/process semantics are shared evidence, not an independent replication; release deployment still depends on native/system closure. [S5](#source-s5), [S7](#source-s7), [S8](#source-s8)

## Strengths

Consistent project/release conventions, explicit restart policies and extensible protocols provide application-level integration lessons beyond syntax. [S4](#source-s4), [S6](#source-s6), [S7](#source-s7)

## Tradeoffs

Macros add build-time behavior/context; typespecs do not enforce arbitrary runtime values. Supervision policies encode dependencies through child ordering, and platform packaging is not universal portability. [S2](#source-s2), [S5](#source-s5), [S6](#source-s6), [S7](#source-s7)

## Worked boundary

Changing child order changes rest_for_one's restart set. A release built for a different OS/ABI cannot simply be copied to any target. var! can intentionally bypass macro hygiene. A dynamic(atom() or integer()) call may pass analysis where a static union would warn; changing eager Enum stages to Stream can reorder effects. [S3](#source-s3), [S5](#source-s5), [S6](#source-s6), [S7](#source-s7), [S9](#source-s9) UTF-8 byte count and grapheme count differ; changing call-time defaults to definition-time evaluation changes observable effects. [S13](#source-s13), [S14](#source-s14)

## Alternatives

Compare explicit provider wiring with protocols/macros; structured task scopes with supervised groups; generated source with macro expansion; bounded checked adapters with annotation-only interfaces.

## ANVL implications

B4/B8 inspect dispatch/expansion; B5/B6/B7 keep restart, resource and external-effect contracts separate; B9/B10 test release/migration closure. New set-theoretic ideas are hypotheses, not an approved ANVL type redesign.

## Experiment

Unrun: reordered dependency children, restart storm, lost commit acknowledgement and macro variable collision. Literal restart/resource/provider histories and independent schema fixtures must reject hidden behavior changes before repair or deployment-cost scoring.

## AI native considerations

Hypothesis: consistent tooling and exact expanded forms reduce guessing. Test version-bound docs and dependency/authority graphs; retain human review of metaprogramming and no model-granted authority. [S5](#source-s5), [S7](#source-s7), [S10](#source-s10)

## Open questions

v1.20 infers types for all constructs, but typed structs and set-theoretic function signatures remain future milestones, so ANVL comparisons must not assume declared Elixir types. [S3](#source-s3), [S16](#source-s16), [S17](#source-s17) Exact current compiler inference limits and prior GenServer/OTP timeout disagreement need a pinned replay. Hex source/key configuration and BEAM TLS are documented; registry integrity does not prove package behavior safe.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Modules group public/private functions; expression-based arithmetic and guarded clauses form the ordinary core. | [S13](#source-s13), [S14](#source-s14) |
| [F02](../features/f02.md) | partial | Functional traversal and stream enumeration provide repetition; early termination depends on the chosen enumerable operation. | [S9](#source-s9) |
| [F03](../features/f03.md) | partial | Tuples/maps and pattern-selected function clauses represent structured cases; runtime clause mismatch raises failure, not static exhaustiveness. | [S2](#source-s2), [S14](#source-s14) |
| [F04](../features/f04.md) | partial | BEAM lists, tuples and maps provide persistent structural data; lazy stream pipelines are separate from storage. | [S2](#source-s2), [S9](#source-s9), [S13](#source-s13) |
| [F05](../features/f05.md) | partial | Strings are UTF-8 binaries; byte_size counts bytes while String.length counts graphemes. | [S13](#source-s13) |
| [F06](../features/f06.md) | partial | Integer division uses div/rem; slash returns a float, with 64-bit floating precision and distinct strict numeric equality. | [S13](#source-s13) |
| [F07](../features/f07.md) | language | Callable values power stream transformations and spawned computations; callback execution policy belongs to the consuming API. | [S9](#source-s9), [S15](#source-s15) |
| [F08](../features/f08.md) | library | Stream composes lazy enumerables; Enum consumes eagerly. Equivalent final collections can have different effect order and intermediate allocation. | [S9](#source-s9) |
| [F09](../features/f09.md) | partial | Functions support default arguments evaluated at the call needing them; multi-clause defaults require a separate head. | [S14](#source-s14) |
| [F10](../features/f10.md) | partial | Modules hide private functions and group public behavior; process ownership can encapsulate evolving state. | [S14](#source-s14), [S15](#source-s15) |
| [F11](../features/f11.md) | partial | Module functions and protocol operations offer discoverable APIs without class-bound properties. | [S14](#source-s14), [S4](#source-s4) |
| [F12](../features/f12.md) | partial | Protocols define operations with implementations selected for data types; typespecs document/check callable expectations. | [S4](#source-s4), [S2](#source-s2) |
| [F13](../features/f13.md) | language | Protocol dispatch selects an implementation by data type; it is distinct from remote process messaging. | [S4](#source-s4), [S15](#source-s15) |
| [F14](../features/f14.md) | partial | Protocol-based extension is an alternative to class inheritance, not identical semantics. | [S4](#source-s4) |
| [F15](../features/f15.md) | tooling | Parameterized typespecs describe reusable type relationships; compiler/checker coverage differs from dynamic execution. | [S2](#source-s2), [S3](#source-s3) |
| [F16](../features/f16.md) | partial | Since v1.20 every program is gradually type checked by inference: set-theoretic unions/intersections refine clauses and dynamic() ranges permit calls valid for only a subset; inference is best-effort and user-written signatures are not yet available. | [S3](#source-s3), [S17](#source-s17) |
| [F17](../features/f17.md) | partial | The developing set-theoretic system computes type intersections/unions; this does not establish associated/GADT-style dependent guarantees. | [S3](#source-s3) |
| [F18](../features/f18.md) | language | Modules/private definitions and compiler-managed organization. | [S1](#source-s1), [S5](#source-s5) |
| [F19](../features/f19.md) | partial | Inherited immutable-term runtime; not static borrow/lifetime checking. | [S8](#source-s8) |
| [F20](../features/f20.md) | partial | Stream.resource lazily acquires and calls after_fun at enumeration success/failure; this is a library lifetime protocol, not general ownership. | [S9](#source-s9) |
| [F21](../features/f21.md) | language | BEAM memory management inherited, not a new Elixir qualification. | [S8](#source-s8) |
| [F22](../features/f22.md) | partial | NIF dependencies possible in releases; native ABI safety is separate. | [S7](#source-s7) |
| [F23](../features/f23.md) | partial | Failure/result types and process restart paths; application error semantics require explicit contracts. | [S2](#source-s2), [S6](#source-s6) |
| [F24](../features/f24.md) | partial | Guards/type analysis and BEAM isolation constrain code; distributed authentication/encryption require explicit TLS setup, not automatic capability security. | [S3](#source-s3), [S12](#source-s12) |
| [F25](../features/f25.md) | partial | Spawned processes are concurrent and independently scheduled; task lifetime/cancellation requires additional API policy. | [S15](#source-s15) |
| [F26](../features/f26.md) | language | Nonblocking send and selective receive use isolated process mailboxes; links deliberately propagate failures. | [S15](#source-s15) |
| [F27](../features/f27.md) | library | Supervision strategies and release mechanisms; external durability remains application responsibility. | [S6](#source-s6), [S7](#source-s7) |
| [F28](../features/f28.md) | language | Quoted AST macros expand at compile time with contextual hygiene and explicit var! escape. | [S5](#source-s5) |
| [F29](../features/f29.md) | partial | Quoted forms and macro metadata expose program structure; this is not unrestricted reflection across runtime targets. | [S5](#source-s5) |
| [F30](../features/f30.md) | partial | BEAM/system and library dependencies supply services; release closure must enumerate them. | [S7](#source-s7) |
| [F31](../features/f31.md) | tooling | Mix/Hex solve version constraints and freeze mix.lock; repository selection and registry verification keys are separate provenance configuration. | [S10](#source-s10), [S11](#source-s11) |
| [F32](../features/f32.md) | tooling | Mix builds/releases and IEx diagnostics/inspection; resolver/security details not fully audited. | [S1](#source-s1), [S7](#source-s7) |
| [F33](../features/f33.md) | partial | Self-contained release still needs matching target/ABI and system libraries. | [S7](#source-s7) |
| [F34](../features/f34.md) | partial | Interactive tooling and documented contracts may assist agents; no independent safe-repair result. | [S1](#source-s1), [S2](#source-s2) |

## Source S1

[Introduction](https://elixir.hexdocs.pm/introduction.html)

Inspected: IEx, compiler/scripts and module/data learning surface.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[Typespecs](https://elixir.hexdocs.pm/typespecs.html)

Inspected: Documentation/Dialyzer contracts and distinction from emerging set-theoretic types.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Gradual types](https://elixir.hexdocs.pm/gradual-set-theoretic-types.html)

Inspected: Type-system design, dynamic compatibility and set operations.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Protocols](https://elixir.hexdocs.pm/protocols.html)

Inspected: Type-directed extensible dispatch and implementation conventions.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Macros](https://elixir.hexdocs.pm/macros.html)

Inspected: Quote/expansion, hygiene and explicit hygiene escape.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[Supervisor](https://elixir.hexdocs.pm/Supervisor.html)

Inspected: Child ordering, restart/shutdown policy and strategies.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[Mix release](https://mix.hexdocs.pm/Mix.Tasks.Release.html)

Inspected: Release assembly, runtime closure, target triples and system dependencies.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S8

[BEAM GC](https://www.erlang.org/doc/apps/erts/garbagecollection.html)

Inspected: Inherited runtime memory architecture, not an independent Elixir collector.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S9

[Streams](https://elixir.hexdocs.pm/Stream.html)

Inspected: Lazy composition versus eager Enum, observable evaluation order and resource start/next/after callbacks.

Limits: Selected documentary review, no runtime execution.

## Source S10

[Hex and Mix dependencies](https://hex.pm/docs/usage)

Inspected: Version constraints, lock/get/update, repository choices and resolution conflict scope.

Limits: Selected documentary review, no runtime execution.

## Source S11

[Hex repositories](https://hex.hexdocs.pm/Mix.Tasks.Hex.Repo.html)

Inspected: Repository selection, transitive default source and registry key fingerprint configuration.

Limits: Selected documentary review, no runtime execution.

## Source S12

[BEAM TLS distribution](https://www.erlang.org/doc/apps/ssl/ssl_distribution.html)

Inspected: Inherited transport default, explicit TLS/certificate setup and application bootstrap closure.

Limits: Selected documentary review, no runtime execution.

## Source S13

[Basic data representations](https://elixir.hexdocs.pm/basic-types.html)

Inspected: Numeric division and 64-bit float, UTF-8 binaries versus grapheme length, strict versus coercing numeric equality.

Limits: Selected documentary review, no runtime execution.

## Source S14

[Modules and call contracts](https://elixir.hexdocs.pm/modules-and-functions.html)

Inspected: Public/private functions, clause/guard matching, call-time default evaluation and module alias identity.

Limits: Selected documentary review, no runtime execution.

## Source S15

[Process messaging and links](https://elixir.hexdocs.pm/processes.html)

Inspected: Spawn, nonblocking send, selective receive/timeouts and explicit failure links; illustrative scale claims not independently measured.

Limits: Selected documentary review, no runtime execution.

## Source S16

[Elixir v1.20 changelog](https://github.com/elixir-lang/elixir/blob/v1.20/CHANGELOG.md)

Inspected: v1.20.0 (2026-06-03) to v1.20.4 (2026-08-28) headings and 1.20.0 type-system enhancements.

Limits: Changelog text; no compiler execution in this pass.

## Source S17

[Elixir v1.20.0 release announcement](https://elixir-lang.org/blog/2026/06/03/elixir-v1-20-0-released/)

Inspected: Gradual type checking of every program by inference; roadmap to typed structs and signatures.

Limits: Release announcement; performance claims not measured.
