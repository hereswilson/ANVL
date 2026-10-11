# Shared objects, concurrency and soundness: comparison plan

PROCESS-018, created 2026-09-25. Status: **portfolio plan; bounded cache and
transfer/failure/composition witnesses executed separately on 2026-09-29;
the full future runtime portfolio remains unrun**.
This extends the existing memory experiment and RX-CONCURRENCY-PORTFOLIO;
it does not select ANVL syntax, a runtime, a memory ordering, or a new profile.
Decision 0023 and FORMAL-001/CONCUR-ROADMAP-002 still govern promotion.

[The completed finite B5 review](../process-018/memory-concurrency-review.md)
owns its specific preregistration, completed-operation oracle, real threads,
captured faults and measurements. Cold caller retention failed; a separate
initialized-caller profile passed with fixed runtime bytes explicitly charged.
This does not execute the complete portfolio, cancellation/progress/weak-memory
matrix, or approve a runtime. The additional 13 native ownership/protocol checks,
four invalid clients and eight ANVL replays inform the final eight-row handoff.
They do not execute the full cancelable-aggregation or source-runtime campaign.
The remaining portfolio-wide checkboxes below still apply.

## Question, reuse and current limits

2026-10-05 source addition: [Sun's partial screening and consumer checks](../../research/languages/sun.md)
adds conservative signature borrowing, captured-frame versus moved-argument
thread lifetimes and owned join/guard examples to the existing B3/B5/B6 controls.
At their activation gate, include parent-exit/held-lock/blocked-child cases and
actual stack costs; scope safety alone does not imply race freedom or progress.
This selects no new mechanism and executes none of the portfolio below.

The same dated [Kaikai screening](../../research/languages/kaikai.md) adds
counterexamples for sibling-scope handles through opaque helpers, non-yielding
cancellation, child-handler context and payload-copy/counting cost. Compare them
within existing B5/B6 scopes; warnings are not rejections and cancel is not join.
[Vx](../../research/languages/vx.md) adds later placement/transfer checks and
capability-versus-emitted-operation distinctions. Its sequential device dispatch
is not evidence of a concurrent ANVL runtime. Both additions remain unrun.

Which mechanisms let the same application share useful state safely, with
predictable cancellation, resource use and compiler behavior? Compare a portfolio
of workload-specific choices, not a universal winner or a count of language keywords.

- Reuse [memory research](research.json), [candidate results](results.json),
  [bounded state exploration](formal-results.json), [access research](../access-model-001/research.json)
  and [effects/contracts research](../effect-contract-resource-001/research.json).
- The seven earlier memory candidates and 877 abstract transitions do not qualify
  real threads, weak hardware memory, storage-family composition or an allocator.
- Reuse [type research](../type-system-001/research.json) for inference. Its three
  checker models compare implementation choices, not end-to-end soundness proofs.
- Reuse [native reconciliation](../native-backend-001/closeout/research.md).
  Direct LLVM remains the accepted production direction. Retain C/GCC as a
  differential control and MLIR as a triggered alternative; no backend restart.
- Route feature coverage through F19-F26, P08 and the
  [feature/design audit](../../research/feature-design-evidence-audit-2026.md).

## Targeted source refresh

Consulted 2026-09-25. These are mechanism/method references, not a fresh exhaustive
literature review or qualified toolchain pins. Existing research retains earlier
RustBelt, Swift isolation, Pony, C++ and Java memory-model sources and cautions.

| Source | Consequence for this plan | Limit / required follow-up |
| --- | --- | --- |
| [Rust shared-state chapter](https://doc.rust-lang.org/book/ch16-03-shared-state.html) and [Mutex contract](https://doc.rust-lang.org/std/sync/struct.Mutex.html) | Type-checked guard access is a serious baseline; deadlocks remain possible. Poisoning is advisory, not a soundness boundary. | Reviewed for the challenger pass below, not a general proof of ANVL locks or a pinned performance result. |
| [Pony passing/sharing](https://tutorial.ponylang.io/reference-capabilities/passing-and-sharing.html) | Distinguish transfer of exclusive mutable access from sharing immutable references. Include both against synchronized mutation. | Capability safety is not protocol correctness, liveness or ANVL performance. No copying of Pony's runtime claims. |
| [Rust atomics](https://doc.rust-lang.org/nomicon/atomics.html) | Compiler and hardware reordering both matter; host success cannot establish portable ordering. | Pin actual memory-model and compiler rules before lowering experiments. One x86 machine does not qualify ARM. |
| [Loom](https://docs.rs/loom/0.7.2/loom/) | Candidate method for deterministic interleaving tests of small Rust prototypes; all relevant operations must be visible to the model. | The reviewed 0.7.2 docs explicitly limit relaxed-memory coverage and model size. Passing Loom is not all-architecture proof. No dependency installed. |
| [GenMC](https://plv.mpi-sws.org/genmc/) | Candidate complementary weak-memory checker with explicitly selected model and supported input subset. | Algorithm guarantees depend on model assumptions; tool/version support and translation correspondence need a feasibility check. Not run or adopted here. |

Before freezing an implementation campaign, inspect the relevant original papers,
tool limitations and at least one known failure/withdrawn design for each serious
mechanism. Record chapter/version/commit pins, contrary evidence, supported subset,
and what the source changes in the proposed experiment. A bibliography is not proof.

## Candidates and equal contracts

| Candidate | Representation / authority | Main tradeoff to test |
| --- | --- | --- |
| Sequential control | One owner, ordinary state, no worker scheduling | Correctness and overhead floor; deliberately does not claim parallel service capacity. |
| Locked shared state | Shared lifetime plus exclusive lock-protected mutation | Straightforward shared identity versus contention, lock ordering and failure while holding a lock. Reference counting alone is not synchronization. |
| Immutable snapshots + owned updates | Shared immutable views, explicit single-writer updates and publication | Cheap reads versus copies/retention and update cost. Publication/reclamation still require a synchronization contract. |
| Isolated owner + bounded messages | Actor/channel-style ownership and request/reply | Isolation versus queueing, copying/transfer, protocol complexity and backpressure. Model these costs rather than assuming every message copies. |
| Synthesized checked access phases | Explicit ownership/effect phases describe read-sharing, exclusive update and publication; a small independent checker validates transitions before adapters lower to the same ordinary primitives above | Hypothesis: fewer repeated policy annotations and clearer repairs without weaker sharing rules. Compare with a hand-written equivalent; charge checker/adapter/runtime cost. Unknown phases reject. This is an experiment, not a new proof calculus, automatic grant inference or novelty claim. |
| Specialized atomic structure, conditional | Narrow queue/counter only, explicit ordering and reclamation | Activate only after a measured bottleneck survives the simpler candidates and a checking method covers its obligations. No generic lock-free object model by default. |

Candidates must implement identical observable contracts per workload. A weaker
consistency model is a separately labelled workload, not a faster implementation
of the stronger one. Unsupported cells stay unsupported. Avoid forcing immutable
data, actors or locks onto a job their proposed contract cannot express.
Decision 0019 requires the synthesized alternative before an active high-cost
frontier freezes. It need not win: retain the simpler baseline if the checker and
extra concepts provide no distinct benefit. Agent suggestions stay outside the
checker and have no execution/approval authority.

## Applied pressure-test review — 2026-09-25

This applies the checklist in [CONTRIBUTING](../../CONTRIBUTING.md). It is a
single-agent source-backed planning review, not an independent reviewer, executed
candidate comparison or approval. **Fact** below refers to a cited contract;
**inference** is our analysis; **trial** means an unrun discriminating experiment.

The strongest case for the whole portfolio is avoiding one compulsory sharing
mechanism for incompatible workloads. The strongest objection is that several
individually safe mechanisms may create unsafe conversions and an excessive
teaching, proof and maintenance burden. Consequently each retained mechanism must
earn a distinct workload benefit, and mixed mechanisms need their own tests.

| Candidate | Strongest case / favorable condition | Strongest objection | Decision-changing trial and disposition |
| --- | --- | --- | --- |
| Sequential control | Minimal coordination and proof surface; a bounded single-owner workload may already meet the consumer's needs (inference). | Cannot supply required parallel capacity merely by passing small functional tests. | Measure the same single-worker workload and required load. Retain it as a control; if it meets the actual contract, extra concurrency must justify its cost. No performance result yet. |
| Locked shared state | Familiar explicit shared identity; guard-based access and automatic unlock are established mechanisms (Rust fact above). Short critical sections may be adequate (hypothesis). | Data-race prevention does not prevent deadlock; poisoning cannot be the safety proof (facts). Contention and cancellation inside mutation may damage application invariants (inference). | Opposite-order two-lock histories, failure after partial update, hot-key contention and cancellation. Specify recover/abort before testing; reject an unsafe contract, not locks categorically. Keep as serious baseline. |
| Immutable snapshots + owned updates | Reader isolation and explicit publication can simplify reasoning for read-heavy work (inference). Pony establishes the distinct capability of immutable sharing, not our snapshot algorithm (fact). | Slow readers can retain old versions; updates/publication and multiple writers still need coordination. A stale-read contract would unfairly favor this candidate (inference). | Same linearizable operations, read-heavy AND write-heavy cells, deliberately retained readers, publication faults and quiescent reclamation. Keep until real memory/update costs are measured. |
| Isolated owner + bounded messages | Exclusive mutable transfer can avoid cross-owner data races without copying every payload (Pony fact); local state may simplify invariants (hypothesis). | Queueing, cycles of blocking request/reply, cancellation-after-acceptance and owner failure remain protocol problems (inference). | Full queue, cyclic requests, failed owner and canceled accepted request with identical acknowledgement semantics. Keep as serious alternative; do not label race freedom as liveness or recovery. |
| Synthesized checked access phases | Explicit transitions may permit reusable policy checks and clearer diagnostics across sharing adapters (hypothesis). | The extra checker may merely duplicate existing types/runtime checks, reject useful dynamic work, or share the producer's mistake. | Compare with a hand-written equivalent; plant a permitted-looking illegal transition and stale phase evidence. Independently check rejection, annotation/repair cost and supported cases. Drop the extra mechanism if it adds no material benefit; no novelty or safety result yet. |
| Specialized atomics, conditional | A narrow counter/queue may avoid a demonstrated coordination bottleneck (hypothesis). | Ordering/reclamation/ABA/progress obligations are easy to miss; passing a scheduler model cannot cover all weak-memory behavior (Loom limit above). | First demonstrate the bottleneck. Then use supported weak-memory litmus and reclamation/progress fault cases as well as real measurements. Remain deferred if independent checking cannot cover the contract. |

No candidate wins this review. It changes the preparation in three concrete ways:

1. **History, not just final values.** The cache oracle must consume operation
   invocation/completion intervals, inputs, return values and failure classes.
   For small bounded histories, check for a permitted sequential history preserving
   real-time order using an independently specified map. Include a wrong read that
   leaves the correct final map; a final-state-only checker must not qualify it.
   Incomplete/canceled operations need a declared policy before the corpus freezes.
2. **Retention is not automatically a leak.** Keep active snapshot-reader retention
   separate from unreclaimed data after all relevant readers release. Bound allowed
   live readers and payloads identically, measure both peak and quiescent memory,
   and charge retained versions. Do not reject authorized live snapshots as leaks
   or let them evade the common resource ceiling.
3. **Failure contract before success scoring.** Freeze accepted-send versus close,
   committed-update versus cancellation, and owner/panic failure outcomes. No
   candidate may gain speed by dropping acknowledged work or reporting a different
   failure contract. Rust poisoning behavior is an implementation precedent, not
   automatically an ANVL rule.

Remaining gap classification / next action (owner: the existing B5/M6 candidate
task when activated; PROCESS-018 owns this planning review):

- **Research/contract:** concrete rejected designs/bug histories for each mechanism,
  exact cancellation/consistency semantics and toolchain/model pins. The reviewed
  docs supply contrary limitations, not a completed failure-literature survey.
- **Implementation/measurement:** candidate threads, independent history/resource
  checker, failure injections and matched costs; not answerable by more citations.
- **Formal/target:** storage-family composition and source/SSA/native weak-memory
  correspondence; model boundaries and unsupported targets must remain explicit.
- **Human evidence:** diagnostic/annotation usefulness and agent/human repair;
  cannot be established by this author's judgment or source character counts.

Stop this preparation pass here: strongest arguments and concrete falsifiers are
recorded. Resume at the first real concurrency consumer and before shared API/
layout freeze; stable promotion still requires the existing owner/formal gate.
This pass does not interrupt accepted application implementation or reopen LLVM.

## Common workloads and independent expectations

These are fixture specifications to freeze before candidate implementation.
Small finite cases exercise semantics; larger matched cases measure costs.

| Workload | Contract and expected-answer basis | Discriminating failure controls |
| --- | --- | --- |
| Versioned shared cache | Reads and successful updates admit a sequential history preserving real-time order; each read returns the value and version from one committed update. Use a separate sequential map/history specification, plus literal two-update cases. Equal key limits and eviction policy. | Lost update; mismatched value/version; stale read after a completed update; unpublished state; retained obsolete snapshot after the declared release boundary. |
| Bounded producer/consumer | Successful sends have unique IDs; receive histories preserve each producer's order, with no missing/duplicate accepted item on normal close. Same fixed capacity; no success when full without the chosen wait/failure contract. | Double delivery, lost accepted item, capacity overflow, blocked sender after close, consumer failure and cancellation during transfer. Global ordering across independent producers is not silently required. |
| Cancelable parallel aggregation | Fixed checked-integer inputs, fixed reduction/error order, one terminal result, joined children and exact resource accounting. Literal sums and a separate sequential fold supply expectations; initial cases avoid overflow, then explicit overflow cases test ordering. | Late publication after cancellation wins; orphaned child; double release; missing release; altered first failure; extra host effect. |

For each workload freeze empty/single/full/over-limit cases, read/write mix,
payload sizes, worker counts and seeds before timing. Include skewed/hot keys,
slow consumers and early failure. Cancellation is cooperative at declared points,
not a hard real-time deadline. Define commit-versus-cancel races and fair-scheduling
assumptions in the experimental contract before writing candidate code; owner
approval is required before those semantics become ANVL authority.

## Composition and assurance matrix

### Reactive-domain boundary — 2026-09-29, unrun

The [Lustre screening](../../research/languages/lustre.md) and
[shared comparison outline](../process-018/declarative-screening.md) extend
RI-SYNCHRONOUS-DATAFLOW's existing B5/B7/M6 route, not the six mandatory sharing
candidates. At a real reactive consumer, compare explicit sequential state,
structured streams/tasks and clock-checked lowering under identical initialized
counter, sampled-edge and reset contracts. Check literal traces for absent versus
false and subclock versus base-clock state updates. Freeze numeric, reset,
overload and host-event semantics before measuring cost; new semantics need approval.
Simulation can precede hardware, but cannot close the historical two-board timing
obligation. Logical determinism, physical timeliness and theorem coverage of the
actual host wrapper are separate evidence. No reactive runtime is selected here.

### Array/numerical follow-through — 2026-09-29, unrun candidates

The [Futhark/Chapel/Fortran screening](../process-018/array-screening.md) supplies
literal overlap, duplicate-write, numeric-grouping and layout counterexamples.
At the array/aggregation consumer, specify snapshot versus disjoint/consuming
access and ordered versus relaxed reduction before comparing candidates. Checked
integer overflow also depends on grouping. Separate may-parallel work from
protocols requiring concurrent progress; count nested tasks, retained buffers,
transfers and completion before release. Keep placement independent of logical
operations; measure communication separately from instrumented timing. CPU
representation probes can precede GPU/distributed support, but local simulation
does not establish network scaling. B2/B5/B7/B10 reuse the existing comparison;
no new sharing candidate, relaxed arithmetic or source runtime is approved.

### Managed/task-lifecycle follow-through — 2026-09-29, unrun

The [Go/Java/C#/Kotlin/Swift screening](../process-018/managed-screening.md) adds
source-backed falsifiers to the existing six candidates, not another scheduler.
Before freezing their common workload, distinguish cancellation requested,
cancellation observed, no further permitted effects and joined completion. Include
a bounded child that ignores cancellation and delayed cleanup; an elapsed timeout
is not itself proof that the operation has finished.

Register resource ownership before a cancelable transfer can lose its returned
value. Test body-plus-cleanup failure and bound secondary diagnostics without
silently changing primary failure precedence. Separately test an invariant check
invalidated by actor re-entry and a cyclic wait under non-reentrancy. Passing a
data-race check or correct final state does not settle those histories.

Count live task/closure/snapshot retention, then quiescent release. A soft collector
target is not a hard host budget, and reference counting does not alone resolve
cycles. Bind full runtime/dependency deployment costs and required capabilities;
do not compare a stripped workload as an equivalent faster implementation.
B3/B4/B5/B6/B7/B10 retain their existing consumer/approval gates. Current B6 cleanup
and decoder probes need not wait for the future scheduler; this source pass
executes no concurrency candidate and approves no new source contract.

### Migration-derived additions — 2026-09-25, unrun

The [migration comparison](../process-018/migration-lessons.md) supplies concrete
counterexamples and routes this work to B5/B6/B7. Add these cells when a real
memory or foreign-callback consumer activates; they are not new ANVL semantics.

| Additional workload | Matched contract and independent checks | Cost / rejection question |
| --- | --- | --- |
| Phase-lifetime compiler graph and repeated service/cache sessions | Separate batch construction/traversal/release from a long-lived mutable cache with bounded live data. Use the applicable affine/arena/RC/graph candidates already in the memory portfolio; qualify retention and cycles only where supported. Independent graph answers and exact live-resource events; repeat sessions through quiescence. | Do batch throughput, peak/retained memory and p99 latency favor different mechanisms? Charge collector/reclamation and copying costs; no universal memory winner or mandatory collector. |
| Reentrant foreign resource lifecycle | Declare create/acquire/use/callback/cancel/close/completion states, allocation owner, transfer point and legal terminal outcomes before implementation. Compare ordinary checked state with the existing P08 typed-protocol candidate. A separate event-history oracle checks release exactly once after the last permitted use, including failures. | Can callbacks close or reenter the owner, outlive scope, arrive after cancellation or race shutdown? Inject omitted cleanup, premature/double release and stale-handle use. A clean compile is not a lifecycle pass; unsupported foreign behavior must reject. |

Use a sequential control and seeded scheduling/input replay where feasible; a
reproduced bounded history is not exhaustive schedule or weak-memory coverage.
Measure worker-count scaling against the same resource ceiling, including nested
worker pools and retained state. For deterministic compiler services, vary worker
count/schedule while preserving accepted semantic outputs and effect order; do
not normalize away a discrepancy as a speed improvement. Real target and formal
obligations below remain separate. Pilot and freeze only the consumer-relevant
cells, with the existing stop criteria, before implementing candidates.

Each implemented candidate must face these interactions, not just isolated success:

1. **Types/access:** mutable alias escape, use after transfer, generic wrapper
   hiding a non-shareable field, stale typed/layout metadata and callback capture.
   A Rust rejection is prototype-host evidence, not an ANVL static-checker result.
2. **Storage/cleanup:** owned-to-shared conversion, region escape, cycles/weak
   references where supported, allocation failure, cancellation during acquisition
   and last-owner release. Unsupported Graph/Region conversions stay excluded.
3. **Effects/authority:** no ambient grant from spawning/sharing; effect ordering,
   denied host operation and failure propagation remain observable and checked.
4. **Scheduling/memory:** small deterministic interleavings, publication and
   acquire/release litmus cases, weak-order counterexamples, deadlock witnesses,
   and explicit bounds. Timeouts are inconclusive, not evidence of deadlock freedom.
5. **Lowering:** when ANVL admits the facility, compare source semantics, SSA and
   each claimed backend at unoptimized/optimized settings, including atomics,
   alias attributes and cleanup. Current independent interpreters do not execute
   this future concurrency contract; extend an independent oracle first.

Normal tests, model exploration, stress tests, sanitizers and target runs answer
different questions. Preserve their separate coverage and failures. Neither a
bounded model nor an interpreter agreement is an unbounded soundness theorem.

The 2026-09-29 [evaluation/abstraction screening](../process-018/evaluation-abstraction-screening.md)
adds two obligations to these same workloads: retained lazy work/continuations
must count toward lifetime and memory, and immutable-core reclamation theorems
must not be extended to mutable cycles without evidence. Compare unique updates
with genuinely retained shared versions; distinguish release events, live heap
and process RSS. Haskell/Koka references are scoped design inputs, not current
collector or ANVL runtime qualification. No new candidate portfolio is created.

### Actor/recovery/host follow-through — 2026-09-29, unrun candidates

The [actor/host screening](../process-018/actor-host-screening.md) strengthens the
same workloads with committed-effect/lost-acknowledgement, dependent restart,
forced-exit cleanup, throttled control-progress and host-grant cases. Keep
accepted, committed, replied, canceled and externally completed events distinct;
a reply handle or fresh worker does not resolve an uncertain external effect.
Freeze generation, retry/dedup durability and dependency policy before comparing
recovery. Do not silently upgrade this plan to exactly-once effects.

For owned-message candidates, include bounded long work and downstream overload
with a required control reply. An abstract circular wait is a test hypothesis,
not a documented Pony runtime failure. Qualify actual throttling exemptions and
fairness. Count payload bytes and retained state, not merely message count.
Separate FFI permission, native correctness and termination from reference access.
B5/B6/B7/B9/B10 retain their consumer gates and existing six sharing candidates;
no new actor runtime or scheduler is selected. Current service/receipt checks can
be reviewed before future concurrency work, with their in-memory scope explicit.

## Measurements and rejection criteria

Correctness, authority and the declared resource bounds are hard constraints.
Never average a safety failure into a speed score. On surviving candidates report:

- throughput and p50/p95/p99 latency, startup/compile time and binary footprint;
- peak/retained memory, requested allocation traffic, copies and synchronization
  operations separately (proxies are not elapsed-time or energy measurements);
- annotation/concept burden, actionable diagnostics and repair effort. A later
  human/agent study needs frozen tasks, matched budgets and fresh participants;
  token counts alone do not establish usability;
- platform, toolchain/build, warmup/repeats, sample distributions, exclusions,
  instrumentation overhead and all raw observations. Do not benchmark competing
  candidates concurrently on the same machine.

Freeze absolute workload resource ceilings and any improvement threshold before
scoring. Derive them from the consuming application and pilot variance; this plan
does not invent a universal percentage. Stop after the frozen candidate/workload
matrix and one diagnosis/repair/retest cycle. A surviving safety defect rejects
the affected contract; an unknown remains unknown. Further trials require a
specific new hypothesis. Retain a more complex mechanism only for a demonstrated
workload benefit that justifies its implementation, proof and maintenance costs.

## Dependency-ordered execution and decision gates

- [x] Reconcile previous evidence and explicitly separate models from execution.
- [x] Identify common problems, candidate mechanisms, oracles and failure controls.
- [ ] **At the first concrete concurrency consumer, before shared API/runtime
  layout freeze:** finish unresolved consistency/cancellation contracts and source
  review; freeze corpus, pins, measurements and pass/reject criteria. Use the
  existing task/evidence formats. No concurrency task is active merely because
  this document exists.
- [ ] **Prototype:** TDD the independent history/cleanup checker with literal
  cases and faults, then implement the simplest candidates in isolated Rust
  experiments. Reuse stdlib first. Detect deliberately lost updates, duplicate
  delivery and omitted cleanup with the actual assertions unchanged.
- [ ] **Assure and measure:** model small cases, run real threaded candidates,
  inspect model/code correspondence and measure survivors. On the current
  machine, Windows and WSL test two environments, not two physical architectures.
- [ ] **Before stable ANVL promotion (M6 gate or an explicitly earlier owner
  gate):** satisfy FORMAL-001, define happens-before/data races/orderings and
  cancellation/drop, qualify storage composition and claimed targets, then obtain
  an owner decision. No general shared-mutation facility is approved by planning.
- [ ] **After promotion:** source-level TDD, independent semantics/SSA/backend
  cross-checks, application qualification and revisit triggers. Candidate Rust
  implementations are replaceable prototypes, not the eventual ANVL feature.

Keep the application-first delivery sequence. Preparation can happen early, but
running an unrelated runtime competition must not block existing source work.
Reopen accepted type/native choices only on a demonstrated composition failure,
new required capability, measured regression or changed upstream contract.
