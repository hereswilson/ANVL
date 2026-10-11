# B5 memory, cleanup and concurrency review

PROCESS-018, 2026-09-29. **Finite B5 research/handoff review complete.**
The final synthesis below reconciles the cache, transfer/failure, composition and
source-boundary work. Earlier open statuses are dated checkpoint history.
F19-F21/F25-F27, P08 and B3/B6/B7/B10 retain their existing owners and production
gates. This is isolated research, not an ANVL scheduler/storage API.

## Scope, reuse and source refresh

Retain [Decision0023](../../spec/decisions/0023-profile-explicit-memory-architecture.md):
ordinary owned values do not silently acquire a collector, sharing semantics or
host authority. Earlier [memory results](../memory-model-001/results.json) and
877-transition model are scoped architecture/model evidence. The21 recorded
PowerShell timing samples are not runtime memory-family benchmarks.
[The existing comparison](../memory-model-001/concurrency-comparison-plan.md)
owns the candidate portfolio and composition gates. [B6](failure-effects-review.md)
already supplies failure/cleanup evidence; do not rerun it as new B5 evidence.

Selected primary sources accessed 2026-09-29:

- [Sela/Herlihy/Petrank2021, sections2/4](https://arxiv.org/html/2105.06737v2):
  linearization must preserve real-time precedence, including the correctly
  extended history when pending calls are completed. This slice handles completed
  calls only; pending histories return unsupported, not a correctness verdict.
  The original1990 author-hosted PDF timed out; this coauthor correction supplies
  the inspected definition. No claim of reading the full1990 paper.
- Rust [Mutex](https://doc.rust-lang.org/std/sync/struct.Mutex.html) poisoning and
  [implementation](https://doc.rust-lang.org/src/std/sync/poison/mutex.rs.html)
  lock/guard construction: synchronization and advisory poisoning do not repair
  a broken application invariant. A lock can still deadlock.
- Rust [Arc](https://doc.rust-lang.org/std/sync/struct.Arc.html), thread safety,
  weak links and copy-on-write: shared lifetime does not synchronize mutable
  contents; strong cycles retain objects. Weak references distinguish payload
  lifetime from backing allocation lifetime. Do not infer a general graph GC.
- Rust [SyncSender](https://doc.rust-lang.org/std/sync/mpsc/struct.SyncSender.html)
  and [sync_channel](https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html):
  bounded sends may block; buffered-send success does not guarantee consumption.
  The owner candidate must wait for a post-operation reply, not a queue receipt.
- [Tokio1.53.1 Sender](https://docs.rs/tokio/1.53.1/tokio/sync/mpsc/struct.Sender.html):
  canceling send can discard its message; reservation offers a different ownership
  boundary. This is a contrary documented behavior, not an installed Tokio trial.
- [OTP29.1.1 persistent_term](https://www.erlang.org/doc/apps/erts/persistent_term.html):
  read-optimized shared terms have expensive update/reclamation behavior,
  including process heap scans for replaced complex values. Snapshot sharing is
  not a free write-heavy strategy. No Erlang measurement follows.

Rolling Rust pages displayed1.98.1;1.96.0 versioned pages were inaccessible.
Execution will use installed rustc1.96.0 ac68faa20, x86_64-pc-windows-msvc,
LLVM22.1.2. Only long-established stdlib APIs are used; execution is the narrower
installed-toolchain evidence. No dependency/model checker/install. Existing
Pony/managed/array/actor screenings remain inputs to the remaining B5 review.

## Frozen cache comparison

Consumer: finite versioned shared state analogous to compiler-service/cache
metadata, not a production ANVL application or a cache replacement proposal.
Keys are integer slots0..K-1, no eviction. Each cell starts(value0,version0).
Read returns one committed pair. Add(delta) atomically updates both fields and
returns the resulting pair; arithmetic overflow returns Overflow without change.
Version overflow likewise rejects. No callback, external effect, cancellation,
crash recovery, persistence or retry deduplication is claimed.

Candidates, under the same completed-operation contract:

1. Sequential direct state control, one caller only.
2. Locked Vec<Cell>, one mutex around read/update.
3. Immutable Arc<Vec<Cell>> snapshots, synchronized publication; clone on writes,
   read retains a snapshot only until that operation completes.
4. Isolated owner thread, request channel capacity2 and per-request reply channel;
   operation success means committed reply, not successful enqueue.
5. Checked optimistic phases: read a cell stamp, compute privately, lock and
   publish only if the stamp is current. Retry at most128 times; exhaustion is
   Incomplete, not an ordinary cache result or a successful timing sample.
   This is a known optimistic-validation synthesis, not novel capability inference.

Atomics/lock-free reclamation remain conditional on a demonstrated bottleneck and
independent weak-memory coverage. There is no new universal memory winner.
Checked phases must not skip stale validation; their extra work must earn its cost.

### Independent history oracle and TDD

A separate finite sequential specification enumerates permissible orderings,
preserving every response-before-invocation edge. It does not call candidate
update code. u128 arithmetic checks u64 representability independently. Return
Valid/Invalid/Unsupported; at most8 operations, at most100000 search visits.
Pending operations and exhausted search are Unsupported. Unique event ticks
must satisfy start<end; invalid keys/ticks are Invalid. Empty history is Valid.

Write literal checker cases before implementation: empty; sequential add/read;
overlapping adds with a valid order; old read overlapping a write; stale read
after completed write; torn value/version; two lost updates; checked overflow;
malformed interval; pending invocation; over-eight bound. A deliberately
always-Valid checker must fail. The implemented checker must classify all cases.
Then oracle fault ignoring real-time precedence must fail the stale-read case.

Candidate stubs must fail literal add/read/overflow assertions. For each of the
four concurrent candidates, run twelve finite scheduling-hint variants of three
threads doing Add(1), Add(2), Add(3) respectively, then Read: six complete
operations per history, final(6,3). SeqCst event ticks surround actual calls.
The oracle must accept all48 histories; no claim these explore all interleavings.
Sequential control runs literal behavior, not fictitious multiworker scaling.

Two compile-time faults, unchanged assertions: locked reads return initial state
despite committed updates; snapshot updates return the new pair without publishing.
Require intended literal/history rejection and unaffected candidate tests passing;
compile failure is not a caught semantic fault. Additional forced split-lock
two-writer lost-update history must be rejected by the oracle despite using
data-race-free Rust. Normal source keeps this negative witness in tests.

Separate retention witness: hold an old snapshot across one update. Old value
must stay0, current value3; old weak upgrade remains possible until reader drop,
then fails. After cache drop no current payload remains. This does not measure
allocator return-to-OS or strong-cycle collection.

One diagnosis/repair/retest cycle maximum if implementation differs from frozen
expectations; preserve every failure. Stop the affected candidate on continued
failure. Do not loosen the oracle, discard slow samples or select a winner first.

### Frozen cost matrix and bounds

Only correctly behaving candidates enter measurement. One process, release
opt-level3, sequential samples, no competing workload. K=1/64, workers=1/4,
write operations per eight=1/7,512 calls per worker, one warmup plus five retained
samples per cell. Four concurrent candidates yield160 rows; sequential control
uses one caller at each K/mix,20 rows. Total180 retained rows.

Record elapsed batch ns (setup/spawn/join/shutdown included), per-call p50/p95/p99
nearest-rank ns, operations/second derived from exact call count, requested/peak/
quiescent additional allocation bytes using the existing counted System allocator.
Include channel/threads/cache and latency buffers; drop them before quiescence
snapshot. Sort latency samples after timing. Allocation instrumentation changes
timing; do not infer uninstrumented throughput, RSS or CPU energy. Record fixed
order/warmups; one host is not cross-platform qualification.

Large timing cells validate every returned pair's value=version for unit increments
and independently derived final per-key counts, not factorial full-history search.
For K1 count is64*workers*writes; for K64 each key gets8 increments per worker
whose shifted key residue modulo8 is below writes. Stronger full-history evidence
remains the48 small recorded histories. This distinction must survive reporting.

Bounds per cell:4096 maximum calls (actual <=2048),256 keys maximum(actual <=64),
requested allocation128MiB, peak32MiB, no additional quiescent bytes expected
after fully dropping operation state; retained runtime allocations must be recorded,
not silently erased. Up to5 worker threads including owner, no detached workers.
Compile deadline60s; test/fault invocations20s; measurement invocation60s,
output postcapture128KiB. No universal improvement threshold; keep the baseline
unless a real workload benefit warrants more machinery. Capture build wall time
and PE bytes; they describe this combined fixture, not each candidate's standalone
deployment. No source/SSA/native equivalence, sanitizer or weak-memory proof.

## Remaining B5 exit work

### Registered retention diagnosis after the first measurement stop

The original cold run stopped on Owner/K1/workers1/writes1/warmup0 with48
additional live bytes after cache shutdown. Retain the failure and preceding
samples; do not count the unexecuted matrix as passed. The initial source hash is
500a3e7bd87ef19498e89f57345feeeafed772dc12b07c29544e77892e3141a0.

The pinned [Rust1.96 channel context implementation](https://raw.githubusercontent.com/rust-lang/rust/1.96.0/library/std/src/sync/mpmc/context.rs)
caches an Arc-backed context in thread-local storage. This suggests a caller
runtime lifetime, not necessarily leaked cache state. Before revising measurement,
run a separate diagnostic with an empty stdlib rendezvous channel and a5ms receive
timeout, three times on the same thread, then two times on a joined child. No cache
candidate is used. Record all live-byte deltas before/after each operation and
after child join. Predicted discriminator: one-time main-thread growth then reuse,
with child context released on thread exit; repeated growth or post-join retention
would weaken this explanation. Same20s/128KiB execution bounds.

Diagnostic observed main deltas48,0,0; child48,0 and after-join0. This matches the
pinned cached-context mechanism, without attributing a cache leak. The original
cold zero-residual cell still failed. Preregister a distinct initialized-caller
follow-up now: create/drop one empty rendezvous channel after a5ms receive timeout,
record its requested/peak/retained bytes separately, then execute the unchanged
180-row matrix plus36 warmups. The fixed caller allocation remains part of the
host footprint, not invisible savings. Require zero *additional per-cache* live
bytes and the same absolute traffic/peak limits; do not pool these samples with
the interrupted cold run. Whole-process zero-retention was not established.
This is the one diagnosis/accounting follow-up, not a candidate algorithm repair;
further failures stop the affected comparison rather than relaxing the contract.

Pre-measurement clarification: batch elapsed/allocation include final state
validation (K extra reads for concurrent candidates), not only workload calls.
Per-call percentiles cover the512*workers workload calls. This is an instrumented
batch comparison including verification overhead, not isolated service throughput.
Record optimistic stale-stamp retries as an additional logical metric; it does
not count OS lock operations. All36 warmups are retained separately from180 scored
rows. Measurement count/percentile helpers receive two literal TDD checks first.

This slice does not close B5. After evidence reconciliation, assess scoped queue/
cancel/cleanup histories, memory-family composition/cycles/regions and actual
source access support; qualify existing results rather than reproduce them.
Resolve no-reopen/adopt-later dispositions using the source standard and named
consumer gates. Cross-profile formal/target and public API decisions remain
blocked by their real prerequisites, not by a missing catalogue entry.

## Cache-slice results — B5 remains open

Historical cache-only checkpoint; the final synthesis below records later closure.

The [source](versioned-cache.rs) and [commands/raw results](versioned-cache-results.txt)
retain the red/green checks,48 complete captured histories,three intended fault
runs, original failed cold measurements, retention diagnosis and distinct
initialized-caller measurements. Transcript SHA256
`ee29031356404e9d70b7141378b60ed68d128475fe9f0ef306e9264a97545b5c`; current source
`ff75c1d312ffb6bceebf15b12595894d3c5427933daadc8ba0e2492a66911dc0`.
Pre-run hashes are in the transcript. Scope/status is not retroactively broadened.

- Initial stubs:12 tests failed, allocator self-check passed. The independent
  checker then passed its literals and forced logical-race control before
  candidate implementation. All13 candidate/checker tests passed.
- The original green export was truncated; a fresh run retained all48 histories.
  Only26 actually overlap: Locked4,Snapshot9,Owner12,Checked1. Scheduling hints
  are not deterministic schedule exploration; this limits the concurrency claim.
- Ignoring real-time order fails stale-after-write. Wrong locked reads fail two
  tests; missing snapshot publication fails three. Unrelated cases stay green.
  These are three targeted fault variants, not mutation completeness.
- Two measurement-helper stubs fail literal expected counts/percentiles; then all
  fifteen checks pass. Snapshot retention is legitimate while the reader holds it,
  and the old/current payloads become unavailable at their declared release points.

The cold measurement failed at the first owner warmup:31 rows collected
(25 measured plus6 warmups), then48 additional bytes remained after cache drop.
The native-channel-only diagnostic reproduces first-use48,then0,0; a joined child
shows48 then0 locally and0 after join. Together with the pinned implementation,
this supports a cached caller-context explanation. No allocation stack tracing
was performed; do not generalize to every retained byte or collector.

The registered initialized-caller follow-up completed **180 measured rows plus36
warmups**, preserving all outcomes. Priming requested/peaked at280 bytes and retained
48 for the caller lifetime, separately charged. Each subsequent cache cell ended
with zero additional live bytes. Maximum measured allocation traffic1,974,136 bytes,
peak69,768; these are allocator counters, not RSS or memory returned to the OS.
Do not pool this profile with, or overwrite, the failed cold resource contract.

Four-worker batch microseconds: median [min,max] across five retained samples.
Each batch has2048 workload calls plus final checks/setup/shutdown.
Full one-worker, per-call quantile, allocation and retry rows are in the transcript.

| Keys / writes per8 | Locked | Snapshot | Owner | Checked phases |
| --- | --- | --- | --- | --- |
| 1 / 1 | 502.3 [463.8,560.6] | 674.4 [672.3,693.6] | 1337.5 [1176.4,1676.0] | 489.8 [486.8,498.5] |
| 1 / 7 | 550.7 [533.7,597.3] | 945.3 [927.7,1072.4] | 1121.0 [1081.1,1149.7] | 996.2 [932.2,1005.8] |
| 64 / 1 | 385.5 [323.3,393.8] | 680.1 [642.1,717.5] | 1273.5 [1199.9,1562.9] | 407.2 [402.3,447.7] |
| 64 / 7 | 442.7 [420.1,481.1] | 1061.1 [992.2,1135.4] | 1230.3 [1181.9,1471.4] | 634.3 [577.3,660.8] |

Inference: for this tiny-operation instrumented workload, the checked-phase
challenger has no consistent advantage worth selecting over a plain lock.
Its hot-key write-heavy cell performs up to682 retries in a sample and is slower
than the lock baseline; the128 bound is per call, never exhausted here. Read-heavy
single-key median ranges overlap. Snapshot copying raises traffic with table size
and write frequency; it offers retained immutable views, not a demonstrated speed
win here. Request/reply isolates ownership but its scheduling/acknowledgement
overhead is visible for these tiny operations. These findings do not rank
long-running services, read-dominant large payloads, lock-free algorithms or languages.

Sequential control medians are35.0/25.0/24.9/25.0 microseconds for
(K1/write1,K1/write7,K64/write1,K64/write7),512 calls each. It supplies neither
four-worker capacity nor a directly comparable2048-call elapsed time.
Per-call p50 often rounds to0ns; that is measurement granularity, not free execution.
Original combined-fixture build682.1446ms/281600 PE bytes; the later diagnostic/
follow-up fixture800.0973ms/314880 bytes. Those include different harness code,
not a candidate-specific binary-size comparison. CPU topology retrieval was denied;
Windows NT10.0.26200.0 and the pinned compiler/target are the known host scope.

## Interim actionable handoff

This is one B5 slice, not final batch reconciliation or a new feature queue.

| Finding / disposition | Existing owner and dependency | Acceptance / approval / reopen |
| --- | --- | --- |
| Reuse completed-operation history checking | B5/B10, same admitted versioned-state consumer | Retain real-time and literal controls; force more checked-phase overlaps and test pending/failed operations before service qualification. No unbounded linearizability proof |
| Retain lock baseline; defer optimistic/public selection | B5/M6 with Decision0023 and FORMAL-001 | Real workload must justify checked-phase retry/inference complexity under identical completion/resource semantics; approval before shared mutation/API |
| Account caller lifetime separately from cache lifetime | B5/B7/B9, actual runtime/host closure | Cold initialization plus per-session quiescence plus caller-exit accounting; test growth over repeated sessions. Reopen on growing residuals or unexplained payload retention |
| Keep immutable snapshot/owner alternatives for distinct benefits | B5/B3/B6, real retained-reader or isolated-owner consumer | Slow retained readers, state size/write mix, queue saturation, abandoned reply and cancellation/commit policy; measure bytes and successful work, not enqueue count |
| Do remaining B5 composition/failure review | PROCESS-018 B5; memory/access sources and existing admitted source witnesses | Queue/cancel/cleanup, cycles/weak links/regions, forbidden transfers, logical deadlock/progress and target limits must be reconciled before B5 closure; current cache success does not close them |

At that checkpoint, resource/cancellation and storage-composition evidence,
including the admitted source boundary, remained next. C3 was 4/10; the final
synthesis below records the subsequent review and updated count.

[Checkpoint validation](versioned-cache-validation.txt) records the exact sample
matrix, summary-table reconciliation, source bindings, final-source test replay,
coverage/schema checks and documentation-freshness controls. These establish
record consistency, not research completeness or production qualification.

## B5 transfer, failure and composition follow-through — preregistered 2026-09-29

This continues the same finite review, not the full future runtime portfolio.
Consumer: ownership of compiler-service work and phase-lifetime graph data.
No ANVL concurrency, collector, lifetime syntax or cancellation rule is selected.

Additional selected primary evidence:

- [Rust SyncSender](https://doc.rust-lang.org/std/sync/mpsc/struct.SyncSender.html),
  send/try_send: buffered acceptance is not consumption; full/disconnected errors
  preserve the rejected value. Pin installed behavior with the native witnesses.
- [kotlinx.coroutines 1.11.0 suspendCancellableCoroutine](https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines/suspend-cancellable-coroutine.html),
  prompt cancellation/resource-return/interceptor sections: cancellation can win
  after a resource is produced but before caller delivery. Cleanup must cover that
  interval; custom interceptors can change the documented guarantee. No Kotlin run.
- [Rust Rc](https://doc.rust-lang.org/std/rc/index.html), ownership/weak/cycle sections:
  weak links do not keep payloads alive; strong cycles do. Rc cannot cross threads.
  [forget](https://doc.rust-lang.org/std/mem/fn.forget.html) documents that memory
  safety does not promise destructors always run. These are different guarantees.
- [typed-arena 2.0.2](https://docs.rs/typed-arena/2.0.2/typed_arena/), lifetime/cycle
  sections: one arena lifetime permits cycles but forbids individual reclamation.
  This library is not installed or benchmarked; a plain Vec-owned graph is the
  deliberately narrower phase-lifetime control.
- Reuse the earlier pinned Rust channel implementation, Mutex poison inspection,
  B6 cleanup evidence and C1 actor/managed/array/immutable-core sources. The
  separately requested Tokio 1.53.1 Permit page returned an internal access error;
  do not claim its implementation was read. Rolling Rust docs display 1.98.1,
  whereas all new execution uses installed rustc 1.96.0.

### Frozen witnesses, oracles and stop rules

Use one stdlib-only Rust fixture, no unsafe code, installs or runtime changes.
Write literal-oracle tests against stubs first. Native observations, not duplicate
implementations of the tested operation, supply the following discriminators:

1. Capacity-one queue, two producers sending IDs (producer,sequence) 0/1 each:
   receive exactly four unique IDs, per-producer sequence 0,1, then normal close;
   no global producer ordering required. Every payload is dropped once.
2. Full queue returns the rejected payload; dropping it, receiving/dropping the
   accepted payload, then disconnected send must yield drop counts 0,1,2,2,3.
3. Receiver abandonment after buffered acceptance drops the one queued payload;
   successful enqueue did not promise a completed operation.
4. Resource-acquired worker with an explicit checkpoint: cancellation wins before
   commit, so zero effects and one drop; the child is joined. A bounded worker
   that deliberately ignores the same request instead commits one effect.
5. Commit precedes caller cancellation/abandoned acknowledgement: one effect
   remains, one payload drops, acknowledgement delivery fails. No rollback claim.
6. Opposite lock acquisition, synchronized by barriers and using try_lock rather
   than hanging: both second acquisitions are WouldBlock while first locks remain
   held. This witnesses the circular-wait ingredients, not a deadlock-freedom proof.
7. Panic after updating one of a locked pair's fields leaves (1,0) and a poisoned
   lock; releasing a guard does not repair the invariant.
8. A two-node strong-Rc cycle survives dropping external roots; explicitly break
   its edge after observing retention so the fixture releases both payloads.
   A strong-forward/weak-back graph releases both without that repair.
9. A Vec-owned two-node indexed cycle has the same literal one-hop answers and
   drops both at owner exit. Integer indices are not lifetime capabilities;
   this witness is not a general Region implementation or a tracing collector.
10. Compare a private runtime-state resource handle with consuming Pending /
    Committed handle types. Both permit cancel-before-commit and commit-once.
    The runtime form must reject repeated commit and cancel-after-commit.
    Invalid typed clients must fail specifically for use-after-move or missing
    cancel method. This checks protocol shape, not asynchronous cancellation.

Separate compile controls: Rc hidden in a generic wrapper must not transfer to
a thread; a reference into a local Vec must not escape. Require E0277 and E0515,
respectively, plus the E0382/E0599 typed-client failures. Ordinary valid clients
must compile/run. These are host checks, not ANVL diagnostic evidence.

Two signature-preserving faults: duplicate one delivered ID; omit one worker's
resource drop using a bounded safe forget. Unchanged literal tests must fail in
the intended cases while unrelated checks pass. No unbounded leak or native
external resource: each object is a synthetic counted payload in the test process.

Maximum four simultaneous threads including the main thread, four queue items,
two graph nodes, and one partial-update panic. No sleeps, polling or stochastic
schedule selection; barrier/channel checkpoints fix only relevant ordering.
Compile deadline 60s; each test/fault execution 20s; output postcapture 128 KiB.
Record logical observations and compiler diagnostics, not timing/RSS/scheduler
rankings. Stop after one diagnosis/repair/retest if an implementation mismatch
occurs; retain the failure. Unexpected continued failures stop the affected slice.

Replay selected existing ANVL ownership/access/source tests only after reading
their assertions. Checker acceptance, source-to-interpreter execution and internal
IR cleanup are different evidence levels. Existing B6 drop tests need not rerun.
Finally reconcile every B5 question into the current batch's disposition table;
unrun queue/aggregation scaling, weak-memory, GC, formal and source-runtime cells
retain real consumer/approval prerequisites, not invented passing results.

## B5 synthesis and prioritized development handoff — 2026-09-29

**Finite B5 research/handoff review complete.** This closes the questions selected
for this campaign, not the later concurrency portfolio, memory-family
implementation or stable ANVL promotion. Earlier "B5 remains open" sections record
the cache-only checkpoint; this section supersedes that checkpoint's status.

### Executed transfer/composition evidence

[The fixture](ownership-boundaries.rs) and [complete transcript](ownership-boundaries-results.txt)
retain 13 failed stub tests, 13 passing implemented tests, two behavioral faults,
one valid typed client, four invalid clients and eight selected ANVL replays.
Transcript SHA256 `94c6a2c12a08215cde5046545e4913172105342fd88cb68b4cdf1e424cc2a302`;
source `3c787ecc21c76fa3e632e8a2a16d3b9dfac6476e38ceb16665ce33be9c26daaf`.
No unexpected execution failure, repair cycle, timeout or discarded observation.

The capacity-one queue delivered all four unique IDs in per-producer order.
Duplicate delivery failed the literal multiset/order oracle; the other twelve
tests passed. Full/disconnected sends preserved ownership until the rejected
value was dropped. Abandoning the receiver released the accepted queued payload,
but did not execute any work. These are stdlib boundary observations, not a
new queue implementation or end-to-end delivery guarantee.

At the acquired-resource checkpoint, cooperative cancellation produced zero
effects and one drop; the deliberately uncooperative but bounded worker produced
one effect and one drop before join. After commit, abandoning the acknowledgement
still left one effect. The omitted-cleanup fault failed both worker cases while
eleven other tests passed. Counted synthetic payloads are not OS handles; an
atomic effect count is not a durable external transaction.

Both opposing second-lock attempts returned WouldBlock while their first guards
remained held. This is a controlled circular-wait witness, not an actual hung
process or proof of deadlock freedom. The deliberate worker panic left the locked
pair at (1,0), with poisoning reported: unlock did not restore the invariant.
Consequently static race safety, protocol completion and invariant preservation
need separate evidence.

The strong-Rc cycle retained both payloads after external roots disappeared;
explicitly breaking one edge allowed both drops. The weak-back graph and indexed
phase owner each returned literal one-hop values [2,1] and dropped two payloads.
They are not interchangeable contracts: a weak target can disappear, and the
phase owner retains the entire group until its declared end. We measured drop
events here, not allocator retention, RSS, collector pauses or graph throughput.
The earlier cache slice separately measured allocation and retained readers.
The typed-arena source link also failed on a direct/link retry; only its documented
API/lifetime mechanism, not its implementation, contributes to this review.

For P08, both runtime-state and consuming typed handles supported the valid
commit/cancel paths. The runtime form rejected four invalid terminal transitions;
typed clients instead rejected reuse (E0382) and cancel-after-commit (E0599).
A generic wrapper did not hide non-Send Rc (E0277), and a reference into a local
Vec could not escape (E0515). These host checks establish narrow API properties.
Types do not settle a remote worker's current state, a lost reply, a crash, stale
generation or concurrent cancellation. Runtime receipts/epochs still matter.
No annotation-productivity, compile-cost or complete session-type result follows.

### Current ANVL boundary, not inferred feature parity

The six replayed checker tests cover explicit take/reuse, structural Copy through
aliases/generics, read/inout overlap and projection disjointness, affine escape,
and recursive inline storage versus Box indirection. The latter has nine
diagnostic cases and eight accepted declaration cases; acceptance is type/layout
evidence, not graph execution.

Two replayed source tests run reference and SSA interpreters at W32 and W64:
indexed writes preserve literal results across bounds/RHS failures, and nested
panic preserves already completed mutations and the original panic site. They
check complete observations and no unexpected host/allocation events. ANVL does
not promise automatic transaction rollback merely because a later operation fails.

Inspection of [the lowerer](../../crates/anvl-elaborate/src/lib.rs) confirms its
signature filter still requires its bounded supported-copy subset and admitted
parameter modes, with only panic effects; Box-valued executable signatures do not
follow from checker acceptance. Existing nominal-identity tests can carry Box
declaration/admission metadata while executing a primitive-returning main.
This review does not demote that useful metadata support or promote it into
general source allocation, retained borrowing, Shared/Region/Graph/Raw, async or
actors. B6's internal cleanup/allocation replays are reused with their original
IR and completion limits; service cancellation is not source cancellation.

### Composition conclusions and contrary cases

The following are review dispositions, not new runtime semantics.

| Mechanism / useful case | What can go wrong or conflict | Conclusion and existing route |
| --- | --- | --- |
| Affine ownership and nonescaping access | Retained callbacks/views, shared identity and cyclic graphs exceed a simple ownership tree; accepted checker facts do not imply source lowering | Retain Decision 0023 baseline. B3/B4/B5 qualify real callbacks and owned-handle alternatives before first-class borrowing |
| Phase lifetime / Region | Bulk retention outlives an individual node; cross-region edge or unbranded index may outlive/refer to a different owner; external cleanup is separate | Vec witness supports only phase ownership. B5/B7 must validate lifetime/allocator identity and escape rules before a Region API |
| RC/shared snapshots | Cycles survive; weak links may fail; slow readers retain versions; non-atomic RC cannot cross isolation | Reuse bounded lifetime observations and the cache costs. B5/B10 require cycle/weak/publication and target rules; no automatic RC default |
| Managed graph | Can represent arbitrary reachable cycles, but needs roots/barriers, pinning, quotas, pause and finalization policy; a core immutable theorem excludes some mutable states | Keep a distinct Application/Script candidate under Decision 0023; no collector measured or selected. B5/B7/B10 consumer must justify runtime closure |
| Ownership transfer / actors | Accepted payload, consumed payload, committed effect and reply differ; backpressure can impede needed control work | Real native witnesses strengthen C1 actor histories. B5/B6/B7 require queue/effect/receipt policy and control progress before source task API |
| Typestate/session-style API | Local consumed handles prevent some illegal sequences, not distributed state agreement, retry deduplication or cancellation races | Prefer ordinary variants/consuming library handles when sufficient; B4/B5/B8 compare richer P08 APIs only on a real protocol consumer |
| Raw/FFI boundary | Safe internal ownership does not grant native permission, ensure callback completion or match allocator/thread/unwind rules | B7 owns trust/ABI/resource closure; no Raw or FFI authority granted by this review |
| Array/reactive concurrency | Parallel regrouping can alter overflow/first error; an absent stream sample is not false or a base-clock tick; logical determinism is not a deadline | Retain the array/Lustre source-derived falsifiers. B2/B5/B7/B10 freeze numeric/clock/host contracts at their actual domain consumer |

Historical lessons remain under RI-LINEAR-RESOURCES, RI-TYPESTATE,
RI-SESSION-PROTOCOLS, RI-CSP, RI-ACTORS, RI-PERSISTENT-STRUCTURES,
RI-SYNCHRONOUS-DATAFLOW and HC-SUPERVISION-MICROREBOOT. The
[managed](managed-screening.md), [actor](actor-host-screening.md),
[evaluation](evaluation-abstraction-screening.md), [array](array-screening.md)
and [reactive](declarative-screening.md) dossiers supply the scoped original
sources and contrary examples. These are related ideas, not independent
implementations to add once per language.

Our improvement hypothesis remains an explicit, machine-readable ownership/
completion/obligation view layered over ordinary library mechanisms. Agents could
use that view to propose repairs, but stale views must reject and suggestions
cannot grant authority. The cache's optimistic challenger did not earn a general
speed recommendation; the typed-handle witness showed only narrow static
prevention. A checked phase system must outperform that simpler combination on
a real repair/annotation task before adding language concepts. This is a
falsifiable synthesis, not a claim of novelty or measured AI benefit.

### Dependency-ordered development disposition

| Priority / disposition | Owner and prerequisite / latest safe point | Acceptance probe | Approval / reopen trigger |
| --- | --- | --- | --- |
| Now: retain profile-neutral ownership; no Decision 0023 reopen (F19/F21) | B1/B5, current accepted source/checker contract | Preserve take/escape/projection diagnostics and W32/W64 completed-mutation observations; source allocation needs its own vertical witness | No new semantics. Reopen on required safe program that owned handles/projections cannot express or a measured boundary defect |
| Current consumer: reuse explicit acceptance/commit/receipt distinction (F20/F25/F26) | B5/B6/B8, existing compiler-service protocol, not source async | Duplicate/lost item, full/closed queue, failed owner, stale generation, commit with lost reply and bounded retained cancellation; preserve deterministic rejection | Any stronger cancellation/durable exactly-once promise needs approval. Reopen on missing accepted work or undocumented uncertain outcome |
| Next real task API: compare structured ownership and ordinary runtime state against P08 handles | B3/B4/B5/B8, admitted task/transfer consumer and declared terminal policy; before public API freeze | Cancel at acquisition/delivery/commit, repeat terminal calls, abandoned receiver, joined completion; identical literal histories plus frozen repair tasks | Public typestate/session/suspension semantics need approval. Retain runtime-state fallback; reopen on demonstrated prevention/repair gain |
| Memory-family consumer: implement only the necessary explicit family | B5/B7/B10, phase graph or long-lived graph application and target/runtime budget; before storage layout freeze | Same graph answers and ownership contract; repeated sessions, cycles, weak links, escape/allocator mismatch, allocation failure, peak/quiescent/RSS and reclamation work | Region/Shared/Graph/Raw remain unimplemented and gated. Reopen on expressiveness failure, retained growth or unacceptable phase/collector cost |
| Shared-state consumer: retain lock baseline; keep snapshot/owner alternatives | B5/M6, cache workload plus independent completed/pending-history contract and FORMAL-001 | More forced checked-phase overlap, slow retained readers, owner failure, queue capacity bytes, equal useful work; cold and initialized caller profiles separately | Public sharing and happens-before require approval. No general winner; activate atomics only after a demonstrated bottleneck and suitable weak-memory checks. C5 clarification: reopen on that bottleneck, a changed history contract or retained-reader growth |
| Parallel aggregate/reactive consumer: preserve ordered observations | B2/B5/B7/B10, explicit application requirement, numeric/clock/reset policy and actual target | Sequential versus structured tasks versus checked publication on exact sum/overflow/first-error/cancel traces; joined children, task/payload limits; reactive absence/reset oracle and hardware timing separately | No relaxed arithmetic, reactive syntax or deadline promise approved. Local simulation is feasible before hardware; hardware absence must not postpone functional tests once the domain consumer activates. C5 clarification: reopen for a named aggregate/reactive application or an order/clock/reset defect |
| Foreign resource consumer: keep acquisition-to-release responsibility explicit | B5/B6/B7, real resource/FFI callback contract | Transfer before delivery, late callback, body plus cleanup failure, forced exit, foreign thread/unwind and external release observation | Synthetic drops do not certify real release. Reopen for an embedder or a mismatched lifecycle; explicit API/authority gate |
| Before shared production promotion: qualify composition, not isolated models | B5/B10 with FORMAL-001 and Decision 0037 scope, admitted facility and supported targets | Source/SSA/backend correspondence, model-visible synchronization, ordering/reclamation litmus, weak hardware, starvation/deadlock conditions and production mapping | No all-target/soundness claim from x86 witnesses or the 877-transition model. New proof/tools/targets keep their gates. C5 clarification: reopen before shared production promotion, or on changed synchronization/reclamation/target assumptions |

The current service/cache questions received local executable evidence now.
A production scheduler, cancelable parallel reduction, reactive domain pack and
general managed graph have no admitted source contract in this slice; their
consumer-specific implementations/performance remain explicitly unrun rather
than labelled completed. Their functional trials need not wait for unavailable
hardware after activation. This is finite review closure with actionable gates,
not permission to defer the current B8 finite-query comparison.

[Validation](ownership-boundaries-validation.txt) binds the observations, current
source and document coverage. C3 is now 5/10 (B2/B3/B4/B5/B6). B7 host boundaries
is next; B1 accepted-contract review, B8/B9/B10 and final C5 reconciliation remain.
