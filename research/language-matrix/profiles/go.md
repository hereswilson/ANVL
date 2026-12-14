# Go research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/go.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling specification headed go1.27; memory-model heading 2022; GC implementation guide and historical 2014 pipeline article are independently scoped. 2026-10-12 check: spec heading 'Language version go1.27 (May 26, 2026)'; current release go1.27.2 (2026-10-08; go1.27.0 2026-08-19) per release history [S11]; Go 1.27 adds generic methods [S12]; no execution.

[Source record](../records/go.json)

## Design

Compact static core and packages combine with concurrency primitives; explicit lifecycle rules remain necessary [S1](#source-s1), [S4](#source-s4).

## Implementation

The GC trades CPU for memory, and its limit does not cover every process allocation. cgo enforces a separate pointer-retention contract [S3](#source-s3), [S6](#source-s6).

## Strengths

Interfaces, range and channels support small reusable APIs, while module tools track dependency identities [S1](#source-s1), [S5](#source-s5).

## Tradeoffs

GC reduces manual reclamation but cannot release blocked work automatically. Race-free memory behavior does not prove application histories correct [S2](#source-s2), [S4](#source-s4).

## Worked boundary

Worked case: a consumer reads one pipeline item then returns. An upstream unbuffered send can block forever, retaining a goroutine and its data; adding a guessed buffer only moves the failure threshold [S4](#source-s4).

## Alternatives

B5 compares sequential ownership, explicit cancellation channels and a scope-bound API against identical accepted-work histories [S7](#source-s7).

## ANVL implications

F07/F12/F20/F25/F26/F31 route to B3/B4/B5/B9. Prefer lifecycle conventions and library-first comparisons over adopting a scheduler or collector immediately [S7](#source-s7).

## Experiment

Before shared-runtime decisions inject full queues, early exit and cancellation, then measure retained tasks/bytes and throughput only after matching delivery semantics. Unrun Go comparison [S7](#source-s7).

## AI native considerations

Simple source and integrated tools are hypotheses for review/repair efficiency, not a demonstrated ANVL or Go productivity result. B8 should measure whole verified-task cost, including cancellation repairs [S7](#source-s7).

## Open questions

Scoped language, GC, memory, foreign and tooling mechanisms are documented. Individual driver correctness, production recovery, debugger integration and model productivity still require consumer evidence; no Go execution occurred [S6,S8-S10].

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings/operators/branches/functions. | [S1](#source-s1) |
| [F02](../features/f02.md) | language | for/range, break/continue. | [S1](#source-s1) |
| [F03](../features/f03.md) | partial | Structs/multiple returns; checked variants unestablished. | [S1](#source-s1) |
| [F04](../features/f04.md) | partial | Arrays/slices/maps; set API separate. | [S1](#source-s1) |
| [F05](../features/f05.md) | partial | Strings/bytes/runes; complete text library unreviewed. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | Fixed numeric types/complex; big/decimal external to syntax. | [S1](#source-s1) |
| [F07](../features/f07.md) | language | Functions and capturing literals. | [S1](#source-s1) |
| [F08](../features/f08.md) | partial | Range-over-function; broader lazy API library-based. | [S1](#source-s1), [S7](#source-s7) |
| [F09](../features/f09.md) | partial | Variadic calls; no named/default arguments established. | [S1](#source-s1) |
| [F10](../features/f10.md) | partial | Composition/export rules; constructors conventional. | [S1](#source-s1) |
| [F11](../features/f11.md) | partial | Methods/embedding; property syntax unestablished. | [S1](#source-s1) |
| [F12](../features/f12.md) | language | Structural interfaces/type-set constraints. | [S1](#source-s1) |
| [F13](../features/f13.md) | partial | Interface dispatch; plugin lifecycle unreviewed. | [S1](#source-s1) |
| [F14](../features/f14.md) | partial | Embedding/delegation, not class inheritance. | [S1](#source-s1) |
| [F15](../features/f15.md) | language | Generic types/functions, generic methods since Go 1.27 (not on interfaces) and inference [S12]. | [S1](#source-s1), [S12](#source-s12) |
| [F16](../features/f16.md) | partial | Interfaces/type switches/nil; typed-nil caveats remain. | [S1](#source-s1) |
| [F17](../features/f17.md) | partial | Type sets; GADTs/dependent types unestablished. | [S1](#source-s1) |
| [F18](../features/f18.md) | language | Packages/imports/export rules. | [S1](#source-s1) |
| [F19](../features/f19.md) | partial | Pointers with cgo restrictions; no general borrow checker. | [S6](#source-s6) |
| [F20](../features/f20.md) | language | Function-scoped defer; not arbitrary process-exit guarantee. | [S1](#source-s1) |
| [F21](../features/f21.md) | language | Tracing garbage collection; policy implementation-specific; Green Tea collector default since Go 1.26 [S13]. | [S3](#source-s3), [S13](#source-s13) |
| [F22](../features/f22.md) | partial | cgo and atomics; pointer/target restrictions remain. | [S2](#source-s2), [S6](#source-s6) |
| [F23](../features/f23.md) | partial | Error values/panic/recover; typed result variants unestablished. | [S1](#source-s1) |
| [F24](../features/f24.md) | partial | Synchronization obligations; static effects/authority unestablished. | [S2](#source-s2) |
| [F25](../features/f25.md) | partial | Goroutines; structured cancellation is API discipline. | [S4](#source-s4) |
| [F26](../features/f26.md) | language | Channels/select and explicit synchronization. | [S1](#source-s1), [S2](#source-s2) |
| [F27](../features/f27.md) | partial | Suture v4 supplies nested supervisors and restart policies for Go services. Stopping remains cooperative. Neither the language nor this mechanism promises durable delivery. | [S14](#source-s14) |
| [F28](../features/f28.md) | partial | Constant expressions; general staged metaprogramming unestablished. | [S1](#source-s1) |
| [F29](../features/f29.md) | library | Type/Value reflection with runtime validity checks. | [S9](#source-s9) |
| [F30](../features/f30.md) | library | Standard file/process/network/time/crypto and database interfaces. | [S8](#source-s8) |
| [F31](../features/f31.md) | tooling | Modules, dependency versions/checksums and update workflow. | [S5](#source-s5) |
| [F32](../features/f32.md) | tooling | Go toolchain plus gopls diagnostics/navigation. | [S5](#source-s5), [S10](#source-s10) |
| [F33](../features/f33.md) | partial | Native integration with cgo target constraints. | [S6](#source-s6) |
| [F34](../features/f34.md) | partial | Language-server structure available; safe agent repair unproved. | [S10](#source-s10) |

## Source S1

[Go specification](https://go.dev/ref/spec)

Inspected: Types, packages, calls, generic constraints, range, goroutines, channels and defer.

Limits: Selected specification sections; standard-library completeness separate.

## Source S2

[Go memory model](https://go.dev/ref/mem)

Inspected: Race-free execution and synchronization; incorrect synchronization.

Limits: Not static race prevention.

## Source S3

[GC guide](https://go.dev/doc/gc-guide)

Inspected: Collector cost model, memory limit and non-runtime memory.

Limits: Implementation/version-scoped; not hard total memory cap.

## Source S4

[Pipelines and cancellation](https://go.dev/blog/pipelines)

Inspected: Early exit, blocked senders and explicit cancellation.

Limits: Historical worked design, not current benchmark.

## Source S5

[Managing dependencies](https://go.dev/doc/modules/managing-dependencies)

Inspected: Module versions, checksums, updates and graph workflows.

Limits: Not supply-chain correctness proof.

## Source S6

[cgo documentation](https://pkg.go.dev/cmd/cgo)

Inspected: Pointer pinning/retention and host interface.

Limits: Tool/runtime restrictions; not safe arbitrary C.

## Source S7

[Inherited Go dossier](../../languages/go.md)

Inspected: Prior iter and concurrency comparison routes.

Limits: No Go execution; Rust host comparisons inherited.

## Source S8

[Standard library index](https://pkg.go.dev/std)

Inspected: Package families for text, collections, math, files, network, crypto and database interfaces.

Limits: Availability inventory, not every package implementation.

## Source S9

[Reflection](https://pkg.go.dev/reflect)

Inspected: Type/Value inspection, construction and runtime validity constraints.

Limits: Reflection operations can panic on invalid kinds; not dynamic source eval.

## Source S10

[Gopls](https://go.dev/gopls/)

Inspected: Language-server analysis/navigation/diagnostics and editor integration.

Limits: Tool availability not agent correctness.

## Source S11

[Go release history](https://go.dev/doc/devel/release)

Inspected: 2026-10-12: go1.27.0 2026-08-19, go1.27.1 2026-09-01, go1.27.2 2026-10-08; go1.26.0 2026-02-10 through go1.26.9 2026-10-08.

Limits: Release identity and fix summaries only.

## Source S12

[Go 1.27 release notes](https://go.dev/doc/go1.27)

Inspected: 2026-10-12: generic methods (interface methods may not declare type parameters nor be implemented by generic methods), field-selector struct literal keys, generalized function type inference, GOEXPERIMENT=simd, encoding/json/v2.

Limits: Release summary; the specification remains the normative text.

## Source S13

[Go 1.26 release notes](https://go.dev/doc/go1.26)

Inspected: 2026-10-12: new(expr), self-referential generic type constraints, errors.AsType, reflect iterators, Green Tea collector enabled by default (GOEXPERIMENT=nogreenteagc opt-out).

Limits: Release summary; no execution or benchmark.

## Source S14

[Suture failure supervision](https://pkg.go.dev/github.com/thejerf/suture/v4)

Inspected: Reused D80 from the detailed review; not a new release check. Suture v4.0.6: Service.Serve, child supervisors, error/panic restart, Spec decay/threshold/backoff/timeout, termination propagation and stop reports.

Limits: Context cancellation is cooperative; timeout can leave an uncooperative service running, not forcibly killed.
