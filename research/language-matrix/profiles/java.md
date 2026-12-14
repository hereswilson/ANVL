# Java research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/java.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Java SE/JDK 25 specification and API; StructuredTaskScope explicitly preview in this version. Historical JDK 11 cleanup results remain inherited, not rerun. 2026-10-12 check: Java SE/JDK 25 (GA 2025-09-16) remains the pinned specification/API scope; JDK 26 (release notes dated 2026-03-17) and JDK 27 (2026-09-15) have since shipped [S11,S12]. Their JEP lists keep structured concurrency in preview (sixth/seventh), primitive types in patterns in preview (fourth/fifth), lazy constants in preview and the Vector API incubating; scoped values were finalized in 25 (JEP 506); JEP 401 value classes are not in either release. F25 note updated; F15.specialization detail corrected from unknown; no compiler executed.

[Source record](../records/java.json)

## Design

Java favors nominal object interfaces, class/module boundaries and platform portability. Records reduce value-object ceremony while retaining class semantics [S2](#source-s2). Generic erasure preserves a different runtime contract from monomorphized systems [S1](#source-s1). [S1](#source-s1), [S2](#source-s2)

## Implementation

The JLS specifies observable threading and exception behavior, not a single collector/JIT algorithm. JDK APIs extend that language with streams, foreign memory and preview structured tasks. Inherited 2026-09-29 B6 JDK 11 cleanup histories remain narrow prior evidence, not this pass. [S3](#source-s3), [S4](#source-s4), [S5](#source-s5), [S6](#source-s6)

## Strengths

Explicit synchronization rules, conventional interfaces, broad platform libraries and retained secondary cleanup errors support large evolving applications. [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S6](#source-s6)

## Tradeoffs

Erasure limits some runtime type distinctions. Shared references require synchronization. Preview task APIs may change; cooperative cancellation is not a hard execution deadline. [S1](#source-s1), [S4](#source-s4), [S5](#source-s5)

## Worked boundary

A body failure plus two close failures has one primary and ordered suppressed errors, not three interchangeable exceptions [S3](#source-s3). An unresponsive subtask can prevent prompt scope closure [S5](#source-s5). [S3](#source-s3), [S5](#source-s5)

## Alternatives

Compare ANVL explicit Result/completion records, Rust-like scoped ownership and Kotlin-style structured libraries. Compare generic dictionary dispatch against specialization using equal contracts.

## ANVL implications

B4 evaluates generic/interface representation; B5/B6 preserve cancellation and primary/secondary failure distinctions; B7/B10 retain explicit foreign/runtime boundaries. Existing F owners absorb lessons without a parallel Java-inspired feature queue.

## Experiment

Unrun expansion: raw/generic misuse and runtime plugin evolution alongside a blocked child and multi-close failures. Literal accepted-type, event and failure-order oracles precede throughput/artifact tests; erased-type confusion or leaked child invalidates claimed equivalence.

## AI native considerations

Hypothesis: explicit interfaces and standardized runtime/tool diagnostics aid agent changes. Test module evolution and cleanup repair, not generated lines; no current F34 comparative advantage claimed. [S2](#source-s2), [S6](#source-s6)

## Open questions

Pin collector, package repository/plugin authority and deployment target for consumer qualification. Arena safety and Akka supervision now have direct sources; neither is a universal memory/recovery guarantee.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Typed locals, expressions and methods define ordinary imperative computation. | [S1](#source-s1), [S2](#source-s2), [S3](#source-s3) |
| [F02](../features/f02.md) | language | For/enhanced-for/while and break/continue/return have specified scope and abrupt-completion behavior. | [S3](#source-s3) |
| [F03](../features/f03.md) | partial | Records and pattern-based control exist; not arbitrary algebraic variants/tuples. | [S2](#source-s2), [S3](#source-s3) |
| [F04](../features/f04.md) | partial | java.util collections and stream APIs complement language arrays; concrete mutability/cost contracts are library-specific. | [S1](#source-s1), [S6](#source-s6) |
| [F05](../features/f05.md) | partial | String indexes count UTF-16 code units, not Unicode code points; code-point methods coexist with regex/encoding libraries. | [S10](#source-s10), [S6](#source-s6) |
| [F06](../features/f06.md) | partial | Primitive integral/floating types have defined ranges; java.math provides BigInteger/BigDecimal rather than changing primitive arithmetic. | [S1](#source-s1), [S6](#source-s6) |
| [F07](../features/f07.md) | partial | Lambdas target functional interfaces; not unrestricted structural function types. | [S6](#source-s6) |
| [F08](../features/f08.md) | library | Streams support composed traversal; no general language generator claim. | [S6](#source-s6) |
| [F09](../features/f09.md) | partial | Methods/varargs supported; this review does not establish named/default arguments. | [S2](#source-s2) |
| [F10](../features/f10.md) | language | Nominal classes contain constructors and access-controlled state; records provide a constrained data-class form. | [S2](#source-s2) |
| [F11](../features/f11.md) | partial | Instance/static methods support overloads; record components have accessors, not a general property/extension-method syntax. | [S2](#source-s2) |
| [F12](../features/f12.md) | language | Implemented interfaces and generic bounds constrain nominal APIs; they are not Rust-style ownership traits. | [S1](#source-s1), [S2](#source-s2) |
| [F13](../features/f13.md) | language | Overridden instance methods dispatch on runtime receivers; generic erasure limits runtime type-argument distinctions. | [S1](#source-s1), [S2](#source-s2) |
| [F14](../features/f14.md) | partial | Single class inheritance combines with interfaces; final/sealed/override rules constrain evolution rather than arbitrary mixin composition. | [S2](#source-s2) |
| [F15](../features/f15.md) | language | Parameterized types and erasure supply generic reuse. | [S1](#source-s1) |
| [F16](../features/f16.md) | partial | Reference null and pattern tests exist; not a universally non-null structural type system. | [S1](#source-s1), [S3](#source-s3) |
| [F17](../features/f17.md) | partial | Bounds/intersection relations exist; no general dependent computation claim. | [S1](#source-s1) |
| [F18](../features/f18.md) | partial | Module descriptors and service resolution exist; package-manager resolution is separate. | [S6](#source-s6) |
| [F19](../features/f19.md) | partial | Foreign-memory arenas check temporal bounds/thread confinement dynamically; ordinary Java references are not affine borrows. | [S7](#source-s7) |
| [F20](../features/f20.md) | language | Try-with-resources closes in reverse and preserves suppressed failures. | [S3](#source-s3) |
| [F21](../features/f21.md) | partial | References and GC interaction APIs exist; collector latency/retention not established. | [S6](#source-s6) |
| [F22](../features/f22.md) | partial | Foreign-memory segments/arenas expose controlled native memory; native callees and restricted operations still require trust. | [S7](#source-s7), [S6](#source-s6) |
| [F23](../features/f23.md) | language | Exceptions and checked propagation rules with explicit resource-failure policy. | [S3](#source-s3) |
| [F24](../features/f24.md) | partial | Assertions provide selected runtime checks; no complete effect/authority typing established. | [S3](#source-s3) |
| [F25](../features/f25.md) | partial | JDK 25 structured tasks are preview and cooperatively canceled; they remain preview in JDK 26 and 27. | [S5](#source-s5), [S11](#source-s11), [S12](#source-s12) |
| [F26](../features/f26.md) | partial | Locks and atomic/concurrent libraries; not automatic actor isolation. | [S4](#source-s4), [S6](#source-s6) |
| [F27](../features/f27.md) | partial | Akka Typed provides explicit supervision strategies; actors stop by default and durability/rolling upgrade are separate contracts. | [S9](#source-s9) |
| [F28](../features/f28.md) | partial | Constant expressions and compiler-facing metadata exist; general hygienic compile-time macros are not established. | [S1](#source-s1), [S2](#source-s2) |
| [F29](../features/f29.md) | partial | java.lang.reflect and annotation APIs expose runtime metadata for adapters; erased generic information and module access constrain use. | [S1](#source-s1), [S6](#source-s6) |
| [F30](../features/f30.md) | library | I/O, networking, time and cryptographic APIs; database coverage outside java.base review. | [S6](#source-s6) |
| [F31](../features/f31.md) | tooling | Maven resolves transitive artifacts with nearest-definition mediation; package tooling is not part of Java semantics. | [S8](#source-s8) |
| [F32](../features/f32.md) | partial | The JDK 25 launcher distinguishes class, JAR, module and source-file modes. No editor or test workflow guarantee follows. | [S13](#source-s13) |
| [F33](../features/f33.md) | partial | Runtime image and foreign integration documented; portable/native cost not measured. | [S6](#source-s6) |
| [F34](../features/f34.md) | partial | Static APIs and exact dependency selection support tooling; stale declarations/foreign contracts still need runtime validation. | [S1](#source-s1), [S6](#source-s6), [S8](#source-s8) |

## Source S1

[JLS types](https://docs.oracle.com/javase/specs/jls/se25/html/jls-4.html)

Inspected: Primitive/reference types, generic erasure and reifiable-type boundaries.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[JLS classes](https://docs.oracle.com/javase/specs/jls/se25/html/jls-8.html)

Inspected: Classes, members, inheritance and record-class rules.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[JLS statements](https://docs.oracle.com/javase/specs/jls/se25/html/jls-14.html)

Inspected: Loops, patterns and try-with-resources primary/suppressed failure policy.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[JLS threads and locks](https://docs.oracle.com/javase/specs/jls/se25/html/jls-17.html)

Inspected: Synchronization, happens-before and data-race limits.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[JDK 25 structured tasks](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/concurrent/StructuredTaskScope.html)

Inspected: Preview status, fork/join, timeout/cancellation and closure.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[java.base API](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/module-summary.html)

Inspected: Collections, math, reflection, streams, foreign access, I/O, security and concurrency package responsibilities.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[Arena native memory](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/foreign/Arena.html)

Inspected: Confined/shared/global/automatic lifetime table, post-close rejection and thread confinement.

Limits: Selected documentary review, no runtime execution.

## Source S8

[Maven dependency resolution](https://maven.apache.org/guides/introduction/introduction-to-dependency-mechanism.html)

Inspected: Transitive graph, nearest-definition/tie mediation and managed versions.

Limits: Selected documentary review, no runtime execution.

## Source S9

[Akka Typed fault tolerance](https://doc.akka.io/libraries/akka-core/current/typed/fault-tolerance.html)

Inspected: 2.10.23 default stop and explicit supervisor strategies; Scala/Java APIs.

Limits: Library behavior, not language guarantee or licensing recommendation.

## Source S10

[String representation](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/String.html)

Inspected: UTF-16 code-unit indexing versus code-point operations and locale-independent default comparisons.

Limits: Selected documentary review, no runtime execution.

## Source S11

[JDK 26 release notes](https://www.oracle.com/java/technologies/javase/26-relnote-issues.html)

Inspected: Release notes dated 2026-03-17 and JEP list: 530 primitive patterns fourth preview, 526 lazy constants second preview, 525 structured concurrency sixth preview, 529 Vector API eleventh incubator, 517 HTTP/3, 504 Applet API removal.

Limits: Fetched 2026-10-12; documentary review only, no compiler or runtime execution. Oracle JDK release notes; JEP final/preview labels taken from the page.

## Source S12

[JDK 27 release notes](https://www.oracle.com/java/technologies/javase/27-relnote-issues.html)

Inspected: Release notes dated 2026-09-15 and JEP list: 532 primitive patterns fifth preview, 531 lazy constants third preview, 533 structured concurrency seventh preview, 537 Vector API twelfth incubator, 523 G1 default everywhere, 534 compact object headers by default, 527 post-quantum TLS key exchange. No JEP 401 or scoped-values entry.

Limits: Fetched 2026-10-12; documentary review only, no compiler or runtime execution.

## Source S13

[JDK 25 java launcher](https://docs.oracle.com/en/java/javase/25/docs/specs/man/java.html)

Inspected: 2026-12-14 focused check: Launch modes and arguments, including source-file mode.

Limits: JDK 25 manual, not an execution check.
