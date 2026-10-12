# Dafny research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/dafny.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Dafny 4 language family; rolling reference/stdlib inspected 2026-10-03, with explicitly dated 2023 architecture rationale and version-limited integration examples. No compiler/solver/backend version newly executed. 2026-10-12 check: latest GitHub release Dafny 4.11.0 (25 Aug, after 4.10.0 of 04 Feb; nightlies continue to 2026-10-05); reference still says Dafny 4.0 (Feb 2023) is the latest major language version; no record corrections.

[Source record](../records/dafny.json)

## Design

Imperative code and mathematical values are connected by contracts, ghost state and framing [S2](#source-s2), [S3](#source-s3). Explicit failure returns differ from implicit exception unwinding [S1](#source-s1). Compilation and proof obligations must be evaluated as separate capabilities [S10](#source-s10).

## Implementation

Dafny translates proof obligations through Boogie/Z3 and erases ghost work [S5](#source-s5). Preverified standard libraries ship with the compiler and some rely on target utilities [S6](#source-s6). C#/Python interoperability adds generated runtime/module wiring, not merely same-spelled method names [S7](#source-s7), [S8](#source-s8).

## Strengths

Familiar loops/classes with solver-assisted contracts offer incremental assurance [S2](#source-s2), [S5](#source-s5). Proof-dependency diagnostics expose some vacuous or underspecified proofs [S9](#source-s9); versioned verification artifacts support reuse without repeating every obligation [S1](#source-s1).

## Tradeoffs

Solver variability and specification maintenance remain costs [S4](#source-s4). Proof-dependency diagnostics add work and can miss defects because extracted cores need not be minimal [S9](#source-s9). Standard-library translation can duplicate definitions across combined projects and availability varies by target [S6](#source-s6). Core resource cleanup is not automatic [S1](#source-s1).

## Worked boundary

Worked extern counterexample: a foreign Random returning -1 can satisfy only r < n despite a declared nat result; expose an int boundary and check 0 <= r < n with n > 0 [S1](#source-s1). Separately, proving binary-search bounds does not prove its returned answer [S9](#source-s9). Runtime checks cannot inspect ghost-only conditions [S10](#source-s10).

## Alternatives

Compare SMT contracts with Lean's explicit proof terms and runtime property tests [S4](#source-s4), [S5](#source-s5). Compare checked host adapters against unrestricted extern declarations; compare manually verified resource protocols with a scoped-resource language mechanism [S1](#source-s1), [S7](#source-s7). These alternatives trade automation and reuse against trust boundaries and maintenance cost.

## ANVL implications

B6/F24 and B10 should retain frozen obligations and assumption manifests; B7/F22 owns validation at raw host boundaries [S1](#source-s1), [S10](#source-s10). B9/F31 must distinguish .doo compatibility metadata from independently authenticated provenance; no adversarial-artifact guarantee was established [S1](#source-s1). No language or backend adoption is authorized.

## Experiment

Proposed B7/B10 probe freezes a raw foreign integer result contract and supplies -1, 0, n-1 and n for positive n, plus n=0 rejection; compare unchecked and checked adapters [S1](#source-s1), [S10](#source-s10). Separately mutate sorting/search preservation and return values to assess proof-dependency warnings versus independent properties [S3](#source-s3), [S9](#source-s9). B9 checks incompatible artifact/options; B5 checks release after failure return. No execution added.

## AI native considerations

Agents may propose code/lemmas, but must not weaken frozen contracts or add assumptions to make proofs pass [S2](#source-s2), [S9](#source-s9). Machine-readable diagnostics and assumption auditing can aid repair; a success code does not certify intended behavior or external implementations [S5](#source-s5), [S10](#source-s10).

## Open questions

Documentary basics for cleanup, reusable libraries and backend/extern boundaries are now covered [S1](#source-s1), [S6](#source-s6), [S7](#source-s7), [S8](#source-s8), [S10](#source-s10). Package registry/provenance and distributed recovery remain unqualified. Historical integration examples and inconsistent ABI-table entries require release-pinned confirmation before an executable adapter; this review does not promote them to current target guarantees.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Imperative methods and pure functions. | [S2](#source-s2) |
| [F02](../features/f02.md) | language | Loops and early returns. | [S2](#source-s2), [S5](#source-s5) |
| [F03](../features/f03.md) | language | Datatypes, tuples and patterns. | [S1](#source-s1), [S5](#source-s5) |
| [F04](../features/f04.md) | language | Arrays, immutable sequences, sets, maps and multisets. | [S3](#source-s3) |
| [F05](../features/f05.md) | partial | Unicode strings and library Base64/JSON/Unicode utilities; regex coverage not reviewed and Unicode options constrain preverified-library compatibility. | [S1](#source-s1), [S6](#source-s6) |
| [F06](../features/f06.md) | partial | Mathematical numbers plus fixed-width library types; executable representation/support varies by backend, especially C++. | [S1](#source-s1), [S6](#source-s6) |
| [F07](../features/f07.md) | partial | Function values supported; complete capture rules unreviewed. | [S5](#source-s5) |
| [F08](../features/f08.md) | partial | Comprehensions, iterators and codatatypes; backend coverage and enforce-determinism restrictions differ. | [S1](#source-s1), [S3](#source-s3), [S10](#source-s10) |
| [F09](../features/f09.md) | partial | Named/default parameters, multiple results. | [S5](#source-s5), [S2](#source-s2) |
| [F10](../features/f10.md) | language | Classes, constructors and traits. | [S1](#source-s1) |
| [F11](../features/f11.md) | partial | Fields and methods; extension mechanism unreviewed. | [S1](#source-s1) |
| [F12](../features/f12.md) | language | Traits define constrained interfaces. | [S1](#source-s1) |
| [F13](../features/f13.md) | partial | Trait-based polymorphism; dynamic loading unreviewed. | [S1](#source-s1) |
| [F14](../features/f14.md) | partial | Trait inheritance, constrained body overrides. | [S1](#source-s1) |
| [F15](../features/f15.md) | language | Generic collections and inferred locals. | [S3](#source-s3), [S1](#source-s1) |
| [F16](../features/f16.md) | partial | Nullable/reference distinction; structural unions unreviewed. | [S1](#source-s1) |
| [F17](../features/f17.md) | partial | Specifications express value relationships; not unrestricted dependent typing. | [S2](#source-s2) |
| [F18](../features/f18.md) | language | Modules and abstraction declarations. | [S1](#source-s1) |
| [F19](../features/f19.md) | partial | Reads/modifies frames; not ownership types. | [S1](#source-s1), [S3](#source-s3) |
| [F20](../features/f20.md) | absent | Inspected core statement grammar has no defer/finally/RAII cleanup construct; failure propagation returns explicitly. Host-resource wrappers need separate lifecycle contracts. | [S1](#source-s1) |
| [F21](../features/f21.md) | partial | Heap objects and shared references; collector depends on compilation target. | [S3](#source-s3), [S5](#source-s5) |
| [F22](../features/f22.md) | partial | Extern declarations bind host implementations whose contracts are trusted; runtime assumption checks cannot evaluate ghost-only conditions. | [S1](#source-s1), [S7](#source-s7), [S10](#source-s10) |
| [F23](../features/f23.md) | language | Failure-compatible types with explicit propagation. | [S1](#source-s1) |
| [F24](../features/f24.md) | language | Contracts, loop invariants and verification assumptions. | [S2](#source-s2), [S5](#source-s5) |
| [F25](../features/f25.md) | absent | Core is sequential; no native spawning/control. Host integration is distinct. | [S1](#source-s1) |
| [F26](../features/f26.md) | partial | Concurrent annotation restricts shared mutable access; host scheduling. | [S1](#source-s1) |
| [F27](../features/f27.md) | unknown | No inspected built-in supervision/recovery. | unverified |
| [F28](../features/f28.md) | partial | Ghost code erased; unrestricted macros not established. | [S5](#source-s5) |
| [F29](../features/f29.md) | partial | Compilation/verification attributes; reflective runtime APIs unreviewed. | [S1](#source-s1) |
| [F30](../features/f30.md) | partial | Preverified collections/JSON and target-specific FileIO are supplied with the compiler; this is not a fully verified OS/network/database/crypto stack. | [S6](#source-s6) |
| [F31](../features/f31.md) | partial | Project files and reusable .doo verification artifacts exist, with version/option compatibility checks; a general registry/resolver/publishing policy is not established. | [S1](#source-s1), [S6](#source-s6) |
| [F32](../features/f32.md) | tooling | Formatter/LSP, JSON diagnostics, verification-resource feedback and proof-dependency warnings; warnings can miss specification defects. | [S4](#source-s4), [S5](#source-s5), [S9](#source-s9), [S10](#source-s10) |
| [F33](../features/f33.md) | tooling | Host-source compilation and library artifacts; documented target differences mean a verified source is not guaranteed supported on every backend. | [S1](#source-s1), [S7](#source-s7), [S8](#source-s8), [S10](#source-s10) |
| [F34](../features/f34.md) | partial | Machine-verifiable obligations and assumption auditing; intended specification still needs independent validation. | [S2](#source-s2), [S5](#source-s5) |

## Source S1

[Dafny reference](https://dafny.org/dafny/DafnyRef/DafnyRef)

Inspected: Traits/coinduction/Unicode; failure returns and full statement grammar; expect/extern/concurrent/audit; .doo artifacts, project configuration, translation metadata and backend feature table.

Limits: Selected current-reference sections, not every proof rule. Backend table is documentary evidence, not executed equivalence; target subsection prose includes legacy details.

## Source S2

[Dafny getting started](https://dafny.org/dafny/OnlineTutorial/guide)

Inspected: Imperative methods, returns, contracts, loop reasoning and specification-versus-intent caveat.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Collection types](https://dafny.org/dafny/OnlineTutorial/ValueTypes)

Inspected: Value/heap distinction, sets/sequences/maps/multisets and sorting specifications.

Limits: Tutorial may lag reference; no obsolete set-cardinality claim adopted.

## Source S4

[Verification optimization](https://dafny.org/dafny/VerificationOptimization/VerificationOptimization)

Inspected: Assertion isolation, solver variability, nonlinear arithmetic and opaque helper lemmas.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Dafny 4 release rationale](https://dafny.org/blog/2023/03/03/dafny-4-released/)

Inspected: Boogie/Z3 architecture, compiled versus ghost functions, host targets, audit, extern checks, IDE and compatibility.

Limits: Historical 4.0 claims only; not current solver pin or full standard-library assessment.

## Source S6

[Dafny standard-library repository guide](https://raw.githubusercontent.com/dafny-lang/dafny/master/Source/DafnyStandardLibraries/README.md)

Inspected: Preverification, standard-libraries flag, translation duplication, target-specific FileIO, Unicode option compatibility and compiler-linked versioning.

Limits: Rolling master guide; inventory is not a full audit of every library implementation or every host target.

## Source S7

[Dafny C# integration](https://dafny.org/dafny/DafnyRef/integration-cs/IntegrationCS)

Inspected: Extern shim declarations, instance sharing, library/executable generation and host calls.

Limits: Tutorial has stale/inconsistent type-table entries (including Java names); those entries are not adopted as an authoritative C# ABI mapping.

## Source S8

[Dafny Python integration](https://dafny.org/dafny/DafnyRef/integration-py/IntegrationPython)

Inspected: Generated source/runtime packaging, module naming and separate Python-main integration.

Limits: Some limitations explicitly describe v3.9.1; do not extrapolate those historical import limitations to current implementations.

## Source S9

[Dafny proof-dependency rationale](https://dafny.org/blog/2023/10/27/proof-dependencies/)

Inspected: Contradictory assumptions, redundant conditions, unspecified behavior, unsatisfiable-core implementation and overhead/false-negative limits.

Limits: Historical 4.4 introduction; diagnostic coverage is incomplete and its reported overhead is not a new local measurement.

## Source S10

[Dafny diagnostic/compilation FAQ](https://dafny.org/dafny/HowToFAQ/Errors)

Inspected: Unsupported target features, executable versus ghost bodies, JSON diagnostics, runtime assumption-checking inability to inspect ghost state.

Limits: Selected diagnostic explanations; document mixes legacy and new CLI examples, so proposed runs must pin flags to the chosen release.
