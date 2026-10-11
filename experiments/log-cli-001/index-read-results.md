# LOG-003 reference indexed-read optimization — 2026-09-24

Status: implemented; scoped cross-platform tests pass. Full task/application and
changed-input receipt qualification remain pending.

## Scope and reuse decision

F02/F03/F05/F06/F32 remain routed through LOG-003 and the existing LOG-002
capability witnesses. This slice responds to the measured real-decimal-parser
failure, not a new language-feature proposal. GOV-001/002, TST-001/003 and
REPRO-001 remain unchanged.

Inspection found SSA already borrows stored values for checked Bounds operations.
Reference LocalRead instead cloned an entire aggregate before Index selected one
element. Reuse the checked indexing continuation and value-shape accounting; add a
private borrowed-local continuation only when the index is a literal or local
read. Neither can mutate the base between its evaluation and selection.

Calls, blocks, arithmetic expressions and other index expressions keep the
existing owned-snapshot path. A general reference-runtime Rc/storage rewrite
was rejected for this slice: it affects far more mutation and cleanup sites
than the observed problem requires. Reuse the existing System allocation counter
from examples/support/admission_alloc.rs; add no dependency, unsafe runtime code,
source syntax, public schema, capability or supply-chain input. Research here is
direct comparison of the existing reference/SSA implementations and the prior
index-storage experiment, not a claim of an external literature review.

## TDD and correctness

- Before changing runtime code, the release workload requested 264,814,764 bytes
  for 32 reads from a 65,536-byte array. The executable's less-than-150,000,000-byte
  ceiling failed (exit 101). That exact ceiling remains unchanged.
- Source controls were run before and after: a mutating index must select from
  the old base; nested reads, literal/local indices, out-of-bounds and an index
  that panics retain reference/SSA agreement on logical W32 and W64.
- Frozen small-read accounting remains exactly 9 transitions, 14 value elements
  and maximum 4 continuations, with 18 value bytes on W32 / 26 on W64.
  Tight element, byte, transition, continuation and depth limits still stop;
  exact sufficient element/byte/transition budgets preserve the full observation.
- 268 test invocations passed on each host across anvl-runtime, anvl-ssa,
  anvl-elaborate and anvl-wasm. This is not 268 new features or a full aggregate.
  Clippy passed after two retained lint corrections.
- All 16 read-measurement cells per host pass unchanged-reference-counter
  comparison, at most 10% allocation growth and the original large-read ceiling.
  Baseline-as-candidate is rejected. SSA remains a control, not a changed engine.

## Measurements

Rust 1.96.0 (ac68faa20), LLVM 22.1.2; Windows x86_64-pc-windows-msvc and Ubuntu
x86_64-unknown-linux-gnu, same physical machine. Release builds, 1 warmup and 5
retained samples per cell, alternating engine order. Matrix: 2 engines x 2 logical
widths x 2 buffer lengths (16/65536) x 2 read counts (1/32).
Final binaries ran sequentially with no other build/test started by this task.

Large repeated-read W64 results (W32 has the same allocation totals):

| Measurement | Before | After |
| --- | ---: | ---: |
| Requested Rust allocation bytes, either host | 264,814,764 | 63,491,244 |
| Peak additional requested live bytes, either host | 13,639,608 | 12,584,976 |
| Windows median, instrumented ms | 73.003 | 18.723 |
| Ubuntu median, instrumented ms | 29.280 | 10.919 |

Requested allocation traffic fell about 76%; peak requested live bytes fell about
7.7%. Timings are observational, affected by allocation instrumentation and host
noise, not a speed guarantee or an OS ranking. This is not RSS, native generated
code, end-to-end JSON parsing, host I/O, or an application-scale claim.

Measured windows include input cloning and interpreter/output work, not source
compilation; those unchanged costs are retained. SSA audit fields are zero
placeholders (not measured zero work). The comparator demands identical reference
logical counters. It validates exact matrix completeness and rejects duplicates.

## Important remaining limitation

The default reference decimal budget still stops on the two 20-digit cases.
Avoiding a physical copy does NOT justify deleting a logical base-evaluation
charge. The unchanged counters count the full evaluated aggregate each time;
target/shape traversal also still scales with buffer size. This fix is not a
default-budget or full-line-capacity solution.

Next: reconcile explicit application execution budgets and remaining repeated
shape traversal against the frozen 64 KiB contract, with measurements. Do not
raise defaults or silently change the accounting policy. Continue invalid-span,
UTF-8 and JSON corpus work only with that distinction visible.

## Qualification

Portable raw logs and comparisons are in read-optimization-evidence/. Existing
A1 receipts remain archived, not silently refreshed. Full aggregate status is
recorded below; LOG-003 remains in progress.

### Full-gate outcome — 2026-09-25

The full Windows aggregate exited 1 at P03's current-input inventory check.
The runtime file changed, so the old record correctly fails freshness validation.
The aggregate is NOT green and later gates were not reached in that run.
It is retained as read-optimization-evidence/full-aggregate.log; the structured
checkpoint records its command/hash and the current implementation hashes.

A separate fresh Windows P03 capture then passed 26 cells, 1,058 source/SSA
agreements, 54 response mutants and three process-input rejection cases.
That capture is retained, not substituted for the old record. It performed zero
native generated-code executions. Reviewing/requalifying dependent current
records and rerunning the aggregate is still required; historical receipts and
scorer bindings are not automatically refreshed.

Both existing indexed-write allocation gates passed unchanged. The new read
comparator passed two tests per host, including missing/duplicate data,
allocation inflation and changed-counter rejection. These checker controls were
validation-first; the production optimization had the retained fail-first gate.
The baseline is from the pre-change dirty working tree, not a new commit.

The final allocation runner now builds and executes both read and write workloads,
validates the read comparator's negative controls, and applies the read ceiling,
per-cell growth and unchanged-counter checks. This is reached by the existing
repository aggregate; no parallel gate system was added. The combined runner
passed on Windows and Ubuntu (combined-live-gate-*.log). The full aggregate
attempt above preceded this final runner integration; a post-integration full
rerun remains required after downstream current-record requalification.

Final metadata validation caught the older decimal task-level red/green command
pair differing by its output-capture flag. The task now names the actual identical
read-allocation cargo commands and their retained red/green output hashes;
the earlier evidence is archived, not rewritten. Development-method validation
then passed. This metadata correction does not turn the failed aggregate green.
