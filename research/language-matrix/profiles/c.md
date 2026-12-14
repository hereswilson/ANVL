# C research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/c.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: C11 N1570 and C23 N3096 selected committee-draft clauses; GCC/Clang rolling implementation documentation. Drafts are not final ISO texts. 2026-10-12 check: support levels stay C23-scoped (published as ISO/IEC 9899:2024). C2y working drafts N3435/N3550/N3685 add named loops, if declarations, case ranges and _Countof [S8,S9,S10]; defer is a separate Technical Specification project, ISO/IEC AWI TS 25755, still at stage 20.00 [S11]; no execution.

[Source record](../records/c.json)

## Design

C exposes representation and translation boundaries rather than enforcing broad behavioral safety. Historical implementation economy explains choices but does not justify copying constraints into ANVL [S4](#source-s4).

## Implementation

GCC warnings depend on options and sometimes optimization; UBSan instruments selected behaviors [S2](#source-s2), [S3](#source-s3). Earlier native controls linked in the dossier are inherited, not newly executed [S5](#source-s5).

## Strengths

Explicit layouts and small foreign interfaces enable narrow integration; source and object portability still need distinct contracts [S1](#source-s1), [S4](#source-s4).

## Tradeoffs

Manual allocation and target-dependent representation shift burden to programmers. Warning-free and sanitizer-clean runs do not establish whole-program safety [S2](#source-s2), [S3](#source-s3).

## Worked boundary

Worked case: p = realloc(p, n) with nonzero n can overwrite the only owner with null on failure, although the original allocation survives. Use a temporary and commit only on success [S1](#source-s1). C23 zero-size behavior is separately inherited [S5](#source-s5). C23 realloc(p,0) is undefined for non-null p; failed positive-size reallocation preserves the old object. Atomic initialization is not safe concurrently with accesses merely because the object is atomic [S6](#source-s6).

## Alternatives

Compare owned byte decoding, validated scoped views and isolated component calls; raw struct copying is not a portable wire format [S5](#source-s5).

## ANVL implications

F05/F06/F19/F22/F23/F33 route to B2/B5/B6/B7/B10. Retain checked source behavior; consider narrow adapters, not general unsafe syntax by default [S5](#source-s5).

## Experiment

B7: same literal-byte corpus, malformed lengths/alignment, allocation failure and escaped lifetimes; compare manual and generated adapters before call/startup/memory costs. Unrun in this pass [S5](#source-s5).

## AI native considerations

B8/P02: AI may propose wrappers but compiler diagnostics cannot infer ownership, authority or target conventions absent from headers [S2](#source-s2), [S5](#source-s5). No AI productivity evidence.

## Open questions

Fresh C23 access is resolved. Precise provenance interpretations, vendor ABI conformance, asynchronous frameworks and AI-safe edits remain separate questions; the scoped core/library/tooling review is documented, not an all-compiler proof [S2](#source-s2), [S3](#source-s3), [S6](#source-s6), [S7](#source-s7).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, arithmetic, branches, functions. | [S1](#source-s1) |
| [F02](../features/f02.md) | language | Loops, break, continue and return. C2y draft adds named loops (N3355), not in C23 [S8]. | [S1](#source-s1), [S8](#source-s8) |
| [F03](../features/f03.md) | partial | Structs/unions; no checked exhaustive variant guarantee. | [S1](#source-s1) |
| [F04](../features/f04.md) | partial | Arrays/pointers; dynamic containers require libraries. C2y draft adds _Countof/<stdcountof.h>, not in C23 [S9]. | [S1](#source-s1), [S9](#source-s9) |
| [F05](../features/f05.md) | partial | Character/string libraries; Unicode/regex bundle not qualified. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | C23 bit-precise integers and scalar numerics; broad bigint library unreviewed. | [S6](#source-s6) |
| [F07](../features/f07.md) | partial | Function pointers; capturing closure facility unestablished. | [S1](#source-s1) |
| [F08](../features/f08.md) | absent | Core declaration/control grammar has no generator/comprehension facility. | [S1](#source-s1), [S6](#source-s6) |
| [F09](../features/f09.md) | partial | Variadic calls; named/default forms unestablished. | [S1](#source-s1) |
| [F10](../features/f10.md) | partial | Struct composition and internal linkage, manual invariants. | [S1](#source-s1) |
| [F11](../features/f11.md) | absent | No language receiver methods/properties in C declaration grammar. | [S1](#source-s1), [S6](#source-s6) |
| [F12](../features/f12.md) | partial | Generic selection is not a trait/interface contract. | [S1](#source-s1), [S6](#source-s6) |
| [F13](../features/f13.md) | partial | Function-pointer dispatch; plugin lifecycle outside standard. | [S1](#source-s1) |
| [F14](../features/f14.md) | absent | No class inheritance in C type/declaration grammar. | [S1](#source-s1), [S6](#source-s6) |
| [F15](../features/f15.md) | partial | Generic selection/macros, not constrained generic types. | [S1](#source-s1) |
| [F16](../features/f16.md) | partial | Nullable pointers/unions; no safe narrowing guarantee. | [S1](#source-s1) |
| [F17](../features/f17.md) | partial | Type queries/generic selection; no associated-type/GADT system. | [S6](#source-s6) |
| [F18](../features/f18.md) | partial | Translation units/linkage, not package modules. | [S1](#source-s1) |
| [F19](../features/f19.md) | partial | restrict expresses alias obligations, not ownership checking. | [S1](#source-s1) |
| [F20](../features/f20.md) | partial | Manual release/exit handlers; not scope-bound automatic cleanup. defer exists only as the draft ISO/IEC TS 25755 project [S11]. | [S1](#source-s1), [S11](#source-s11) |
| [F21](../features/f21.md) | partial | Explicit allocation; shared/cycle reclamation not automatic. | [S1](#source-s1) |
| [F22](../features/f22.md) | partial | Layout, pointers, atomics, freestanding; ABI target-specific. | [S1](#source-s1) |
| [F23](../features/f23.md) | partial | Return codes, errno, nonlocal jumps; contracts differ. | [S1](#source-s1) |
| [F24](../features/f24.md) | partial | Assertions; effects/authority checking unestablished. | [S1](#source-s1) |
| [F25](../features/f25.md) | partial | Closing a third-party libdill bundle cancels contained coroutines and waits for exit. Not a C language lifetime guarantee. | [S12](#source-s12) |
| [F26](../features/f26.md) | partial | Threads/atomics; ordering and race obligations manual. | [S1](#source-s1), [S6](#source-s6) |
| [F27](../features/f27.md) | partial | On Linux, systemd v258 can restart a dependent service with rate limits. This is platform process management, not durable workflow recovery in the language. | [S13](#source-s13) |
| [F28](../features/f28.md) | partial | Preprocessor and constant expressions, not typed macros. | [S1](#source-s1) |
| [F29](../features/f29.md) | partial | Type/size/alignment queries; no general runtime reflection. | [S6](#source-s6) |
| [F30](../features/f30.md) | partial | File/time/environment library; full service suite unreviewed. | [S1](#source-s1) |
| [F31](../features/f31.md) | partial | External CMake packaging; no universal language package resolver. | [S7](#source-s7) |
| [F32](../features/f32.md) | tooling | GCC diagnostics and Clang runtime checks; wider workflow unreviewed. | [S2](#source-s2), [S3](#source-s3) |
| [F33](../features/f33.md) | partial | Native/freestanding model; portability requires target contracts. | [S1](#source-s1), [S4](#source-s4) |
| [F34](../features/f34.md) | partial | The VS Code agent host offers per-tool approval settings. They are editor policy, not source-level authority or evidence of better repairs. | [S14](#source-s14) |

## Source S1

[C11 committee draft N1570](https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf)

Inspected: Contents, language/library boundaries and 7.22.3.5 allocation failure.

Limits: Draft, selected clauses, not entire standard or compiler conformance.

## Source S2

[GCC warning options](https://gcc.gnu.org/onlinedocs/gcc/Warning-Options.html)

Inspected: Required versus optional warnings, optimization dependence, ABI and format warnings.

Limits: Rolling implementation manual; no installed-toolchain run.

## Source S3

[Clang UndefinedBehaviorSanitizer](https://clang.llvm.org/docs/UndefinedBehaviorSanitizer.html)

Inspected: Check categories and runtime instrumentation scope.

Limits: Sampled execution checks are not a proof of all behavior.

## Source S4

[Ritchie: Development of C](https://cm-bell-labs.github.io/who/dmr/chist.html)

Inspected: Historical design, implementation and portability discussion.

Limits: Historical rationale, not current performance evidence.

## Source S5

[Inherited C screening](../../languages/c.md)

Inspected: 2026-09-29 C23 representation/realloc findings and native probe routing.

Limits: Inherited selected evidence; no rerun. Fresh C23 clauses now independently read via S6.

## Source S6

[C23 committee draft N3096](https://open-std.org/jtc1/sc22/wg14/www/docs/n3096.pdf)

Inspected: Type/declaration grammar, _BitInt conversions, atomics ordering and realloc/abort clauses.

Limits: April 2023 working draft, not final ISO publication; selected clauses only.

## Source S7

[CMake tutorial](https://cmake.org/cmake/help/latest/guide/tutorial/index.html)

Inspected: C/C++ build configuration, testing, installation and packaging workflow.

Limits: External tool, not one universal C package ecosystem.

## Source S8

[WG14 N3436 Editor's Report, 2024 Final](https://open-std.org/JTC1/SC22/WG14/www/docs/n3436.htm)

Inspected: 2026-10-12: accompanies C2y working draft N3435; integrated N3355 Named/Labeled Loops (follow-up N3377 on label placement not integrated), N3356 if Declarations, N3369 _Lengthof, N3370 Case Ranges, N3353 octal changes.

Limits: Editor's integration list, not the draft text; C2y is not a published standard.

## Source S9

[WG14 N3551 Editor's Report, post-February 2025](https://open-std.org/JTC1/SC22/WG14/www/docs/n3551.htm)

Inspected: 2026-10-12: accompanies working draft N3550 (2025-05-02); N3469 rewrites _Lengthof to _Countof and adds <stdcountof.h>.

Limits: Editor's integration list, not the draft text.

## Source S10

[WG14 N3686 Editor's Report, post-August 2025](https://open-std.org/JTC1/SC22/WG14/www/docs/n3686.htm)

Inspected: 2026-10-12: accompanies working draft N3685 (generated 2025-09-23); integrated list (e.g. N3457 __COUNTER__, N3517 array subscripting without decay) contains no defer paper.

Limits: Later 2026 drafts were not inspected.

## Source S11

[ISO/IEC AWI TS 25755 defer project](https://www.iso.org/standard/91402.html)

Inspected: 2026-10-12: 'Programming languages - C - Defer, a mechanism for general purpose, lexical scope-based undo'; under development, stage 20.00, approved and registered 2025-06-25.

Limits: ISO project metadata; the TS draft text was not read and is not part of C23 or the C2y drafts inspected.

## Source S12

[libdill coroutine bundles](https://sustrik.github.io/libdill/bundle.html)

Inspected: Reused D137 from the detailed review; not a new release check. Bundle ownership, hclose cancellation through ECANCELED and wait until all contained coroutines exit.

Limits: Author-hosted unversioned documentation; explicit handle lifetime, not static lexical enforcement.

## Source S13

[systemd v258 unit relationships](https://raw.githubusercontent.com/systemd/systemd/v258/man/systemd.unit.xml)

Inspected: Reused D150 from the detailed review; not a new release check. PartOf one-way stop/restart, Upholds continuous restart with rate limits, OnFailure handler example, StartLimitIntervalSec/Burst/Action.

Limits: Fixed v258 configuration; restart relationships do not establish fault-state convergence.

## Source S14

[VS Code agent approvals](https://code.visualstudio.com/docs/agents/run/approvals)

Inspected: Reused D271 from the detailed review; not a new release check. Manual/default permissions, per-tool approval, terminal rules and bypass/sandbox limitations.

Limits: Rolling documentation inspected 2026-10-03; configuration-dependent policy, not language security.
