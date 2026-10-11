# Indexed grouping experiment

Status: correctness and matched cost comparison pass at their bounded scope;
indexed selected provisionally. See [cost evidence](group-cost-successor.json).
[Candidate evidence](index-successor.json):14 tests per host,28 verified receipts.
Baseline: [group-successor.json](group-successor.json). No speed/physical-memory win claimed.
Application source kernel.anvl now uses the measured indexed fold; the
[promotion replay](index-promotion-successor.json) passes at its bounded scope.
Frozen linear/candidate snapshots retain the comparison.
The test assembles the whole unchanged kernel, replacing only fold_record, and keeps
literal aggregation/error expectations independent of both implementations.

Hypothesis: a sorted usize row index reduces repeated large Group-array reads enough
to complete large-table folds under the unchanged reference128M/1GiB profile.
It is not a claim about universal maps or whole-stream capacity.

Private invariant: active index is a strictly key-sorted permutation of0..used;
rows retain insertion order. Establish from empty state and preserve by source
operations; reject examined out-of-range entries and invalid keys. No imported
arbitrary corrupted index or full-table self-repair contract is offered.
All normal error/filter paths preserve both arrays. Runtime stops are not rollback.

TDD: first run a constant status9 stub against physical[z,a], index[1,0],
inserting m -> physical[z,a,m], index[1,2,0], literal counters[1,3,3].
Then implement lower-bound lookup and backward index shifts with local index
temporaries. Keep option checks, record propagation, capacity/overflow priority,
counter arithmetic and row replacement identical to the frozen linear policy.
Capture actual compiler failure before any explicit diagnostic extension.
Do not change production defaults or runtime accounting.

Correctness matrix: empty/endpoints/middle; state-carry sequence; equal-key
poison tails; prefix/NUL/case/normalization; capacity; exact/overflow counters;
filtered/failing records; examined invalid index; all inactive storage.
Fault controls must complete with exact wrong outputs (not compile/limit failures):
wrong lookup direction, wrong physical row selection, forward shift.

Measurement matrix:32/4096 groups; short/256-byte shared-prefix keys; last-key hit,
full miss, first-position insertion with one vacancy. Include maintenance.
Same per-engine profiles for baseline/candidate. Separate admission/execution,
logical charges, allocator traffic/peak-extra and timing (not RSS).
Retain stops explicitly; run bounded sequential children and isolated measurements.
Correctness/literal rows precede measurements, Windows then local Ubuntu, logicalW32/W64.
Revisit representation if indexed insertion or repeated folds still fail.
No new compiler feature, framework, external dependency or language authority.

Cost execution preregistration:24 bounded sequential children per host, one per
width/size/key-shape/scenario. Each runs both implementations on both engines,
one retained warmup plus three repetitions with rotating four-cell order:
384 raw rows/host,288 nonwarmup rows. Compilation and Rust fixture construction
are outside timing. Input phase includes fixture clone and typed admission;
run phase includes engine initialization, execution and observation materialization;
output phase measures structural validation with the SAME input/output admission
budget. Exact literal result/full-array assertions are outside timing. Each phase
records System allocator requests and peak-extra, not RSS; this instrumentation
affects absolute timings. Reference cumulative counters are recorded; SSA has no
public matching counter and reports NA, never a fabricated equivalent. Baseline
stops retain exact reason and unchanged pre-mutation rows; they are not fast
completed results. Candidate must complete each cell. Self-check reused allocator
first; record median and range, not statistical superiority from three samples.

Additional measurement review: retain each phase's baseline live allocation and
execution ordinal; baseline includes harness fixtures/compiled programs, NOT
application-only resident memory. Time totals are summed per observation before
summarizing medians/ranges. Prebuilt index construction, whole-stream accumulation,
final rendering and observation teardown are excluded. Representation adoption
may only be provisional with disclosed insertion/small-table costs; no invented
retrospective regression threshold or completed-versus-stopped speedup ratio.
