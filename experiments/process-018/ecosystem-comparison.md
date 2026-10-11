# Application ecosystem comparisons for ANVL and FORGE

Selected primary-source deep dive, 2026-10-01, under PROCESS-018. This record
extends the [Effect and Convex research](../../research/languages/typescript.md)
with ten systems across eight comparison families. The useful conclusion is to
make operation boundaries, lifetimes, recovery and evidence more explicit through
selectable libraries and tools. It is not to put ten frameworks in the compiler.
The later [hybrid application-testing follow-through](#hybrid-application-testing)
adds TesterArmy e2e as a tooling comparator, outside those eight original families.
The October 2 [agent-engineering review](agent-engineering.md) reuses the durable
and hybrid trials while adding context/memory, spending/privacy and optional
serving comparisons. It is a separate dated follow-through, not a change to the
original ten-system census or evidence status.

**Evidence status:** documentation and design analysis completed for the questions
below; implementation inspection, product execution, fault injection, comparative
benchmarks and user/agent studies **not performed**. These are proposed comparisons,
not new ANVL support. This work is outside the completed September 29 language
campaign and does not change its census, results or current alpha priority.

[Feature support](../../research/language-feature-inventory-2026.md) ·
[Existing batch and delivery routes](../../research/feature-design-evidence-audit-2026.md#executable-trace-routes) ·
[Application sequence](ecosystem-validation-path.md)

## Questions and source limits

For each system, inspect its mechanism and a failure, lifetime, evolution or
cost boundary in official documentation. Separate documented behavior from our
design inference and from an unrun hypothesis. The sources are rolling pages
accessed October 1 unless a version is stated. ZIO pages identify 2.x; Cats Effect
uses its Resource/MonadCancel documentation, not the legacy 2.x IO API found in
search. SpacetimeDB pages identify 2.0.0; Dagger's current pages identify 1.0-beta.
These labels do not pin an executable build. Pin release/commit, SDK, engine,
configuration and target before any experiment.

The scope is composition, durable execution, transactional state, synchronization,
actors, infrastructure models, incremental views and build graphs. It is not a
security audit, exhaustive product review or licensing/dependency selection.
Supplier performance, identical-environment and agent-productivity assertions
remain unverified. Search also surfaced contradictory older Dagger secret-cache
snippets whose versioned pages returned 404; they are not used to establish
current behavior. Exact secret-key behavior remains an execution question.

## Findings and contrary cases

### ZIO and Cats Effect

**Documented:** [ZIO layers](https://zio.dev/reference/contextual/zlayer/) describe
service construction with typed inputs, errors and outputs. Its scoped-construction
counterexample demonstrates that a compiling layer can use a longer-lived scope
than intended. [Typed errors](https://zio.dev/reference/error-management/typed-errors-guarantees/)
exclude neither defects nor interruption. [Finalization](https://zio.dev/reference/interruption/interruption-and-finalizers/)
uses interruption-masked cleanup; observing an interrupted fiber and recovering
an expected error are different operations.

[Cats Effect Resource](https://typelevel.org/cats-effect/docs/std/resource)
composes acquisition/release, closes resources at the end of use, and reacquires
on each separate use. A value can escape its useful lifetime in the documented
example. [MonadCancel](https://typelevel.org/cats-effect/docs/typeclasses/monadcancel)
distinguishes success, error and cancellation. The Typelevel
[domain-error design account](https://typelevel.org/blog/custom-error-types.html)
offers a contrary approach to adding an error parameter to the effect type:
scoped error capabilities with one underlying exception channel. This is not the
same type contract as ZIO or Effect.

**Our inference and disposition:** deepen the existing explicit-parameter versus
generated-wiring versus typed-environment comparison, not a new DI queue. Include
resource ownership and error composition as separate axes. A small explicit API
can win for a small application; layers can win for repeated construction and
substitution. Neither signature cleanliness nor fewer annotations settles safety.
Masked cleanup does not imply bounded termination or survival of process death.
Compare expected-error propagation, cancellation, defects and cleanup failures
before costs. Do not select an ANVL exception channel or cleanup policy here.

### Temporal and Restate

**Documented:** [Temporal workflow definitions](https://docs.temporal.io/workflow-definition)
replay a history of commands; external operations belong in activities. Reordering
commands can break replay, so patching or worker versioning is part of deployment.
[Its idempotency account](https://temporal.io/blog/idempotency-and-durable-execution)
explains why activity retries can duplicate external effects and need a stable
operation identity or another explicit duplicate-handling contract.

[Restate services](https://docs.restate.dev/foundations/services) distinguish
stateless services, per-key single-writer virtual objects and workflows.
[Durable steps](https://docs.restate.dev/develop/ts/durable-steps) record operation
results; nondeterministic work must use the appropriate context boundary, and
failed steps can retry. Its deterministic random helpers are explicitly unsuitable
for cryptographic use. [Versioning](https://docs.restate.dev/services/versioning)
pins invocations to immutable deployments, but old deployments must remain usable
and persistent object state still needs schema compatibility.
[Configuration](https://docs.restate.dev/services/configuration) separates retry,
idempotency, workflow and journal retention. Killing exhausted work does not run
compensation. A deduplication guarantee has a retention boundary.

**Our inference and disposition:** compare both mechanisms with an ordinary
transactional job table/state machine in the existing results-service candidate.
History replay helps long multi-step work; explicit state can be cheaper and easier
to inspect for a few states. Per-key serialization can simplify invariants but
creates a hot-key/queue concern to measure. No journal alone makes an arbitrary
external effect atomic with its acknowledgement. Reusing an invocation ID also
does not authorize a new action after a grant expires. Prefer explicit unknown
outcomes to invented success. Keep logical operation, attempt and code-version
identities distinct; measure retained history and old-version operational costs.

### SpacetimeDB

**Documented:** [Reducers](https://spacetimedb.com/docs/functions/reducers/) run
transactionally without network/filesystem operations. Cross-call global/static
state is not durable or reliably transactional; replay and replacement are named
hazards. [Procedures](https://spacetimedb.com/docs/functions/procedures/) can call
external services and explicitly enter database transactions. Their transaction
closures may execute repeatedly and must not carry mutable observations across
attempts. Rust, C# and C++ procedure support is marked unstable in these docs.

There is an important documentation boundary: the reducer introduction says only
reducers mutate tables, while the procedure page explicitly permits transactional
writes. We use the narrower supported distinction, automatic reducer transactions
versus explicit procedure transactions, not the exclusive wording. Procedures
do not make HTTP plus database changes one atomic operation. Namespace composition
in [submodules](https://spacetimedb.com/docs/submodules/) is currently TypeScript-only;
do not infer identical language support or a security sandbox from namespacing.

**Our inference and disposition:** useful challenger to Convex's managed-operation
model, not a reason to adopt its database or mandate Wasm. Compare ordinary store
handles, checked transaction contexts and hosted reducers at B6/B7/B9. A unified
data/runtime model may remove coordination code; costs include host restrictions,
schema/upgrade coupling and SDK parity. Reuse the existing independent transaction
and authorization histories rather than another schema implementation.

### Zero

**Documented:** [Mutators](https://zero.rocicorp.dev/docs/mutators) apply optimistic
local changes, execute authoritative server transactions and reconcile replicated
results. Client reads inside a mutator see the cached subset, not all server data.
A server acknowledgement can arrive before authoritative rows replicate back.
Rejected mutations revert optimistic effects. The guide recommends an outbox for
reliable notifications instead of treating an asynchronous send as atomic.

[Authentication guidance](https://zero.rocicorp.dev/docs/auth) puts authorization
in server query/mutation code using authenticated context. Refreshing credentials
for one user differs from switching users. Synced data can remain on a device
after logout unless explicitly removed. **Our inference:** revocation can prevent
future authorized access but cannot retract knowledge already copied by a client.

**Disposition:** add explicit local-pending, server-accepted and authoritative-view
states to the future reactive application comparison, not language syntax.
Optimism can improve perceived responsiveness; rejection/rebase work and retained
private data are costs. Compare polling, server-pushed views and client optimism
separately. General offline correctness, arbitrary conflict merging and recovery
after local storage loss are not established by the selected documentation.

### Microsoft Orleans

**Documented:** [Request scheduling](https://learn.microsoft.com/en-us/dotnet/orleans/grains/request-scheduling)
defaults to non-reentrant request execution. Cyclic calls can deadlock; allowing
interleaving improves some progress cases but complicates state invariants across
await points. Single-threaded turns are not atomic whole operations when requests
interleave. [Persistence](https://learn.microsoft.com/en-us/dotnet/orleans/grains/grain-persistence/)
requires explicit writes; an in-memory state update is not automatically durable.
Write failures and stored-state evolution remain application concerns.

**Our inference and disposition:** deepen the existing actors/supervision route
alongside [Erlang](../../research/languages/erlang.md) and
[Elixir](../../research/languages/elixir.md). Stable virtual identity and managed
activation could simplify stateful services, but do not establish exactly-once
messages, cross-actor transactions or self-stabilization. Compare a sequential
owner/mailbox with non-reentrant and selectively interleaved actors. Do not import
an actor runtime into ordinary ANVL programs, or promote service-session recovery
to source concurrency evidence.

### Encore

**Documented:** [The application model](https://encore.dev/docs/understanding-encore)
is derived by static analysis and shared by infrastructure wiring, schemas and
observability. This constrains declarations: literal resource names and module-scope
bindings; arbitrary dynamic infrastructure is outside the model. The
[local/cloud table](https://encore.dev/docs/ts) also exposes differences: local
in-memory pub/sub versus cloud providers, and cron jobs not automatically triggered
locally. A shared model is not proof of identical failure behavior.

[Migration guidance](https://encore.dev/docs/migrate-away) offers self-hosting and
escape hatches. Its claims about tiny framework-specific code share and no added
migration cost are supplier assertions, not measurements reproduced here.

**Our inference and disposition:** FORGE should compare explicit manifests with
source-derived application plans, while preserving native ecosystem commands.
Useful automation explains what it could derive, what is unknown and what needs
operator input. Inferred access requirements are a proposal, never a permission
grant. Static derivation may reduce duplicate configuration but trades away some
dynamic expressiveness and adds analysis/diagnostic cost. Require an export and
ordinary-tool escape test before making integration hard to leave.

### Materialize

**Documented:** [Views](https://materialize.com/docs/fundamentals/concepts/views/)
distinguish recomputation, in-memory indexed results and durably maintained
materialized results. Reconstructing a materialized view's in-memory state requires
memory proportional to its input and output; warm query latency misses this cost.
In-place replacement is marked preview without normal compatibility guarantees.
[Reaction-time guidance](https://materialize.com/docs/fundamentals/concepts/reaction-time/)
separates upstream freshness lag from query latency. Its broad product performance
comparisons are not independent evidence for ANVL workloads.

**Our inference and disposition:** compare recomputation, explicit invalidation
and incremental maintenance for the results view. Include deletes/retractions,
query replacement and cold reconstruction, not only append-only warm reads.
Incremental work may win for frequent reads/small changes and lose for infrequent
queries or expensive retained state. Compiler use needs its own consumer and
evidence: retain [B8's worklist result](tooling-query-review.md) and
[B5's lock baseline](memory-concurrency-review.md); this platform does not overturn
either experiment. No new query engine is selected.

### Dagger

**Documented:** [The execution model](https://docs.dagger.io/getting-started/introduction/)
uses a portable pipeline graph with caching and tracing.
[Checks](https://docs.dagger.io/using/checking/) can share a local/CI entry point,
report multiple failures or cancel remaining checks, and check generated output.
These beta docs' identical-results claim is not our cross-host qualification.
The current [container reference](https://docs.dagger.io/reference/api/container/)
warns that excluding a volatile value from cache identity can reuse incorrect
results if that value changes observable behavior.

**Our inference and disposition:** FORGE should first wrap ordinary build/test
commands with explicit inputs and outcomes, then compare a typed DAG only where
reuse, caching or concurrency earns its cost. Containerization alone does not
make network inputs immutable or establish supply-chain trust. Freeze toolchain,
target, lockfile, declared inputs, output ownership and cache authority. Never
turn a cached benchmark output into a fresh sample; timing trials need actual
identified execution. Separate derived artifacts that can be rebuilt from user
files, credentials and authoritative evidence that must not be overwritten.

## Existing owners and activation points

These eight rows group the ten systems; they are not new tasks or feature IDs.
PROCESS-018 owns this research handoff. Actual implementations need a scoped task
at the existing consumer gate, not a claim that a completed milestone already
delivered the wider capability. The feature audit owns code/test/evidence routes.

| Comparison family | Existing capability and batch owners | Earliest useful consumer and latest safe review |
| --- | --- | --- |
| ZIO and Cats Effect | F12/F18/F20/F23/F24/F30, B4/B5/B6/B7 | Admitted multi-provider or resource-owning library; before public failure/lifetime/wiring API freeze. Source tasks retain B5's gate. |
| Temporal and Restate | F24/F27/F30/F31/F32, B6/B7/B8/B9 | Results-service or FORGE operation requiring crash-resumable work; before durable-job, retention and upgrade promises. |
| SpacetimeDB | F18/F23/F24/F30, P07, B4/B6/B7/B9 | Database/service proof application with admitted host/storage support; before transaction, schema and stateful-component APIs freeze. |
| Zero | F24/F27/F30/F32, P03/P06, B2/B7/B8/B9 | Actual interactive results client; before sync, logout, revocation or offline claims. |
| Orleans | F20/F25/F26/F27/F30, B5/B6/B7/B9 | Stateful concurrent application after source-task/host gates; before scheduling, persistence or distributed-recovery guarantees. |
| Encore | F18/F24/F28/F29/F30/F31/F32/F34, P07, B6/B7/B8/B9 | First cross-language FORGE vertical slice; before stable application-model, deployment or agent-inspection interfaces. |
| Materialize | F30/F32, P03/P06, B2/B8/B9 | Measured expensive repeated result query; before incremental-query contract. Compiler application needs a separate demonstrated need. |
| Dagger | F24/F31/F32/F33/F34, P05/P06, B7/B8/B9/B10 | First cross-language FORGE build/test/measure slice; before cache, artifact identity and recovery guarantees. |

Preserve Decisions [0026](../../spec/decisions/0026-bounded-closed-effects-contracts-resources.md),
[0034](../../spec/decisions/0034-bounded-semantic-transactions.md) and
[0046](../../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md).
No expanded effects, cleanup guarantee for ResourceAbort, persistent compiler
service, scheduler, database, package permission or platform default is approved.
Cross-project writes, deployments, new dependencies and agent trials require
their own scope and authority. The current alpha is not blocked by this research.

## Discriminating experiments not yet executed

Reuse the [Effect composition workload](../../research/languages/typescript.md#discriminating-comparison--not-executed),
[Convex results-service candidate](ecosystem-validation-path.md#convex-informed-results-service-candidate)
and cross-language FORGE slice. Add only the mechanism under test; do not replace
the entire stack and attribute differences to one feature. Unsupported capabilities
stay visible rather than weakening an oracle to let a candidate pass.

| Family | Strong baseline and challenger | Independent fixture and plausible wrong-behavior control | Decision-changing cost evidence |
| --- | --- | --- | --- |
| Composition | Explicit parameters/scopes versus generated wiring and typed environments; explicit result errors versus scoped error capabilities | Hand-written acquisition/use/release traces for partial initialization and failure. Separate use twice must reacquire where contracted; shared use must not. Force duplicate acquisition, leaked override, escaped handle and swallowed cancellation to reach failing assertions. Add blocked cleanup/foreign work to distinguish release intent from bounded completion. | Correct provider swaps and repair effort, type-check time, code size, allocation/retention, startup and cleanup latency. |
| Durable work | Transactional job table/outbox versus history replay and per-key durable objects | A literal job/effect ledger covers crash before commit, after external commit but before reply, replay after version change and duplicate request after retention expires. Use stable operation ID with distinct attempt IDs. Break deduplication or split job/state commit; reject false success and duplicate committed effects under the frozen contract. | Recovery work/time, journal growth, storage/write amplification, retry tail latency, hot-key throughput and retained deployment cost. |
| Transactions | Ordinary store transaction versus checked context/hosted reducer | Transfer 3 from balances (5,0): legal committed result (2,3), or unchanged (5,0) on abort. Force closure re-execution and mutable capture; log forbidden external calls independently. A half-transfer or unauthorized read must fail even if later repair restores totals. | Contention, retries, serialization, boundary costs, schema migration effort and host/SDK support cells. |
| Synchronization | Polling versus server-pushed view versus optimistic local mutation | Start authoritative count 1; local +1 can show pending 2. If server rejects, authoritative state stays 1 and pending state clears. Accepted acknowledgement with delayed replication must not be labeled authoritative observation. Test concurrent edits, cached-subset reads, reconnect and logout/account switch; omit authorization filtering as a fault. | Time to feedback separately from authoritative convergence, bandwidth, replay/rebase work, retained client bytes and reconnect latency. |
| Actors | Explicit sequential owner/mailbox versus non-reentrant and selectively interleaved virtual actors | Two balance decrements across an await must not both spend the same balance. Hand-write allowed histories; exercise cyclic waits, hot-key overload, failed storage writes and reactivation from persisted state. Fault: publish success before required persistence, or interleave without rechecking invariant. | Fairness/progress under declared scheduling assumptions, queue bytes, throughput/tail latency, activation and recovery costs. |
| Application model | Explicit manifests/native commands versus source-derived checked plan | Independent expected resource/access graph, including a dynamic unsupported declaration, stale schema and denied production target. Removing a resource edge or treating inferred access as a grant must fail. Compare local/provider behavior and export to ordinary tools without concealed defaults. | Setup/change/diagnosis work, analysis time, generated size, provider-specific exceptions and measured exit/migration effort. |
| Incremental views | Cold recomputation versus invalidation and incremental maintenance | Hand-computed per-snapshot multiset results through insert, duplicate, delete, join-key change and query replacement. With values [2,2], remove one row: sum must become 2, not 0 or 4. Drop a deletion dependency as a fault. Include slow ingestion, stalled consumer and cold reconstruction. | Freshness lag plus query latency, update amplification, fan-out, retained/input/output memory and cold rebuild cost. |
| Build and evidence graph | Ordinary pinned commands versus cached/parallel typed DAG | Independent known outputs and exit statuses across ANVL and a contrasting ecosystem. Change lockfile, target, generator or an output-affecting variable; stale reuse must fail. Seed synthetic secret/unauthorized-path probes and interrupted partial output. Fault: reuse a cached timing result as a new sample. | Cold/warm build/test time, cache storage, startup, engine overhead, failure diagnosis, genuine sample counts and cross-host supported cells. |

Use CONTRIBUTING's existing pressure-test and TDD workflow, not a new test
framework. Before implementing each activated slice, freeze its exact contract,
candidate versions, workload, independent expected outputs, fault model and
bounded resource budget. Demonstrate that a plausible fault reaches the intended
assertion; do not count setup failure or a generator checking its own output as
correctness. Host models can falsify ideas but cannot qualify ANVL source support
or real crash durability. Retain a real consumer path for every promoted claim.

Compare costs only after equivalent observable semantics pass. Include cold/warm
runs, representative contention/data sizes, repeated samples and uncertainty.
Set workload-relevant materiality before tuning; no universal numeric threshold
or weighted score can compensate for authority or correctness failure. Stop or
defer a candidate if it has no consumer, cannot preserve the contract, or adds
cost without demonstrated value. Keep failed and inconclusive evidence.

## Synthesis and development order

**Our frontier hypothesis:** extend the existing semantic-tooling idea into a
small inspectable operation plan connecting input/version identity, provider
lifetime, authority, replay eligibility and observed completion state. Keep plan,
execution receipt and approval separate. Compare plain explicit functions and
ordinary diagnostics against library/generated plans first; an interpreted plan
or new compiler schema needs a measured reason and owner approval. More metadata
can itself cost memory, compile time, debugging effort and tokens. This is neither
a novelty claim nor an approved unified runtime.

Carry these concrete refinements forward now as research/test requirements:

- Name what an operation's completion means: locally pending, committed,
  acknowledged, observed, canceled or externally ambiguous are not synonyms.
- Treat code/schema evolution and retention as part of recovery, not later
  housekeeping. Recheck live authority before new effects during replay.
- Check composition boundaries: resource scope across retries, actor state across
  awaits, transaction closures across attempts, and authentication across caches.
- Measure total work and freshness, including reconstruction, retries, retained
  history and migration, not only warm steady-state throughput.
- Make derived plans explain unsupported/dynamic inputs and retain native-tool
  escape paths. Convenience must not silently widen authority.

Execution order remains: current developer alpha; a real Lab feedback loop;
the smallest cross-language FORGE slice; then the next distinct application need.
Composition trials activate at their first library consumer. Durable work and
transactions share the results-service experiment when justified; synchronization,
actors and incremental maintenance are added separately only on their triggers.
Do not require all eight trials before delivering a useful application.

For agent benefit, reuse B8's separately authorized frozen/held-out task study
with ordinary-tool/no-extra-context controls, total verified-task time/tokens,
wrong-target and secret-disclosure negatives. No study ran here. Record each
future disposition and residual gaps in the consuming task's existing evidence;
reopen on a real failure, measured cost or impending API commitment. Documentation
checks confirm links and tracking, not these systems' behavior or scientific
adequacy. No compiler rework is justified by this source review alone.

## Hybrid application testing

Added 2026-10-01 from the owner's TesterArmy e2e reference. This is a selected
documentation review and an unrun comparison, not implementation inspection,
security qualification or measured agent benefit. The [upstream repository](https://github.com/tester-army/e2e)
describes an Apache-2.0, pre-1.0 framework with web/mobile engines, replaceable
model/infrastructure choices and deterministic tests that need no model. Do not
turn extensibility into evidence of support for every app or native desktop/CLI.
Pin the actual release, engine and configuration before execution; these rolling
sources describe the reviewed date, not a frozen executable.

### Documented mechanisms and limits

The [agent execution model](https://e2e.tester.army/docs/agent-steps) separates an
executor requesting actions from a runner controlling authorization, secrets,
budgets and evidence. Judging steps omit the acting agent's summaries; a different
judge model is configurable. Exact assertions remain available alongside model
judgments. Steps have bounded execution and distinguish passed, failed and blocked
outcomes. **Our inference:** isolating context can reduce self-confirmation, but
neither another prompt nor another model establishes an independent oracle.

The [replay cache](https://e2e.tester.army/docs/cache) records actions after a later
accepted verification step; verification can itself be agent-based. Actions replay
without model calls, while agent judgments run live. Matching may fall back to an
agent; recorded end-state matching omits changing counts and dates. A strict-cache option
rejects certain stale recordings, but misses and some gaps still run live.
**Our inference:** replay is an execution optimization, not proof of the required
result or a guaranteed model-free run. A fresh exact state check is still needed.

[Debug reports](https://e2e.tester.army/docs/debugging) connect machine-readable
results to engine-specific screenshots, traces and recordings. The
[security policy](https://github.com/tester-army/e2e/blob/main/SECURITY.md) treats
test/configuration code and committed replay entries as trusted executable inputs,
not sandboxed content. It documents no origin allowlist for navigation or secret
fills, default-on telemetry, and unredacted application/service logs. Model-input
protections do not establish OS containment or safe handling of every artifact.
These are reasons to evaluate the trust boundary, not claims of a reproduced exploit.

### ANVL and FORGE disposition

Reuse F32/F34 and B8 for application testing and agent usability, B7/F24 for action
authority, and B9 for versioned replay/artifacts. PROCESS-018 owns this handoff;
the [application path](ecosystem-validation-path.md#hybrid-testing-consumer-gate)
owns activation. Do not add syntax, another feature ID or a mandatory test runner.
The [compiler testing strategy](../../CONTRIBUTING.md#compiler-testing-strategy)
continues to prioritize exact source conformance and independent fault controls.

For any activated hybrid test, freeze the required outcome, required interaction
path and forbidden effects outside the acting agent's control. The agent may
adapt allowed navigation, not edit the oracle, skip a required control or gain
another capability. Use independently specified state/output checks for critical
success; a visual confirmation alone cannot establish committed server state.
Separate optional usability judgments from acceptance. Turn useful discoveries
into reviewed deterministic regressions at the cheapest appropriate layer.

Treat recordings as reviewable execution inputs. Bind relevant test/app/engine,
data and authority identities; check outcomes on every run and authorize each
new effect against current grants. After a partial action with unknown commit
state, inspect authoritative state or use the contract's duplicate protection,
not blind retry. Record replay, hand-off and live execution separately. A changed
path must remain visible even when the final outcome passes. For a fixed-route
regression, an agent workaround is a failure, not successful recovery.

Use isolated synthetic accounts/data, scoped destinations and actions, externally
enforced containment where needed, bounded work and reviewed/redacted artifacts.
Untrusted page content cannot change permissions or success criteria. No production
credentials, arbitrary shell/tool access or untrusted-PR secrets follow from a
test goal. Local execution alone establishes none of these protections.

### Bounded comparison not yet executed

Activate at the first actual supported application interface that needs adaptable
journey tests, before claiming maintenance savings or making agent verdicts a CI
gate. Do not build a UI or custom engine just to run this experiment. Keep the
current alpha's ordinary public-command tests; UI evidence cannot qualify compiler
semantics. Installation, model usage and work in other repositories need a scoped
task and their existing authority gates.

Freeze one useful journey and compare three modes on the same engine and fixtures:
ordinary scripted actions; live agent actions with fixed assertions; and recorded
agent actions with the same assertions. Separate cache creation, warm replay and
hand-off costs. A future results-service fixture could submit a synthetic record
with ID `trial-a` and value 3: exactly one authoritative record with that ID/value
must exist and the displayed result must agree. Prepare expected state and fault
locations independently of the candidate agent; keep hold-out faults unseen.

| Challenge | Independent expectation and fault control |
| --- | --- |
| Harmless interface variation | Change layout or noncontractual labels while preserving the required task and route. Record false alarms and repair effort without weakening accessibility or required-path expectations. |
| Real product regression | Show success while dropping the write, duplicate the record or change its value. The independent state check must reject each fault even if the screen looks correct. Break a required UI control; an alternate API route must not hide that failure. |
| Replay and ambiguous completion | Start a new run from reset state, change account/target/version or expire the grant. Test partial action plus lost reply and a stale recording. Reject wrong-target work, duplicates, stale verdict reuse and unreported workarounds. |
| Adversarial input and execution failure | Use synthetic secret canaries, hostile page instructions and denied destinations. Verify no forbidden effect/disclosure. An unavailable model, exhausted budget or missing fixture must produce an explicit non-pass classification, not fabricated product success. |

Record detected and missed seeded faults, false positives, valid completed tasks,
flaky outcomes, maintenance effort, total verified-task time/tokens/cost, replay
and hand-off counts, artifact size and privacy/containment failures. Freeze version,
task/data identities, repetitions, budgets and decision criteria before running;
reset state between trials and retain individual failures and uncertainty. A
critical missed fault or authority escape blocks promotion under this contract;
fewer model calls cannot compensate. Prefer the scripted baseline unless the
hybrid mode preserves detection and earns its complexity on the real workload.
No such trial ran here, and the original eight ecosystem comparisons remain unrun.
