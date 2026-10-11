# SSA immutable storage and cached accounting

Date: 2026-09-06. Owner requested fixing the measured indexed-write overhead.
This is an interpreter-private optimization, not a source/SSA schema change.

## Cause and chosen fix

Tracing the implementation identified two avoidable mechanisms: SSA edges cloned
owned RuntimeValues, and every interpreter step rebuilt temporary lists and
rescanned all stored values for target/size validation. Consequently the original
allocation traffic was not exclusively the element-store operation itself.

Stored language values now use immutable `Rc<RuntimeValue>` with cached shape and
target-width validity. Cloning a machine value shares storage; it cannot mutate a
snapshot. Operations requesting owned values still clone them before modification.
Logical limit checking visits cached facts without constructing temporary result
lists, counts every SSA binding separately, retains checked counter additions and
the original depth/elements/bytes limit precedence. No checks were removed.

The [Rust Rc documentation](https://doc.rust-lang.org/std/rc/index.html), reviewed
2026-09-06, supports shared immutable ownership with non-atomic reference counts.
This choice is restricted to the single-threaded interpreter's private frames;
no source-level reference counting, language memory policy, concurrency restriction,
unsafe code, third-party dependency or public runtime layout was introduced.
There is no interior mutability or reference cycle in this wrapper.

This smaller intervention was selected before introducing address/store operations
or last-use destructive reuse, which need additional alias/liveness reasoning.
It adds an Rc allocation and cached metadata when a value is created, but removes
repeated validation work and edge copies. Existing immutable facts make caching
safe without invalidation. Call-boundary and owned-operation copies remain.

## Tests and experiment

- The deterministic allocation gate was run against the original baseline before
  implementation and failed as intended (tool receipt `515d8e`): 534,570,108 bytes
  exceeded the proposed 25%-of-baseline ceiling. No timing threshold was used.
- 272 tests pass on Windows and Ubuntu across type/elaboration/runtime/SSA/Wasm.
  New controls retain three distinct array versions and check shared storage's
  exact cached shape/target-width flags. Existing resource-limit, panic, copyback,
  forged-SSA and adversarial tests remain unchanged and passing. Lint passes.
- The original benchmark source is unchanged (SHA-256
  `3ef0d3643a06b7977d037013d5ae7fdfb955233435956d9cd5e4ca4b328c68fa`).
  Same release compiler/host, W64 matrix, warmup, seven samples/cell and complete
  observation comparison; OS runs were sequential after compilation/tests.
- All 336 optimized samples match expected observations. The allocation gate
  passes on both OSs: at least 75% less traffic in large repeated SSA-write cases,
  with no cell exceeding 110% of its baseline allocation traffic.

## Before/after: 4096 elements and 64 writes

| SSA case | Baseline requested MiB | Optimized requested MiB | Allocation calls before → after | Peak extra requested MiB before → after |
| --- | ---: | ---: | ---: | ---: |
| No snapshots | 509.81 | 58.75 | 83,166 → 8,928 | 3.38 → 2.63 |
| Four snapshots | 1,047.41 | 60.31 | 109,004 → 9,092 | 6.39 → 2.63 |

Allocation traffic reductions are approximately 88.5% and 94.2%; these counts agree
across both OSs. Retained output heap remains 393,312 requested bytes, unchanged.
Instrumented median timings (ms): Windows 91.567 → 59.250 without snapshots,
397.153 → 34.342 with four; Ubuntu 111.968 → 9.705 without, 271.374 → 9.305 with four.
Desktop scheduling/thermal noise and allocation-counter overhead remain important;
do not turn these medians into a universal speedup or an OS ranking. Every raw
sample and range is retained in the [optimized summary](index-storage-measurements.json),
[Windows CSV](index-storage-windows.csv) and [Ubuntu CSV](index-storage-ubuntu.csv).
The original baseline files were not overwritten.

## Boundaries and next work

This fixes the measured repeated validation allocations and unnecessary edge deep
copies; it does not eliminate buffer copies on writes, entry-inout commits, or
owned results. The reference path still allocates materially less. A later
profile-driven last-use reuse or checked address/store experiment remains possible,
but the current improvement does not require that larger redesign.
The allocation regression gate should accompany relevant interpreter changes.
Metrics are requested Rust heap traffic/live bytes, not RSS, native execution,
ANVL semantic allocation events, or a production streaming qualification.
LOG-002 records/text/application witnesses and full integration remain open.

Subsequent work: [compact-byte storage](index-compact-results.md) removes the
per-commit deep copy and reduces byte-buffer write traffic further. This report
and its baseline files are retained as the historical first optimization result.
