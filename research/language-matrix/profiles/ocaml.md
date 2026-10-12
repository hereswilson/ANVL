# OCaml research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/ocaml.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: OCaml 5.4 manual; selected broad language and runtime chapters, not all packages. 2026-10-12 check: current release is OCaml 5.5.1 (2026-09-05); 5.5 adds module-dependent functions (F12 note updated); effects remain untyped with deep-handler syntax since 5.3; other cells unchanged; no execution.

[Source record](../records/ocaml.json)

## Design

Strict functional and imperative code coexists with modules and objects [S1](#source-s1), [S2](#source-s2), [S3](#source-s3). Module abstraction and object subtyping solve different composition problems. GADTs refine types locally and encode equality witnesses, but polymorphic recursive evaluators need annotations and refutation search deliberately avoids unbounded recursive splitting [S14](#source-s14). Byte strings and modular machine integers make representation choices explicit rather than silently promising Unicode character indexing or checked arithmetic [S12](#source-s12), [S13](#source-s13).

## Implementation

Domains share immutable values safely; mutable races need synchronization and the documented model supplies modular DRF-SC [S4](#source-s4). Effects use runtime-managed fiber stacks [S5](#source-s5). The C interface distinguishes bytecode/native arities, GC-root registration and runtime-lock ownership. Callback exceptions can bypass C cleanup unless the result-returning API is used; typed external declarations alone do not verify foreign code [S6](#source-s6). opam manages compiler/package environments, while Dune derives build/test/editor work from declarative project metadata [S7](#source-s7), [S8](#source-s8).

## Strengths

Signatures hide representation while exposing needed equalities; labels clarify APIs; object dispatch supports runtime variation [S1](#source-s1), [S2](#source-s2), [S3](#source-s3). GADT witnesses provide a safe typed-dynamic alternative to unsafe Obj casts [S14](#source-s14), [S16](#source-s16). PPX derivation reduces repeated code and Dune exposes test diffs and cache reexecution, useful comparators for B8/B9 evidence pipelines [S9](#source-s9), [S10](#source-s10), [S11](#source-s11).

## Tradeoffs

Hiding an element equality rejects a valid client; inheritance need not imply subtyping for binary methods [S2](#source-s2), [S3](#source-s3). Argument order is unspecified, so syntax cannot be copied independently of ANVL ordering [S1](#source-s1). Modular integers wrap and float-to-int out-of-range results are unspecified; byte-length is not Unicode length [S12](#source-s12), [S13](#source-s13). FFI code must not access OCaml data while its domain lock is released, and plain callback exceptions can skip foreign cleanup [S6](#source-s6). Dune's reproducibility checks warn probabilistically, not prove hermeticity, and auto-promoted output is not an independent oracle [S10](#source-s10), [S11](#source-s11).

## Worked boundary

Worked cases: a set signature hides its string element equality and rejects insertion; a money subtype with a money-only comparator cannot stand in for a comparator accepting any comparable [S2](#source-s2), [S3](#source-s3). An inverted producer abandoned halfway leaves continuation cleanup obligations [S5](#source-s5). A C callback that throws after acquiring a foreign resource needs caml_result-based cleanup before propagation; a released-lock C operation must copy inputs outside the OCaml heap [S6](#source-s6). Test changed API metadata against a clean build, not only cached success.

## Alternatives

Compare private records/free functions, module-style dictionaries and runtime providers on one API. Explicit pull state is the control for handler-based inversion.

## ANVL implications

B4 retains useful public identities; B3 preserves once-only written order; B5/B6 require cancellation and abandoned-continuation contracts before handlers. No new source mechanisms approved. B7/F20/F22 requires root, callback-exception and lock/authority boundary tests. B9/F31/F32 compares explicit environment pins plus clean-rebuild reconciliation; B6/F28 keeps generated code and its independent acceptance oracle separate.

## Experiment

Freeze valid/invalid two-provider clients and two-stream early-stop traces. Compare modules versus existing abstractions, then explicit cursor versus inversion; detect hidden type equality, duplicate resume and omitted cleanup before cost measurements. Add a foreign callback failure with a release counter and forced allocation between roots; record resource trace and invalid-root rejection independently. For B9 mutate a dependency/interface and nondeterministic build input, comparing cached and clean outputs without auto-promoting expected results.

## AI native considerations

Structured inferred interfaces can reduce ambiguous context, but open names, effects and subtype boundaries need explanations. B8 tests diagnosis and safe edits against ordinary source/compiler tools [S1](#source-s1), [S2](#source-s2), [S3](#source-s3).

## Open questions

Exact-version primary source recovered the C-interface timeout and closed the earlier package, text, numeric, GADT, PPX and tooling breadth gaps. Remaining bounded questions are full collector engineering, detailed third-party structured cancellation/distributed supervision, all standard-library operation costs and cross-target qualification. Documentary core/runtime/ecosystem review is complete for this stated scope; no implementation execution or universal language/AI superiority is claimed.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, operators, conditions and direct functions. | [S1](#source-s1) |
| [F02](../features/f02.md) | partial | While/for/recursive iteration; every early-exit mechanism not reviewed. | [S1](#source-s1) |
| [F03](../features/f03.md) | language | Records, variants, tuples and pattern matching. | [S1](#source-s1) |
| [F04](../features/f04.md) | partial | Arrays/lists plus exported Dynarray, Hashtbl, Map, Set, Queue and related standard modules; all individual collection complexity contracts not audited. | [S1](#source-s1), [S12](#source-s12) |
| [F05](../features/f05.md) | partial | Immutable byte strings with recommended UTF-8, mutable Bytes and formatting modules; code-point/grapheme operations are not implied by byte length/indexing. | [S12](#source-s12), [S13](#source-s13) |
| [F06](../features/f06.md) | partial | Machine-width modular int, IEEE binary64, exported Int32/Int64/Nativeint/Complex/Bigarray; arbitrary-precision/decimal/vector ecosystem not surveyed. | [S12](#source-s12) |
| [F07](../features/f07.md) | language | First-class curried functions and captures. | [S1](#source-s1) |
| [F08](../features/f08.md) | partial | Lazy expressions and Seq/handler inversion; no universal replayable generator guarantee. | [S1](#source-s1), [S5](#source-s5) |
| [F09](../features/f09.md) | partial | Labeled and optional defaults; call evaluation order is unspecified. | [S1](#source-s1) |
| [F10](../features/f10.md) | language | Private module representations and object construction. | [S2](#source-s2), [S3](#source-s3) |
| [F11](../features/f11.md) | partial | Methods and fields; arbitrary extension-resolution policy not established. | [S3](#source-s3) |
| [F12](../features/f12.md) | partial | Signatures/functors and object constraints; OCaml 5.5 module-dependent functions (modular explicits) pass modules explicitly. No implicit typeclass-style resolution, so not identical to coherent typeclasses. | [S2](#source-s2), [S3](#source-s3), [S17](#source-s17) |
| [F13](../features/f13.md) | partial | Object dispatch and first-class modules; plugin loading not reviewed. | [S1](#source-s1), [S3](#source-s3) |
| [F14](../features/f14.md) | language | Inheritance and explicit overrides with self-type limits. | [S3](#source-s3) |
| [F15](../features/f15.md) | partial | Polymorphic functions and module functors; optimization/specialization costs unmeasured. | [S1](#source-s1), [S2](#source-s2) |
| [F16](../features/f16.md) | partial | Structural objects, variants and optional arguments; decoder validation remains separate. | [S1](#source-s1), [S3](#source-s3) |
| [F17](../features/f17.md) | partial | GADTs refine constructor types and introduce scoped existentials; equality witnesses/refutation cases and public module equations; dependent totality not implied. | [S2](#source-s2), [S14](#source-s14) |
| [F18](../features/f18.md) | language | Structures, signatures, visibility and compilation units. | [S2](#source-s2) |
| [F19](../features/f19.md) | partial | Continuation use restriction is not a general borrow checker. | [S5](#source-s5) |
| [F20](../features/f20.md) | partial | Handler discontinuation supports cleanup; C caml_result APIs reify callback exceptions so foreign resources can be released before reraising. | [S5](#source-s5), [S6](#source-s6) |
| [F21](../features/f21.md) | partial | GC-managed heap/fibers and shared structures; C roots must be registered and updates use write barriers. Collector performance/retention unmeasured. | [S4](#source-s4), [S5](#source-s5), [S6](#source-s6) |
| [F22](../features/f22.md) | partial | Typed external declarations, bytecode/native stubs, C callbacks/roots and domain-lock rules plus atomics; foreign correctness remains trusted and no freestanding claim. | [S4](#source-s4), [S6](#source-s6) |
| [F23](../features/f23.md) | language | Exceptions, matching and optional values. | [S1](#source-s1) |
| [F24](../features/f24.md) | partial | Effects and handlers; no static whole-program effect/authority guarantee. | [S5](#source-s5) |
| [F25](../features/f25.md) | partial | Domains and handler scheduler examples; full structured cancellation libraries unreviewed. | [S4](#source-s4), [S5](#source-s5) |
| [F26](../features/f26.md) | partial | Atomic references and synchronization rules; actor/library coverage unreviewed. | [S4](#source-s4) |
| [F27](../features/f27.md) | unknown | No sufficient fresh evidence for the complete distributed recovery family in the inspected scope. | unverified |
| [F28](../features/f28.md) | tooling | Attributes and extension points feed PPX rewriters, including show derivation; derivers such as ppx_deriving are a separate third-party opam package, and tool-generated code is not automatically semantically verified. | [S1](#source-s1), [S9](#source-s9), [S18](#source-s18) |
| [F29](../features/f29.md) | partial | GADT witnesses encode typed runtime inspection; Obj exposes unsafe casts/representation mutation and extension metadata, not universal safe reflection. | [S14](#source-s14), [S16](#source-s16) |
| [F30](../features/f30.md) | partial | Unix file/process/socket/time interfaces and standard I/O; platform support varies, database/cryptographic ecosystem not inventoried. | [S12](#source-s12), [S15](#source-s15) |
| [F31](../features/f31.md) | tooling | opam version constraints, switches, repositories and source pins; Dune coordinates workspace builds. A floating source pin is not immutable reproducibility. | [S7](#source-s7), [S8](#source-s8) |
| [F32](../features/f32.md) | tooling | Toplevel/compiler diagnostics plus Dune build, test, PPX, editor integration and cache reexecution checks; snapshot promotion still requires independent review. | [S1](#source-s1), [S2](#source-s2), [S8](#source-s8), [S9](#source-s9), [S10](#source-s10), [S11](#source-s11) |
| [F33](../features/f33.md) | partial | Native/bytecode runtime and C embedding interfaces; Dune test modes include JS/Wasm but no present cross-backend semantic/performance qualification. | [S6](#source-s6), [S11](#source-s11) |
| [F34](../features/f34.md) | partial | Rich inferred interfaces aid context; no measured AI productivity or transactional edits. | [S2](#source-s2) |

## Source S1

[OCaml expression reference](https://ocaml.org/manual/5.4/expr.html)

Inspected: Control, labeled/optional application, records, matching, lazy expressions, exceptions.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[OCaml modules](https://ocaml.org/manual/5.4/moduleexamples.html)

Inspected: Abstraction, functors, public equalities and separate compilation.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[OCaml objects](https://ocaml.org/manual/5.4/objectexamples.html)

Inspected: Methods, overrides, inheritance, self types and subtype counterexamples.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[OCaml parallelism](https://ocaml.org/manual/5.4/parallelism.html)

Inspected: Domains, immutable sharing, atomics and modular DRF-SC.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[OCaml effects](https://ocaml.org/manual/5.4/effects.html)

Inspected: Producer inversion, one-use continuations, finalization, fibers and C boundaries.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S6

[OCaml 5.4 C interface source](https://raw.githubusercontent.com/ocaml/ocaml/5.4/manual/src/cmds/intf-c.etex)

Inspected: Primitive declarations, arity/bytecode/native stubs, static linking; simple GC root rules, caml_result callback cleanup, foreign thread registration and domain-lock release/reacquisition restrictions.

Limits: Primary documentary inspection; no OCaml, opam, Dune or foreign-code execution. Rolling tooling pages distinct from OCaml 5.4 source.

## Source S7

[opam usage](https://opam.ocaml.org/doc/Usage.html)

Inspected: Version constraints, repositories, switches, version/source pins, CLI-version compatibility; update versus upgrade distinction.

Limits: Primary documentary inspection; no OCaml, opam, Dune or foreign-code execution. Rolling tooling pages distinct from OCaml 5.4 source.

## Source S8

[Dune overview](https://dune.readthedocs.io/en/stable/overview.html)

Inspected: Library/executable/test/editor orchestration, workspace/project/context distinctions, local versus installed dependencies and dev/release profiles.

Limits: Primary documentary inspection; no OCaml, opam, Dune or foreign-code execution. Rolling tooling pages distinct from OCaml 5.4 source.

## Source S9

[Dune PPX tutorial](https://dune.readthedocs.io/en/stable/tutorials/developing-with-dune/using-ppx.html)

Inspected: Attribute-driven show derivation, preprocessing configuration and generated inspection output; not a proof of derived behavior.

Limits: Primary documentary inspection; no OCaml, opam, Dune or foreign-code execution. Rolling tooling pages distinct from OCaml 5.4 source.

## Source S10

[Dune cache reproducibility](https://dune.readthedocs.io/en/stable/reference/caches.html)

Inspected: Reproducibility-check and nonreproducible-rule sections: probabilistic reexecution warning and universe dependency exclusion.

Limits: Primary documentary inspection; no OCaml, opam, Dune or foreign-code execution. Rolling tooling pages distinct from OCaml 5.4 source.

## Source S11

[Dune tests](https://dune.readthedocs.io/en/stable/tests.html)

Inspected: Test kinds, runtest aliases, inline/expect tests, explicit promotion, byte/native/JS/Wasm test modes and declared data dependencies.

Limits: Primary documentary inspection; no OCaml, opam, Dune or foreign-code execution. Rolling tooling pages distinct from OCaml 5.4 source.

## Source S12

[OCaml standard interface](https://raw.githubusercontent.com/ocaml/ocaml/5.4/stdlib/stdlib.mli)

Inspected: Integer arithmetic and floating-point contracts, Result definition and standard-module exports; not every module implementation.

Limits: Primary documentary inspection; no OCaml, opam, Dune or foreign-code execution. Rolling tooling pages distinct from OCaml 5.4 source.

## Source S13

[OCaml String interface](https://raw.githubusercontent.com/ocaml/ocaml/5.4/stdlib/string.mli)

Inspected: Immutable byte-sequence/UTF-8 distinction, indexing, bounds, construction, conversions, concatenation, predicates and substring operations.

Limits: Primary documentary inspection; no OCaml, opam, Dune or foreign-code execution. Rolling tooling pages distinct from OCaml 5.4 source.

## Source S14

[OCaml GADT tutorial](https://raw.githubusercontent.com/ocaml/ocaml/5.4/manual/src/tutorials/gadtexamples.etex)

Inspected: Indexed/existential types, polymorphic recursive evaluation, inference limitations, refutation/exhaustiveness bounds, runtime witnesses and existential diagnostics.

Limits: Primary documentary inspection; no OCaml, opam, Dune or foreign-code execution. Rolling tooling pages distinct from OCaml 5.4 source.

## Source S15

[OCaml Unix interface](https://raw.githubusercontent.com/ocaml/ocaml/5.4/otherlibs/unix/unix.mli)

Inspected: System-error overview and process/read/write/time/socket declarations, including platform-coverage warning; not all platform implementations.

Limits: Primary documentary inspection; no OCaml, opam, Dune or foreign-code execution. Rolling tooling pages distinct from OCaml 5.4 source.

## Source S16

[OCaml Obj interface](https://raw.githubusercontent.com/ocaml/ocaml/5.4/stdlib/obj.mli)

Inspected: Unsafe representation casts, block/tag/field operations, immutable-block mutation warning, extension-constructor metadata and ephemeron interfaces.

Limits: Primary documentary inspection; no OCaml, opam, Dune or foreign-code execution. Rolling tooling pages distinct from OCaml 5.4 source.

## Source S17

[OCaml 5.5.0 release changelog](https://ocaml.org/changelog/2026-06-19-ocaml-550)

Inspected: Module-dependent functions (modular explicits) with explicitly passed, statically known modules; polymorphic function parameters; selected standard-library additions.

Limits: Release summary fetched 2026-10-12; not the full Changes file; no compiler execution.

## Source S18

[ppx_deriving package page](https://ocaml.org/p/ppx_deriving/latest)

Inspected: Separate opam package for type-driven code generation (show, eq, ord, enum, iter, map, fold, make plugins).

Limits: Third-party package description fetched 2026-10-12; no execution.
