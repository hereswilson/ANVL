# CLU research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/clu.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: CLU reference semantics as shipped in Portable CLU 3.7 (2016), historical designer retrospective (1992), and compiler/debugger guide (1993, updated 2016); not a maintained modern platform. 2026-10-12 check: Portable CLU 3.7 README reconfirmed (Release 3.7, November 30, 2016; no longer actively maintained); reference-manual text (S2) and the designer history (via a course-archive copy) re-read for closures, iterators, exceptions and where clauses; no record cell changed; no execution.

[Source record](../records/clu.json)

## Design

CLU separates typed objects from variables, uses call-by-sharing, nominal representation-hiding clusters and constrained compile-time parameterization. Records/structs and variant/oneof distinguish mutable from immutable containers. Core types require equality except widening to any; force makes narrowing a runtime checked operation. Procedures have fixed positional arguments and explicit left-to-right evaluation; for/yield, while and early exits are specified, and tagcase requires exhaustive tags or an others arm [S2](#source-s2).

## Implementation

Portable CLU compiles to C and links a runtime/conservative collector; the 2016 release describes a Debian 8.6 64-bit port and explicitly says CLU is no longer actively maintained [S3](#source-s3), [S4](#source-s4). Separate type libraries enable incremental checking but spec only records interfaces, missing external interfaces prevent complete checking, and the example make workflow requires explicit interface-library regeneration. An interactive compiler, Emacs integration and instrumented source debugger exist; these are historical documented capabilities, not a successful contemporary build [S3](#source-s3).

## Strengths

Clusters expose a narrow abstraction boundary while allowing recursive types and private representation conversions. Where constraints state exactly which operations generic bodies may use. Mutable arrays versus immutable sequences and exhaustive union case analysis make important data contracts explicit. Declared typed exceptions and explicit resignal expose part of the failure boundary; a single-stack nested iterator model keeps traversal implementation small [S1](#source-s1), [S2](#source-s2).

## Tradeoffs

No captured closures in the historical design, nested-only iterators, implementation-dependent integer ranges and ASCII-oriented characters constrain modern reuse. Recursive type aliases are forbidden but recursive cluster types are allowed—these are not the same omission [S1](#source-s1), [S2](#source-s2). Any supports heterogeneous data but requires checked force; shared aliases remain a semantic responsibility. Streams need explicit cleanup and close may fail. General async/channel/distributed guarantees are not established. C/runtime boundaries and untyped debugger eval must not inherit a blanket safe-language claim [S2](#source-s2), [S3](#source-s3).

## Worked boundary

A client can compare unequal-length streams with a cursor interface, but cannot independently advance two suspended nested-only CLU iterators without redesign/materialization [S1](#source-s1), [S2](#source-s2). Separately, changing a cluster interface while retaining an old type library is not proven safe by a successful spec pass; the guide requires library regeneration. Debugger restart resets own variables in a new process but cannot undo a file write, and debugger eval arguments are not typechecked [S3](#source-s3).

## Alternatives

Explicit pull cursors and higher-order callbacks are credible B3 alternatives to nested yield; an OCaml-style module signature is a B4 abstraction comparator, while explicit Result values preserve ANVL's accepted failure policy instead of adopting CLU's failure-string conversion. Content-addressed interface invalidation is a B9 tooling candidate rather than an argument for automatic language redesign.

## ANVL implications

B3/F02/F08 compares traversal composition and cleanup; B4/F10/F12/F18 preserves public identities and representation hiding. B6/F23/F24 keeps declared failures distinct from authority and unchecked documentation. B8/F32/F34 and B9/F31 require independently validated interface invalidation and a separate unsafe/debugger boundary. No existing ANVL semantics or status changes follow from this historical comparison.

## Experiment

Freeze unequal-length two-stream comparison, early stop, producer failure and consumer exception; an independent consumed-element and release trace rejects extra work/leaks before code-size or repair measurements. For B9 mutate an exported signature while holding an old interface artifact, then require a clean rebuild oracle to agree with incremental checking. For B8 inject a well-typed but behaviorally wrong implementation so interface context cannot earn correctness credit by itself.

## AI native considerations

Typed operation inventories could reduce context ambiguity, but spec files omit behavioral laws and may be stale [S2](#source-s2), [S3](#source-s3). Compare plain source/compiler feedback with generated interface context on the same frozen valid, ill-typed and behaviorally wrong clients; record context size, successful repair and stale-artifact rejection independently. Historical tooling is not evidence of modern agent advantage.

## Open questions

Documentary review now spans reference core, libraries, compiler/build and debugger after recovering primary maintainer text; the earlier inaccessible/misidentified PDF pointer is not retained as evidence. Remaining bounded gaps are detailed user FFI/atomics, synchronization libraries, all individual standard-library operations and present platform compatibility. Contemporary performance, collector behavior and all proposed ANVL trials are unexecuted; this does not negate the documented historical scope [S2](#source-s2), [S3](#source-s3), [S4](#source-s4).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Typed bindings, arithmetic, conditionals and procedures; argument expressions evaluate left to right. | [S2](#source-s2) |
| [F02](../features/f02.md) | language | While, for, break, continue, return and yielding iterators have explicit control rules. | [S2](#source-s2) |
| [F03](../features/f03.md) | partial | Mutable records/variants, immutable structs/oneof and exhaustive tagcase with required others for omitted tags; multi-results rather than a general tuple-pattern system. | [S2](#source-s2) |
| [F04](../features/f04.md) | partial | Dynamically growing/shrinking homogeneous arrays with variable low bounds and immutable sequences; maps/sets not reviewed. | [S2](#source-s2) |
| [F05](../features/f05.md) | partial | Immutable strings, character conversion, substring/search/iteration and text/image streams; historical characters are 128–512 values, not Unicode semantics. | [S2](#source-s2) |
| [F06](../features/f06.md) | partial | Bounded implementation-defined int and approximate real with overflow/underflow signaling; no bigint/decimal/SIMD claim. | [S2](#source-s2) |
| [F07](../features/f07.md) | partial | Procedure/iterator values and typed higher-order arguments; captured lexical closures absent in the designer's account. | [S1](#source-s1), [S2](#source-s2) |
| [F08](../features/f08.md) | partial | Yielding iterators suspend/resume only through for; nested traversal is not a freely resumable pull generator. | [S1](#source-s1), [S2](#source-s2) |
| [F09](../features/f09.md) | partial | Fixed positional argument lists and named record constructors; call grammar provides no default/named/variadic parameter mechanism. | [S2](#source-s2) |
| [F10](../features/f10.md) | language | Nominal clusters expose operations while hiding representation and private helper routines; explicit up/down are cluster-local. | [S2](#source-s2) |
| [F11](../features/f11.md) | partial | Type-associated operations and fetch/get/set syntactic protocols support index/property notation; no claim of open extension methods. | [S2](#source-s2) |
| [F12](../features/f12.md) | language | Type/value parameters with where operation constraints; a routine may require stronger constraints than its containing cluster. | [S2](#source-s2) |
| [F13](../features/f13.md) | partial | Procedure values and heterogeneous any with checked force[T]; not a class-vtable/plugin lifecycle system. | [S2](#source-s2) |
| [F14](../features/f14.md) | absent | Reference core has clusters and exact-type-or-any inclusion, not class inheritance/subtype overriding; runtime/library delegation is not inventoried. | [S2](#source-s2) |
| [F15](../features/f15.md) | partial | Compile-time type/value parameter instantiation with explicit constraints; no global inference or performance-specialization guarantee. | [S2](#source-s2) |
| [F16](../features/f16.md) | partial | Structurally specified records/structs/unions, tagcase narrowing and top type any; no implicit conversions or width subtyping. | [S2](#source-s2) |
| [F17](../features/f17.md) | partial | Compile-time type sets/where relations constrain available operations; dependent proofs, associated-type families and GADTs not established. | [S2](#source-s2) |
| [F18](../features/f18.md) | language | Public cluster operations/private representation plus separately collected interface type libraries and compilation environments. | [S2](#source-s2), [S3](#source-s3) |
| [F19](../features/f19.md) | partial | Call-by-sharing objects and assignment of references, with immutable/mutable collection distinctions; no affine ownership or borrow checker. | [S1](#source-s1), [S2](#source-s2) |
| [F20](../features/f20.md) | partial | Explicit stream close/abort and exception handlers; close can fail on buffered writes, abort can discard them. No universal automatic cleanup construct in core grammar. | [S2](#source-s2) |
| [F21](../features/f21.md) | partial | Shared mutable objects and conservative GC in Portable CLU; pause/retention/cycle behavior not measured. | [S1](#source-s1), [S2](#source-s2), [S4](#source-s4) |
| [F22](../features/f22.md) | partial | Portable CLU emits C and links its runtime/collector; user-facing safe FFI, atomics/layout and freestanding guarantees are not established. | [S3](#source-s3), [S4](#source-s4) |
| [F23](../features/f23.md) | language | Declared typed signals, terminating handlers and resignal; undeclared/unhandled non-failure exceptions become failure strings rather than silently joining signatures. | [S2](#source-s2) |
| [F24](../features/f24.md) | partial | Signals and where requirements are checked interface constraints; documentation's modifies/effects prose is not a general checked authority/effect system. | [S2](#source-s2), [S3](#source-s3) |
| [F25](../features/f25.md) | absent | Reference core's for/yield is synchronous nested control, not async tasks or cancellation; pthread linkage alone establishes no language facility. | [S2](#source-s2), [S3](#source-s3) |
| [F26](../features/f26.md) | unknown | No reviewed language synchronization/channel/actor facility; linking pthread does not establish one. | unverified |
| [F27](../features/f27.md) | partial | Debugger restart creates a new process and reinitializes own variables; no durable distributed recovery, supervision or external-effect rollback guarantee. | [S3](#source-s3) |
| [F28](../features/f28.md) | partial | Equates and restricted compile-time constant evaluation/parameterization; exceptions in constant evaluation reject the program. No general syntax macro system in reference grammar. | [S2](#source-s2) |
| [F29](../features/f29.md) | partial | Runtime checked force from any and debugger object inspection/evaluation; not unrestricted safe reflective mutation. | [S2](#source-s2), [S3](#source-s3) |
| [F30](../features/f30.md) | partial | Standard file names, text/image streams, terminal/string I/O, working-directory/file operations and calendar time; network/database/crypto not inventoried. | [S2](#source-s2) |
| [F31](../features/f31.md) | partial | Type libraries and make-driven incremental compilation, not a reviewed package registry/solver; interface changes need explicit library regeneration. | [S3](#source-s3) |
| [F32](../features/f32.md) | tooling | Compiler checking, interactive command interface, Emacs completion/help/indenting and source debugger; debugger eval bypasses argument typechecking. | [S3](#source-s3) |
| [F33](../features/f33.md) | partial | C compilation/native linking with historical Linux 64-bit port; present target/embedding compatibility unqualified. | [S3](#source-s3), [S4](#source-s4) |
| [F34](../features/f34.md) | unknown | Inspectable interface libraries suggest ANVL context experiments, but no direct AI tool or measured agent benefit in these sources. | unverified |

## Source S1

[A History of CLU](https://publications.csail.mit.edu/lcs/pubs/pdf/MIT-LCS-TR-561.pdf)

Inspected: Clusters, parameterization, sharing, exceptions, iterators, compiler/library experience and retrospective omissions.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[CLU reference manual in Portable CLU Emacs documentation](https://raw.githubusercontent.com/npe9/pclu/master/emacs/CLU-DOC)

Inspected: Complete grammar; lexical/type/scoping/equate/assignment/invocation sections; procedures, iterators, clusters, parameters and own variables; tagcase, exception/resignal; scalar/collection/any type overviews; I/O overview, stream close and abort. Primary reference text recovered after institutional PDF extraction failed.

Limits: Historical implementation-distributed manual; not every individual library operation reviewed and no compiler execution.

## Source S3

[CLU User's Guide](https://raw.githubusercontent.com/npe9/pclu/master/doc/pclu.tex)

Inspected: Compiler type libraries, spec/check/compile/merge, C compilation and small/multimodule makefiles including invalidation limitations; Emacs facilities; debugger commands, new-process restart, unsafe eval and interrupt/cyclic-printing limitations.

Limits: 1993 guide updated November 2016; examples/documented limitations, not a verified modern build.

## Source S4

[Portable CLU 3.7 release README](https://raw.githubusercontent.com/npe9/pclu/master/README)

Inspected: Release date, Linux 64-bit/Debian 8.6 port, no-longer-maintained statement, reference provenance and conservative collector acknowledgments.

Limits: Historical platform/maintenance scope; current compatibility, security and collector performance untested.
