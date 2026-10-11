# Developer-alpha resource and evidence research

Date: 2026-09-29. Scope: the three blockers in the
[source checkpoint](alpha-checkpoint.json). This is a research and implementation
handoff, not a runtime change, new limit, completed performance experiment or
alpha qualification. LOG-003 remains in progress; its [plan](plan.md) owns the
delivery sequence. No new tracker or dependency is needed.

## Conclusion

The current direction is supported, but it comprises three different repairs:

1. Make repeated validation cheaper without changing its answers, evaluation
   order or logical charges.
2. Qualify explicit, engine-specific resource profiles against real workloads
   and physical measurements. Faster validation alone cannot make the current
   cumulative reference budget sufficient.
3. Reconcile changed-input evidence after fresh checks. Preserve historical
   campaigns; do not make a stale binding pass by merely replacing its hash.

Primary-source precedent supports these principles, not an ANVL performance
winner or particular numerical limits. The experiments below must decide those.

## What our implementation and evidence establish

| Issue | Local evidence | What remains unknown |
| --- | --- | --- |
| Logical budget exhaustion | Reference `charge_shape` cumulatively counts evaluated values. The 32-byte ASCII span in the real 65536-byte array requires 2164500 value elements, above the default 1000000. SSA instead checks logical live values, including suspended frames; its count is not directly comparable. | Appropriate full-application profiles, including parsing, grouping, output and host costs. Neither counter is physical memory. |
| Repeated metadata work | The reference pure-index `read_local` path avoids cloning the array but still traverses it for target validity and shape on each read. SSA `StoredValue` already stores shape and W32/W64 validity with immutable data and constructs new metadata after an array update. | How much total execution time these traversals consume, and whether metadata reuse wins after maintenance, allocation and small-workload costs. |
| Stale integration evidence | The Core SSA checker compares recorded production fingerprints to current files and stops at `crates/anvl-ssa/src/lib.rs`. Its results already contain dated successor revalidations that distinguish current bindings from historical campaigns. | Which further receipts or actual failures emerge after this first fail-fast check is reconciled. A stale fingerprint alone demonstrates neither a semantic regression nor current correctness. |

Inspected code: [reference runtime](../../crates/anvl-runtime/src/lib.rs)
(`checked_shape`, `runtime_value_matches_target`, `charge_shape`, `read_local`),
[SSA interpreter](../../crates/anvl-ssa/src/interpreter.rs) (`StoredValue`,
`array_update`, `live_value_limit`), [SSA checker](../core-ssa-001/check.ps1) and
[SSA results](../core-ssa-001/results.json). The earlier
[indexed-read measurement](index-read-results.md) and
[B2 budget comparison](../process-018/representation-contract-screening.md)
are prior evidence, not new runs in this research pass.

The partial full-line experiment completed W32 reference at 4298702868 cumulative
elements and 4849686 transitions under its frozen experimental cap. The reported
145.765625 CPU seconds cover the combined process, including repeated cells;
they are not a single-scan or per-engine time. Its working-set snapshot is not
peak memory. The revised slow harness has not been rerun. Do not use these
numbers as a qualified throughput, RSS or whole-alpha claim.

## Primary research and transfer limits

Sources reviewed on 2026-09-29. Rolling documentation describes prior art, not
ANVL's pinned dependencies or approval to adopt a foreign implementation.

