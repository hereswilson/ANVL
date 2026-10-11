# Chapel research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/chapel.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-03 UTC. Scope: Official rolling specification pages label 2.9 or 2.10; not a single pinned compiler.

[Source record](../records/chapel.json)

## Design

Separate data operations, task creation and placement instead of treating a parallel loop as a universal execution contract [S1](#source-s1), [S2](#source-s2).

## Implementation

Distributions map index spaces to locales. Ownership categories organize class lifetime; a borrow checker catches some invalid escapes but is explicitly incomplete [S2](#source-s2), [S4](#source-s4).

## Strengths

Array notation and explicit locality offer a useful abstraction ladder; named arguments, generic procedures and managed classes support larger programs [S1](#source-s1), [S4](#source-s4), [S5](#source-s5).

## Tradeoffs

Communication, distributed-object overhead and runtime placement complicate costs. Aggressive settings remove checks or change numeric behavior; simulated locales cannot validate network scaling [S3](#source-s3).

## Worked boundary

Worked case: two forall iterations that handshake may deadlock if the implementation serializes them; coforall guarantees separate tasks. Capturing a shared mutable outer variable still requires a race-free policy [S1](#source-s1). Parallel errors may aggregate in TaskErrors; cleanup cannot throw, so callback/finalization failure must not be imported as ordinary exception propagation [S8](#source-s8).

## Alternatives

Compare sequential snapshots, owned chunks and Futhark-like pure kernels before adopting a PGAS runtime; each exposes different aliasing and transfer obligations [S7](#source-s7).

## ANVL implications

F04/F08/F19/F25/F26/F33 belong to B2/B3/B5/B7/B10; reuse the shared array comparison. Do not introduce a second parallelism experiment merely for Chapel [S7](#source-s7).

## Experiment

Proposed: overlap, duplicate scatter, skewed chunks and tiny remote operations; require scalar-answer equivalence before measuring transfers, tasks, memory and elapsed time [S7](#source-s7).

## AI native considerations

B8 should expose a checked placement/access summary and explain serial fallback. Source brevity alone cannot show an agent that a capture races or a slice communicates [S1](#source-s1), [S3](#source-s3), [S7](#source-s7).

## Open questions

Bounded language/runtime/library/tooling review includes task errors, cleanup and reflection. Mixed 2.8/2.9/2.10 source labels are explicit; escaping closures, full cancellation, physical scaling and AI outcomes require their own gates [S3](#source-s3), [S8](#source-s8), [S11](#source-s11).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Variables, arithmetic and procedures. | [S5](#source-s5) |
| [F02](../features/f02.md) | language | Sequential and data-parallel loops. | [S1](#source-s1) |
| [F03](../features/f03.md) | partial | Classes/records; variant completeness unreviewed. | [S4](#source-s4) |
| [F04](../features/f04.md) | partial | Arrays/domains plus list/map/set libraries. | [S1](#source-s1), [S2](#source-s2), [S10](#source-s10) |
| [F05](../features/f05.md) | partial | String/bytes operations and regex module; version pin needed. | [S9](#source-s9), [S10](#source-s10) |
| [F06](../features/f06.md) | partial | Scalars plus BigInteger/GMP modules; reproducibility separate. | [S1](#source-s1), [S10](#source-s10) |
| [F07](../features/f07.md) | unknown | Escaping closure support not established. | unverified |
| [F08](../features/f08.md) | partial | Promotion and parallel iteration; laziness differs. | [S1](#source-s1) |
| [F09](../features/f09.md) | language | Named/default/variable arguments. | [S5](#source-s5) |
| [F10](../features/f10.md) | language | Class construction and composition. | [S4](#source-s4) |
| [F11](../features/f11.md) | language | Methods and secondary methods. | [S4](#source-s4) |
| [F12](../features/f12.md) | partial | Generic constraints; interface coverage unreviewed. | [S5](#source-s5) |
| [F13](../features/f13.md) | language | Class-based dynamic method dispatch. | [S4](#source-s4) |
| [F14](../features/f14.md) | language | Class inheritance and overriding. | [S4](#source-s4) |
| [F15](../features/f15.md) | language | Type/param generic procedures. | [S5](#source-s5) |
| [F16](../features/f16.md) | partial | Nilable classes; broad union support unreviewed. | [S4](#source-s4) |
| [F17](../features/f17.md) | partial | Type parameters; GADTs unestablished. | [S5](#source-s5) |
| [F18](../features/f18.md) | partial | Package/module workflow; visibility details unreviewed. | [S6](#source-s6) |
| [F19](../features/f19.md) | partial | Owned/borrowed with incomplete lifetime checking. | [S4](#source-s4) |
| [F20](../features/f20.md) | language | Owned cleanup and defer; defer cannot throw. | [S4](#source-s4), [S8](#source-s8) |
| [F21](../features/f21.md) | partial | Shared ownership; cyclic collection unestablished. | [S4](#source-s4) |
| [F22](../features/f22.md) | partial | Unmanaged classes; complete ABI unreviewed. | [S4](#source-s4) |
| [F23](../features/f23.md) | language | throws/try/catch and aggregated TaskErrors. | [S8](#source-s8) |
| [F24](../features/f24.md) | partial | Argument intents; ambient authority containment unestablished. | [S5](#source-s5) |
| [F25](../features/f25.md) | partial | Task constructs and error aggregation; cancellation contract unreviewed. | [S1](#source-s1), [S8](#source-s8) |
| [F26](../features/f26.md) | partial | Parallel tasks/locales; races remain possible. | [S1](#source-s1), [S2](#source-s2) |
| [F27](../features/f27.md) | unknown | Durable recovery/upgrade not established. | unverified |
| [F28](../features/f28.md) | partial | Compile-time parameters; macro coverage unreviewed. | [S5](#source-s5) |
| [F29](../features/f29.md) | library | Reflection field/type/call queries. | [S11](#source-s11) |
| [F30](../features/f30.md) | partial | Files, processes, time/regex; complete network/database suite unreviewed. | [S10](#source-s10) |
| [F31](../features/f31.md) | tooling | Mason package workflow. | [S6](#source-s6) |
| [F32](../features/f32.md) | partial | Build/test/docs; complete IDE suite unreviewed. | [S6](#source-s6) |
| [F33](../features/f33.md) | partial | Distributed/native execution; costs target-dependent. | [S2](#source-s2), [S3](#source-s3) |
| [F34](../features/f34.md) | unknown | No measured AI workflow established. | unverified |

## Source S1

[Data-parallel language specification](https://chapel-lang.org/docs/language/spec/data-parallelism.html)

Inspected: forall, promotion, intents, reductions and completion.

Limits: May-parallel semantics are not measured scheduling guarantees.

## Source S2

[Distributions primer](https://chapel-lang.org/docs/primers/distributions.html)

Inspected: Domains, placement, block distribution and owner-computes iteration.

Limits: No physical multi-locale execution.

## Source S3

[Optimization guidance](https://chapel-lang.org/docs/technotes/optimization.html)

Inspected: Checked baselines, --fast, communication, array temporaries and simulation.

Limits: 2.9 page; timings and target advice not reproduced.

## Source S4

[Classes](https://chapel-lang.org/docs/language/spec/classes.html)

Inspected: Inheritance, methods, owned/shared/borrowed/unmanaged and lifetime-checker limits.

Limits: 2.9; checking catches many cases, not blanket memory safety.

## Source S5

[Procedures](https://chapel-lang.org/docs/language/spec/procedures.html)

Inspected: Argument intents, named/default/varargs, overload and generic parameters.

Limits: 2.10; procedure families, not all iterator/error syntax.

## Source S6

[Mason](https://chapel-lang.org/docs/tools/mason/mason.html)

Inspected: Package build/test/documentation workflow.

Limits: 2.9; supply-chain guarantees require separate assessment.

## Source S7

[Inherited Chapel review](../../languages/chapel.md)

Inspected: 2026-09-29 placement/cost and retrospective screening; ownership routes.

Limits: Inherited documentary review, no Chapel execution.

## Source S8

[Error handling](https://chapel-lang.org/docs/language/spec/error-handling.html)

Inspected: throws/try/catch/defer, task aggregation and propagation.

Limits: 2.9; production versus prototype modes differ.

## Source S9

[Strings](https://chapel-lang.org/docs/language/spec/strings.html)

Inspected: String encoding, indexing and operations.

Limits: 2.10; no all-text-library benchmark.

## Source S10

[Standard modules](https://chapel-lang.org/docs/modules/standard.html)

Inspected: Collections, IO, numeric, OS, time and regex inventory.

Limits: 2.9 availability, not each API audited.

## Source S11

[Reflection module](https://chapel-lang.org/docs/modules/standard/Reflection.html)

Inspected: Field/type and call-resolution query interfaces.

Limits: Page served 2.8; not a unified version pin.
