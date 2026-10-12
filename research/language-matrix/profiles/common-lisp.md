# Common Lisp research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/common-lisp.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: ANSI Common Lisp (X3.226-1994) through the HyperSpec plus SBCL 2.6.9 documentation (SBCL 2.6.9 released 2026-09-26, rechecked 2026-10-12); implementation extensions distinguished. 2026-10-12 check: version confirmed, no record cell changed; granular collection/closure/CLOS/condition claims added in the details; no execution.

[Source record](../records/common-lisp.json)

## Design

Dynamic functions, generic object behavior and condition policy are separable mechanisms [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S4](#source-s4). A condition describes a situation, not necessarily an error.

## Implementation

SBCL adds inferred checks, GC/stack-allocation policies and a C boundary [S6](#source-s6); its extensions are not ANSI-wide guarantees. ASDF orchestrates components and custom operations, not dependency acquisition or sandbox enforcement [S19](#source-s19), [S20](#source-s20).

## Strengths

Recovery choices can retain context; keyword/default parameters support evolving APIs; initialization is extensible [S1](#source-s1), [S2](#source-s2), [S4](#source-s4).

## Tradeoffs

Dynamic restart names can collide. Cleanup can override the original transfer, and partial acquisition makes unconditional release wrong [S4](#source-s4), [S5](#source-s5). Runtime flexibility increases the evidence needed for global reasoning.

## Worked boundary

Partial acquisition can make unconditional cleanup wrong [S5](#source-s5). SBCL asynchronous interruption can also arrive during cleanup and drop remaining release work [S6](#source-s6). ANVL counterexample: retrying an external write without an independent effect receipt can duplicate the write; neither a restart name nor a cleanup clause alone prevents that.

## Alternatives

Explicit Result and data-only checked repair proposals are the simpler ANVL control; Scheme dynamic-wind and Koka handlers differ in re-entry/resumption obligations.

## ANVL implications

B6/B5 preserve acquisition-aware release and failure precedence; B8/P02 investigates identified, state-bound recovery proposals rather than importing captured dynamic restarts.

## Experiment

At B5/B6/B8's next cleanup or recovery consumer, compare cooperative cancellation plus explicit Result/repair data against interrupt-driven dynamic recovery. Freeze acquisition/body/release traces; fault-inject during each phase, ambiguous restart IDs and stale repair state. Independent checks reject missing/double releases, duplicate writes and denied actions; measure recovery latency, retained memory and total repair cost. Reopen only on a supported boundary that preserves these invariants at lower workflow cost. These are proposed tests, not executed results.

## AI native considerations

Descriptions of recovery choices are useful semantic context, but visibility and confidence are not permission. B8 should require independent validation and scoped approval [S4](#source-s4).

## Open questions

Basic data, macros, method combination, threading and build-system gaps now have direct scoped sources. Cross-implementation concurrency, complete MOP/CLOS behavior, advanced static-type extensions and modern package acquisition/reproducibility remain follow-ups for their consumer. No Lisp execution or adoption-performance claim.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Lexical/special bindings and conditional values; let initializers precede bindings whereas let* makes earlier bindings visible. Omitted initializers produce nil even with an incompatible declared type. | [S22](#source-s22), [S23](#source-s23) |
| [F02](../features/f02.md) | language | do/do* iteration distinguishes simultaneous versus sequential variable stepping; return exits the implicit block and tagbody/go permits local jumps. This is evaluation order, not parallel scheduling. | [S21](#source-s21) |
| [F03](../features/f03.md) | partial | Classes/slots and lists; algebraic exhaustiveness not established. | [S2](#source-s2) |
| [F04](../features/f04.md) | partial | Lists, adjustable/displaced arrays and hash tables; equality choices and growth hints differ from fixed capacity. Array element-type upgrading and shared displacement require explicit assumptions. | [S8](#source-s8), [S9](#source-s9), [S14](#source-s14) |
| [F05](../features/f05.md) | library | Strings are character vectors; binary streams expose read-byte with explicit EOF policy. Portable core types do not freeze every Unicode/encoding behavior. | [S10](#source-s10), [S11](#source-s11) |
| [F06](../features/f06.md) | language | Unbounded Integer with fixnum/bignum representations; Number includes real/complex alternatives. Numeric equality differs from eql/eq identity tests; machine resources still bound computations. | [S12](#source-s12), [S13](#source-s13) |
| [F07](../features/f07.md) | language | Lambda/function values and lexical callbacks. | [S1](#source-s1), [S4](#source-s4) |
| [F08](../features/f08.md) | partial | Eager map traverses in index order and stops at the shortest sequence; SBCL extends sequence iteration. This does not establish a standard lazy-generator/cancellation protocol. | [S14](#source-s14), [S6](#source-s6) |
| [F09](../features/f09.md) | language | Optional, rest, keyword and default arguments. | [S1](#source-s1) |
| [F10](../features/f10.md) | language | Objects with customizable initialization and composition. | [S2](#source-s2) |
| [F11](../features/f11.md) | language | Generic methods and slot access protocols. | [S2](#source-s2), [S7](#source-s7) |
| [F12](../features/f12.md) | partial | Generic method protocols; not static trait conformance. | [S7](#source-s7) |
| [F13](../features/f13.md) | language | Runtime generic dispatch plus before/primary/after/around combinations; around methods can choose whether to call the next method. | [S7](#source-s7), [S15](#source-s15) |
| [F14](../features/f14.md) | partial | Class/method inheritance composes with specificity: standard before methods run most-specific-first and after methods reverse that order. | [S15](#source-s15) |
| [F15](../features/f15.md) | partial | SBCL inference/optimization policies, not static parametric generics. | [S6](#source-s6) |
| [F16](../features/f16.md) | partial | Runtime union/range type declarations; safety policy matters. | [S6](#source-s6) |
| [F17](../features/f17.md) | partial | deftype computes parameterized derived type specifiers; expansion must terminate and be available when compiled. This does not provide general dependent proofs or GADT exhaustiveness. | [S24](#source-s24) |
| [F18](../features/f18.md) | partial | Packages map names to symbols and provide import/export/shadow operations. Symbol organization is distinct from dependency installation and permission enforcement. | [S16](#source-s16), [S19](#source-s19) |
| [F19](../features/f19.md) | partial | Displaced arrays deliberately alias another array; SBCL dynamic-extent declarations can enable stack allocation but impose non-escape obligations, not borrow checking. | [S8](#source-s8), [S6](#source-s6) |
| [F20](../features/f20.md) | language | Unwind cleanup; cleanup itself can supersede a pending exit. | [S5](#source-s5) |
| [F21](../features/f21.md) | partial | SBCL exposes nursery/generation collection, weak references and finalizers. Finalizers depend on reachability and do not replace deterministic unwind cleanup; retention costs remain unmeasured. | [S6](#source-s6) |
| [F22](../features/f22.md) | partial | SBCL typed aliens and untyped system-area pointers access C storage; allocation/free can cross the C boundary. Raw access can corrupt memory; this is not a portable ANSI ABI. | [S6](#source-s6) |
| [F23](../features/f23.md) | language | Conditions, handlers and restarts separate detection from recovery. | [S3](#source-s3), [S4](#source-s4) |
| [F24](../features/f24.md) | partial | Assertions/type checks are not general static effects or authority. | [S3](#source-s3), [S6](#source-s6) |
| [F25](../features/f25.md) | partial | SBCL has event-loop IO, deadlines and asynchronous interruption. Terminating arbitrary code is not generally safe even when it uses unwind-protect. | [S6](#source-s6) |
| [F26](../features/f26.md) | library | SBCL native threads, atomics, mutexes, semaphores and waitqueues are extensions; child threads do not inherit the parent's dynamic special-variable bindings. | [S6](#source-s6) |
| [F27](../features/f27.md) | partial | Dynamic restart choices are not durable distributed recovery. | [S4](#source-s4) |
| [F28](../features/f28.md) | partial | defmacro transforms forms with environment information and compile-time execution. gensym provides fresh symbols; expansion termination and capture discipline remain author obligations. | [S17](#source-s17), [S18](#source-s18) |
| [F29](../features/f29.md) | partial | Class redefinition and initialization customization. | [S2](#source-s2) |
| [F30](../features/f30.md) | partial | ANSI character/binary streams; SBCL adds sockets, POSIX access and external processes. Other implementations and third-party protocol/crypto libraries have separate support boundaries. | [S11](#source-s11), [S6](#source-s6) |
| [F31](../features/f31.md) | tooling | ASDF orchestrates declared component compile/load/test operations; installation is separate. Custom build actions execute Lisp, so dependency descriptions alone do not prove hermeticity. | [S19](#source-s19), [S20](#source-s20) |
| [F32](../features/f32.md) | partial | Debugger, compiler diagnostics and interactive restart selection. | [S4](#source-s4), [S6](#source-s6) |
| [F33](../features/f33.md) | partial | SBCL executable/foreign routes; no cross-target qualification. | [S6](#source-s6) |
| [F34](../features/f34.md) | partial | Data-rich recovery choices aid tools; no implicit agent authority. | [S4](#source-s4) |

## Source S1

[Lambda lists](https://www.lispworks.com/documentation/HyperSpec/Body/03_da.htm)

Inspected: Required/optional/rest/key arguments and default evaluation.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Object initialization](https://www.lispworks.com/documentation/HyperSpec/Body/07_a.htm)

Inspected: Generic initialization, slots, defaults and redefinition.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Conditions](https://www.lispworks.com/documentation/HyperSpec/Body/09_a.htm)

Inspected: Signaling, dynamic handlers, decline/handle/defer.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Restarts](https://www.lispworks.com/documentation/HyperSpec/Body/m_rst_ca.htm)

Inspected: Dynamic restart identity, reports, arguments and unwinding.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Unwind protect](https://www.lispworks.com/documentation/HyperSpec/Body/s_unwind.htm)

Inspected: Cleanup, partial acquisition and non-local exit counterexamples.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S6

[SBCL manual](https://www.sbcl.org/manual/index.html)

Inspected: Compiler policies, FFI, GC/stack allocation, native threads, dynamic bindings, asynchronous termination, introspection and deployment; selected chapters, not the entire manual.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S7

[Generic functions](https://www.lispworks.com/documentation/HyperSpec/Body/07_f.htm)

Inspected: Method selection/combination and inheritance routing; standard ordering elaborated separately below.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S8

[HyperSpec MAKE-ARRAY](https://www.lispworks.com/documentation/HyperSpec/Body/f_mk_ar.htm)

Inspected: Adjustable/displaced arrays, element-type upgrading, initialization and aliasing.

Limits: ANSI contract; not measured layout or bounds-check optimization.

## Source S9

[HyperSpec MAKE-HASH-TABLE](https://www.lispworks.com/documentation/HyperSpec/Body/f_mk_has.htm)

Inspected: Equality policies and implementation-dependent growth hints.

Limits: No promise of deterministic order or exact capacity.

## Source S10

[HyperSpec STRING](https://www.lispworks.com/documentation/HyperSpec/Body/t_string.htm)

Inspected: Character-vector representation and size type.

Limits: Unicode/version details depend on implementation.

## Source S11

[HyperSpec READ-BYTE](https://www.lispworks.com/documentation/HyperSpec/Body/f_rd_by.htm)

Inspected: Binary stream element, EOF value/error and stream-type requirements.

Limits: Not a portable wire-format or encoding package.

## Source S12

[HyperSpec INTEGER](https://www.lispworks.com/documentation/HyperSpec/Body/t_intege.htm)

Inspected: Unbounded mathematical integers, fixnum/bignum partition and range types.

Limits: Finite machine resources still apply.

## Source S13

[HyperSpec NUMBER](https://www.lispworks.com/documentation/HyperSpec/Body/t_number.htm)

Inspected: Real/complex distinction and numerical versus representation-sensitive equality.

Limits: Floating-point portability needs a selected implementation.

## Source S14

[HyperSpec MAP](https://www.lispworks.com/documentation/HyperSpec/Body/f_map.htm)

Inspected: Sequence traversal order, shortest-input length and result-type restrictions.

Limits: This eager map is not a lazy-generator guarantee.

## Source S15

[HyperSpec standard method combination](https://www.lispworks.com/documentation/HyperSpec/Body/07_ffb.htm)

Inspected: Primary, before, after and around ordering with call-next-method.

Limits: Custom method combinations remain separate contracts.

## Source S16

[HyperSpec packages](https://www.lispworks.com/documentation/HyperSpec/Body/11_aa.htm)

Inspected: Symbol namespaces, import/export/shadow and current-package selection.

Limits: Namespaces are not package acquisition or a security sandbox.

## Source S17

[HyperSpec DEFMACRO](https://www.lispworks.com/documentation/HyperSpec/Body/m_defmac.htm)

Inspected: Form/environment expansion, compile-time availability, destructuring and termination obligations.

Limits: Source-to-source capability is not a purity or hygiene guarantee.

## Source S18

[HyperSpec GENSYM](https://www.lispworks.com/documentation/HyperSpec/Body/f_gensym.htm)

Inspected: Fresh uninterned symbols independent of equal printed names.

Limits: Fresh names alone do not establish hygienic expansion.

## Source S19

[ASDF introduction](https://asdf.common-lisp.dev/asdf/Introduction.html)

Inspected: Build/load/test orchestration distinguished from Quicklisp-style installation.

Limits: Rolling manual; package acquisition/lock policy not qualified.

## Source S20

[ASDF nontrivial system definition](https://asdf.common-lisp.dev/asdf/A-more-involved-example.html)

Inspected: Declared component dependencies, input/output files and executable custom operations.

Limits: Build descriptions can execute code; this is not hermetic-build evidence.

## Source S21

[HyperSpec DO and DO*](https://www.lispworks.com/documentation/HyperSpec/Body/m_do_do.htm)

Inspected: Parallel versus sequential variable stepping, end tests, block return and tagbody control.

Limits: Parallel binding here does not mean multithreaded execution.

## Source S22

[HyperSpec IF](https://www.lispworks.com/documentation/HyperSpec/Body/s_if.htm)

Inspected: Evaluate the test then only the selected branch; result values and omitted else.

Limits: Not a static Boolean-only condition rule.

## Source S23

[HyperSpec LET and LET*](https://www.lispworks.com/documentation/HyperSpec/Body/s_let_l.htm)

Inspected: Lexical versus special bindings, initializer order and default-nil type-declaration pitfall.

Limits: Compiler checking policy remains implementation-specific.

## Source S24

[HyperSpec DEFTYPE](https://www.lispworks.com/documentation/HyperSpec/Body/m_deftp.htm)

Inspected: Parameterized derived-type expansion, compile-time availability and termination requirements.

Limits: Derived runtime type specifiers are not dependent proof terms.

## Source S25

[SBCL news](https://sbcl.org/news.html)

Inspected: Latest releases SBCL 2.6.9 (2026-09-26) and 2.6.8 (2026-08-28).

Limits: Release list only; the GitHub mirror NEWS file read the same day still began at 2.6.6, so the project site is treated as authoritative for the current version.
