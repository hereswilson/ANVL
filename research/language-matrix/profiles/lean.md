# Lean research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/lean.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Lean 4 rolling official reference inspected 2026-10-03; existing ANVL test-only Lean 4.33.1 pin is not upgraded; 2026-10-12 check: latest stable v4.34.1 (2026-09-24), v4.35.0-rc4 pre-release (2026-10-06); rolling reference re-read; F04 raised from partial to library after Std map/set review [S18].

[Source record](../records/lean.json)

## Design

Dependent propositions and executable functional values share a language, while proof checking remains distinct from intended requirements [S1](#source-s1), [S4](#source-s4). Typeclass dictionaries may carry operations and explicit laws; inference uses bounded instance search [S7](#source-s7), [S8](#source-s8). IO sequences effects without proving the host OS [S10](#source-s10).

## Implementation

Reference counting reuses unique data but retained aliases can force copies [S2](#source-s2), [S12](#source-s12). FFI ownership tokens, initialization and unstable ABI rules are explicit obligations [S3](#source-s3). Current module mode separates exported names from unfoldable bodies and compile-time dependencies [S17](#source-s17); the existing ANVL Lean pin is unchanged.

## Strengths

Precise type/proof goals support narrowly scoped invariant checks [S1](#source-s1), [S4](#source-s4). Quotations preserve macro hygiene [S9](#source-s9); library iteration and native compilation connect specification work to ordinary programs [S12](#source-s12), [S5](#source-s5). Lake captures dependency/build inputs rather than requiring an unrelated proof-only workflow [S5](#source-s5).

## Tradeoffs

Proof maintenance, axiom review and foreign implementations remain costs [S1](#source-s1), [S3](#source-s3). Structure inheritance is projection-based rather than OO subtyping [S16](#source-s16). Impure cancellation is cooperative; blocking task waits may expand the pool [S11](#source-s11). Instance selection and declaration visibility can change elaboration behavior [S8](#source-s8), [S17](#source-s17).

## Worked boundary

Worked resource counterexample: return a file handle from withFile; its surviving reference keeps the file open, so callback exit alone is not a close guarantee [S15](#source-s15). Std.Async.race completion likewise leaves losing tasks alive [S14](#source-s14). At the proof boundary, sortedness alone accepts an empty output unless preservation is specified [S1](#source-s1), [S4](#source-s4).

## Alternatives

Compare Lean proof terms with Dafny SMT obligations and independent property tests [S1](#source-s1); compare explicit scoped cleanup/task ownership with RC lifetime and cooperative task cancellation [S11](#source-s11), [S13](#source-s13), [S15](#source-s15). A proof kernel does not remove the need to test OS/FFI integration [S3](#source-s3), [S10](#source-s10).

## ANVL implications

B10/F24 preserves Decision 0037's test-only proof boundary; expansion needs authority [S1](#source-s1). B5/F20/F25 should make escaping handles and losing-task cancellation explicit contract choices [S14](#source-s14), [S15](#source-s15). B4/F12 and B8/P02 can compare instance-search diagnostics and hygienic generated edits [S8](#source-s8), [S9](#source-s9).

## Experiment

Proposed B5 probe freezes acquire/use/release and race-winner traces, then injects handle escape, delayed cooperative cancellation and blocked children; compare RC-only, explicit scopes and supervised handles for cleanup/latency [S11](#source-s11), [S14](#source-s14), [S15](#source-s15). B10 separately mutates a frozen transition theorem and its implementation to detect weakened obligations [S1](#source-s1). Existing seven narrow ANVL theorems are inherited, not this pass's execution.

## AI native considerations

Freeze challenge statements, isolate untrusted build execution and inspect axioms before accepting generated proofs [S1](#source-s1), [S5](#source-s5). Hygienic syntax is not semantic validation: a macro rejecting literal 5 need not reject the expression 2+3 [S9](#source-s9). Measure independently checked repairs, not agent-written proof volume.

## Open questions

The scoped documentary review now covers macros, instance selection, IO, concurrency, FFI and modules [S3](#source-s3), [S8](#source-s8), [S9](#source-s9), [S10](#source-s10), [S11](#source-s11), [S17](#source-s17). Distributed supervision, external library provenance and production workload/runtime costs remain target-specific qualifications. No execution, whole-program correctness certification or production toolchain upgrade occurred.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Typed definitions, expressions, branching and recursive functions. | [S4](#source-s4) |
| [F02](../features/f02.md) | language | Recursion plus do-notation iteration, local mutation and early return, including pure Id computations. | [S4](#source-s4), [S13](#source-s13) |
| [F03](../features/f03.md) | language | Structures and inductive datatypes provide products, sums and pattern matching. | [S4](#source-s4) |
| [F04](../features/f04.md) | library | Lists, arrays/subarrays with copy-on-write updates, and Std hash/tree maps and sets; hash containers need lawful BEq/Hashable and should be used linearly to avoid copies. No measured collection-cost claim. | [S2](#source-s2), [S4](#source-s4), [S18](#source-s18) |
| [F05](../features/f05.md) | partial | Strings and character updates inspected; regex and complete Unicode APIs not audited. | [S2](#source-s2) |
| [F06](../features/f06.md) | partial | Nat/Int, fixed-width UInt, Float and FFI representations; decimal/vector family not inspected. | [S3](#source-s3), [S4](#source-s4) |
| [F07](../features/f07.md) | language | Functions support partial application and typed higher-order use. | [S4](#source-s4) |
| [F08](../features/f08.md) | library | Composable iterator producers/consumers and monadic iteration; iterator state is a value, not universally destructive cursor consumption. | [S12](#source-s12) |
| [F09](../features/f09.md) | partial | Implicit/named arguments and default structure fields; unrestricted variadic calls not established. | [S4](#source-s4), [S16](#source-s16) |
| [F10](../features/f10.md) | language | Structures generate constructors/projections; current module mode controls public/private names and exposed bodies. | [S16](#source-s16), [S17](#source-s17) |
| [F11](../features/f11.md) | partial | Namespaced dot notation and generated structure fields/projections; not class virtual dispatch. | [S4](#source-s4), [S16](#source-s16) |
| [F12](../features/f12.md) | language | Typeclasses pass dictionaries/proofs; instance synthesis follows priorities, locality and output-parameter rules with search limits. | [S7](#source-s7), [S8](#source-s8) |
| [F13](../features/f13.md) | partial | FFI document covers native plugins and runtime function interfaces; no general safe hot-loading or existential-plugin ABI guarantee. | [S3](#source-s3) |
| [F14](../features/f14.md) | partial | Structures may extend multiple parents with generated projections/default resolution; this does not establish subtype or virtual dispatch semantics. | [S16](#source-s16) |
| [F15](../features/f15.md) | language | Type arguments and inferred implicit parameters provide polymorphism. | [S4](#source-s4) |
| [F16](../features/f16.md) | partial | Option explicitly encodes absence and Sum alternatives; structural row/union narrowing not established. | [S4](#source-s4) |
| [F17](../features/f17.md) | language | Types are terms and return types can depend on input values. | [S4](#source-s4) |
| [F18](../features/f18.md) | language | Imports/namespaces plus module-mode public/private and exposed-body boundaries; import all is package controlled. | [S4](#source-s4), [S17](#source-s17) |
| [F19](../features/f19.md) | partial | Compiler borrowing optimization and FFI RC ownership; not a general user borrow-checker claim. | [S2](#source-s2), [S3](#source-s3) |
| [F20](../features/f20.md) | partial | MonadFinally supports cleanup, and file handles close at last reference; withFile does not force closure when the handle escapes. | [S13](#source-s13), [S15](#source-s15) |
| [F21](../features/f21.md) | partial | Automatic reference counting supports sharing; verifiable fragment cannot create cycles and runtime has no cycle detector. | [S2](#source-s2) |
| [F22](../features/f22.md) | partial | C ABI and owned/borrowed handles; compound C structs by value unsupported in inspected interface. | [S3](#source-s3) |
| [F23](../features/f23.md) | partial | Option/ExceptT model absence and typed errors; IO and EAsync have error channels, distinct from panic and arbitrary foreign faults. | [S4](#source-s4), [S13](#source-s13), [S14](#source-s14) |
| [F24](../features/f24.md) | language | Dependent propositions/proofs with explicit axiom/trust audit; host IO safety is a separate boundary. | [S1](#source-s1), [S4](#source-s4) |
| [F25](../features/f25.md) | partial | Tasks and async combinators exist; impure tasks cancel cooperatively, and Std.Async race/raceAll leave losing tasks running. | [S11](#source-s11), [S14](#source-s14) |
| [F26](../features/f26.md) | library | Bounded/unbounded channels, mutexes and condition variables; default unbounded channels and lock re-entry require explicit policy. | [S11](#source-s11) |
| [F27](../features/f27.md) | unknown | No inspected supervision or distributed restart protocol. | unverified |
| [F28](../features/f28.md) | language | Syntax quotations/macros and derivation; hygiene is automatic for quotations, not arbitrary manually assembled syntax. | [S9](#source-s9), [S16](#source-s16) |
| [F29](../features/f29.md) | partial | Compile-time syntax/name inspection and attributes; MacroM has limited context access, not unrestricted semantic/runtime reflection. | [S3](#source-s3), [S9](#source-s9) |
| [F30](../features/f30.md) | partial | Typed IO plus files/streams and platform-dependent handles; complete network/database/crypto surface not audited. | [S10](#source-s10), [S15](#source-s15) |
| [F31](../features/f31.md) | tooling | Lake packages, dependency manifests, overrides and build artifacts; resolver conflict behavior must be checked for adoption. | [S5](#source-s5) |
| [F32](../features/f32.md) | tooling | Type diagnostics, #check/#eval, IR tracing and language server; no usability benchmark executed. | [S2](#source-s2), [S4](#source-s4), [S5](#source-s5) |
| [F33](../features/f33.md) | partial | C-backed native builds and C ABI embedding; not all deployment targets qualified. | [S3](#source-s3), [S5](#source-s5) |
| [F34](../features/f34.md) | partial | Kernel-rechecked proposals and sandboxed untrusted proof checking are useful AI controls, not proof of intended requirements. | [S1](#source-s1), [S5](#source-s5) |

## Source S1

[Validating a Lean proof](https://lean-lang.org/doc/reference/latest/ValidatingProofs/)

Inspected: Trust models, kernel validation versus statement meaning; untrusted proof projects and permitted axioms.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Reference counting](https://lean-lang.org/doc/reference/latest/Run-Time-Code/Reference-Counting/)

Inspected: Uniqueness, reference-count reuse, cyclic-data limitation, diagnostics and compiled versus #eval measurements.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Foreign function interface](https://lean-lang.org/doc/reference/latest/Run-Time-Code/Foreign-Function-Interface/)

Inspected: C ABI types, owned/borrowed RC tokens, initialization and unstable interface limitation.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Polymorphism](https://lean-lang.org/functional_programming_in_lean/Getting-to-Know-Lean/Polymorphism/)

Inspected: Parametric structures, dependent return types, implicit/named arguments, Option/Prod/Sum and error diagnostics.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Lake](https://lean-lang.org/doc/reference/latest/Build-Tools-and-Distribution/Lake/)

Inspected: Packages/manifests, build DAG/traces, overrides, proof-checking sandbox and editor-server commands.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S6

[Multi-threaded execution](https://lean-lang.org/doc/reference/latest/Run-Time-Code/Multi-Threaded-Execution/)

Inspected: Runtime task-manager overview; detailed synchronization/cancellation now separately inspected in S11 and S14.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S7

[Lean type classes](https://lean-lang.org/doc/reference/latest/Type-Classes/)

Inspected: Classes as dictionary parameters; parametric, universe and ad-hoc polymorphism; operations and proof fields.

Limits: Rolling reference; class obligations are only those explicitly encoded, not inferred intended laws.

## Source S8

[Lean instance synthesis](https://lean-lang.org/doc/reference/latest/Type-Classes/Instance-Synthesis/)

Inspected: Priorities/local instances, newest-instance tie handling, reducibility, output parameters, heartbeat/size controls.

Limits: Selected resolution behavior; no global coherence or performance proof for arbitrary instance sets.

## Source S9

[Lean macros](https://lean-lang.org/doc/reference/latest/Notations-and-Macros/Macros/)

Inspected: Syntax transformation, quotation hygiene, MacroM restrictions, manually constructed syntax and notFive counterexample.

Limits: Macro restrictions do not imply all elaborators/build scripts are sandboxed or that syntax checks establish semantic properties.

## Source S10

[Lean IO model](https://lean-lang.org/doc/reference/latest/IO/)

Inspected: Logical sequencing, strict runtime execution and opaque OS-facing primitives.

Limits: IO's type describes ordering, not a proof of the operating system or external action.

## Source S11

[Lean tasks and threads](https://lean-lang.org/doc/reference/latest/IO/Tasks-and-Threads/)

Inspected: Pure versus impure cancellation, Task.get pool behavior, promises, channels, mutex/condition-variable boundaries.

Limits: Rolling runtime/library contracts; no measured scheduling fairness, cancellation latency or distributed-recovery claim.

## Source S12

[Lean iterators](https://lean-lang.org/doc/reference/latest/Iterators/)

Inspected: Producer/consumer composition, state-as-values, copying versus unique reference-count reuse and monadic effects.

Limits: Overview examples inspected; fusion is a documented design property, not a benchmark result from this pass.

## Source S13

[Lean varieties of monads](https://lean-lang.org/doc/reference/latest/Functors___-Monads-and--do--Notation/Varieties-of-Monads/)

Inspected: Id-local mutation/iteration/early return; ExceptT error context and MonadFinally cleanup semantics.

Limits: Selected sections of a large reference; cleanup behavior depends on the chosen monad and failure model.

## Source S14

[Lean Std.Async.Basic](https://lean-lang.org/doc/api/Std/Async/Basic.html)

Inspected: BaseAsync/EAsync/Async, task handles, background launch, race and raceAll non-cancellation behavior.

Limits: Rolling API reference; race completion is explicitly not cancellation of losing tasks.

## Source S15

[Lean files, handles and streams](https://lean-lang.org/doc/reference/latest/IO/Files___-File-Handles___-and-Streams/)

Inspected: Handle lifetime, filesystem/stream representation, open modes, withFile escape caveat and temporary resources.

Limits: Platform behavior and escaping references matter; no OS crash/power-loss cleanup guarantee.

## Source S16

[Lean inductive types and structures](https://lean-lang.org/doc/reference/latest/The-Type-System/Inductive-Types/)

Inspected: Structure generation, fields/defaults, inheritance field resolution and parent projections without subtyping.

Limits: Selected inductive/structure sections, not every recursion/elimination rule.

## Source S17

[Lean source files and modules](https://lean-lang.org/doc/reference/latest/Source-Files-and-Modules/)

Inspected: Module-header opt-in, public/private name and definition visibility, expose, import all and meta phases.

Limits: Rolling module system, not asserted for every historic Lean version or the unchanged repository tool pin.

## Source S18

[Lean maps and sets](https://lean-lang.org/doc/reference/latest/Basic-Types/Maps-and-Sets/)

Inspected: Std HashMap/DHashMap/ExtHashMap, TreeMap/DTreeMap, HashSet/TreeSet/ExtHashSet; BEq/Hashable lawfulness requirements, ordered traversal and sharing/copy costs.

Limits: Rolling 'latest' Lean reference/API read 2026-10-12 (latest stable v4.34.1); no execution. Rolling pages may describe features newer than the ANVL 4.33.1 test pin.
