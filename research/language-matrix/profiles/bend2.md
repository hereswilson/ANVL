# Bend 2 research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/bend2.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling bendlang/bend main and Bend 2 guide inspected 2026-10-03; not Bend 1/HVM, not a frozen runtime corpus. 2026-10-12 check: Bend 2 is the bendlang/bend project, a new language separate from HigherOrderCO/Bend (Bend 1 on HVM2); its README says Bend 1 programs and HVM do not carry over. CHANGELOG lists 2.0.0 (2026-09-17) to 2.0.25 (2026-09-21) and no GitHub release is published [S7,S8,S9]. The guide could not be refetched today.

[Source record](../records/bend2.json)

## Design

Bend 2 combines dependent propositions, affine quantities and a small expression/pattern language. Its live/dead distinction bounds a type theory allowing Type : Type; this is not conventional Lean transplanted wholesale. [S2](#source-s2)[S3](#source-s3)

## Implementation

The bridge translates checked books to BendTT, propagates out-of-scope dependencies and rejects unsafe reliance; the CLI distinguishes checker disagreement. The emitted C/JS runtime is a separate assurance layer. Foreign adapters expose internals and rebuilding is required. [S4](#source-s4)[S5](#source-s5)[S6](#source-s6)

## Strengths

Explicit data/proof quantities, small Base vocabulary and separate law/proof ownership make obligations inspectable. Kernel claims are tied to concrete checker structures rather than theorem counts alone. [S2](#source-s2)[S3](#source-s3)

## Tradeoffs

Restricted matching/recursion, affine closures and limited inference increase source burden. Parallel scheduling favors balanced work; dense sharing costs atomics. These costs must be measured for the actual workload, not inferred from the project's performance claims. [S1](#source-s1)

## Worked boundary

A sorting law that requires only ordered output admits an empty result. Even a strong law needs its referenced definitions protected, correct translation and backend correspondence. Native foreign resources and effects remain outside the pure kernel guarantee. [S3](#source-s3)[S4](#source-s4)[S6](#source-s6)

## Alternatives

For B10 compare independent property/literal-oracle testing with a small implementation-linked certified checker and supported Rust-to-Lean translation. For B5 compare explicit fork/join against the unchanged sequential baseline before any GPU redesign. [S3](#source-s3)[S6](#source-s6)

## ANVL implications

Keep existing B6/B8/B10 F24/F34 law/evidence work and B5 F19/F25/F26 ownership/parallel experiments. Any expansion of Decision 0037 requires its existing amendment gate; do not replace ANVL theory or mandate user proofs from this review. [S3](#source-s3)[S4](#source-s4)

## Experiment

Pending: freeze statement and dependency closure, mutate implementation, weaken referenced law, corrupt translation, supply unsupported foreign term and stale checker evidence. Classify rejection reasons independently, compare unique defect detection and total proof/repair cost. Historical finite ANVL Lean runs are not Bend execution or production correctness. [S3](#source-s3)[S4](#source-s4)[S5](#source-s5)

## AI native considerations

Precise goals and separately owned requirements can constrain agents, but the author claim of bug-free generated programs exceeds the modeled guarantee. Treat AI-written effect guidance as untrusted documentation until confirmed against implementation. [S4](#source-s4)[S6](#source-s6)

## Open questions

Pin the rolling compiler/kernel/backend and replay proofs before assurance comparison. Native cleanup, host ownership transfer and cancellation deserve adversarial qualification; full theory papers and compiler preservation remain beyond this documentary pass. [S3](#source-s3)[S6](#source-s6) The README itself reports that the Lean formalization and bend.ts mismatch and that the mostly AI-written compiler is not fully audited; treat checker verdicts as evidence about the formal fragment only [S7](#source-s7).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | partial | Typed definitions and arithmetic; conditional choice uses match, no if syntax in inspected guide. | [S1](#source-s1) |
| [F02](../features/f02.md) | partial | Structurally terminating recursion/tail loops; unsafe bypass lies outside proof verdict. | [S1](#source-s1), [S5](#source-s5) |
| [F03](../features/f03.md) | language | ADTs, tuples, dependent pairs and pattern decomposition. | [S2](#source-s2) |
| [F04](../features/f04.md) | partial | Lists, unique power-of-two arrays and string-keyed maps/sets; not a general slice family. | [S1](#source-s1), [S2](#source-s2) |
| [F05](../features/f05.md) | partial | Char/String and host UTF-8 operations; full Unicode/regex guarantees unreviewed. | [S1](#source-s1), [S2](#source-s2) |
| [F06](../features/f06.md) | partial | Nat, U32 and F32 with explicit typed operations; no general fixed-width/decimal inventory. | [S2](#source-s2) |
| [F07](../features/f07.md) | language | Affine closures and partial application; captured reusable data does not make closures reusable. | [S1](#source-s1) |
| [F08](../features/f08.md) | partial | Library list transformations via templates; no general generator/lazy sequence claim. | [S1](#source-s1) |
| [F09](../features/f09.md) | partial | Positional calls and erased/template parameters; named/default forms not established. | [S1](#source-s1) |
| [F10](../features/f10.md) | partial | Constructors/composition and opaque host handles, not a class system. | [S2](#source-s2) |
| [F11](../features/f11.md) | partial | Consistent Type.verb function naming; dots are ordinary name characters, not methods. | [S1](#source-s1) |
| [F12](../features/f12.md) | partial | Parameterized functions/kinds and explicit operations; the README states there are no type classes and no traits. | [S1](#source-s1), [S2](#source-s2), [S7](#source-s7) |
| [F13](../features/f13.md) | partial | First-class closures allow selected behavior; plugin ABI not established. | [S1](#source-s1), [S6](#source-s6) |
| [F14](../features/f14.md) | absent | Inspected complete syntax has ADTs/functions, no inheritance or override construct. | [S1](#source-s1) |
| [F15](../features/f15.md) | language | Type/quantity parameters and compile-time templates; the README states everything is annotated and nothing is inferred. | [S1](#source-s1), [S7](#source-s7) |
| [F16](../features/f16.md) | partial | Either/Maybe and sum types; no structural-narrowing system established. | [S2](#source-s2) |
| [F17](../features/f17.md) | language | Dependent functions/pairs, equality types and type-level definitions. | [S2](#source-s2), [S3](#source-s3) |
| [F18](../features/f18.md) | partial | File modules/import aliases; full visibility abstraction not established. | [S1](#source-s1) |
| [F19](../features/f19.md) | language | Affine ownership, erased/reusable quantities and uniqueness for arrays. | [S1](#source-s1), [S2](#source-s2) |
| [F20](../features/f20.md) | partial | Affine node reclamation documented; dropped foreign-handle cleanup needs host qualification. | [S1](#source-s1), [S6](#source-s6) |
| [F21](../features/f21.md) | partial | Runtime reclamation/reference counting for shared Data; not tracing GC or arbitrary cyclic-data support. | [S1](#source-s1) |
| [F22](../features/f22.md) | partial | C/JS host adapters and common heap runtime; effects notes explicitly deny ABI stability. | [S6](#source-s6) |
| [F23](../features/f23.md) | language | Result/Maybe and IO failure propagation; source declarations distinguish failures from values. | [S2](#source-s2) |
| [F24](../features/f24.md) | language | Laws/proofs and explicit IO; proof verdict excludes unsafe/foreign dependencies outside Base. | [S3](#source-s3), [S4](#source-s4), [S5](#source-s5) |
| [F25](../features/f25.md) | partial | Event-loop computations, fork/join and timeouts; timeout loser is not cancelled. | [S1](#source-s1) |
| [F26](../features/f26.md) | partial | Channels plus CPU/GPU fork-join; JS target sequential. | [S1](#source-s1), [S2](#source-s2) |
| [F27](../features/f27.md) | unknown | No fresh evidence for supervision/restart or distributed recovery contracts. | unverified |
| [F28](../features/f28.md) | language | Erasure and closed syntax templates; specialization can multiply emitted code. | [S1](#source-s1) |
| [F29](../features/f29.md) | partial | API/type queries and proof-goal inspection; no broad runtime reflection claim. | [S5](#source-s5) |
| [F30](../features/f30.md) | partial | Effects listed as print, env, time, sleep, spawn, channels, files, TCP and UDP, plus native window/audio; no TLS, HTTP, JSON or regex except through foreigns. | [S1](#source-s1), [S2](#source-s2), [S7](#source-s7) |
| [F31](../features/f31.md) | tooling | Corrected 2026-10-12: packages are content hashes; the README says the hub has no names, versions, accounts or search yet. Publishing is public/permanent and license-sensitive. | [S1](#source-s1), [S7](#source-s7) |
| [F32](../features/f32.md) | tooling | Base queries, typed goals and two-checker verdict diagnostics; the README says error messages are terse and there is no debugger, profiler, formatter, REPL, LSP, editor support or test framework. | [S3](#source-s3), [S5](#source-s5), [S7](#source-s7) |
| [F33](../features/f33.md) | tooling | C (native), Metal, CUDA and JavaScript targets; the JS target is single-core. Backend preservation is not implied by the kernel theorem. | [S1](#source-s1), [S5](#source-s5), [S7](#source-s7) |
| [F34](../features/f34.md) | tooling | Human-owned laws, generated proofs and goal feedback. The README says the compiler (not kernel) is 99% AI-written and not fully audited, and that the Lean formalization and bend.ts mismatch. | [S3](#source-s3), [S4](#source-s4), [S5](#source-s5), [S7](#source-s7) |

## Source S1

[Bend 2 guide](https://github.com/bendlang/bend/blob/main/guide/GUIDE.md)

Inspected: Entire guide: core, quantities, termination, arrays, laws, IO, parallelism, packages and runtime.

Limits: Author performance/correctness claims are not independently reproduced; translation explicitly unproved.

## Source S2

[Base declarations](https://github.com/bendlang/bend/blob/main/bend2/base.bend)

Inspected: Data, quantities, Nat/Word/U32/F32, String, Array, Map, opaque handles, IO and initial foreign effect declarations.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[BendTT kernel](https://github.com/bendlang/bend/blob/main/bend2/bendtt.lean)

Inspected: Theory/claims/proof organization; live/dead checking, evaluator, soundness proposition and selected substitution lemmas.

Limits: Selected source review only; no proof compilation or complete independent proof audit.

## Source S4

[BendTT translation](https://github.com/bendlang/bend/blob/main/bend2/safe.ts)

Inspected: safe_book/pass, out-of-scope dependency propagation, unsafe exclusion and opaque foreign models.

Limits: Translation fidelity not proved; modeled primitives remain obligations.

## Source S5

[CLI verdict](https://github.com/bendlang/bend/blob/main/bend2/main.ts)

Inspected: check-only/verdict routing, dependency promises, mismatch handling, native output command construction.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S6

[Foreign effects notes](https://github.com/bendlang/bend/blob/main/guide/EFFECTS.md)

Inspected: C/JS ownership, blocking work, handle boundary and ABI compatibility.

Limits: Explicitly AI-authored pending human review; source-design clue, not independent ABI validation.

## Source S7

[Bend 2 README](https://github.com/bendlang/bend/blob/main/README.md)

Inspected: Fetched 2026-10-12: repository description "Bend 2: a fast language that blocks AI mistakes via proof", install script, and the full limitations list (annotation-only typing, no type classes/traits, affine values, terminating recursion, targets, effects, hub, tooling, AI-written compiler, Lean/bend.ts mismatch).

Limits: Author-maintained README; limitations are self-reported and nothing was executed.

## Source S8

[Bend 2 CHANGELOG](https://github.com/bendlang/bend/blob/main/CHANGELOG.md)

Inspected: Fetched 2026-10-12: entries 2.0.0 (2026-09-17) through 2.0.25 (2026-09-21), newest first; typed lets, erased-let and termination fixes, Array.fork/join/atomic for @unsafe.

Limits: No GitHub release object is published; changelog versions are not a frozen release qualification.

## Source S9

[Bend 1 repository (HigherOrderCO/Bend)](https://github.com/HigherOrderCO/Bend)

Inspected: Fetched 2026-10-12: Bend 1 README, "powered by" HVM2 with Rust/C/CUDA runners; no mention of Bend 2 or the bendlang organization.

Limits: Used only to separate Bend 1/HVM from Bend 2; Bend 1 features are not Bend 2 evidence.
