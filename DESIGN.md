# ANVL design handbook

Non-authoritative navigation: this is the current reading guide to ANVL's design,
implementation evidence and open questions, not a second specification.

## Document map and reading order

For orientation: README -> this handbook -> the topic's owning record below.
For a change: CONTRIBUTING -> existing task/experiment -> required authority
decision -> evidence -> affected inventory rows -> handbook review. This is a
navigation order, not permission to implement an unapproved design.

| Question | Owning document / record | Boundary |
| --- | --- | --- |
| How do I start/run ANVL? | [README](README.md) | Entry point and commands; expandable milestone notes are historical evidence, not current qualification. |
| How far along are the compiler, features and programs? | [Generated progress dashboard](PROGRESS.md) | Cascades task/quality records, feature coverage, current application execution and native/program/ecosystem plans; no inferred completion percentage or fresh qualification. |
| Are research, delivery owners, code, tests and evidence connected? | [Generated trace report](experiments/process-018/traceability.json), [owning routes](research/feature-design-evidence-audit-2026.md), [checker](tools/traceability.ps1), [tests](tools/traceability.tests.ps1) and [audit evidence](experiments/process-018/traceability-validation.json) | Checks structural routes and code-output declarations; lists selected stale inputs and unverified host artifacts. Broad scopes are not exact change evidence, function-level coverage or current qualification. |
| What is the current design and where is its evidence? | This handbook | Navigation and bounded summaries, not a second specification. |
| What actually governs behavior? | [Specification graph](spec/spec-graph.json), its normative assets and accepted decisions indexed below | Research, implementation behavior and historical guide prose cannot override accepted authority. |
| How do we research, challenge, implement and qualify changes? | [CONTRIBUTING](CONTRIBUTING.md) | One pressure-test checklist plus TDD, oracle, evidence and upkeep rules. Review duties are not all machine-enforced. |
| Which capabilities exist or are missing? | [Feature inventory](research/language-feature-inventory-2026.md) | Owns F01-F34 and bounded support status; not a parity score. |
| What do other languages have, what do we want, and what remains in ANVL? | [Individual feature inventory](research/language-matrix/SUBFEATURES.md), [broad language matrix](research/language-matrix/MATRIX.md), [method and research ownership](research/language-matrix/README.md), [generator](tools/language_matrix.py) and [tests](tools/test_language_matrix.py) | 65 live comparator subjects plus ANVL, including the October 5 partial Sun/Vx/Kaikai additions outside frozen checkpoint 021. Precise subfeatures retain separate intent, documentary and execution states; unknown children never inherit parent support and candidates do not approve semantics. |
| Which alternatives and prospective ideas should we compare? | [Comparison register](research/feature-comparison-and-prospects-2026.md) | Owns P01-P09 routing and language comparisons; AI/HC/RI catalogs stay linked prior-art inputs. |
| What have we learned from a particular language? | [Language research records](research/languages/README.md) | The original fifty-record screening and twelve-entry addition queue retain their dated scope; the matrix above owns expanded review states. Findings are not whole-language completion or feature approval; overlapping ideas reuse capability comparisons. |
| How will the language/history research become development decisions? | [Completed finite language-learning campaign](experiments/process-018/language-campaign.md) and [prioritized handoff](research/feature-comparison-and-prospects-2026.md) | 50 selected-question records, ten batch reviews and 72 routed dispositions; research completion is not feature completion. Explicit development gates remain. |
| Where is the retained comprehensive research backlog? | [Campaign plan](experiments/process-018/comparative-research-campaign.md), [progress ledger](experiments/process-018/comparative-research-progress.json) | Frozen 62-subject/365-question scope plus prior idea registers and reviewed evidence. Broad coverage is backlog, not the active delivery goal or a prerequisite for LOG-005; the application plan below owns current execution. |
| What was learned about foreign adapters and host boundaries? | [B7 evidence and development handoff](experiments/process-018/host-boundary-review.md) | Owned-decoder comparison and current grant/worker replays; representation, lifetime, native ABI and OS containment remain separate obligations. |
| How do we address unintended behavior across security boundaries? | [Security composition research and consumer checks](experiments/process-018/security-composition.md) | Weird machines, secure compilation and hostile protocol histories; existing B6-B10/LOG owners, explicit assumptions and unrun follow-through, not a security theorem. |
| What was learned about compiler queries and AI tooling? | [B8 evidence and development handoff](experiments/process-018/tooling-query-review.md) | Finite queries, current source correspondence and measured evidence costs; retain worklist and existing authority boundaries, not a productivity claim. |
| What does AI-native promise and how will we demonstrate it? | [AI-native product contract](experiments/process-018/ai-native-contract.md) | Stakeholder hypotheses, existing F/P/B owners, independent workflow comparisons and model/tool evolution; a product direction and review duty, not implemented scope or demonstrated advantage. |
| Which agent infrastructure ideas belong in ANVL, libraries or external tooling? | [Agent engineering research](experiments/process-018/agent-engineering.md) and [integration validation](experiments/process-018/agent-engineering-validation.json) | Eighteen dispositions, five unrun shared comparisons, context/memory/authority boundaries and optional serving optimizations. No mandatory agent platform or new Core features. |
| What was learned about packages, identity and upgrades? | [B9 evidence and development handoff](experiments/process-018/package-identity-review.md) | Same public interface can hide changed behavior; exact subjects, action context, provenance and current permission remain separate. Solver/migration/bootstrap gates stay open. |
| Where are research/experiment gaps and decision deadlines? | [Feature/design audit](research/feature-design-evidence-audit-2026.md) and [frontier ledger](experiments/design-coverage-001/ledger.json) | Audit routes capabilities to shared batches; ledger owns governed frontier timing. Neither is a substitute for an executed trial. |
| What are we doing next and what counts as done? | The active task and its existing plan, currently [application delivery](experiments/log-cli-001/plan.md) | Task cards scope work; plans hold ordered checklists, not new language authority. |
| What useful outcomes are we delivering, and for whom? | The CLI-alpha S1-S5 story map in the [application delivery plan](experiments/log-cli-001/plan.md) | Links user outcomes and examples to existing R01-R12/task/evidence records; not another tracker or validated demand. CONTRIBUTING owns prioritization, WIP and batch review. |
| How will ANVL, FORGE and Performance Lab validate and improve one another? | [Ecosystem validation path](experiments/process-018/ecosystem-validation-path.md) | Application-first direction, cross-language tooling, staged dogfooding and bounded recovery; planned integration, not three completed products or a new alpha dependency. |
| What actually ran, failed or remains unqualified? | The task's linked experiment results and agent/quality evidence; [PROCESS-018](tasks/PROCESS-018.json) names its required evidence | Dated input-bound observations, explicit pending checks and limits; no retrospective rewriting of frozen results. |

Document hygiene: one owning record per fact, links elsewhere, dated status and
explicit supersession. Update the owning record before this summary. Do not move
or delete bound research/results merely to tidy directories. If records conflict,
record the discrepancy and resolve authority/status rather than selecting the
newest prose automatically. Older experiment text retains its original context.

The October 5 partial screenings of [Sun](research/languages/sun.md),
[Vx](research/languages/vx.md) and [Kaikai](research/languages/kaikai.md) route
ownership/concurrency, bundles, placement/compiler cost and agent-workflow
counterevidence into existing consumers. The [shared language watch](research/languages/watch.md)
tracks relevant updates with bounded, explicitly reported coverage. These are
not executed qualification, approved ANVL features or another LOG prerequisite.

The [dashboard generator](tools/progress.ps1) and its
[behavioral controls](tools/progress.tests.ps1) read existing owners; the
[implementation record](experiments/process-018/progress-dashboard.json) retains
TDD and integration evidence. CONTRIBUTING owns the single refresh workflow.

For the product goals, original roadmap and AI-native delivery, start with
[progress](PROGRESS.md). The [comparison register](research/feature-comparison-and-prospects-2026.md)
summarizes the measures, tradeoffs and evidence gaps. It owns the reviewed
scope, disposition and next test for each outcome. Its roadmap
audit reviews existing commitments. Its idea gap review compares additional
capabilities with their closest prior work and records five small probes.
These proposals carry no new language or host authority. The guide
owns the milestone gates, first backlog and parallel workstreams. The
[ANVL profile](research/language-matrix/detail-profiles/anvl.md) separates
selected features from the broader research inventory. The ordinary check detects
drift in the table and directly linked test files. Running those tests, judging
coverage and measuring the benefit to reviewers remain distinct steps.

