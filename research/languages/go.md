# Go

Catalogued 2026-09-29 from earlier inventory/routing work. Deepened 2026-09-29:
pipeline lifetime, synchronization and runtime resource accounting.
F09/F12/F18/F19/F20/F25/F26/F32; B3/B4/B5/B8/B9/B10. Selected questions only.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Primary evidence and contrary limits

The official [pipeline/cancellation article](https://go.dev/blog/pipelines),
dated 2014-03-13, gives a concrete early-consumer-exit failure: blocked senders
retain goroutines and reachable data. Enlarging a buffer based on the current
input is brittle; upstream work needs a termination path. This is historical
design/example evidence, not a review of today's entire context/library surface
or a measured ANVL throughput benefit.

The [memory model](https://go.dev/ref/mem), rolling page with a 2022-06-06
version heading, specifies sequentially consistent behavior for race-free
programs and explicit synchronization requirements. Go does not statically rule
out every race. Its restrictions on racy executions are not permission to rely
on an accidental successful run. This screening inspected the introduction,
synchronization and incorrect-synchronization sections, not compiler correctness.

The [GC guide](https://go.dev/doc/gc-guide) explicitly scopes its implementation
account to the standard toolchain and describes Go 1.19-era behavior. A runtime
memory target can be exceeded to avoid collector thrashing; non-runtime memory
needs separate accounting. Its cost model illustrates a memory/CPU tradeoff, not
current release performance or a hard process limit. The language's automatic
storage management does not prescribe that precise collector. No GC policy is
selected for ANVL by these observations.

Strength: small, explicit pipeline/synchronization conventions and configurable
runtime tradeoffs. Contrary evidence: abandoned work, retention and racy programs
are still possible; API simplicity does not eliminate lifecycle design. Historical
hardware/adoption causes and a current collector implementation audit remain
unknown here. Earlier [agent pilot](../../experiments/agent-workflow-closure-001/pilot-results.json)
results retain their actual dated scope, not proof of Go-like usability.

## Overlap, hypothesis and development route

[Kotlin](kotlin.md), [Java](java.md), [Swift](swift.md) and [Erlang](erlang.md)
offer related task/ownership questions with different completion policies.
Our hypothesis: a small structured library API with explicit accepted-work and
termination contracts can reduce forgotten cleanup without adding a large
mandatory source feature. Compare sequential ownership, explicit channel/cancel
code and a scope-bound checked wrapper; do not compare different delivery promises.

The [shared dossier](../../experiments/process-018/managed-screening.md) and
[existing concurrency plan](../../experiments/memory-model-001/concurrency-comparison-plan.md)
own full-queue, early-exit, acknowledged-work, completion and memory tests.
Measure total repair effort, retained tasks/data, throughput and latency only
after the same history oracle passes. Count the wrapper/checker and runtime cost.

**Reuse API/lifecycle lessons; compare library-first structured composition;
defer a new scheduler or collector.** PROCESS-018 owns screening; B3/B4/B8 own
API/diagnostic use before callable freeze, B5 owns the real concurrency consumer
before shared/runtime freeze, B9/B10 bind reproducible build/runtime measurements.
No Go command was returned by this Windows PATH query; no Go execution/install.
Current Rust/ANVL witness work can proceed without a Go installation when the
batch selects a meaningful probe. New semantics/dependencies need approval.
Reopen on a concrete consumer, leaked acknowledged work or measured resource cost.
AI may synthesize an adapter, not supply missing cancellation/authority semantics.

## B3 follow-through — 2026-09-29

The [shared callable review](../../experiments/process-018/callable-screening.md#b3-research-synthesis-and-review-disposition--2026-09-29)
now includes Go's 2024 range-functions design account, the iter package's explicit
stop/concurrency contract and selected rolling Pull implementation. Coroutine
switching and panic/completion state make adaptation costs an explicit question;
they are not required for every synchronous push callback. No Go execution or
universal cost claim follows. Three Rust host control alternatives passed the
frozen pipeline contract and 120 measurements; source/runtime versions remain
separate. Reuse lifecycle/API lessons in B3/B5/B6, with actual source support and
resource/cancellation tests before an ANVL iterator/runtime commitment.

## B7 follow-through — 2026-09-29

[The host-boundary review](../../experiments/process-018/host-boundary-review.md)
adds the official cgo pointer/pinning/retention and checking constraints.
Managed storage does not make retained foreign pointers safe automatically;
incorrect escape promises can invalidate the interface. No Go execution or
collector benchmark occurred. Reuse the explicit lifetime/context contract lesson
under B5/B7, not Go's restrictions wholesale. The owned-codec experiment and
current host replays distinguish validated representation from permission;
actual foreign callbacks, allocator pairing and native targets remain consumer gates.

## 2026-10-12 check

No statement above is wrong, but one needs context: the GC guide still says it
describes the collector as of Go 1.19, while [Go 1.26](https://go.dev/doc/go1.26)
made the Green Tea collector the default. Treat the guide's cost model as
historical for current releases. The current release is go1.27.2 (2026-10-08,
[release history](https://go.dev/doc/devel/release)). [Go 1.27](https://go.dev/doc/go1.27)
adds generic methods; interface methods still cannot declare type parameters,
so a generic method never satisfies an interface. Go 1.26 added
`errors.AsType`. No Go was executed.
