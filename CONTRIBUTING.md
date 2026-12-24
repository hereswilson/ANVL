# Contributing

Day-to-day work follows [AGENTS.md](AGENTS.md). The test-quality rules below
("Tests must discriminate correct behavior from plausible wrong behavior")
always apply. The rest of the full process in
[CONTRIBUTING.md](CONTRIBUTING.md) applies in **assure mode**
(`pwsh -NoProfile -File scripts/check.ps1 -Assure`); the default check runs
formatting, Clippy, tests and both basics scoreboards.

For a typical change, read the design handbook, identify the existing task, then
use the relevant checkpoint below. These sections are one workflow at different
levels, not separate approval systems:

- **Plan the work:** Outcome-led planning and efficient execution checkpoints (value, scope and validation cadence).
- **Choose a material design:** Design pressure-test checkpoint (alternatives and evidence).
- **Choose the tests:** Compiler testing strategy (layers, observable contracts and gaps).
- **Qualify a slice:** Feature-quality checkpoint and test-oracle rules.
- **Maintain the record:** Design handbook upkeep and the change requirements below.

## Design handbook upkeep

Use [DESIGN.md](DESIGN.md) as the current reading guide; the specification graph
and its normative assets remain authoritative. The Unified Development Guide and
older experiment notes can contain superseded status statements. Follow accepted
decisions and current closure evidence rather than treating historical prose as
current behavior.

Every relevant change must review the handbook's design, implementation status,
reasoning, evidence limits and next questions. Update the originating decision,
task and evidence first, then the handbook; preserve historical outcomes.
After reviewing, run `pwsh -NoProfile -File tools/design-check.ps1 -RecordReview`.
It regenerates [PROGRESS.md](PROGRESS.md) and the
[trace report](experiments/process-018/traceability.json) from existing owners,
then records the documentation snapshot. Inspect both generated views and `design-review.json`
diffs. Do not refresh merely to
silence a failed check. This records documentation review, not owner approval or
independent technical review. All task inventory/status changes trigger review;
if no prose change is necessary, record that determination in the task evidence.

The dashboard combines all task cards and their recorded quality status, the
feature inventory's coverage rows, the LOG plan's `Current execution` section,
native implementation slices, the guide's proof-program portfolio and the
ANVL/FORGE/Performance Lab path. Edit those owners, not generated progress. Task
additions/status changes and newly created native task cards flow through the
same refresh; missing cards and unfinished/reopened dependencies remain visible.
When current delivery changes, update the generator's selected current plan and
its regression fixture in that same change. Keep dated historical evidence out
of the current-execution section. Features still require reviewed support and
evidence updates; a passing test count cannot automatically mark them complete.

