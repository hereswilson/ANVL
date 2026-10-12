# E research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/e.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Historical E 0.8.14 tutorial/design/release material plus separately pinned E-on-Java git-svn mirror a0b3b599cf267b3138eea5f5fb83f27cebd28373; not current maintained-release qualification. 2026-10-12 check: claims remain historical; erights.org now refuses automated fetches (robots), so the 2006 Miller dissertation was added as a stable primary historical source [S12]; no execution.

[Source record](../records/e.json)

## Design

Object capability security makes references both connectivity and permission. Eventual sends/promises extend this to distributed objects while preserving lexical authority boundaries. [S1](#source-s1), [S2](#source-s2), [S4](#source-s4)

## Implementation

Kernel-E evaluation is grounded by the inspected FinallyExpr Java implementation: the attempt is evaluated under Java finally and the unwinder is evaluated for effect. SafeJ separately checks class import approval and method addition/inheritance using allow/suppress/reject policy, with removed Java Object methods. A null method map can allow methods, so class approval and method exposure are distinct checks, not one universal deny rule. [S3](#source-s3), [S8](#source-s8), [S9](#source-s9)

## Strengths

Authority can be narrowed at object boundaries and reasoned about without conflating trusted content with permission. [S2](#source-s2), [S3](#source-s3)

## Tradeoffs

Capability discipline reduces ambient authority only if the host boundary preserves it. The historical DARPA review found File.getParentFile could widen filesystem access under the legacy taming mechanism, and warned that Java version changes could invalidate earlier decisions. Promise pipelines do not eliminate partition ambiguity; distributed DAGC trades global coordination for retained cross-vat cycles. [S4](#source-s4), [S10](#source-s10), [S11](#source-s11)

## Worked boundary

A broken promise does not distinguish failed execution from lost reply, so automatic retry can duplicate effects. Independently, a finally block that throws replaces the original exception; cleanup does not preserve both failures automatically. Historical host-library authority leakage and uncollected distributed cycles are concrete counterexamples to equating object capabilities with complete system safety. [S4](#source-s4), [S8](#source-s8), [S10](#source-s10), [S11](#source-s11)

## Alternatives

Compare object-capability references with process/Wasm isolation and scoped service interfaces; combine boundaries when foreign code invalidates language-only assumptions.

## ANVL implications

B6/B7/B8: use F24/F34 to test least-authority tools, explicit host handles and machine-checkable commitments. Do not claim every agent component must adopt E's object model.

## Experiment

Unrun proposal: independently specify an allowed file subtree and one-shot operation; inject forged handles, ambient access, dropped replies and stale approvals. Any authority escalation or duplicate irreversible action falsifies the design. Extend the proposed B7 boundary test with a wrapper that returns an ancestor/sibling handle, host-library version drift, and cleanup that itself fails; authority widening or lost failure provenance falsifies the ANVL transfer.

## AI native considerations

Hypothesis: untrusted model output cannot acquire authority merely by naming a resource when only explicit handles authorize operations. Agent prompt sanitization is not a replacement for that boundary. [S2](#source-s2), [S6](#source-s6)

## Open questions

The historical language/host boundary now has implementation and security-review evidence; direct erights pages remain intermittently inaccessible but cited primary search bodies and pinned mirror files were inspected. F08/F09 and a modern package solver remain unknown, not absent. Current JDK compatibility, complete taming correctness, distributed-cycle workloads and executable ANVL transfer remain unqualified. Direct erights.org fetches were refused by robots rules on 2026-10-12; the 2006 dissertation [S12](#source-s12) anchors the historical capability, vat and promise claims.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Lexical def/var, functions and conditional evaluation. | [S1](#source-s1), [S3](#source-s3) |
| [F02](../features/f02.md) | language | While/for-style iteration; escape-based break can return a value. | [S5](#source-s5) |
| [F03](../features/f03.md) | partial | Pattern matching and object data exist; exhaustive static variants unestablished. | [S3](#source-s3), [S5](#source-s5) |
| [F04](../features/f04.md) | partial | ConstLists/ConstMaps and arrays documented; complete container semantics unreviewed. | [S1](#source-s1), [S6](#source-s6) |
| [F05](../features/f05.md) | partial | Text appears in reviewed examples; detailed Unicode/binary-library semantics remain uninspected. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | Integer/float values appear in examples; exact overflow/rounding and wider numeric libraries remain uninspected. | [S1](#source-s1) |
| [F07](../features/f07.md) | language | Functions are lexical objects and callbacks can capture references. | [S3](#source-s3) |
| [F08](../features/f08.md) | unknown | Generator/lazy-sequence and complete call-ergonomics rules not reviewed. | unverified |
| [F09](../features/f09.md) | unknown | Generator/lazy-sequence and complete call-ergonomics rules not reviewed. | unverified |
| [F10](../features/f10.md) | language | Lexical objects retain private references and expose a selected message surface. | [S1](#source-s1), [S2](#source-s2) |
| [F11](../features/f11.md) | partial | Exposed methods provide object operations; broad property/extension convenience is not established. | [S1](#source-s1) |
| [F12](../features/f12.md) | partial | Dynamic guards/auditors describe checked protocols, not static generic trait constraints. | [S3](#source-s3), [S7](#source-s7) |
| [F13](../features/f13.md) | language | Messages dispatch to referenced objects; connectivity and available object references constrain reachable operations. | [S1](#source-s1), [S2](#source-s2) |
| [F14](../features/f14.md) | partial | Historical extends supports object inheritance; class/delegate forms were deprecated in 0.8.14. | [S7](#source-s7) |
| [F15](../features/f15.md) | partial | Guards can parameterize dynamic validation conventions, not static generic inference/specialization. | [S3](#source-s3), [S7](#source-s7) |
| [F16](../features/f16.md) | partial | Guard-based acceptance/coercion is dynamic; static union/narrowing behavior is not established. | [S3](#source-s3), [S7](#source-s7) |
| [F17](../features/f17.md) | partial | Auditors inspect structural obligations; that is distinct from a general static GADT/dependent-type calculus. | [S3](#source-s3) |
| [F18](../features/f18.md) | partial | Scoped loaders/import names preserve loader-relative identity; publishing policy unreviewed. | [S6](#source-s6) |
| [F19](../features/f19.md) | partial | Reference encapsulation and audited immutability, not borrow/lifetime checking. | [S2](#source-s2), [S3](#source-s3) |
| [F20](../features/f20.md) | language | try/finally runs the unwinder on normal return, throw or escape; an unwinder's non-local exit replaces the original exit. This is not crash-proof cleanup. | [S5](#source-s5), [S8](#source-s8) |
| [F21](../features/f21.md) | partial | Local host garbage collection feeds CapTP reference accounting; distributed acyclic collection deliberately leaves unreachable cross-vat cycles. Do not conflate this with Original-E's earlier full DGC. | [S2](#source-s2), [S11](#source-s11) |
| [F22](../features/f22.md) | partial | Java interoperability is mediated through approved classes and SafeJ method policies, not arbitrary safe native pointers or a freestanding ABI. Unreviewed Java APIs remain a trust boundary. | [S9](#source-s9), [S10](#source-s10) |
| [F23](../features/f23.md) | language | Exceptions, guards and broken promises distinguish failure paths. | [S3](#source-s3), [S4](#source-s4) |
| [F24](../features/f24.md) | language | Object references convey authority; guards/auditors constrain values/behavior under the model. | [S2](#source-s2), [S3](#source-s3), [S12](#source-s12) |
| [F25](../features/f25.md) | partial | Eventual sends and promises support async work, not reviewed structured cancellation. | [S1](#source-s1), [S4](#source-s4), [S12](#source-s12) |
| [F26](../features/f26.md) | language | Vats (one thread, turn-based mutual exclusion, no explicit locks) and asynchronous message delivery separate concurrent objects. | [S1](#source-s1), [S4](#source-s4), [S12](#source-s12) |
| [F27](../features/f27.md) | partial | Reference breakage/partition and checkpoint boundaries modeled; no complete automatic supervision guarantee. | [S4](#source-s4) |
| [F28](../features/f28.md) | partial | Auditors inspect syntax/lexical bindings; not unrestricted compile-time macro equivalence. | [S3](#source-s3) |
| [F29](../features/f29.md) | partial | Auditors receive controlled introspection; absolute encapsulation constrains arbitrary reflection. | [S2](#source-s2), [S3](#source-s3) |
| [F30](../features/f30.md) | partial | Capability-scoped host access includes tamed Java APIs such as GUI and file operations; Java API exposure must be version-reviewed, not treated as a uniformly safe standard library. | [S6](#source-s6), [S9](#source-s9), [S10](#source-s10) |
| [F31](../features/f31.md) | unknown | Modern dependency resolution, publication and reproducible-build workflow not established. | unverified |
| [F32](../features/f32.md) | partial | Historical interactive examples and improved stack traces; current editor/formatter/test workflow unverified. | [S5](#source-s5), [S7](#source-s7) |
| [F33](../features/f33.md) | partial | Historical Java-hosted binary/source distributions document Windows and Unix-like deployment requirements; modern supported packaging/native targets are not established. | [S7](#source-s7), [S9](#source-s9) |
| [F34](../features/f34.md) | partial | Explicit authority and inspectable commitments can bound agent tools; no contemporary agent evaluation. | [S2](#source-s2), [S3](#source-s3) |

## Source S1

[Quick E introduction](https://www.erights.org/elang/intro/quickE.html)

Inspected: Search-retrieved primary tutorial body: immediate/eventual calls, promises, when/catch and pass-by-copy.

Limits: Direct page fetch repeatedly timed out; historical syntax.

## Source S2

[Object capabilities](https://erights.org/elib/capability/ode/ode-capabilities.html)

Inspected: Search-retrieved primary body: encapsulation, reference-only authority and immutable global state.

Limits: Direct page unavailable; conceptual security model, not implementation certification.

## Source S3

[Auditors](https://erights.org/elang/kernel/auditors/index.html)

Inspected: Search-retrieved primary body: guards, lexical bindings, audit protocol and AST execution stages.

Limits: Historical paper; not a modern compiler/runtime audit.

## Source S4

[Reference mechanics](https://erights.org/elib/concurrency/refmech.html)

Inspected: Search-retrieved reference taxonomy: Near/Far/Promise/Broken and delivery/partition distinctions.

Limits: Direct page unavailable; checkpoint exception noted.

## Source S5

[While expression](https://erights.org/elang/blocks/whileExpr.html)

Inspected: Search-retrieved whole short body: iteration, escape-based break and resource close in finally.

Limits: Historical syntax, not new execution.

## Source S6

[Serialization authority](https://erights.org/data/serial/jhu-paper/exit-security.html)

Inspected: Search-retrieved module-loader and authority-at-serialization-exit discussion.

Limits: Does not establish complete packaging/publishing workflow.

## Source S7

[E 0.8.14 changes](https://erights.org/download/0-8-14/index.html)

Inspected: Search-retrieved extends/delegate/class changes and then-advisory vow/rcvr guards. Also inspected installation/build platform tables and Java/bash environment requirements.

Limits: Release-specific historical limitations must not be generalized to every E version.

## Source S8

[E-on-Java FinallyExpr implementation, pinned historical mirror](https://github.com/kpreid/e-on-java/blob/a0b3b599cf267b3138eea5f5fb83f27cebd28373/src/jsrc/org/erights/e/elang/evm/FinallyExpr.java)

Inspected: Full class read through public raw source: subEval, static scope, and specified replacement of a pending exit by a failing finalizer.

Limits: Historical git-svn mirror, separately scoped from the 0.8.14 release notes; no build or execution.

## Source S9

[E-on-Java SafeJ policy implementation, pinned historical mirror](https://github.com/kpreid/e-on-java/blob/a0b3b599cf267b3138eea5f5fb83f27cebd28373/src/jsrc/org/erights/e/elib/prim/SafeJ.java)

Inspected: Selected approved-class table, ALWAYS_REMOVE, approve, getSafeJ and shouldAllow methods; raw source obtained after browser cache failures.

Limits: Selected implementation review, not a complete audit of the taming database or every Java API.

## Source S10

[DARPA Browser security review: Java taming and authority boundaries](https://w.erights.org/papers/darpa-review/security-review.html)

Inspected: Primary review sections 3, 5.2, 5.3 and 7.1 retrieved by search: SafeJ versus legacy policy, File.getParentFile counterexample, version-specific Java risks.

Limits: Historical review findings, not assertions that the same vulnerabilities exist in every later E build.

## Source S11

[CapTP distributed acyclic garbage collection](https://erights.org/elib/distrib/captp/dagc.html)

Inspected: Search-retrieved primary body: two-vat Questions/Answers and Imports/Exports finalization accounting and explicit noncollection of unreachable inter-vat cycles.

Limits: Direct page fetch failed; this is later CapTP DAGC, not the earlier Original-E full DGC described elsewhere.

## Source S12

[Robust Composition (Miller, Johns Hopkins PhD dissertation, 2006)](https://papers.agoric.com/assets/pdf/papers/robust-composition.pdf)

Inspected: Fetched 2026-10-12: chapter 1 and sections 2.1, 2.4, 2.5, 9.2: reference-only causal influence and authority, connectivity rules, vats with one thread and turn-based mutual exclusion, eventual send <-, promises broken by a throwing turn, promise pipelining, broken vat-crossing references that stay broken.

Limits: Historical (2006) design dissertation; the fetched text did not cover pass-by-copy or guards/auditors; not a current implementation qualification.
