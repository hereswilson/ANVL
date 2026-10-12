# Erlang research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/erlang.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: OTP 29.1.1 / erts 17.1 / stdlib 8.1 primary docs (29.1.1 is the latest release on erlang.org/downloads, 2026-10-12); historical actor findings dated 2026-09-29 retained. Native records explicitly experimental in OTP 29. 2026-10-12 check: versions confirmed, F03 note extended, no support changes.

[Source record](../records/erlang.json)

## Design

Erlang centers immutable terms, isolated process state and explicit messages to make independent failures manageable. OTP turns restart/escalation policy into reusable library behavior rather than magic recovery. [S1](#source-s1), [S2](#source-s2), [S3](#source-s3)

## Implementation

BEAM collection is process-oriented and trades scanning/copying memory for throughput. Module loading admits current/old versions simultaneously; NIFs deliberately escape VM safety. No runtime was run in this pass. [S4](#source-s4), [S5](#source-s5), [S6](#source-s6)

## Strengths

Explicit fault containment, supervision strategies, inspectable message histories and live code replacement provide rich service-operation lessons. [S2](#source-s2), [S3](#source-s3), [S4](#source-s4)

## Tradeoffs

Copy/retention and mailbox pressure require measurement; message arrival, handling, cancellation and durable commit are different events. Native calls weaken isolation. [S2](#source-s2), [S5](#source-s5), [S6](#source-s6)

## Worked boundary

A distribution link failure can lose a signal while the remote process remains alive. Loading a third code version can terminate processes still executing old code. A crashing NIF can crash the entire VM. Rebar3's example test-only dependency is outside rebar.lock, so a default-profile lock is insufficient evidence of a frozen test environment. [S2](#source-s2), [S4](#source-s4), [S6](#source-s6), [S10](#source-s10)

## Alternatives

Compare sequential owner, structured tasks and supervised process owners; use immutable shared snapshots for in-process reads rather than assuming all actors always win.

## ANVL implications

B5/B6/B7 retain accepted/committed/replied distinctions and native authority boundaries; B9 tests code/state migration; B10 measures runtime closure. Reuse HC-SELF-STABILIZATION without claiming supervision proves convergence.

## Experiment

Unrun: lost acknowledgement after committed effect, stale reply, partition/live peer and upgrade with an old-generation worker. Independent operation/event ledger must reject duplicate effects, stale authority and illegal generation overlap before latency/retention comparisons.

## AI native considerations

Hypothesis: explicit histories and restart graphs make agent diagnosis auditable. Automatically restarting arbitrary corrupted state is not permitted; model narratives must agree with durable evidence. [S2](#source-s2), [S3](#source-s3), [S4](#source-s4)

## Open questions

OTP 29 native records and modern nominal types need exact compiler qualification before adoption. Default transport, TLS boot closure and test-profile lock exceptions are now documented; timeout/restart/FFI behavior remains an unrun validation target.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Single-assignment terms and function clauses support expression-based computation with pattern/guard selection. | [S1](#source-s1), [S9](#source-s9) |
| [F02](../features/f02.md) | language | Tail recursion and receive-driven loops replace conventional imperative repetition; comprehensions cover collection traversal. | [S7](#source-s7), [S9](#source-s9) |
| [F03](../features/f03.md) | partial | Tuples/tagged terms and traditional (tuple-based) records; OTP 29 native records are a distinct experimental type with module-private fields unless exported. | [S1](#source-s1), [S12](#source-s12) |
| [F04](../features/f04.md) | language | Lists, maps and tuples provide structural containers; binaries/bitstrings carry separate representation contracts. | [S1](#source-s1) |
| [F05](../features/f05.md) | partial | Character lists and UTF-8 binaries are distinct representations; encoding-specific construction is explicit. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | Integer and floating-point terms have distinct arithmetic behavior; decimal/vector facilities are library-specific. | [S1](#source-s1) |
| [F07](../features/f07.md) | language | Fun values support callable programming. | [S1](#source-s1) |
| [F08](../features/f08.md) | language | Comprehensions construct lists, bitstrings and maps; strict/zip generators are OTP28+ and map comprehensions OTP26+. | [S7](#source-s7) |
| [F09](../features/f09.md) | partial | Functions use name/arity and clause pattern/guard dispatch; explicit alternative arities are not named/default/variadic parameters. | [S9](#source-s9) |
| [F10](../features/f10.md) | partial | Modules/exported functions and privately held process state encapsulate behavior without requiring classes. | [S2](#source-s2), [S9](#source-s9) |
| [F11](../features/f11.md) | partial | Module:function calls and pattern-selected clauses provide APIs rather than class properties/extensions. | [S9](#source-s9) |
| [F12](../features/f12.md) | partial | Exported functions and message conventions define protocols; typespecs assist checking but do not enforce runtime interfaces. | [S8](#source-s8), [S9](#source-s9) |
| [F13](../features/f13.md) | partial | Runtime-selected module functions and process destinations support interchangeable implementations with explicit message contracts. | [S2](#source-s2), [S9](#source-s9) |
| [F14](../features/f14.md) | partial | Modules/process composition supplies reuse, not the class-inheritance/overriding model used by Java. | [S2](#source-s2), [S9](#source-s9) |
| [F15](../features/f15.md) | tooling | Parameterized typespecs express reusable type relationships for tools; dynamically typed execution is not monomorphized checked generic code. | [S8](#source-s8) |
| [F16](../features/f16.md) | tooling | Typespec unions, singleton terms, map fields and parameterized types support analysis; Dialyzer success typing is not runtime boundary validation. | [S8](#source-s8) |
| [F17](../features/f17.md) | partial | Exported opaque and OTP28 nominal types express abstraction identities for type tools; no general dependent/GADT contract is established. | [S8](#source-s8) |
| [F18](../features/f18.md) | language | Modules and exported functions with explicit loading identity. | [S4](#source-s4) |
| [F19](../features/f19.md) | partial | Immutable term/process isolation reduces alias hazards; NIFs cross that boundary. | [S2](#source-s2), [S6](#source-s6) |
| [F20](../features/f20.md) | partial | Process teardown releases stated runtime resources, not arbitrary external effects/native work. | [S2](#source-s2), [S6](#source-s6) |
| [F21](../features/f21.md) | language | Managed per-process heaps with generational copying and shared off-heap cases. | [S5](#source-s5) |
| [F22](../features/f22.md) | partial | NIF native interface is trusted unsafe code, not safe freestanding support. | [S6](#source-s6) |
| [F23](../features/f23.md) | partial | Process exits/errors and monitors support failure handling; recoverable application results need protocols. | [S2](#source-s2) |
| [F24](../features/f24.md) | partial | Pattern/guard/type contracts and configured TLS protect distinct boundaries; node cookies alone are not equivalent to authenticated encrypted transport. | [S8](#source-s8), [S11](#source-s11) |
| [F25](../features/f25.md) | partial | Processes run independently; links/exits/timeouts are not equivalent to lexical structured-task cancellation. | [S2](#source-s2) |
| [F26](../features/f26.md) | language | Asynchronous messages, links, monitors and aliases govern process interaction and failure notification. | [S2](#source-s2) |
| [F27](../features/f27.md) | library | OTP supervision and module upgrades; neither establishes durable exactly-once effects. | [S3](#source-s3), [S4](#source-s4) |
| [F28](../features/f28.md) | partial | Compilation/code-loading facilities exist; a checked hygienic macro/staging contract is not established by these sources. | [S4](#source-s4) |
| [F29](../features/f29.md) | partial | Runtime module loading tracks current and old code versions, making generation-sensitive adaptation explicit. | [S4](#source-s4) |
| [F30](../features/f30.md) | partial | Runtime/OTP host access exists through native/library interfaces; full suite not audited. | [S6](#source-s6) |
| [F31](../features/f31.md) | tooling | Rebar3 handles dependencies/build profiles and release assembly; the documented test-profile-only dependency is not added to rebar.lock. | [S10](#source-s10) |
| [F32](../features/f32.md) | tooling | Rebar3 compile/EUnit/Common Test and compiler/typespec feedback integrate the workflow; test-profile dependency closure needs explicit capture. | [S10](#source-s10), [S8](#source-s8) |
| [F33](../features/f33.md) | partial | BEAM and NIF deployment rely on runtime/platform closure. | [S4](#source-s4), [S6](#source-s6) |
| [F34](../features/f34.md) | partial | Observable process/module boundaries are useful context; safe-edit/productivity evidence remains unmeasured. | [S2](#source-s2), [S4](#source-s4) |

## Source S1

[Data types](https://www.erlang.org/doc/system/data_types.html)

Inspected: Terms, containers, binaries and tuple/native record distinction.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[Processes](https://www.erlang.org/doc/system/ref_man_processes.html)

Inspected: Signal ordering/loss, aliases, exits and directly visible resource lifetime.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Supervisors](https://www.erlang.org/doc/system/sup_princ.html)

Inspected: Restart strategies, escalation and configurable intensity.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Code loading](https://www.erlang.org/doc/system/code_loading.html)

Inspected: Compilation/module loading and current/old code transition.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Garbage collector](https://www.erlang.org/doc/apps/erts/garbagecollection.html)

Inspected: Process heap/copying and generational implementation tradeoffs.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[Native functions](https://www.erlang.org/doc/apps/erts/erl_nif.html)

Inspected: Native interface and whole-VM corruption/crash warning.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[Expressions](https://www.erlang.org/doc/system/expressions.html)

Inspected: List/bitstring/map comprehensions, strict and zip generators and guard/control surface.

Limits: Selected documentary review, no runtime execution.

## Source S8

[Type specifications](https://www.erlang.org/doc/system/typespec.html)

Inspected: Dynamic runtime versus type notation, parameterized/union/opaque/nominal types and Dialyzer interpretation.

Limits: Selected documentary review, no runtime execution.

## Source S9

[Functions](https://www.erlang.org/doc/system/ref_man_functions.html)

Inspected: Clause selection, fixed function arity, pattern/guard dispatch and tail recursion.

Limits: Selected documentary review, no runtime execution.

## Source S10

[Rebar3 workflow](https://www.rebar3.org/docs/basic_usage/)

Inspected: Dependency compile, test profiles, lock exception and relx runtime closure.

Limits: Selected documentary review, no runtime execution.

## Source S11

[Distribution over TLS](https://www.erlang.org/doc/apps/ssl/ssl_distribution.html)

Inspected: Default TCP versus inet_tls, certificate/CA options and bootstrap limitations.

Limits: Selected documentary review, no runtime execution.

## Source S12

[Native records reference](https://www.erlang.org/doc/system/ref_man_native_records.html)

Inspected: OTP 29.1.1 native record declaration, visibility, construction, access, update and matching rules; experimental status.

Limits: Experimental feature documentation; no compiler execution in this pass.