### How documented ideas become development work

The existing records form one chain, not competing roadmaps:

1. **Prior art and hypotheses:** the language catalogue, AI survey, historical HC
   catalogue, recovered RI/RX portfolio and ecosystem dossiers retain sources,
   contrary evidence and limits. Their local IDs and dated dispositions are not
   additional implemented language features.
2. **Shared capability and comparison:** the F/P inventory and feature audit map
   overlapping ideas to B1-B10 and the fourteen design dimensions below. A new
   source extends that comparison instead of creating a duplicate implementation.
3. **Activation and authority:** the frontier ledger and actual consumer task
   determine prerequisites and the latest safe decision point. CONTRIBUTING owns
   the common process; semantic/protocol changes retain governed owner approval,
   while individual actions still require current grants.
4. **Execution and evidence:** the consumer freezes its contract/oracles, uses TDD
   for behavior, measures alternatives and records failures and a disposition.
   Its support row changes only to the evidenced scope.
5. **Navigation and freshness:** the handbook, generated progress and trace report
   reflect those owners. Reachability and current hashes are not scientific
   adequacy, execution, qualification or independent review.

Development order remains developer alpha, one real Performance Lab feedback
loop, one cross-language FORGE slice, then distinct proof applications after
their prerequisites. Preparation may overlap; a research candidate is not an
alpha prerequisite. Declined/deferred ideas stay declined/deferred unless their
recorded trigger is met. Language foundations, optional library policies and
external model-serving choices remain separate layers.

## Start here

Language-learning follow-through (2026-09-29): the finite campaign is reconciled.
Use the comparison register's handoff for priorities, not earlier dated "next
batch" notes. [B1's current core replay](experiments/process-018/core-execution-review.md)
passed25 tests and reproduced two unsupported paths at that checkpoint. The
[developer-alpha source checkpoint](experiments/log-cli-001/alpha-checkpoint.json)
subsequently closes the unit-return signature gap and adds ANVL UTF-8 span
validation; indexed inout remains unsupported. LOG-003 profile/full-line
work remains the delivery priority; B10 current native-input requalification is
separately required before native claims. No support label is promoted by research.

ANVL has a working Rust-based compiler frontend, two interpreter paths, and a
bounded WebAssembly backend. It does not yet have a production native backend or
a supported release. Current work aims to make substantial CLI programs usable
in ANVL; the first log-analysis application is still being built.