When evidence changes for a [product goal](PROGRESS.md#product-goals), update
the [measure and next comparison](research/feature-comparison-and-prospects-2026.md#product-goals)
in the same register. Keep unmeasured benefits open. For ordinary edits report
the before/after result and remaining limits in the commit. The generated
view needs a reviewed refresh only when its inputs change.

For the [original roadmap](PROGRESS.md#original-roadmap) and
[AI-native delivery](PROGRESS.md#ai-native-delivery), update the affected
[comparison rows](research/feature-comparison-and-prospects-2026.md#original-roadmap)
when a change advances or regresses an outcome. Use one row per guide §65
milestone and §83 workstream, starting with its exact ID. The §66 backlog
matches task IDs separately, including COMP0 in both views. A missing card
leaves the implementation question open. Keep the scope narrow, link
the independent test and state the next unresolved question. A passing
foundation test alone cannot close a broader goal. Preserve existing feature
and task owners. The dispositions here do not change language authority.

When support changes, reconcile the [family row](research/language-feature-inventory-2026.md)
and [individual claims](research/language-matrix/anvl-details.json). Record the
tested boundary, remaining work and sources without changing selection merely
because a prototype ran. The refresh rebuilds the ANVL profile and the list of
selected features still lacking bounded evidence.

1. Run `pwsh -NoProfile -File tools/progress.ps1 -TestOutcomes` to execute
   each Rust integration suite linked in either evidence column once with the CLI
   enabled. Review failures, ignored cases and unsupported targets. Test outcomes
   do not edit the record or establish performance or usability.
2. Preview with `pwsh -NoProfile -File tools/progress.ps1`. If the ANVL claims
   or question catalog changed, even a direct dashboard write will reject
   the old feature profile. Use the single `-RecordReview` command above to
   refresh the matrix and dashboard together, then check the diff.
3. The ordinary local and CI check runs `tools/progress.ps1 -Verify`. It rejects
   drift in the generated view, including changes to the evidence columns'
   test files, the question catalog and the ANVL claims. Implementation edits still need tests
   and judgment about whether a row changed. Assure mode also runs the generator
   tests and checks the full documentation snapshot.

The [traceability check](tools/traceability.ps1) joins existing F/P rows to B
routes, and B routes to a task, authority, implementation witness, test witness
and evidence. Maintain those links in the existing feature/design audit. Research
files must be reachable through the handbook's inline local links. Source files
under crates/tools/scripts/examples/semantics must have a recorded exact change
or declared output/change scope; `allowed_paths` grants no ownership evidence.
Broad historical scopes are explicitly weaker than exact file mentions and never
establish test adequacy. Research-only future features reuse bounded foundations
without being marked implemented; a new actual consumer still needs its task.

`pwsh -NoProfile -File tools/traceability.ps1` reports current gaps read-only;
`-Verify` rejects a stale generated report. `-RequireFresh` additionally fails
when any selected watchpoint has changed/missing inputs or unverified host
artifacts. Ordinary documentation checks allow an accurately reported open gap;
they do not turn it into qualification. Add the actual consumer input inventory
to the audit's watchpoints before reusing a result. Do not copy/re-pin hashes or
reinterpret stale historical evidence as corrupt. Existing experiment validators,
`slice_receipt.py` and `task_closure.py` retain execution/receipt/closure duties;
matching hashes, reachable links and passing bookkeeping are not proof of behavior.
New or removed code/records require reviewing the trace diff, including scope-only
matches. This checker does not inspect every function, JSON string or external URL.

Check coherence as well as freshness: can a reader distinguish accepted design,
implemented scope, dated measurements and current qualification? Reconcile task
and receipt status; label old checklists as historical; resolve conflicting next
steps against the active task. Keep commands, prerequisites and expected outputs
together. A documentation-only pass validates these records without claiming a
new runtime, performance or full-integration result.

The repository gate runs the handbook tests and checks exact local-reference,
decision-inventory, task-status and snapshot freshness. It also binds the inventory
and bytes of repository Markdown, including unlinked notes and hidden guidance.
Added, removed or edited documents require review; build/dependency directories
`.git`, `target`, `vendor`, `__pycache__` and `.lake` are excluded. Ordinary checks
do not update the snapshot. No website fetch, new dependency or specification
regeneration is needed for a navigation-only update.

At each batch checkpoint, and before reporting completion:

1. Update the fact in its existing owning record, then reconcile affected handbook,
   README, task, inventory and plan summaries. For an implementation change, name
   the affected docs or explain in task evidence why no prose change is needed.
2. Date experiment observations and identify their input/revision and limits.
   Preserve frozen proposals/results; add current navigation outside a frozen
   record instead of rewriting its evidence or treating it as current approval.
3. Check local links, command prerequisites and expected outcomes. Describe whether
   a validator checks recorded revisions, current inputs or fresh execution.
4. Record any unresolved contradiction, its owner and the gate it blocks. Language
   rule conflicts need governed clarification; hash refresh is not a resolution.
   For new research, identify its layer, existing F/P/B route, consumer trigger
   and disposition. Check interactions with adjacent ideas and distinguish
   planned comparisons from dated execution; extend an existing comparison
   instead of treating every new source as another subsystem to implement.
5. Review the documentation diff, explicitly record the snapshot, and run the
   existing checks. Checkpoint updates are part of the change, not a later cleanup.

The inventory check detects documentation drift, not missing documentation for an
arbitrary code edit, broken links in every dossier, factual truth or review quality.
Those remain explicit reviewer duties. Do not turn a historical full-reading audit
into a claim that later changed documents have also been read.

The same refresh now also generates the [language matrix](research/language-matrix/MATRIX.md)
and language profiles from source-qualified records plus the existing feature
inventory/audit. It requires Python 3 on PATH; pass `-PythonCommand <path>` to
`tools/design-check.ps1` when using a configured runtime. The ordinary check
rejects stale generated views; `tools/test_language_matrix.py` exercises record,
scope and propagation controls. Neither proves research quality. Update the
owning records, review unknown/partial and core/library/tool distinctions, then
refresh. Use the [matrix research method](research/language-matrix/README.md);
documentary completion and executed/approved/implemented status remain separate.

For individual features, use the [granular inventory](research/language-matrix/SUBFEATURES.md).
Update its question catalogue and source-owned detail records, not generated
pages. Distinguish core syntax, standard/third-party libraries, tooling and an
actually documented user construction. Never promote a child from its parent's
availability or call an unreviewed child absent. ANVL's granular evidence must
name its exact authority/code/test scope, individual intent and remaining work;
reconcile the existing F-family summary when warranted. The same refresh/check
pipeline covers both levels. A strict `--require-classified` run deliberately
fails while comparator questions remain unknown; passing freshness is not
completion of research or qualification of the language.

## Existing change requirements

Language-comparison upkeep: keep selected findings, actual source-review dates,
limits and candidate questions in the [language records](research/languages/README.md).
Reuse F/P IDs and B batches through the comparison register; link existing
preregistrations, results and decisions rather than copying their status. Reconcile
the inventory's source-map summaries when comparator findings/references change;
change ANVL support status only with changed support evidence. Imported notes, source
inspection, executed comparisons and approved/implemented features must remain
distinct. Add or update the language page and index together, check local links
and catalogue coverage, then use the existing handbook freshness workflow above.
This is record upkeep, not a new semantic gate or a claim of automated research review.

For document roles and reading order, use the document map in
[DESIGN.md](DESIGN.md). Keep the current decision/status in its owning record;
other documents link to it and label dated evidence instead of copying a second
current account. Preserve frozen results and stable paths. A newer research note
does not override an accepted rule, and a passing link check does not resolve a
substantive contradiction: record it in the active task and seek clarification.

### Outcome-led planning

Pick the relevant [goal](PROGRESS.md#product-goals) and an example that
could disprove the improvement. Compare the same task before and after.
Report what ran, failed or was skipped and any cost shifted to another goal.
Preserve semantics, independent checks and authority first. Keep the simpler
default when the comparison is inconclusive. Claims of agent benefit need
both tokens per verified change and human review time under
[0052](spec/decisions/0052-build-modes-and-cache-correctness.md).

Use user stories for programmer/operator outcomes, technical tasks for enabling
work, bounded experiments for unresolved choices, and cross-cutting requirements
for safety, security, resources and portability. Do not turn every compiler
component or specification paragraph into a story. The existing task plan owns
the outcome map; task cards own scope/status and existing evidence owns results.
Stories do not override rules, approvals or qualification, and need no new schema.

For each near-term story record, in that plan:

- User, situation, desired outcome and benefit; mark unvalidated demand as a
  product hypothesis rather than claiming a real customer requested it.
- Rules plus concrete success, failure and boundary examples; distinguish open
  questions from decided behavior. Link the accepted contract instead of copying
  new competing requirements. Use examples to derive independently anchored tests.
- Existing task/rule/test links, dependencies, responsible task owner, unknowns
  and applicable routes/resource limits. An enabler names its consumer; a research
  experiment names its question, alternatives, evidence budget and stop condition.
- Completion demonstration and evidence: actual runnable workflow, expected result,
  current input-bound tests/measurements, limitations and remaining gates. For an
  internal prerequisite, say what is unlocked and what the user still cannot do.

Split a large story into bounded observable examples before implementation; do
not create a second status system or equate one passing example with the parent
story being finished. Keep distant ideas coarse until their decision point.
The [CLI-alpha story map](experiments/log-cli-001/plan.md) applies this to the
existing R01-R12 acceptance rows without changing their scope or denominator.

At each batch review ask: **What can a programmer or operator do now that they could not
before?** Link the demonstration, or explicitly report prerequisite/risk-reduction
work with no new user capability. Also record the next critical-path item,
oldest blocker, newly reopened evidence and actual user feedback, if any. Safety
and correctness defects may outrank a feature story; explain the priority change.

Treat real-user validation separately from engineering qualification. Once the
workflow is runnable, prepare representative tasks, observable success criteria,
the help allowed and a bounded observation procedure before recruiting. Record
failures, assistance, completion and comprehension, not only opinions. Owner
coordination is required for external participants; internal agent trials are not
human evidence or proof of demand. Feed findings into the same owning backlog.

This applies [user-story guidance](https://agilealliance.org/glossary/user-stories/)
and [example mapping](https://cucumber.io/docs/bdd/example-mapping/): value, rules,
examples and open questions. No Cucumber dependency, story-point estimation,
mandatory sprint ceremony or measured productivity claim is introduced.

### Efficient execution checkpoints

Use one current completion checklist in the existing task plan, not a new tracking
system. Before a multi-step implementation, map the approved requirements to
dependency-ordered work packages, their consumers, owner, required evidence and
exit condition. Distinguish verified, incomplete, unknown and approval-dependent
items. Link original requirements; a convenient passing subset cannot replace them.

- Keep one primary delivery outcome and name the current batch in its existing
  plan/evidence. Default to one main implementation batch plus at most one bounded,
  independent supporting implementation batch across the team; keep one package
  active per writer. Read-only reviews can run alongside them. An exception needs
  a recorded reason, disjoint ownership and integration order before starting.
  This limits work actively being executed, not every task marked in_progress;
  stopped/blocked work stays visible with a next action and resumption trigger.
- Batch changes around a shared behavior or trust boundary.
  Delegate bounded questions with explicit output and file ownership. Avoid two
  agents editing the same files or running competing performance workloads.
- Keep behavioral TDD local: failing regression, minimal implementation, focused
  passing check. Run affected suites and required platform checks when a coherent
  batch stabilizes. Run unchanged performance gates and the full aggregate at the
  qualification boundary after the last relevant code change, not after every edit.
  This schedules mandatory checks; it does not waive per-slice acceptance evidence.
- Reuse evidence only when its reviewed input/dependency scope is unchanged.
  A changed input invalidates affected results; unrelated edits do not justify
  blindly repeating expensive campaigns. Record rerun reasons. Poll known live
  processes rather than starting replacements when output is delayed.
- Reuse existing research and experiments. New research or alternative trials need
  a specific unresolved question, discriminating test and stopping condition.
  Defer unrelated ideas unless they expose a defect or accepted-contract gap.
- At each checkpoint, reconcile results once in the existing evidence record:
  requirements closed or reopened, remaining critical path, approval blockers,
  elapsed validation time, and unnecessary reruns or coordination costs observed.
  Include the outcome-led batch review above. Report these outcomes, not tool-call
  counts or green tests alone. Do not invent productivity percentages or backfill
  unmeasured time.
- If a turn closes no requirement and produces no decision-changing evidence,
  reassess the critical path before continuing. Repeated discovery or repeated
  unchanged checks are a process problem, not progress.

One integrator reviews parallel findings against the accepted scope, verifies the
combined result, and maintains the checklist. Agent review is useful but is not
independent external review, owner approval or certification. New semantic choices
still require approval; an approval-dependent package need not stop independent
authorized work. Never refresh frozen scorer bindings or historical receipts just
to make a migration pass.

These are workflow requirements reviewed at checkpoints. Existing receipt and
closure tools enforce evidence freshness and completion rules, not scheduling
efficiency; no new automation or measured speedup is claimed here.

Owner-approved delivery priority, 2026-10-04 UTC: use a qualified real program as
the primary completion target. The current target and queue live in the
[LOG delivery plan](experiments/log-cli-001/plan.md#current-execution).
Comprehensive comparator coverage remains a reference backlog, not a prerequisite
for delivering accepted behavior. Before admitting work to the active queue, the
integrator must name the delivery requirement or concrete correctness/security
risk it addresses. New research must additionally name the decision it could
change, reused evidence, credible alternatives, a discriminating observation and
stop/reopen conditions. Missing justification means defer, not start another batch.
Record this compactly in the existing plan or evidence; do not create a parallel
status system. At review, reject a completion claim without the relevant runnable
consumer and interaction, oracle/fault-control and resource evidence required below.
Keep a bounded novel candidate for consequential unresolved designs when justified;
routine reversible fixes do not require a new comparison study. The read-only
progress monitor challenges queue drift and repeated non-progress; it cannot
certify prioritization, research truth or optimality automatically.

### Design pressure-test checkpoint

This is the single working checklist for steelmanning and challenging a material
design under Decisions 0017 and 0019. Store the completed review in the **existing
task plan or experiment dossier**, not another policy document or review database.
Use the [feature/design audit](research/feature-design-evidence-audit-2026.md) to
find its shared batch, research home and decision timing.

1. **Frame the question.** Name the consumer, capability IDs, governing rules,
   supported workload/observable contract and what is still unknown. Separate a
   research gap from missing implementation, measurement, formal assurance or
   human evidence. Record earliest useful review and latest safe decision point.
2. **Steelman each serious option.** Give the strongest case for the simplest
   baseline, established alternatives and, for active high-cost frontiers, a
   first-principles/synthesized candidate. State favorable workloads, assumptions
   and capability costs. An alternative must not lose because it was deliberately
   underimplemented or forced to satisfy a different contract.
3. **Try to defeat every option, including our favorite.** Record the strongest
   objection, primary-source contrary findings, relevant failed/rejected designs
   or real bugs, and hostile boundary/interaction cases. Name the searched scope;
   if contrary evidence is not found, mark it unknown rather than inventing it.
   Distinguish a sourced fact, our inference and a hypothesis awaiting execution.
4. **Say what would change the decision.** Tie each consequential objection to
   the smallest discriminating test, independently derived expected behavior,
   plausible wrong-behavior control and required evidence type. Include types,
   ownership, failure/cancellation, effects, backends and external boundaries as
   applicable. Matching final values alone may miss ordering or authority faults.
5. **Freeze, then evaluate fairly.** Pin sources/toolchains/corpus, equal behavior
   and resource contracts, measurement/search budgets, stop/reject criteria and
   unsupported cells before scoring. TDD applies when behavior is implemented;
   documentation/research uses validation-first, not a manufactured red test.
   Retain failed attempts and contrary results; safety/authority failures cannot
   be averaged away by speed or popularity.
6. **Conclude and track the residual gap.** Record retain/change/library/interop/
   defer/decline, the evidence that distinguishes it, limitations, task owner,
   next action, approval boundary and reopen trigger. A deferral needs a consumer
   or decision-point trigger, not just "later." Stop when the frozen question has
   a defensible disposition; additional research requires a decision-changing
   question. A blocker need not stop independent accepted implementation work.

A compact review entry is enough: **question and contract; strongest case for;
strongest objection; evidence/unknown; decision-changing test; disposition and
next gate**. Reuse existing evidence by link when its inputs and scope still fit.
The [concurrency plan](experiments/memory-model-001/concurrency-comparison-plan.md)
contains a worked planning review; it does not claim the experiments have run.

Apply this proportionately. A reversible implementation fix under accepted rules
usually needs local evidence, not another architecture contest. High-risk memory,
ABI, compiler-correctness, bootstrap or authority claims require the existing
independent/formal gates. A single agent's challenger pass is not independent
review, owner approval or certification. Current automation checks freshness,
coverage and receipts; substantive steelmanning remains an explicit review duty.

### Security composition review

For dependency and boundary changes, use the [security steps for the current
check level](SECURITY.md#security-in-the-existing-checks). In the existing review,
connect each relevant advisory to the invariant, owning code, positive and
negative regression and residual gap. Report missing or stale evidence as
blocked, not as a successful check.

For a changed parser, serialized representation, compiler transformation, host/FFI,
service recovery or build boundary, extend the existing pressure-test/test map
with the [security composition review](experiments/process-018/security-composition.md).
The question is which forbidden behavior an attacker can obtain by composing
inputs or crossing layers, not only whether ordinary final values are correct.

- Name attacker-controlled inputs/state, trusted components and explicit platform
  assumptions. State the safety/authority property and source-to-target observable
  relation; matching outputs, memory safety, a content hash or an effect annotation
  alone does not establish authorization or security under hostile interaction.
- Trace validation and permission to the actual effect boundary. Preserve the
  accepted grammar/version/extension policy across consumers; editor recovery is
  not executable admission. Validate live responses before use/further effects,
  not impossibly before the I/O producing them. Preserve known committed effects;
  rejection cannot promise rollback or exactly-once remote behavior.
- Include hostile sequences and compositions at the affected consumer: partial
  progress, stale state, duplicates, cancellation, re-entry or recovery as relevant.
  Reuse independently expected byte/effect histories and retained fault controls.
  Test denial before effects and the correct failure phase, not any generic error.
- Use bounded state exploration or narrow proofs only for a concrete unresolved
  property. Record model-to-code correspondence, search completeness, assumptions
  and tool trust. Freeze independent statements/oracles before agent generation;
  timeout, approximate search and unsupported cases are not proofs. New proof
  tooling, semantics or authority still require their existing approval gates.

Apply this at the next affected boundary/qualification checkpoint, not as a
retroactive demand to rerun every historical campaign. Keep compiler correctness,
robustness against adversarial components, application policy, physical resource
containment and confidentiality claims distinct. Timing/side channels and hardware
need explicit scope. These are review duties using existing evidence tools, not
automated assurance of secure compilation, a universal numeric gate or an added
CLI prerequisite beyond its already accepted contract.

### Agent tooling review

Apply the [AI-native product contract](experiments/process-018/ai-native-contract.md)
at the existing planning and feature-quality checkpoints, not as a separate
approval system. For a slice affecting human/agent engineering, record in its
existing plan/evidence: intended user and benefit; existing F/P/B route; current
supported scope or prerequisite; simplest credible baseline and independent
acceptance checks; result/unknown, limits and next trigger. Link existing evidence
when applicable. Other slices may record why no direct AI-native benefit is claimed.

Before a benefit or public positioning claim, require the affected real-workflow
comparison: secure verified completion, total review/repair effort and cost,
human comprehension where claimed, and disclosed model/tool/version/workload
limits. Do not substitute tokens saved, generated lines, typechecking or internal
agent agreement for these outcomes. New language/tooling mechanisms must earn
their complexity; optional AI remains separate from core build/check/run semantics.
Material model/prompt/context/tool changes trigger the affected regression and
holdout evaluation before reusing its claim, not a blanket historical rerun.

These are explicit review duties. Existing checks enforce record freshness and
routes, not productivity, adoption or scientific adequacy. Documentation-only
work uses validation-first; this adds no new semantic authority, model trial,
external participant/spending permission or developer-alpha completion gate.

For an affected agent/tooling consumer, apply the
[agent-engineering comparison](experiments/process-018/agent-engineering.md)
through the same pressure-test, security and testing checkpoints. It refines
existing B6-B10 work, not a second approval system or an alpha prerequisite.

- Keep retrieved text, memories and other agents' outputs untrusted. Preserve
  provenance/version and distinguish plans, authenticated grants/approvals and
  observed effects. Lossy summaries, valid schemas and sanitizers cannot grant
  authority; check the actual action boundary independently of the model.
- Bound the whole operation across retries, parallel branches, tool outputs and
  retained state. Metered work accounts for in-flight reservations and unknown
  usage; a spend estimate is not a guaranteed ceiling. Stop without inventing
  success or forgetting possibly committed effects. Set task-specific limits,
  not universal prices or routing/latency percentages.
- Minimize sensitive context and telemetry. Scope any masking/restoration,
  memory retention and cache use to the current identity and purpose. Record
  reported, estimated and unknown usage distinctly; pin/redact trace formats.
- Compare the simplest valid workflow with one change at a time on frozen,
  independently checked tasks and hidden fault controls. Grade required ordering,
  outcomes and forbidden effects, not one exact trajectory unless the contract
  requires it. Model/cache/browser fallback must preserve quality and permission;
  no fallback may hide a broken required test path. Training, external data,
  production canaries and additional spending need their existing authorization.

Reuse supported protocol/provider facilities when suitable. New infrastructure
must earn its complexity on a real consumer; the research record supplies
alternatives, measures and activation gates. Documentation-only changes use
validation-first review, not an invented behavioral TDD cycle.

### Compiler testing strategy

Use an integration-centered testing trophy adapted to a compiler: cheap static
checks, substantial focused unit tests, a strong source-level conformance layer,
and a small set of real application/public-tool journeys. This is a risk-based
allocation of effort, not a quota for test counts or a reason to delete useful
unit tests. TDD is the development workflow at the appropriate layer, not a
competing strategy. Test a contract at the cheapest layer that can expose its
failure, then retain a production-path witness for each claimed usable capability.

| Layer | Purpose and expected evidence |
| --- | --- |
| Static checks | Compile/lint/format and validate authority, schema and evidence consistency; these cannot establish ANVL runtime semantics. |
| Focused unit/regression tests | Pin down algorithms, type rules, transformations and resource accounting, including exact boundaries; avoid assertions tied only to private structure. |
| Source integration/conformance | Start with actual ANVL source and exercise the applicable parse/check/lower/admit/execute path. Assert contract-derived values, diagnostics, committed state and ordered effects as relevant, including interacting features and failure paths. |
| Whole-program/end-to-end | Use the documented public CLI/adapter and supported configuration on required hosts; establish useful applications, normal budgets, errors and build/run workflow. Reuse one representative application across capabilities when it exercises them. |

#### Finding and running tests

Keep tests with their owning compiler layer and name them for the observable
capability or invariant. Prefer extending an existing feature target; use a new
target only for a distinct concern. File size alone is not a reason to split a
suite or introduce a shared testing framework.

| Location / command from repository root | What it establishes |
| --- | --- |
| `crates/<crate>/src` with `cargo test --locked --offline -p <crate> --lib` | Private algorithms and invariants, including payloads intentionally absent from public APIs. |
| `crates/<crate>/tests/<feature>.rs` with `cargo test --locked --offline -p <crate> --test <feature>` | Public crate contracts or source-integration behavior. Append a test name and `-- --exact` for one regression. |
| `cargo test --locked --offline --workspace --all-targets` | Rust workspace checks; ignored tests are excluded. This is not the full repository gate. |
| `conformance/cases/index.json` and the corresponding `tools/*-conformance.ps1` | Registered public-adapter/corpus contracts; inspect that harness's prerequisites and scope. |
| `semantics/independent` and experiment-specific harnesses | Independent observations, fault controls and bounded campaigns with their own inputs and budgets. |
| `pwsh -NoProfile -File scripts/check.ps1 -Level Milestone` | Fail-fast aggregate, including schemas, evidence and live resource checks. Some historical stages explicitly use recorded evidence. |

The commands require the pinned toolchain and cached dependencies for `--offline`;
external engines/campaigns need their documented prerequisites. Locate exceptions
with `rg -n '#\[ignore' crates`: annotations distinguish measurements, external
harnesses, known execution gaps and historical characterizations. Do not describe
running every ignored test as one meaningful qualification suite. Use the named
test's own command and report skipped or unsupported cases separately.

The aggregate can stop before reaching the workspace tests. Report the
separate Rust-suite result, first aggregate failure and unreached stages; never
turn a fail-fast partial run into a full green claim. Keep support modules under
`tests/common/` or `tests/support/` so Cargo does not discover empty test targets.
The existing `anvl-ssa/tests/m1f_adapter.rs` is a historical exception: its path and
line accounting are bound by evidence, so relocation requires successor evidence,
not cosmetic rewriting of frozen records. Apply the same reference review before
renaming existing tests or moving fixtures.

Before implementing a behavioral slice, add a compact test map to its **existing
plan/evidence**, linked from the completion checklist: **capability/rule; observable
contract and independent expected answer; test path/command and layer;
positive/rejection/boundary/interaction cases; supported routes/hosts and budgets;
current evidence or gap; owner/next checkpoint**. Link existing tests instead of
copying them. Internal-only changes may explain why a source/application witness
is inapplicable. Otherwise an unimplemented consumer remains explicitly pending;
an isolated IR test, host model or generous diagnostic budget cannot close it.

Apply compiler-specific techniques according to the changed risk:

- Compare reference and alternative execution paths only on their defined shared
  semantics. Keep literal or independently derived anchors: shared parsing,
  lowering or models can make all paths agree on the same wrong answer.
- Use generated valid programs for semantic/differential checks and malformed
  inputs for rejection, crash, hang and resource-boundary checks. Include feature
  combinations; constrain transformations to genuinely valid metamorphic
  properties. Freeze generator/version, seeds, limits and stopping conditions for
  bounded campaigns. Minimize failures and retain reproducible regression cases.
- Reuse the fault-control and independent-oracle rules below. AI-generated tests
  and expected answers require the same review; generating both is not evidence
  of independence. A surviving deliberate fault requires investigation, not an
  automatically weakened assertion or refreshed golden result.
- Keep runtime, memory/allocation, compiler cost and artifact measurements tied
  to representative supported workloads. Diagnostic-only successes remain useful
  lower-level evidence, never default-budget or whole-application qualification.
  Existing formal, security, supply-chain and external-review gates remain intact.

Use the efficient execution checkpoints above: focused TDD during edits, affected
layer/platform suites at coherent batches, and required full correctness/resource
gates at qualification. Expensive fuzz/measurement campaigns need a risk and a
bounded budget, not a mandatory rerun on every edit. At checkpoints record newly
covered contracts/interactions, escaped defects and their missing layer, fault
control outcomes, actual validation time and flaky/unreliable checks when observed.
Do not substitute test count, line coverage, agreement or green metadata for this
evidence. New/current slices use this map; historical evidence is preserved and
gaps are addressed at the next affected feature/consumer checkpoint, not by a
blanket rewrite. No new framework, dependency or automatic adequacy checker is
introduced: receipt tools validate integrity/freshness; reviewers judge coverage.

Basis reviewed 2026-09-25: the [strategy comparison](https://web.dev/articles/ta-strategies)
motivates context-sensitive layering; [LLVM's testing guide](https://llvm.org/docs/TestingGuide.html)
describes unit, regression and whole-program tests; the [Csmith study](https://users.cs.utah.edu/~regehr/papers/pldi11-preprint.pdf)
supports randomized differential testing with well-defined inputs and explicit
limitations. This compiler-adapted recommendation is our inference, not a study
proving one universal test distribution or ANVL's correctness.

#### Agent-assisted application testing

The [hybrid-testing review and pending comparison](experiments/process-018/ecosystem-comparison.md#hybrid-application-testing)
refine whole-application testing, not compiler conformance or core semantics.
Keep required outcomes, interaction paths and forbidden effects outside the
acting agent's control. Adaptive navigation may not rewrite expected results,
bypass a broken required control or expand authority. Critical acceptance needs
independently specified exact output/state checks; a model judging its own work
or another model agreeing is not an independent oracle.

Replay actions, never old passing verdicts: recheck outcomes and current authority
on every run. Preserve replay/live/hand-off distinctions and review path changes;
unknown committed effects require inspection or explicit duplicate protection,
not blind retry. Keep product failures, infrastructure blocks and inconclusive
judgments visible as non-passes. Bound execution and use isolated synthetic data,
scoped actions/destinations and reviewed artifacts; local execution is no sandbox.

Compare scripted, live-hybrid and replayed-hybrid modes against the same frozen
contracts and unseen fault controls before adoption. Measure missed faults and
false alarms alongside maintenance time and total execution/model cost. Convert
useful discoveries into reviewed focused regressions. This policy adds no
framework dependency, agent trial or new alpha prerequisite.

#### Proof quality and implementation correspondence

For mechanized assurance, review the theorem's actual statement, reachable-state
premises and implementation mapping, not its name or proof count. Definitional
proofs can be useful but do not establish behavior of a separate runtime. Keep
model theorems, bounded cross-checks, compiler transformations and executable
guarantees distinct. The [Bend 2 / Lean review](experiments/process-018/bend-lean.md)
records the current gap and a pending implementation-linked comparison.

Freeze intended statements and referenced definitions before proof generation;
review changes through the existing authority process. Challenge weak/vacuous
specifications with independent examples and deliberate faults. Retain exact
input/target/toolchain identities, theorem dependencies and translator/checker
trust assumptions. No `sorry`, unapproved axiom or hidden native/solver oracle
may satisfy the existing zero-axiom experiment. Unsupported cases, incomplete
search and timeouts remain unverified, not successful proofs.

Unreviewed agent-generated Lean can execute build-time code: isolate it, pin
imports/tools, and compare its theorem against the trusted statement outside the
candidate's control. Evaluate independent replay where the threat model warrants
it; installing a checker or expanding Decision 0037 needs the existing approval
gate. Preserve independent tests, resource qualification and release review.
These are review rules, not a claim of newly automated proof validation.

#### Quality metrics: evidence before thresholds

Use metrics to locate risk, not to certify correctness or replace the test map,
independent oracles, security review and resource gates. The owner-requested
[research and calibration pilot](experiments/process-018/quality-metrics.md)
records supporting/contrary evidence and pending work under PROCESS-018. The
handling rules below apply now; the proposed numeric limits are **not enforced**,
and no repository measurement or ANVL quality-tool implementation is claimed.

| Proposed measure | Current handling |
| --- | --- |
| Cyclomatic complexity < 22 | Advisory per-function review signal; pin the analyzer/counting rules and calibrate on representative code before enforcing a limit. A flat dispatcher and nested policy logic need contextual review. |
| Cognitive complexity < 22 | Advisory understandability proxy, not a human/agent comprehension score. Similarly named analyzers need not implement the same measure. |
| Halstead Difficulty < 80 | Pilot candidate: test whether operator/operand information adds actionable findings beyond control-flow metrics. No validated ANVL cutoff is claimed. |
| Test coverage 100% | Define line/branch/condition or MC/DC criterion, denominator, configurations and justified exclusions first. Consider full coverage for designated critical logic; retain semantic assertions and fault controls. No universal percentage gate is introduced. |
| CRAP < 25 | Optional prioritization of complex, under-tested functions. Record its coverage definition; at full coverage CRAP equals cyclomatic complexity, so this proposed limit adds no constraint to < 22. |
| Surviving mutants 0 | Investigate every survivor in a declared campaign. Designated critical campaigns target zero unresolved non-equivalent, behavior-changing survivors; general campaigns retain triage and explicitly unqualified gaps. |
| Dead code 0 | Remove confirmed unnecessary production code; distinguish unsupported/unexecuted configurations and externally consumed APIs from dead code. Do not delete defensive checks to improve coverage. |
| Redundant code 0 | Remove unjustified duplication after reviewing ownership and maintenance needs. Preserve independent oracles and intentional alternative implementations; fewer repeated lines alone is not a win. |
| `any` / `unknown` 0 | Review unchecked type escapes, not names. Checked opaque/dynamic inputs and safe narrowing differ from disabling checking. This introduces no ANVL type, syntax ban or change to accepted hole/admission rules. |

For each measurement retain revision/input scope, tool/version, language, unit of
aggregation, supported routes/configurations, exclusions and raw counts. Do not
compare scores across incompatible analyzers or hide a risky function in a project
average. A changed denominator or tool version needs explicit reconciliation.

Mutation reports separate killed, survived, uncovered, equivalent, invalid/setup
failure, timeout, ignored and unrun cases. Explain equivalence; an agent's assertion
alone is not proof. An infrastructure error or unrelated rejection is not an
intended-fault kill. For bounded execution, a timeout may be relevant detection
only with a stable baseline and evidence of the intended budget violation; keep it
separate from assertion kills. Freeze operators, targets, seeds where applicable,
limits and stop conditions; prioritize changed/high-risk code. No full-repository
mutation run is required for every edit. Reuse historical regressions and existing
fault controls before adding a new mutation engine.

Proposed simplifications must preserve observable behavior, error/effect order,
type/authority boundaries and applicable resource budgets. Do not weaken tests,
refresh expected answers, add unchecked casts, remove validation or merely spread
complexity across helpers to pass a metric. Any future mandatory threshold needs
pilot evidence and explicit owner approval; exceptions need rationale, scope,
owner and a review trigger in the existing task evidence.

For future ANVL programs, evaluate configurable lint/CI quality profiles under
F24/F32/F34 and B8/P02, separate from language validity. Agent-assisted findings,
refactorings and domain-directed mutants remain proposals requiring independent
contract-derived checks, bounded execution and unchanged authority. This policy
does not approve automatic repairs, new dependencies, public schemas or semantic
changes. Keep implementation and productivity claims pending until measured.

### Migration-specific review

For an implementation-language port, backend replacement or dependency swap,
extend the existing task plan/test map; do not create a second approval workflow.
The [migration case comparison](experiments/process-018/migration-lessons.md)
records the source basis, contrary cases and future experiment triggers.

- State the bottleneck and compare improving the incumbent with replacing it.
  Separate behavior-preserving work from intentional redesign; keep the latter
  behind its required authority decision. Pilot a representative bounded slice.
  Decision 0046 still requires incremental bootstrap replacement and recovery.
- Inventory observable behavior and consumers before translating: outputs,
  diagnostics, effects/failure order, defaults, lifetime/cleanup and required
  configurations. Record old/new mapping, explicit unsupported cases, temporary
  bridge ownership/removal trigger and rollback in the existing plan. Do not
  expose implementation-specific internals as an accidental stable public API.
- Retain independent oracles and confirm required tests actually execute. Passing
  compilation does not permit stubs, reduced capacities, skipped assertions or
  weakened expectations. Review intentional behavior corrections separately.
  Cover semantic mismatches such as eager/lazy evaluation, numeric conversion,
  allocation/cleanup and debug/release behavior at the affected trust boundary.
- For lifecycle/foreign work, exercise failed acquisition, callback reentrancy,
  cancellation, shutdown and late use under a declared ownership contract. Static
  safety checks, sanitizers and protocol assertions provide different evidence;
  none alone establishes complete behavior or containment.
- Validate the actual supported SDK/linker/libc/target and consumer path. Keep
  compiler/editor speed separate from generated-program speed. Attribute costs
  to changed algorithms, layouts, copying, dependencies, parallelism and build
  options where possible; otherwise report a combined-system comparison. Include
  resource and supply-chain impact, not just throughput or dependency counts.
- When parallel agents are authorized, assign bounded file ownership and a single
  integration/build coordinator; bound CPU, memory, disk and process usage before
  stress work. Separate-context review is an additional challenger, not independent
  certification. Repeated failure classes should produce regression/fault controls
  or an existing gate improvement, not merely another instruction to be careful.

At the feature-quality checkpoint, reconcile the behavior/consumer inventory,
required unchanged tests, current inputs, resource evidence and residual gaps.
These are review obligations; existing metadata tools do not automatically prove
migration completeness. No blanket rewrite, fixed agent count or new framework is
required. Hypothesis-driven redesign remains available through the existing
pressure-test process; faithful-port constraints do not prohibit innovation.

### Feature-quality checkpoint

Before closing each behavioral slice (including another slice within an existing
task), append a dated checkpoint to that task's evidence or linked experiment
report. One old task-level red/green cycle does not qualify later behavior.
Record:

- Scope and changed inputs; current slice's failing test, intended failure and
  passing rerun, plus adversarial/boundary and cross-path comparison results.
- Test-map reconciliation: source/application witnesses on claimed routes and
  supported budgets, interaction coverage, and explicit gaps or inapplicability.
- Test-oracle review: where expected answers come from, which plausible defect
  each new/changed behavioral assertion detects, and a retained fault-control run
  showing the actual assertion rejects a deliberate wrong answer or missing work.
  One representative control per changed behavior/trust boundary is sufficient;
  reuse existing negative controls when they exercise that boundary. A whole-repo
  mutation campaign is not required for every edit.
- Representative performance: frozen workload, baseline, build/toolchain/platform,
  measured allocation/memory and runtime results, accepted budgets, and limitations.
  State a reason when a dimension is not applicable; do not invent a benchmark.
- Relevant research/reuse decision, security and supply-chain impact, unresolved
  authority questions, and explicit unsupported behavior.
- Full `scripts/check.ps1 -Level Milestone` outcome after the last code change, required outputs
  and dependency readiness, documentation review, and remaining external gates.
  A scoped suite is not full integration; failed or unavailable checks stay open.

Use change-level focused tests, feature-level adversarial/performance qualification,
and milestone-level aggregate/cross-platform qualification. Retain failures and
baseline provenance. A failed budget triggers investigation and a documented
tradeoff decision, not an automatic baseline refresh or weakened correctness test.
Timing on shared CI is observational; deterministic allocation traffic is gated.

For layer-by-layer performance work, first name the delivery workload, cost model
and decision the measurement could change. Separate source bytes, records, object
fields/key lengths, nesting, group count and fixed backing capacity. Record both
growth (worst-case, expected or amortized, as applicable) and constant costs:
allocation/copy traffic, peak live/native memory, startup and end-to-end time.
Geometric input-size ratios are evidence for a growth model, not proof of Big-O;
stopped executions cannot be compared as completed-work costs. See the
[Princeton analysis method](https://algs4.cs.princeton.edu/14analysis/) and
[Rust collection cost distinctions](https://doc.rust-lang.org/std/collections/index.html).
Cache locality and allocation overhead matter alongside operation counts, as
illustrated by [Rust's B-tree tradeoff](https://doc.rust-lang.org/std/collections/btree_map/struct.BTreeMap.html).

Admit one bounded experiment at a time: reuse existing evidence/probes, state
the expected useful gain and strongest simple alternative, and specify when to
stop or reopen. Prioritize time/memory that materially affects the complete
workload; report small-input losses, break-even points and maintenance/security
costs. Keep changes only when measured gains justify those tradeoffs. Preserve
validation, logical accounting and error ordering unless separately approved.
Investigate stale fixtures or exhausted budgets before measuring a replacement;
do not automatically refresh baselines or raise limits. Repeat timing only when
needed to distinguish candidates, with [benchmark variance](https://google.github.io/benchmark/reducing_variance.html)
explicitly considered. A recorded result is not protection until its worthwhile
regression check is wired into an appropriate automated gate.

Each repository-gate invocation runs the live indexed-write and indexed-read
allocation workloads against the recorded baseline for its host. Windows and
Linux qualification require separate runs; one invocation does not exercise both.
No cell may grow by more than 10%. Large repeated SSA writes must remain within
twice the reference
traffic; the large repeated reference-read case must stay below 150 MB requested.
This is Rust requested heap traffic, not RSS, all-language performance or a speed
guarantee. New feature workloads require their own justified measurements.
The same gate explicitly selects the two reference-inout allocation regressions
in release mode with one test thread. Their global allocation counters are why
they remain ignored by the ordinary parallel/debug test run. Gate-wiring controls
check invocation and failure propagation; those doubles are not runtime evidence.

The gate checks task outputs/dependencies and quality receipts under
`evidence/quality/TASK-ID.json`. Active tasks need either an explicit pending
reason or a qualified current slice; pending qualification never permits task
completion. A qualified receipt binds declared input patterns and their exact file
inventory, command output files/hashes, the governing red/green command (or an
honest validation-first cycle), and review notes. It must cover executable files
listed in the task's change evidence. Include data/specification inputs and
transitive dependencies in the reviewed patterns; the tool cannot infer them all.
Retain portable, non-sensitive command output artifacts with the receipt, not
only disposable scratch logs that will be absent from a clean checkout.

New/current qualified receipts must also include `test_oracle` with nonempty
`basis` and `failure_mode` explanations and a `control` command record
(`argv`, `exit_code: 0`, `path`, `sha256`). The control harness must succeed only
when it detects the intended fault, not merely when an arbitrary subprocess fails.
For non-behavioral slices, use an appropriate existing validation negative control;
do not manufacture a behavioral red cycle. The existing receipt checker enforces
presence and output integrity. It cannot prove the explanation is true or that a
test is independent; the reviewer must inspect the test and retained output.
Historical receipts remain untouched. Pending checkpoints remain pending; they
need this review when requalified, not a retroactive rewrite of past evidence.

### Tests must discriminate correct behavior from plausible wrong behavior

- Do not compute the expected answer by calling the function under test again,
  reading back a value just assigned by the test, or copying its implementation.
  Use a hand-calculated contract example, independently derived model, or an
  explicitly limited property instead. Avoid an extra model when a literal suffices.
- Table-driven integration checks are useful, but a table cannot independently
  verify itself. Pair them with contract-derived examples. Differential engines
  sharing a frontend do not establish frontend correctness by agreement alone.
- Keep determinism, round-trip and metamorphic tests, label the property, and
  anchor meaningful success where required: two empty/error results can agree.
  Assert the expected nonempty case inventory before loops or `all(...)` checks.
- Check the intended rejection reason at trust boundaries; an unrelated parse,
  setup, import or type error is not proof that the desired negative case worked.
- Diagnostic printing, fixture hashes and metadata consistency are not behavioral
  correctness tests. Keep useful measurements separately labelled; remove unused
  diagnostic work from correctness tests. Never claim test count alone as coverage.
- A fault control must reach the actual assertion/checker with the oracle unchanged.
  Disabling the assertion or changing both sides is not a meaningful kill. Retain
  the positive control and investigate surviving faults; do not weaken expectations.

See [the test-oracle audit](experiments/process-017/audit.md) for concrete findings
and bounded evidence. These rules reduce recurrence; they do not promise that
static analysis or review can prove all future tests non-tautological.

`tools/quality-cutover.json` preserves unchanged historical completed-task metadata;
it is not fresh validation of historical code. Do not refresh it to exempt new
completions. Reopened or changed historical tasks require current checkpoints.
Old slices and failures remain historical; new behavioral slices need their own
test-first record and reviewed input scope. Hashes and review text are not proof
of execution, chronology, scientific correctness or independent approval.
See `experiments/process-audit-015.md` and the PROCESS-016 results for remaining gaps.

Before starting feature work, consult the [feature inventory](research/language-feature-inventory-2026.md)
and [comparison/prospective register](research/feature-comparison-and-prospects-2026.md).
Record the relevant capability IDs, existing task/implementation/research home,
missing behavior and reuse decision in the task's evidence or plan. Search prior
experiments before creating another one; reopening requires a stated new constraint
or evidence trigger. Similar names are not proof of equivalent semantics. New
feature proposals remain subject to the existing approval and TDD requirements.

Follow the design pressure-test checkpoint above before a hard-to-reverse choice
is frozen. A nearby research link or model result is not evidence that the actual
capability comparison ran. When support changes, update the affected inventory/
comparison rows as well as the task/evidence and handbook.

Changes are scoped by the accepted records under `tasks/`. Do not infer
language behavior from the guide or implementation.

Every change must:

1. name its task and affected rule IDs when rules exist;
2. make the smallest independently checkable change;
3. pass `./scripts/check.ps1 -Level Milestone` at the qualification checkpoint after the last code
   change; use focused TDD checks during intermediate edits as described above;
4. avoid network access, new dependencies, and generated files unless the task
   explicitly authorizes them; and
5. record unresolved specification questions instead of choosing silently.

A `planned` task must declare its development method and completion dependencies,
but may omit execution evidence: planning is not a claim that tests have run.
Any supplied evidence still receives the full checks. `in_progress`, `blocked`
and `complete` tasks retain the evidence requirement. Behavioral work uses TDD;
non-behavioral work uses validation-first evidence. Moving a task out of planning
does not waive its owner approvals, required outputs or completion criteria.

Generated assets required by the specification graph are committed. Their
generator and regenerated output must change together and pass byte-for-byte
verification; hand-edited generated output is not accepted.

Semantic changes require an independent reviewer or frozen deterministic
evaluator; the implementer cannot be the sole approver.

The repository owner is currently the sole maintainer and has final authority
over non-semantic infrastructure. Semantic changes retain their task-specific
owner gates and AGENT-005's independent-review-or-frozen-evaluator requirement;
this document does not authorize self-approval. Separately,
[Decision 0036 Amendment 2](spec/decisions/0036-independent-executable-core-semantics.md)
places genuine independent-person review at [RELEASE-001](tasks/RELEASE-001.json)
before public release or an independent-review claim, not before every internal
engineering slice. Neither owner approval nor an agent review satisfies that
external gate.
