# Implementation-closure checkpoint

Status: complete at bounded delivery scope; final evidence tracked
in [delivery results](../delivery-closure-001/results.json). This follows the owner's request to turn the
design audit into working, useful software with TDD and proportionate research.
Use existing task/evidence records; do not build another tracking system.

## Outcome and order

One source-written telemetry-validation component, exercised through the checked
source, reference, SSA and portable paths, plus a secure and usable change workflow
and bounded recovery evidence. Report correctness, failures and costs together.
Keep successful compiler machinery; change only demonstrated gaps. Native M3-001
remains the next accepted native stage after this closure checkpoint.

| Task | Concrete obligation | Completion evidence |
| --- | --- | --- |
| [DELIVERY-001](../../tasks/DELIVERY-001.json) | Honest planned-task lifecycle and current audit reconciliation | Fail-first gate controls, accurate summaries, Windows/Ubuntu checks and full repository gate |
| [DELIVERY-002](../../tasks/DELIVERY-002.json) | Useful source-written bounded telemetry validator | Complete: frozen contract, independent reference/SSA/Wasm expectations, rejection/mutation tests on Windows and Ubuntu, and the full Windows repository gate |
| [DELIVERY-003](../../tasks/DELIVERY-003.json) | Diagnose impact-review and workflow-adherence failures; close a secure change path | Complete at bounded scope: deterministic committed-source workflow, explicit repair-boundary routing and two fresh instructed participants; no productivity claim |
| [DELIVERY-004](../../tasks/DELIVERY-004.json) | Map and test current recovery promises | Decision 0045 qualified; 35 service tests per environment, individual property audit, current adapter and full integration pass |
| [DELIVERY-005](../../tasks/DELIVERY-005.json) | Integrate, measure and close the delivery goal | Useful source and exact committed edit execute; source/wire/artifact/process/memory costs measured, unavailable tokens explicit; closure-audit.md records all findings, deferrals and exact M3 handoff |

001 precedes the other work; 005 depends on 002, 003 and 004. Independent checks
may run concurrently, but no production contract or source acceptance is promoted
before its necessary approval. A blocked required outcome keeps the goal incomplete.

## Findings reconciled

| Finding | Present evidence, not aspiration | Action / boundary |
| --- | --- | --- |
| Language pieces are real but the executable source subset is small | `anvl-elaborate`, reference/SSA interpreters, `anvl-wasm`, quickstart and M2 source tests | 002 exercises a useful program and implements only the minimum missing approved constructs |
| Early vertical is largely Rust-hosted language tooling | M1C-003 verified-change proof; not a substantial application authored in ANVL | 002 provides the source component; 005 integrates it before broad proof-product expansion |
| Current audit prose wrongly said the agent study was unscored | [Scored results](../agent-usability-001/results.json): 239 scored cells plus one missing; C0 63/100, C2 65/100, exact 95% paired interval 0 to 5 percentage points | 001 corrects current summaries, preserving frozen historical evidence; retain C0 |
| Transaction usefulness was not demonstrated | C2 minimum workflow 0/100; impact review 0/20 in both primary conditions | 003 diagnoses separately. Original confirmatory corpus, analysis and scores stay frozen; a new evaluation cannot reuse them as fresh held-out evidence |
| Repair authority has an intentional boundary | Complete-build semantic anchors reject type-invalid repair bases; sealed typed holes are a bounded exception | 003 compares retain-and-route, narrow diagnosed anchoring and broader repair. No silent authority expansion; validation is not functional correctness |
| Recovery code exists but broad language sounds stronger than individual evidence | Protocol implementation/tests and stabilization addendum; no semantic cache to heal | 004 maps each property to actual observations, quarantine vs operational recovery and explicit later triggers |
| Session-state inspection found unbounded retained IDs | The [recovery evidence](../recovery-closure-001/results.json) preserves the original probe and real TDD fixes, followed by cap/identity/negotiation/epoch controls | Decision 0045 is qualified in protocol 0.4.2. DELIVERY-004/005 consolidation, integration and measurements are complete at bounded scope; this is not a full-service safety proof |
| Historical ideas are researched, not all implemented or shown useful | 51-item recovered-ideas portfolio with different dispositions and activation stages | Mapping below; research is neither implementation nor an obligation to ship every idea |
| Density and efficiency lack representative application measurements | Earlier token/byte proxies, one model's aggregate usage and narrow benchmark samples | 005 records real tokenizer identity where available and source/wire/task, memory/runtime/artifact costs separately; missing is not zero |

## First program: freeze before implementation

Candidate: a pure bounded telemetry validator taking `u8` readings and bounds plus
boolean validity flags, returning explicit small outcomes for valid, unavailable,
malformed-range and out-of-range input. It is a portable decision component, not
a sensor driver, flight-certified system, server or runtime family.

002 must freeze exact precedence when multiple conditions fail, inclusive bounds,
all input domains, and the command/result format before production changes. Use
existing checker-owned facts and semantic operations. Compare direct semantic
short-circuit lowering with conditional desugaring; prefer reuse with the clearest
observation/provenance correspondence. Arithmetic checks must include overflow,
division-by-zero and skipped-versus-taken panic paths where exercised.

