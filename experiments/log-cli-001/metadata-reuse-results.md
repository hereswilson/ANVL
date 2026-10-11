# Reference interpreter metadata reuse results

Recorded 2026-09-30 after work begun September 29. The reference interpreter now
reuses validated array metadata for repeated pure-index reads. It passes the
preregistered allocation and unchanged-accounting gates on Windows and Ubuntu.
This removes a measured execution bottleneck; it does not qualify application
budgets, complete the log application or promote any developer-alpha acceptance row.

## Implementation and tradeoffs

The [research and prior measurements](alpha-research.md) compared separate scans,
fused traversal and metadata reuse. The selected production change is a private
[environment wrapper](../../crates/anvl-runtime/src/environment.rs) with one cache
entry per machine: binder, target width and checked value shape. It retains no
runtime value, budget decision or authority. The existing target check precedes
the existing shape check on misses. Every hit still incurs the original logical
charge in [read_local](../../crates/anvl-runtime/src/lib.rs).

The wrapper owns the map privately. Matching insertion, removal and mutable
access invalidate before changing or exposing the value. Review of all machine
mutation sites covered element/whole-value writes, moves/drops, lexical and match
bindings, contracts, call setup, recursive frame restoration and normal/abrupt
inout copyback. They use these same methods. Unrelated scalar updates preserve
the entry, allowing byte-scanning loops to benefit. Effectful index expressions
retain the existing owned-snapshot route; SSA execution is unchanged.

One entry bounds retention without adding a per-binding cache or general storage
rewrite. Alternating buffers can miss, and repeated writes require recomputation.
The binder clone adds 96 requested allocation bytes in single-read cells; the
smallest measured cell grows from 17,044 to 17,140 bytes (0.56%). This is an accepted
local tradeoff, not evidence that every program becomes faster. The test allocation
instrument does not measure stack growth, allocator overhead or process RSS.

## Tests and fault detection

Before implementation, source lifecycle tests passed against the old runtime and
the new allocation gate failed on the captured 63,491,244-byte large-read baseline.
The [frozen plan](metadata-reuse-evidence/plan.measured.txt) requires every large
repeated-reference-read sample below 20,000,000 requested bytes, retains the prior
10% allocation-growth gate and adds a 10% peak requested-live growth gate. These
are experiment thresholds, not production limits.

The [source tests](../../crates/anvl-elaborate/tests/index_read_optimization.rs)
assert literal results as well as full reference/SSA observations on both logical
widths: element and root writes, nested scopes, recursive binder restoration,
normal/panic inout copyback, bounds and effectful-index snapshots. Private tests
also cover changing shape, target mismatch, removal/reinsertion and eviction.
Existing exact-charge/one-below controls remain in place.

Five deliberate implementation faults failed their controls and were restored:

| Fault | Detected result | Retained evidence |
| --- | --- | --- |
| Skip replacement invalidation | Expected six shape bytes, received stale one | `mutant-insert.log` |
| Skip mutable-access invalidation | Wrong-target value accepted using old metadata | `mutant-get-mut.log` |
| Skip removal invalidation | Cache entry incorrectly survives removal | `mutant-remove.log` |
| Reuse metadata across targets | W32 incorrectly accepts facts established for W64 | `mutant-target.log` |
| Return empty shape on cache hits | Frozen repeated-read element accounting differs | `mutant-undercharge.log` and CSV |

All filenames in this table are under `metadata-reuse-evidence/`. The clean release
binaries were rebuilt after the last fault, before final measurements. Each host's
affected-crate run passes 293 tests with six intentionally ignored; the explicit
capacity replay separately passes one test per host. Strict runtime and affected
elaboration/probe Clippy checks pass on both hosts. Changed Rust formatting passes.
Two allocation-checker tests and two summary-checker tests pass; their negative
controls reject no improvement, corrupt traffic/peak/accounting and invalid matrices.
The existing [live allocation gate](check-live-budget.ps1), already called by the
repository aggregate, now runs the metadata-checker tests and applies the new
traffic/peak/accounting check alongside the original read and write checks.
The historical baseline is fixed; restoring repeated scans fails the new gate.
The updated script passes end to end on Ubuntu, including its six checker tests
and rebuilt release probes. Windows probes and data checks passed separately;
the Windows aggregate still stops before reaching this script.

Three early source-fixture setup failures are retained in `lifecycle-before.log`,
`lifecycle-baseline.log` and `lifecycle-baseline-final.log`: forbidden shadowing,
unsupported standalone block expression and reserved function name `read`.
`lifecycle-baseline-accepted.log` is the corrected pre-cache baseline. These were
test-input mistakes, not newly implemented language features or the TDD resource red.
An analysis-shell forwarding error attempted `receipt-.json`; the empty
`summary-.json` is retained and direct-argument analysis subsequently passed.
Direct WSL `rustc` was absent from its non-login PATH; the failed log is retained
and the configured login shell confirms the same compiler/LLVM versions.

