# Scheme research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/scheme.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-03 UTC. Scope: R7RS-small report (2021 edition) with Chez Scheme 10.0 implementation extensions; not all dialects.

[Source record](../records/scheme.json)

## Design

A small lexical core combines proper tail recursion with first-class control and hygienic syntax [S1](#source-s1). Dialect and implementation extensions must remain explicit.

## Implementation

Chez supplies GC inspection, native foreign entry points and threaded synchronization beyond the small language [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S5](#source-s5).

## Strengths

Small compositional primitives and explicit library boundaries support reusable abstractions [S1](#source-s1). Debugger inspection connects failures to runtime state [S5](#source-s5).

## Tradeoffs

Operand evaluation order is not ANVL's fixed order; continuation re-entry can repeat resource transitions [S1](#source-s1). Foreign object pointers need lifetime locking [S3](#source-s3).

## Worked boundary

Worked case: with-mutex releases on non-local exit and reacquires on continuation re-entry. External work already committed inside the first entry is not undone by reacquiring the lock [S4](#source-s4).

## Alternatives

Compare explicit loop/state-machine control, one-shot callbacks and full continuations. Source generation is the baseline for macros; snapshot-bound source tools are the baseline for live inspection.

## ANVL implications

B3/B5/B6 own resumption and cleanup; B9 owns expansion inputs/authority; B10 owns observable tail-space contracts. Preserve accepted source order.

## Experiment

Freeze a tail-recursive scan and re-entered resource scope with literal acquire/write/release events. Compare stack/heap retention, duplicate effects and debugging visibility. Stop on invalid foreign handles before performance comparison.

## AI native considerations

Hygiene prevents name capture, not malicious build activity. Rich inspection does not grant agents permission to mutate live state; B8 must measure safe repair outcomes.

## Open questions

R7RS-small is not R6RS, Racket or every Scheme. Package compatibility, broader OOP/type libraries, target-specific foreign cleanup and resource limits remain open. No Scheme execution.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Lexical bindings, arithmetic and conditionals. | [S1](#source-s1) |
| [F02](../features/f02.md) | language | Recursion, iteration and continuation exits. | [S1](#source-s1) |
| [F03](../features/f03.md) | partial | Records/lists; no universal exhaustive-ADT guarantee. | [S1](#source-s1) |
| [F04](../features/f04.md) | partial | Lists/vectors/bytevectors; maps/sets are extensions. | [S1](#source-s1) |
| [F05](../features/f05.md) | partial | Strings/ports; regex and Unicode breadth unreviewed. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | Numeric tower; exact support varies. | [S1](#source-s1) |
| [F07](../features/f07.md) | language | Lexically scoped first-class procedures. | [S1](#source-s1) |
| [F08](../features/f08.md) | partial | Promises/lazy libraries; generators vary. | [S1](#source-s1) |
| [F09](../features/f09.md) | partial | Rest parameters; broad named/default calls unreviewed. | [S1](#source-s1) |
| [F10](../features/f10.md) | partial | Lexical closures and library exports. | [S1](#source-s1) |
| [F11](../features/f11.md) | unknown | No sufficient fresh evidence for the complete methods/extensions family in the inspected scope. | unverified |
| [F12](../features/f12.md) | unknown | No sufficient fresh evidence for the complete constrained polymorphism family in the inspected scope. | unverified |
| [F13](../features/f13.md) | unknown | No sufficient fresh evidence for the complete runtime polymorphism family in the inspected scope. | unverified |
| [F14](../features/f14.md) | unknown | No sufficient fresh evidence for the complete inheritance/delegation family in the inspected scope. | unverified |
| [F15](../features/f15.md) | partial | Dynamic reuse; no static inference claim. | [S1](#source-s1) |
| [F16](../features/f16.md) | unknown | No sufficient fresh evidence for the complete structural/nullable typing family in the inspected scope. | unverified |
| [F17](../features/f17.md) | unknown | No sufficient fresh evidence for the complete advanced type relations family in the inspected scope. | unverified |
| [F18](../features/f18.md) | language | Libraries and import/export declarations. | [S1](#source-s1) |
| [F19](../features/f19.md) | unknown | No sufficient fresh evidence for the complete ownership/alias control family in the inspected scope. | unverified |
| [F20](../features/f20.md) | partial | dynamic-wind; re-entry repeats transitions. | [S1](#source-s1) |
| [F21](../features/f21.md) | partial | Chez generational collection and backreferences. | [S2](#source-s2) |
| [F22](../features/f22.md) | partial | Chez FFI requires pinned/locked foreign references. | [S3](#source-s3) |
| [F23](../features/f23.md) | language | Exceptions and continuation-based control. | [S1](#source-s1) |
| [F24](../features/f24.md) | unknown | No sufficient fresh evidence for the complete contracts/effects/authority family in the inspected scope. | unverified |
| [F25](../features/f25.md) | partial | Chez threads; structured cancellation unreviewed. | [S4](#source-s4) |
| [F26](../features/f26.md) | library | Chez mutexes and condition variables. | [S4](#source-s4) |
| [F27](../features/f27.md) | unknown | No sufficient fresh evidence for the complete distributed recovery family in the inspected scope. | unverified |
| [F28](../features/f28.md) | language | Hygienic pattern macro expansion. | [S1](#source-s1) |
| [F29](../features/f29.md) | partial | Chez object/continuation introspection. | [S5](#source-s5) |
| [F30](../features/f30.md) | partial | Ports/system operations; full ecosystem unreviewed. | [S1](#source-s1), [S2](#source-s2) |
| [F31](../features/f31.md) | unknown | No sufficient fresh evidence for the complete packages family in the inspected scope. | unverified |
| [F32](../features/f32.md) | partial | Chez debugger and inspectors. | [S5](#source-s5) |
| [F33](../features/f33.md) | partial | Chez foreign entry/embedding; targets unqualified. | [S3](#source-s3) |
| [F34](../features/f34.md) | partial | Inspectable runtime context; safe AI edits unproven. | [S5](#source-s5) |

## Source S1

[R7RS-small](https://standards.scheme.org/official/r7rs.pdf)

Inspected: Core forms, storage, tail calls, libraries, macros, numeric/data and continuation sections; not all formal derivations.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Chez system operations](https://cisco.github.io/ChezScheme/csug10.0/system.html)

Inspected: Collection requests, generations, object backreferences.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Chez foreign interface](https://cisco.github.io/ChezScheme/csug10.0/foreign.html)

Inspected: Foreign entry points, object locking and thread activation.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Chez threads](https://cisco.github.io/ChezScheme/csug10.0/threads.html)

Inspected: Mutex ownership, with-mutex exits/re-entry and condition waits.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Chez debugging](https://cisco.github.io/ChezScheme/csug10.0/debug.html)

Inspected: Condition, continuation and object inspection.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.
