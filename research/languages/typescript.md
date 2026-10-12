# TypeScript

C1 selected-mechanism screening: 2026-09-29. Fresh selected official documentation
and design-rationale review; no TypeScript compiler execution or version claim.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources, strengths and contrary boundaries

- [Design goals](https://github.com/microsoft/TypeScript/wiki/TypeScript-Design-Goals):
  erased structural types and compatibility with JavaScript are deliberate
  constraints; complete soundness is explicitly not the aim. This explains a
  design priority, not why ANVL should inherit every compromise.
- [Type compatibility](https://www.typescriptlang.org/docs/handbook/type-compatibility.html):
  structural compatibility suits anonymous JavaScript objects; admitted
  unsoundness and parameter variance need explicit interpretation.
- [strictFunctionTypes](https://www.typescriptlang.org/tsconfig/strictFunctionTypes.html):
  function syntax gets stricter parameter checks, while method syntax retains an
  exception motivated by existing unsafe hierarchies, including DOM types.
- [Narrowing](https://www.typescriptlang.org/docs/handbook/2/narrowing.html):
  flow-sensitive checks improve ordinary code, but truthiness can discard a
  valid empty string. Absence checks and general false-like checks are different.
- [noUncheckedIndexedAccess](https://www.typescriptlang.org/tsconfig/noUncheckedIndexedAccess.html):
  the option adds possible undefined to undeclared index-signature reads.
  Record the configuration, not just a language label.

Strength: useful type/flow assistance over an existing ecosystem with little
runtime intrusion. Cost: a declaration is not a runtime decoder, and checker
configuration/syntax can change admitted programs. Greater soundness can reject
legacy clients and increase boundary annotations; usability cannot be judged
solely by how many programs a checker accepts.

## ANVL hypothesis and overlap

F12/F15/F16/F28/F32/F33; B2/B4/B7/B8. Reuse
[component research](../../experiments/component-contract-001/research.json),
Gleam's decoder question, and C#/Kotlin's optional-boundary question through the
[shared API comparison](../../experiments/process-018/dynamic-api-screening.md).

**Hypothesis:** generated checked adapters plus explicit variants/flow facts can
improve repair cost while preserving a stronger foreign-input boundary. Compare
handwritten decoding, declarations alone as a deliberately insufficient control,
and generated validation on identical missing/null/empty/zero/false/wrong-kind/
oversize fixtures. Also compare function/method variance and indexed access under
pinned options. An accepted forbidden input or rejected valid false-like value
falsifies equivalence; only then compare diagnostics, tokens and checker cost.

**Disposition/owner:** retain runtime validation, compare narrowing/adapter
ergonomics in B2/B4/B7/B8 before public binding and flow-analysis contracts freeze.
Prerequisites: exact compiler/configuration, independent input oracle and versioned
schema. New structural/subtyping or coercion policy needs approval. Reopen for a
real boundary bug, maintenance burden or incompatible schema evolution.

## Limits and next evidence

Rolling docs and the project wiki are not a pinned compiler qualification. No
tsc run; Node's ability to execute stripped syntax is not type-checking evidence.
The stated legacy-compatibility rationale is source-backed; wider adoption causes
are not established. B4/B8 must select meaningful strictness/repair comparisons,
not label the entire language sound/unsound as a substitute for a contract.

## Effect ecosystem follow-through — 2026-10-01

The shared [application ecosystem comparison](../../experiments/process-018/ecosystem-comparison.md)
deepens ZIO/Cats Effect, durable-work, data/sync and tooling challengers to these
Effect/Convex hypotheses. It owns the cross-platform source findings, contrary
cases and unrun experiment refinements; this dossier retains the original
Effect/Convex mechanisms and boundaries. Neither record selects a framework.

**Status:** source-backed candidate research and an **unrun comparison plan**,
not an adopted ANVL feature, a runtime selection or a productivity result.
Effect is a TypeScript library/runtime ecosystem, not a TypeScript language
feature. This follow-through is outside the completed September 29 finite
language campaign. PROCESS-018 owns the research handoff; existing feature IDs,
batch gates and support labels remain authoritative.

### Primary evidence and contrary cases

- [Effect 4 release](https://effect.website/blog/releases/effect/40), September 30:
  a consolidated ecosystem, lockstep surrounding packages, a dependency-free
  core and a support policy. Its performance figures are author-reported,
  not reproduced here; some modules remain unstable. Fewer package dependencies
  do not mean no trusted implementation, platform dependencies or security risk.
- [Effect type](https://effect.website/docs/v4/getting-started/the-effect-type),
  [expected errors](https://effect.website/docs/v4/error-management/expected-errors)
  and [services](https://effect.website/docs/v4/requirements-management/services):
  success, expected failure and service requirements have separate type slots;
  services can be supplied or substituted through context. This motivates a
  checkable composition contract, not a claim that every failure is recoverable.
- [Layers](https://effect.website/docs/v4/requirements-management/layers)
  separate constructing services from using them. Construction dependencies
  need not leak into every operation signature. [Memoization](https://effect.website/docs/v4/requirements-management/layer-memoization)
  depends on layer reference identity: repeated factory calls can defeat sharing.
  [Scopes](https://effect.website/docs/v4/resource-management/scope) specify
  reverse-order finalization. Type-correct wiring alone does not settle resource
  identity, acquisition count or cleanup policy.
- [Default services](https://effect.website/docs/v4/requirements-management/default-services)
  include live clock/console implementations; an Effect can use them while its
  Requirements slot is `never`. **Our inference:** that slot is not a complete
  effects or security-authority manifest. ANVL must not import ambient grants
  through convenient defaults.
- [ZIO ZLayer](https://zio.dev/reference/contextual/zlayer/) supplies a Scala
  comparison for typed construction and scoped resources. Its documented
  `fromZIO`/`scoped` distinction shows that a compiling layer can retain a resource
  longer than intended. Compare with the existing [Scala record](scala.md), not
  as independent evidence that typed environments solve all lifetimes.
- [.NET DI guidance](https://learn.microsoft.com/en-us/dotnet/core/extensions/dependency-injection/guidelines)
  documents captive dependencies and scope validation. Lifetime checks and
  disposal ownership belong in the comparison; DI need not mean a global
  service locator or a runtime container. See the [C# record](csharp.md).
- [Go Wire's design](https://go.dev/blog/wire) provides a historical alternative:
  generated ordinary initialization with explicit parameters and early missing
  dependency errors. [Wire is no longer maintained](https://github.com/google/wire);
  it is an architectural precedent, not a proposed ANVL dependency.

These are selected primary-source readings accessed October 1, not pinned
compiler/runtime qualifications or an exhaustive review. The supplied
[Pocock post](https://x.com/mattpocockuk/status/2105547727275003919) is motivation
and a user-supplied testimonial; its page was unavailable to this review. It does
not establish comparative agent productivity. No Effect/ZIO/.NET/Wire code was
installed or run for this addition.

### ANVL recommendation and boundaries

Investigate **coherent application composition**: typed expected errors,
checkable service requirements, replaceable providers and consistent library
conventions. Start with explicit parameters/library composition; require measured
benefit before selecting a more complex mechanism. A service requirement is not
a package dependency, a permission grant or a runtime input validator. Likewise,
Effect's library programming model is not automatically language-level algebraic
effect handlers. Preserve [Decision 0026](../../spec/decisions/0026-bounded-closed-effects-contracts-resources.md),
the [B6 failure review](../../experiments/process-018/failure-effects-review.md)
and [Decision 0046](../../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md).
Expected errors, panic/defect, cancellation and `ResourceAbort` must stay
distinct; no new cleanup guarantee for `ResourceAbort` follows from this study.

The library candidate is shared conventions across config, logging/tracing,
clocks, codecs/validation, I/O, retry policy and resource management; add
concurrency only at its admitted gate. Prefer independently selectable modules,
consistent documentation/test providers and explicit target/capability profiles.
“Built-ins for everything” is not a requirement to put everything in the compiler
or impose one runtime on every program. Shared conventions may reduce agent
guesswork, but API surface, learning cost, coupling, migration, generated code,
type-check time and runtime overhead are counter-costs to measure.

### Discriminating comparison — not executed

Use one bounded record-processing application with storage, logging, clock and
configuration providers; memory-backed live/test substitutes first, without new
network or filesystem authority. Compare the same semantics and fixtures:

| Candidate | Potential benefit | Cost or falsifier to investigate |
| --- | --- | --- |
| Explicit constructors/parameters | Visible wiring, small mechanism, easy baseline | Repeated plumbing, difficult changes across many call sites |
| Statically checked/generated wiring | Early graph errors, ordinary inspectable initialization | Generator/build cost, diagnostic indirection, code growth |
| Typed environment/layers | Composable requirements and provider replacement | Type/annotation burden, runtime cost, identity/scope surprises |

A frontier hypothesis within the static candidate is a deterministic,
compiler-visible service plan exposing provider identity, provenance, lifetime
edges and authority requirements through existing semantic tooling. Test whether
that helps humans/agents repair wiring without ambient lookup. It is not a new
approved graph schema, a proven innovation or a selected implementation.

Before execution, freeze the consumer, candidate versions/options and common
contract: nominal provider identity, ambiguity/cycle policy, shared versus
transient construction, lifetimes, acquisition/release order, expected-error
propagation, primary/secondary failures and idempotent retry boundaries.
Record unsupported cases rather than silently weakening the contract.

1. Write independent returned-value and event-trace fixtures before candidates.
   Include missing/wrong/ambiguous providers, cycles, duplicate acquisition,
   short-lived state captured by a long-lived service, partial initialization,
   cleanup failure, leaking test overrides, invalid external payloads and denied
   capabilities. A type-check-only success is insufficient. Add cancellation
   cases only when the relevant source/runtime contract is admitted.
2. Demonstrate negative controls reaching the intended assertions: suppress a
   missing-provider check and force duplicate construction. Fail on forbidden
   acceptance, incorrect output/trace or authority amplification. Document
   compile-time versus runtime enforcement rather than treating them as equal.
3. Only semantically equivalent candidates enter cost comparisons. Measure
   compile latency, artifact size, startup, throughput, allocations, peak memory
   and acquisition/release counts. Record cold/warm setup, repeated samples,
   uncertainty and unsupported target cells; preregister materiality from a real
   workload/baseline, not arbitrary thresholds or a composite winner score.
4. A separately authorized agent study uses pinned models/tools/docs, frozen
   tasks and held-out provider swaps, dependency additions and failure repairs.
   Bound total usage; compare ordinary tooling/no-extra-context and human/no-agent
   controls where feasible. Score correct outcomes, diagnostic usefulness and
   total verified-task tokens/retries/latency, not source brevity or test count.
5. Retain evidence and a reuse/library/generate/extend/defer disposition. Stop
   early on semantic or security mismatch. New public type, effect, cleanup or
   authority semantics require an owner-approved proposal before implementation.

### Existing owners and activation gates

F12/F18 with B4 own service identity, requirements and wiring before public API
freeze; F23/F24 with B6 own failure/effect composition; F20 with B5 owns resource
lifetimes (F25 only at the source concurrency gate). F30 with B2/B7 owns cohesive
libraries and checked host boundaries. F32/F34 with B8 owns diagnostics and the
agent hypothesis; B10 supplies target/cost checks for any selected implementation.
Use the [batch audit](../feature-design-evidence-audit-2026.md#effect-ecosystem-follow-through)
for delivery/authority/code/test/evidence routes. These are future consumers,
not a claim that historical milestone tasks implement DI.

Activate a bounded comparison task when an admitted application needs multiple
providers, repeated wiring or a stable library API; freeze its scope and resource
budget then. Current developer-alpha closure stays first. No compiler rework,
new feature ID, dependency, parallel tracker or prerequisite to alpha is added
by this research handoff. Reopen on a real composition bug, measured repair cost,
resource duplication or an impending public service API commitment.

### Reliability and testability follow-through

Owner-requested extension, 2026-10-01. The seven lessons below are incorporated
as **design requirements to investigate and unrun comparisons**, not adopted
APIs, completed experiments or additions to the language core. Sources are the
selected Effect 4 documentation reviewed October 1. Existing library, schema,
concurrency and tooling owners absorb them; no second feature queue is created.

The unifying hypothesis comes from [Effect's programming model](https://effect.website/docs/v4/onboarding):
describing operations as values enables reusable retry, timeout and tracing
operators. For ANVL, compare ordinary functions/explicit policy parameters with
library combinators and, only if justified, generated or interpreted plans.
Composable behavior does not require selecting Effect's runtime or new syntax.
Source callables/async remain subject to their own admission gates; host models
are exploratory evidence, not ANVL source support.

| Lesson / primary evidence | Existing owner and activation gate | Unrun comparison and independent discriminator |
| --- | --- | --- |
| Virtual-time testing: [TestClock](https://effect.website/docs/v4/testing/testclock) advances scheduled time under test control. | F30/F32, B2/B8; first timer, retry or expiry consumer, before its timing contract freezes. Add scheduler correspondence through B5 when source tasks exist. | Real-clock integration control versus injected virtual clock. Freeze monotonic versus wall time and equal-deadline ordering; assert literal before/at/after-deadline traces, cancellation and no repeated firing. A deliberate deadline off-by-one must fail. Measure test time/flakiness; virtual time alone does not explore thread schedules or prove race freedom. |
| One schema, multiple tools: [Schema](https://effect.website/docs/v4/schema/introduction) can drive codecs, formatting and generated data; transformations need not preserve an exact round-trip. | P07 with F16/F28/F29/F30/F32, B2/B6/B7/B8; next versioned data boundary before serializer/derivation API freeze. Reuse the existing malformed-input corpus. | Handwritten checked adapters versus shared-schema generation/interpretation. Freeze wire representation, normalization, unknown fields and versions. Use independently written bytes/values and malformed cases; a faulty encoder/decoder pair that agrees with itself must still fail. Derived generators supplement, never define, the entire oracle. Measure drift/repair effort, build size and allocation cost. |
| Composable reliability policies: [Schedules](https://effect.website/docs/v4/scheduling/choosing-and-combining-schedules) combine backoff, jitter and bounded recurrence. | F23/F24/F30, B6/B7; first retriable host operation before retry/timeout API freeze; F25/B5 for source cancellation. | Explicit retry loop versus library policy composition. Freeze attempt counting, total deadline, eligible failures, jitter range and retryable/idempotent operations. Test cancel-during-backoff and commit-then-lost-ack with an independent write ledger. No retry of a denied capability or automatic reclassification of ResourceAbort; timeout is not rollback or proof that remote work stopped. |
| Structured concurrency: [Fibers](https://effect.website/docs/v4/concurrency/fibers) offers supervised children tied to parent lifetime. | Existing F20/F25, B5/B6 and the [concurrency plan](../../experiments/memory-model-001/concurrency-comparison-plan.md), before source task/runtime admission. | Reuse explicit task ownership versus structured scopes. Check parent exit, child failure, sibling policy, cancellation during acquisition and non-cooperative foreign work with independent task/resource counts. Specify waiting/detachment and primary/cleanup failure rules; do not assume interruption rolls back effects or guarantees prompt termination. Existing service cancellation is not source-task evidence. |
| Consistent streaming/backpressure: [streams](https://effect.website/docs/v4/stream/introduction) retain typed values/errors/requirements; the [overview](https://effect.website/docs/v4/onboarding) describes backpressured processing. | Existing F08/F20/F25/F26/F30, B2/B5/B7; first general stream/queue consumer before buffer, cancellation or stream API freeze. Keep the bounded LOG stream's current contract separate. | Pull iteration versus bounded queue versus stream combinators on identical chunked input. Hand-check output/order and instrument maximum live bytes, including producer, queue, decoder, prefetch and retained output. Test slow consumer, oversized item, early stop, full/closed queue and release. An item-count limit alone does not establish a byte bound. |
| Integrated observability: [Tracing](https://effect.website/docs/v4/observability/tracing) relates operations through spans, timing and context. | F30/F32/F34, B7/B8; first application instrumentation API, before telemetry/default-export or agent-diagnosis claims. | Explicit trace plumbing versus shared context/library instrumentation. Assert parentage and failure attribution through provider swaps, retries and later async boundaries; include missing-context and duplicate-span faults. Compare instrumentation off/on cost and bounded buffer/cardinality behavior. Export requires authority; failures, sampling and backpressure must not fabricate successful work or leak secrets. |
| Typed configuration and secret-safe defaults: [Configuration](https://effect.website/docs/v4/configuration) supports validated settings and explicitly revealed redacted values. | F16/F24/F30/F32, B2/B7/B8; first supported config/logging consumer before provider precedence, diagnostics or secret API freeze. | Handwritten validation/redaction versus schema-backed configuration and a redacted wrapper. Freeze precedence and missing/empty/invalid distinctions; reject malformed settings before external writes. Synthetic secret sentinels must not appear in captured formatting, errors, nested values, traces or generated diagnostic context unless explicitly revealed in the authorized test. Test override isolation; redaction is not encryption, zeroization or a memory-isolation guarantee. |

#### Composition checks and execution order

These are refinements of planned capabilities, not seven prerequisites for alpha.
Keep current developer-alpha closure first. Activate only the rows needed by the
next admitted consumer; config/schema/test-provider work need not wait for the
multi-provider DI comparison. Source tasks and general concurrent streams still
wait for B5 and their governing decisions. Runtime/network/secret access is not
authorized by this documentation update.

For each activated slice, follow the existing [pressure-test and testing policy](../../CONTRIBUTING.md):
freeze semantics, versions, target/profile and resource budget; write independent
fixtures and demonstrate an intended failing control before implementation;
then record exact inputs, outputs, failures, measurements and residual limits in
the consuming task's evidence. Keep real-runtime/host checks alongside fake
clocks/providers; no new testing framework is selected here.

Test the interactions, not only isolated helpers. For example, a retried write
that committed before losing its acknowledgement must preserve the approved
duplicate-write policy, stable operation identity, distinct attempt identities,
scoped cleanup and secret redaction. Compare per-attempt timeout with total-operation deadline,
and resource scope inside versus outside retry; these are different contracts,
not interchangeable optimization choices. Freeze the intended trace first.

After equivalence, measure startup/steady runtime, allocations/peak memory,
artifact/checker cost, test repeatability and change/diagnosis effort. Treat
agent benefit as the separately authorized B8 study above, not an inferred win
from consistent APIs. A targeted frontier hypothesis is machine-readable policy
and causal context that improves diagnosis without exposing secrets or granting
authority; compare with ordinary diagnostics before adding a new semantic API.

Prefer library-first, selectable facilities with explicit target/capability
profiles. Avoid mandatory scheduler, telemetry or schema-runtime overhead for
programs that do not use them. Any new public semantics still needs owner review;
retain/defer/decline remains valid when cost exceeds demonstrated benefit. Reopen
on a real timing, boundary, retry, lifecycle, tracing or disclosure failure, or
before the named consumer API freezes. No Effect performance claim is imported.

## Convex ecosystem follow-through — 2026-10-01

**Status:** owner-requested integration of selected primary-source research and
**unrun comparisons**. Convex is a backend/database platform using TypeScript,
not a TypeScript language feature. Sources below were reviewed October 1; no
Convex deployment, package, plugin, benchmark or agent evaluation was run.
This addition is outside the completed September 29 finite language campaign.
PROCESS-018 owns the research handoff; existing feature/batch owners own future
delivery, with unchanged support labels and semantic approval requirements.

### Mechanisms, comparisons and existing owners

| Lesson / primary evidence | ANVL placement and activation gate | Unrun comparison and discriminating evidence |
| --- | --- | --- |
| Separate database reads, transactional writes and external actions. [Queries](https://docs.convex.dev/functions/query-functions) are deterministic against their managed inputs/context; [mutations](https://docs.convex.dev/functions/mutation-functions) cannot call third-party APIs. | F23/F24/F30, B6/B7: effect/capability-informed library or backend profile, before a retriable transaction API. This does not add effect kinds to Decision 0026. | Explicit operation/context APIs versus checked operation classes. Reject writes from read-only operations and external calls from replayable transactions, including through helpers/foreign adapters. Freeze snapshot, clock/random, authority and failure inputs; check returned values and observable writes independently. Determinism alone does not make an already committed operation safe to repeat. |
| Reactive queries and caching: [Realtime](https://docs.convex.dev/realtime) tracks data dependencies and updates subscriptions; reads have a consistent snapshot model. | F30/F32/F34, B2/B8/B9; before a database subscription or compiler incremental-query contract. Reuse P03 impact/invalidation and P06 derived-state controls, without treating compiler evidence as database qualification. | Cold recomputation/polling versus explicit invalidation versus dependency tracking. Compare literal results and snapshot identities after insert, update, deletion, empty-range changes, schema/code changes and permission revocation. Test reconnect, slow consumers and cross-tenant cache separation. A deliberately omitted dependency must fail; measure fan-out, retained state and wasted recomputation. Realtime does not imply offline/local-first semantics. |
| Serializable transactions with optimistic conflict retries: [OCC](https://docs.convex.dev/database/advanced/occ) validates read versions before committing. | F27/F30, B5/B7/B9 and database/service proof applications; before isolation or automatic-retry claims. Keep P02's bounded compiler edits separate from durable transactions. | Sequential/locked transaction baseline versus version-validated optimism on the same invariants. Independent histories must catch lost updates, write skew, phantom/range conflicts, aborts and partial commit. Vary contention and measure retry work/tail latency, not only throughput. Reuse [B5's measured comparison](../../experiments/process-018/memory-concurrency-review.md); its simpler lock baseline is not overturned by this product's choice. |
| Atomic scheduling and durable steps: [scheduling from mutations](https://docs.convex.dev/scheduling/scheduled-functions) commits the scheduled work with the state change; [Workflow](https://www.convex.dev/components/workflow) persists progress between steps. | F27/F30/F32, B7/B8/B9 and later database/service/FORGE consumers; before persistent job/recovery claims. Source concurrency retains B5's gate. | Explicit state machine with a transactionally stored pending-job entry versus a durable workflow abstraction. Inject crashes before/after commit, dispatch, external effect and acknowledgement; restart workers, duplicate delivery, cancel and change workflow versions. Compare a separate expected job/effect ledger. Keep stable operation IDs and distinct attempts; persistence/replay is not a general exactly-once external-effect or self-stabilization guarantee. |
| Stateful component isolation: [components](https://docs.convex.dev/components/understanding) encapsulate functions, schemas and persistent data, with explicit access and transactional composition inside the platform. | F18/F24/F30/F31, B4/B7/B9; before stateful module, package capability or component transaction APIs freeze. Candidate runtime/library boundary, not ordinary import semantics. | Ordinary module with explicit store handle versus isolated stateful component. Probe unauthorized table/file/environment access, forged or revoked handles, host failure, caught child failure and parent abort. Verify child/parent commit and rollback histories and per-component resource costs. Define transaction ownership; no inference of atomicity across arbitrary databases or external calls. |
| Shared API types plus runtime validation: [validators](https://docs.convex.dev/functions/validation) provide type inference and check actual arguments/results. | Existing P07, F16/F28/F29/F30, B2/B6/B7; next versioned API/schema consumer, before public serialization or adapter freeze. | Reuse handwritten versus shared-schema adapters from the Effect comparison. Add incompatible caller versions, unknown fields, wrong IDs and over-broad result disclosure with independent wire fixtures. Type-correct and authenticated requests still need per-resource authorization and business-invariant checks. Do not create another schema mechanism solely for this platform. |
| Agent-oriented development tooling: [AI tooling](https://docs.convex.dev/ai/overview) joins current guidance, deployment inspection and feedback tools. | F31/F32/F34, B8/B9 and FORGE's existing path; before claiming agent benefit or granting deployment/tool access. | Ordinary CLI/docs versus version-bound structured inspection on the same frozen diagnosis/repair tasks. Include stale schemas/context, forged tool results, secret-bearing logs and an accidental production target; assert denied mutations before scoring correctness, repair time and total tokens. Instructions in packages/docs/tool output cannot grant authority. New agent trials need their scoped authorization. |

### Boundaries and contrary evidence

The useful hypothesis is that a small, enforced operation model can remove
coordination mistakes and expose better diagnostic context. It is not that
Convex's database architecture belongs inside every ANVL program. Prefer
selectable libraries/runtime profiles and keep ordinary functions, explicit
capabilities and established storage engines as baselines. Language contracts
can assist; isolation, commit durability, cache validity and scheduling also
require storage/runtime enforcement and end-to-end evidence.

[Actions can have uncertain external effects](https://docs.convex.dev/functions/actions):
Convex does not automatically retry an action merely because it errored. Scheduling
from an action also lacks a mutation's atomic commit boundary. Our comparison
must preserve that distinction: an invoice or write can succeed before its reply
is lost. Idempotency/duplicate handling and compensation are application contracts,
not consequences of a `transaction` name, deterministic code or a saved workflow.

Likewise, serializability does not prove correct business logic or authorization;
reactive updates do not eliminate network delay, offline staleness or unbounded
subscription work; and component isolation is not a blanket package-installation
or supply-chain guarantee. Freeze grants, build/install authority, resource
limits and upgrade/migration behavior separately. Treat the product's AI claims
as hypotheses, not evidence of bug-free generated programs or superiority.

Preserve [Decision 0026](../../spec/decisions/0026-bounded-closed-effects-contracts-resources.md),
[Decision 0034](../../spec/decisions/0034-bounded-semantic-transactions.md) and
[Decision 0046](../../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md).
No source effect expansion, persistent compiler service, new package permission,
database/runtime selection or universal retry/rollback policy is approved here.
Reuse the [Effect composition tests](#reliability-and-testability-follow-through)
for timing, retries, schema independence, trace identity and secret redaction.

### Bounded proof-application handoff — not executed

The [existing ecosystem path](../../experiments/process-018/ecosystem-validation-path.md#convex-informed-results-service-candidate)
routes a possible Performance Lab results service through the already planned
database/web-service portfolio. After alpha and its actual prerequisites, freeze
one consumer: submit a synthetic run record, atomically record pending analysis,
process it with stable operation/distinct attempt IDs, and expose a live result
view. A restricted analysis component must not access unrelated runs or secrets.
The data pipeline is a proposed validation workload, not a Performance Lab port
or permission to operate that project.

Compare explicit queries/polling plus a transactionally stored job state machine
with reactive dependencies, then isolated components/durable step composition.
Stage these comparisons to identify which mechanism earns its cost; do not switch
the whole stack and attribute the result to one feature. Use a host/reference
baseline before unsupported ANVL source; promotion requires an actual admitted
ANVL consumer, not merely a wrapper around host-owned algorithms.

Before execution, freeze the workload, isolation/retry/authorization contract,
versions, target, failure model and bounded resource/usage budget. Write literal
expected results and histories first; demonstrate controls for omitted
invalidation, split state/job commit, duplicate effects and an unauthorized
component read. Compare crash recovery with cold reconstruction, without erasing
authoritative records or fabricating completed measurements. Classify pending,
failed, canceled and ambiguous external outcomes separately from success.

After correctness, measure startup/steady latency, tail latency under contention,
compile/artifact costs, allocations/peak memory, retained cache/history size,
invalidation fan-out, retry/write amplification and recovery work. Record the
source/runtime boundary and unsupported cells; an in-memory model cannot qualify
durable recovery. Keep any agent benefit study separately authorized and scored.
Use existing task/evidence/quality records for a retain/library/extend/defer/decline
disposition; new public semantics and cross-project writes retain their approval
gates. Activate at a real consumer or before its API freezes, not as another alpha
prerequisite. Reopen for a measured coordination cost, isolation escape, stale
result, duplicate effect or failed recovery, rather than marketing claims alone.

## 2026-10-12 check

No corrections to the statements above. Version context added: TypeScript 6.0
([announcement](https://devblogs.microsoft.com/typescript/announcing-typescript-6-0/),
2026-03-23) is the last JavaScript-codebase compiler and turns `strict` on by
default; TypeScript 7.0
([announcement](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/),
2026-07-08) is the native Go port, announced as 6.0-compatible checking except
for stated cases (template-literal code-point inference, reworked JavaScript-file
checking, removed ES5/downlevelIteration and other options) and shipping no
compiler API until 7.1. This is release-post evidence, not an executed parity
check; the `strictFunctionTypes` source above still describes method-syntax
bivariance. The cited [Effect 4.0 post](https://effect.website/blog/releases/effect/40)
was re-read: release dated September 30, 2026, zero-runtime-dependency core,
some modules still unstable, and a 4.x support policy. No compiler or library was
run.