## Measurements

The same Core Ultra 9 185H machine, Rust 1.96.0 and LLVM 22.1.2 were used on native
Windows and Ubuntu WSL. Builds/tests were completed before each sequential timing
matrix. Each host has 644 rows across eight processes with 60-second individual
deadlines; all processes completed. Read/short-span cells retain five samples after
one excluded warmup. Full-line cells retain one cold sample, not a latency estimate.
Logical W32/W64 runs both execute on actual 64-bit hosts.

See the [Windows summary](metadata-reuse-evidence/summary-windows.json) and
[Ubuntu summary](metadata-reuse-evidence/summary-ubuntu.json) for every cell and
range, and their [Windows](metadata-reuse-evidence/receipt-windows.json)/
[Ubuntu](metadata-reuse-evidence/receipt-ubuntu.json) receipts for commands and
source/binary hashes. The measured plan snapshot preserves the pre-results input.
The original `metadata-evidence` results remain the baseline, not overwritten runs.

| Reference workload, logical W64 | Windows before to after | Ubuntu before to after |
| --- | --- | --- |
| 32 reads from a 64 KiB array, median | 20.440 to 4.167 ms (4.9x) | 12.676 to 3.827 ms (3.3x) |
| Validate 32 ASCII bytes in the actual 64 KiB buffer, median | 22.534 to 5.847 ms (3.9x) | 13.666 to 3.299 ms (4.1x) |
| Validate 256 ASCII bytes, median | 141.055 to 7.981 ms (17.7x) | 77.865 to 5.563 ms (14.0x) |
| Validate full 64 KiB ASCII line, one sample | 33.469 to 0.864 s (38.7x) | 16.722 to 0.429 s (39.0x) |

Read timings include input cloning and observation projection. UTF-8 execution
timings exclude separately reported compilation, typed-input admission and output
validation; they are not end-to-end application times. W32 full-line reference
samples also fall from 32.330 to 0.926 s on Windows and 17.504 to 0.513 s on Ubuntu.
Unchanged SSA W64 full-line samples remain near 2.33/2.16 s. The historical isolated
helper microprobe is rerun for comparability but is not the integrated speedup.

Small/cold cells are mixed, not a universal speed claim. For example, Windows W64
single-read 256-byte median rises from 0.0133 to 0.0249 ms, with overlapping sample
ranges (0.0128-0.0183 and 0.0116-0.0370 ms); 4096-byte single reads rise 4.8%, while
Ubuntu's corresponding medians improve. There is no preregistered timing gate or
statistical significance claim. Follow up if a representative cold or multi-buffer
application exposes a meaningful regression, rather than expanding this cache now.

Large repeated-read requested allocation traffic falls from 63,491,244 to
14,731,812 bytes, a 76.8% reduction, on both widths and hosts. Peak additional
requested live bytes remain 12,584,976; this is not a 77% reduction in peak memory.
All 16 allocation cells per host pass old/new gates with identical logical counters.
SSA allocation values are unchanged. The existing 168-row indexed-write matrix per
host also passes its frozen allocation and SSA/reference-ratio gates.

## What remains open

Logical accounting deliberately does not become cheaper: full-line reference
execution still charges 4,298,702,868 value elements and 4,849,686 transitions.
The fixed experimental limits, not defaults, allow that capacity test to finish.
Both-host fast probes still reject 32-byte reference/default runs at 983,838
elements, while diagnostic runs finish at 2,164,500. Exact/one-below replay still
discriminates. A faster stop is not application resource qualification.

Next, qualify explicit per-engine application budgets and wall/memory containment
without weakening logical checks; resolve any policy/authority choice before
changing production defaults. Then continue ANVL JSON/escaping/filtering/grouping
and live I/O under the existing delivery plan. The historical Core SSA production
binding, P03 current-input evidence and broader A1 receipts require their own
reconciliation; this optimization does not silently refresh them. No complete
CLI, new source semantics, new host grants, native guarantee or release is claimed.

The current full repository gate exits 1 at
`Production artifact hash is stale: crates/anvl-ssa/src/lib.rs`, before workspace
tests. This reproduces the pre-existing integration blocker, not a passing full
gate or a demonstrated semantic regression. `metadata-reuse-evidence/aggregate.log`
retains the failure; no historical production binding was rewritten to clear it.

Closeout checks validate the edited JSON, 259 local links and the development
method records. The documentation checker passes its valid and 21 rejected-state
controls; the reviewed documentation snapshot is refreshed. All 18 command
envelopes validate against the existing schema; all 323 inputs per host still
match their measurement receipts using the retained preregistered plan preimage.
The local
`metadata-reuse-evidence/integrity.json` inventory binds the retained artifacts and
current implementation/analysis files, not signed provenance or an approval.
Implementing-agent review is not independent review.
