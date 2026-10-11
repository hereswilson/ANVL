# Zig research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/zig.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-03 UTC. Scope: Pinned language reference 0.15.2; rolling overview/build documentation used only for design. Not a latest-release recommendation.

[Source record](../records/zig.json)

## Design

Explicit allocator/error/target decisions and compile-time reuse seek inspectable costs [S2](#source-s2). They do not mean every lifetime is checked.

## Implementation

The build program is distinct from comptime evaluation. Branch quota is not a complete build-memory or authority budget [S1](#source-s1), [S3](#source-s3); upstream regression is report evidence only [S4](#source-s4).

## Strengths

defer/errdefer and error unions clarify acquisition paths; target-aware C translation makes integration assumptions visible [S1](#source-s1).

## Tradeoffs

Programmer-maintained pointer lifetimes, mode-dependent checks and evolving build APIs impose obligations. Native speed measured with safety disabled is not equal-contract evidence [S1](#source-s1), [S3](#source-s3).

## Worked boundary

Worked case: returning a slice into a function-local array leaves a dangling view; a slice's bounds do not extend storage lifetime. errdefer on a partially acquired resource does not undo an already committed external write [S1](#source-s1).

## Alternatives

Compare an owned-value library baseline, allocator-aware scoped API and checked generated adapter. Use a normal library before new ANVL compile-time machinery [S5](#source-s5).

## ANVL implications

B5/B6 own F19/F20/F23; B7 owns F22; B9 owns build authority/upgrade; B10 owns specialization cost. Preserve accepted checked semantics [S5](#source-s5).

## Experiment

Fail each allocation, retain an invalid view, vary C target flags and deny build access; require identical behavior across optimization modes before runtime/memory comparison. Unrun [S5](#source-s5).

## AI native considerations

Explicit errors and layouts aid precise questions, but agents still need versioned APIs, host permission checks and independent lifetime validation [S1](#source-s1), [S3](#source-s3). F34 advantage unmeasured.

## Open questions

0.15 async ambiguity is resolved by release notes: keywords removed, replacement interface is a roadmap in this scope. Standard-library source resolves JS-rendering gap. Exact upstream regression resolution and workload performance remain unverified, not documentary blockers [S4](#source-s4), [S6](#source-s6), [S7](#source-s7).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings/operators/branches/functions. | [S1](#source-s1) |
| [F02](../features/f02.md) | language | while/for and labeled exits. | [S1](#source-s1) |
| [F03](../features/f03.md) | language | Struct/tuple/tagged-union/switch mechanisms. | [S1](#source-s1) |
| [F04](../features/f04.md) | partial | Arrays/slices plus ArrayList/maps/sets; explicit allocator lifecycle. | [S1](#source-s1), [S7](#source-s7) |
| [F05](../features/f05.md) | partial | Bytes, Unicode and format modules; API details version-sensitive. | [S6](#source-s6), [S7](#source-s7) |
| [F06](../features/f06.md) | partial | Integer widths/floats/vectors; runtime big/decimal unreviewed. | [S1](#source-s1) |
| [F07](../features/f07.md) | partial | Function pointers; capturing closure solution unestablished. | [S1](#source-s1) |
| [F08](../features/f08.md) | unknown | Not established in this source review; see open_questions before using this capability. | unverified |
| [F09](../features/f09.md) | partial | C variadics/comptime calls; named/default bundle unestablished. | [S1](#source-s1) |
| [F10](../features/f10.md) | partial | Struct composition/public declarations; invariants explicit. | [S1](#source-s1) |
| [F11](../features/f11.md) | partial | Struct namespace call conventions; properties/extensions unestablished. | [S1](#source-s1) |
| [F12](../features/f12.md) | partial | Compile-time structural checks, not declared trait contracts. | [S1](#source-s1) |
| [F13](../features/f13.md) | partial | Function pointers/DynLib; no universal interface dispatch policy. | [S1](#source-s1), [S7](#source-s7) |
| [F14](../features/f14.md) | partial | Composition/mixin patterns; no language class hierarchy. | [S6](#source-s6) |
| [F15](../features/f15.md) | language | Comptime types/parameters and inferred arguments. | [S1](#source-s1) |
| [F16](../features/f16.md) | partial | Optionals/tagged unions; general structural subtyping unestablished. | [S1](#source-s1) |
| [F17](../features/f17.md) | partial | Type computation/reflection; GADT proof mechanisms unestablished. | [S1](#source-s1) |
| [F18](../features/f18.md) | language | Imports/container namespaces/public visibility. | [S1](#source-s1) |
| [F19](../features/f19.md) | partial | Explicit lifetime responsibility, no automatic alias proof. | [S1](#source-s1) |
| [F20](../features/f20.md) | language | defer and errdefer distinguish normal/error exits. | [S1](#source-s1) |
| [F21](../features/f21.md) | partial | Explicit allocators; general cycle collector not established. | [S2](#source-s2) |
| [F22](../features/f22.md) | partial | Layout/pointers/atomics/C translation; target obligations persist. | [S1](#source-s1), [S2](#source-s2) |
| [F23](../features/f23.md) | language | Error sets/unions, catch/try and optionals. | [S1](#source-s1) |
| [F24](../features/f24.md) | partial | Safety checks depend on modes; general effects unestablished. | [S1](#source-s1) |
| [F25](../features/f25.md) | partial | Language async/await removed; std.Io direction is future for this scope. | [S6](#source-s6) |
| [F26](../features/f26.md) | partial | Atomic primitives; actor/channel lifecycle unreviewed. | [S1](#source-s1) |
| [F27](../features/f27.md) | unknown | Not established in this source review; see open_questions before using this capability. | unverified |
| [F28](../features/f28.md) | language | Comptime type/value evaluation with branch quota. | [S1](#source-s1) |
| [F29](../features/f29.md) | partial | Compile-time type inspection, not unrestricted runtime reflection. | [S1](#source-s1) |
| [F30](../features/f30.md) | partial | Filesystem/process/network/crypto/time modules; no builtin DB established. | [S7](#source-s7) |
| [F31](../features/f31.md) | tooling | Build/dependency graph tooling; registry scope unreviewed. | [S3](#source-s3) |
| [F32](../features/f32.md) | partial | Tests/error traces/build graph; full debugger/REPL unreviewed. | [S1](#source-s1), [S3](#source-s3) |
| [F33](../features/f33.md) | partial | Native/cross/C integration; individual target qualification required. | [S2](#source-s2), [S3](#source-s3) |
| [F34](../features/f34.md) | unknown | Not established in this source review; see open_questions before using this capability. | unverified |

## Source S1

[Zig 0.15.2 reference](https://ziglang.org/documentation/0.15.2/)

Inspected: Types, control, errors, comptime, defer, lifetime/ownership, safety modes and C translation.

Limits: Selected sections; async remnants do not establish delivered support.

## Source S2

[Zig overview](https://ziglang.org/learn/overview/)

Inspected: Explicit allocation, no hidden control flow, comptime/C interop design.

Limits: Design positioning, not independent speed/safety proof.

## Source S3

[Build system](https://ziglang.org/learn/build-system/)

Inspected: Build graph, dependencies and native integration.

Limits: Rolling API; build code has host authority.

## Source S4

[Upstream issue 25553](https://github.com/ziglang/zig/issues/25553)

Inspected: 0.15.2 build-script hang/memory-growth report.

Limits: Upstream report, not reproduced; resolution details incomplete.

## Source S5

[Inherited Zig record](../../languages/zig.md)

Inspected: Versioned allocator, compile budget and native-boundary routes.

Limits: No compiler execution; standard-library JS page did not expose API detail.

## Source S6

[0.15.1 release notes](https://ziglang.org/download/0.15.1/release-notes.html)

Inspected: Removed async/await keywords, I/O transition, allocator-explicit collections and target tiers.

Limits: Applies to 0.15 line; future std.Io scheduling is not delivered evidence here.

## Source S7

[0.15.2 standard-library entry source](https://raw.githubusercontent.com/ziglang/zig/0.15.2/lib/std/std.zig)

Inspected: ArrayList allocator lifecycle and exported collections/host/text/crypto families.

Limits: API surface/source declarations, not all implementations audited.
