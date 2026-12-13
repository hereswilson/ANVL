# ANVL progress

Generated view — edit the owning records, not this file. After reviewing changes,
run `pwsh -NoProfile -File tools/design-check.ps1 -RecordReview` to cascade the
updates into this dashboard and the documentation snapshot. Normal checks are
read-only and reject a stale view; there is no background watcher.

This reports recorded status, not newly executed tests. Task completion is bounded
by its acceptance contract; it is not full-language, native-backend or release
completion. Quality status is reported separately and is not requalified here.
Counts are bookkeeping, not a percentage of a finished language.

Research-to-delivery connections and current-input gaps are in the
[generated trace report](experiments/process-018/traceability.json), with
[owning routes and evidence watchpoints](research/feature-design-evidence-audit-2026.md#executable-trace-routes).
Its code scopes are not function-level test coverage; stale observations stay
unqualified until their owning checks are reconciled.

## At a glance

[AI-native delivery](#ai-native-delivery) · [Current execution](#current-application-execution) · [Task details](#task-details)
· [Features](#language-features) · [Native roadmap](#native-compiler-roadmap)
· [Programs](#proof-program-portfolio) · [FORGE and Performance Lab](#ecosystem-path)

| Task family | Complete | In progress | Blocked | Planned | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| CONF | 1 | 0 | 0 | 0 | 1 |
| DELIVERY | 5 | 0 | 0 | 0 | 5 |
| DIAG | 1 | 0 | 0 | 0 | 1 |
| LOG | 1 | 3 | 0 | 1 | 5 |
| M0 | 7 | 0 | 0 | 0 | 7 |
| M1 | 1 | 0 | 0 | 0 | 1 |
| M1A | 6 | 0 | 0 | 0 | 6 |
| M1B | 11 | 0 | 0 | 0 | 11 |
| M1C | 3 | 0 | 0 | 0 | 3 |
| M1D | 2 | 0 | 0 | 0 | 2 |
| M1E | 4 | 0 | 0 | 0 | 4 |
| M1F | 7 | 0 | 0 | 0 | 7 |
| M2 | 7 | 0 | 0 | 0 | 7 |
| M3 | 1 | 1 | 0 | 0 | 2 |
| NAME | 1 | 0 | 0 | 0 | 1 |
| PROCESS | 14 | 4 | 0 | 0 | 18 |
| RELEASE | 0 | 1 | 0 | 0 | 1 |
| SRC | 1 | 0 | 0 | 0 | 1 |
| UPGRADE | 2 | 0 | 0 | 0 | 2 |

85 task cards. Milestone gate completion is not completion of every subsequent implementation slice.

## AI-native delivery

**4 demonstrated, 6 partial, 1 planned, 2 trials, 3 deferred, 3 declined.** [Update the comparison register](research/feature-comparison-and-prospects-2026.md#ai-native-delivery).

**Next for agent tooling** — show a reviewer one concrete behavior change in
[the telemetry validator](examples/telemetry-validation/validator.anvl) even
when its signature and effects stay fixed. Then try the same workflow on
[stats](examples/stats/main.anvl) with a changed positive integer limit.
Ordinary programs and fast feedback remain the development priorities.
Compare authoring views after the report works. Try an external model checker
on worker histories before designing simulation for concurrent applications.

These outcomes follow the [existing feature and experiment routes](research/feature-design-evidence-audit-2026.md#executable-trace-routes).
**Demonstrated** covers only the linked behavior. **Partial** has a working
piece and a named gap. **Planned** has an accepted direction. **Trial** is an
unselected comparison. **Deferred** needs a trigger. **Declined** is outside
the current direction. A closed task alone cannot promote a row.

| Outcome | Status | Evidence and limits | Next check or trigger |
| --- | --- | --- | --- |
| Review changed behavior · P03/B8 | Partial | The [telemetry test](crates/anvl-service/tests/protocol_service.rs) changes the below-range code from 3 to 5 with no new effects. The test supplies the comparison. | Generate a report with a concrete input, old and new results, affected callers, per-function effects, contracts, permissions and unknowns. Catch a missed caller and avoid flagging an unaffected one. |
| Checked source edits · P02/B8 | Demonstrated | The [service tests](crates/anvl-service/tests/protocol_service.rs) cover one open document, checked anchors, external test approval, atomic apply and read-only replay. | Preserve rejection of stale edits, double application and substituted replay input when extending scope. |
| Human, hybrid and agent views · P09/B8 | Partial | [Bounded queries and typed holes](crates/anvl-service/tests/protocol_service.rs) expose compiler facts. A unified editing and review experience is open. | Compare ordinary source, automatic annotations, structured edits and compact views. Keep one readable source, preserve comments and show the exact diff. Test stale context and ambiguous edits. |
| Agent and reviewer benefit · F34/B8 | Trial | The [original study](experiments/agent-usability-001/results.json) recorded 63 vs 65 secure successes per 100. [Tool nonuse and grading defects](experiments/agent-workflow-closure-001/README.md) limit inference. | On matched tasks measure secure completion, tool use, missed changes, false alarms, total tokens per verified change and human review time. Compare prompts and skills against no extra guidance. |
| Fast edit feedback · F32/B8 | Planned | [0052](spec/decisions/0052-build-modes-and-cache-correctness.md) specifies resident checking and cache comparison. [Worker parity](crates/anvl-elaborate/tests/parallel.rs) and [clean builds](examples/basics/bench/README.md) do not establish incremental speed. | Time body, interface and invalid edits through diagnosis and rerun. Compare cached and cold answers. [Targets](examples/basics/PERFORMANCE-GOALS.md) are 300 ms rebuild and 1 s edit to run. |
| Effect and contract checks · F24/B6 | Demonstrated | [Closed effect checks](crates/anvl-type/tests/effect_contract_resource.rs) and [executable contracts](crates/anvl-elaborate/tests/source_contracts.rs) cover bounded inference, rejection and runtime failure. | Preserve rejection of hidden I/O and the failing clause and evaluation order when lowering changes. |
| Project architecture rules · F18/F24/B9 | Partial | [Import visibility](crates/anvl-resolve/tests/resolution.rs) and effect checks constrain programs. Projects still need a way to express allowed dependency directions. | Try a tooling rule on a real application. Reject a visible yet forbidden dependency and a new I/O call hidden by unchanged document-wide effects. Accept a legal neighboring change. |
| Restricted execution · F33/B7 | Demonstrated | [Grant checks](crates/anvl-host/tests/contract.rs) and [worker tests](crates/anvl-host/tests/worker_protocol.rs) cover the test echo capability, bounded execution and revocation. | Preserve committed effects, reject expired or revoked authority and keep cancellation distinct from exhaustion. Qualify OS isolation separately. |
| Agent identity and delegation · P02/P06/B7 | Partial | [Host grants](crates/anvl-host/tests/contract.rs) bind an artifact. [Test approval](crates/anvl-service/tests/protocol_service.rs) does not authenticate a real principal. | At the next action boundary, test principal and tenant changes, narrower delegation, budgets, revocation and lost replies. A proposer cannot authorize itself. |
| Trace conformance · P08/B10 | Trial | [Worker histories](crates/anvl-host/tests/worker_protocol.rs) give a baseline. A temporary Python check at `166936e` matched 90 runs and rejected 288 altered copies. The check was not retained and [Spock](https://github.com/leostera/spock) was not run. | Compare an independent model, TLC and Spock on identical histories. Accept both legal race winners. Reject missing, duplicate, wrong-value and post-revocation effects even with the same final status. Retain the smallest failing input and compare cost. |
| Deterministic simulation · F25–F27/B5 | Deferred | [Scripted host calls](crates/anvl-runtime/tests/live_dispatch.rs) exercise callbacks. The [scheduling comparison](experiments/memory-model-001/concurrency-comparison-plan.md) remains open. | When a real concurrent consumer needs it, control time, randomness, scheduling, I/O and allocation failure. Replay a failing seed against an independent history and check real targets separately. |
| Independent semantic checks · F32/B10 | Demonstrated | [Fixed expectations and a read-to-take mutation](crates/anvl-ssa/tests/independent_semantics.rs) check both interpreters. [Lean coverage](spec/decisions/0037-bounded-mechanized-assurance-bridge.md) has seven scoped obligations. | Keep independent answers and reject meaningful mutants. Extend proofs only with an explicit statement, assumptions and correspondence to executable behavior. |
| Application regressions · F32/B10 | Partial | [CLI tests](crates/anvl-elaborate/tests/programs.rs) cover both signed endpoints. A manual Ubuntu run at `166936e` rejected `[2147483648]` with `OutOfRange(1)`. | Automate that rejection and catch a one-digit limit change. Add property, fuzz or mutation checks where examples miss faults. Keep [quality experiments](experiments/process-018/quality-metrics.md) separate. |
| Predictable resource costs · F19/F33/B10 | Partial | [Affine flow](crates/anvl-type/tests/affine_flow.rs) checks moves. [Storage policy](spec/decisions/0023-profile-explicit-memory-architecture.md) excludes implicit collectors. These facts do not bound latency. | Compare equivalent checked workloads across supported targets. Report shipped bytes including adapters, startup, throughput, p95/p99, peak and steady memory, allocations and unsupported cases. |
| Bounded refinements · F24/B6 | Deferred | [Executable contracts](spec/decisions/0026-bounded-closed-effects-contracts-resources.md) cover a restricted expression set. | When a real invariant repeatedly needs runtime checks, compare a bounded proof with the existing contract. Measure checking time and diagnostic quality. |
| General effect handlers · F24/B6 | Deferred | [Closed effects](spec/decisions/0026-bounded-closed-effects-contracts-resources.md) remain the baseline. | Require an application where ordinary composition fails. Test cleanup, cancellation and authority before considering an extension. |
| Separate agent language · P09/B8 | Declined | [Common operations](spec/decisions/0009-lifecycle-wide-agent-plane.md) support readable source. | Revisit only if compact views lose on verified changes without offsetting human review, safety or maintenance benefits. |
| Code Access Security on every call · F33/B7 | Declined | [Host mediation](spec/decisions/0042-capability-sealed-restricted-host.md) checks protected operations. | Require a specific authority gap that scoped grants, static checks and isolation cannot cover. |
| Temporal logic in Core · P08/B10 | Declined | [Independent assurance](spec/decisions/0037-bounded-mechanized-assurance-bridge.md) keeps proof tools outside ordinary execution. | Keep liveness, history, refinement mappings and probabilistic models in verification tools unless a consumer demonstrates a need for language semantics. |

The December 13, 2026 baseline at `166936e` covered 11 linked suites on
Ubuntu with the CLI enabled. It recorded 152 passes and four ignored cases
(three measurements and one historical probe). Recheck the current tree with
`pwsh -NoProfile -File tools/progress.ps1 -TestOutcomes` from the root
to run the linked Rust suites. The command leaves statuses unchanged. When
behavior changes, revise the affected row, its limits and next check here,
then review and regenerate with `pwsh -NoProfile -File tools/design-check.ps1 -RecordReview`.
Record regressions as well as advances. Tests cannot establish usability,
performance, production isolation or equivalence for all inputs.

<!-- test crates/anvl-service/tests/protocol_service.rs 4B5E85F839D9068865A42473EAA2CC276A56C1923919F0E6A5D1AA6947B0ED27 -->
<!-- test crates/anvl-elaborate/tests/parallel.rs 36B62D887C126987A370487C516F0BF7A53B86E5D5035F5B92CFC6317054931D -->
<!-- test crates/anvl-type/tests/effect_contract_resource.rs 93AFF3757662274058A8B5722FB75CA5A5B24B8F63D057CAC90DAF6565D41117 -->
<!-- test crates/anvl-elaborate/tests/source_contracts.rs 0599D33054899AA1896E841A349290E346D8D27BACC94A2E9EA5FB350D68FCBD -->
<!-- test crates/anvl-resolve/tests/resolution.rs 931CDB70AF3B37089EA6EE134CB64B65730DC9AA95E30E62F039A9216D35283A -->
<!-- test crates/anvl-host/tests/contract.rs 8263927B4BE8B3C71385DFE3EF2D652360339FF0A3C0941FD35F49CEF027797B -->
<!-- test crates/anvl-host/tests/worker_protocol.rs EB6DEAFE8006D3E66478282D42650D64B1E55585D9F821E12EA2024917CAA01F -->
<!-- test crates/anvl-runtime/tests/live_dispatch.rs 2AA7F02FAAC62AEE36910E4CF6581C707876D1FDA9C7FA808ED412507A9E7837 -->
<!-- test crates/anvl-ssa/tests/independent_semantics.rs A58EC8F88B194368A28C7846F580B49B8C8E5891291A1BB2D8F65F434D66F793 -->
<!-- test crates/anvl-elaborate/tests/programs.rs 417E8FA45669A051B72A5EBF63480B061FF45E53EAA9E22ED906D0659A22C844 -->
<!-- test crates/anvl-type/tests/affine_flow.rs 36D275D8D251E30CCD92D23732EE584EDD26ECE035F529985ADEDB7CD9660C42 -->

## Open tasks

Statuses come directly from task cards. Dependency warnings also appear for completed cards below.

| Task | Status | Scope | Dependencies not recorded complete | Recorded quality |
| --- | --- | --- | --- | --- |
| [LOG-002](tasks/LOG-002.json) | in_progress | Connect accepted control flow and data operations needed by a source-written parsing kernel. | none recorded | [pending](evidence/quality/LOG-002.json) |
| [LOG-003](tasks/LOG-003.json) | in_progress | Implement ANVL-source JSON-line parsing, validation, filtering and bounded aggregation. | LOG-002 (in_progress) | [pending](evidence/quality/LOG-003.json) |
| [LOG-004](tasks/LOG-004.json) | in_progress | Deliver the log CLI with an approved minimal streaming host adapter and deterministic output. | LOG-003 (in_progress) | [pending](evidence/quality/LOG-004.json) |
| [LOG-005](tasks/LOG-005.json) | planned | Qualify useful source-written log analysis and publish reproducible results and native handoff. | LOG-004 (in_progress) | not recorded |
| [M3-001](tasks/M3-001.json) | in_progress | Admit checked native inputs and qualify a closed x86-64 Linux target/tool/private-ABI boundary for the bounded log-delivery native path. | none recorded | [pending](evidence/quality/M3-001.json) |
| [PROCESS-015](tasks/PROCESS-015.json) | in_progress | Make the existing indexed-write allocation qualification a live aggregate gate, require per-slice quality review, and audit process enforcement gaps without claiming unimplemented automation. | none recorded | [pending](evidence/quality/PROCESS-015.json) |
| [PROCESS-016](tasks/PROCESS-016.json) | in_progress | Close the process-audit gaps and qualify high-risk existing feature slices through evidence reconciliation, test-first enforcement and measured improvements before further feature expansion. | none recorded | [pending](evidence/quality/PROCESS-016.json) |
| [PROCESS-017](tasks/PROCESS-017.json) | in_progress | Audit self-confirming and vacuous test patterns, strengthen confirmed weak checks, and require oracle/fault-sensitivity evidence at future slice qualification. | none recorded | [pending](evidence/quality/PROCESS-017.json) |
| [PROCESS-018](tasks/PROCESS-018.json) | in_progress | Make the concurrency and soundness comparison actionable, audit planned language capabilities and cross-cutting designs, consolidate document navigation and reusable pressure-test/compiler-testing/migration processes, carry forward source-backed migration lessons and language-selection capability requirements at named consumer gates, and perform the owner-requested line-by-line documentation review with explicit coverage and unresolved findings. Finish audit dispositions, detect unlinked Markdown drift, and generate one cascading progress dashboard from existing task, quality, feature and application owners. | none recorded | [pending](evidence/quality/PROCESS-018.json) |
| [RELEASE-001](tasks/RELEASE-001.json) | in_progress | Obtain a genuine independent technical review of the fixed release candidate and M1F semantic-assurance packet before ANVL's first public release or any independent-review or independent-reproduction claim. | M7-GATE (no task card); ADOPT0 (no task card) | [pending](evidence/quality/RELEASE-001.json) |

## Current application execution

Owner: [LOG delivery plan](experiments/log-cli-001/plan.md#current-execution). Only its current section is reproduced; dated evidence stays dated.

### Approved repository assessment goal — October9,2026

Owner: "ok I approve that goal". Finish the existing repository assessment and
in-scope repairs, not LOG005, the whole language or missing native application
features. Reuse this plan and the [assessment inventory](experiments/process-018/repository-first-pass-2026-10-07.csv).
No new campaign, dashboard, automation, delegation, commit or push is implied.

| Stage | Finish condition | Current state |
| --- | --- | --- |
| 1. Reconcile | Separate fixed, historical, open and missing-capability findings; retain dated evidence | Reconciled queue below; source binding checks accompany each subsequent batch |
| 2. Review | All22 original component areas have named risk, implementation/caller/test coverage, disposition and limits | Complete at the declared bounded cuts;22 areas reviewed, not22 defect-free areas or every line/file. Component profile, current conformance/assurance migration and full gates remain open |
| 3. Repair | Reproduce confirmed existing-contract defects, minimally fix and verify affected consumers | Scoped repairs carried forward; seed migration and current repetition witnesses qualified; conformance migration waits for PRO001 authority alignment approval; Component profile remains owner-gated |
| 4. Reconcile cleanup | Evidence-backed keep/archive/remove recommendations and coherent current links | In progress; retention recommendations below; current generated cascade/link reconciliation pending; no material deletion or relocation without owner direction |
| 5. Validate/handoff | Applicable Windows/Ubuntu gates and an ordered implementation backlog with honest blockers | In progress; strict lint, ten-package group,22 post-kernel elaboration targets and recorded-native gate pass on both hosts; original workspace runs failed only the three separately repaired kernel witnesses; structural navigation constructors completed on both hosts; authority/Component and generated/remaining gate blockers remain |

Each batch follows inspect -> reproduce -> fix -> verify -> record. Preserve the
dirty baseline, frozen failures/results and original approvals. Research only a
named uncertainty it could resolve; reuse primary evidence, consider alternatives
and stop when resolved. Do not rerun unchanged campaigns for freshness. Unsupported
capabilities, unavailable checks and dependent-engine agreement remain explicit
limits. Ask before new semantic/ABI/SDK/authority changes or scope expansion.

Reconciled starting queue (prior pass/fix identifiers are in the inventory):

- **Fixed in their dated scopes:** receipt no-clobber publication, bounded runner
  capture/environment restoration, native lowering boundary guards, per-dispatch
  SDK checks, independent-observation header/count checks, service negotiated
  ingress/container limits, experimental readers/preflight capture and Python
  assertion-disabled test startup. These are not whole-component certificates.
- **Resolved by later scoped evidence:** part31's missing memset by part32;
  Windows admission's live console helper/original pressure-oracle stop by the
  approved detached launcher; part33's stale SDK/call qualification by its approved
  refresh; the following stale historical-gate/live-input metadata by the latest
  repair. Preserve all earlier failures as history, not current blockers.
- **Still open:** actual log CLI sixteen-record ValueElements stop, original
  LOG005 capacity/performance gates, physical stack/accounting qualification,
  parent/post-exit resource measurement limits and risks outside the bounded cuts.
  The latest bounded reviews add a reproduced Component decoder stack abort
  awaiting a profile decision. The Windows ready-binding follow-up is now
  reproduced and repaired; details and distinct evidence levels below.
- **Missing capability, not an existing-contract repair:** native invocation of
  the actual nine-argument/byte-array app, native host integration and native
  Windows execution. This goal classifies these; it does not silently build them.
- **Cleanup limits:** five previously checked snapshots remain path/hash-bound;
  3492 archive-candidate classifications are proposals, not deletion permissions.
  The original census is13024 paths; subsequent file rows do not retcon it.

Frozen component queue ("partial" means retain only the recorded bounded cuts):

| Existing component area | Carry-forward depth / next discriminating review |
| --- | --- |
| anvl-spec | Bounded binding/consumer review complete; escape bug repaired; approved Decision0042 graph freshness reconciled in the specification/supply-chain review below |
| anvl-diagnostic | Bounded origin/repair/projection/counter review complete; later source-position cut repairs newline/boundary mapping |
| anvl-syntax | Bounded encoding/admission, parser/tree/formatter/reparse review complete; parser admission defects repaired; two-host/consumer evidence below |
| anvl-resolve | Bounded explicit graph/identity/privacy/worklist/security/profile/resource review complete; three reproduced defect families repaired below |
| anvl-type | Bounded canonical/generic/operator/storage/constant/ownership/access/effect/pattern review complete; three reproduced admission/counter defects repaired below |
| anvl-semantic | Bounded arena/identity/provenance/materialization/projection/closed-admission review complete; three reproduced defects repaired below |
| anvl-elaborate | Bounded lowering/admission/mutation/observation review complete; nested-comma grouping repair and two-host evidence below |
| anvl-runtime | Bounded value/control/effect/resource review complete; entry-local ceiling repair and two-host caller evidence below |
| anvl-ssa | Bounded verifier/linking/ownership/interpreter review complete; transferred access-origin repair and two-host evidence below |
| anvl-wasm | Bounded emission/admission/codec/caller review recorded; Core guard ordering repaired, recursive Component decoder abort still open |
| anvl-host | Bounded authority/control/engine/worker/transport review recorded; four repaired defect families plus the native ready-binding repair; resource/full-OS qualification remains separate |
| anvl-runner | Bounded configuration/lifecycle/capture/receipt/caller review complete; platform environment-name alias repair and affected two-host checks below |
| anvl-native | Bounded core/tool/producers/transport/caller review reconciled from bound dated evidence and current selected cuts; missing actual app ABI/Windows host and resource qualification separate |
| anvl-change | Bounded record/stage/admission/publication/CLI/caller review complete; trailing-argument, context-limit and caller migration defects repaired below |
| anvl-service | Bounded ingress/lifecycle/snapshot/cancellation/transaction/authority/caller review complete; notification ordering, accepted line endings and response-cap defects repaired below |
| build-and-ci | Bounded aggregate/workflow/historical-consumer and failure-propagation review complete; portability premature agreement publication repaired below; full gate outcome remains stage5 |
| specification-and-supply-chain | Bounded producer/hash/schema/dependency/policy/consumer review complete; approved amendment bindings repaired; older conformance/oracle migration remains open |
| application | Bounded source orchestration/framing/selected decoder/aggregation/order/render/caller review complete; fresh small controller/oracle checks pass; full-profile capacity/performance remains open |
| tests-and-independent-models | Bounded oracle/literal/fault/eligibility/independence/authority review complete; cursor-type, fixed-shift and signed remainder model defects repaired; current corpus/accounting migration remains open |
| navigation-and-research | Bounded entrypoint/status/authority/research-owner/generator/control review complete; stale conformance wording corrected; generated cascade and full structural scan remain stage4/5 work |
| experimental-history | Bounded frozen-input/Git, archived-source/receipt/SDK, producer/restoration and consumer review complete; originals retained, local-only provenance and scope limits explicit |
| delivery-tracking | Bounded task/closure/quality/status/authority/current-consumer review complete; current ARR002 claim gap detected; stale README tuple/pending native reason/duplicate permission corrected; migration/full gates remain |

Next is case-aware conformance migration (including ARR002), then one
coherent documentation cascade and applicable two-host repository gates. Current
M1F uncapped test/adapter accounting, bounded canonical replay and historical/
current source-and-measured-phase budget reconciliation have dated evidence;
the four-case seed envelope is now migrated. Its two new fixtures advance the
broad M1F inventory to343 files; renew canonical accounting once after the
remaining migrations, not after each unrelated fixture edit. The seven actual
Python measurement inputs remain unchanged. The current conformance review
finds a PRO001 seam: its canonical text still says protocol0.4.1 while accepted
Decision0045 and the live service say0.4.2. Owner approval to align the authority
text and regenerate derived records has been requested; no authority is changed.
ARR002 has current executable qualification below but is not yet a promoted
manifest claim. The Component profile decision remains owner-gated and its crash
probe disabled.
The detailed remaining-order and retention recommendations are below; old
batch-local "next" statements are dated evidence, not the current work queue.

### Prioritized implementation handoff (not execution authority)

Assessment blockers and final gates come first: PRO001 authority alignment,
the Component decoder/profile decision, case-aware conformance migration and
one coherent generated-record refresh. Neither critical issue is an accepted
deferral. The following backlog preserves application-first priority; it is not
permission to implement these items in this assessment goal.

| Order | Existing owner / work | Observable finish and reason for priority |
| --- | --- | --- |
| 1 | [LOG-002](tasks/LOG-002.json), [LOG-003](tasks/LOG-003.json), [LOG-004](tasks/LOG-004.json) -> [LOG-005](tasks/LOG-005.json) | Requalify current source/adapter behavior against the independent corpus, resolve the actual sixteen-record ValueElements stop, and meet the declared correctness, capacity, runtime/memory and user-facing limits on Windows/Ubuntu. Diagnostic-limit success and a larger cap do not close the delivery gate. This produces the first substantial usable application. |
| 2 | Developer alpha: [existing A0-A5/R01-R12 methodology](experiments/log-cli-001/plan.md#developer-alpha-delivery-methodology--2026-09-09) | Both declared workloads and required rows pass on supported routes with reproducible install/build/run/test instructions, actionable failures and honest limitations. LOG-005 alone is not broader alpha completion. |
| 3 | Performance Lab feedback loop | Select a bounded runnable workload and compare independent outputs, costs and regressions in both directions. Accept measured useful improvements, not an assumed rewrite or frontier-performance claim. Alpha provides the real workload and developer workflow to evaluate. |
| 4 | Bounded FORGE integration | Prove one explicitly supported toolchain/interop workflow with reproducible commands and security/resource boundaries before expanding the one-stop-tooling idea. No universal package/toolchain support claim or new framework is implied. |

The separate [M3-001 native track](tasks/M3-001.json) remains in progress;
follow its [existing native delivery plan](experiments/log-cli-001/native-delivery-plan.md), not a new
sequence. Actual-app nine-argument/byte-array invocation, host integration and
Windows native execution are missing capabilities, not repaired by scalar IR or
private Linux evidence. They are not newly imposed LOG-005 prerequisites; new
ABI/profile/backend scope still requires its own approvals. Broader language
features and self-hosting retain their existing roadmap/research owners rather
than becoming prerequisites for the first application. Physical-target claims
need actual hardware evidence, and [RELEASE-001](tasks/RELEASE-001.json)
still requires independent review before public release. None is certified here.

## Task details

<details>
<summary>All task cards and dependency warnings</summary>

| Task | Status | Scope | Dependencies not recorded complete | Recorded quality |
| --- | --- | --- | --- | --- |
| [CONF-001](tasks/CONF-001.json) | complete | Separate normative conformance obligations from per-implementation coverage and provide an authority-pinned Stage-0 claim path. | none recorded | not recorded |
| [DELIVERY-001](tasks/DELIVERY-001.json) | complete | Enable honest planned-task records using the existing gates, reconcile current-stage audit findings and stale summaries, and bind every finding to a concrete delivery task or explicit later trigger without claiming implementation completion. | none recorded | not recorded |
| [DELIVERY-002](tasks/DELIVERY-002.json) | complete | Demonstrate a bounded telemetry-validation component written in ANVL source; connect the needed already-specified u8 comparisons and boolean short-circuit operations through checker-owned elaboration, reference execution, verified SSA and admitted Wasm. | none recorded | not recorded |
| [DELIVERY-003](tasks/DELIVERY-003.json) | complete | Resolve the known agent-workflow delivery gaps with diagnosed causes, deterministic end-to-end change/review demonstrations, minimal fixes and a separate fresh evaluation without altering the frozen M1E-004 results. | none recorded | not recorded |
| [DELIVERY-004](tasks/DELIVERY-004.json) | complete | Close the compiler-service recovery evidence gaps by mapping all nine stabilization properties to current code, exact tests, explicit non-applicability or bounded follow-up work, and distinguishing safe quarantine from useful recovery. | none recorded | not recorded |
| [DELIVERY-005](tasks/DELIVERY-005.json) | complete | Integrate the useful source component, secure change workflow and recovery evidence; measure their costs and close the delivery checkpoint with accurate capability and limitation reporting before broader M3 implementation. | none recorded | not recorded |
| [DIAG-001](tasks/DIAG-001.json) | complete | Assign stable diagnostics to the already-specified UTF-8 BOM rejection and bare-CR portability warning before implementing the source reader. | none recorded | not recorded |
| [LOG-001](tasks/LOG-001.json) | complete | Freeze the streaming log CLI contract, acceptance corpus, capability-gap map, research alternatives and approval boundaries. | none recorded | not recorded |
| [LOG-002](tasks/LOG-002.json) | in_progress | Connect accepted control flow and data operations needed by a source-written parsing kernel. | none recorded | [pending](evidence/quality/LOG-002.json) |
| [LOG-003](tasks/LOG-003.json) | in_progress | Implement ANVL-source JSON-line parsing, validation, filtering and bounded aggregation. | LOG-002 (in_progress) | [pending](evidence/quality/LOG-003.json) |
| [LOG-004](tasks/LOG-004.json) | in_progress | Deliver the log CLI with an approved minimal streaming host adapter and deterministic output. | LOG-003 (in_progress) | [pending](evidence/quality/LOG-004.json) |
| [LOG-005](tasks/LOG-005.json) | planned | Qualify useful source-written log analysis and publish reproducible results and native handoff. | LOG-004 (in_progress) | not recorded |
| [M0-000](tasks/M0-000.json) | complete | Create an honest v0.4.1 authority-bootstrap bundle from the available v0.4 guide without claiming the unavailable v0.4 hashes. | none recorded | not recorded |
| [M0-001](tasks/M0-001.json) | complete | Establish the governed repository foundation for ANSL development. | none recorded | not recorded |
| [M0-002](tasks/M0-002.json) | complete | Generate dependency-free Rust bindings for the v0.4.1 authority graph. | none recorded | not recorded |
| [M0-003](tasks/M0-003.json) | complete | Validate the task, evidence, target, profile, experiment, authority-context, and slice-completeness schemas as fail-closed authority records. | none recorded | not recorded |
| [M0-004](tasks/M0-004.json) | complete | Generate a rule-to-obligation coverage report and fail the aggregate CI gate on orphaned or stale normative assets. | none recorded | not recorded |
| [M0-005](tasks/M0-005.json) | complete | Create a deterministic command runner with a versioned, fail-closed JSON result envelope. | none recorded | not recorded |
| [M0-006](tasks/M0-006.json) | complete | Establish a separately executable independent-semantics track, frozen seed evaluator, and provenance/overlap dossier before static semantics expand. | none recorded | not recorded |
| [M1-CLOSE-001](tasks/M1-CLOSE-001.json) | complete | Reconcile and close every M1A through M1E rule obligation before M2 activation, repair the milestone gate, resolve implementation and conformance gaps in dependency order, and leave an immutable evidence-bound pre-M2 closure record. | none recorded | not recorded |
| [M1A-001](tasks/M1A-001.json) | complete | Implement the Stage-0 Rust UTF-8 byte source model, deterministic source coordinates, and source-encoding diagnostics with executable conformance claims. | none recorded | not recorded |
| [M1A-002](tasks/M1A-002.json) | complete | Freeze and implement the Stage-0 Rust lossless lexer with Unicode 17 identifiers, nested and documentation comments, trivia, longest-match tokens, normalized literals, stable recovery diagnostics, and bounded deterministic behavior. | none recorded | not recorded |
| [M1A-003](tasks/M1A-003.json) | complete | Freeze and implement the safe Stage-0 immutable full-fidelity green tree, navigable red wrappers, checked builder, opaque allocation identity, and observable path-copy reuse required by the future parser. | none recorded | not recorded |
| [M1A-003R](tasks/M1A-003R.json) | complete | Close the M1A-003 review by making tree conformance inputs implementation-neutral and adding a deterministic freshness gate for derived repository status. | none recorded | not recorded |
| [M1A-004](tasks/M1A-004.json) | complete | Implement the complete Core-0 EBNF as a dependency-free full-fidelity precedence parser with deterministic bounded recovery. | none recorded | not recorded |
| [M1A-005](tasks/M1A-005.json) | complete | Complete the M1A syntax milestone with a dependency-free canonical formatter, syntax round-trip and idempotence properties, and reuse-aware single-edit incremental reparse equivalent to a clean parse. | none recorded | not recorded |
| [M1B-001](tasks/M1B-001.json) | complete | Implement a hermetic bounded module graph with deterministic explicit-import, visibility, re-export, symbol-ID, and scoped Unicode-security behavior. | none recorded | not recorded |
| [M1B-001A](tasks/M1B-001A.json) | complete | Apply the approved package-instance and package-local module tuple correction to the M1B-001 resolver without prematurely adding package-alias syntax. | none recorded | not recorded |
| [M1B-002](tasks/M1B-002.json) | complete | Implement the owner-approved bounded bidirectional Core-0 checked-type boundary with canonical identity, local generic inference, causal diagnostics, typed-hole obligations, recursive-storage validation, and deterministic resource limits. | none recorded | not recorded |
| [M1B-002A](tasks/M1B-002A.json) | complete | Research, pre-register, execute, and validate the owner-gated comparison of shared obligation representations and semantic identity/evolution models before M1B-002 or M1C fixes public identity. | none recorded | not recorded |
| [M1B-003](tasks/M1B-003.json) | complete | Implement exact Core-0 unary and binary operator typing from the normative generated registry, including contextual literals, structural equality eligibility, stable diagnostic precedence, and downstream evaluation/failure metadata. | none recorded | not recorded |
| [M1B-004](tasks/M1B-004.json) | complete | Implement the owner-approved finite Core-0 constant engine over checked types and generated authority, including target-aware values, deterministic cross-module dependencies and cycles, checked failures, poison suppression, and explicit resource limits. | none recorded | not recorded |
| [M1B-005](tasks/M1B-005.json) | complete | Implement the owner-approved bounded Core-0 typed-pattern, qualified-constructor, usefulness, and exhaustive-match phase over canonical checked types and closed variants, with stable diagnostics, witnesses, poison suppression, and deterministic resource limits. | none recorded | not recorded |
| [M1B-005A](tasks/M1B-005A.json) | complete | Compare safe ownership, mutable-value, region, reference-counting, managed-graph, restricted-borrowing, and explicit hybrid memory/access architectures under one frozen cross-profile protocol, then obtain repository-owner approval for the Pareto frontier and the implementation seams M1B-006 and M1B-007 may rely on. | none recorded | not recorded |
| [M1B-006](tasks/M1B-006.json) | complete | Select, obtain owner approval for, and implement the smallest private Core-0 affine move and definite-initialization analysis that preserves explicit take, exact Copy derivation, whole-place moves, conservative control-flow joins, deterministic drop facts, stable causal diagnostics, and bounded checking. | none recorded | not recorded |
| [M1B-007](tasks/M1B-007.json) | complete | Select, obtain owner approval for, and implement the smallest private Core-0 nonescaping read/inout access analysis that enforces projection-aware exclusivity, exact call and match-arm lifetimes, deterministic evaluation, stable diagnostics, and bounded checking without introducing reference values or public lifetime state. | none recorded | not recorded |
| [M1B-008](tasks/M1B-008.json) | complete | Select, obtain owner approval for, and implement the smallest bounded Core-0 effect, contract, and allocation-resource analysis that infers exact closed effects, validates executable contracts, preserves explicit failure/resource boundaries, and materializes stable private facts for M1C without introducing open effect rows, handlers, or public runtime formats. | none recorded | not recorded |
| [M1C-001](tasks/M1C-001.json) | complete | Select, obtain owner approval for, and implement the smallest bounded typed semantic graph that materializes complete checked Core-0 semantics, publishes transport-independent exact identities and importer-facing interface fingerprints, retains explanatory provenance, and exposes deterministic bounded agent projections without freezing compiler-private caches or future protocol formats. | none recorded | not recorded |
| [M1C-002](tasks/M1C-002.json) | complete | Implement the owner-approved complete executable typed-semantic-graph projection and an independent safe-Rust iterative Core-0 reference interpreter with exact runtime values, panic cleanup, allocator and host transcripts, deterministic dimensional limits, portable floating-point observations, and fail-closed outcomes. | none recorded | not recorded |
| [M1C-003](tasks/M1C-003.json) | complete | Implement and honestly measure the owner-approved bounded verified-change CLI vertical: immutable propose, validate, approve, create-only apply, and replay stages; typed transitive capability requirements; a fail-closed pure Core-0 source-to-reference-execution slice; and identical text-patch and semantic-capsule workflows over twelve frozen tasks. | none recorded | not recorded |
| [M1D-001](tasks/M1D-001.json) | complete | Research, owner-approve, specify, and implement a bounded typed Core SSA representation, TSG-to-SSA construction boundary, and fail-closed verifier that preserves Core-0 source authority, explicit effects and resource operations, ownership and drop obligations, panic edges, provenance, determinism, security, and future backend independence. | none recorded | not recorded |
| [M1D-002](tasks/M1D-002.json) | complete | Research, owner-approve, specify, implement, and reproduce a closed executable Core SSA 0.2 program, separate direct iterative SSA interpreter, and semantic-path differential corpus that preserve the complete Core-0 source observation without sharing executable semantics with the primary interpreter. | none recorded | not recorded |
| [M1E-001](tasks/M1E-001.json) | complete | Research, owner-approve, specify, implement, and reproduce a bounded transport-neutral diagnostic report with honest scoped completeness, causal ordering and suppression, typed data-minimized facts, exact verified repair applicability, and pure one-way LSP 3.18 and SARIF 2.1.0 projections. | none recorded | not recorded |
| [M1E-002](tasks/M1E-002.json) | complete | Research, owner-approve, specify, implement, and reproduce a bounded self-describing transport-neutral ANVL compiler-service kernel with a conforming LSP 3.18 stdio facade, exact authority-pinned initialization and document snapshots, strict method availability, analysis-only incomplete programs, public immutable transaction and capability-lineage types, and no M1E-003 application authority. | none recorded | not recorded |
| [M1E-003](tasks/M1E-003.json) | complete | Research, owner-approve, specify, implement, and reproduce bounded semantic slicing, obligation explanation, typed-hole completion, exact semantic-transaction validation, transitive capability-delta reporting, independently authorized atomic in-memory patch application, rollback evidence, and model-independent replay over the M1E-002 compiler-service boundary. | none recorded | not recorded |
| [M1E-004](tasks/M1E-004.json) | complete | Preregister, owner-approve, execute, reproduce, and publish the first 100-task causal ANVL-internal benchmark comparing identical source-only agent workflows with bounded semantic slices, explanations, typed-hole candidates, and verified semantic transactions. | none recorded | not recorded |
| [M1F-001](tasks/M1F-001.json) | complete | Implement, compare, measure, reproduce, and internally accept the owner-approved dependency-free Python M1F-0.1 abstract machine against the existing Rust source and SSA interpreters, evaluate the frozen certificate hypotheses without widening the evidence claim, and preserve the external review packet for RELEASE-001. | none recorded | not recorded |
| [M1F-001R](tasks/M1F-001R.json) | complete | Audit and preregister M1F-001; research and experimentally compare independent executable, semantics-DSL, mechanized, hybrid, and certificate approaches; and present a bounded evidence-backed production proposal for owner decision without changing language or compiler behavior. | none recorded | not recorded |
| [M1F-002](tasks/M1F-002.json) | complete | Implement and reproduce the owner-approved bounded Lean 4 assurance bridge for seven high-risk M1F obligations, with fail-first tests, exact correspondence checks, theorem-killing mutations, explicit trusted-base limits, and no substitution for independent review. | none recorded | not recorded |
| [M1F-002R](tasks/M1F-002R.json) | complete | Audit the completed agent-executable M1F evidence, research assurance resources not covered by the original M1F survey, compare bounded mechanization and verification bridges, run a dependency-free feasibility probe, and preregister a smallest-credible proposal without claiming independent review or installing a new toolchain. | none recorded | not recorded |
| [M1F-003](tasks/M1F-003.json) | complete | Establish a bounded local source-to-outcome vertical-assurance gate over the existing u8 arithmetic execution slice, using real ANVL source, the production front end, source and checked-SSA execution, an independent Python oracle, semantic-coverage-driven source variants, fail-first TDD, and two-host reproduction without widening the language or M1F claims. | none recorded | not recorded |
| [M1F-004](tasks/M1F-004.json) | complete | Implement Decision 0038's bounded checked-source elaboration stage using compact checker-owned facts, structural binder identity, validated executable TSG output, fail-first TDD, independent expectations, mutation controls, and locked/offline two-host reproduction. | none recorded | not recorded |
| [M1F-004R](tasks/M1F-004R.json) | complete | Audit the checked-source-to-executable-TSG gap, research staged lowering architectures broadly from primary and official sources, compare plausible ANVL placements with a frozen dependency-free probe, and preregister the smallest useful locals/control-flow/calls source slice for a later owner-approved implementation without changing compiler behavior or activating M2. | none recorded | not recorded |
| [M2-001](tasks/M2-001.json) | complete | Implement Decision 0040's first versioned target/profile and artifact-metadata slice with fail-first tests, exact input bindings, bounded strict parsing, focused primary-source research, and honest separation of metadata validity from execution authority. | none recorded | not recorded |
| [M2-002](tasks/M2-002.json) | complete | Implement a target-aware checked-source pipeline and the smallest independently validated deterministic Core Wasm emitter from verified SSA, preserving checked arithmetic and complete value/PanicInfo observations through a compiler-private experimental observation encoding. | none recorded | not recorded |
| [M2-003](tasks/M2-003.json) | complete | Harden the first verified-SSA Core Wasm slice with bounded independent validation, exact empty import closure, deterministic hostile-input and semantic differential campaigns, and permanent minimized regressions. | none recorded | not recorded |
| [M2-004](tasks/M2-004.json) | complete | After owner approval of the bounded Component contract, implement a separately pinned WIT/Canonical-ABI projection around the same verified-SSA/Core-Wasm semantic emitter, preserving complete supported outcomes, checked scalar inout and actual ordered host effects. | none recorded | not recorded |
| [M2-005](tasks/M2-005.json) | complete | Implement the owner-approved capability-sealed restricted Core-Wasm host with independent admission, exact grants and revocation, two independently implemented engines, fresh workers, native Windows and Ubuntu containment, bounded resources, stable failure classes, and replayable security/supply-chain evidence. | none recorded | not recorded |
| [M2-006](tasks/M2-006.json) | complete | After exact owner approval, establish the bounded M2 portable backend on a separate provider-operated native ARM64 Linux host using a private GitHub Actions two-builder/two-host crossing matrix, durable hash-bound evidence, honest containment decomposition, and no bare-metal performance overclaim. | none recorded | not recorded |
| [M2-GATE](tasks/M2-GATE.json) | complete | Select the smallest secure and reversible M2 portable-backend architecture through current primary-source research, a frozen competing-design comparison, and executable Core WebAssembly, Component, constrained-runtime, capability, resource, portability, and supply-chain probes before any production backend is implemented. | none recorded | not recorded |
| [M3-001](tasks/M3-001.json) | in_progress | Admit checked native inputs and qualify a closed x86-64 Linux target/tool/private-ABI boundary for the bounded log-delivery native path. | none recorded | [pending](evidence/quality/M3-001.json) |
| [M3-GATE](tasks/M3-GATE.json) | complete | Qualify a reversible native-backend architecture after current dependency requalification, using primary-source research, a frozen comparison and test-first semantic, security, resource, tooling and portability probes before owner promotion. | none recorded | not recorded |
| [NAME-001](tasks/NAME-001.json) | complete | Adopt ANVL, the AI-Native Versatile Language, as the project identity before public release. | none recorded | not recorded |
| [PROCESS-001](tasks/PROCESS-001.json) | complete | Require every new task to use recorded red-green TDD for observable behavior changes or declared validation-first evidence for non-behavioral work. | none recorded | not recorded |
| [PROCESS-002](tasks/PROCESS-002.json) | complete | Record risk-triggered verification gates and define ANVL artifact, interface, transport, cross-build, and publication contracts. | none recorded | not recorded |
| [PROCESS-003](tasks/PROCESS-003.json) | complete | Establish a lifecycle-wide optional agent plane with deterministic validation, security and supply-chain boundaries, and whole-system efficiency evidence. | none recorded | not recorded |
| [PROCESS-004](tasks/PROCESS-004.json) | complete | Adopt a milestone-gated proof-application portfolio with fair comparison, whole-system evidence, and governed issue classification. | none recorded | not recorded |
| [PROCESS-005](tasks/PROCESS-005.json) | complete | Compare established module, package, and hermetic build-system designs and recommend a migration-safe long-term architecture for ANVL. | none recorded | not recorded |
| [PROCESS-006](tasks/PROCESS-006.json) | complete | Audit ANVL design-decision coverage, research material gaps, and establish a risk-tiered machine-checked trigger ledger before M1B-002. | none recorded | not recorded |
| [PROCESS-007](tasks/PROCESS-007.json) | complete | Research and experimentally compare the M1B-002 type-representation and checking strategies deeply enough to make an owner-gated implementation decision. | none recorded | not recorded |
| [PROCESS-008](tasks/PROCESS-008.json) | complete | Complete the project-wide course correction by repairing authority claims, formalizing the verified-semantic-transaction and obligation boundary, moving innovation gates before dependent architecture freezes, and defining the first measurable adoption proof without rewriting sound foundations. | none recorded | not recorded |
| [PROCESS-009](tasks/PROCESS-009.json) | complete | Make agent capability boundaries explicit and fail closed when a task depends on repository-owner authority, genuinely independent review, real users, physical hardware, legal or certification judgment, or external accounts and credentials. | none recorded | not recorded |
| [PROCESS-010](tasks/PROCESS-010.json) | complete | Make current language and toolchain leaders an explicit moving adoption floor while requiring ANVL to test measurable beyond-baseline and first-principles advances before public positioning. | none recorded | not recorded |
| [PROCESS-011](tasks/PROCESS-011.json) | complete | Establish a dated, source-backed survey of how mainstream and AI-forward language ecosystems positioned and delivered AI-assisted development from 2025-01-01 through 2026-08-18, then assign each material competitive gap to an ANVL milestone. | none recorded | not recorded |
| [PROCESS-012](tasks/PROCESS-012.json) | complete | Adopt authority-bounded self-stabilization where ANVL state can safely converge, audit older computing concepts for evidence-backed modern value, assign every selected concept to an executable milestone, and reject concepts whose original assumptions conflict with ANVL authority, safety, or simplicity. | none recorded | not recorded |
| [PROCESS-013](tasks/PROCESS-013.json) | complete | Search broadly across historically constrained or underused ideas in programming languages, compilers, verification, interaction, concurrency, runtimes, operating systems, databases, AI, and software evolution; record what changed; and convert only the strongest combinations into owned, falsifiable ANVL experiments. | none recorded | not recorded |
| [PROCESS-014](tasks/PROCESS-014.json) | complete | Create one readable, non-authoritative design handbook linking current accepted choices, implementation evidence, reasoning, limitations and revisit triggers; enforce reference and review freshness through the existing repository gate. | none recorded | not recorded |
| [PROCESS-015](tasks/PROCESS-015.json) | in_progress | Make the existing indexed-write allocation qualification a live aggregate gate, require per-slice quality review, and audit process enforcement gaps without claiming unimplemented automation. | none recorded | [pending](evidence/quality/PROCESS-015.json) |
| [PROCESS-016](tasks/PROCESS-016.json) | in_progress | Close the process-audit gaps and qualify high-risk existing feature slices through evidence reconciliation, test-first enforcement and measured improvements before further feature expansion. | none recorded | [pending](evidence/quality/PROCESS-016.json) |
| [PROCESS-017](tasks/PROCESS-017.json) | in_progress | Audit self-confirming and vacuous test patterns, strengthen confirmed weak checks, and require oracle/fault-sensitivity evidence at future slice qualification. | none recorded | [pending](evidence/quality/PROCESS-017.json) |
| [PROCESS-018](tasks/PROCESS-018.json) | in_progress | Make the concurrency and soundness comparison actionable, audit planned language capabilities and cross-cutting designs, consolidate document navigation and reusable pressure-test/compiler-testing/migration processes, carry forward source-backed migration lessons and language-selection capability requirements at named consumer gates, and perform the owner-requested line-by-line documentation review with explicit coverage and unresolved findings. Finish audit dispositions, detect unlinked Markdown drift, and generate one cascading progress dashboard from existing task, quality, feature and application owners. | none recorded | [pending](evidence/quality/PROCESS-018.json) |
| [RELEASE-001](tasks/RELEASE-001.json) | in_progress | Obtain a genuine independent technical review of the fixed release candidate and M1F semantic-assurance packet before ANVL's first public release or any independent-review or independent-reproduction claim. | M7-GATE (no task card); ADOPT0 (no task card) | [pending](evidence/quality/RELEASE-001.json) |
| [SRC-COORD-001](tasks/SRC-COORD-001.json) | complete | Define deterministic source coordinates and bind every source-level lexical policy to its stable diagnostic before implementing the source reader. | none recorded | not recorded |
| [UPGRADE-001](tasks/UPGRADE-001.json) | complete | Requalify the dependency integration at 5f676832363f674f7521ef8674cf125d3634f9a8 before starting M3-GATE, preserving completed M2 evidence at its original immutable revisions. | none recorded | not recorded |
| [UPGRADE-002](tasks/UPGRADE-002.json) | complete | Update the exact Rust pin from 1.96.0 to 1.99.0 and the Wasmtime Cargo dependency from 48.0.1 to =48.0.5 as one owner-requested maintenance change, preserving the baseline scoreboard. | none recorded | [qualified](evidence/quality/UPGRADE-002.json) |

</details>

<details>
<summary>Recorded quality reasons (not a fresh qualification run)</summary>

### LOG-002 — pending

[evidence/quality/LOG-002.json](evidence/quality/LOG-002.json)

LOG-003 changes the broad A1 input inventory. Completed receipt preserved in experiments/log-cli-001/a1-history/LOG-002.json and below; changed-input requalification is pending, not a demonstrated A1 regression.

### LOG-003 — pending

[evidence/quality/LOG-003.json](evidence/quality/LOG-003.json)

Framing successor retains its dated scoped27checks/188pairs/10intended assertion kills per host and75 receipts. LOG004 startup-successor now qualifies ANVL-owned workspace storage under explicit diagnostic allowances, not the live driver. Complete stream integration, actual commands/whole-stream physical resources and broad A1/P03/current-tree qualification remain incomplete. Existing defaults/accounting are unchanged; historical broad receipts are not relabeled current.

### LOG-004 — pending

[evidence/quality/LOG-004.json](evidence/quality/LOG-004.json)

Private Linux and Windows file/pipe launchers have scoped evidence. Query/profiling, three-workload capacity and bounded performance approvals are resolved at their recorded scopes. Original-limit full acceptance is still unqualified; temporary-profile7/16/full-line success and retained runtime physical-copy savings do not change logical work or permanently adopt a profile. Larger-stream/cross-host qualification, applicable exclusions, measured stable profile, build-from-empty and current A1/P03/full LOG005 gates remain. No completion inferred from component counts.

### M3-001 — pending

[evidence/quality/M3-001.json](evidence/quality/M3-001.json)

Repository assessment remains active, not native/LOG005 completion. Retain dated part30 copy/aggregate-read evidence, part31's real missing-memset failure, part32's qualified private fill leaf and the recorded part33 private-call/copyback/SDK follow-through in experiments/log-cli-001/plan.md. These are bounded Linux experimental contracts, not a production backend, native Windows or the actual nine-argument log application's ABI/host qualification. Current-input reconciliation, physical peak/stack/accounting, artifact/reproducibility/containment and original LOG005 gates remain open. Historical failures and outcomes are unchanged; no current whole-tree pass or support expansion is inferred.

### PROCESS-015 — pending

[evidence/quality/PROCESS-015.json](evidence/quality/PROCESS-015.json)

LOG-003 changes the broad A1 input inventory. Completed receipt preserved in experiments/log-cli-001/a1-history/PROCESS-015.json and below; changed-input requalification is pending, not a demonstrated A1 regression.

### PROCESS-016 — pending

[evidence/quality/PROCESS-016.json](evidence/quality/PROCESS-016.json)

LOG-003 changes the broad A1 input inventory. Completed receipt preserved in experiments/log-cli-001/a1-history/PROCESS-016.json and below; changed-input requalification is pending, not a demonstrated A1 regression.

### PROCESS-017 — pending

[evidence/quality/PROCESS-017.json](evidence/quality/PROCESS-017.json)

2026-09-26 Rust-suite follow-through passes on Windows and Ubuntu (595 passed, 10 ignored each), with 14 detected/restored Windows fault controls and clean formatting/Clippy. Full aggregate exits 1 at the previously known core-SSA hash mismatch for crates/anvl-ssa/src/lib.rs, before later stages. M1F exact test-line evidence is also stale but remains within its budget; earlier P03 qualification remains open. No frozen pins were refreshed. See experiments/process-017/follow-through.md; earlier audit evidence remains historical.

### PROCESS-018 — pending

[evidence/quality/PROCESS-018.json](evidence/quality/PROCESS-018.json)

2026-09-26: Approved Decision 0048 is implemented in authority 0.3.3, typing/constants/effect facts, existing source lowering and both typed execution engines. Final Windows workspace: 593 passed, 10 ignored; focused Ubuntu: 22 passed, 2 ignored; clippy, bindings, schemas and 47 type-conformance cases pass. Full scripts/check.ps1 exits 1 at core-ssa-001: the recorded production hash for crates/anvl-ssa/src/lib.rs is stale. Historical receipts and authority pins are preserved, not silently rebound. Current-input experiment/conformance qualification, unit/indexed-inout source gaps, LR12/LR17/presentation repairs, LR19 before reuse and P03 remain open. Bounded implementation is not full PROCESS-018 completion, wider backend support, performance qualification or certification. No commit or push. See shift-implementation.md and shift-validation.txt under experiments/process-018.

### RELEASE-001 — pending

[evidence/quality/RELEASE-001.json](evidence/quality/RELEASE-001.json)

Genuine independent pre-release review remains outstanding.

### UPGRADE-002 — qualified

[evidence/quality/UPGRADE-002.json](evidence/quality/UPGRADE-002.json)

No summary reason recorded; inspect the receipt for evidence and limits.

</details>

## Language features

Owner: [feature inventory](research/language-feature-inventory-2026.md#normalized-feature-coverage). Bounded support is not universal support; proposed probes are not executed tests.

- **B — bounded executable evidence:** a named source workload works on its tested
  path. This does not generalize to every type, combination or backend.
- **L — specified/layered:** present in the accepted core or individual compiler
  layers, but broad source-to-execution coverage is not established here.
- **D — deferred direction:** explicitly outside the current core or deferred by
  existing design records. This is not permanent rejection.
- **U — unassessed:** this survey does not establish an accepted, complete ANVL
  solution. It is not proof that no relevant code exists anywhere in the repository.

Mixed entries separate an existing foundation from a missing broader capability.
Do not turn these labels into a readiness percentage.

Evidence keys used below:

- **G:** [normative graph](spec/spec-graph.json),
  [grammar](spec/grammar/core0.ebnf) and the historical
  [guide](anvl_unified_development_guide_v0_4.md), read with accepted patches.
- **E:** [current source elaborator](crates/anvl-elaborate/src/lib.rs),
  [while witnesses](crates/anvl-elaborate/tests/source_while.rs),
  [array witnesses](crates/anvl-elaborate/tests/source_arrays.rs), and
  [record/text witnesses](crates/anvl-elaborate/tests/source_records_text.rs).
  Bounded while, fixed Copy-array and non-generic record/text paths now execute
  through reference/SSA. This corrects the original survey's stale exclusions;
  it does not establish general loop/match/generic/callable support or backend
  parity. Grammar and hand-built IR acceptance are not source execution evidence.
  At a7f55af on the feat/enums branch (since merged to main), E also includes
  [control](crates/anvl-elaborate/tests/source_control.rs),
  [signed](crates/anvl-elaborate/tests/source_signed.rs),
  [field/bitwise](crates/anvl-elaborate/tests/source_fields.rs),
  [tuple/char](crates/anvl-elaborate/tests/source_tuples.rs),
  [enum/Option/Result](crates/anvl-elaborate/tests/source_variants.rs),
  [propagation](crates/anvl-elaborate/tests/source_propagation.rs) and
  [text query](crates/anvl-elaborate/tests/source_text_queries.rs) witnesses.
  Generic functions/records, guards, let destructuring, affine aggregates,
  floats and backend parity remain outside it.
- **V:** [telemetry source workload](examples/telemetry-validation/README.md),
  [delivery results](experiments/delivery-vertical-001/results.json) and
  [host execution tests](crates/anvl-host/tests/delivery_vertical.rs).
- **T:** [type-checker evidence](experiments/type-checker-001/results.json),
  [module evidence](experiments/module-system-001/results.json) and
  [pattern research](experiments/pattern-usefulness-001/research.json).
- **M:** [memory alternatives](experiments/memory-model-001/results.json),
  [affine flow](experiments/affine-flow-001/README.md) and
  [access model](experiments/access-model-001/README.md).
- **R:** [effects/contracts/resources](experiments/effect-contract-resource-001/results.json).
- **H:** [handbook dimensions and open questions](DESIGN.md), including backend,
  tooling, recovery, interoperability and release boundaries.

34 tracked capability rows. Prospective ideas and shared experiments remain in the [comparison register](research/feature-comparison-and-prospects-2026.md) and [design audit](research/feature-design-evidence-audit-2026.md).

| ID | Programmer capability; useful comparators | ANVL status and evidence | Smallest useful coverage probe |
| --- | --- | --- | --- |
| F01 | Bindings, arithmetic, conditions, direct functions; all surveyed families | B for the delivered scalar subset; at a7f55af (feat/enums, merged) also signed i8-i128 and u16 scalars, bitwise operators, early return and recursion witnesses. L for the larger operator/type surface, including else-if chains, floats and contract-bearing functions (G, E, V). | Boundary arithmetic and lazy conditional execution, with overflow and wrong-type negatives. |
| F02 | Repetition, early exit, iteration; Rust, C, Python, Go | B for source while, nesting, mutation and zero iterations on reference/SSA; at a7f55af (feat/enums, merged) also loop, break, continue and loop break values. D for labelled exits; U for general iterator/for forms (G, E). | Extend the bounded scan with every claimed early-exit form and ownership/failure interactions. |
| F03 | Records, variants, tuples, destructuring and exhaustive matching; Rust, OCaml, Haskell, Scala | B for non-generic Copy-record source paths (field assignment at a7f55af) and authenticated stream-enum matching; at a7f55af (feat/enums, merged) also Copy tuples, Copy enum/Option/Result construction including generic enum instantiations, and checked exhaustive matching with tuple/variant/literal/char patterns on reference/SSA. L for guards, let destructuring, record patterns, affine or public enums and recursive data; layered admission is not complete source coverage (G, T, E; [scoped audit](experiments/process-018/anvl-basics-audit-002.json)). | Parse a record/variant command and handle every case; reject a missing case. |
| F04 | Fixed arrays, slices, growable sequences, maps and sets; C, Zig, Python, JavaScript | B for fixed Copy-array literals, indexing, writes and tested calls on reference/SSA (flat copy-on-write storage at a7f55af, same value semantics); U for a complete dynamic-collection API (G, E, H). | Extend bounded-buffer evidence to a frequency map; bounds, allocation, retention and copyback failures. |
| F05 | Text, bytes, Unicode, formatting, regex and binary packing; Perl, Python, PHP | B for decoded text literals, moves/equality and LOG-local unsigned decimal conversion; at a7f55af (feat/enums, merged) also Unicode char literals/patterns and prelude text::byte_len/scalar_count/scalar_at. U for a general processing library. The [granular audit](experiments/process-018/anvl-text-numeric-audit-004.json) separates application helpers from public APIs and fresh execution (G, E, H). | UTF-8 log parser plus binary round-trip; invalid encoding and size limits. |
| F06 | Numeric range/precision, decimal/big integers, vectors; C, C++, JavaScript, Python | B for tested unsigned widths (u16 added at a7f55af), checked operations and bounded shifts; at a7f55af (feat/enums, merged) also signed i8-i128 with checked overflow and truncating division. L for binary floats (runtime IR only; float literals are not lowered), U for broad numeric-library coverage. See the [granular audit](experiments/process-018/anvl-text-numeric-audit-004.json) for exact limits (G, E, H). | Money arithmetic and wide-integer round-trip with explicit rounding/overflow. |
| F07 | First-class functions, closures/captures, higher-order APIs; Rust, JavaScript, Ruby, Haskell | L for function-type notation; U for a complete callable/capture solution. Direct declaration calls execute, but the source signature filter excludes function-valued parameters/results (G, E). | Capturing callback used by a collection operation; escaping/lifetime negatives. |
| F08 | Generators, lazy sequences and comprehensions; Python, JavaScript, Haskell | U for general sequence/callback APIs. Existing LOG stream stepping and selection/fold helpers are bounded building blocks, not generator, iterator-cleanup or fusion qualification (G, E, H). | Streaming transform of input larger than available memory with early termination. |
| F09 | Named/default/variadic arguments and ergonomic API calls; Python, Kotlin, Ruby | U for these conveniences; core direct calls are not equivalent coverage (G, E). | Configurable API with defaults; compare source size, ambiguity and diagnostics. |
| F10 | Encapsulation, construction and composition; C#, Java, Swift, Ruby | B for bounded record initialization, Copy-value independence, field assignment (a7f55af, feat/enums, merged) and record/array composition; L for field-visibility syntax, with public record source export still rejected; U for a usable opaque public API or complete object model (G, E, T). | Stateful component with private invariants and a public operation API. |
| F11 | Methods, properties and extensions; C#, Swift, Kotlin, Scala | U beyond record-field syntax and free functions (G). | Extensible domain API; compare free functions, methods and extension resolution. |
| F12 | Interfaces, traits, protocols and constrained polymorphism; Rust, C#, Swift, Go, Haskell | D for traits; L for explicit generics without a claim of this broader abstraction (G, T, H). | Two storage implementations consumed by one generic client. |
| F13 | Runtime polymorphism, plugins and heterogeneous collections; Java, C++, TypeScript, Elixir | D for dynamic dispatch; U for a complete plugin/object protocol (G, H). | Runtime-selected provider with an explicit allocation and failure contract. |
| F14 | Class inheritance, overriding, mixins and delegation; C++, C#, Ruby, PHP | U: no class/inheritance production in the current grammar (G). | Port a small hierarchy; compare inheritance, delegation and composition fairly. |
| F15 | Generic reuse, inference and specialization; Rust, Java, OCaml, Zig | B for the monomorphic local inference witness and, at a7f55af (feat/enums, merged), Copy generic enum instantiations (including Option/Result) executing; L for checker-only generic functions (now inferring from later arguments) and generic records, not source generic-function execution/specialization; implicit generalization and trait constraints excluded in Core-0 (G, T, E). | One generic algorithm instantiated at two types, including a rejected misuse. |
| F16 | Structural/union typing, narrowing and nullable values; TypeScript, Kotlin, Scala | B at a7f55af (feat/enums, merged) for Option absence executing with Copy payloads; L for nominal identity and structural tuple/array/function contracts; U for broader structural-record/subtyping/narrowing mechanisms (G, T, E). | Validate an external JSON-shaped value and narrow safely without unchecked casts. |
| F17 | Advanced type relations, associated types, GADTs and type-level computation; Rust, OCaml, Scala, Haskell | U beyond the bounded core type system; traits remain D (G, T, H). | Typed expression evaluator or typed pipeline; measure proof burden and checker cost. |
| F18 | Modules, visibility, namespaces and abstraction boundaries; OCaml, Java, Rust, Perl | L with module-checking evidence; not a complete package ecosystem (G, T, H). | Multi-module API with private implementation, aliases and dependency errors. |
| F19 | Ownership, borrowing and alias control; Rust, C++, Swift | L for affine/read/inout foundations and bounded execution cases (M, E). | Mutate through a scoped access; reject conflicting access and use after move. |
| F20 | Deterministic resource cleanup; C++, Zig, Python, Go | L for built-in infallible affine drops and panic unwinding; D for custom destructors; U for general user-facing cleanup (G, M, H). | Acquire two resources; verify release on success/failure; separately qualify cancellation and abort boundaries. |
| F21 | Shared/cyclic data and automatic memory management; Java, C#, OCaml, Swift | D for broader memory families; existing directions are not production support (M, H). | Cyclic object graph with bounded retention and reclamation measurements. |
| F22 | Low-level layout, pointers, FFI, atomics and freestanding use; C, C++, Zig | D for general unsafe/FFI; experimental backend bridges do not supply a general source facility (G, H). | Call a small C ABI and round-trip a layout; isolate unsafe authority and target assumptions. |
| F23 | Recoverable failure, absence, exceptions and propagation; Rust, Java, Python, Zig | B at a7f55af (feat/enums, merged) for Copy Option/Result construction, matching and ? propagation on reference/SSA; L for affine payloads and the distinct panic/ResourceAbort contracts; exceptions D (G, R, E). | Failing multi-step operation with typed recovery; preserve distinct resource aborts. |
| F24 | Contracts, effects and explicit authority | L with bounded contract/effect machinery (G, R); broader effect systems D. | Pure API calling an I/O operation must fail checking; contract violation must be observable. |
| F25 | Async tasks, structured concurrency and cancellation; C#, Swift, Kotlin | D for async/concurrency; compiler service cancellation is not source-language async (G, H). | Concurrent requests with timeout, cancellation and no leaked children/resources. |
| F26 | Channels, actors, isolation and synchronization; Go, Elixir, Erlang | D for actors/concurrency (G, H). | Bounded producer/consumer with backpressure, race and deadlock controls. |
| F27 | Supervision, restart, distributed recovery and upgrade | D for supervisors; U for general application-level recovery (G, H). | Inject worker failure and stale state; prove stated recovery bounds and authority preservation. |
| F28 | Compile-time computation, macros and derivation; Zig, C++, Rust, Scala | L for bounded constant evaluation; D for general macros/reflection (G, H). | Derive a serializer; measure expansion limits, diagnostics and reproducibility. |
| F29 | Reflection, annotations and dynamic adaptation; C#, Java, PHP | D for reflection; U for a complete metadata/derivation API (G, H). | Schema-driven serialization without unchecked type assumptions or ambient capabilities. |
| F30 | Files, processes, networking, databases, time and cryptography | U for a supported general-purpose library suite; explicit host boundaries exist (H). | Small file-processing CLI and bounded HTTP service with explicit permissions. |
| F31 | Packages, dependency resolution, publishing and compatibility | D for a package registry/stable ABI; repository supply-chain controls are not an ANVL package manager (G, H). | Hermetic two-package application with a reproducible dependency update and rollback. |
| F32 | Formatting, diagnostics, debugging, tests, REPL and editor workflows | B/L for specific tooling paths; U for a complete everyday developer experience (H). | Build, diagnose, repair and debug a failing source program from a clean environment. |
| F33 | Native, portable, embedded and host-language integration | B for delivered portable workload; native routes experimental and production native work still planned (V, H). | Same source workload on each claimed target, with startup, size and memory measurements. |
| F34 | AI-readable structure, safe edits, reproducible repair and recovery | B for bounded service/workflow evidence, not demonstrated universal AI advantage (H). | Frozen edit tasks, independently scored correctness, exact token usage when available and stale-edit negatives. |

## Native compiler roadmap

Owner: [accepted architecture proposal](experiments/native-backend-001/proposal.md#ordered-implementation-slices-after-approval). A slice without a task card is roadmap-only, not implemented or qualified. Existing cards take over its status automatically.

| Slice | Task status | Depends on | Deliverable and exit condition |
| --- | --- | --- | --- |
| M3-001 Native contract/admission | [in_progress](tasks/M3-001.json) | accepted 0044 | Bounded target/SDK/internal-ABI and result contracts, compatibility/unsupported diagnostics and closed tool adapter. Test missing/stale/escaped SDKs, bool/integer ambiguity, identity and authority controls before any lowering. Public schema/ABI decisions still require explicit approval. |
| M3-002 Scalar native vertical | roadmap only (no task card) | M3-001 | Production verified-SSA-to-conservative-LLVM for the approved scalar subset; compile/link/run on declared x86-64 Linux profile. Complete source/SSA/independent/native equality, guarded failures, O0/O2 and valid-but-wrong controls pass. |
| M3-003 Calls, inout and aggregates | roadmap only (no task card) | M3-002 | Versioned private call/panic/copyback/layout contract and production lowering; actual offset/stride/alignment queries and value-preserving faults qualify it. Reject unsupported alias/FFI/unwind shapes. |
| M3-004 Restricted native host/runtime | roadmap only (no task card) | M3-003 | Explicit capability/runtime profile, independently recorded effects, partial I/O and panic prefixes; hostile-input/process containment, resource ceilings and fail/reap controls. No general networking/FFI/concurrency implied. |
| M3-005 Source debug and reproducibility | roadmap only (no task card) | M3-003; M3-004 for host traces | Actual source PC/line/backtrace/variable and PanicInfo maps, deterministic diagnostics/cache admission and same/different-root rebuild tests; provenance-loss/stale-debug controls. Not just SSA line-1 markers. |
| M3-006 SDK/cross-target qualification | roadmap only (no task card) | M3-004, M3-005 | x86-64/AArch64 Windows/macOS/Linux per-target SDK/license closure, object/link/execution and target-specific ABI/debug evidence. Account for missing SDK/host cells explicitly; acquire authority for external hosts/services as needed. Object-only or emulated evidence cannot silently earn native tiers. |
| M3-007 Optimization/assurance closure | roadmap only (no task card) | M3-002 through M3-006 | Supported translation-validation checks, generated semantic-path/metamorphic fuzzing with reductions, directed UB/fault controls, representative compile/runtime/memory budgets and full M3 audit. Revisit alternatives where evidence changes. All guide target/tier gates accounted for before declaring M3 complete; RELEASE-001 unchanged. |

## Proof-program portfolio

Owner: [guide portfolio](anvl_unified_development_guide_v0_4.md). These are intended validation workloads and earliest eligible stages, not implemented-program counts. Active application status is above; later applications need their own scoped tasks.

| Reference program | First bounded slice | Primary proof surface | Earliest stage |
| --- | --- | --- | --- |
| Everyday AI-assisted CLI | File/configuration processing, deterministic tests, useful native or interpreted command | Language ergonomics, diagnostics, agent repair, startup, memory, size | M1C/M1E |
| Portable component system | Sandboxed plugin host plus independently built WebAssembly Components | Capability security, versioned interfaces, composition, portable deployment | M2 |
| Native backend service | HTTP/JSON service with persistence, observability, load and failure tests | Native backend, networking, concurrency prerequisites, deployment cost | M3 |
| Drop-in native library | Compression, serialization, parsing, or image operation callable through generated C and language bindings | ABI/FFI, zero-copy boundaries, packaging, incremental adoption | M3 |
| Embedded transactional database | Page store, index, transaction log, crash recovery, and bounded query subset before server or distributed features | I/O semantics, allocation, durability, fuzzing, recovery, performance | M3 core; M6 concurrency |
| Self-hosted compiler and integrated toolchain | ANVL frontend plus one executable for run, check, test, build, package, watch, and explain workflows | Expressiveness, bootstrap, incremental analysis, Bun-like integrated experience without JavaScript-compatibility scope [R112] | M4/M5; M7 packaging |
| Freestanding kernel or unikernel | QEMU boot, allocator, interrupts, tasks, syscalls, filesystem, and selected virtual devices rather than a Linux-compatibility claim | Bare metal, strict provenance, unsafe boundaries, atomics, drivers, reproducible system images [R115] | M6 after required gates |
| Embedded real-time controller | Sensor, control, or audio pipeline on simulation and at least two boards with fixed memory and deadline/power evidence | MMIO, interrupts, DMA, memory pools, timing, energy, OTA and hardware portability [R116] | M6 after required gates |
| Distributed message system | Three-node persistent queue with replication, partitions, leader loss, replay, duplicate handling, and backpressure | Memory model, cancellation, consensus, networking, partial failure, observability [R117] | M6/M7 after concurrency gate |
| Numerical or ML pipeline | Image/tensor or small inference workload progressing from scalar to SIMD and validated accelerator lowering | Numeric semantics, layouts, vectorization, device transfer, Python/native interop [R109] | M6 experimental pack |
| Convention-based web platform | Generated application with routing, models, migrations, validation, templates/JSON, authentication, jobs, tests, and deployment | Rails-like productivity, secure defaults, packages, database integration, operations [R114] | M7 |
| Native mobile/desktop application | Offline-first inventory or notes application with lifecycle restoration and native packaging | UI state, callbacks, platform bridges, resource limits, accessibility, form factors [R118] | M7 |
| Agent migration and maintenance system | Translate, verify, and maintain a real Rust, Go, or TypeScript component through the Foreign Semantic Graph | Semantic migration, structural patches, cross-language adoption, agent-independent replay | M1E substrate; M7 product |

## Ecosystem path

Owner: [ANVL / FORGE / Performance Lab path](experiments/process-018/ecosystem-validation-path.md). Planned integration is not an implemented product or authorization to change other repositories.

Build a useful, versatile language and a coherent development experience, then
improve both through real applications and independently checked measurements.
The goal is demonstrated capability and worthwhile tradeoffs across workloads,
not a claim that one language or implementation wins every job.

| Project | Intended responsibility | Boundary |
| --- | --- | --- |
| ANVL | Express programs; compile and execute them with defined semantics, resource behavior and useful diagnostics. | A working application must exercise ANVL source, not hide its algorithm in the host implementation. |
| FORGE | Offer consistent project, environment, dependency, build, test, diagnosis and packaging workflows across supported languages. | Language-independent, not JavaScript-only or ANVL-only. Preserve native ecosystem semantics and escape hatches; unsupported capabilities stay explicit. No commands or adapters are implemented by this plan. |
| Performance Lab | Measure applications and toolchains, investigate failures and costs, and verify candidate improvements. | Measurements inform decisions; they do not supply their own correctness oracle or authorize autonomous repair. |

The projects should remain independently usable. Neither FORGE nor a Performance
Lab rewrite becomes a prerequisite for current ANVL delivery. Eventually porting
useful Lab/tooling components to ANVL is a dogfooding direction, subject to the
[migration review](CONTRIBUTING.md) and
[incremental bootstrap decision](spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md),
not an immediate full rewrite. FORGE is a working name, not a branding clearance.

1. **Finish the existing developer alpha.** Follow the
   [application plan](experiments/log-cli-001/plan.md): qualify prerequisites and the complete
   log-analysis kernel, then streaming I/O, shared modules, the second CSV workload
   and the documented developer journey. Its frozen acceptance rows and platform
   scope remain unchanged; research completion is not application completion.
2. **Close one measured feedback loop.** After the required source and I/O support
   exists, scope a Lab measurement of an actual ANVL workflow and a small ANVL
   consumer, such as processing recorded measurements. Compare with the incumbent
   using independent expected outputs. Retain a reproducible baseline, a finding,
   a bounded change and its verification, or a justified rejection of that change.
   Keep measurement collection independent of the ANVL component being evaluated.
3. **Validate a small cross-language FORGE workflow.** Start with reproducible
   setup/build/test/measure operations over existing tools. Before claiming
   cross-language support, exercise ANVL plus a contrasting established ecosystem
   selected at the experiment checkpoint, not only JavaScript variants. Compare
   against each ecosystem's ordinary workflow, including overhead, diagnostics,
   locking, offline behavior and interrupted-operation handling. Treat consistent
   commands as an interface hypothesis, not evidence that underlying models match.
4. **Expand by a different demand.** Use the accepted
   [application portfolio](spec/decisions/0010-staged-proof-application-portfolio.md):
   services, database, integrated toolchain, web platform, kernel/embedded,
   distributed, numerical and other workloads after their prerequisites. Select
   the next useful vertical slice for the new capability or interaction it tests;
   do not start all applications together. Reuse the same measurement and evidence
   workflow without making that workflow the sole judge of correctness.
5. **Validate use and maintainability.** Preserve the alpha plan's real-user
   checkpoints and the existing [release review](tasks/RELEASE-001.json).
   Test clean setup, explanation/debugging, upgrades and recovery with users and
   bounded agent evaluations as separately authorized. Self-hosting, broad adoption,
   certification and universal performance remain separate, unproven outcomes.

The alpha and release checks retain their existing task mapping. New cross-project
integrations and ports do not yet have executable task scopes. Before executing
one, its owning repository needs a bounded task, responsible integrator, interfaces,
allowed inputs/actions, independent oracle, budgets and exit criteria. This map
adds no parallel tracker or changes to other repositories.
Independent preparation can overlap within CONTRIBUTING's work-in-progress limits.

For each slice use the existing cycle: real need, fixed acceptance examples,
decision-changing comparison where needed, behavioral TDD, integration and
measurement, then a recorded disposition and regression protection. Keep failed
and inconclusive candidates. Route fixes to the narrowest responsible layer:
application, library, compiler, runtime, tooling or language design. New semantic
or authority choices retain their approval gates.

### Application-to-language feedback carry-forward

Added 2026-10-05: [Sun's application-feedback example](research/languages/sun.md)
reinforces the existing cycle above. In each application's existing results or
upgrade record, retain the exact compiler/library/target, minimal reproduction,
workaround and measured cost, responsible language/library/tool/host layer, and
resolution or reopen trigger. Link the owning issue/experiment rather than create
a parallel tracker. At a relevant packaging upgrade include native linker/ABI
versions; at a tutorial change prefer tested source examples over drifting copies.
These are review duties for actual friction, not a new mandatory trial, another
LOG-005 gate, or permission for a Lab/FORGE rewrite.

### Convex-informed results-service candidate

Added 2026-10-01: the [Convex ecosystem research and unrun comparisons](research/languages/typescript.md#convex-ecosystem-follow-through--2026-10-01)
refine the existing database/web-service portfolio and possible Performance Lab
feedback loop. A future bounded results service could submit a synthetic run,
commit its pending analysis job atomically, recover interrupted work and update
a live result view through an isolated analysis component. Compare ordinary
queries/polling and explicit transactional job state first; the dossier owns
the alternatives, independent histories, failure controls and cost measures.

Current alpha closure stays first. Activate only after the required source,
host, storage and (when used) concurrency support has evidence and a real
consumer is selected. The owning repository still needs its bounded task and
cross-project authority. No Convex dependency/service, Lab implementation or
FORGE deployment is created here. Stateful components and durable workflows are
candidates, not mandatory language machinery or universal self-stabilization.

### Comparators for the existing application sequence

The October 1 [application ecosystem deep dive](experiments/process-018/ecosystem-comparison.md) adds
source-backed alternatives and unrun tests to this sequence, without starting
another portfolio. At the first resource-owning library consumer, use the shared
ZIO/Cats Effect/Effect composition comparison. For the cross-language FORGE slice,
compare ordinary pinned commands and explicit manifests with Dagger-style execution
graphs and Encore-style application models. Keep source-derived requirements
separate from grants, expose local/provider differences and test a native-tool exit.

For the results-service candidate, compare explicit transactional job state with
Temporal/Restate-style durable work and Convex/SpacetimeDB operation boundaries.
Add Zero-style optimism, Orleans-style actors or Materialize-style maintained
views only when the actual consumer needs their responsiveness, state ownership
or repeated-query benefit. Test each addition separately. The shared dossier
owns exact alternatives, independent histories, negative controls and costs.

The new requirements distinguish acknowledgement from authoritative observation,
include replay after code/schema changes and deduplication expiry, test revocation
and client-data retention, and measure cold reconstruction as well as steady work.
Benchmark samples must represent genuine identified execution, never cached output
relabeled as new measurements. No new toolchain, database, scheduler or service
is selected; alpha remains first and cross-project implementation still needs
its own bounded task and authority.

### Hybrid testing consumer gate

The October 1 [TesterArmy e2e comparison](experiments/process-018/ecosystem-comparison.md#hybrid-application-testing)
adds an optional application/FORGE testing route, not language machinery or an
alpha dependency. Activate when a real supported interface needs adaptable
journey tests; keep the current CLI's deterministic public-command tests and do
not invent a UI or adapter for this study. Compare ordinary scripts, live hybrid
steps and checked replay using identical fixed outcomes and required paths.
The shared review owns independent state fixtures, hidden faults, cost measures,
replay/authority limits and stop criteria. Performance Lab could measure those
trials, but its measurements cannot be their sole correctness oracle. Agent
workarounds must not hide broken required interactions. Cross-project execution, dependencies and
model usage still need the consuming task's scope and authorization. No trial ran.

### Agent tooling consumer gates

The October 2 [agent-engineering review](experiments/process-018/agent-engineering.md) assigns all eighteen
suggestions to existing B6-B10 owners and five shared, unrun comparisons. Reuse
durable jobs and hybrid testing above rather than creating parallel projects.
Context/memory/routing activates at the next authorized B8 usability trial;
tool authority/recovery at a changed action boundary; spend/privacy at the first
metered or sensitive-data consumer. Serving/cache/speculation requires a measured
bottleneck and actual provider/runtime control. Model training or a production
canary requires its own demonstrated need, data authority and release/rollback
scope. These are triggers, not newly opened implementation tasks.

Language/runtime foundations remain in ANVL; workflow, context and memory policy
belong in libraries/tools; model-serving optimization belongs to the serving
implementation. Agent logic, tool execution and storage have distinct authority
and lifecycle responsibilities, but need not be separately deployed. Compare a
single bounded process before distributing them. Independent storage maintenance
must not gain tool credentials or rewrite approval/effect history.

Finish the current alpha first. Later Lab/FORGE consumers may evaluate these
mechanisms under the existing cross-project scope gate; neither a Lab rewrite
nor a custom agent infrastructure stack is a prerequisite. All new comparisons
remain unrun, with no claims of model productivity, security or cost improvement.

## Ownership and limits

Use [DESIGN.md](DESIGN.md) for the full document map, accepted decisions and research. Update status, scope and evidence in the linked owners, then review and regenerate. This generator does not approve decisions, infer completion from test counts, execute programs, reconcile contradictory claims or prove evidence remains valid. Those remain explicit review and qualification duties.
