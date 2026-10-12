# Koka research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/koka.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Koka book (rolling docs) announcing v3.2.8 (2026-09-17) plus dev-branch tour/spec sources; the GitHub README and Releases sidebar still showed v3.2.3 (2026-03-17) as the latest published release when checked on 2026-10-12, so v3.2.8 is a documentation announcement, not a toolchain pin. Historical Perceus report kept distinct from current runtime. 2026-10-12 check: rechecked version and the F03/F04/F07/F12/F15/F23/F24 cells; refined F03/F04/F07/F12/F23/F24/F25 notes from the spec grammar, std/core/exn, std/core/vector, library index and implicits/named-handler papers; no execution.

[Source record](../records/koka.json)

## Design

Koka uses a small set of typed functional mechanisms, notably effect handlers, to express control abstractions that other languages special-case [S1](#source-s1), [S6](#source-s6). Dot-call ergonomics remain ordinary function application [S2](#source-s2).

## Implementation

Perceus inserts reference-count operations and reuses dead storage; its historical formal model and performance examples are not blanket current-runtime guarantees [S5](#source-s5). Handler machinery passes explicit evidence/context and distinguishes tail operations from continuation-capturing clauses [S4](#source-s4).

## Strengths

Effect-polymorphic higher-order APIs retain information about callbacks. Named/optional calls improve everyday ergonomics without introducing class dispatch [S2](#source-s2), [S6](#source-s6).

## Tradeoffs

Runtime/libraries remain research-stage, despite mature individual ideas. Handler composition has resource-finalization obligations; a type-level filesystem effect describes behavior, not authorization to every path [S1](#source-s1), [S3](#source-s3), [S4](#source-s4).

## Worked boundary

Map a callback that can raise or access files: the result's effect must reflect it. Then wrap acquisition in a handler whose continuation is abandoned or resumed differently; count actual closes, not merely accepted types. Historical RC cycles and external resources need separate controls [S3](#source-s3), [S4](#source-s4), [S5](#source-s5).

## Alternatives

Compare Koka rows/handlers against Effekt lexical capabilities, explicit Result returns and ordinary dependency parameters. Start with the smallest mechanism solving ANVL's actual error/dependency problem rather than adopting the full effect ecosystem [S6](#source-s6).

## ANVL implications

B6/F23-F24: retain effect inference as a prospective experiment; B5/F19-F21: compare reuse diagnostics separately. Package maturity is a B9 gate, not evidence against the core ideas [S1](#source-s1), [S5](#source-s5).

## Experiment

Use one fixed parser pipeline with successful, failed, cancelled and abandoned continuations. Compare explicit Result+cleanup, Koka-style effects and lexical-capability handlers against an independently instrumented resource ledger; measure allocations, errors caught, diagnostic clarity and agent repair cost. No implementation trial run in this pass [S4](#source-s4).

## AI native considerations

Structured effect obligations can constrain generated calls, but handler installation and FFI must not grant ambient authority. Pin diagnostics and source/API versions before agent comparisons [S3](#source-s3), [S4](#source-s4).

## Open questions

Initial async semantics, current cycle handling and ecosystem packaging need pinned follow-up. No universal performance, soundness or AI advantage is claimed. 2026-10-12: the book announces v3.2.8 while the repository still lists v3.2.3 as the latest release; the book's linear-effect and named/scoped-handler sections remain TODO; no map/set/sort modules appear in the library index [S9](#source-s9), [S12](#source-s12).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Typed functions and expressions. | [S2](#source-s2) |
| [F02](../features/f02.md) | partial | Recursion and library-defined while; break/continue reserved for future. | [S1](#source-s1) |
| [F03](../features/f03.md) | language | ADTs, structs, tuples and match with optional guards; copy-constructor update p(field = v). Incomplete matches raise a pattern-match exception (ExnPattern) at run time; no documented static rejection, and the grammar has no or/view patterns. | [S2](#source-s2), [S7](#source-s7), [S8](#source-s8) |
| [F04](../features/f04.md) | partial | Immutable lists and fixed-length vectors (at returns maybe when out of range); string/byte slices. The library index lists no map, set, deque or sort module; third-party packages unreviewed. | [S2](#source-s2), [S9](#source-s9), [S13](#source-s13) |
| [F05](../features/f05.md) | partial | String/character primitives; complete Unicode/regex unreviewed. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | Integers and numeric primitives; full precision/vector family unreviewed. | [S1](#source-s1) |
| [F07](../features/f07.md) | language | Closures, fn lambdas, trailing lambdas and underscore eta-expansion (v3.2.0). Local var cannot escape through a function expression (type error); heap refs carry st<h> effects. | [S1](#source-s1), [S2](#source-s2) |
| [F08](../features/f08.md) | partial | Yield handlers and lazy constructors. | [S1](#source-s1) |
| [F09](../features/f09.md) | partial | Named/optional arguments and trailing lambdas. | [S2](#source-s2) |
| [F10](../features/f10.md) | partial | Abstract data/modules; class construction not the model. | [S1](#source-s1) |
| [F11](../features/f11.md) | partial | Dot notation is function application, not virtual methods. | [S2](#source-s2) |
| [F12](../features/f12.md) | partial | Static overloading of qualified names plus compiler-resolved implicit parameters (e.g. ?cmp, ?(==)) that must have unique solutions; `interface` is still a future reserved word. | [S1](#source-s1), [S7](#source-s7), [S10](#source-s10) |
| [F13](../features/f13.md) | partial | Handlers support dynamic operations; plugin lifecycle unreviewed. | [S4](#source-s4) |
| [F14](../features/f14.md) | absent | Inspected core grammar has no class inheritance; functional composition is distinct. | [S1](#source-s1) |
| [F15](../features/f15.md) | language | Parametric and effect polymorphism. | [S2](#source-s2), [S6](#source-s6) |
| [F16](../features/f16.md) | partial | ADTs/options encode alternatives; structural row records unreviewed. | [S2](#source-s2) |
| [F17](../features/f17.md) | partial | Kinds and scoped heap/effect parameters; dependent proofs not established. | [S1](#source-s1) |
| [F18](../features/f18.md) | language | Modules, imports and public/abstract declarations. | [S1](#source-s1) |
| [F19](../features/f19.md) | partial | Compiler ownership/borrowing optimizations; not Rust-style surface borrowing. | [S5](#source-s5) |
| [F20](../features/f20.md) | partial | Handler finalization and reference-count release; foreign resource contracts remain separate. | [S4](#source-s4), [S5](#source-s5) |
| [F21](../features/f21.md) | partial | Precise RC/reuse; historical mutable cycles require special care. | [S5](#source-s5) |
| [F22](../features/f22.md) | partial | Extern C/JS bindings; atomics/freestanding contract unreviewed. | [S1](#source-s1), [S3](#source-s3) |
| [F23](../features/f23.md) | language | Typed exn effect with handlers; error<a> = result<a,exception> with try/untry conversion. | [S3](#source-s3), [S4](#source-s4), [S8](#source-s8) |
| [F24](../features/f24.md) | language | Inferred row effects (<l\|e>) and handlers; named handlers give first-class handler names kept from escaping by rank-2 typing. Book sections on linear and named/scoped handlers are TODO. Effect labels alone are not security capabilities. | [S2](#source-s2), [S3](#source-s3), [S6](#source-s6), [S11](#source-s11) |
| [F25](../features/f25.md) | partial | v3.2.8 adds an initial std/async module (index lists std/async, async, channel, interleave, os/file); lifecycle/cancellation guarantees not audited. | [S1](#source-s1), [S9](#source-s9) |
| [F26](../features/f26.md) | partial | Parallel tasks noted; full synchronization safety unreviewed. | [S1](#source-s1) |
| [F27](../features/f27.md) | unknown | No inspected supervision/distributed recovery facility. | unverified |
| [F28](../features/f28.md) | partial | Compiler specializes functions; general user macros unreviewed. | [S1](#source-s1) |
| [F29](../features/f29.md) | partial | Evidence/context internals exist; general safe reflection unreviewed. | [S4](#source-s4) |
| [F30](../features/f30.md) | partial | Core IO/filesystem/network effect subdivisions; full libraries not audited. | [S3](#source-s3) |
| [F31](../features/f31.md) | partial | Modules/build support; book explicitly identifies package management as immature. | [S1](#source-s1) |
| [F32](../features/f32.md) | tooling | Language service, hover/inlay information and generated documentation. | [S1](#source-s1) |
| [F33](../features/f33.md) | partial | C and JavaScript code generation; all-platform parity unqualified. | [S1](#source-s1) |
| [F34](../features/f34.md) | partial | Typed effects expose obligations; no demonstrated AI-native repair advantage. | [S3](#source-s3), [S6](#source-s6) |

## Source S1

[Koka language book](https://koka-lang.github.io/koka/doc/book.html)

Inspected: Design minimum-general mechanisms; matching, modules/grammar, handlers, externs and current research/library maturity notes.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Koka tour source](https://github.com/koka-lang/koka/blob/dev/doc/spec/tour.kk.md)

Inspected: Functions, dot notation, named/optional arguments and polymorphic data.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Core effect declarations](https://koka-lang.github.io/koka/doc/std_core-source.html)

Inspected: Core effect aliases, exception/divergence, IO subdivisions and extern declarations.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Handler implementation API](https://koka-lang.github.io/koka/doc/std_core_hnd.html)

Inspected: Evidence-passing implementation, contexts, tail/control clauses and finalization.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Perceus reference counting report](https://www.microsoft.com/en-us/research/wp-content/uploads/2020/11/perceus-tr-v1.pdf)

Inspected: Reuse/reference-count insertion, precise reclamation and mutable-cycle limitation in section 2.7.

Limits: Historical implementation theorem has model assumptions; no current benchmark or current cycle-collector claim.

## Source S6

[Koka row-polymorphic effect typing](https://arxiv.org/abs/1406.2061)

Inspected: Author abstract: inferred row effects, duplicate labels, state and exception reasoning.

Limits: Abstract-level historical design context, not full proof audit.

## Source S7

[Koka specification grammar (dev branch)](https://github.com/koka-lang/koka/blob/dev/doc/spec/spec.kk.md)

Inspected: 2026-10-12: reserved-word list (interface/break/continue/unsafe marked future reserved), match rules with optional `|` guard, pattern productions, struct/type/effect declarations including `named` and `linear` effect modifiers, `with` statements.

Limits: Grammar source on the development branch; no parser run; semantics of named/linear effects are not given by the grammar.

## Source S8

[Koka std/core/exn API](https://koka-lang.github.io/koka/doc/std_core_exn.html)

Inspected: 2026-10-12: exn effect, exception struct (message + open exception-info), ExnPattern/error-pattern used for pattern-match failure, throw/try/untry, error<a> = result<a,exception>, on-exit, prepend.

Limits: Generated API documentation; no execution.

## Source S9

[Koka library index](https://koka-lang.github.io/koka/doc/toc.html)

Inspected: 2026-10-12: complete list of documented library modules (std/core, std/async/*, std/num/*, std/os/*, std/text/*, std/time/*); no map, set, deque or sort module is listed.

Limits: Lists the shipped documented library only; third-party packages not surveyed.

## Source S10

[Syntactic Implicit Parameters with Static Overloading (PLDI 2026)](https://pldi26.sigplan.org/details/pldi-2026-papers/93/Syntactic-Implicit-Parameters-with-Static-Overloading)

Inspected: 2026-10-12: abstract (Leijen, Whiting): syntactic implicit parameters plus static overloading, proved-coherent elaboration, sound and complete inference, fully implemented in Koka.

Limits: Abstract-level; proof and implementation not audited.

## Source S11

[First-class Named Effect Handlers (MSR-TR-2021-10, HOPE'21)](https://www.microsoft.com/en-us/research/publication/first-class-named-effect-handlers/)

Inspected: 2026-10-12: abstract (Xie, Cong, Leijen): handler names are first-class values bound by lambdas and kept from escaping by rank-2 polymorphism; implemented in Koka.

Limits: 2021 design paper; Koka v3.1.0 later redesigned named effect typing and the book's named-handler section is TODO, so current surface details are not established.

## Source S12

[Koka GitHub repository README](https://github.com/koka-lang/koka)

Inspected: 2026-10-12: 'Latest release: v3.2.3, 2026-03-17' and research-language/not-quite-production-ready statement; Releases sidebar v3.2.3 (Mar 18, 2026).

Limits: Repository landing page; release binaries not downloaded.

## Source S13

[Koka std/core/vector API](https://koka-lang.github.io/koka/doc/std_core_vector.html)

Inspected: 2026-10-12: vector(n, default), vector-init (effectful f), vector-init-total, at (maybe; Nothing when out of bounds), length, map/foreach/foreach-while, list conversion.

Limits: Generated API documentation (13 functions); no update/sort/slice API documented here; no execution.
