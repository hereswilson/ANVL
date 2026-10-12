# Interlisp research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/interlisp.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Historical Medley/Interlisp-D semantics from the 1993 reference, LOOPS v1.2 documentation July 2024, and current restoration/VM guidance. Historical guarantees are not silently attributed to today's VM. Current state rechecked 2026-10-12: the Medley Interlisp Project publishes rolling GitHub releases (latest medley-260810-634d092e_260319-9259716e, 12 Aug 2026) and its 2024 annual report describes Medley Online, automated installers, an experimental WASM build, LOOPS revival work and an initial Common Lisp LOOP macro, with TCP/IP and older-release images still unfinished. Historical manual guarantees remain attributed to the 1993 reference, not to these builds. 2026-10-12 check: status/version only; no record cell changed; no execution.

[Source record](../records/interlisp.json)

## Design

Interlisp combines a dynamic Lisp with an integrated editing/history environment [S2](#source-s2), [S3](#source-s3). LOOPS adds class/message and data-oriented hooks without turning it into a statically typed language; subclass-list order matters [S6](#source-s6).

## Implementation

Maiko implements the bytecode VM and native host adapters; saved images are a separate state artifact [S4](#source-s4), [S7](#source-s7). Historical Medley shares memory across cooperative processes and uses reference counting with a documented cycle limitation [S1](#source-s1). Restoration documentation must be versioned rather than treated as one timeless specification [S5](#source-s5).

## Strengths

Editing and runtime context are connected [S3](#source-s3). LOOPS active values make observation/validation of data changes reusable [S6](#source-s6). Explicit cold reconstruction offers a check on hidden image state [S4](#source-s4).

## Tradeoffs

DWIM can hide meaningful spelling differences, and compiled macros can diverge from interpreted functions [S2](#source-s2). LOOPS variable reads may invoke code [S6](#source-s6). Historical cleanup excludes some nonlocal transfers; fast monitors sacrifice error cleanup, and cooperative execution cannot promise fairness [S1](#source-s1).

## Worked boundary

Falsifier: two similar function names have compatible arguments but different external effects; a DWIM correction can be valid yet wrong [S2](#source-s2). Also inject an error inside a fast monitor: its lock need not be released [S1](#source-s1). A source/image undo cannot reverse a sent request [S4](#source-s4); ANVL inference.

## Alternatives

Compare diagnostics plus source-bound repair proposals against automatic correction [S2](#source-s2). Compare explicit accessor functions against LOOPS active-value interception [S6](#source-s6), and cold source reconstruction against image-only recovery [S4](#source-s4).

## ANVL implications

B8/F32-F34: retain explainable edits, source identities and external authorization rather than guessing intent [S2](#source-s2), [S3](#source-s3). B5/F20/F26: specify supported unwinding paths and reject unproved fast-cleanup shortcuts [S1](#source-s1). B9 requires cold reconstruction [S4](#source-s4).

## Experiment

Freeze ambiguous-name repairs, stale images, retained closures and external writes; independent effect logs and cold replay judge correctness [S2](#source-s2), [S4](#source-s4). B5 adds error/nonlocal-exit injection at every acquisition boundary and a competing waiter to detect leaked locks [S1](#source-s1). These are proposed discriminating trials, not Medley execution.

## AI native considerations

History and live context can improve agent diagnosis [S3](#source-s3), but implicit repair and read-triggered code require visible authority and provenance [S2](#source-s2), [S6](#source-s6). Machine-readable snapshots need version identity; successful image restoration does not prove a reproducible source build [S4](#source-s4).

## Open questions

Documented review is bounded to the explicitly dated core, LOOPS mechanisms and restoration architecture. Current collector equivalence, complete C ABI guarantees, every LOOPS rule/knowledge-base facility, static type extensions and modern ecosystem security remain unqualified; historical RC limits are not asserted as current defects. No runtime installation, execution or performance result is claimed [S1](#source-s1), [S5](#source-s5), [S7](#source-s7).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Lisp bindings/functions/conditions documented. | [S1](#source-s1), [S2](#source-s2) |
| [F02](../features/f02.md) | partial | Iterative forms and stack control; full semantics unreviewed. | [S1](#source-s1) |
| [F03](../features/f03.md) | partial | Record package and lists; exhaustive ADTs unreviewed. | [S1](#source-s1) |
| [F04](../features/f04.md) | partial | Lists, arrays and hash arrays. | [S1](#source-s1) |
| [F05](../features/f05.md) | partial | Strings/character support; modern Unicode/regex unreviewed. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | Integer/float arithmetic; numeric limits unreviewed. | [S1](#source-s1) |
| [F07](../features/f07.md) | partial | Functional arguments and stack environments; scope depends on compilation. | [S1](#source-s1), [S2](#source-s2) |
| [F08](../features/f08.md) | partial | Spaghetti-stack generators/coroutines. | [S1](#source-s1) |
| [F09](../features/f09.md) | partial | Missing arguments default NIL; extras ignored. | [S2](#source-s2) |
| [F10](../features/f10.md) | partial | LOOPS classes construct instances; 'private' variables mean instance-specific values, not an access-security proof. | [S6](#source-s6) |
| [F11](../features/f11.md) | library | LOOPS messages and DefMethod supply dynamically changeable object methods. | [S6](#source-s6) |
| [F12](../features/f12.md) | partial | LOOPS abstract ActiveValue class defines an inherited protocol; not static constrained generics. | [S6](#source-s6) |
| [F13](../features/f13.md) | library | LOOPS selects behavior through classes/messages at runtime. | [S6](#source-s6) |
| [F14](../features/f14.md) | library | LOOPS multiple inheritance resolves conflicting names by superclass-list precedence. | [S6](#source-s6) |
| [F15](../features/f15.md) | partial | Dynamic functions accept general Lisp values; no static generic inference established. | [S2](#source-s2) |
| [F16](../features/f16.md) | partial | Runtime datatype predicates and tagged records discriminate values; not static union narrowing. | [S1](#source-s1) |
| [F17](../features/f17.md) | unknown | No inspected associated-type/GADT/dependent-static-type mechanism; not a claim of absence across all extensions. | unverified |
| [F18](../features/f18.md) | partial | File Package and distinct namespaces. | [S2](#source-s2), [S3](#source-s3) |
| [F19](../features/f19.md) | partial | Shared structures, destructive updates and dynamically scoped monitor ownership; no general static alias restriction. | [S1](#source-s1) |
| [F20](../features/f20.md) | partial | RESETLST restores registered state after normal/error/reset exits, but not arbitrary RETEVAL/RETFROM/RESUME transfers. | [S1](#source-s1) |
| [F21](../features/f21.md) | partial | Historical RC leaves cycles; current VM needs inspection. | [S1](#source-s1) |
| [F22](../features/f22.md) | partial | DATATYPE bit fields and unsafe BLOCKRECORD/XPOINTER access; Maiko connects native host facilities. General FFI ABI unqualified. | [S1](#source-s1), [S7](#source-s7) |
| [F23](../features/f23.md) | partial | Break/error facilities and DWIM before ordinary handling. | [S2](#source-s2) |
| [F24](../features/f24.md) | partial | LOOPS active-value wrappers validate/transform data at runtime; no capability-secure boundary implied. | [S6](#source-s6) |
| [F25](../features/f25.md) | partial | Historical processes yield cooperatively with no preemption or guaranteed service; deletion/restart are explicit. | [S1](#source-s1) |
| [F26](../features/f26.md) | partial | Shared address space and monitors; WITH.FAST.MONITOR omits unwind protection and must not error. | [S1](#source-s1) |
| [F27](../features/f27.md) | partial | Process restart properties and image checkpoints; neither undoes external effects. | [S1](#source-s1), [S4](#source-s4) |
| [F28](../features/f28.md) | language | Compiler macros can differ from interpreted function bodies. | [S2](#source-s2) |
| [F29](../features/f29.md) | partial | Symbol/stack introspection plus mutable LOOPS classes, properties and active-value hooks. | [S1](#source-s1), [S2](#source-s2), [S6](#source-s6) |
| [F30](../features/f30.md) | partial | Files/streams/time plus VM display/network connection; modern crypto/database completeness not established. | [S1](#source-s1), [S7](#source-s7) |
| [F31](../features/f31.md) | partial | File Package records definitions; modern solver unreviewed. | [S3](#source-s3) |
| [F32](../features/f32.md) | tooling | Integrated editing, history, DWIM and debugging. | [S2](#source-s2), [S3](#source-s3) |
| [F33](../features/f33.md) | partial | Bytecode VM implemented in C with host display/files/network adapters; platform list is documented, not requalified here. | [S4](#source-s4), [S7](#source-s7) |
| [F34](../features/f34.md) | partial | Assistive repairs/history; not permission-safe AI transactions. | [S2](#source-s2), [S3](#source-s3) |

## Source S1

[Medley reference](https://interlisp.org/documentation/IRM.pdf)

Inspected: Core/data and spaghetti-stack sections; records/DATATYPE/XPOINTER/BLOCKRECORD (pp87-100); RESETLST/RESETSAVE (pp226-228); RC/cycles (pp434-436); process/restart/monitor rules (pp463-471).

Limits: Historical manual with duplicated/version-dependent chapters; targeted relevant sections read, not all 787 pages. Web PDF visual rendering failed (cache miss); text evidence sufficient for these prose contracts. No image execution.

## Source S2

[Common Lisp users guide](https://interlisp.org/software/using-medley/cl-using/)

Inspected: Dynamic/compiled bindings, optional arguments, DWIM, macro/function duality and incomplete CL.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Project timeline](https://interlisp.org/history/timeline/)

Inspected: DWIM, history and File Package development accounts.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Online image management](https://interlisp.org/software/using-medley/online-using/)

Inspected: Bytecode VM, current memory versus sysout checkpoints and startup scripts.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Documentation guidance](https://interlisp.org/software/using-medley/)

Inspected: Missing/duplicated/outdated reference warnings and modern newcomer route.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S6

[Medley LOOPS: The Basic System, v1.2 July 2024](https://interlisp.org/documentation/2024-loops-book-1.pdf)

Inspected: Class/message model; multiple-superclass precedence pp37-38; instance/class variables pp62-63; DefMethod pp139-140; ActiveValue protocol pp208-209; defensive wrappers pp229-231.

Limits: Project-published maintained restoration manual; selected design chapters, not every LOOPS API or rule engine. PDF screenshot retrieval failed; extracted section text read.

## Source S7

[Maiko VM implementation and build guidance](https://github.com/Interlisp/maiko)

Inspected: README bytecode architecture, display/filesystem/network host connection, native C build and platform configuration; SDL3 declared unimplemented despite selectable option.

Limits: README and implementation structure, not a collector line-by-line audit or executed build.

## Source S8

[Medley releases](https://github.com/Interlisp/medley/releases)

Inspected: Release tags June-August 2026; latest medley-260810-634d092e_260319-9259716e dated 12 Aug 2026.

Limits: Release index only; no build executed or release notes audited.

## Source S9

[2024 Medley Interlisp Annual Report](https://interlisp.org/project/status/2024medleyannualreport/)

Inspected: Medley Online, automated release/installer production, experimental Emscripten/WASM build, documentation PDFs, LOOPS revival, initial CL LOOP macro, early TCP/IP rework, unfinished Medley 2.0-compatible images.

Limits: Project self-report for 2024; later progress and component completeness not verified.
