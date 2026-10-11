# Bend 2 and implementation-linked Lean assurance

PROCESS-018, 2026-09-29. Owner requested deeper research and incorporation.
**Research and planning only: no new language feature, proof result, toolchain,
runtime dependency or experiment execution is approved or claimed here.**
This supplements the existing feature inventory, mechanized-assurance experiment
and B1-B10 batches; it is not a second feature register or a new compiler plan.

## Evidence, versions and recommendation

Reviewed Bend **2**, not Bend 1 or HVM. Its rolling `main` CLI reported 2.0.34;
the website displayed 2.0.32. These observations are not a frozen release corpus.
Pin a commit, compiler, dependency closure and hardware before any execution.
Inspected the guide and selected checker/translation definitions, not every line,
and did not build Bend, replay its proofs or reproduce its benchmarks. The linked
PDF papers were not successfully retrieved; no full-paper review is claimed.

| Primary source, accessed 2026-09-29 | Supported finding and boundary |
| --- | --- |
| [Bend guide](https://github.com/bendlang/bend/blob/main/guide/GUIDE.md) | Laws, usage quantities, templates, parallel calls and tooling are documented. Our proposed ANVL trials below are inferences, not measured transfer benefits. |
| [BendTT](https://github.com/bendlang/bend/blob/main/bend2/bendtt.lean) | Defines a checker and declarative theory, with soundness, subject-reduction, termination and consistency proofs. Its unusual live/dead separation and `Type : Type` are theory-specific, not an ANVL adoption recommendation. Source inspection is not independent kernel replay or an end-to-end compiler theorem. |
| [Verification bridge](https://github.com/bendlang/bend/blob/main/bend2/safe.ts), [CLI](https://github.com/bendlang/bend/blob/main/bend2/main.ts) | `--verdict` translates checked terms to BendTT and invokes a compiled Lean checker; unsupported terms fail. Translation fidelity, modeled primitives, executable checker provenance and native backend/runtime behavior remain separate obligations. The guide explicitly says the translation is unproved. |
| [Lean proof validation](https://lean-lang.org/doc/reference/latest/ValidatingProofs/), [trust and execution](https://lean-lang.org/faq/) | Separate statement meaning from proof validity. Unreviewed generated proofs need isolation, dependency/axiom scrutiny and trusted-statement comparison; native execution extends the trusted base. Check tool availability against our pin before proposing `comparator` or another checker. |
| [Lean-MLIR](https://github.com/opencompl/lean-mlir), [ITP 2024 paper abstract](https://arxiv.org/abs/2407.03685) | Mechanized SSA rewriting supplies a precedent for semantics-preserving transformations. It does not prove ANVL or require adoption of MLIR as our production backend. |
| [Aeneas](https://github.com/AeneasVerif/aeneas), [ICFP 2022 paper abstract](https://arxiv.org/abs/2206.07185) | Supported Rust can be functionally translated for Lean proofs. Rust-subset restrictions, external models and translation trust must be evaluated; unsafe/concurrent support is not assumed. Abstracts/project documentation, not full-paper review. |
| [CompCert architecture](https://compcert.org/man/manual001.html) | Pass-composition and explicit unverified stages show how source properties can survive compilation. Its theorem and observable behaviors are not automatically ANVL's, especially for failures and resources. |
| [Shader notes](https://github.com/bendlang/bend/blob/main/guide/SHADERS.md), [effect notes](https://github.com/bendlang/bend/blob/main/guide/EFFECTS.md) | Work decomposition and paired host adapters are useful experiment prompts. The notes are AI-authored; effects documentation explicitly awaits human revision. They are not independent validation, a stable FFI specification or benchmark evidence. |

Recommendation: retain Rust and the accepted direct-LLVM direction. Strengthen
the existing Lean boundary first, then compare an implementation-linked checker
with a supported Rust-to-Lean route. Do not replace ANVL's type theory or mandate
proofs for ordinary programs because a comparator makes attractive claims.

## Existing assurance: what must improve first

[Decision 0037](../../spec/decisions/0037-bounded-mechanized-assurance-bridge.md)
pins test-only Lean 4.33.1. Its [historical results](../mechanized-assurance-001/mechanization-results.json)
record seven theorems, 72 abstract-state checks and eight mutations. Preserve that
checkpoint; it does not establish current compiler correspondence.

The [cleanup model](../mechanized-assurance-001/lean/Anvl/MechanizedAssurance.lean)
defines `panicCleanup completed` as `completed.reverse`; its theorem proves that
equality and repeats the input's no-duplicates premise. This captures a desired
list policy, not an operational theorem about Rust cleanup events. Short or
definitional proofs are legitimate, but theorem names/counts must not exaggerate
their guarantees. **Review recorded:** the subsequent
[seven-statement audit](assurance-screening.md) reviews premises, conclusions,
mapping omissions and mutation-test logic, with a bounded current replay.
**Still pending:** strengthen actual operational correspondence and distinguish
semantic mutation rejection from setup/compiler failure before broader claims.
Inspect actual cleanup transitions if that target is selected; do not silently
rewrite frozen results or assume the premise.

The 2026-09-29 [Idris/Koka screening](evaluation-abstraction-screening.md) further
requires explicit accounting of trusted totality/cast primitives and excluded
state classes. An annotation such as total and a theorem over immutable core
states are not evidence for arbitrary foreign calls, mutable cycles or resource
completion. Add assumed-proof and out-of-model-state controls at the existing
B10 review; this neither expands Decision 0037 nor modifies its frozen results.

## Pending implementation comparison

Owner: PROCESS-018 integrator for routing/review; the existing B10 mechanized and
certified-lowering work owns execution at its next explicitly selected checkpoint.
This does not preempt the LOG application sequence. Before execution, amend the
0037 experiment boundary through its existing owner gate: its original scope
excludes these numeric/implementation obligations. Documentation approval is not
approval to install Aeneas, upgrade Lean or introduce a production verifier.

Initial candidate: the numeric operation boundary in
[Decision 0048](../../spec/decisions/0048-checked-count-fixed-width-shifts.md).
Reuse current runtime, constant-evaluation and SSA witnesses. Do not imply that
this qualifies full source lowering, evaluation order or Wasm/native emission.

1. Audit the existing proofs, then freeze an independent mathematical contract,
   actual Rust target/revision, exact widths/count types, input representation,
   theorem statements and falsifiers before constructing proofs. Distinguish
   valid values, invalid counts and malformed typed inputs. Model unsigned bit
   loss and signed interpretation without importing the host's shift masking.
2. Compare the unchanged literal-oracle/differential baseline with two bounded
   designs: (A) a small Lean-defined checker with a soundness theorem, consuming
   exact actual-operation inputs/results or later before/after IR and evidence;
   (B) Aeneas translation of the selected real Rust function, only if the supported
   subset and separately approved dependency budget fit. Do not rewrite the
   production function just to make a toy translation pass. No candidate wins yet.
3. State what connects the theorem to production: input/output decoding, exporter,
   operation semantics, checker execution and version/target identity. A generated
   model or finite Rust/model agreement is not a proof of that whole connection.
   For A, acceptance must imply the specified relation in the encoded model; an
   AST-to-AST theorem still leaves parsing, later lowering and execution outside.
   The 2026-09-29 [Lustre/Vélus review](../../research/languages/lustre.md) adds a
   concrete check: identify the actual entry point and host/simulation driver,
   not only the verified compiler's name. Its documented simulation entry point
   is outside the proved-entry guarantee. This strengthens boundary accounting;
   it neither amends Decision 0037 nor authorizes a new proof-tool dependency.
4. Test invalid inputs and faults independently: negative/huge counts before
   narrowing, count equal to width, wrong signed extension, accidental overflow
   on bit loss, altered signedness/width, omitted operation, stale evidence and
   changed law. Weak specifications must be challenged, not repaired by changing
   the implementation's expected answer. Rejections need the intended reason;
   tool failure, unsupported input and timeout are not successful verification.
5. Freeze time/memory/proof-size/search limits and at most two candidate attempts
   in the amended preregistration. Record theorem dependencies, unsupported cases,
   proof/maintenance effort, cold/warm checking costs and unique defect detection.
   Stop on mismatch, budget exhaustion or no useful guarantee beyond the baseline.
   Retain negative outcomes and use the existing evidence/decision workflow.

Promotion requires a meaningful theorem plus a reviewed production connection,
not a theorem-count target. Keep tests, independent semantics, measured resource
checks and RELEASE-001 review. No whole-language, machine-code or performance
correctness claim follows. An eventual compiled checker also trusts its compiler
and runtime unless separately qualified; this must not disappear from reporting.

## Other Bend 2 ideas: shared routing, not feature duplication

Observed mechanisms below come from the guide unless another source is named.
The trials and selection criteria are our proposals. **All are unrun.**

| Mechanism worth comparing | Existing home / activation | Discriminating ANVL trial and caution |
| --- | --- | --- |
| Human-owned laws and separate proofs | F24/F34, B6/B8/B10, P02/P04; after implementation correspondence | Compare tests/property tests/proofs on one algorithm with frozen requirements, including an intentionally incomplete specification. Measure escaped defects, repairs, tokens and cost. Protect referenced definitions as well as the law file against weakening. |
| Erased, affine and reusable quantities; ownership-polymorphic containers | F15/F19/F24/F28, B4/B5, Idris comparison | Compare one-use resources and proof-only parameters against ordinary ownership/generics. Check illegal sharing, binary/runtime erasure, copy/refcount costs and annotation burden. Reject leaks of erased data into runtime decisions; no new quantity syntax is selected. |
| Unique arrays with in-place updates | F04/F19/F21, B2/B5, existing array allocation evidence | Compare an owned-update pipeline with current Copy arrays and an explicit copy baseline. Measure allocations, alias rejection and whole-pipeline cost. Preserve ANVL bounds behavior; Bend's wrapping indices are not adopted. |
| Compile-time function templates | F07/F15/F28, B3/B4, RI-TYPED-STAGING/RX-BOUNDED-SPECIALIZATION | Compare a map/filter kernel using specialization, closures and ordinary inlining. Measure code growth, compile time, runtime and diagnostics; do not infer a universal zero-overhead result. |
| Parallel call structure and CPU/GPU execution | F25/F26/F33, B5/B10, RI-DATAFLOW-IR | Compare sequential, explicit fork/join and compiler-assisted designs on balanced and irregular kernels. Include scheduling, atomic sharing, transfers and cleanup costs. Preserve failure/effect order; unavailable GPU evidence remains unavailable. This is not a substitute for the shared-object concurrency plan. |
| Generalized `do` sequencing | F07/F23/F24, B3/B6, Koka/effect comparison | Compare result/optional pipelines against explicit propagation and existing closed effects. Check evaluation and cleanup order, error provenance, diagnostics and readability. Library-level ergonomics do not grant host authority. |
| Bundled guide, API queries and consistent names | F30/F32/F34, B7/B8, P01/P09 | Compare a frozen, version-matched command/API reference with ordinary documentation on the same cold-start task. Measure correctness, lookup/repair effort and tokens. More annotations may help checking but hurt density; compare total task cost. |
| Content-addressed packages | F18/F31, B9, Unison/P05 | Reuse the hermetic two-package upgrade/rollback trial. Test integrity, invalidation, licenses and authorization separately; a content hash is not publisher identity, trust or compatibility. No registry/publishing action follows. |
| C/JS adapters and pure application-state/view decomposition | F22/F27/F30/F33, B7/B8, host boundaries/proof applications | Compare two host adapters for one bounded application and replay its state transitions. Test ownership transfer, cleanup, cancellation and deterministic replay. The effects notes disclaim ABI stability; copying internals or a whole GUI stack is not the proposal. |

Do not copy Bend's experimental theory, mandatory termination restrictions,
sharing limitations or runtime policy wholesale. They motivate alternatives to
test under ANVL's existing contracts, not automatic superiority. Relevant future
programmer-facing laws must distinguish proved, tested, unsupported and unknown;
timeout or missing proof must never produce a verified result.

## Integration and upkeep

[CONTRIBUTING](../../CONTRIBUTING.md) owns the proof-quality review rules;
[the comparison register](../../research/feature-comparison-and-prospects-2026.md)
routes this comparator into existing F/P IDs and B batches. Keep this dossier's
dated observations separate from later pinned results. PROCESS-018 remains open;
historical reading inventory and qualification evidence are not rewritten.
Documentation validation is structural/manual review, not execution of these
experiments, an independent proof audit or additional production qualification.