A1 checkpoint (2026-09-12): shared structural output validation, consuming typed
reuse, admitted SSA output and a source-owned reference adapter are implemented.
Current source/Wasm observation CLIs and admitted change evaluation distinguish
late output failure from pre-execution rejection. See
[PROCESS-016 results](experiments/process-016/results.json) for bounded evidence:
production reservation controls, structural-output measurements and current
artifact checks and the complete repository aggregate passed at that checkpoint.
LOG-003 is now in progress: see the [first application slice](experiments/log-cli-001/log003-decimal-results.md).
Its checked decimal tests pass under diagnostic budgets. The
[indexed-read optimization](experiments/log-cli-001/index-read-results.md) removes
physical reference copies for pure indices with about 76% lower requested allocation
traffic in the large repeated-read workload. Logical charges and default reference
budget failures remain; the new UTF-8 probe also exposes expensive full-line
execution despite higher experimental logical limits. Application capacity is
still unqualified. The [blocker research](experiments/log-cli-001/alpha-research.md)
now has an [October6 accounting/preflight follow-through](experiments/log-cli-001/accounting-part19-results.json):
an opt-in reference cost policy removes whole-buffer debit from borrowed scalar
access, while normal defaults remain unchanged. Two-pass preflight and8MiB
streaming boundary tests are implemented;4096-group execution still fails the
interpreter-step ceiling. Counter reductions are not demonstrated whole-CLI speedups.
The [October6 identity-storage follow-through](experiments/log-cli-001/identity-storage-part20-results.json)
reduces runtime slots96->32 bytes with immutable identity sharing. Actual normal-limit
two-record CLI screening shows44.64%/73.22% less elapsed time on Windows/Ubuntu and
about63% lower physical peak, with290 checks per host. Single observations are not
latency guarantees. The owner-approved [part21 follow-through](experiments/log-cli-001/compact-buffer-part21-results.json)
confirms the identity benefit at128 records: actual CLI25.953s->6.141s Windows and
17.572s->3.823s Ubuntu, with unchanged output/work. The separate private compact-byte
candidate did not meet its whole-CLI retention threshold and was archived/reverted,
despite a strong helper-allocation result. Snapshot regression and tighter allocation
guards remain. Normal limits are restored;4096-group/full-capacity qualification
is still open. Future packing work needs an actual-workload conversion discriminator,
not another repetition of the same candidate or a microbenchmark-only speed claim.
The blocker research
separates metadata optimization, resource-profile qualification and evidence
reconciliation. Its measurement follow-up now completes bounded full-line cells
on both hosts/widths and compares actual metadata helpers with isolated fused/
reuse candidates. The [September 30 implementation](experiments/log-cli-001/metadata-reuse-results.md)
now adds bounded metadata reuse: 76.8% less requested allocation traffic in the
large repeated-read probe and substantial measured UTF-8 execution gains on both
hosts, with unchanged logical charges and default-budget stops. Application
profile qualification and broad evidence reconciliation remain open. The
[current delivery checkpoint](experiments/log-cli-001/plan.md)
adds ANVL line preflight (encoding/framing/depth precedence) with passing
Windows/Ubuntu literal and resource-boundary checks. A fresh Core SSA canonical
replay clears its stale live binding; this is not complete JSON parsing or CLI
qualification.
The subsequently approved explicit compiler-limit APIs preserve old defaults;
string scanning, decoded units and decoded-key equality now pass scoped two-host
checks. The [decoder comparison](experiments/log-cli-001/decoder-evidence/results.md)
retains the simpler widening loop after measured alternatives, with resource
stops reported rather than hidden. Recursive JSON/duplicate validation now passes
scoped two-host checks. The [call-storage successor](experiments/log-cli-001/decoder-evidence/call-storage-successor.json)
qualifies private SSA buffer sharing with independent preservation tests and measured
allocation reductions, without changing source semantics or logical accounting.
Required-field extraction/validation now has focused two-host literal and
fault-control results in [the record report](experiments/log-cli-001/decoder-evidence/results.md).
The [owned-key successor](experiments/log-cli-001/decoder-evidence/owned-successor.json)
adds ANVL-owned decoded names, byte ordering and validation-before-filtering with
33 ordinary checks plus one compiler probe per host. Exact wrong-result and
storage-lifetime controls pass. The [linear grouping baseline](experiments/log-cli-001/decoder-evidence/group-successor.json)
adds count/sum/max and full-table boundary evidence. Its128M reference stop remains
visible; separate larger diagnostic allowances establish behavior, not a speedup
or production profile. The [compact-index candidate](experiments/log-cli-001/decoder-evidence/index-successor.json)
passes14 tests per host at the earlier test allowances; source-only shift-helper
scoping resolves its measured SSA stop. The [cost comparison](experiments/log-cli-001/decoder-evidence/group-cost-successor.json)
reconciles48 receipts and supports provisional indexed selection: every indexed
cell completes, but small reference cases regress and insertion allocation is
substantial. [Exact promotion](experiments/log-cli-001/decoder-evidence/index-promotion-successor.json)
passes19 ordinary tests and1 capacity probe per host, including real u64 boundaries.
The larger lifetime wrapper needs4140 executable nodes; test-only8192 replaces4096
after exact/one-below checks. Compiler defaults are unchanged, not a speed claim.
[Decimal rendering](experiments/log-cli-001/decoder-evidence/render-decimal-successor.json)
now passes6 tests per host with exact bytes, capacity boundaries and deliberate
wrong-output controls. [Owned-service quoting and reservation transport](experiments/log-cli-001/decoder-evidence/render-quote-successor.json)
now have scoped two-host correctness evidence:115 compiler tests and16 rendering
tests per host, with retained executable reds and review-driven no-write checks.
The private compiler fix preserves early reservations across later arguments;
verification is unchanged. Direct graph match/propagation checks do not establish
new source support. [Row/report pieces](experiments/log-cli-001/decoder-evidence/render-row-successor.json)
have a preserved 28-test-per-host checkpoint: exact JSON/human rows and edges, maximum sizes,
no-write failures, successful empty/two-row assembly and four intended full-buffer
assertion kills per host. That success-only fixture is historical, not the driver.
The subsequent [report cursor](experiments/log-cli-001/decoder-evidence/report-cursor-successor.json)
adds sorted chunk traversal, sticky failures, idempotent termination and ANVL-loop
assembly, including a valid first row followed by rejection without a suffix.
Its 25-test-per-host campaign includes 10 cursor tests, 6 renderer regressions,
1 explicit capacity probe and 8 compiler tests; 152 paired observations/304 engine
executions and 8 intended assertion kills per host pass. The owning manifest
reconciles 36 final envelopes and 45 overall across 333 source/tool keys, with no
archive exceptions. A measured type-response requirement of 134,811 bytes uses
test-only 262,144 after exact/one-below checks; the initial stub required 131,146.
This is private application logic, not a new language feature or production profile.
[Line processing](experiments/log-cli-001/decoder-evidence/process-line-successor.json)
now adds stage-preserving preflight/record/filter/fold delegation and a fixed-three-line
ANVL first-failure/no-summary witness.26 checks per host pass,76 paired observations
and6 intended oracle assertion kills;45 receipts/334 keys reconcile. Measured
composition-only reference256M/SSA32M allowances leave other callers unchanged;
exact enforcement boundaries pass on both logical widths/hosts. No physical-cost claim.
Live I/O, actual startup, whole-stream resources and broad qualification remain open.
[Raw byte transport](experiments/log-cli-001/stream-transport-results.json) now has
scoped Windows/Ubuntu evidence:8 transport tests and10 existing host regressions
per host,2 Windows assertion kills, exact archived inputs/variants. It delegates
one std::io call, handles short transfers and closes malformed requests without
hidden retries. LOG004 is in progress; live dispatch, observations and containment
remain pending. No F30/F33 support promotion.
[Binding-asset preparation](experiments/log-cli-001/binding-assets-results.json)
passes six source-type/admission tests on each host and static catalog controls.
Four result/error types and three recorded signatures have content identities;
that dated checkpoint did not install the catalog. Literal shapes, malformed
values and identity controls are checked, not live permission or protocol behavior.
The initial unary-payload fixture error is preserved and corrected under Decision0047.
The owner [approved the resolve/type/semantic scope extension](experiments/log-cli-001/owner-approval-startup-and-bindings.json)
for trusted declaration implementation; no external-function grammar, global prelude
or source impersonation. [Trusted declaration integration](experiments/log-cli-001/decoder-evidence/trusted-compiler-successor.json)
authenticates the fixed assets and installs resolver/checker-owned declarations.
160 affected tests pass per host (12 focused resolver, 7 focused checker), with
Read/Copy access, `io` inference, profile identity and unchanged pure resolution.
Two deliberate checker faults are caught per host; restored checks pass. The
[semantic successor](experiments/log-cli-001/decoder-evidence/trusted-semantic-successor.json)
now checks profile equality, exact source sets and duplicate module paths, then
materializes bodyless signatures, authenticated content and dependencies under
existing budgets. 97 affected tests pass per host; six assertion faults are caught
per host in that dated campaign. The
[executable successor](experiments/log-cli-001/decoder-evidence/trusted-execution-successor.json)
now lowers authenticated source calls through the existing HostCall path. It
retains complete checker/semantic source/profile agreement, exact application and
library selection, and graph-owned operation identity. All three aliases compile
and admit; the source-owned adapter qualifies only parameterless flush replay.
119 affected tests pass per host (one historical measurement ignored), with three
fault kills per host. Literal Done/Failed responses pass both engines; malformed
discarded responses fail before execution. That checkpoint makes no live grant,
full CLI or physical-cost claim; the later startup checkpoint below adds measurements.
[Startup's compact Copy-array proposal](experiments/log-cli-001/startup-proposal.md)
is recorded as the accepted [Decision0049](spec/decisions/0049-copy-array-repetition.md).
The [frontend checkpoint](experiments/log-cli-001/decoder-evidence/array-repeat-frontend-successor.json)
qualifies distinct repeat syntax, target-sized literal lengths, bounded Copy/type
checking, constant evaluation and explicit semantic identity:169 affected tests
pass per host, with three deliberate faults caught per host. Constants evaluate
the seed even atN0 and charge fully expanded logical values; defaults are unchanged.
The [execution successor](experiments/log-cli-001/decoder-evidence/array-repeat-execution-successor.json)
implements compact reference/SSA repetition, bounded type/Copy admission and schema0.3.
179 affected tests pass per host and3 deliberate faults are caught per host;
45 receipts/32 snapshots reconcile. Real source buffers256/4096/65536 execute,
while all exposed Wasm emit/CLI routes reject.
The [startup successor](experiments/log-cli-001/decoder-evidence/startup-successor.json)
adds an ANVL-owned Workspace with all six buffers, including Group4096, and no host
arguments.14 constructor plus2 startup tests pass per host, with3 deliberate faults
caught per host and exact production restoration. Raw Return/Break qualification
does not promote source statements. Actual default-budget rejection remains;
finite diagnostic allowances enable the positive case without changing defaults.
Bounded instrumented measurements observe reference112MB versus SSA326MB incremental
requested-heap peaks for startup plus output validation. This is a returned-workspace
test, not the live driver's dataflow or RSS. The live CLI, application profile,
whole-stream resource work and full gate remain open. One early Windows13-test
binary archive exception is retained; all final, measurement and fault binaries
are archived. This is not total host-OOM containment or a support-label promotion.
Prior checkpoints remain dated; changed inputs require scoped current replay.
[Framing qualification](experiments/log-cli-001/decoder-evidence/framing-successor.json)
adds27 checks per host:10 framing,13 processing and4 report regressions.188 paired
observations/10 intended assertion kills per host and75 receipts reconcile.
ANVL handles LF/CRLF, delayed CR, final/empty EOF, first-line stop and capacity.
Composition uses supplied buffers and preflight/record validation, not live I/O.
Measured graph requirements receive scoped8192 test headroom after exact/one-below
checks; shared/default/runtime budgets stay unchanged. New compiler work reopens
broad input qualification; feature support labels remain unchanged.
The approved explicit TypeLimits configuration preserves defaults and clears the
compiler blocker with measured diagnostic allowances; this is not a full CLI or
whole-workload resource qualification. Production-limit tuning is deferred to whole-application
LOG-005 qualification, with earlier review only for measured capacity/safety or
trust-boundary changes. Existing safeguards remain; no speculative limits added.
A1's original completed receipts
are retained; broad input-bound receipts for PROCESS-015/016 and LOG-002 await
requalification after these additions. This is not a complete language or alpha.
Structural admissibility is not proof of authentic execution or external effects.

The [application delivery plan](experiments/log-cli-001/plan.md) now contains the
developer-alpha methodology: scope/baseline freeze, prerequisite batches, real
applications, reuse and final qualification. A0 v1 freezes 12 required acceptance
rows (0 fully qualified, 8 partial, 4 without a complete witness at baseline) and
a bounded CSV-to-JSON Lines converter as the second workload. This is a CLI alpha,
not a claim that ANVL is fully featured or that new source semantics are approved.

Decision 0047 acceptance (2026-09-09): the owner accepted the typed-output
proposal plus its six reviewed clarifications. See the
[accepted amendment](spec/decisions/0047-complete-nominal-identity-and-admission.md)
and [A1 checkpoint and current follow-up](experiments/process-016/plan.md).
Production implementation reached bounded A1 qualification on 2026-09-12;
later input changes reopened qualification, not the accepted design. The isolated
prototype is not runtime evidence; use the production tests, measurements,
consumer checks and current receipts linked above.

- **What governs behavior?** The [specification graph](spec/spec-graph.json) identifies
  the current normative assets, including accepted decisions. Implementation behavior
  and research proposals cannot silently change those rules.
  Its metadata currently lags Decision0042's approved preflight-containment
  amendment; binding verification rejects that drift. The
  [current assessment queue](experiments/log-cli-001/plan.md)
  owns reconciliation, not substitution of current bytes into historical receipts.
- **Where is the full language design?** The [Unified Development Guide](anvl_unified_development_guide_v0_4.md)
  covers source semantics, compiler/runtime architecture and long-term development.
  Its header and some passages are historical: accepted patches supersede them.
  Full graph-to-guide regeneration is not implemented. Do not read the guide alone
  as the current acceptance boundary; for example, Decision 0044 supersedes its
  mandatory initial MLIR route.
  Historical "next M0/M1" passages and unchecked milestone lists are not today's
  backlog. Illustrative task/schema records and future CLI commands are not current
  runnable examples; use README commands and the graph's current schemas. The
  [documentation audit](experiments/process-018/audit-closeout.md) records remaining
  authority wording/presentation issues and their required resolution gates.
  LR14's [owner approval](experiments/process-018/owner-approval-lr14.json) selects
  checked integer shift counts with unchanged literal defaults. The subsequent
  [Decision 0048](spec/decisions/0048-checked-count-fixed-width-shifts.md) approves
  fixed-width bit loss and records semantics 0.3.3. Authority, type/constant checks,
  reference/SSA execution and the existing unsigned source subset are implemented;
  [validation and limits](experiments/process-018/shift-implementation.md) separate
  this tested slice from still-pending full qualification and unsupported backends.
- **Why were choices made?** Read the topic below, its accepted decisions in the
  decision index, and the linked research/results. The [design-review ledger](experiments/design-coverage-001/ledger.json)
  records alternatives, risk, evidence, rollback and reopen triggers.
- **Where did our priorities go?** [Conversation traceability](spec/conversation-traceability.json)
  maps project themes to rules and decisions. [Repository status and commands](README.md)
  and [contribution rules](CONTRIBUTING.md) cover daily work.
- **Which programmer capabilities do we cover?** The [cross-language feature inventory](research/language-feature-inventory-2026.md)
  surveys 32 external language/family entries, maps 34 capability families to
  ANVL evidence and gaps, and defines follow-up evaluation. It is a first-pass
  research baseline, not feature-parity evidence or approval to add new semantics.
  The [comparison and prospective-feature register](research/feature-comparison-and-prospects-2026.md)
  adds side-by-side mechanisms, demand evidence and nine candidate experiments
  routed to existing research and implementation homes to prevent duplicate work.
  The [2026-09-25 feature/design audit](research/feature-design-evidence-audit-2026.md)
  maps all 34 capabilities, nine prospects and 14 design dimensions to evidence
  gaps, shared comparison batches and decision timing. The
  [concurrency comparison plan](experiments/memory-model-001/concurrency-comparison-plan.md)
  specifies candidates, common workloads and composition/fault checks; it is
  planning, not executed threaded or weak-memory evidence. Existing accepted
  application-first work remains the implementation priority.

### Reading status and evidence

- **Accepted:** an approved design, not necessarily implemented.
- **Implemented:** a stated subset has code and execution evidence, not every
  combination or backend.
- **Measured:** a result for a particular workload, revision and environment.
- **Qualified:** the required checks pass for the declared input set and scope.
  Changed inputs can reopen qualification without demonstrating a runtime defect.
- **Planned:** intended work, not an implementation or a passing experiment.

A **gate** is a required checkpoint; a **receipt** binds evidence to its reviewed
inputs. An **oracle** supplies the expected answer independently of the tested
implementation. **Reference** and **SSA** name the two execution paths; SSA is the
compiler's static single-assignment intermediate form. Their agreement is useful
evidence, not a proof that shared frontend assumptions are correct.

Passing a gate does not establish universal correctness, optimality, usability or
superiority. Dated preparation and failed-attempt records remain historical even
when they contain then-current words such as "pending." Read the current task and
quality receipt alongside the latest dated result; a later input change can reopen
a previously completed checkpoint.

## Current baseline

| Dimension | Current state and controlling record |
| --- | --- |
| Language identity | ANVL, pronounced "anvil": AI-Native Versatile Language. AI-native is a design target, not a demonstrated productivity advantage. |
| Source authority | Core source semantics 0.3.4, `core0-2026`; the graph lists 52 accepted decisions. Decision0049 records the owner's exact Copy-array repetition approval; frontend/constant and schema0.3 runtime checks have scoped evidence, separate from pending complete startup qualification. This handbook grants no additional syntax redesign. |
| Usable source path | The [quickstart](examples/quickstart.anvl) checks and returns 42 through reference and SSA execution. The [bounded executable manifest](examples/quickstart.executable-manifest.json) fixes its scope. A [source-written telemetry component](examples/telemetry-validation/README.md) now runs with typed CLI arguments; [delivery evidence](experiments/delivery-vertical-001/results.json) covers its predicates, lazy execution and two Wasm engines on Windows/Ubuntu, plus a passing Windows aggregate gate. DELIVERY-002 is complete; the source-to-execution subset remains smaller than the full language. |
| Portable backend | [M2-006](tasks/M2-006.json) is complete at its bounded evidence level. The [2026-09-04 dependency-requalification checkpoint](experiments/dependency-upgrade-001/README.md) must be read alongside historical M2 measurements; neither qualifies later working-tree changes. |
| Native backend | [M3-GATE](tasks/M3-GATE.json) is complete: reversible direct LLVM first. Native routes have experimental evidence; production native lowering is not implemented. The [accepted sequence](experiments/native-backend-001/proposal.md) starts with M3-001 contract/admission. |
| Conformance | Retained [Stage-0](conformance/implementations/stage0.json) claims list 158 of 312 obligations; the [case inventory](conformance/cases/index.json) has 111 cases. Their older authority pins are not current qualification. The [assessment plan](experiments/log-cli-001/plan.md) tracks case-aware migration; these different counts are not a percentage of readiness. |
| Release | No supported public release. [RELEASE-001](tasks/RELEASE-001.json) requires genuine independent review before public release; review is not certification. |

## Design dimensions

### Shared development and validation direction

The [ANVL FORGE and Performance Lab path](experiments/process-018/ecosystem-validation-path.md)
records the owner's direction: useful applications first, one independently
checked measurement/improvement loop, a bounded cross-language toolchain workflow,
then broader portfolio and user validation. FORGE is language-independent; these
projects remain separately usable and do not replace independent correctness,
security or release review. Integration and ports are planned, not implemented.

Self-stabilization is explicit in that path and the existing STAB-001 through
STAB-004 contracts. The [bounded service recovery checkpoint](experiments/recovery-closure-001/README.md)
must not be read as autonomous recovery of arbitrary application state. New
recovery claims need fault models, convergence/closure checks and preserved
authority; safe quarantine is distinct from restored useful service. Other
historical and prospective ideas retain their existing research and task owners.

The owner-selected implementation priority is application-first: finish useful
source capabilities and the frozen CLI workloads using existing execution paths
before broader native implementation. The [application plan](experiments/log-cli-001/plan.md)
and [task progress](experiments/log-cli-001/results.json) own that work. M3's internal
sequence and release gates are unchanged.

[LOG-001](tasks/LOG-001.json) completed contract preparation.
[LOG-002](tasks/LOG-002.json) reached the bounded A1 capability checkpoint, then
reopened for changed-input qualification; [LOG-003](tasks/LOG-003.json) is in
progress. Neither milestone claims a finished application. The
[A1 prerequisite plan](experiments/process-016/plan.md) distinguishes its dated
completion evidence from current follow-up. [Decision 0046](spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md)
approves the streaming-host contract; LOG-004 now has scoped private Linux ANVL
file/stdin worker evidence. Its baseline16-record limit failure is diagnosed;
a temporary higher-work variant completes128 records slowly. No stable profile
is approved; Windows and the user-facing CLI remain unqualified. The application
plan owns the current queue.

The earlier [DELIVERY-001 through DELIVERY-005 plan](experiments/design-coverage-001/delivery-plan.md)
closed its narrower telemetry/workflow/recovery/cost scope. It is not the same
as the active LOG/alpha program. For current capability detail, use the feature
inventory; for historical source/storage measurements, follow the application
plan's dated results rather than treating those checkpoints as a second backlog.

### 1. Source notation, density and type inference

**Current:** readable source, deterministic parsing/formatting, bounded bidirectional
typing and controlled inference. Private effects can be inferred; public effects
are explicit. The quickstart is not a demonstration of minimum notation.
**Reasoning/evidence:** [type alternatives](experiments/type-system-001/research.json),
[implemented checker](experiments/type-checker-001/results.json), and Decisions 0011-0018/0026.
**Open:** useful meaning per model token and per human review effort is not established.
Revisit unnecessary annotations, literal notation and boilerplate when equivalent
programs demonstrate a benefit without ambiguity, hidden effects or weaker diagnostics.

### 2. Names, modules, operators, constants and patterns

**Current:** hermetic module identity, exact operator authority, finite target-aware
constant evaluation and bounded pattern usefulness. These favor predictable behavior
and bounded work over a general solver or compile-time execution system.
**Evidence:** [module comparison](experiments/module-system-001/results.json),
[operator implementation](experiments/operator-typing-001/results.json),
[constant research](experiments/constant-engine-001/research.json),
[pattern research](experiments/pattern-usefulness-001/research.json).
**Open:** broader inference, trait/overload and package orchestration choices require
their own evidence; a checked construct is not automatically supported by every backend.

### 3. Ownership, access and memory families

**Current:** conservative owned values and bounded affine/read/inout analysis;
additional storage families are explicit, pay-for-use directions, not ambient runtimes.
**Reasoning/evidence:** [memory alternatives and exclusions](experiments/memory-model-001/results.json),
[ownership implementation](experiments/affine-flow-001/README.md),
[access implementation](experiments/access-model-001/README.md); Decisions 0023-0025.
**Open:** production Region/Shared/Graph/Raw families, concurrency, general FFI,
first-class borrowing and cross-profile memory costs remain separate gates.
The linked concurrency plan extends the existing memory research at those gates;
the earlier abstract models do not establish real shared-object safety or costs.

### 4. Failure, effects, contracts and resource bounds

**Current:** closed effect summaries, bounded contract checking and explicit distinctions
between panic, recoverable allocation failure and resource abort. Inference does not
mint runtime capabilities or external approval.
**Reasoning/evidence:** [research](experiments/effect-contract-resource-001/research.json),
[results](experiments/effect-contract-resource-001/results.json); Decisions 0021/0026/0028.
**Open:** richer effects/contracts and new runtime families must preserve observation
order and failure meaning. Resource counters and test ceilings are not universal speed guarantees.

### 5. Semantic representation, execution and compiler interfaces

**Current:** typed semantic graphs, separate content/lineage identities, verified
Core SSA, reference/SSA interpreters and dedicated checked-source elaboration.
This separates source meaning from representation and backend choices.
**Evidence:** [graph results](experiments/semantic-graph-001/results.json),
[SSA results](experiments/core-ssa-001/results.json),
[SSA execution](experiments/ssa-execution-001/results.json),
[source elaboration](experiments/source-elaboration-001/results.json).
**Open:** public transport/ABI stability, persistent caches and broader source lowering
are not implied by internal graph support. Representation changes require versioning and correspondence checks.

DELIVERY-002 additionally connects specified u8 comparisons and lazy booleans to
source lowering and the existing admitted Wasm instructions, and fixes a reduced
zero-argument-call verifier defect. It does not change language semantics or the
restricted host's authority. The source component is small; workflow effectiveness
and recovery integration are separately tracked in DELIVERY-003 through DELIVERY-005.

The [workflow diagnosis](experiments/agent-workflow-closure-001/README.md) preserves
the frozen study while separating grading/interface defects from wrong answers,
nonuse and transaction applicability. A published experiment-local typed-fact
grader now has Windows/Ubuntu controls; it is not a new protocol, semantic repair
permission or fresh productivity result. The bounded in-memory telemetry change
now has committed-source reference/SSA execution and evidence-derived review;
the [fresh pilot](experiments/agent-workflow-closure-001/pilot-results.json) additionally
records six correct typed reviews and two checked preparations that withheld apply
authority. C2 obtained proposal/validation receipts. DELIVERY-003 is complete at
this small, instructed preparation scope; natural-use productivity, independent
review and population safety are not established. Recovery/cost integration is
separately complete in DELIVERY-004/005. The pilot also preserves a failed checker-identity preflight and the
current CLI's unhelpful empty literal-rejection diagnostic, with revisit triggers.

[Recovery evidence](experiments/recovery-closure-001/results.json) now includes
TDD fixes for malformed-notification quarantine and consumed-approval preflight,
composed two-document recovery, interrupted responses and host-epoch controls.
The service has versioned retained-ID limits and fail-first guard/identity tests.
[Decision 0045](spec/decisions/0045-bounded-service-session-state.md) has
[owner approval](experiments/recovery-closure-001/owner-approval.json) for explicit
versioned limits and fail-closed exhaustion. The
[protocol migration checkpoint](experiments/recovery-closure-001/protocol-042-checkpoint.json)
records accepted authority, separate successor schemas, bound limit identities and
35 passing service tests on Windows and Ubuntu, current adapter qualification and
a passing full integration gate. The [acceptance audit](experiments/recovery-closure-001/acceptance-audit.md)
maps individual properties and boundaries. [Delivery consolidation](experiments/delivery-closure-001/results.json)
records measured source, wire, artifact, process-time and memory costs; the
[handoff and explicit deferrals](experiments/delivery-closure-001/closure-audit.md)
keep M3 and public-release obligations intact. DELIVERY-004 and DELIVERY-005 are
complete at this bounded scope, not production or population-level assurance.

### 6. Diagnostics, AI tools and authorized changes

**Current:** structured diagnostics and bounded semantic tools; verified proposal,
validation, externally checked approval, one-document in-memory apply and replay.
Full semantic data is available selectively rather than always dumped into context.
**Reasoning/evidence:** [diagnostic comparison](experiments/diagnostic-envelope-001/results.json),
[protocol results](experiments/protocol-service-001/results.json),
[transaction results](experiments/semantic-transaction-001/results.json),
[context-cost review](experiments/verified-change-001/review-packet.md).
**Open:** disk/durable/multi-document/remote changes and broader authority adapters
remain separate. Exact receipts establish a bounded safety contract, not that agents use it effectively.

Read the obligations in a patch validation receipt before showing changes.
`complete` describes the validation decision. If the candidate fails to build,
`candidate:…` gives the reason and `comparison:unavailable` means the service
withheld both interface and effect lists. A checked edit rejected for an
undeclared action retains the observed changes. Even identical interfaces and
effects can hide a changed result, as the [telemetry caller test](crates/anvl-service/tests/protocol_service.rs)
demonstrates. The service currently uses effect names where the
[validation payload schema](spec/schemas/protocol-payloads-v2.schema.json)
expects hashes. This compatibility question remains open.

The [agent-engineering review](experiments/process-018/agent-engineering.md)
extends B8 with budgeted context/memory, measured routing, privacy-aware traces,
current approval and adversarial handoff checks. B7/B9 retain tool/storage and
recovery boundaries; B10 owns any later serving-cost comparison. These are
consumer-gated library/tooling experiments, not new compiler behavior. The
existing inconclusive productivity result is unchanged; no golden tool sequence,
universal memory architecture, dollar cap or model-speedup target is adopted.

#### Caller impact

The [README](README.md) shows how `anvl impact` compares
two checked versions of one source module. It matches functions by name and
compares tokens without comments or whitespace. A rename appears as a removal
and an addition. Comparing definition hashes alone would label untouched
callers as edits when a dependency changed. The report separates changes in
checked facts, including inferred effects, from local edits. It also flags
contract edits and changes in generic copy counts.
Parameter positions start at one. The report flags risk when a public
function disappears, becomes private or changes its checked signature
(including access modes or effects), generic arity or contracts. This is a review cue,
not a versioning rule.

The [report](crates/anvl-elaborate/src/bin/anvl/impact.rs) follows direct
calls backwards in each version. Each edge identifies the versions where
it leads to a change. A possible path says nothing about which branch ran.
Calls through function values remain unresolved. Dependencies through
constants and types, runtime permissions and external callers are outside this
analysis.

The [resident body checker](crates/anvl-type/src/parallel_bodies.rs) uses
checked references, including function values, independently of this report.
One fixed-width change to parameter modes or explicit effects can preserve
unrelated first-pass checks in a single module of non-generic functions
with primitive signatures, explicit effects, no contracts and no imports.
Names, parameter types, results, locations and checking configuration must
stay fixed. Recheck the edited function and every body referencing it. Other
header edits fall back to checking all bodies. Body-only edits still use
per-function text and location checks. Effect propagation, SSA verification
and admission retain their own checks.

For each supplied case the CLI checks the reference and SSA observations
within each version, then compares return values by ANVL equality or panic
payloads across versions. The [CLI tests](crates/anvl-elaborate/tests/programs.rs)
include a private constant edit that changes the result despite identical
function text. A failed build, mismatched entry signatures for a case, invalid
input, exhausted limit or disagreement prevents the report. This is a local
review aid. It establishes neither equivalence on other inputs nor a change
to the service protocol.

### 7. Portability, native compilation and ABI

**Current:** a bounded Wasm/Component path with separately controlled execution;
direct LLVM is the first production-native direction. MLIR stays an alternative,
C/GCC a differential control, and M2 Wasm remains independent.
The [experimental LLVM exporter](crates/anvl-native/src/shared/llvm.rs)
accepts only an acyclic, effect-free scalar subset after shared verification.
The [object checks](crates/anvl-elaborate/tests/freestanding/targets.py),
[host tests](crates/anvl-elaborate/tests/freestanding/host.py) and
[emulated firmware](crates/anvl-elaborate/tests/freestanding/boards.py)
measure different levels of portability. The compiler keeps
this target separate from the hosted launcher and its host grants.
The opt-in [hosted LLVM adapter](crates/anvl-native/src/shared/native/llvm/mod.rs)
consumes the same verified guards, private argument layouts and panic sites as
Cranelift. It uses the pinned Clang driver, existing linker and isolated worker
on Windows and Ubuntu x86-64. [Differential tests](crates/anvl-elaborate/tests/llvm_host.rs)
exercise both optimization levels, checked 128-bit arithmetic, floating-point
calls, aggregate and owned values, standalone execution and small applications.
The [slot planner](crates/anvl-native/src/shared/native/llvm/slots.rs) can
reuse storage for plain arrays and records after the last use of every
alias. Tagged values and values requiring destruction stay separate.
[Exclusive array calls](crates/anvl-native/src/shared/native/llvm/arrays.rs)
can reuse storage when a single reload replaces the original and direct
writes match the verified commits. A leaf entry in the single-use x64 worker
can use one private zero-initialized region of at most 64 MiB for an oversized
array. Source initialization, runtime limits and recursive frames retain
their usual behavior. The [Linux Arm64 guest](crates/anvl-elaborate/tests/arm64/guest.py)
exercises real workers under emulation. The [Mac fixture](crates/anvl-elaborate/tests/hosted_llvm/darwin.py)
separates object inspection from execution on matching hardware.
The opt-in [compact build](tools/build_compact.py) embeds a reusable launcher
in the compiler. At application build time the compiler projects the verified
program into a [typed interface](crates/anvl-native/src/shared/native/process/package/release.rs).
It keeps only reachable result layouts, argument types, panic sites and the
names needed for presentation. Panic sites share the identity of their
function and preserve the worker's original site numbers. Both standalone
formats use the same [worker protocol](crates/anvl-native/src/shared/native/process.rs).
[Standalone tests](crates/anvl-elaborate/tests/standalone.rs) cover corrupt
packages, argument limits, source independence, results and panics.
The [benchmark results](examples/basics/bench/README.md) cover six full
kernels on Windows and Ubuntu under WSL, plus Windows clean builds and
one-function edits. Timing on dedicated Linux hardware and peak memory
across the parent and worker remain open.
**Reasoning/evidence:** [portable architecture](experiments/portable-backend-001/proposal.md),
[Wasm validation](experiments/wasm-validation-001/README.md),
[Component implementation](experiments/component-projection-001/README.md),
[second-ISA record](experiments/portable-hardware-001/implementation-results.json),
[native research reconciliation](experiments/native-backend-001/closeout/research.md),
[native completion](experiments/native-backend-001/results.json).
**Open:** the production native backend, stable public ABI, full native target matrix
and per-platform SDK/debug/runtime qualification are M3 work. Object generation does not establish native execution support.

The [B10 current-input check](experiments/process-018/backend-assurance-review.md)
fails native evidence admission: five of17 live-layout bindings are stale.
Requalify the current exporter and affected downstream paths before claiming a
fresh native replay; dated architecture results and Decision0044 are preserved.

### 8. Correctness and assurance

The [testing walkthrough](examples/testing/README.md) shows how to reproduce
failures with the CLI and where the separate Lean model applies.

**Working strategy:** [CONTRIBUTING](CONTRIBUTING.md) owns the compiler-adapted
testing trophy and per-slice test map: source integration is central, with focused
unit tests, real public-tool/application witnesses, differential/generated cases
and fault controls. The [application plan](experiments/log-cli-001/plan.md) applies
it to current gaps; this is a testing policy, not newly executed qualification.
The [quality-metrics research and pilot](experiments/process-018/quality-metrics.md)
supports advisory complexity/coverage/CRAP review and scoped mutation handling;
CONTRIBUTING owns the current rules. Numeric thresholds await calibration and
owner approval. The four-region pilot and future ANVL lint/CI profiles are planned,
not implemented or measured, and cannot replace semantic/resource qualification.
**Current:** conformance, independent executable semantics, differential execution,
finite-domain tests, generated/metamorphic cases, deliberate faults and narrow
mechanized checks. Failures and excluded cases are retained.
**Evidence:** [independent semantics](experiments/independent-semantics-001/production-results.json),
[mechanized results](experiments/mechanized-assurance-001/mechanization-results.json),
[M1 reconciliation](experiments/m1-closure-001/reconciliation.json).
**Open:** shared assumptions and common infrastructure remain correlated; these
are not a whole-language or optimizing-compiler correctness theorem. RELEASE-001 cannot be satisfied by the implementing agent.

The [Bend 2 / Lean follow-through](experiments/process-018/bend-lean.md) records
selected comparator source inspection, a theorem-strength/correspondence review
and a proposed Decision 0048 numeric witness. New trials are unrun and require
the existing scope/tool approval gates; the historical 0037 model is unchanged.
The dossier also routes resource/staging/tooling/package/host ideas to existing
feature batches, without adopting Bend 1/HVM, Bend 2 or a new runtime dependency.

[B10's bounded follow-through](experiments/process-018/backend-assurance-review.md)
now classifies the eight unchanged Lean mutations and rejects actual setup failures.
Six current graph-interpreter observations check concrete inout values that a
Boolean commit label omits. No new theorem, full operational correspondence,
production verifier or independent release review is claimed.

### 9. Security, capabilities and supply chain

**Current:** explicit grants, fail-closed admission, bounded restricted-host isolation,
locked dependencies, provenance and recorded advisory checks.
**Evidence:** [security policy](SECURITY.md),
[restricted-host implementation](experiments/restricted-host-001/implementation-results.json),
[current patch-update state](experiments/dependency-upgrade-002/results.json),
[historical September 4 upgrade evidence](experiments/dependency-upgrade-001/results.json),
[dependency lock](Cargo.lock), [SPDX inventory](supply-chain/sbom.spdx.json).
**Open:** native execution is not inherently sandboxed; broader deployment/host
adapters need their own threat analysis. Historical advisory scans are not current
vulnerability clearance; production security and certification remain unclaimed.

The [security composition review](experiments/process-018/security-composition.md)
connects weird-machine and secure-compilation research to named properties,
attacker models and consumer gates. CONTRIBUTING owns the review checkpoint;
LOG-004/005 owns the first actual source-to-live-handle qualification. Existing
typed replay and ANVL suffix handling are recorded in the
[stream checkpoint](experiments/log-cli-001/decoder-evidence/stream-replay-successor.json),
not a live permission/containment result. B7/B10 retain native/FFI/proof gates,
B8 recovery must preserve authority, and B9 metadata/build work must bound
composed computation. New experiments are unrun; no support-label or milestone
promotion, universal self-stabilization, full abstraction or security proof follows.

### 10. Runtime speed, memory, footprint and compiler cost

**Current:** explicit budgets and pay-for-use principles; bounded component/host
measurements and experimental native cost samples exist.
**Evidence:** [native comparison](experiments/native-backend-001/closeout/comparison-results.json)
and [retained batch measurements](experiments/native-backend-001/batch-results.json).
**Open:** the native runtime/memory/size comparison has no defensible central score
or runtime winner; plausible candidate intervals overlap. Representative application
costs and whole-system tradeoffs must be measured before superiority claims.

### 11. Build system, bootstrap and distribution

**Current:** Rust Stage-0, pinned reproducible inputs and separate artifact/interface/
transport contracts. Rust implementation is not ANVL source syntax or a commitment
to remain Rust-hosted forever.
**Required target:** Decision 0046 records eventual ANVL implementation of the
ANVL-owned compiler, tooling, runtime, standard libraries and platform adapters
wherever practical. Rust is a replaceable bootstrap. Replacements must preserve
behavior, authority, reproducibility and resource evidence; OS/ABI/assembly and
external-system boundaries remain explicit. This is not an immediate rewrite.
**Reasoning:** guide Parts VII-IX and Decisions 0007/0008/0040; the ledger records
M4 build and M5 bootstrap gates and their alternatives.
**Open:** ANVL self-hosting, Stage-2/3 convergence, diverse compilation, signed release
closure and production cross-build publication remain future work. No self-hosting trust claim exists.

**Carry-forward review:** the [migration case comparison](experiments/process-018/migration-lessons.md)
records workload-specific precedents, disagreements and timed lifecycle/interop/
bootstrap experiments. CONTRIBUTING owns the migration review; the existing LOG
and concurrency plans apply it. This is preparation, not a Rust replacement,
public embedding ABI, executed experiment or new semantic approval.
The [feature comparison](research/feature-comparison-and-prospects-2026.md) owns
the resulting language-selection requirements: what ANVL programmers should be
able to do, current capability gaps and required demonstrations. These product
targets are distinct from the process used to migrate an implementation.

### 12. Packages, migration, domains and practical applications

**Current:** staged design and admission gates, not a complete library/registry ecosystem.
The proof-application portfolio includes CLI/service, database, toolchain, kernel,
web, embedded, numerical and other workloads after their prerequisites.
**Reasoning:** guide Parts IX/XIII, Decisions 0010/0016/0019, and the ledger's
package, migration, runtime-profile, adoption and proof-application frontiers.
**Open:** useful large applications, safe foreign-language translation, broad library
coverage and suitability across domains are not demonstrated. Reference projects must earn comparable correctness and resource results.

### 13. Human usability, AI productivity and adoption

The [AI-native product contract](experiments/process-018/ai-native-contract.md)
defines the intended human-agent engineering benefit, stakeholder hypotheses and
how evidence follows delivery. Core meaning remains independent of model choice;
versioned semantic interfaces and replaceable integrations evolve separately.
CONTRIBUTING applies this at existing planning/quality checkpoints. The contract
does not override the following evidence limits or add an alpha prerequisite.

**Current:** one fixed-corpus agent study, not a demonstrated cross-language advantage.
**Evidence:** [agent results](experiments/agent-usability-001/results.json),
[detailed token/resource results](experiments/agent-usability-001/scored/codex-cli-0.151.0-alpha.7.2/gpt-5.6-luna-low/scored-results.json),
[mainstream/AI-forward research](research/ai-native-positioning-2025-2026.json).
The richer workflow assignment achieved 65/100 secure successes versus 63/100;
the interval includes zero and the simpler baseline was retained. No C2 participant
completed the minimum full workflow; impact-review success was 0/20 in both primary conditions.
**Open:** actual syntax-tokenizer comparisons, multiple model conditions, human
comprehension, larger tasks and established-language baselines. Total tokens per
correct, verified task is the metric; characters per line alone cannot establish it.

### 14. Research, innovation and decision discipline

**Current:** risk-tiered research and competing designs, TDD for behavior, explicit
authority and revisit triggers. Research does not approve itself or establish novelty.
**Evidence:** [design audit](experiments/design-coverage-001/results.json),
[historical concepts](research/historical-concepts-2026.json),
[recovered-ideas portfolio](research/recovered-ideas-portfolio-2026.json).
**Working process:** the pressure-test checkpoint in CONTRIBUTING requires the
strongest case for and against each serious option, contrary evidence, a
decision-changing test and a disposition. The concurrency plan applies it now;
it records unresolved experiments rather than promoting a winning mechanism.
**Open:** validate promising hypotheses at their recorded milestones, including
contrary findings and kill criteria. Recheck time-sensitive external facts when a
choice activates; this handbook performs no new external-source verification.

## Evidence gaps and next reviews

| Question | Next evidence / trigger |
| --- | --- |
| What should we keep or fix in the existing repository? | The approved [five-stage assessment](experiments/log-cli-001/plan.md) reuses the first-pass inventory, carries forward scoped repairs, reviews22 original component areas and separates missing features from defects. Remaining reviews and full applicable gates are not complete. |
| Do our proofs establish useful implementation behavior? | [B10's completed review](experiments/process-018/backend-assurance-review.md) qualifies model mutation failures and current concrete observations. Broader implementation-linked proofs remain scope-gated; no whole-compiler theorem is claimed. |
| Do quality metrics find actionable risk without encouraging score-only changes? | PROCESS-018 owns the [four-region calibration pilot](experiments/process-018/quality-metrics.md), pending before mandatory numeric gates or ANVL quality-tool benefit claims. Preserve independent oracles; measure findings, misses, review cost and behavior/resource effects. |
| Can source be denser without losing abilities? | [DELIVERY-005](tasks/DELIVERY-005.json) is complete at its bounded cost-measurement scope. New notation/inference comparisons use P09/B3/B8 on equivalent tasks, with diagnostics, exact tokenizer identity when available and human/agent evidence before syntax approval. |
| Do AI tools earn their overhead? | [DELIVERY-003](tasks/DELIVERY-003.json) completed its bounded workflow diagnosis and pilot. Next benefit claims need new B8 matched tasks, model/established-language baselines and actual reviewer outcomes; the pilot did not establish productivity. |
| Does recovery match its stated boundary? | [DELIVERY-004](tasks/DELIVERY-004.json) completed its stated tooling fault model. Reopen for a new fault, state or authority boundary and compare against full rebuild; do not rerun unchanged evidence as a new result. |
| Is native code safe, fast and portable enough? | Follow M3-001 through M3-007 in the accepted native proposal; keep unknown cost axes and unsupported target cells explicit. |
| Is it useful for substantial software? | [DELIVERY-002](tasks/DELIVERY-002.json) delivered the bounded telemetry component. The active application plan now owns LOG-003/004/005 and the second alpha workload; full app/default-budget qualification remains open. |
| Is it ready for independent public claims? | Fixed-candidate external review through RELEASE-001, with separate evidence for certification, population, performance or adoption claims. |

These are not blanket rework instructions. The existing ledger records the specific
reopen conditions and deadlines. A new finding can challenge an accepted design;
changes to source acceptance, effects, schemas or behavior require a versioned
proposal and conformance patch. Keep successful lower-level machinery where it still fits.

## Decision index

Every accepted decision is linked below. Read its scope and latest
implementation evidence: "accepted" alone is not an implementation claim.

| Topic | Accepted records and reasoning |
| --- | --- |
| Authority and process | [0001 Bootstrap](spec/decisions/0001-authority-bootstrap.md), [0002 Encoding](spec/decisions/0002-source-encoding-diagnostics.md), [0003 Obligations](spec/decisions/0003-implementation-neutral-obligations.md), [0004 Coordinates](spec/decisions/0004-source-coordinate-conventions.md), [0005 TDD](spec/decisions/0005-development-method-enforcement.md), [0006 Verification gates](spec/decisions/0006-staged-verification-gates.md), [0017 Review triggers](spec/decisions/0017-risk-tiered-design-review-triggers.md), [0039 Pre-M2 closure](spec/decisions/0039-pre-m2-authority-closure.md) |
| Distribution and application strategy | [0007 Artifact/interface/transport](spec/decisions/0007-separate-artifact-interface-transport.md), [0008 Cross-build publication](spec/decisions/0008-cross-build-publication-contract.md), [0009 Agent lifecycle](spec/decisions/0009-lifecycle-wide-agent-plane.md), [0010 Proof applications](spec/decisions/0010-staged-proof-application-portfolio.md), [0019 Early innovation gates](spec/decisions/0019-verified-semantic-transactions-and-early-innovation-gates.md) |
| Source frontend | [0011 Lexer](spec/decisions/0011-unicode-17-lossless-lexer.md), [0012 Syntax trees](spec/decisions/0012-safe-stdlib-full-fidelity-trees.md), [0013 Parser](spec/decisions/0013-deterministic-recursive-descent-parser.md), [0014 Formatter/reparse](spec/decisions/0014-canonical-formatting-and-reuse-aware-reparse.md), [0015 Resolution](spec/decisions/0015-hermetic-module-resolution.md), [0016 Package/module identity](spec/decisions/0016-layered-module-package-frontier.md), [0055 Private struct fields](spec/decisions/0055-private-struct-fields.md), [0056 Refused mistakes and empty variant lists](spec/decisions/0056-refuse-four-silent-mistakes.md), [0058 Counting with `for`](spec/decisions/0058-count-with-for.md) |
| Types and checked computation | [0018 Bidirectional typing](spec/decisions/0018-bounded-bidirectional-type-frontier.md), [0020 Obligations/identity](spec/decisions/0020-layered-obligations-and-dual-semantic-identity.md), [0021 Constants](spec/decisions/0021-finite-target-aware-constant-engine.md), [0022 Patterns](spec/decisions/0022-bounded-typed-pattern-usefulness.md), [0048 Checked counts/fixed-width shifts](spec/decisions/0048-checked-count-fixed-width-shifts.md), [0049 Compact Copy-array repetition](spec/decisions/0049-copy-array-repetition.md), [0050 Generic compilation](spec/decisions/0050-generic-compilation.md), [0051 Explicit numeric conversions](spec/decisions/0051-numeric-conversions.md), [0059 Plain numbers in operators](spec/decisions/0059-plain-numbers-take-the-other-type.md), [0060 Plain numbers in branches and arrays](spec/decisions/0060-plain-numbers-beside-a-value.md), [0061 Copying part of a text](spec/decisions/0061-copy-part-of-a-text.md), [0063 Open parts of a type](spec/decisions/0063-leave-a-part-of-a-type-open.md) |
| Memory and effects | [0023 Memory families](spec/decisions/0023-profile-explicit-memory-architecture.md), [0024 Affine flow](spec/decisions/0024-bounded-root-place-affine-flow.md), [0025 Access](spec/decisions/0025-bounded-second-class-access.md), [0026 Effects/contracts/resources](spec/decisions/0026-bounded-closed-effects-contracts-resources.md), [0057 Giving an `inout` value back](spec/decisions/0057-give-an-inout-value-back.md), [0062 Reading what a box holds](spec/decisions/0062-read-what-a-box-holds.md) |
| Representations and execution | [0027 Semantic graph](spec/decisions/0027-layered-typed-semantic-graph-identities.md), [0028 Reference machine](spec/decisions/0028-executable-semantic-ops-reference-machine.md), [0030 Core SSA](spec/decisions/0030-bounded-block-argument-core-ssa.md), [0031 SSA execution](spec/decisions/0031-explicit-executable-core-ssa.md), [0038 Source elaboration](spec/decisions/0038-dedicated-checked-source-elaboration.md), [0047 Nominal identity/admission—accepted; bounded A1 implementation recorded above](spec/decisions/0047-complete-nominal-identity-and-admission.md) |
| Agent workflows | [0029 Change capsules](spec/decisions/0029-immutable-verified-change-capsules.md), [0032 Diagnostics/repair](spec/decisions/0032-bounded-diagnostic-reports-and-verified-repair-claims.md), [0033 Compiler service](spec/decisions/0033-self-describing-compiler-service.md), [0034 Transactions](spec/decisions/0034-bounded-semantic-transactions.md), [0035 Agent benchmark](spec/decisions/0035-causal-agent-benchmark.md), [0045 Bounded session state](spec/decisions/0045-bounded-service-session-state.md) |
| Assurance | [0036 Independent semantics](spec/decisions/0036-independent-executable-core-semantics.md), [0037 Mechanized bridge](spec/decisions/0037-bounded-mechanized-assurance-bridge.md) |
| Backends and execution profiles | [0040 Portable architecture](spec/decisions/0040-portable-backend-architecture.md), [0041 Component projection](spec/decisions/0041-bounded-typed-component-projection.md), [0042 Restricted host](spec/decisions/0042-capability-sealed-restricted-host.md), [0043 Second-ISA portability](spec/decisions/0043-native-second-isa-portability.md), [0044 Direct LLVM](spec/decisions/0044-reversible-direct-llvm-native-baseline.md), [0052 Build modes and cache correctness](spec/decisions/0052-build-modes-and-cache-correctness.md), [0053 Cranelift dev backend](spec/decisions/0053-cranelift-dev-backend.md), [0054 Shared native lowering](spec/decisions/0054-shared-native-lowering.md) |

## Keeping this current

The [process audit](experiments/process-audit-015.md) distinguishes implemented
checks from review obligations and remaining enforcement gaps. Each behavioral
slice requires the contribution quality checkpoint; the aggregate now runs the
live indexed-write and indexed-read allocation regression gates. This does not qualify every feature's
performance or replace current-slice adversarial tests and full integration.
The [test-oracle audit](experiments/process-017/audit.md) strengthens selected
self-confirming/vacuous tests. Current qualification requires an explicit oracle
review and bound fault-control output through the existing receipt checker; this
enforces evidence presence/freshness, not universal test correctness. Historical
receipts and valid determinism/differential checks remain intact.
The [Rust-suite audit follow-through](experiments/process-017/follow-through.md)
tracks the subsequent payload, rejection, ordering, target-width and service
safety repairs separately from the original scoped audit. See CONTRIBUTING's
test navigation for layer ownership, focused commands and ignored-test meanings.
The [contribution workflow](CONTRIBUTING.md) schedules focused TDD during edits,
coherent batch qualification and final aggregate gates. The current qualification
follow-up in the [A1 prerequisite plan](experiments/process-016/plan.md) separates
reopened evidence work from historical implementation checkpoints. Parallel reviews
have bounded scope and one integration owner; they do not replace external review
or owner decisions.

When a relevant design, implementation status, evidence result, dependency profile
or open question changes:

1. Update its authoritative decision/task/evidence record first. Preserve historical
   experiments and failures; link a successor instead of rewriting the old outcome.
2. Review this handbook's affected summaries, gaps and index against the changed
   records. Do not turn "measured once" into "generally proven."
3. Run `pwsh -NoProfile -File tools/design-check.ps1 -RecordReview` to regenerate
   `PROGRESS.md` and the traceability report, then record the reviewed inputs in
   `design-review.json`. Inspect all three diffs; generated views are not independent trackers.
4. Run `pwsh -NoProfile -File tools/traceability.tests.ps1`,
   `pwsh -NoProfile -File tools/progress.tests.ps1`,
   `pwsh -NoProfile -File tools/design-check.tests.ps1` and the
   [repository gate](scripts/check.ps1). Commit the handbook and review snapshot
   with the relevant change when a commit is authorized.

The [freshness checker](tools/design-check.ps1) binds the handbook, every simple
inline local-file reference, repository Markdown inventory/bytes, the complete
graph decision inventory and all task identities/statuses. Missing files,
escaped/symlink references, omitted decisions, changed evidence bytes and stale
snapshots fail. It never refreshes automatically in the repository gate. Added,
removed and unlinked Markdown and task status changes also trigger review.
The exclusions and batch upkeep checklist are in CONTRIBUTING.

This is deliberately an index, not a second database. The check does **not** prove
that prose accurately interprets evidence, crawl every transitive link, verify
external websites, or replace existing authority/experiment validators. Its strict
link convention excludes external URLs, fragments, images and reference-style links;
follow the linked source dossiers for their external citations. RecordReview is
documentation bookkeeping, not owner approval or independent review.
