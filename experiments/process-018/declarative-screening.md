# Declarative analysis and reactive-state screening

2026-09-29, PROCESS-018 C1. Sources and inspected limits are in
[Prolog](../../research/languages/prolog.md),
[Datalog/Souffle](../../research/languages/datalog-souffle.md) and
[Lustre](../../research/languages/lustre.md). This dossier owns shared derived
comparisons and a bounded replay of current ANVL analysis tests, not new language
syntax, a production rule engine or real-time qualification.

Subsequent checkpoint: [B8 executed the finite-query comparison](tooling-query-review.md).
The original screening/replay and unexecuted-outline descriptions below retain
their capture-time scope. B8 supplies graph/source correspondence, costs, faults
and handoffs; optimized persistent deletion, reactive runtime and human explanation
benefit remain unexecuted. No Prolog/Souffle runtime was installed.

## What these mechanisms do not collapse into one another

The following are our worked boundary cases and development consequences. No new
candidate implementation or cross-language speed comparison has been executed.

| Mechanism / relationship | Discriminating example | Existing consequence / owner |
| --- | --- | --- |
| Demand-driven tabled search and bottom-up closure are alternative evaluation strategies, not identical resource policies | A graph has a small queried component and a large disconnected component. Demand-only work may avoid irrelevant facts; a full closure must still answer every required query. | B6/B8/B10, HC-DECLARATIVE-FIXPOINTS: compare the same requested output, completeness and diagnostic contract, not partial results against a complete baseline. |
| Finite rule syntax does not imply finite execution | A rule constructs successively larger values, or keeps generating answers. Truncating search can leave a required fact undiscovered. | B6/B8: freeze the admissible fragment and independently bound work, facts, terms and explanation output. Incomplete is not false, safe or approved. |
| A conclusion's truth and its retained explanation have different update obligations | There are two paths A-B-D and A-C-D. Removing B-D leaves A-D reachable; removing C-D afterward makes it unreachable. | B8/B9: insertion-only caches and deleting a result when just one witness disappears are both wrong. Test last-support removal, alternate support and cold recomputation before incremental claims. |
| Negation, absence and authority are different | `not denied(x)` with an incomplete or stale deny relation is not permission. A negative cycle can be undefined under one semantics and rejected under another. | B6/B8/P02: preserve explicit complete-input/three-valued/rejected distinctions and host grants; do not import closed-world inference as authorization. |
| Minimal explanation is not necessarily unique, canonical or a complete justification for absence | Two equal-depth proofs exist. A bounded explanation showing one branch must not claim all alternatives or every reason a tuple is absent. | B8/P01/P03: bind explanations to rule/input versions; declare truncation and tie policy before canonical identity or replay claims. |
| A stream's absence is not a false Boolean or a base-clock tick | For base values `[true,false,true,true]` sampled only at zero-based indices 1 and 3, a first-sample-false rising-edge detector emits `[absent,false,absent,true]`. Updating its previous sample at index 2 incorrectly makes its last output false. | B5/B7: explicit clock, initialization and reset traces before a reactive domain pack. This is a proposed contract example, not ANVL stream syntax. |
| Logical determinism, compiler trace preservation and physical timeliness are separate evidence | A deterministic transition finishes after the next input deadline, or a simulation wrapper falls outside the compiler's theorem. | B5/B7/B10: simulation checks functional traces; target timing and theorem-to-entry-point coverage need their own evidence. No deadline or verified-wrapper claim from source-level determinism. |

Reuse the existing historical IDs and accepted analysis/effect/authority paths.
Prolog tabling is not the same as Souffle's stratified rules, nor is either a
synchronous clock semantics. A future ANVL integration may be an internal engine,
library or domain adapter rather than three new public language features.

## Registered current-analysis replay

Frozen before running, 2026-09-29. Six **existing** source-to-analysis tests exercise
relevant current guarantees. They are not a new TDD cycle, a rule-engine benchmark,
a proof of general termination, or execution of Prolog/Souffle/Lustre. No matching
commands were found on the current Windows PATH; no installation is attempted.

- Tool: repository Rust 1.96.0, commit
  `ac68faa20c58cbccd01ee7208bf3b6e93a7d7f96`, Windows x86_64 MSVC, debug tests.
- Two serial Cargo invocations, `--locked --offline`, one test thread, exact names
  below. At most one attempt each; stop after an unexpected failure. Supervised
  build/run stop budget 180 seconds per invocation, not a hard OS time/memory cap.
  No performance, memory or cross-platform result is claimed.
- Fixed in-memory source fixtures; no generated search or source edits. Normal
  Cargo artifacts only. Expect exactly two resolver tests and four type/effect
  tests, all passing; zero selected tests is a setup failure, not evidence.
