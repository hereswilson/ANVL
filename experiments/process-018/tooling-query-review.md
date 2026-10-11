# B8 tooling and finite-query review

PROCESS-018, 2026-09-29. **Status: finite B8 review complete; development gates remain.**
The preregistration below preceded implementation; the results and synthesis follow it.
This is research toward F24/F27/F32/F34 and P01/P02/P03/P06/P09, not a production
query-engine replacement or a new authority interface.

## Inspected consumer and source evidence

[Current effect finalization](../../crates/anvl-type/src/effects.rs) builds reverse
call edges, propagates three-bit effects with a bounded worklist, uses an explicit
callee clause instead of guessing from its body, and withholds usable results on
exhaustion. Inference and explanation work are separately bounded. Contract
checking, source call sites and diagnostics have additional obligations that the
experiment below does not replace. The [C1 dossier](declarative-screening.md) and
[B6 handoff](failure-effects-review.md) require executing this comparison before
B8 closure; source concurrency is not a prerequisite.

Primary pages accessed2026-09-29; selected sections, not complete implementation
audits. [Souffle tutorial](https://souffle-lang.github.io/tutorial) distinguishes
finite functor-free rules from arithmetic extensions that can generate endlessly.
Its [provenance documentation](https://souffle-lang.github.io/provenance) describes
minimal-height positive proof trees, lazy expansion and retained annotations;
absence explanations require additional choices and are partial.
[SWI incremental tabling](https://www.swi-prolog.org/pldoc/man?section=tabling-incremental)
invalidates dependent tables and reevaluates on demand; unchanged answers may avoid
further work, but updates are not free or necessarily tuple-granular.
The [rustc incremental guide](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation-in-detail.html)
explains red-green result checking, stable identity, dependency order and persistence
costs. Its pure-query DAG does not itself solve recursive ANVL effect cycles.
These are source facts; our candidate designs and expected gains are hypotheses.
No Souffle/Prolog installation or external-runtime performance comparison is planned.

Historical lineage reuses HC-DECLARATIVE-FIXPOINTS, HC-ASSUMPTION-MAINTENANCE and
RI-HYPERTEXT-PROVENANCE through the existing language records, not new duplicate
features. Logical truth, a useful explanation, complete input and action authority
remain different claims.

## Frozen finite-query contract

Input: a complete immutable snapshot, revision, <=256 indexed functions, <=2048
directed caller-to-callee edges, per-node direct effects (three bits alloc/io/panic)
and optional explicit effect masks. Queries are ordered node IDs, <=256.
Duplicate edges are allowed semantically but count against admission. Unknown
nodes/bits and incomplete snapshots reject.

Exported summary of an explicit node is exactly its declared mask. Exported
summary of a private node is the least union of its direct effects and exported
callee summaries. A declared node stops traversal for this summary query.
This compares exported requirements, not full build acceptance: bodies that exceed
their declared effects still require ANVL's independent declaration checks.
Finite absence is the complement of the three-bit result only after a complete
accepted snapshot and completed evaluation. It is never an authorization grant.

Supported rule program is exactly the fixed finite seed/propagate/closed-absence
fragment. Negative-recursive and value-generating program requests are rejected
as unsupported, not executed or certified by a general stratifier. No unrestricted
rule parser, negation solver, term constructors or public query language is added.

Candidates:
1. Full recomputation using reverse-edge worklist (same mechanism as the production
   baseline, independently implemented for these numeric snapshots).
2. Bottom-up finite relation evaluation: seed exported facts, iterate explicit
   caller/callee/effect joins to fixed point, then answer closed absence.
3. Demand-scoped breadth-first traversal per requested function, followed by a
   separate evidence checker. It stores a rooted reachability tree, exact snapshot
   and rule-version binding, positive witness paths and answer bits. The checker
   validates every parent/edge/leaf, closure over every relevant call and every
   claimed bit/path. A positive witness alone cannot prove absence. Exact snapshot
   content is retained here instead of assuming a collision-free hash.

The demanded candidate deliberately pays for producing/checking evidence; other
candidates must return the same complete ordered answers but need not return
certificates. Report that extra cost; do not present unequal proof obligations as
a fair isolated traversal ranking. All candidates rebuild from each input snapshot;
no optimized persistent incremental-deletion implementation is promised.

## Frozen tests, controls and ANVL bridge

TDD: literal graph answers and error results before candidate implementation.
Empty/disconnected graphs; grounded and ungrounded recursive cycles; mixed direct
bits; explicit empty/overdeclared summaries; diamonds with two equal witnesses;
removing one support versus the last support. Exhaust all512 directed three-node
graphs with all8 panic-seed assignments (4096 cases), comparing against a separate
Boolean Floyd-Warshall reachability oracle that cuts outgoing edges at declared
nodes. Literal tests validate that oracle before candidate comparison.

Evidence negatives: omitted reachable premise, invented edge, false positive,
false absence, invalid leaf, wrong query, changed input with unchanged revision,
stale revision/rules and truncated explanation. Bounded displays must label
truncation; compact masks are not complete proofs. Preserve two equal valid
witnesses without claiming a unique explanation. Budgets return explicit failure,
not partial answers or false absence. Intentionally faulty variants: drop the last
callee in the worklist, and ignore snapshot binding in the evidence checker.
Require classified assertion failures plus unaffected checks, not merely nonzero
tool exit.

Bridge: use existing locked offline anvl-type/anvl-resolve/anvl-syntax library
artifacts discovered from Cargo JSON messages, not guessed stale filenames.
A separate experiment executable generates small ANVL functions from the same
finite fixtures, maps direct seed bits through explicit requirement-only helper
functions, parses/resolves/checks them at W32/W64, and compares named exported
summaries to literal/reference expectations. No production API or source edits.
Include an independently written explicit-clause violation source and require
E5001/build rejection; an exported requirement is not permission to accept a bad
body. The bridge does not qualify full diagnostics/explanation equality or every
finite graph as an executable source program.

## Frozen measurement and stop bounds

Rust1.96.0 x86-64 Windows MSVC, optimized stdlib-only query probe. Reuse the existing
System allocator counter and its17/41/9 self-check. Record compiler/source hashes.
No concurrent timed workloads; bridge compilation is not part of query timing.

Matrix: node counts32/128; chain, seeded ring, and disconnected two-component graph;
query node0 or all nodes; three candidates; one warmup and five measured rounds,
20 complete analyses per cell. Rotate candidate order by round. This is216 rows,
180 measured. Check outputs against the independent oracle outside the timed
region and use a value checksum in every timed cell. Include admission, candidate
setup and demanded proof construction/checking; exclude input/oracle creation and
formatting. Report nanoseconds, instrumented work steps, requested/peak bytes,
retained answer bytes and zero residual after drop. Instrumented steps are not
ANVL budget units, and requested allocation is not RSS.

Separately execute and time20 complete diamond update histories (insert support,
delete alternate, delete last, restore) per candidate/round, one warmup+five rounds:
18 rows,15 measured. All engines recompute each snapshot; this is edit/rebuild cost,
not optimized incremental-update performance. Check every intermediate answer.

Numeric safety: 2,000,000 charged work steps per analysis, <=256 path nodes,
<=3 proofs per query, <=256 queries; <=16MiB requested and <=4MiB peak per
single analysis (measured batch limits scale by20 for requested bytes only).
First measure once; stop on unexpected correctness/resource failure, preserve it,
then preregister any changed limit/profile rather than relaxing results silently.
Supervised deadlines:60s per native probe phase,180s Cargo build/bridge compilation;
postcapture output<=128KiB. These are supervision/accounting limits, not a hard OS
memory sandbox. Capture first build wall time as environment-scoped setup only,
not a comparative compiler benchmark.

## Remaining B8 review beyond this probe

Reconcile this result with existing hole/transaction/recovery/agent-context
evidence, preserving the inconclusive productivity study and historical versions.
Define actual-source, stable-identity, invalidation, explanation/repair and authority
handoffs with owners, prerequisites, approval gates and reopen triggers.
Do not claim B8 complete from a graph benchmark alone. Human/model productivity,
durable live state and multi-document authority need their existing separate gates.

### Post-measurement validation strengthening (before new checks)

Review found that budget0/1 stopped at admission, and the changed-edge certificate
was independently invalid even without snapshot binding. Add budget12 after the
diamond's10-step admission, certificate-check budget20 after its18-step input/
binding accounting, hard node/query/edge/mask admission limits, and a same-revision
extra disconnected node whose queried result stays unchanged. These strengthen
failure oracles without changing candidates, budgets, workload or measurements.
Retain the already captured matrix; compare non-test source text before/after,
rerun green/fault checks, and do not pool another timing run.

## Executed finite-query results — 2026-09-29

[Probe](finite-query.rs), [current compiler bridge](finite-query-anvl.rs),
[commands/output](finite-query-results.txt) and [validation](finite-query-validation.txt).
The initial11-test suite had9 intended stub failures and2 passing oracle/allocator
controls, then11 green checks. The final strengthened suite has12 passing checks.
Dropping the last call edge produces3 intended failures (worklist literal, edit
history and exhaustive graph), with9 passes. Ignoring snapshot binding produces
two separately observed failures (stale revision and changed unrelated input with
unchanged answer), with10 passes. Other candidate checks stay green. No full
mutation-adequacy or general soundness claim follows.

All4096 three-node graph/seed combinations agree for all three engines with the
independent Boolean-closure oracle: 12,288 candidate graph runs, not12,288 unique
programs. The finite domain includes self-edges, cycles and empty supports but only
one effect-bit seed at a time; literal mixed-mask/declared-node fixtures cover the
other selected boundaries. It is not exhaustive over declarations, all3-bit
assignments, 256-node inputs, arbitrary source syntax or resource schedules.

The five snapshot diamond history answers query0 as [0,4,4,0,4]: absent, two
supports, one support, no support, restored support. All strategies recompute each
snapshot. They do not demonstrate incremental deletion maintenance. Explicit
clauses terminate exported-summary traversal; bodies exceeding them still need
declaration diagnostics. Unsupported negative-cycle/growing rule IDs reject;
this closed-program guard is not a general stratification/termination checker.

Certificate checks cover rooted membership, all relevant call premises, actual
seed leaves, positive paths, false positives/absence, query/rule mismatch and
exact snapshot binding. Both equal-length diamond witnesses are accepted.
A shortened display labels truncation; using that prefix as the complete proof
rejects. Compact masks alone provide no proof of absence. Exhaustion at budget12
occurs after10-step admission for this fixture; checker budget20 exhausts after
18-step input/binding accounting. Neither returns a partially accepted answer.
Limits on nodes, queries, edges and effect bits also reject. Those are logical
bounds, not whole-process OOM or crash recovery tests.

The first release build failed before any measurement because its display helper
was test-only but lacked cfg(test). That annotation fixed the setup failure, not
candidate behavior. After measurement, only test assertions were strengthened;
the recorded exact non-test-text hash9fd4837543e15bf359d91314258e148c0ac06df0df4e35f459d17ded0d7a9879
remained identical. The matrix was not rerun to seek better results.

### Current ANVL correspondence

The bridge locates exact compiler artifacts from locked offline Cargo output.
It passes22 source checks: six finite fixtures plus five edit snapshots at both
logical W32/W64. Direct seed bits are translated to calls of explicit
requirement-only helper functions; this tests source call-summary propagation,
not execution of allocation or I/O. The empty query case still parses three
helper declarations. Separate literal declared-body violations reject withE5001
at both widths. The graph query does not approve those bodies.

The comparison uses exported effects, not the production checker's complete
origin/contract/inclusion/diagnostic machinery. The finite worklist is independently
written, not the actual production implementation timed in isolation. Artifacts
use the current debug library profile; bridge timings are not a compiler benchmark.
The already cached library build took168ms in this run, not a cold build result.
No production source/accepted semantic contract changed.

### Costs and contrary result

All216 matrix rows completed (36 warmups,180 measurements),20 analyses each.
Microseconds below are medians of five samples; full raw nanoseconds/work/allocation
values remain in the transcript. One/all mean the same ordered requested summaries
for every candidate; demanded additionally builds/checks certificates.

| Nodes / family / queries | Worklist us | Finite rules us | Demanded + checked evidence us |
| --- | --- | --- | --- |
| 32 / chain / one | 36.0 | 69.2 | 92.7 |
| 32 / chain / all | 36.1 | 68.7 | 2141.7 |
| 32 / ring / one | 37.2 | 71.5 | 92.9 |
| 32 / ring / all | 37.3 | 69.7 | 2715.0 |
| 32 / split / one | 35.6 | 60.2 | 40.5 |
| 32 / split / all | 35.2 | 60.0 | 1929.0 |
| 128 / chain / one | 147.1 | 959.9 | 335.3 |
| 128 / chain / all | 144.2 | 946.9 | 29407.3 |
| 128 / ring / one | 150.9 | 973.2 | 333.1 |
| 128 / ring / all | 145.7 | 950.3 | 37935.0 |
| 128 / split / one | 147.2 | 925.2 | 143.7 |
| 128 / split / all | 145.4 | 921.5 | 28885.9 |

All18 edit rows completed (3 warmups,15 measurements),20 five-snapshot histories
each. Median microseconds per100 snapshots: worklist78.1, rules23.2, demanded147.9.
The small edit case favors the simple rule table despite its worse larger-graph
scan cost: the worklist pays queue/reverse-index allocation. Do not call any one
mechanism universally best.

For the128-node ring/all case, requested bytes per20 analyses were171,520,
10,240 and47,437,440 respectively; peaks8,576/512/13,584. All returned only128
retained answer bytes and dropped to0 residual. The demanded form repeatedly
clones/binds the full snapshot and traverses/verifies overlapping subgraphs; low
peak does not mean low allocation traffic or low work. The largest batch total
corresponds to2,371,872 requested bytes per analysis on average, below the scaled
batch ceiling; this is not a separately observed maximum for every invocation.
Step counts are implementation instrumentation, not mutually interchangeable
production budget units.

The sparse128-node split/one demand median143.7us versus worklist147.2us is close
and timings vary noticeably; no reliable advantage is established. The workload
still admits/binds the whole input, so avoiding irrelevant traversal does not
make input collection/validation free. Dense whole-query demand is much more costly
here. The naive finite rules are a specialized closed-fragment evaluator, not an
optimized semi-naive/indexed Souffle benchmark. System allocation instrumentation,
tiny inputs, one process/machine and no randomized host-noise control limit inference.

**Recommendation:** retain current bounded worklist analysis. Keep finite relations
as a clear specification/library challenger for real query complexity, not a
rewrite mandate. Decline per-query full-snapshot certificates as the default
whole-compiler path. Reuse their explicit binding/completeness lessons; consider a
shared immutable snapshot plus bounded evidence-on-demand only in a preregistered
follow-up with equal answers, charged setup, corruption and deletion controls.
That proposed improvement has not been implemented or measured.

## B8 evidence reconciliation and review disposition

**Finite B8 research/handoff review complete; no productivity or live-runtime
promotion.** The required current-consumer comparison executed. Other B8 questions
have the following evidence-backed baseline/no-reopen dispositions and explicit
consumer gates rather than being silently counted as implemented.

- [The original agent study](../agent-usability-001/results.json) retains239 scored
  cells and one missing infrastructure case. Its primary assignment contrast was
  65/100 versus63/100 secure successes, exact task-block interval0..5 percentage
  points. It did not meet its frozen favorable-interval criterion and retainsC0.
  No C2 participant completed the minimum workflow depth; transaction benefit is
  not attributable. Impact-review tasks had0/20 successes in both primary
  conditions. More context or a proof-shaped output does not resolve that gap.
- [The later bounded pilot](../agent-workflow-closure-001/pilot-results.json) and
  [account](../agent-workflow-closure-001/README.md#fresh-bounded-pilot-completed)
  show both participants produced checked candidates and withheld apply authority.
  C2 used a proposal/validation path; replayed relay prefixes add harness work.
  UTF-8 byte counts are not token totals; provider costs/complete context and
  exact model identity were unavailable. Two participants and correlated reviews
  do not establish population productivity. Preserve the old checker-identity and
  CLI diagnostic follow-up gates before reusing that benchmark, not old scores
  retroactively relabelled as current-tool outcomes.
- [Three current service replays](live-tooling-screening.md#replay-outcome) distinguish
  incomplete analysis, unranked typed-hole ambiguity and deterministic source-bound
  transcripts. [Six authority replays](interactive-screening.md) preserve checked
  candidates, stale/approval boundaries and replay behavior. Their261-path source/
  lock bindings remain unchanged here; reuse them without pretending a new agent
  or UI trial ran. Typechecking a completion is not establishing intended behavior.
- [Recovery acceptance](../recovery-closure-001/acceptance-audit.md) maps Decision0045
  to per-document quarantine/resupply, latched cancellation overflow, used grant IDs
  and new host epochs. The production service has no semantic cache; cache
  corruption is explicitly a before-introduction obligation. Recovery must not
  manufacture authority or replay arbitrary effects. Dated Windows/Ubuntu evidence
  is not an all-schedule or durable exactly-once theorem.
- [Live/incomplete language sources](live-tooling-screening.md) and
  [historical assistance](interactive-screening.md) motivate read-only obligations,
  explicit assumptions, cold replay and state-generation views. They also expose
  retained-closure, ambiguous repair, effectful printing and invalidation problems.
  A current graph certificate is not a runtime-image or machine-code update.
  [B7](host-boundary-review.md) keeps metadata/permission and native lifetime separate.

The scientific improvement is a more falsifiable route, not an adoption claim:
use ordinary compiler/search/rebuild as baseline; propose a bounded typed view;
verify actual intended behavior and stale/authority negatives; then measure total
repair cost. Retain adverse results. Agents may generate alternative facts or
repairs, but independent expected behavior, actual inputs and owner gates decide.

### Dependency-ordered development handoff

| Priority / disposition | Existing owner and prerequisite / latest safe point | Acceptance probe | Approval and reopen trigger |
| --- | --- | --- | --- |
| Now: retain finite worklist and accepted closed effects | B6/B8/F24, current compiler, before analysis-engine replacement | Reuse literals/4096 graphs and22 source checks; preserve declared summaries, contracts/inclusions, per-call effects, budget rejection and actual diagnostic paths | No semantic reopen. Reopen on measured real analysis bottleneck or a contract counterexample, not rule syntax popularity |
| Internal/library challenger: finite rule relations when query complexity warrants | B6/B8/B9, concrete multi-relation compiler query and complete finite domain | Indexed/semi-naive candidate versus current solver with same demanded/full answers, cold setup and edit/deletion costs; reject unsupported fragment and unknown/incomplete inputs | New dependency/public query language needs approval. Reopen when a real query benefits in clarity/maintenance or measured work; present naive scan results are not Souffle performance |
| Decline current full-snapshot-per-query certificate as default; investigate shared checked evidence | B8/P03 with B9, actual source-bound explanation consumer before cache/public format freeze | Shared immutable input plus bounded derivations versus plain worklist; missing premises, unchanged answer with changed input, stale rules, false absence and truncation; charge snapshot capture, retention, validation and deletion | Public snapshot/certificate/cache format requires approval. Reopen only for bounded end-to-end gain or independently detected fault; no persistent cache implemented here |
| Priority tooling gap: impact explanation must improve correct review | B8/P03 with B4/B9, known changed declarations/callers and source mappings; existing0/20 review result | Plant omitted edge and type-preserving behavior changes; compare ordinary search/compiler, full derivation, expandable view and compact projection with hidden impacted/non-impacted answers; score false positives/negatives and verified repair effort | Participant use/public API changes keep gates. Reopen on actual review consumer; graph correctness alone is not improved reviewer accuracy |
| Reuse typed holes and data-only context, preserve ambiguity | B8/P01 with B1/B3/P09, actual editor/agent completion tasks and frozen intent tests | Useful/irrelevant/same-name helpers, incomplete other function, stale context and equally typed wrong answers; realistic lexical/search baseline plus no-extra-context control; count retrieval and all correction rounds | Completion/ranking authority requires approval. Reopen with changed task/model/interface and measurable secure-success gain; no automatic fill or user-intent inference |
| Retain checked transactions and bounded recovery; defer durable/live expansion | B8/P02/P06 with B7/B9, Decision0045 host epoch/grant contract; before any semantic cache or multi-document/durable mutation | Cold resupply versus cached/incremental view under stale/corrupt/missing inputs, disconnect/cancel/duplicate/limit faults; exact no-mutation checks; no retry of external effects without explicit policy | Durable storage, multi-document apply, automatic retry or wider grants need approval. Reopen for named consumer or new fault model; no authority from self-stabilization or receipt identity alone |
| Measure source density as correct-task cost, not characters | B1/B3/B8/P09, equivalent accepted call/order/type contracts and representative tasks | Same semantics and hidden outcomes with ordinary source, structured read-only view and candidate notation; actual tokenizer/model versions, human interpretation and all context/retries; no-agent compiler control | New notation/inference rules require approval. Reopen on demonstrated task cost or expressiveness gap; prospective density gains are not measured here |
| Build/restart and explicit state boundaries before live-runtime machinery | B8/B9/B10/F27/F32, actual debugging/REPL deployment profile before image/JIT/state-migration promise | Retained closure versus cold execution, changed inlined provider, different receiver, reset/migration and effectful display; bound evaluation/printing and retain source mappings | JIT/deoptimization/live patching requires architecture/authority approval. Reopen for a real debugging workload; interactive language precedent alone is insufficient |
| Carry the evaluation method into the next justified user study | B8/F34 and RELEASE-001, corrected/versioned adapters, frozen representative task distribution and consent | Fresh participants, realistic baseline, provider-swap/no-agent controls, total correct-result time/tokens/memory, authority failures and missing cases; preregister stop rules and preserve negative results | Additional participant/model work needs its existing authorization; independent human review remains a release gate. Reopen before any productivity, superiority or adoption claim |

C3 is now7/10 (B2 through B8). B1 accepted-contract reconciliation, B9 package/
identity/migration, B10 backend/assurance and final C5 reconciliation remain.
No unrun human trial, runtime image, incremental cache or public query facility is
marked complete; this closes the finite review with actionable gates.
