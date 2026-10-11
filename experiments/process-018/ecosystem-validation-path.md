# ANVL FORGE and Performance Lab validation path

Recorded 2026-09-29 from the owner's requested direction. This is a development
and validation map under PROCESS-018, not a new language specification, completed
integration, or permission to execute work in another repository. Existing task
cards, accepted decisions, tests and evidence remain the sources of status.

## Direction and responsibilities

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
[migration review](../../CONTRIBUTING.md) and
[incremental bootstrap decision](../../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md),
not an immediate full rewrite. FORGE is a working name, not a branding clearance.

## Staged path and evidence

1. **Finish the existing developer alpha.** Follow the
   [application plan](../log-cli-001/plan.md): qualify prerequisites and the complete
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
   [application portfolio](../../spec/decisions/0010-staged-proof-application-portfolio.md):
   services, database, integrated toolchain, web platform, kernel/embedded,
   distributed, numerical and other workloads after their prerequisites. Select
   the next useful vertical slice for the new capability or interaction it tests;
   do not start all applications together. Reuse the same measurement and evidence
   workflow without making that workflow the sole judge of correctness.
5. **Validate use and maintainability.** Preserve the alpha plan's real-user
   checkpoints and the existing [release review](../../tasks/RELEASE-001.json).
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

Added 2026-10-05: [Sun's application-feedback example](../../research/languages/sun.md)
reinforces the existing cycle above. In each application's existing results or
upgrade record, retain the exact compiler/library/target, minimal reproduction,
workaround and measured cost, responsible language/library/tool/host layer, and
resolution or reopen trigger. Link the owning issue/experiment rather than create
a parallel tracker. At a relevant packaging upgrade include native linker/ABI
versions; at a tutorial change prefer tested source examples over drifting copies.
These are review duties for actual friction, not a new mandatory trial, another
LOG-005 gate, or permission for a Lab/FORGE rewrite.

### Convex-informed results-service candidate

Added 2026-10-01: the [Convex ecosystem research and unrun comparisons](../../research/languages/typescript.md#convex-ecosystem-follow-through--2026-10-01)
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

The October 1 [application ecosystem deep dive](ecosystem-comparison.md) adds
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

The October 1 [TesterArmy e2e comparison](ecosystem-comparison.md#hybrid-application-testing)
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

The October 2 [agent-engineering review](agent-engineering.md) assigns all eighteen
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

## Self stabilization and bounded recovery

The owner's [reference article](https://en.wikipedia.org/wiki/Self-stabilization)
leads to [Dijkstra's original paper](https://www.cs.utexas.edu/~EWD/transcriptions/EWD04xx/EWD426.html),
reviewed 2026-09-29. Its central distinction is convergence into legitimate
states and closure under subsequent permitted transitions. Those properties
depend on the state and execution model; they do not mean arbitrary software can
repair itself. The applications below are our engineering interpretation, not
guarantees established by that paper.

This is already a design requirement in ANVL: STAB-001 through STAB-004 in the
[guide](../../anvl_unified_development_guide_v0_4.md), the
[compiler-service recovery contract](../protocol-service-001/stabilization-addendum.json),
and [HC-SELF-STABILIZATION](../../research/historical-concepts-2026.json).
The [DELIVERY-004 checkpoint](../recovery-closure-001/README.md) records bounded
service recovery and rejection tests, not arbitrary-state autonomous recovery.
Semantic cache healing was explicitly unimplemented at that checkpoint. Reuse
unchanged evidence only within its input scope; new state or fault models require
new qualification.

| Application | Candidate recovery behavior | Required evidence before claiming it works |
| --- | --- | --- |
| ANVL compiler and services | Discard invalid derived state and reconstruct from trusted exact inputs, or require explicit resynchronization. | Match a clean recomputation; reject stale identities; preserve source, grants and other documents; distinguish safe quarantine from resumed service. |
| FORGE | Reconcile derived build/environment state after an interrupted operation, using validated project and dependency inputs. | Inject interruption/corruption at declared boundaries; compare with a clean setup; preserve lockfiles and user files; never silently change versions, permissions or rerun unknown effects. |
| Performance Lab | Stop failed collectors and preserve partial or invalid runs without publishing false success. | Inject collector loss, truncation, cancellation and stale artifacts; verify run identity, owned-process cleanup and explicit validity; a retry is a separate identified attempt, never fabricated samples. |
| ANVL applications | Offer suitable recovery mechanisms through libraries/runtime profiles where their contracts support them. | Domain-specific crash histories and invariants; account for committed external effects. Restarting a service alone proves neither durable recovery nor exactly-once effects. |

Before each recovery trial, declare trusted versus reconstructible state, included
faults, excluded faults, legitimate operational and safe-stop states, and the
required fault-free interval, scheduler and resource assumptions. Test recovery
work/memory bounds, closure, duplicate handling, unaffected-state isolation and
composed recovery cascades. Compare with an explicit cold restart/rebuild baseline.
Finite fault tests support only their declared coverage, not a general proof.

Stopping safely is valuable but does not demonstrate restoration of useful service.
Keep time or operations to containment separate from recovery and steady-state
overhead. Persistent faults, unavailable trusted inputs, compromised code/keys and
resource starvation cannot be hidden behind a recovery claim. Never infer source,
permission, approval or external-effect success; uncertain external effects need
their own replay/deduplication/compensation contract. AI suggestions do not change
those boundaries or make a program self-stabilizing by default.

## Other principles and independent validation

Self-stabilization is one dimension, not the whole strategy. Carry the existing
[historical concepts](../../research/historical-concepts-2026.json),
[recovered ideas](../../research/recovered-ideas-portfolio-2026.json) and
[completed research handoff](../../research/feature-comparison-and-prospects-2026.md)
forward through their existing owners. The following is a reading map of selected
ideas, not another feature inventory or a decision to implement them all. Catalogue
labels such as embodied, adopt, experiment, defer or decline describe dispositions;
use the current handoff and linked execution evidence for actual implementation.

| Area | Existing ideas to carry forward | Existing route and discriminating evidence |
| --- | --- | --- |
| Language and API contracts | Abstract data types, linear resources, typestate, session types, refinements and polymorphic effects. | B4/B5/B6: compare legal and illegal operation sequences, escape/cleanup behavior, diagnostics and API/compile costs against simpler explicit-state alternatives. |
| Compiler analysis and incremental work | Abstract interpretation, attribute grammars, assumption maintenance and declarative fixpoints. | B6/B8: check soundness and stale-fact rejection against independent examples and cold recomputation. Retain the current worklist result; a new query engine needs a measured consumer. |
| Compilation and optimization | Proof-carrying code, typed assembly, translation validation, staged specialization, partial evaluation and dataflow IRs. | B10 and M3/M4/M5: check actual output behavior and transformation faults; compare compile time, code growth, runtime and debugging. Broader certificates and specialization remain gated. |
| Concurrency and distributed control | Actors, CSP, synchronous dataflow, supervision/microreboots, distributed snapshots, leases and self-stabilization. | B5/M6/M7 and proof applications: compare histories under backpressure, cancellation, restart, expired rights and message faults with explicit scheduling assumptions. These mechanisms offer different guarantees. |
| Data and durable recovery | Persistent structures, MVCC, incremental views, temporal data, ARIES-style recovery and sagas. | B9/M7 and database/service applications: compare consistency histories, retention and write amplification; inject crashes and compensation failures. In-memory compiler recovery does not establish durable recovery. |
| System boundaries and architecture | Information hiding, capability security, per-process namespaces, small trusted kernels, microkernel/exokernel ideas and safe extensions. | B7/M7: test confinement, revocation, independent checking, failure isolation and boundary costs. These are design inputs, not a mandate to build an operating system or use one extension model everywhere. |
| Human and AI tooling | Augmentation systems, structural editing, programming by demonstration, explicit ambiguity, explanation-based guidance and layered control. | B8: compare completed correct tasks, help needed, comprehension and total tokens/time against ordinary tools; retain no-agent/no-extra-context controls and inconclusive findings. |
| Evolution and runtime variation | Program families, profile-based implementation policy and software renewal. | M6/M7/ADOPT0: require real variants, shared conformance, migration/rollback evidence and measured maintenance costs before adding variation points. |

Across these areas, retain end-to-end checks and small trusted acceptance paths,
explicit capabilities and resource bounds, reproducible inputs and dependency-aware
invalidation. Use independent literal/model answers, external measurement controls
and held-out workloads: shared frontend assumptions and cooperating tools can fail
together. Do not turn a historically important idea into a default without its
consumer-specific comparison and approval.

Before expanding a claim, reconcile correctness, security/supply chain, recovery,
runtime/memory/compile costs, portability and usability in the existing test map.
Freeze applicable metrics and decision criteria before tuning; retain unsupported
cells and uncertainty. Fresh reviews must distinguish proposed, implemented,
measured and qualified support. This document establishes direction and a path;
it reports no new implementation, experiment, integration or performance result.