- Selected-source binding: the same 261-path recipe specified in
  [the earlier replay](interactive-screening.md#bounded-replay-registration),
  freshly checked root
  `f34f3cd2ed1fb4032253c0f70eff9c4515f222fb0b2241a2eb27a1342b06698e`.
  Recheck afterward; this is not a hermetic build manifest or clean-checkout claim.
- `crates/anvl-resolve/tests/resolution.rs` SHA256:
  `6d6343dfe4dbc4002694f8db15e6c1b8d025530cd27d35c0220a108609942a95`.
- `crates/anvl-type/tests/effect_contract_resource.rs` SHA256:
  `6f98e6312a34a02c10bccd4788326881cd1f7b474be1b4fc5ced077a7ad9eb9d`.

| Test target / exact name | Oracle and honest scope |
| --- | --- |
| anvl-resolve / resolution / `a_grounded_reexport_cycle_converges_and_preserves_identity` | Both cyclic reexports resolve to the actual declared Seed symbol; graph accepted. Checks referent identity, not arbitrary cycle termination. |
| anvl-resolve / resolution / `diagnoses_missing_names_ungrounded_cycles_and_module_mismatch` | Literal diagnostic sequence N2004, N2001, N2001, N2001 for the fixed invalid graph. No invented binding from an ungrounded cycle. |
| anvl-type / effect_contract_resource / `omitted_private_effects_reach_a_recursive_least_fixed_point` | Three mutually recursive functions each acquire exactly the literal Panic effect. |
| anvl-type / effect_contract_resource / `effect_work_uses_the_existing_operation_budget_without_partial_acceptance` | One below the complete run's observed operation count yields T3007, no build acceptance and no usable declaration types. The threshold is implementation-derived; rejection semantics are independently asserted. Not a proof of the exact phase exhausting its budget. |
| anvl-type / effect_contract_resource / `causal_diagnostics_obey_explanation_and_response_budgets` | Fixed low explanation/response budgets reject with T3007 and no usable declaration types. |
| anvl-type / effect_contract_resource / `explicit_callee_summaries_are_requirements_not_body_guesses` | An empty body with an explicit I/O requirement still propagates I/O to its caller; the contract is not replaced by a body heuristic. |

The rejection cases are existing input/budget negatives, not fresh mutants or a
mutation score. Source fixtures and helper flow were inspected before selection.
Literal expected effects/diagnostics and named referents are not generated from
the returned analysis. The budget-edge fixture's adaptive threshold is expressly
separate from those oracles. No test here covers incremental fact deletion,
three-valued logic, clock behavior, weak memory or target deadlines.

## Development handoff and future comparisons

1. **Retain/reuse now, B6/B8:** current bounded Rust analysis and explicit failure
   on exhausted admission/analysis budgets. Reopen on a real contract failure;
   declarative notation alone is not a reason to replace a working engine.
2. **Compare before a rule-engine/incremental interface commitment, B6/B8/B9/B10:**
   ordinary Rust recomputation/worklist, a finite stratified declarative engine,
   and a synthesized demand-driven query layer with independently checked finite
   derivations. Same effect/dependency query, requested closure and complete input
   snapshot. Include empty/disconnected graphs, grounded/ungrounded cycles,
   alternate-proof deletion, last-support deletion, negation cycles, growing
   values and exhausted budgets. Literal small-graph answers plus a structurally
   separate full-recompute oracle; malformed/omitted-premise/stale-rule controls.
   Stop on wrong, stale or silently incomplete output. Compare whole and demanded
   queries, retained facts/bytes, build/latency, edit cost and explanation quality
   only under equal contracts. New dependencies or public semantics need approval.
3. **Compare explanation delivery at the same B8 consumer:** complete reference
   derivation, bounded expandable explanation, and compact data projection. Check
   proof edges against actual rule/input identities; test two minimal witnesses,
   missing premises, truncation and explicit non-existence scope. Score correct
   repair effort and coverage, not shortest trace alone. Do not trust a generator's
   proof label as a verified certificate. Any agent evaluation needs scoped consent.
4. **Domain experiment later, B5/B7 with RI-SYNCHRONOUS-DATAFLOW/M6/proof-applications:**
   explicit sequential state-machine baseline, structured task/stream alternative,
   and a clock-checked domain description lowered to the same transitions. Same
   initialized counter/debouncer, sampled edge and reset-priority contract. Use
   independent tick tables; seed wrong first tick, base/subclock confusion,
   instantaneous cycle, overflow, duplicate/missing event and late arrival.
   Freeze overload/deadline policy before any physical trial. Functional simulation
   is feasible before boards; it cannot satisfy the existing two-board timing
   obligation. Keep library/domain reuse viable; no universal concurrency mandate.
5. **Proof boundary review, B10:** reuse the existing bounded assurance and
   certified-lowering work. Identify exactly which input language, passes, entry
   point, host wrapper, operators and preconditions a theorem covers. The Lustre
   record's Vélus example supplies a concrete wrapper-boundary check, not a new
   proof-tool dependency or approval to expand Decision 0037.

Items 2-5 are **unexecuted outlines, not preregistrations**. At their named consumer
gate freeze supported implementations, revision, input corpus, target, numeric
work/time/memory/sample limits and attempts. The current compiler/effect consumers
exist, so the next B6/B8 review must decide whether an isolated finite-fragment
comparison is worth running; it may not defer all analysis work until source
concurrency. Reactive runtime semantics, devices and proof-scope changes retain
their actual prerequisite gates. Modern agents can propose rules or explain
traces, but cannot waive missing premises, exhaustion or hardware assumptions.

## Results

Executed 2026-09-29. [Exact commands and retained output](declarative-screening-results.txt):
two resolver tests and four type/effect tests passed, zero failed, 22 filtered.
One attempt each; no repair or retry. Both invocations completed inside the
supervised stop budget. The selected 261-file source root is unchanged afterward.
Pre-execution registration SHA256 was
`9efc8d76b6449a8fc62d603b4d0a84b14064d7fa6d11d1293d5a149781d501b8`;
this section was appended after execution, so the current dossier hash differs.

The replay supports the named current guarantees only: grounded identities,
rejected missing/ungrounded names, recursive effect propagation, declared callee
requirements, and no accepted partial analysis after budget exhaustion. The
adaptive budget case retains its implementation-derived threshold limitation.
No foreign engine, incremental-delete, reactive-clock, resource-performance or
physical-timing result follows. Future comparison outlines remain unexecuted.
C1 screening does not close a B-batch deep review or approve an implementation
candidate. Full interaction/coverage reconciliation remains campaign work.