Comparison and lazy boolean operators already have specified language meaning,
but support in the executable source or Wasm profile must be checked against its
accepted bounded contract. Record an exact owner proposal if widening that contract
is required. Do not add a runtime, numeric type, source syntax, external capability
or ABI simply to make the example possible. Tests compare complete observable
outcomes, not only successful return values. Reject unsupported cases explicitly.

## Historical-idea activation reconciliation

The frozen [portfolio](../../research/recovered-ideas-portfolio-2026.json) contains
7 process adoptions, 5 ideas classified embodied, **15** near experiments,
20 later experiments, 2 deferrals and 2 core declines. Count the item dispositions;
the older near-experiment summary list has only 13 entries. Preserve the original
record; this checkpoint supplies follow-up disposition, not retrospective proof.

| Current-stage item(s) | Present baseline | Next evaluation / explicit trigger |
| --- | --- | --- |
| RI-TYPESTATE, RI-SESSION-PROTOCOLS, RI-TEMPORAL-SPECS, RI-FINITE-MODEL-CHECKING; RX-TYPED-TEMPORAL-PROTOCOLS | Runtime protocol state/validation and bounded test sequences; not automatically a generated typestate or model-checking result | 004 maps current safety/recovery properties and sequence coverage. Generated typestate vs runtime checking remains an experiment before promoting a new protocol representation, or at M6 concurrency; retain runtime baseline unless evidence justifies replacement |
| RI-INCREMENTAL-ATTRIBUTES, RI-INCREMENTAL-VIEWS, RI-PERSISTENT-STRUCTURES; RX-INCREMENTAL-SEMANTIC-TRUTH | Current semantic builds recompute; source snapshots are not proof of an incremental semantic cache | 003/005 measure the actual workload first. Defer cache machinery until measured rebuild/reuse cost warrants a separately bounded full-recompute comparison; require stale-fact, memory and invalidation tests before promotion |
| RI-MVCC | Exact-snapshot one-document in-memory compare-and-apply, not durable multi-document transactions | 003 checks stale/conflict/replay behavior. Durable/MVCC storage activates at M7 or a proposed multi-document contract, not this component |
| RI-CONSTRAINT-DIRECT-MANIPULATION, RI-PROGRAMMING-BY-DEMONSTRATION, RI-STRUCTURE-EDITOR, RI-FRAMES, RI-VERSION-SPACES; RX-HUMAN-AGENT-AUGMENT | Bounded queries, structural operations and typed-hole handling; no demonstrated mixed-interface or genuine human advantage | 003 addresses actual task/interface failures; 005 measures the bounded workflow. New synthesis/example interfaces or human-comprehension claims require a separately frozen comparison against ordinary source tools before promotion; later general tools activate at M7 |
| RI-CERTIFIED-LOWERING | Independent semantics, bounded bridge/probes and differential execution, not a certified whole compiler | 002 preserves correspondence on its source slice; production native evidence belongs to M3. Proof-carrying validation remains optional under Decision 0044 unless a later approved assurance contract requires it |
| RI-EXPLANATION-LEARNING | Research hypothesis, not a current-stage implementation | Its item names M7/ADOPT0/COMP0 despite the near label. Activate before explanation-learning promotion there; do not add learning machinery to this checkpoint |

The 7 process adoptions and 5 embodied items still require the existing task's
concrete evidence whenever used; their labels do not certify every later product.
The 20 later ideas retain their named milestones, the 2 deferrals their revisit
triggers, and the 2 core declines their recorded rationale. Reopen only for a new
measured failure, changed requirement or credible comparative evidence. Do not
convert the whole portfolio into mandatory implementation work now.

## Measurement, stop rules and handoff

- TDD for behavioral changes: retained failing check, smallest implementation,
  the same passing check, independent expectations and fault controls. Documentation
  uses validation-first unless coupled to a behavioral gate change as in 001.
- Research resolves an actual uncertainty: prefer normative ANVL assets and primary
  external sources; write why an alternative was rejected, not a bibliography alone.
- Use Windows and Ubuntu/WSL for the bounded reproductions. They are two environments
  on one machine, not two independent hardware architectures or independent reviewers.
- Preserve the original agent study. Deterministic workflow tests show capability,
  not agent adoption; any fresh participant study needs an uncontaminated participant,
  frozen successor tasks and disclosed identity/cost/limitations. No researcher acting
  as the fresh participant and no paid service without approval.
- Record negative or neutral comparisons. Simplify or retain the baseline when the
  proposed mechanism adds costs without demonstrated value; do not tune away failures.
- Completion requires a reproducible useful source/change/recovery path and at least
  one real gap or unnecessary cost closed. It does not require winning a benchmark,
  implementing every researched idea, native production, public release or certification.
- 005 updates this plan, the handbook and task/evidence records with achieved scope,
  remaining approval/dependency gates and exact fixtures handed to M3-001. No milestone
  or external-review gate is waived. Commit or push only when separately authorized.
