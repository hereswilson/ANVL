# Vx research and consumer checks

Added 2026-10-05 at owner request. This is a **partial documentary screening**,
not a compiler audit, executed benchmark or hardware qualification. The
[source record](../language-matrix/records/vx.json) owns inspected passages and
limits; the [exact questions](../language-matrix/details/vx.json) classify ten
subfeatures on 2026-10-05 (91 after the 2026-10-12 check) and leave the rest
unreviewed. See the [generated profile](../language-matrix/profiles/vx.md).
No ANVL support, accepted semantics or LOG-005 prerequisite changes.

## Findings and limits

Vx makes memory placement and execution location explicit in its language model.
Its [overview](https://vxlang.org/) describes machine files, transfer checks and
a data-oriented parallel frontend. These suggest alternatives for ANVL's later
accelerator and compiler work, not a reason to adopt Vx's full architecture.

The [memory-algebra analysis](https://github.com/vx-lang/Vx/blob/main/docs/memory_algebra.md)
is especially useful counterevidence: sections 1-6 separate hardware capability,
the lowering actually selected and resulting traffic/cost. A reported model
failure arose from assuming an operation the tested implementation did not emit.
Startup latency and contention remain limitations of the described model.
Admission against declared capacity is not proof of physical allocation success.

The [README](https://github.com/vx-lang/Vx) labels an early research compiler and
lists sequential `spawn on`, unfinished cleanup and control-flow work. Its
[roadmap](https://github.com/vx-lang/Vx/blob/main/ROADMAP.md) disagrees with the
README on some status entries. Treat these as dated author claims; resolve a
specific discrepancy against pinned code before building a comparison around it.
No source audit or measured speedup was performed here.

## Existing owners and proposed checks

These are unrun additions to existing comparison scopes, not new workstreams.

| Activation and existing owner | Alternative and independent check | Cost and stopping rule |
| --- | --- | --- |
| B8/B10, next measured frontend bottleneck | Current compiler layout versus flat arena/index storage and optional parallel phases. Require equivalent diagnostics/semantics and deterministic outputs across worker counts, fresh processes and input order; inject a stale/wrong symbol mapping. | Measure cold and repeated compilation time, peak memory, allocations and bookkeeping. Include serial control. Stop if total cost is not worthwhile or semantics change; flattening alone is not a performance result. |
| B2/B5/B6/B7, next concrete placement or accelerator consumer | Ordinary CPU storage/explicit host APIs versus checked residency and declared transfer paths. Independent literal transfer histories reject inaccessible reads, missing paths, wrong capacity and omitted synchronization. | Measure checker cost, annotation/repair burden, transfer latency and total workload time. Runtime failure and device-loss checks remain necessary; hardware-free models do not qualify devices. |
| B6/B7/B10, next cost-model or lowering claim | Keep capability, emitted operations, derived traffic and measured costs separate. Deliberately substitute a lowering or stale machine description; verify that claims fail or become explicitly unqualified. | Include startup latency, contention, allocation overhead and model error where relevant. Reject unsupported assumptions; do not silently recalibrate a failed frozen prediction. |

Reuse the [feature audit](../feature-design-evidence-audit-2026.md),
[concurrency plan](../../experiments/memory-model-001/concurrency-comparison-plan.md)
and [application feedback path](../../experiments/process-018/ecosystem-validation-path.md).
Each activated owner freezes its contract, toolchain, oracle, controls and budget.
Reopen only for a changed relevant contract, real consumer or measured bottleneck.

## Watch and disposition

Include Vx in the [shared language watch](watch.md). Watch official changes to
placement/transfer semantics, cleanup/concurrency, frontend layout/determinism,
machine models and backend qualification. The present disposition is **retain as
a comparator; defer implementation changes until an existing consumer needs them**.
Neither hardware-for-AI positioning nor structured diagnostics establish an
AI-authoring advantage. Frozen checkpoint 021 retains its original scope.

## 2026-10-12 check

Re-read the overview, README, memory-algebra analysis and roadmap, and read the
Vx Book (tour, control flow, ownership, generics, comptime, contracts,
unsafe/FFI, topologies, standard library reference, compiler and editor pages,
print view) plus the releases page. No execution. The record stays a **partial
review**: Vx is a v0.0.x research compiler without a specification, and its
README, book and roadmap still disagree.

- Corrections: counted `for` loops, tensors as multidimensional arrays and
  moves are now `language` (half-open ranges, shape-typed `Tensor`, E4001 are
  documented in the book); JIT/native output are `tooling`, split from the
  accelerator/cross-target group, which stays partial.
- Version: the raw main README shows a v0.0.3 badge; the releases page lists
  v0.0.2 (2449328, 21 Sep) as latest; the install chapter uses v0.0.3 as a pin
  example. A GitHub-rendered README read the same day showed different wording
  (v0.0.1, "There is no `while` loop") and could not be re-fetched (HTTP 429).
- Conflicts kept explicit: the book documents `while` and `impl Drop`, while the
  README lists `while` loops and RAII destructors as in development; the roadmap
  leaves autodiff unchecked although the book documents Enzyme-based `grad`;
  the roadmap calls traits "purely static dispatch" while the generics chapter
  allows opt-in dynamic dispatch without showing syntax.
- New facts used: requires/ensures and loop invariants are proved per function
  with z3 (E8xxx); there is no garbage collector or package manager; `spawn on`
  has no Future or `await`; v0.0.2 adds `macro_rules` in item position.
- Still undocumented (record unknown): implementation inheritance (F14; the
  stdlib reference says there are no supertraits yet), concurrency primitives (F26), recovery
  (F27), reflection (F29) and agent-facing contracts (F34).