| Primary source | Finding | Application and limit |
| --- | --- | --- |
| [Wasmtime execution interruption](https://docs.wasmtime.dev/api/wasmtime/struct.Config.html#execution-in-wasm-can-be-interrupted) | Deterministic fuel and lower-overhead epoch interruption serve different purposes. Neither interrupts a blocked host call. | Keep logical work and wall-time containment separate. LOG-004 must cover blocked I/O and large operations; increasing an interpreter counter is not an OS deadline. Reviewed rolling 50.0.0-dev documentation, not a selected API upgrade. |
| [Wasmtime ResourceLimiter](https://docs.wasmtime.dev/api/wasmtime/trait.ResourceLimiter.html) | Instance resource limits do not cover all engine or embedder allocations; CPU limiting is separate. | Measure admission, metadata, output and host memory as well as guest values. A logical value-byte ceiling is not a whole-process memory cap. |
| [Python PEP 659](https://peps.python.org/pep-0659/) | Specialized operations use guarded cached information with fallback when assumptions fail. | Reuse only information whose validity is established. This historical Python 3.11 design does not justify an adaptive VM, JIT or a claimed ANVL speedup. |
| [LLVM analysis invalidation](https://llvm.org/docs/NewPassManager.html#using-analyses) | Repeated outer analysis from inner work can cause quadratic cost. Cached analyses require preservation, update or invalidation; deleted objects and address-keyed caches need care. | Prefer metadata owned by the exact value version, with explicit replacement/invalidation, over a global address cache. This analogy is not a proof that every ANVL mutation path is covered. |
| [EIP-1884](https://eips.ethereum.org/EIPS/eip-1884) | Metered operation costs were revised when actual resource use diverged; repricing also affected programs relying on fixed costs. | Preserving today's accounting is the safe optimization baseline, not a promise never to improve it. A later metering change needs measurements, compatibility analysis and governed approval, not Ethereum's particular gas formula. |
| [Google Benchmark guide](https://google.github.io/benchmark/user_guide.html) | Warmup, repetitions, timing boundaries and CPU versus real time affect interpretation. | Use repeated controlled measurements and separate instrumented allocation runs from timing. Reuse existing Rust harnesses; no Google Benchmark dependency is needed. |
| [SLSA 1.2 artifact verification](https://slsa.dev/spec/v1.2/verifying-artifacts) | Verification binds provenance to the actual artifact digest and expected source, builder and parameters. | Bind current results to exact inputs and commands. Our local receipts are not signed SLSA attestations, certification or proof of program correctness. |
| [Reproducible Builds definition](https://reproducible-builds.org/docs/definition/) and [Bazel cache caveats](https://bazel.build/remote/caching#known-issues) | Reproduction depends on specified source, environment and instructions. Concurrent input edits and untracked tools can invalidate cached build assumptions. | Freeze declared inputs during qualification, record toolchain/flags/target and compare artifacts where promised. Passing tests or matching a source hash alone does not prove a reproducible build. No new build system is proposed. |

## Candidate comparison

These are alternatives for a bounded experiment, not approved production choices.

| Candidate | Best case | Cost or reason not to select blindly |
| --- | --- | --- |
| Keep current traversal | Simplest reference behavior and baseline oracle. | Repeated full-buffer work scales with buffer size times reads. Retain only if measurement shows the proposed optimization is not worthwhile. |
| Fuse target and shape scans | Potential constant-factor saving with no persistent cache. | Still scans the buffer on every read. Must retain checked arithmetic and failure precedence; insufficient if repeated traversal dominates. |
| Cache private metadata for the exact stored value version | Avoid repeated scans; SSA already supplies an internal design precedent. Cache size can follow live bindings rather than access history. | Every mutation, replacement, shadow, frame restore and copyback must maintain validity. Metadata consumes memory. A narrower binding-local implementation may be preferable to a whole storage rewrite, but requires measurement and lifecycle review. |
| Rewrite reference values around general shared storage | Could remove additional copies and centralize immutable metadata. | Much broader ownership, aliasing and cleanup changes. The earlier read-copy slice rejected this scope; do not revive it unless the narrow experiment exposes a specific need. |
| Raise an explicit profile's budget | May be legitimate for cumulative accounting even after CPU cost is fixed. | Does not remove traversal cost or enforce wall time/RSS. Requires full-workload qualification and the existing profile authority process. Do not raise defaults to hide this failure. |
| Change the logical cost model | Could make accounting more useful and better aligned with actual work. | Changes observable resource-abort behavior and existing expectations. Treat as a separate governed proposal if profiles remain impractical, not a side effect of caching. |

First recommendation: measure the current path, then compare a minimal fused
scan and value-version metadata reuse where feasible. Select the smallest
candidate that gives repeatable benefit while retaining safety and accounting.
Do not require a generic cache framework, SIMD decoder, JIT or backend switch.

[Decision 0031](../../spec/decisions/0031-explicit-executable-core-ssa.md) preserves
independent operation/control implementations. Borrow the SSA metadata design,
not its execution helpers as the reference oracle. Structural metadata cannot
replace current nominal/type admission, host grants or authority validation.

## Bounded implementation and qualification handoff

Research does not replace this future TDD and measurement work:

1. Freeze the actual working-tree inputs, toolchain, target, commands, timing
   boundaries and operational timeout before running a candidate. Reuse
   `measure_index_reads`, its allocation support and `check_read_budget.py`.
   No edits to declared inputs during a measurement or qualification run.
2. Instrument traversal calls/nodes, allocation traffic and peak requested live
   bytes separately from uninstrumented release timing. Split source/admission,
   execution and output where the harness permits; state what each interval
   includes. Measure actual process peak memory separately if claiming it.
3. Reuse the frozen 16/65536-byte, 1/32-read matrix and its gates. Add intermediate
   256/4096 sizes for scaling attribution, plus real UTF-8 spans progressing
   from short cases to a full line. Use the existing one warmup/five retained
   samples for affordable cells, alternating order; preregister any slower-cell
   exception. Do not run another long combined full-line survey by default.
   Apply the fixed timeout, terminate/reap the test process and retain partial
   output. A timeout is neither semantic disagreement nor success.
4. Before runtime edits, freeze literal outcomes and current engine-specific
   counters. Exercise valid/invalid UTF-8, invalid spans, nested aggregates,
   wrong-target values, overflow, literal/local and effectful indices. Retain
   the owned-snapshot path for effectful indices unless separately justified.
   Add failing controls for every affected metadata lifecycle: writes, index
   updates, moves/drops, shadowing, calls, frame restore, normal/panic copyback
   and cleanup. Never change expected answers simply because a candidate differs.
5. For a cache, make ownership/version validity and bounded lifetime explicit.
   Missing or invalid metadata must recompute or fail safely, not reuse stale
   facts. Preserve target/shape failure precedence, checked arithmetic,
   transitions, continuations, logical charges and complete observable effects.
   Use a stale-cache or omitted-invalidation fault plus an undercharge fault
   to show tests can reject the relevant mistakes; restore faults afterward.
6. Compare complete return/panic/resource-abort observations and effect prefixes
   across both engines and logical widths; compare counters to each engine's
   own baseline, not to one another. Retain exact and one-below budgets and the
   existing allocation/no-regression gates. Reject candidates whose gain does
   not repeat beyond noise or that violate those gates. Retain unfavorable data.
7. After selecting the internal optimization, qualify the resource profile
   separately. Cover worst-case valid/malformed full lines, retained state,
   admission/output, group bounds and streaming progression. Reference cumulative
   work and SSA live-value limits can legitimately differ; expose that rather
   than pretending equal numbers give equal safety. LOG-004 retains Decision
   0046's numerical platform limits and blocked-I/O termination obligations.
   Any changed stable profile or cost contract goes through approval first.
8. Reconcile integration against the final candidate, then continue JSON parsing,
   escapes, filtering/grouping and host delivery. Fast focused checks can run
   during development; do not repeatedly refresh all receipts for every draft.

## Evidence repair and closeout

Use the existing Core SSA successor-revalidation pattern. Review the delta from
the previous binding, identify affected producers/consumers and declared inputs,
run the required current checks on Windows and WSL, and retain commands, results
and exact subject hashes. Keep the previous binding and historical TDD, mutation
and measurement records distinguishable from new results. Only then refresh a
live binding. A mechanical hash update before replay is not evidence repair.

Rerun the aggregate afterward, retain its first failure and reconcile subsequent
affected receipts rather than assuming the SSA mismatch is the only blocker.
Reuse existing task/evidence machinery. Do not disable freshness checks, relabel
old campaigns as current or build a new provenance service for this issue.

This pass browsed primary sources and inspected code/evidence; it did not run
foreign runtimes, implement a cache, select new budgets or repeat capacity trials.
Documentation uses validation-first, not a manufactured failing behavior test.
The research narrows the next experiment; successful implementation and a fully
qualified developer alpha remain separate future outcomes.

## Research-pass validation

The corrected local-navigation check resolved 240 file links across this note,
the application plan and DESIGN, and parsed both edited JSON records. An initial
ad-hoc link check mishandled the root-level handbook's parent path; that attempt
was not accepted as validation. The corrected check uses absolute paths and
stops on errors. This checks file existence, not Markdown anchors or prose truth.

`tools/development-check.ps1` passed (71 enforced tasks), and
`tools/design-check.tests.ps1` passed its valid-state and 21 stale/invalid-state
controls. Selected runtime, SSA, kernel, kernel-test and frozen alpha-checkpoint
hashes were unchanged across this documentation pass. No new Rust test count or
full-aggregate success is claimed. The documentation snapshot is refreshed only
after reviewing these additions; it grants no semantic or profile approval.

## Executed measurement follow-up

Owner request: "Ok let's do the measurements", 2026-09-29. This executes the
application plan's measurement preregistration, not a runtime optimization or
new profile. The runtime library adds only a `cfg(test)` module to access its
existing private helpers. Production helper bodies, SSA storage, ANVL kernel
and frozen alpha checkpoint are unchanged; broad source fingerprints can still
require later requalification. No production evidence binding is refreshed.

The [Windows summary](metadata-evidence/summary-windows.json) and
[Ubuntu summary](metadata-evidence/summary-ubuntu.json) retain medians, ranges
and all cells. Their [Windows receipt](metadata-evidence/receipt-windows.json)
and [Ubuntu receipt](metadata-evidence/receipt-ubuntu.json) bind inputs, commands
and binaries, confirming unchanged inputs during each run. Raw envelopes, CSVs,
toolchains and failures are in `metadata-evidence/`. Both hosts use Rust 1.96.0,
LLVM 22.1.2 on the same Core Ultra 9 185H machine. This is not an OS ranking or
isolated-laboratory measurement.

All eight measurement processes per host completed within their individual
60-second deadlines. Each host retains 644 rows: 160 uninstrumented read timings,
80 UTF-8 timings, 320 metadata timings, four full-line cells and 80 allocation
rows. These are samples, not feature counts. Full-line cells are one cold sample
each; other timing cells have one excluded warmup and five retained samples.

### Actual interpreter execution

Full 65536-byte ASCII span, logical W64, single execution/observation sample:

| Host | Reference | SSA |
| --- | ---: | ---: |
| Windows | 33.469 s | 2.321 s |
| WSL Ubuntu | 16.722 s | 2.188 s |

W32 also completed: Windows 32.330/2.251 seconds, Ubuntu 17.504/2.307 seconds
for reference/SSA. Compilation, typed-input construction/admission and output
validation have separate timing fields. These are real ANVL UTF-8 executions
with literal `true` and no host/allocation events or inout outputs, under the
frozen experimental limits. They are not default-budget qualification, JSON
parsing, I/O or full-application throughput.

Uninstrumented 32-read workload, W64, five-sample medians in milliseconds:

| Buffer elements | Windows reference | Windows SSA | Ubuntu reference | Ubuntu SSA |
| --- | ---: | ---: | ---: | ---: |
| 16 | 0.137 | 0.149 | 0.084 | 0.103 |
| 256 | 0.192 | 0.185 | 0.135 | 0.134 |
| 4096 | 0.675 | 0.491 | 0.453 | 0.185 |
| 65536 | 20.440 | 5.761 | 12.676 | 6.573 |

This read interval includes input cloning and observation projection, not source
compilation. SSA also has size-dependent input/storage costs. Real UTF-8 W64
256-byte medians were 141.055/17.207 ms on Windows and 77.858/18.558 ms on Ubuntu,
reference/SSA. Sample ranges remain in the summaries; medians are not guarantees.

### Isolated metadata alternatives

Same immutable 65536-byte value, 32 reads per batch, W64; five-sample median
milliseconds per batch after dividing out repetitions:

| Candidate | Windows | Ubuntu |
| --- | ---: | ---: |
| Actual separate target/shape helpers on every read | 15.750 | 9.173 |
| Flat-byte fused scan on every read | 3.034 | 3.342 |
| Actual helpers once, then reuse for the batch | 0.541 | 0.261 |

Cold reuse is about 29.1x/35.1x cheaper in this repeated-read microexperiment.
For one read it is effectively a tie: Windows separate/cold 0.508/0.509 ms,
Ubuntu 0.317/0.311 ms, with overlapping ranges. Hot-reuse rows exclude construction
and largely measure loop/assertion/copy overhead; they are an optimistic bound,
not an application speedup. The fused candidate combines byte-only specialization
and removal of the traversal stack with fusion; it is not a general validator.

No candidate cache is integrated into an interpreter. Mutation, invalidation,
general aggregate handling, cache lifetime and candidate allocation overhead
remain unmeasured implementation obligations. The reported traversal visits are
derived from the known flat input, not whole-interpreter profiler attribution.
Do not divide separately timed intervals to claim a measured CPU percentage.
Actual helper cost plus buffer/read scaling supports reuse as the next experiment.

### Accounting and verification

Both hosts pass the unchanged allocation comparator against the prior optimized
baseline: full matrices, <=10% allocation growth, the original <150000000-byte
large-read ceiling and identical reference counters. Large W64 reference reads
still request 63491244 bytes, with 12584976 peak additional requested live bytes;
SSA requests 19582052 with 18940376 peak additional bytes. These are unchanged
baseline totals, not a delivered memory improvement or process peak RSS.

Full reference cells match the prior prediction on both widths/hosts: 4298702868
cumulative elements and 4849686 transitions. Fast capacity replays pass exact/
one-below controls and reproduce the 32-byte default-budget stop and full-line
diagnostic-cap stop. No resource-policy problem was fixed by measuring it.

Each host passed three runtime unit tests, two independent UTF-8/decimal kernel
tests and the explicit capacity test. The new candidate first failed its literal
domain test, then passed; an omitted-root element mutant was caught and restored.
Two new summary-checker tests reject missing/duplicate/unexpected samples and
undercharging; two existing allocation-checker tests also pass. Strict runtime
and timing-example Clippy checks pass on both hosts; changed Rust formatting
checks pass. The slow combined survey remains ignored.

Two tooling corrections are retained. After timing, Clippy rejected constant
release-mode assertions; rewriting them as `if cfg!(debug_assertions)` guards
changed no measured algorithm. Exact pre-correction
[microprobe](metadata-evidence/metadata_probe.measured.rs) and
[timing harness](metadata-evidence/measure_alpha.measured.rs) snapshots match the
original receipt hashes; timings are not relabeled as fresh runs of lint-clean
sources. One Windows correctness wrapper selected the CLI artifact rather than
the test executable; its usage failure is retained, and uniquely selecting the
`log003_kernel` artifact passed on retry.

Disposition: implement and test bounded value-version metadata reuse next,
including lifecycle invalidation and unchanged-counter/effect controls, then
repeat measurements. Retain the fused candidate if reuse's lifecycle complexity
or small-workload regressions outweigh its gains. Qualify profiles separately.
The aggregate was not rerun/repaired in this measurement-only batch; its recorded
stale SSA binding and broader alpha gates remain open. No end-user capability or
R01-R12 qualification is promoted.

Closeout checks: 21 command envelopes match the existing result schema, 246
local file links resolve, edited JSON parses, development-method checks pass,
and the documentation checker passes its valid and 21 rejected-state controls.
The measured/current harness comparison confirms only the guard-syntax change.
`metadata-evidence/integrity.json` indexes retained files and final analysis tools;
it is local integrity metadata, not signed provenance or a new approval system.

## Implementation follow through

The [September 30 implementation results](metadata-reuse-results.md) supersede
the recommendation to implement reuse next. A private single-entry environment
cache now passes lifecycle/fault and unchanged-accounting controls on both hosts,
with measured allocation and execution gains. The research and original baseline
above retain their historical scope; profile and broad evidence qualification
remain separate open work.
