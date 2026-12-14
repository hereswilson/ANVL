# Austral research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/austral.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-12-14 UTC. Scope: Austral language design and tutorial plus selected OCaml bootstrap, embedded C runtime and Standard library at austral/austral 0962d2a8a5d77f7daacd7f696819520733f4897d (2025-07-28). This is a pinned source comparison, not a release, execution or conformance audit. Follow up on compiler, library or contract changes.

[Source record](../records/austral.json)

## Design

Make ownership obligations visible with linear data, scoped borrowing and opaque module interfaces rather than implicit destruction. The design seeks a small specification even at the cost of explicit plumbing [S1](#source-s1), [S2](#source-s2), [S9](#source-s9).

## Implementation

The OCaml pipeline checks typed branches and returns, then specializes generic code and emits C. Linear consumption is a compile-time condition; it does not inspect an unsafe implementation of an allocator or validate the host [S7](#source-s7), [S10](#source-s10), [S11](#source-s11), [S15](#source-s15), [S20](#source-s20), [S21](#source-s21).

## Strengths

Failure can preserve ownership: makeBox returns the input on allocation failure. Exchange operations also return the old element. This is stronger than an error code plus an informal convention about the input [S18](#source-s18), [S19](#source-s19).

## Tradeoffs

Explicit consumption adds branch and loop obligations. Consuming map can keep old and new storage live together; in-place mapping needs exclusive access. Specialization plus C compilation without separate compilation can add build time and text size. Costs are inferred, not measured [S3](#source-s3), [S7](#source-s7), [S11](#source-s11), [S20](#source-s20).

## Worked boundary

An entry point with no root token can still call pervasive print. Terminal API token release consumes an empty record; it does not prove an OS handle was closed. Review the actual authority and cleanup boundary, not just the signatures [S3](#source-s3), [S12](#source-s12), [S13](#source-s13), [S14](#source-s14), [S15](#source-s15), [S16](#source-s16), [S17](#source-s17), [S27](#source-s27), [S29](#source-s29).

## Alternatives

Compare an explicit ownership-returning result with retaining caller ownership until a transfer succeeds. Prefer scoped borrowing for temporary access and ANVL host authorization for effects. Do not generalize mandatory consumption to every affine value [S1](#source-s1), [S7](#source-s7), [S18](#source-s18).

## ANVL implications

F04/F17/F19/F20/F23: B2/B4/B5/B6, failed transfers and resource traces. F24/F30: B7 host denials across alternate APIs. F32/F34: B8 repair quality. Reuse existing consumer tests; see research/languages/austral.md [S7](#source-s7), [S17](#source-s17), [S18](#source-s18), [S25](#source-s25).

## Experiment

When a fallible ownership transfer is proposed, label an input A. Success delivers A only to the recipient; recoverable refusal preserves A only for the caller. Check release exactly once, deliberately return B or duplicate A and require failure. Compare peak bytes, allocations, time and repair cost. Stop on any mismatch or no advantage over the simpler baseline [S18](#source-s18), [S20](#source-s20), [S28](#source-s28).

## AI native considerations

Test whether reporting an unreleased owner and divergent branch improves correct edits versus the existing diagnostic. Reject blanket disposal, lost values and grant widening. The JSON renderer demonstrates structure, not a stable repair protocol or agent benefit [S7](#source-s7), [S25](#source-s25), [S26](#source-s26).

## Open questions

Check the exact compiler before relying on loop reassignment beyond the published rule. Revisit on changes to ownership checks, allocation failure, rootless I/O, native wrappers or packaging. Concurrency, durable recovery, cross-target behavior and agent gains are not established [S1](#source-s1), [S3](#source-s3), [S7](#source-s7), [S12](#source-s12), [S20](#source-s20), [S24](#source-s24), [S34](#source-s34).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Explicitly typed let/var, assignment, statement and expression conditionals. Local environment checks prevent active-name reuse; a recursive Fibonacci example is provided. | [S3](#source-s3), [S4](#source-s4), [S5](#source-s5), [S33](#source-s33) |
| [F02](../features/f02.md) | language | While and counted for are statements. The C backend uses an inclusive end. Check wraparound at a maximal end separately. No break/continue production in this grammar. | [S4](#source-s4), [S30](#source-s30), [S31](#source-s31) |
| [F03](../features/f03.md) | language | Named record slots, payload or nullary union cases, destructuring and case coverage by variant names. Tuples are library records rather than built-in syntax. | [S4](#source-s4), [S5](#source-s5), [S13](#source-s13), [S23](#source-s23) |
| [F04](../features/f04.md) | library | Standard.Buffer offers dynamic storage, indexed operations, spans, shifts and maps. Inserting at the front shifts the suffix; no constant-time deque claim. | [S19](#source-s19), [S20](#source-s20), [S21](#source-s21), [S35](#source-s35) |
| [F05](../features/f05.md) | library | Standard.String owns heap bytes and exposes indexed bytes and spans. It does not establish a Unicode text invariant or a regex library. | [S22](#source-s22) |
| [F06](../features/f06.md) | language | Typed integers and binary floats. Built-in classes distinguish trapping and modular arithmetic. The inspected Int8 trapping division checks zero and MIN/-1; C lowering matters. | [S13](#source-s13), [S14](#source-s14), [S24](#source-s24) |
| [F07](../features/f07.md) | language | Typed function pointers and calls; the library passes Fn[T,U] to map. Do not equate a pointer with a capturing closure. | [S6](#source-s6), [S19](#source-s19), [S31](#source-s31) |
| [F08](../features/f08.md) | library | Buffer.map consumes its input and builds another buffer; inPlaceMap updates a borrowed one. Both traverse eagerly, not as a lazy generator. | [S19](#source-s19), [S20](#source-s20), [S35](#source-s35) |
| [F09](../features/f09.md) | language | Named or positional argument lists; named slots for nonempty record/union construction, positional arguments only on function-pointer calls. | [S4](#source-s4), [S6](#source-s6) |
| [F10](../features/f10.md) | language | Opaque interface declarations can hide a concrete representation. Generic Box stores a pointer privately and exposes consuming or borrowed operations. | [S6](#source-s6), [S9](#source-s9), [S18](#source-s18) |
| [F11](../features/f11.md) | partial | Typeclass methods dispatch on a type parameter through function-style calls. This is not evidence for receiver-dot syntax, object properties or arbitrary overloading. | [S2](#source-s2), [S4](#source-s4), [S6](#source-s6), [S11](#source-s11), [S13](#source-s13) |
| [F12](../features/f12.md) | language | Typeclass constraints, explicit instances, overlap and orphan checks. Locality rules treat primitive types differently from named types. | [S1](#source-s1), [S6](#source-s6), [S8](#source-s8), [S13](#source-s13) |
| [F13](../features/f13.md) | partial | Indirect calls through function pointers are available; typeclass calls with variable dispatch types can resolve at specialization, not necessarily through runtime dictionaries. No plugin ABI established. | [S6](#source-s6), [S11](#source-s11), [S31](#source-s31) |
| [F14](../features/f14.md) | absent | No class or implementation-inheritance production in this grammar. The feature list excludes subtyping; nested records are not subclassing. | [S2](#source-s2), [S4](#source-s4) |
| [F15](../features/f15.md) | language | Parameterized functions and data types with universe and typeclass constraints. Arguments can determine a result; return-only parameters may need a type assertion. Specialization is explicit in the compiler. | [S4](#source-s4), [S6](#source-s6), [S11](#source-s11), [S32](#source-s32) |
| [F16](../features/f16.md) | partial | Named union types and branch payload bindings. Raw nullable Address passes through nullCheck to Option[Pointer]. Neither structural unions nor unrestricted flow typing follows. | [S5](#source-s5), [S13](#source-s13), [S18](#source-s18), [S21](#source-s21) |
| [F17](../features/f17.md) | language | Free, Linear and Type constraints distinguish copying and consumption; regions constrain references. This is a use discipline, not a proof of arbitrary contracts. | [S1](#source-s1), [S7](#source-s7), [S13](#source-s13) |
| [F18](../features/f18.md) | language | Interface/body files, selected imports and local nicknames. Body-only inputs also exist. Separate compilation is explicitly not supported by this bootstrap. | [S3](#source-s3), [S4](#source-s4), [S9](#source-s9), [S10](#source-s10) |
| [F19](../features/f19.md) | language | The checker tracks borrows, consumption and branch consistency. Its loop accounting distinguishes consumption followed by reassignment; use the pinned compiler before relying on behavior beyond the spec. | [S1](#source-s1), [S5](#source-s5), [S7](#source-s7) |
| [F20](../features/f20.md) | partial | Explicit unbox, destruction and surrender on ordinary paths; no implicit destructors. The C abort path exits rather than running user cleanup. Consuming a token need not close a descriptor. | [S2](#source-s2), [S7](#source-s7), [S15](#source-s15), [S17](#source-s17), [S18](#source-s18), [S20](#source-s20) |
| [F21](../features/f21.md) | absent | No automatic GC under this design; explicit box and buffer storage management. Library-level shared ownership or cycle handling not ruled out. | [S2](#source-s2), [S18](#source-s18), [S20](#source-s20) |
| [F22](../features/f22.md) | language | Unsafe-module boundary for foreign operations, embedded C, raw addresses and pointer primitives. Export wrapper rejects references, spans and named types. Not a verified layout or callback contract. | [S1](#source-s1), [S17](#source-s17), [S21](#source-s21), [S24](#source-s24) |
| [F23](../features/f23.md) | library | Built-in Option and Either for normal alternatives. Box failure returns the original value. Buffer growth can abort; abort is not a catchable exception. | [S2](#source-s2), [S13](#source-s13), [S15](#source-s15), [S18](#source-s18), [S20](#source-s20), [S28](#source-s28) |
| [F24](../features/f24.md) | partial | Root and terminal types make some authority explicit. The compiler also admits zero-argument entry and imports printing and argument access without a root. Do not infer universal mediation. | [S10](#source-s10), [S12](#source-s12), [S13](#source-s13), [S14](#source-s14), [S16](#source-s16), [S17](#source-s17), [S27](#source-s27), [S29](#source-s29) |
| [F25](../features/f25.md) | absent | The design excludes first-class async. No inference about scheduling, cancellation or third-party libraries beyond that exclusion. | [S2](#source-s2), [S4](#source-s4) |
| [F26](../features/f26.md) | unknown | The reviewed grammar and standard build list do not establish a thread, channel or actor model. Linear use alone does not establish race freedom. | [S4](#source-s4), [S7](#source-s7), [S34](#source-s34) |
| [F27](../features/f27.md) | unknown | Abort and value-level errors are documented, not a restart, durable replay or state migration protocol. External supervision unexamined. | [S15](#source-s15), [S28](#source-s28), [S34](#source-s34) |
| [F28](../features/f28.md) | partial | The compiler validates constant expression forms, including conditional expressions and sizeof. This is not general compile-time function execution. Macros are explicitly excluded. | [S2](#source-s2), [S5](#source-s5) |
| [F29](../features/f29.md) | partial | Specific compiler pragmas for unsafe and foreign operations, not general user annotation metadata. The design excludes reflection. | [S1](#source-s1), [S2](#source-s2), [S4](#source-s4), [S17](#source-s17) |
| [F30](../features/f30.md) | library | Standard.IO.Terminal uses C byte streams; built-ins expose argument count and indexed access. Filesystem and network illustrations in the design do not establish shipped services. | [S1](#source-s1), [S13](#source-s13), [S15](#source-s15), [S16](#source-s16), [S17](#source-s17), [S34](#source-s34) |
| [F31](../features/f31.md) | partial | Explicit module paths and order plus a Make-based library build. The compiler project lists a package manager as future work. OCaml build dependencies are not an Austral resolver. | [S3](#source-s3), [S10](#source-s10), [S34](#source-s34) |
| [F32](../features/f32.md) | tooling | Typecheck-only mode, JSON error rendering with optional locations, and a script combining unit, end-to-end, example and library tests. No stable machine-edit contract established. | [S3](#source-s3), [S25](#source-s25), [S26](#source-s26) |
| [F33](../features/f33.md) | tooling | OCaml compiler emits C and uses a host C toolchain. Restricted export wrappers are distinct from arbitrary embedding or reproducible cross-compilation. | [S3](#source-s3), [S10](#source-s10), [S15](#source-s15), [S24](#source-s24), [S31](#source-s31) |
| [F34](../features/f34.md) | unknown | Structured errors and lexical ownership state are promising repair inputs, but no agent-specific permission split, freshness guarantee or measured repair outcomes established. | [S7](#source-s7), [S25](#source-s25), [S26](#source-s26) |

## Source S1

[Language specification](https://austral-lang.org/spec/spec.html)

Inspected: Design rationale; linear use across paths; scoped borrows; type universes; instance uniqueness; unsafe modules and capability goals.

Limits: Rolling document. Its conservative loop rule differs from the pinned checker's reassignment accounting.

## Source S2

[Features and anti-features](https://austral-lang.org/features)

Inspected: Explicit exclusions include implicit conversions, destructors, GC, exceptions, subtyping, reflection, macros, shadowing and first-class async.

Limits: Design statements, not a proof of implementation behavior or of zero runtime cost.

## Source S3

[Compiler build and status](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/README.md)

Inspected: OCaml bootstrap, module inputs, typecheck or generate C, C build flags, no separate compilation, package manager planned. Fibonacci example prints without a capability parameter.

Limits: Project description and instructions, not independent compatibility or performance data.

## Source S4

[Parser grammar](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/Parser.mly)

Inspected: Module forms, local and destructuring declarations, assignments, statement alternatives, expression forms, positional versus named arguments, typeclass signatures and pragmas.

Limits: Syntax only, not successful type checking or code generation.

## Source S5

[Statement typing pass](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/TypingPass.ml)

Inspected: Checks lvalues, immutable locals, borrow modes, case constructor coverage and constant expression forms.

Limits: A case-name set check is not evidence for duplicate-arm diagnostics or arbitrary pattern coverage.

## Source S6

[Expression checker](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/TypeCheckExpr.ml)

Inspected: Matches arguments against parameter types, handles return-only type variables, resolves calls including method and constructor cases; pointer calls reject named arguments. Field access checks visibility and source module.

Limits: Not checked on polymorphic recursion or all ambiguous instances.

## Source S7

[Linearity checker](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/LinearityCheck.ml)

Inspected: Tracks consumption, read/write borrows, branch table agreement, pending outer variables in loops and unconsumed owners at return. Write references and mutable spans have exceptions.

Limits: Inspection of selected checks, not proof of soundness, nontermination behavior or physical cleanup.

## Source S8

[Instance validation](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/TypeClasses.ml)

Inspected: Shape and local overlap checks; rejects foreign class plus foreign named type. Primitive and pointer types are treated specially by locality checks.

Limits: These local checks are not a general coherence proof across builds.

## Source S9

[Interface and body combination](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/CombiningPass.ml)

Inspected: Interface declarations and body definitions combine into public, private or opaque declarations.

Limits: A visibility boundary is not a binary compatibility boundary.

## Source S10

[Compiler pipeline](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/Compiler.ml)

Inspected: Adds pervasive imports, checks returns, types and linearity, monomorphizes, emits C and appends export wrappers.

Limits: Only the inspected bootstrap pipeline; no measured build cost.

## Source S11

[Monomorphization](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/Monomorphize.ml)

Inspected: Adds or reuses specializations for records, unions, functions and instance methods; continues instance resolution after substitution.

Limits: Sharing, binary bloat and cross-unit reuse not measured.

## Source S12

[Program entry](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/Entrypoint.ml)

Inspected: Allows no parameters or a root-capability parameter with ExitCode result; generated entry stores process arguments.

Limits: Not an OS security boundary.

## Source S13

[Built-in declarations](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/builtin/Pervasive.aui)

Inspected: Option, Either, ExitCode, root token, span operations, argument queries, printing, arithmetic classes and typed numeric conversions.

Limits: Built-in library; a declared instance is not a tested arithmetic guarantee.

## Source S14

[Built-in operations](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/builtin/Pervasive.aum)

Inspected: Surrender consumes the root; CLI and printing use embedded calls. Int8 trapping arithmetic checks overflow, division by zero and MIN/-1. Modular arithmetic uses C expressions.

Limits: Selected implementations only; integer promotion and C flags matter. Not a cross-target audit.

## Source S15

[Generated program's C support](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/prelude.c)

Inspected: Abort exits via _Exit; argument storage and bounded access; span indexing checks index and offset; allocation wrappers call C.

Limits: Hosted runtime details, not portable or freestanding qualification.

## Source S16

[Standard.IO interface](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/standard/src/IO/IO.aui)

Inspected: Terminal acquired by mutable root borrow, released by consuming it. Generic byte input/output stream operations.

Limits: Describes one library path, not coverage of every possible host operation.

## Source S17

[Terminal implementation](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/standard/src/IO/Terminal.aum)

Inspected: Linear stream tokens acquired from a mutable terminal borrow; release destructures a token. Byte operations cross C bindings in an unsafe module.

Limits: Release does not itself close an OS handle. Neither uniqueness of the underlying stream nor robust write error reporting follows.

## Source S18

[Box lifecycle](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/standard/src/Box.aum)

Inspected: makeBox checks allocation and returns either a populated box or the original value. unbox releases storage; boxSwap returns the displaced value.

Limits: The unsafe implementation is trusted. No allocator failures were injected.

## Source S19

[Buffer public interface](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/standard/src/Buffer.aui)

Inspected: Linear generic buffer, copied or exchanged elements, both-end operations, maps, spans and explicit destruction.

Limits: Read API constraints separately from implementation costs.

## Source S20

[Buffer implementation](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/standard/src/Buffer.aum)

Inspected: Capacity doubling, tail shifts, position checks, destructive versus in-place mapping, empty-only destruction and aborting growth failure.

Limits: Source-level cost and failure paths only. No claim about safe reallocation, alias handling or actual performance.

## Source S21

[Memory primitives](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/builtin/Memory.aum)

Inspected: Raw resizing uses the C prelude; span length includes both endpoints. Explicit memory movement, casts and pointer arithmetic.

Limits: Unsafe implementation primitives, not an allocator proof.

## Source S22

[Standard.String](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/standard/src/String.aui)

Inspected: Linear heap byte string, explicit destruction, byte mutation and span operations.

Limits: No encoding, scalar, normalization or grapheme guarantee inferred.

## Source S23

[Tuple module](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/standard/src/Tuples.aui)

Inspected: Generic record forms for fixed arities from two through six.

Limits: Not native tuple syntax or variadic tuples.

## Source S24

[C export wrappers](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/ExportInstantiation.ml)

Inspected: Generates wrappers, translating selected scalar types, addresses and function pointers; rejects named types, spans and references.

Limits: No independent ABI or callback lifetime qualification.

## Source S25

[Diagnostic representation](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/Error.ml)

Inspected: Linearity category, contextual text, optional source spans and context, JSON rendering.

Limits: No stable repair identity, transactional edit or agent productivity evidence.

## Source S26

[Project test driver](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/run-tests.sh)

Inspected: Runs OCaml tests, end-to-end runner, examples and standard-library suite.

Limits: Project workflow only; no tests of the comparator were run here.

## Source S27

[Capability tutorial](https://austral-lang.org/tutorial/capability-based-security)

Inspected: Explains delegation, opaque linear capabilities and a root-bearing entry point.

Limits: The intended authority model is broader than the enforcement verified here.

## Source S28

[Failure model](https://austral-lang.org/tutorial/errors)

Inspected: Contrasts normal failure as a returned alternative with abort on programmer error. Recommends value-level allocation failure.

Limits: Not all library allocation sites follow that recommendation.

## Source S29

[Pervasive imports](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/BuiltIn.ml)

Inspected: Automatic import list includes print, printLn, argumentCount and nthArgument.

Limits: Use with the actual signatures and entrypoint; names alone do not establish authority.

## Source S30

[C rendering](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/CRenderer.ml)

Inspected: The counted loop compares against an inclusive upper bound; emits C Boolean operators.

Limits: Does not establish behavior at the maximum index or all source evaluation orders.

## Source S31

[C generator](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/CodeGen.ml)

Inspected: Direct translation of function pointers and calls, unions, record construction, for loops and control flow.

Limits: No closure environment or dynamic-plugin behavior established.

## Source S32

[Generic arguments and result context](https://austral-lang.org/tutorial/generic-functions)

Inspected: Explains why an argument can determine a return type but a return-only type parameter may require an annotation.

Limits: A narrow inference mechanism, not general omitted signatures.

## Source S33

[Lexical environment](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/LexEnv.ml)

Inspected: Local stack-like environment rejects push of an already present name.

Limits: Does not address all import collisions.

## Source S34

[Standard library build inputs](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/standard/Makefile)

Inspected: Lists explicit interface and body files including containers, strings, terminal and tests.

Limits: A build list cannot rule out additional third-party libraries.

## Source S35

[Upstream buffer tests](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/standard/test/Buffer.aum)

Inspected: Lifecycle, insert-front and insert-back, swaps, empty initialization and map examples.

Limits: Source review of upstream tests, not execution or evidence of forced failure coverage.
