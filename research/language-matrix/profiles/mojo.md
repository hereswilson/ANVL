# Mojo research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/mojo.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-12-14 UTC. Scope: Mojo 1.1.0 documentation reviewed 2026-10-12, separate from August access-model research. 2026-12-14 targeted 1.2.0 update: pattern matching and immutable string views (S18, S19); also reconciled the for protocol with the rolling manual. No execution or requalification of the other groups.

[Source record](../records/mojo.json)

## Design

Combine familiar high-level syntax with explicit ownership and compile-time specialization; familiarity is not identical Python semantics [S1](#source-s1), [S2](#source-s2), [S5](#source-s5).

## Implementation

Origins tie references to storage validity; automatic destruction occurs after last use, including subexpressions, rather than uniformly at scope exit [S3](#source-s3), [S4](#source-s4).

## Strengths

Access modes and traits communicate optimization-relevant structure, while host bridges reduce migration friction [S2](#source-s2), [S5](#source-s5), [S7](#source-s7).

## Tradeoffs

Lifecycle precision creates surprising resource timing; package/compiler identity and foreign ownership remain integration costs. Compile-time reflection can increase specialization and build complexity [S4](#source-s4), [S8](#source-s8), [S12](#source-s12).

## Worked boundary

Worked case documented by Mojo: a lock guard whose last use precedes protected work may unlock too early. An origin-erased raw pointer can outlive its allocation. An explicit keep-alive use changes lifetime; ordinary compilation need not diagnose these cases [S4](#source-s4).

## Alternatives

Contrast lexical cleanup/context managers, Rust-style RAII and ANVL's accepted cleanup contract. Keep lexical determinism where resource lifetime matters more than earliest release [S4](#source-s4), [S10](#source-s10).

## ANVL implications

F19/F20/F22/F28/F34 route B5/B6/B7/B8/B10. Reuse access-model and staging owners; document the ASAP counterexample without silently altering ANVL cleanup semantics [S3](#source-s3), [S4](#source-s4), [S12](#source-s12).

## Experiment

Proposed B5/B7 resource trace: acquire, yield/call, protected action, failure and release under lexical versus last-use policies. Independently assert event order, then measure peak retention and optimizer freedom [S3](#source-s3), [S4](#source-s4), [S10](#source-s10).

## AI native considerations

Skills and searchable docs are useful context delivery, not checked code generation. The official FAQ admits skill lag and no compiler-release selection; B8/P09 should pin guidance to compiler identity and reject mismatches [S6](#source-s6).

## Open questions

Concurrency/supervision and complete service-library contracts remain unknown here. ABI, deployment and AI success need consumer-specific tests; documented_review covers inspected mechanisms, not every advertised target [S7](#source-s7), [S8](#source-s8).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, arithmetic, control and functions. | [S1](#source-s1), [S9](#source-s9) |
| [F02](../features/f02.md) | language | Loops and early return. | [S1](#source-s1) |
| [F03](../features/f03.md) | language | Structs and tuples; 1.2.0 adds pattern matching, alternatives and guards. An unmatched statement can do nothing. | [S11](#source-s11), [S15](#source-s15), [S18](#source-s18), [S19](#source-s19) |
| [F04](../features/f04.md) | partial | Containers in basics; full collection semantics unreviewed. | [S1](#source-s1) |
| [F05](../features/f05.md) | partial | Strings/bytes; 1.2.0 restricts StringSpan to immutable byte access. Unicode/regex contract unreviewed. | [S1](#source-s1), [S18](#source-s18) |
| [F06](../features/f06.md) | partial | Scalar/SIMD-oriented numerics; decimal/bigints unreviewed. | [S1](#source-s1) |
| [F07](../features/f07.md) | partial | Function values, lambdas and closures with explicit capture lists (imm/mut/var/var^/ref); escaping and storage rules undocumented. | [S9](#source-s9), [S13](#source-s13), [S14](#source-s14) |
| [F08](../features/f08.md) | language | for requests an iterator via __iter__; the returned type provides __next__ and __len__. This does not establish generators or general lazy streams. | [S15](#source-s15), [S19](#source-s19) |
| [F09](../features/f09.md) | language | Keyword/default/variadic calls. | [S9](#source-s9) |
| [F10](../features/f10.md) | language | Value structs and constructors. | [S11](#source-s11) |
| [F11](../features/f11.md) | language | Methods and trait implementations. | [S5](#source-s5), [S11](#source-s11) |
| [F12](../features/f12.md) | language | Traits and constrained generics. | [S5](#source-s5) |
| [F13](../features/f13.md) | unknown | Stable heterogeneous/plugin dispatch contract unreviewed. | unverified |
| [F14](../features/f14.md) | absent | Structs do not use class inheritance. | [S11](#source-s11) |
| [F15](../features/f15.md) | language | Parameterized generic functions/traits. | [S5](#source-s5), [S9](#source-s9) |
| [F16](../features/f16.md) | partial | Reference/origin and container types; structural union breadth unreviewed. | [S3](#source-s3) |
| [F17](../features/f17.md) | partial | Compile-time type queries; GADTs unestablished. | [S12](#source-s12) |
| [F18](../features/f18.md) | language | Modules and package workflow. | [S8](#source-s8) |
| [F19](../features/f19.md) | language | Ownership, transfers and origin checking. | [S2](#source-s2), [S3](#source-s3) |
| [F20](../features/f20.md) | language | ASAP destruction and explicit context managers. | [S4](#source-s4), [S10](#source-s10) |
| [F21](../features/f21.md) | partial | Managed value lifetimes; general cyclic collection unreviewed. | [S4](#source-s4) |
| [F22](../features/f22.md) | partial | Unsafe pointers and Python/C bridges. | [S3](#source-s3), [S7](#source-s7) |
| [F23](../features/f23.md) | language | Errors and structured handlers. | [S10](#source-s10) |
| [F24](../features/f24.md) | partial | Access conventions; authority sandbox not implied. | [S2](#source-s2) |
| [F25](../features/f25.md) | unknown | Structured task/cancellation contract not established. | unverified |
| [F26](../features/f26.md) | unknown | General shared-state/actor contract not established. | unverified |
| [F27](../features/f27.md) | unknown | Durable supervision/upgrade contract not established. | unverified |
| [F28](../features/f28.md) | language | Compile-time reflection/materialization patterns. | [S12](#source-s12) |
| [F29](../features/f29.md) | partial | Compile-time reflection, not general runtime eval. | [S12](#source-s12) |
| [F30](../features/f30.md) | partial | Python ecosystem bridge; native service breadth unreviewed. | [S7](#source-s7) |
| [F31](../features/f31.md) | tooling | Package build/distribution workflow. | [S8](#source-s8) |
| [F32](../features/f32.md) | partial | Compiler and documented tool workflow; IDE breadth unreviewed. | [S1](#source-s1), [S6](#source-s6) |
| [F33](../features/f33.md) | partial | Native heterogeneous targets; deployment/ABI needs pinning. | [S1](#source-s1), [S7](#source-s7) |
| [F34](../features/f34.md) | partial | Skills/docs MCP; release matching currently limited. | [S6](#source-s6) |

## Source S1

[Language basics](https://mojolang.org/docs/manual/basics/)

Inspected: Variables, scalar/container examples, control and compilation overview.

Limits: Not a performance result or Python-compatibility guarantee.

## Source S2

[Ownership](https://mojolang.org/docs/manual/values/ownership/)

Inspected: Read/mutate/transfer conventions and exclusivity.

Limits: Unsafe escapes require separate reasoning.

## Source S3

[Lifetimes and origins](https://mojolang.org/docs/manual/values/lifetimes/)

Inspected: References, origin tracking and lifetime dependence.

Limits: Unsafe origin erasure bypasses protection.

## Source S4

[Automatic destruction](https://mojolang.org/docs/manual/lifecycle/death/)

Inspected: ASAP destruction, lock-guard hazard, raw-pointer hazard and keep-alive use.

Limits: Destruction timing is not lexical RAII.

## Source S5

[Traits](https://mojolang.org/docs/manual/traits/)

Inspected: Requirements, generic constraints and implementation.

Limits: No universal dispatch-cost claim.

## Source S6

[AI skills](https://mojolang.org/docs/tools/skills/)

Inspected: Current-context guidance, docs MCP, admitted update lag and lack of release versioning.

Limits: Vendor productivity/token-efficiency claims unvalidated.

## Source S7

[Python/C interop overview](https://mojolang.org/docs/manual/python/)

Inspected: Host interoperability paths and Python integration.

Limits: Detailed ABI safety not fully surveyed.

## Source S8

[Packaging](https://mojolang.org/docs/tools/packaging/)

Inspected: Building/distributing packages and compiler-version expectations.

Limits: Not a supply-chain security proof.

## Source S9

[Functions](https://mojolang.org/docs/manual/functions/)

Inspected: Function definitions, argument conventions, keywords/defaults/variadics.

Limits: No benchmark of specialization.

## Source S10

[Errors/context managers](https://mojolang.org/docs/manual/errors/)

Inspected: Error propagation, try/except and resource context management.

Limits: External process failure not contained by language exceptions.

## Source S11

[Structs](https://mojolang.org/docs/manual/structs/)

Inspected: Value layouts, methods, constructors and traits.

Limits: Struct design not class inheritance compatibility.

## Source S12

[Reflection](https://mojolang.org/docs/manual/metaprogramming/reflection/)

Inspected: Compile-time structural queries and generated code patterns.

Limits: Compile-time reflection differs from runtime eval.

## Source S13

[Closures](https://mojolang.org/docs/manual/functions/closures/)

Inspected: Read 2026-10-12 (Markdown rendering, manual 1.1.0): explicit capture lists {imm x, mut y, var z, var z^, ref w}; empty list forbids outer references; closure copyable only with {var^} and Copyable captures; callable-bound parameters such as G: def(String) -> None.

Limits: Manual page; does not state whether or how a closure may outlive its defining scope, or how closures are stored/returned. No execution.

## Source S14

[Lambda expressions](https://mojolang.org/docs/manual/functions/lambda/)

Inspected: Read 2026-10-12 (Markdown rendering): single-expression lambda syntax, default imm captures, mut capture, stateless thin lambdas versus closures, runtime arguments accept both, closures not usable as compile-time function-pointer parameters.

Limits: Manual page; escape and storage rules not stated. No execution.

## Source S15

[Control flow](https://mojolang.org/docs/manual/control-flow/)

Inspected: Read 2026-10-12, manual 1.1.0: states Mojo has no equivalent of a Python match or C switch statement; while/for else run on normal completion, not after break/return.

Limits: Manual page; no execution.

## Source S16

[Mojo changelog and open-source announcement](https://mojolang.org/docs/changelog/)

Inspected: Read 2026-10-12: stable releases v1.1.0 (2026-09-17), v1.0.0 (2026-08-11), v1.0.0b2, v1.0.0b1, v0.26.2, v0.26.1; nightly 2026-10-09; open-source banner. Companion Modular post https://modular.com/blog/mojo-open-source (2026-08-18): compiler and tooling source released in github.com/modular/modular under Apache 2.0 with LLVM exceptions, after the earlier standard-library release; 1.0 promised source stability.

Limits: Release index and vendor announcement; build reproducibility of the published compiler source was not checked. No execution.

## Source S17

[Mojo v24.6 release notes](https://mojolang.org/releases/v0.24.6/)

Inspected: Read 2026-10-12: Lifetime and related standard-library types renamed to Origin (AnyLifetime -> Origin); inout and borrowed argument conventions renamed mut and read.

Limits: Historical release note; current spelling of the ownership convention (var) taken from the current Ownership page (S2).

## Source S18

[Mojo 1.2.0, 2026-10-22](https://mojolang.org/releases/v1.2.0/)

Inspected: Added match/case, tuple and struct patterns, list destructuring, if case and while case. StringSpan now permits only immutable byte access.

Limits: Release notes, not execution. Immutable access through the span does not prove absence of other aliases.

## Source S19

[Mojo control flow after 1.2.0](https://mojolang.org/docs/manual/control-flow/#the-match-statement)

Inspected: Rechecked 2026-12-14: first matching case wins, alternatives and guards are supported and no match can mean no block runs. The same control-flow chapter specifies the iterator protocol and ref iteration.

Limits: Rolling manual supersedes the 1.1.0 absence in S15 for this question. Do not assume universal exhaustiveness checks.
