# Useful ANVL log-analysis delivery

Started 2026-09-06 at owner request. Application delivery remains in progress.
LOG-001 is complete for contract preparation with a passing integration gate;
LOG-002 and A1 prerequisites qualified at the 2026-09-12 checkpoint. LOG-003 is
now in progress; LOG-004 has a scoped raw-transport implementation and LOG-005
remains planned. The first decimal slice and a real
default-budget failure are recorded in [LOG-003 results](log003-decimal-results.md).
The [2026-09-29 source checkpoint](alpha-checkpoint.json) adds actual ANVL UTF-8
span validation and closes the unit-return execution gap. The private Linux
file/stdin worker has scoped diagnostic evidence; the full two-host/user-facing
CLI is not qualified. Broad A1 input receipts are reopened
for requalification. The 2026-09-24 [indexed-read optimization](index-read-results.md)
removes measured reference buffer copies for pure indices while preserving logical
charges; the default-budget and full-line qualification issues remain open.
Completed originals are archived in
`a1-history/`. This is not a demonstrated regression. The A0 matrix below
preserves its original baseline, not a live claim that accepted output work is pending.

## Current execution

### Native stream and standalone peers — 2026-12-22 (F417)

F416 Windows LOG 4,096 groups took 43.44 ms median resume-to-exit versus 12.73 ms
checked Rust and 10.72 ms Go (16 measured launches per cell). Profile parsing,
accounting and data movement there first, then CSV. Count dynamic proof and meter
site visits. Grouped debits must preserve first failing limits, prefix counters
and peaks, panic order and output. Require one-short, exact-fit and intervening
overflow controls and retain ordered fallback.

Blood v0.0.19 is a separate Linux standalone peer without ANVL resource accounting.
Compare on the same OS and preserve containment differences. Partial OS write
failure remains unverified for Blood CSV. Keep exact fixtures, stops and diagnostics.

### CSV admission boundary — 2026-12-21 (F299)

Windows release, W64, supplied handles, `ElementChargeV2`. Replay the
[323-row controls](../../crates/anvl-host/tests/log_cli_adapter.rs#L599)
with the F163 command below. For the two scratch holdouts (not permanent
tests), use the same `csv_delivery` profile with one-byte reads: `name,value\n`
then **n** copies of `a,0\n`. Check each write against `{"name":"a","value":0}\n`
and require empty stderr. Counts below are reads/writes/stdout bytes/flushes
and host attempts/dispatches/responses.

| Rows and mode | Observed admission nodes | I/O | Calls | Outcome |
|---|---:|---|---|---|
| 323 default Shared | 16,000,000 | 1116/276/6348/0 | 1392/1392/1391 | Response stop, ordinal 1391 |
| 323 opt-in SharedBuffers | 6,698,119 | 1304/323/7429/1 | 1628/1628/1628 | Validated u8 zero |
| 775 opt-in | 15,980,391 | 3112/775/17825/1 | 3888/3888/3888 | Validated u8 zero |
| 776 opt-in | 16,000,000 | 3115/775/17825/0 | 3891/3890/3890 | Request stop, ordinal 3890, before the final write |

Opt-in completion costs `19,804 + (11 + 4n) × 4,107 + n × 4,108 + 10`
nodes (setup, data, writes, EOF and flush): **16,000,927 projected** at
776, not the [historical F161 success](results.json). Both stops verified
the expected `Admission(Limit(Nodes))` boundary and `HostRequestMismatch`
marker, not successful delivery. This is not a CLI or general row limit.
No activation, charge or limit change. See [performance priorities](../../examples/basics/PERFORMANCE-GOALS.md#work-to-verify-next).

### CSV byte traversal and row output — 2026-12-19 (F200)

On Windows x64, the reference worker now checks byte runs together and
writes plain names directly. Names needing JSON escapes still use the
quoting path. Four balanced rounds gave these median Job times in ms.

| CSV | Before | Combined | Buffered Rust | Buffered Go |
| --- | ---: | ---: | ---: | ---: |
| 10,000 simple rows | 3078 | 1900.5 | 37 | 35 |
| 1,000 varied rows | 446.5 | 468.5 | 32.5 | 37 |

Both workers produced exact bytes and flushed. The varied median rose
despite lower work counts. The 100,000 and million-row deliveries still
exhausted the transition limit in the earlier checks. See [results](results.json)
under `LOG-004-current.integration_f200` for all four rounds and the native
lowering blocker. The timing tools are local scratch. Replay the batch
boundary and late error check from the repository root.

```sh
cargo test --offline --release --locked -p anvl-host --test log_cli_adapter csv_exact_batch_and_one_byte_over_drain_before_late_number_error -- --exact
```

F201 tested the same varied input in all six launch orders. Median Job
times were 545 ms originally, 547 ms with runtime changes alone and
444.5 ms with the renderer change too. The combined worker used less
elapsed and CPU time in every round. The earlier slowdown did not recur.
Runtime-only timings remain inconclusive. See `diagnostic_f201` in the results.

### Local slots and borrowed instructions — 2026-12-18 (F192)

The reference interpreter borrows instruction lists from the checked graph.
It prepares local slots when building the graph and allocates storage on
insertion. A dormant 4,096-binding example again requested 704 bytes during
execution. A high first slot can still allocate the preceding slots.

Windows CSV results were mixed. Across six pairs, median Job time rose from
3,106 to 4,126.5 ms for 9,000 rows and fell from 4,734 to 2,761.5 ms for
10,000. The 9,000-row regression remains open. Work charges and both larger
delivery failures were unchanged. See [results](results.json) under
`LOG-004-current.integration_f192` for the samples and limits of the comparison.
Replay the allocation guard from the repository root.

```sh
cargo test --offline --release --locked -p anvl-runtime --lib environment::tests::dormant_slots_allocate_only_on_prepared_insert -- --exact
```

### Interpreter validation and depth counts — 2026-12-18 (F179)

The reference interpreter now checks the root value before allocating a
traversal stack and batches depth counts for consecutive values at the same
depth. It still visits every value. With 4,096 preallocated scalar inputs,
validation requested zero temporary bytes, down from 65,536.

On Windows the median Job time for 10,000 simple CSV rows fell from 4,210
to 2,842 ms across three pairs. One pair took longer. Work charges and both
larger stops stayed identical. See [results](results.json) under
`LOG-004-current.integration_f179` for the local profiles and peer comparison.
Replay the allocation guard from the repository root, then use the file
case below to check delivery.

```sh
cargo test --offline --release --locked -p anvl-elaborate --features cli --test reference_call_snapshots scalar_input_shape_avoids_temporary_allocations -- --ignored --exact --nocapture --test-threads=1
```

### CSV row rendering — 2026-12-18 (F170)

Writing the two fixed JSON keys directly saved 324 interpreter transitions
per row on both profiled inputs. With the same limits, the Windows worker
now converts 10,000 simple rows and flushes all 230,000 bytes. Previously
it stopped after 9,925 rows. The larger program costs 1,267 more admission
nodes once per run. Stream charges are unchanged.

Build the worker and replay the file case from the repository root.
See [results](results.json) under `LOG-004-current.integration_f170`
for the larger stops and the separate Rust, Go and Python comparison.

```sh
cargo build --offline --locked --release -p anvl-host --example anvl-log-worker
python -B -c "import sys,tempfile,pathlib; sys.path.insert(0,'experiments/log-cli-001/live-cli'); import csv_tests as t; d=tempfile.TemporaryDirectory(); r=t.run_case(pathlib.Path(d.name),*next(c for c in t.cases() if c[0]=='repeated-10000-file')); print(r); sys.exit(0 if r['passed'] else 1)"
```

### One admission charge per private stream byte — 2026-12-18 (F163)

In Windows release tests with supplied handles, the explicit `SharedBuffers`
route checked every fixed buffer slot once, including read padding. With
one-byte reads it delivered all 323 CSV rows and flushed at 6,695,031
nodes. The default still stops after 276 rows at the same 16 million
node limit. Admission counts measure logical work, not elapsed time.

The worker, receipts, grants and defaults remain unchanged. Escaped LOG
inputs still face separate element and transition limits. See [results](results.json)
under `LOG-004-current.integration_f163` for the boundary trials. Replay
the permanent controls from the repository root with

```text
cargo test --offline --release --locked -p anvl-host --test log_cli_adapter fragmented_csv -- --nocapture --test-threads=1
```

### Byte admission and workload budgets — 2026-12-18 (F157)

F155 reuses the checked byte type while validating every byte. On Windows,
2,048 admissions of a 4,096-byte read result took a median 37.51 ms across
four release trials, down from 416.75 ms at identical charges. This measures
validation alone. F152 kept the original LOG parser. Both escape shortcuts
hit T3007 in the extra-render test, even after trying the direct decoder
without the unused startup fixture. See [results](results.json) under
`LOG-004-current.integration_f157` for failures, controls and calculations.

**Provisional guidance.** Size finite budgets by workload. In order, the
figures below count transitions, value elements and logical bytes.

- Keep local development `run` at 1 billion, 1 billion and 2 billion.
  Keep both engines and exact boundary cases in Commit and Milestone.
- Keep small `serve` requests at 1 million, 1 million and 64 MiB with
  4 KiB input. The [offer query](../../examples/offer-query/check.py)
  justified trying 1 million, 32 million and 256 MiB for that program
  alone. Logical bytes do not measure RAM.
- Keep bounded LOG regressions at 16 million, 768 million and 1 GiB.
  Separately enforce the Windows Job limits of one process and 1 GiB,
  the 60-second deadline and 8 MiB output cap. Native dev and release
  use no interpreter fuel. Retain containment and measure total memory
  and elapsed time across the process tree.

[Shopify](https://shopify.dev/docs/apps/build/functions/optimize-instruction-counts)
tracks instructions in tests and scales fuel for larger carts.
[AWS](https://docs.aws.amazon.com/lambda/latest/dg/configuration-timeout.html)
recommends testing timeout choices against realistic upper workloads.
[Cloudflare](https://developers.cloudflare.com/workers/platform/limits/)
separates CPU time from I/O waits. [Wasmtime](https://docs.wasmtime.dev/api/wasmtime/struct.Config.html#method.epoch_interruption)
distinguishes deterministic fuel from deadlines. Bound blocked host calls
separately. These are design examples only. [LOG-005](../../tasks/LOG-005.json)
qualification and stable profiles remain open.

### Escaped service names and interpreter work — 2026-12-17 (F131)

On Windows the bounded launcher now delivers all 23 distinct names below.
The interpreter reuses facts about the current value. The LOG parser counts
decoded bytes after validating the whole object. Neither change raises a limit.
Both orders of 4,096 ordinary names passed. With 4,096 maximally escaped
names the worker still exits 125 without output, now at the transition limit.

From the repository root after [private setup](#try-the-private-applications),
replay the 23-name case against an answer built from the decoded names.

```powershell
cargo build --offline --release --locked -j 2 -p anvl-host --example anvl-log-worker
if ($LASTEXITCODE -ne 0) { throw 'Worker build failed' }
@'
import hashlib, json, subprocess, sys
keys = ["\0" * 253 + "".join(chr(16 + int(c, 16)) for c in f"{n:03x}") for n in range(23)]
def encode(value):
    return (json.dumps(value, separators=(",", ":")) + "\n").encode()
data = b"".join(encode(dict(service=k, level="info", duration_ms=1)) for k in keys)
want = encode(dict(groups=[dict(service=k, count=1, duration_sum_ms=1, duration_max_ms=1) for k in keys]))
if len(data) != 36386 or hashlib.sha256(want).hexdigest() != "5f59668f50e74f6815f8b37b5a2dd6148a3511381eb8091e3ff43ef85f32aba3":
    raise SystemExit("Fixture mismatch")
p = subprocess.run([sys.executable, "-B", "experiments/log-cli-001/live-cli/anvl_log.py", "--", "-"],
                   input=data, capture_output=True, timeout=90)
if (p.returncode, p.stdout, p.stderr) != (0, want, b""):
    raise SystemExit(f"23 names failed with exit {p.returncode}, {len(p.stdout)} bytes, {p.stderr!r}")
print("23 names matched, 36836 bytes")
'@ | python -B -
if ($LASTEXITCODE -ne 0) { throw 'LOG replay failed' }
```

The isolated CSV admission and Linux observer experiments did not change
the defaults. One-byte CSV reads and reliable Linux peak reporting remain
open. See [the focused results](results.json) under `LOG-004-current.integration_f131`.
The current sources still need Ubuntu verification and full qualification.

### Escaped LOG records and remaining limits — 2026-12-17 (F116)

On Windows the bounded worker now delivers the 256-row escaped-key report
that stopped at F52. It also handles 192 rows with an escaped initial and
12 rows sharing a fully escaped 256-byte name. Reverse and shuffled inputs
with 4,096 ordinary groups produced identical reports with fewer charged
elements. The 256-row control with a NUL in each service still stops before
output. Only development mode delivered that control.

From the repository root with the [private setup](#try-the-private-applications),
rebuild the embedded sources and use a fresh evidence directory.

```powershell
cargo build --offline --release --locked -j 2 -p anvl-host --example anvl-log-worker
$live = 'experiments/log-cli-001/live-cli'
python -B "$live/worker_tests.py" --worker target/release/examples/anvl-log-worker.exe `
  --evidence target/log-focused --case fixed-capacity-192-initial-escape `
  --case fixed-capacity-256-escaped-key --case bounded-exhaustion `
  --case launcher-budget --case launcher-development
```

The extreme LOG names and the earlier one-byte CSV reads need more admission
nodes than the profile allows. Linux still loses some peak receipts. Neither
supervisor change landed. For the 1,954-row CSV input, the interpreter outside
host callbacks took most of the measured time. Compilation dominated one row.
See [the measurements](results.json) under `LOG-004-current.integration_f116`.
These focused checks leave acceptance open. No full gate ran on this snapshot.

### Private LOG and CSV delivery — 2026-12-17 (F52)

Both hosts passed the 48 LOG checks, including all six field orders at
192 rows and the 80-vector corpus. Windows passed 87 CSV checks. On Ubuntu
the supervisor sometimes returned 125 after the worker wrote the expected
bytes. Treat an incomplete receipt as failure. Neither trial hook replaced
the original.

Valid inputs can still exhaust the private profile. A 256-row escaped-key
LOG and a 4,096-group report with maximally escaped names stopped before
output. A CSV controller fed one byte at a time stopped after a correct
prefix. Next, measure cumulative admission and work alongside output size
and isolate the Linux stop-post timeout. A1, resource and workflow
qualification and the fresh aggregate remain open. See the
[replay](plan.md#try-the-private-applications) and
[measurements](results.json) under `LOG-004-current.integration_f52`.

### Windows assurance update — 2026-12-17 (F53)

The Windows aggregate pending at F52 passed on that snapshot before this
documentation update. The workspace had 1,593 passes and 87 ignored tests.
Both hosts passed the four original quickstart examples at F53. Ubuntu
coverage was focused. The later F56 replay with optimized Python passed
on Windows. On Ubuntu the revised check caught CSV exit 125 instead of 2
despite exact output and diagnostic bytes. It stopped before recovery.
The Linux supervisor failures, valid inputs that exhaust the profile and
pending quality checks still block qualification. See
[results](results.json) under `LOG-004-current.integration_f53`.

## Previous private execution — 2026-12-16

### Duration whitespace and replay — 2026-12-16 (E16)

The private LOG worker now handles spaces and tabs around the duration
number on its ordered fast path. All three 192-row forms produced the
exact 85-byte report. Reordering the same fields still exhausts the
bounded worker with exit 125 and no output. Development succeeds.
This valid input remains a delivery gap.

Windows and WSL Ubuntu each passed 16 LOG and 87 CSV controls plus 24
LOG fixtures. These working-tree checks leave LOG-005 and developer alpha
open. Ordinary imports, grants and limits are unchanged. See the
[current replay](plan.md#replay-the-e16-worker) and
[results](results.json) under LOG-004-current.integration_e16.

## Previous private worker — 2026-12-16

The D29 results and smoke commands below describe the earlier worker.

### Private LOG and CSV replay — 2026-12-16 (D29)

Both ANVL applications now use the same separately resolved module for
checked decimal parsing, JSON quoting, UTF-8 validation and u64 formatting.
The private worker also receives the authenticated stream module. Ordinary imports and host grants
remain unchanged. On Windows and WSL Ubuntu each, 9 LOG
checks and 87 CSV checks passed, including expected rejections. The valid
192-row LOG input with a space before the duration digit still stops with
exit 125. See [results](results.json), LOG-004-current.integration_d29.
LOG-005 and developer alpha remain open.

See [replay instructions](plan.md#run-both-private-applications) for setup,
exact byte checks and the supported routes. Fresh checkout verification remains open.

## Previous checkpoint — 2026-12-16 (D2)

### Developer alpha: private log CLI and shared modules

The private worker now produces the same sorted report for reverse and
shuffled 4,096-group inputs on Windows and Ubuntu. The bounded parser still
stops on 192 valid rows with a space before the duration digit. See the
[replay and limits](plan.md#private-log-and-shared-module-replay) and
[results](results.json) under `LOG-004-current.integration_d2`.

Next: connect the private three-source route and exercise shared ANVL code
from both applications against independent outputs and failures. The CSV
field and quoting tests are component checks, not a running converter.
LOG-005 and developer alpha remain open. The October assessment below
records its own scope and earlier queue; it is not the current delivery order.

## Prior assessment scope and handoff

### Approved repository assessment goal — October9,2026

Owner: "ok I approve that goal". Finish the existing repository assessment and
in-scope repairs, not LOG005, the whole language or missing native application
features. Reuse this plan and the [assessment inventory](../process-018/repository-first-pass-2026-10-07.csv).
No new campaign, dashboard, automation, delegation, commit or push is implied.

| Stage | Finish condition | Current state |
| --- | --- | --- |
| 1. Reconcile | Separate fixed, historical, open and missing-capability findings; retain dated evidence | Reconciled queue below; source binding checks accompany each subsequent batch |
| 2. Review | All22 original component areas have named risk, implementation/caller/test coverage, disposition and limits | Complete at the declared bounded cuts;22 areas reviewed, not22 defect-free areas or every line/file. Component profile, current conformance/assurance migration and full gates remain open |
| 3. Repair | Reproduce confirmed existing-contract defects, minimally fix and verify affected consumers | Scoped repairs carried forward; seed migration and current repetition witnesses qualified; conformance migration waits for PRO001 authority alignment approval; Component profile remains owner-gated |
| 4. Reconcile cleanup | Evidence-backed keep/archive/remove recommendations and coherent current links | In progress; retention recommendations below; current generated cascade/link reconciliation pending; no material deletion or relocation without owner direction |
| 5. Validate/handoff | Applicable Windows/Ubuntu gates and an ordered implementation backlog with honest blockers | In progress; strict lint, ten-package group,22 post-kernel elaboration targets and recorded-native gate pass on both hosts; original workspace runs failed only the three separately repaired kernel witnesses; structural navigation constructors completed on both hosts; authority/Component and generated/remaining gate blockers remain |

Each batch follows inspect -> reproduce -> fix -> verify -> record. Preserve the
dirty baseline, frozen failures/results and original approvals. Research only a
named uncertainty it could resolve; reuse primary evidence, consider alternatives
and stop when resolved. Do not rerun unchanged campaigns for freshness. Unsupported
capabilities, unavailable checks and dependent-engine agreement remain explicit
limits. Ask before new semantic/ABI/SDK/authority changes or scope expansion.

Reconciled starting queue (prior pass/fix identifiers are in the inventory):

- **Fixed in their dated scopes:** receipt no-clobber publication, bounded runner
  capture/environment restoration, native lowering boundary guards, per-dispatch
  SDK checks, independent-observation header/count checks, service negotiated
  ingress/container limits, experimental readers/preflight capture and Python
  assertion-disabled test startup. These are not whole-component certificates.
- **Resolved by later scoped evidence:** part31's missing memset by part32;
  Windows admission's live console helper/original pressure-oracle stop by the
  approved detached launcher; part33's stale SDK/call qualification by its approved
  refresh; the following stale historical-gate/live-input metadata by the latest
  repair. Preserve all earlier failures as history, not current blockers.
- **Still open:** actual log CLI sixteen-record ValueElements stop, original
  LOG005 capacity/performance gates, physical stack/accounting qualification,
  parent/post-exit resource measurement limits and risks outside the bounded cuts.
  The latest bounded reviews add a reproduced Component decoder stack abort
  awaiting a profile decision. The Windows ready-binding follow-up is now
  reproduced and repaired; details and distinct evidence levels below.
- **Missing capability, not an existing-contract repair:** native invocation of
  the actual nine-argument/byte-array app, native host integration and native
  Windows execution. This goal classifies these; it does not silently build them.
- **Cleanup limits:** five previously checked snapshots remain path/hash-bound;
  3492 archive-candidate classifications are proposals, not deletion permissions.
  The original census is13024 paths; subsequent file rows do not retcon it.

Frozen component queue ("partial" means retain only the recorded bounded cuts):

| Existing component area | Carry-forward depth / next discriminating review |
| --- | --- |
| anvl-spec | Bounded binding/consumer review complete; escape bug repaired; approved Decision0042 graph freshness reconciled in the specification/supply-chain review below |
| anvl-diagnostic | Bounded origin/repair/projection/counter review complete; later source-position cut repairs newline/boundary mapping |
| anvl-syntax | Bounded encoding/admission, parser/tree/formatter/reparse review complete; parser admission defects repaired; two-host/consumer evidence below |
| anvl-resolve | Bounded explicit graph/identity/privacy/worklist/security/profile/resource review complete; three reproduced defect families repaired below |
| anvl-type | Bounded canonical/generic/operator/storage/constant/ownership/access/effect/pattern review complete; three reproduced admission/counter defects repaired below |
| anvl-semantic | Bounded arena/identity/provenance/materialization/projection/closed-admission review complete; three reproduced defects repaired below |
| anvl-elaborate | Bounded lowering/admission/mutation/observation review complete; nested-comma grouping repair and two-host evidence below |
| anvl-runtime | Bounded value/control/effect/resource review complete; entry-local ceiling repair and two-host caller evidence below |
| anvl-ssa | Bounded verifier/linking/ownership/interpreter review complete; transferred access-origin repair and two-host evidence below |
| anvl-wasm | Bounded emission/admission/codec/caller review recorded; Core guard ordering repaired, recursive Component decoder abort still open |
| anvl-host | Bounded authority/control/engine/worker/transport review recorded; four repaired defect families plus the native ready-binding repair; resource/full-OS qualification remains separate |
| anvl-runner | Bounded configuration/lifecycle/capture/receipt/caller review complete; platform environment-name alias repair and affected two-host checks below |
| anvl-native | Bounded core/tool/producers/transport/caller review reconciled from bound dated evidence and current selected cuts; missing actual app ABI/Windows host and resource qualification separate |
| anvl-change | Bounded record/stage/admission/publication/CLI/caller review complete; trailing-argument, context-limit and caller migration defects repaired below |
| anvl-service | Bounded ingress/lifecycle/snapshot/cancellation/transaction/authority/caller review complete; notification ordering, accepted line endings and response-cap defects repaired below |
| build-and-ci | Bounded aggregate/workflow/historical-consumer and failure-propagation review complete; portability premature agreement publication repaired below; full gate outcome remains stage5 |
| specification-and-supply-chain | Bounded producer/hash/schema/dependency/policy/consumer review complete; approved amendment bindings repaired; older conformance/oracle migration remains open |
| application | Bounded source orchestration/framing/selected decoder/aggregation/order/render/caller review complete; fresh small controller/oracle checks pass; full-profile capacity/performance remains open |
| tests-and-independent-models | Bounded oracle/literal/fault/eligibility/independence/authority review complete; cursor-type, fixed-shift and signed remainder model defects repaired; current corpus/accounting migration remains open |
| navigation-and-research | Bounded entrypoint/status/authority/research-owner/generator/control review complete; stale conformance wording corrected; generated cascade and full structural scan remain stage4/5 work |
| experimental-history | Bounded frozen-input/Git, archived-source/receipt/SDK, producer/restoration and consumer review complete; originals retained, local-only provenance and scope limits explicit |
| delivery-tracking | Bounded task/closure/quality/status/authority/current-consumer review complete; current ARR002 claim gap detected; stale README tuple/pending native reason/duplicate permission corrected; migration/full gates remain |

Next is case-aware conformance migration (including ARR002), then one
coherent documentation cascade and applicable two-host repository gates. Current
M1F uncapped test/adapter accounting, bounded canonical replay and historical/
current source-and-measured-phase budget reconciliation have dated evidence;
the four-case seed envelope is now migrated. Its two new fixtures advance the
broad M1F inventory to343 files; renew canonical accounting once after the
remaining migrations, not after each unrelated fixture edit. The seven actual
Python measurement inputs remain unchanged. The current conformance review
finds a PRO001 seam: its canonical text still says protocol0.4.1 while accepted
Decision0045 and the live service say0.4.2. Owner approval to align the authority
text and regenerate derived records has been requested; no authority is changed.
ARR002 has current executable qualification below but is not yet a promoted
manifest claim. The Component profile decision remains owner-gated and its crash
probe disabled.
The detailed remaining-order and retention recommendations are below; old
batch-local "next" statements are dated evidence, not the current work queue.

### Prioritized implementation handoff (not execution authority)

Assessment blockers and final gates come first: PRO001 authority alignment,
the Component decoder/profile decision, case-aware conformance migration and
one coherent generated-record refresh. Neither critical issue is an accepted
deferral. The following backlog preserves application-first priority; it is not
permission to implement these items in this assessment goal.

| Order | Existing owner / work | Observable finish and reason for priority |
| --- | --- | --- |
| 1 | [LOG-002](../../tasks/LOG-002.json), [LOG-003](../../tasks/LOG-003.json), [LOG-004](../../tasks/LOG-004.json) -> [LOG-005](../../tasks/LOG-005.json) | Requalify current source/adapter behavior against the independent corpus, resolve the actual sixteen-record ValueElements stop, and meet the declared correctness, capacity, runtime/memory and user-facing limits on Windows/Ubuntu. Diagnostic-limit success and a larger cap do not close the delivery gate. This produces the first substantial usable application. |
| 2 | Developer alpha: [existing A0-A5/R01-R12 methodology](plan.md#developer-alpha-delivery-methodology--2026-09-09) | Both declared workloads and required rows pass on supported routes with reproducible install/build/run/test instructions, actionable failures and honest limitations. LOG-005 alone is not broader alpha completion. |
| 3 | Performance Lab feedback loop | Select a bounded runnable workload and compare independent outputs, costs and regressions in both directions. Accept measured useful improvements, not an assumed rewrite or frontier-performance claim. Alpha provides the real workload and developer workflow to evaluate. |
| 4 | Bounded FORGE integration | Prove one explicitly supported toolchain/interop workflow with reproducible commands and security/resource boundaries before expanding the one-stop-tooling idea. No universal package/toolchain support claim or new framework is implied. |

The separate [M3-001 native track](../../tasks/M3-001.json) remains in progress;
follow its [existing native delivery plan](native-delivery-plan.md), not a new
sequence. Actual-app nine-argument/byte-array invocation, host integration and
Windows native execution are missing capabilities, not repaired by scalar IR or
private Linux evidence. They are not newly imposed LOG-005 prerequisites; new
ABI/profile/backend scope still requires its own approvals. Broader language
features and self-hosting retain their existing roadmap/research owners rather
than becoming prerequisites for the first application. Physical-target claims
need actual hardware evidence, and [RELEASE-001](../../tasks/RELEASE-001.json)
still requires independent review before public release. None is certified here.

## Assessment review evidence

October10 gate/coverage continuation: `development-check.ps1` and default
offline `supply-chain-check.ps1` exit0 on both hosts. Development verifies72
enforced tasks,13 method controls,44 completion-classified tasks and8 dependency
controls. Supply-chain checks130 checksum-locked external packages, Apache-2.0
workspace declarations, immutable workflow action pins, weekly version-update
configuration and the deterministic SPDX record. No SBOM update, advisory scan,
legal opinion or new completion/approval. `bindgen.ps1 -Verify` also exits0 on
both:312 rules/obligations,55 diagnostics, graph
`7afbb48dadabc1289c8eee36742779a2681d4c0dcb86199db87c369161ec1f64`, Rust
bindings `0d2b1280f0020df2c01fa78164a687f763449d8c740abd8feacbd86118a4919d`.
Its authority-bundle version0.4.1 is not the unresolved PRO001 service-protocol
wording; consistency of generated bindings does not approve that contradiction.

The original Ubuntu workspace command is now terminal exit1 at log003_kernel:
138 pass,3 fail,38 ignored,5655.06s debug duration. Its three failures are the
already-reproduced framing/processing count literals and lifetime diagnostic
profile; current focused repairs pass separately. Preserve the failed old result,
not a retroactive full pass. Metadata and captured Running headers agree that
22 elaboration targets after log003_kernel had not started; those exact targets
are now running on each host, not a rerun of the heavy kernel or prior targets.
They are log_application, log_startup, log_stream_bindings, log_stream_driver,
log_stream_execution, log_stream_live, log_stream_source_boundary,
nominal_identity, output_abort, output_boundary, output_identity,
preflight_accounting, reference_call_snapshots, reference_inout_return,
source_arrays, source_elaboration, source_output, source_records_text,
source_unsigned, source_while, target and variant_payloads. Command:
`cargo test --locked --offline -p anvl-elaborate --test NAME` (one --test per
listed target) `-- --test-threads=2`. Original Windows workspace remains live.

The two22-target commands subsequently exit0 on Windows and Ubuntu. Ordinary
log application/startup/stream, nominal/output, reference-call/inout, source
array/record/text/unsigned/while, target-width and variant-payload regressions are
therefore covered in that named scope. Captured output is partially truncated;
do not infer a whole-group method count or count ignored measurement probes as
passes. These results and the three current focused kernel repairs supplement
the original run; they do not turn its failed executable into a clean full run,
complete LOG005 or certify all language features. No source changes are made
for this batch. Original Windows kernel and full Ubuntu trace remain live.

October10 native current-input renewal: the default
`pwsh -NoProfile -File experiments/native-backend-001/check.ps1` initially exits1
on both hosts. Fourteen closeout methods pass; two error on the stale SSA live
pin. Complete comparison finds exactly five changed origin inputs: SSA access
forwarding, runtime entry-local admission, semantic effect/float admission,
type/grouping and the independent model. Their current hashes match the separately
reviewed/tested assessment records; do not infer new behavior from hash renewal.
Update only those five `layout-live-inputs.json` origin hashes and its sole
`closeout/package.json` binding. No historical revision, contract, producer pin,
native campaign/result, comparison, SDK or owner approval is rewritten.

The same default gate then exits0 on both hosts:16 SDK drift controls,46 receipt
checks,16 closeout methods and recorded evidence admission. All26 checked frozen/
package artifacts remain byte-identical. Live-input hash
`9cc0457027f6170ff5bfb4e21d53096b306ee90fb7fa399c22d8e6b3cc63fa41`;
package hash `715fd56deb886aec8b4810cd2260362f0c741fb06a6a3f8880e072c55bf2b987`.
Existing stale/missing/false-status/path/owner/mutation controls remain in place.
This closes the current layout-pin bookkeeping drift, not fresh source-producer,
guest/native/SDK execution, actual app ABI/host/native Windows, performance,
resource/hardware/release or whole-repository qualification. The broader final
conformance/accounting/generated cascade and PRO001/Component decisions remain.
Record: `@fix/native-live-input-renewal/2026-10-10` in the assessment inventory.

The original Windows workspace subsequently terminates exit1 at log003_kernel:
138 pass,3 fail,38 ignored,0 measured,0 filtered,7231.41s debug duration. Failures
are exactly `framing::composition_compiler_capacity_boundary`,
`processing::compiler_capacity_boundary` and
`owned_service_keys_survive_input_scratch_and_group_replacement`, the same three
already-reproduced Ubuntu failures. Their current focused two-host repairs pass
at their separate source bindings; retain the original failed executable result.
Both original runs stopped at that executable, so the separately completed22
post-kernel targets and ten-package group supplement coverage, not a clean atomic
workspace invocation. No restart of unchanged long tests and no ignored/crash
probe execution. Record:
`@verification/original-windows-workspace-terminal/2026-10-10`.

October10 semantic/runtime schema gates: both existing readers exit0 on Windows
and Ubuntu, in stop-on-failure subprocess order with `CARGO_NET_OFFLINE=true`:
`tools/semantic-schema-check.ps1`, then `tools/runtime-schema-check.ps1`.
The representative Rust semantic graph/interface satisfy the current schemas;
node/component/definition identities match the independent v2 vector. Eight
wrong/downgraded executable identity-domain controls and two unknown-field
controls reject; four recognized generic digest domains accept. Runtime graph,
value, observation and repeat-role fixtures accept; seven old-version/malformed
operation/role/value/observation controls reject. A structurally valid self-edge
fixture is schema evidence, not proof that executable admission accepts it.

Cargo.lock and eight selected tool/schema inputs remain identical to the earlier
workspace input snapshot. The independent v2 vector script is separately pinned
at its current hash; the exact ten-input map is in
`@verification/semantic-and-runtime-schema-gates/2026-10-10`.
Test-owned temporary files only; no source/schema/authority edit, new framework,
native execution or renewed historical campaign. These are representative shape,
identity and fail-closed schema checks, not arbitrary program correctness,
semantic graph admission, full application/resource/physical/release or aggregate
foundation qualification. PRO001/Component choices, final current conformance/
accounting/generated cascade and the pending Ubuntu trace remain open.

October10 native bridge/P03 historical-reader cut: both default
`experiments/native-backend-001/check-bridge.ps1` runs exit1 before current P03
replay, because the original receipt's model pin is compared against today's
repaired `m1f_model.py`. Earlier phases pass on both:formatting,5 Rust bridge
methods, strict Clippy/build,12 source/target cells with60 agreements and32
response faults,36 lowering texts and288 malformed-SSA rejections. The unreached
remaining bridge/host/layout controls are not passes.

Nine other retained historical pins match; immutable revision
`ec9216086f957bfa0d928dbeb66aa6242f1b96db` supplies the exact original model
bytes. Minimally add an input-hash reader hook to the shared `test-p03.py`
checker, retaining current-file hashes by default. `test-p03-current.py` reuses
the existing immutable Git reader for the model and repaired checker itself;
all other eight pins must still match their retained files. No substituted
digest or original receipt rewrite. Both hosts pass the existing
`--test-validator`:positive historical admission, two current-byte substitution
controls and incomplete-current rejection. Reader/caller hashes at the source-replay checkpoint are
`5cb29282fe5217c655d6493a41fe428550c3db8ab517f36d50eb40ebe852e873` /
`ca2ca9d122ed367682931062e9304fd3a473b4c91b35e02d1b020be633a5a56b`.

The existing bounded P03 `--capture` mode only prints a fresh report; it does not
rewrite any record. It exits0 on both hosts:26 cells,1058 source/SSA/current
independent-model agreements,26 deterministic replays,54 response faults,three
malformed process inputs and zero native executions. Host reports agree except
for the platform-specific producer digest. Frozen source hashes/case counts are
unchanged, but all26 SSA hashes and14 observation hashes differ from the old
current baseline; do not blind-rehash that baseline or call it a current replay.
Current stream:`ca142422a1d428c90a5139b6cdaa59c032a633d664da3697a79b6f6e407660e1`.
The historical receipt and prior current companion remain byte-identical. Its
96-input old inventory has35 previously identified drifts plus the reader edits/
inventory changes; renew it case-aware with the final authority/conformance/
accounting cascade, not repeatedly before pending PRO001 alignment. The full
bridge gate is therefore still incomplete. This source/reader evidence is not
fresh SDK/guest/native/app ABI/host/native Windows, physical/resource/performance/
hardware/release or whole-language qualification. Record:
`@fix/p03-historical-current-input-reader/2026-10-10`.

A final CLI-validator-only assertion also checks that the shared default reader
rejects the exact stale model pin in current mode. Focused `--test-validator`
controls pass both hosts after this edit; final caller hash is
`5c60438c0c15e7f91ffafedde156e2d02d2d12ab527ffe58d948da60101de272`. The bounded source replay above
predates this final test-only edit. Its capture/producer logic is unchanged;
do not rerun the corpus merely for a hash-only freshness claim or present the
old companion as a renewed current gate.

October10 layout bridge/historical-reader continuation: both
`check-layout-bridge.ps1` commands first exit1 at the repaired P03 reader's
current bytes after formatting,4 Rust methods and strict Clippy/build. The
existing closeout historical-controller test is extended with its literal
original SHA256; it fails first on both hosts. Add the P03 reader to the existing
immutable-controller policy, without editing frozen results.

The source/emission phases subsequently pass on both hosts:18 frozen cells,
306 complete observations,18 exact replays,40 transport faults,three process
rejections,two codec/emission checks and54 mutation texts; zero native executions.
Original producer-coupled78 malformed-SSA cases remain recorded evidence, not a
fresh rerun. Source-record24 corruption controls pass. The final historical
layout receipt then correctly refuses the current SDK/controller bytes; the
complete pin comparison identifies only `local-sdk.json` and `native.py` drift.
Add an actual-receipt positive/control test before changing its reader:it fails
on both hosts. Use the exact `local-sdk-before-part33.json` and immutable
`native.py` content, retaining strict checks on all other inputs. Two live-byte
substitution controls reject. Both retained-layout checks then pass, including
31 corrupted records and local artifact replay where present. Their108 binaries/
1836 observations/query/mutation counts are historical, not new execution.

One complete74-distinct-input scan finds the remaining affected consumer of
the repaired layout reader. Extend the existing literal-original-hash test
fail-first, then its immutable-controller policy. Final default
`experiments/native-backend-001/check.ps1` exits0 on both:16 SDK drift controls,
46 receipt checks,17 closeout methods and recorded evidence admission. Only the
current package reader/test bindings are renewed; all24 protected artifacts
remain unchanged. Final reader/test/layout-receipt/package hashes:
`5f224b70918548da46c55e4ef6b7f55d80d52e870282e49237cef04e201cfdc1`,
`2d12c9c2d5e4db799852f35725b1e8e1483e37aecf5e84a71598d1e58aa70cdd`,
`38f3fd685f78c9406941f7c5d7212c60ec48fd6f28ab31db56b964adb42d462e`,
`ed7d6c02b6fccdb4957cad683edd57c90792e8b6e4fcd65e120fbbffad8a52a0`.

Preserve original failed aggregate attempts. Current source/emission phases and
the repaired final receipt step supplement their coverage; do not label this
an atomic new aggregate run. Last changes affect only record readers/tests,
not unchanged producer/capture/emission logic; no duplicate source replay for
freshness. No fresh LLVM/SDK/native guest,actual app ABI/host/native Windows,
physical/resource/performance/hardware/release or whole-assessment qualification.
P03 current companion,PRO001/Component choices,Ubuntu trace and final coherent
conformance/accounting/generated cascade remain open. Record:
`@fix/layout-historical-controller-and-sdk-readers/2026-10-10`.

October10 current host bridge continuation: inputs-only fails first on both
hosts at the old model pin. Renew only the current model hash to the separately
qualified repaired model; the next original-origin check then fails on both.
Use actual immutable Git bytes for the original model, like the already-reviewed
build path, retaining current-file hashes in the live map. Add a current-model
downgrade control. The host build subsequently fails first on both at its frozen
model equality guard; permit this second reviewed live path while retaining
actual-file hashing and original equality checks for every other origin. Renew
only the corresponding current caller/build pins; frozen contracts/results stay
unchanged.

The actual historical host receipt regression fails before its reader fix:
the three drifts are archived SDK,`native.py` and `host-native.py`. Use the exact
pre-part33 SDK and immutable controllers, not new hashes in old outcomes. Three
live-byte substitutions reject. Verify its captured-reader consumer against the
literal original hash in the existing fail-first closeout policy test.
Both full `check-host-bridge.ps1` runs then exit0:formatting,3 Rust methods,
strict Clippy/build,12 logical W32/W64 cells,2052 independent observations,42
transport faults,three process rejections,current-export emission/session/
mutation and recorded evidence checks;zero native executions. This qualifies
the private host bridge, not the missing ANVL native-host integration.

That source-replay checkpoint's caller hash is
`946e125f4e31c5c8932cca7915554376cfd7a426d723d116a16d40ddf70904b0`, with live map
`9f3954bbb99a8438ab9cd446653929e38ed89c8d377c7063d052eec1f3377fda`.
Its JSON incorrectly underreports the8 completed input controls as7. The exact
counter test fails first on both (None!=8); return the number of completed
rejections from the existing helper and use it in both outputs. An initial
patch-context mismatch changes no source and is corrected. Final preflight8
controls and default recorded-native gate19 closeout methods,16 SDK drift
controls and46 receipt checks pass both hosts. Do not repeat the unchanged2052
source replay solely to repin this final counter-only change or rewrite its old
7-field report. Final caller/live-map/build/receipt-reader/closeout-reader/test/
package hashes are in
`@fix/host-live-model-and-historical-sdk-readers/2026-10-10`; final caller is
`ea8db59e50d4f6af1e627accba9ebe0f61781ab5a4ca9482f17ed5057e9d1c6a`.
All24 protected artifacts and the original host-native receipt remain unchanged.

This is bounded private source/codec/text and retained evidence, not fresh
LLVM/SDK/native guest,actual application ABI/ANVL host/native Windows,physical
stack/memory/performance/second hardware/release or whole-language qualification.
Owner approval,grants,SDK,runtime/model/authority and ceilings are not changed.
P03 current companion,PRO001/Component decisions,Ubuntu trace and final coherent
conformance/accounting/generated cascade remain open.

October10 remaining native bridge tail: the stale P03 current companion had
stopped the aggregate before these independent checks. Run only that previously
unstarted sequence on both hosts; it exits0. Current P03 call admission accepts
26 exports and rejects46 malformed SSA variants;78 emission texts remain
deterministic with conservative attributes. Its codec checks1058 complete
observation encodings and rejects22 malformed/noncanonical frames. P02 domain/
accounting checks literal65536 ordered pairs and7 record controls,not millions
of new native executions. Default P04 and batch controller tests pass4 and8
methods per host; no qualification/source/native mode is requested.

The actual scalar/call historical receipt positive tests fail first in both
subtests on both hosts. Complete pin comparison finds only the SDK and repaired
controllers (scalar:`native.py`/`test-native.py`;calls:`native.py`). Use the exact
pre-part33 SDK and immutable controller bytes, retaining all other current-file
pin checks. Five live-byte substitution controls reject. Their captured-reader
consumers are covered by literal-original-hash fail-first tests and the existing
immutable-controller policy. Renew only current package reader/test bindings.
Both historical scalar23 and call15 corruption/local retained-artifact checks
pass; the changed default native gate exits0 both:20 closeout methods,16 SDK
drift controls and46 receipt checks. All24 protected artifacts remain unchanged.

Historical scalar/call counts are still dated execution evidence,not newly run.
Correct a stale call-reader console suffix so the original call-only pending
status is not presented as current host/layout support. Last CLI15 controls pass
both hosts after that console-only edit; other read/capture logic is unchanged,
so no duplicate source or full closeout replay. Final reader/consumer/package
hashes and exact commands are in
`@fix/native-bridge-tail-and-scalar-call-history/2026-10-10`.
The original aggregate bridge failure is preserved; P03 current companion still
needs final case-aware renewal. This tail is not a clean atomic aggregate,
new LLVM/SDK/native guest,actual app ABI/ANVL host/native Windows,physical/
resource/performance/second hardware/release or whole-language qualification.
PRO001/Component decisions,Ubuntu trace and the final coherent conformance/
accounting/generated cascade remain pending.

The original Ubuntu navigation process now terminates exit0. Its design
constructor reported207 handbook references,449 Markdown inputs,49 decisions
and84 task states. The completed trace constructor reports schema
`anvl-traceability/1`:412 Markdown pages,1169 linked files,397 research files,
34 capability records,9 prospects,10 batch routes,281 code files,200 exact-change
mentions,81 declared-scope-only,9 pending quality tasks,8 watchpoints,7 stale
watchpoints and12 unverified host artifacts. These are metadata/navigation
counts,not features implemented or scientific qualification.

The seven stale-before-reuse watchpoints are the two trusted-type-restored maps,
two metadata-reuse receipts,two September30 SSA requalification receipts and
the P03 current companion. Preserve their original dates/bindings;do not blind
rehash them as new behavior. The layout live map's inputs-match label is only
binding evidence; its separate current18-cell source/emission qualification
above is not inferred from that label. Windows's original constructor already
completed; its dictionary Select-Object output lost trace metrics,not execution.
This live read-only scan spans source/document updates,not an immutable final
baseline or a full prose/behavior audit. No restart or generated-file write.
Final coherent cascade and PRO001/Component choices remain. Record:
`@verification/navigation-constructors-terminal/2026-10-10`.

October10 remaining gate reconciliation: runner-check/test/receipt scripts retain
their recorded hashes; reuse their passed two-host callers rather than repeat
them. The current runner Rust test gate separately passed after the local fixture
lint exception. Task-closure and slice-receipt readers/controls also match their
already reviewed and tested hashes; their dated coverage is retained.

Run the full existing matrix fault suite, extending the earlier four selected
controls: `python -B tools/test_language_matrix.py -v` on Windows and `python3`
with the same arguments on Ubuntu. Both exit0 with17 methods (0.014s/0.018s test
time). Unknown/absent/positive, parent-child support, duplicate/orphan/source/date,
stale-view and bounded ANVL evidence controls pass. Producer/test hashes remain
`3d3493fb5a44bbbda390366233790b5e89548fc460566387ba1ed49a445bd0da` /
`3319002c8e6db782aeb7b640f12b70871d8ccc1407c244efb7597981bcd2855e`.
These are in-memory fixture controls, not new comparative research, implemented
language features or renewed generated records. No source repair/new framework,
snapshot/authority write, full aggregate replay or Component crash diagnostic.
The existing matrix inventory rows record this coverage. PRO001/Component owner
choices and final case-aware conformance/accounting/generated closure remain.

October10 front-end/current-example gate batch: run the existing source,lexer,
tree,parser,formatter,incremental,resolver and type conformance entrypoints from
`tools/` with offline Cargo,each isolated through `pwsh -NoProfile -File`.
Both hosts exit0:7,9,3,10,8,7,7,47 cases respectively,total98 per host.
Their current compiler inspectors compare stored expectations and repeat outputs;
this does not promote the stale global conformance manifest or prove full feature
coverage. The416 selected Cargo/Rust/schema/case/entrypoint inputs stay unchanged.

The next artifact gate genuinely fails on both hosts. Isolate two stale fields in
`examples/quickstart.executable-manifest.json`: dependency-lock and semantic-
configuration hashes,not the target/profile/capabilities/allocation policy/source.
The current documented quickstart check/run first returns literal `checked: main`
and `42` on both hosts with locked/offline Cargo and its existing explicit
100000,10000,128 admission allowance. Align only the two current-example hashes
to the existing accepted graph and lock; no authority/schema/policy/ABI change.
The unchanged artifact gate then exits0 both with missing-assurance rejection and
the explicit allocator-budget alternative. These are declarative contract/fault
checks,not physical allocation or native/whole-runtime assurance qualification.

Across422 selected inputs only the current example manifest changes. Gate/example
hashes,original stale values,commands and limits are recorded in their eleven
existing inventory rows; no new receipt framework,file or frozen-result repin.
PRO001/Component owner decisions and final coherent case-aware current closure
remain open. No full aggregate restart or disabled crash probe.

October10 SSA gate-mode/current-artifact batch: diagnostic/change controllers
retain their previously passed hashes,so reuse that evidence. Fully read
`tools/ssa-conformance.ps1`, `tools/ssa-differential.ps1` and their existing
aggregate callers. Their SkipRust paths do not execute Rust, yet report a verified
canonical artifact or27 generated agreements. Two independent mode-message
assertions genuinely fail on both hosts. Change only each final reporting string:
declared corpus metadata and the actual execution-skipped flag; no branch,fixture,
schema,compiler or execution-mode change. Both assertions then pass both hosts.

Separately run each real SSA artifact binary twice with locked/offline Cargo,
without repeating already-passed Rust suites. Both hosts exactly match frozen
canonical JSON and repeated bytes. The same-target diamond artifact has2 blocks,
2 edges,4 values,2 instructions,0 effects and alternate-dominance agreement.
The differential generator has27 valid/generated reference-SSA agreements,
0 disagreements,19 success/6 panic/2 branch counters,deterministic replay and
a4->1 deterministic seeded reduction control. Metadata declares28 tests or
40 obligations/22 pairs; it does not imply those were executed in SkipRust mode.
Dependent-engine agreement and these bounded artifacts are not whole-SSA,
physical-resource,OS/native or release qualification. Of427 selected inputs only
the two message strings change. The existing two inventory rows bind commands,
hashes,fail-first/green evidence and limits; no new framework/file or frozen repin.
PRO001/Component owner choices and the coherent final current closure remain.

Earlier Ubuntu trace waiting diagnosis (now terminal,not a current blocker):
the long scan was live,not a failure or pass. Read-only process
inspection confirms PID19926 is the owned encoded design/trace script; at the
sample it had2786s elapsed/185s CPU/about178MiB RSS. A worker waits in
`p9_client_rpc`, and /mnt/c reports v9fs. This points to mounted-drive I/O wait,
not a measured compiler hotspot or a confirmed reader-code defect. Descriptor
inspection found no stable repository descriptor; one disappeared during the
read, so no particular blocked filename/cause is asserted. An initial shell
quoting error executed no diagnostic and was corrected. Do not restart the
confirmed-live job merely because observation timed out or invent a code fix.

October10 owned-key lifetime witness repair (`anvl-elaborate`): the broad Ubuntu
run and exact Windows/Ubuntu reproductions fail before execution at
`LimitExceeded(ProvenanceRecords)`. The whole current kernel plus this longer
caller outgrows the old4096 semantic diagnostic profile; this is not evidence of
an aliasing defect. Only `check_owned_lifetime` now uses the existing
`framing::composed_limits(8192,8192,8192)` for initial compilation and reference
recompilation/replay. The old profile must still reject with its exact error on
both logical targets. Preserve admission2M/10000/depth128, reference128M and
SSA16M logical-element allowances, other budgets and the original ANVL literal
conditions: saved `api`, replacement `xyz`, and untouched input/storage anchors.
No product defaults, runtime/compiler implementation or authority changes.

The exact ordinary lifetime method exits0 on Windows and Ubuntu, each executing
reference and SSA for logical W32/W64. Changed-target strict Clippy and Rustfmt
pass. Source hash
`f9e6136de252c436c7c53047a470b5155f8099d395cba30ee1e365a268e0de87`.
The older ignored capacity probe is not run or promoted; its dated executable-node
diagnosis is not a current semantic-profile result. Broad pre-repair invocations
remain separate; their failure is not retroactively rewritten as a pass.

October10 non-Rust plumbing gates: `schema-check.ps1`, `progress.tests.ps1`,
`design-check.tests.ps1` and `traceability.tests.ps1` all exit0 on Windows/Ubuntu
in a stop-on-first-failure sequence. Schema checks report22 schemas/110 checks,
3 cross-checked registries,22 experiment manifests,49 decision reviews and34
frontier triggers. Design fixtures retain21 specific stale/invalid rejection
controls; Ubuntu also verifies distinct case-sensitive names, both drift controls
and literal-backslash filename rejection. Progress/trace fixtures preserve literal
anchors/hashes, path/write containment, scoped/exact ownership and stale/missing/
duplicate/unverified-data rejection. Those small fixture results are not a fresh
production progress/trace view, whole documentation/prose qualification or PRO001
authority approval. Only test-owned temporary fixtures are written; no repository
snapshot/matrix/progress/trace generation, task completion or approval changes.

October10 current navigation/handoff reconciliation: existing read-only
`Get-DesignSnapshot` succeeds on Windows and Ubuntu with207 handbook references,
449 Markdown inputs,49 decision links and84 task states. These are structural
input counts, not prose correctness or implemented-feature counts. The existing
Windows `Get-TraceabilityReport` completes with exit0; its ad-hoc output projection
discarded dictionary fields, so trace metrics were not captured or claimed.
The corresponding Ubuntu trace scan is still live (session62580), not a pass.
No generated snapshot, matrix, progress or trace record is written; the pending
authority/conformance migration still precedes that final coherent refresh.

The Current execution handoff now orders existing log delivery, broader alpha,
Performance Lab feedback and bounded FORGE work, with the separate accepted M3
track and release/hardware gates explicit. Current task cards independently show
LOG002/003/004 and M3001/RELEASE001 in progress, LOG005 planned. README now reflects
M3001's actual in-progress state without promoting native app/host/Windows support.
Eight literal local routes and six literal task states pass the changed-section
check; the added alpha owner link and its literal heading also pass. That heading
is linked back to this owning plan so it remains usable when Current execution is
copied into PROGRESS. An initial harness call incorrectly treated a third-level
heading as Get-ProgressSection's second-level section; this setup error was
corrected, not counted as a repository defect or manufactured red-first result.
No completion, approval, implementation scope, archive/deletion or commit changes.

October10 remaining Rust package gate: both original workspace invocations had
only reached change, diagnostic and elaborate. Run the other package group without
restarting those jobs or repeating the just-verified native/runner groups:
`cargo test --locked --offline --workspace --exclude anvl-change --exclude
anvl-diagnostic --exclude anvl-elaborate --exclude anvl-native --exclude
anvl-runner --lib --bins --tests -- --test-threads=2 --skip
diagnose_deep_component_type_admission`. Windows and Ubuntu exit0 for the ten
selected packages (host, resolve, runtime, semantic, service, spec, SSA, syntax,
type and Wasm). Captured output is truncated; do not sum its surviving suite
summaries into a whole-group test total or rerun only to recover counters.
Ignored/instrumented/pinned-engine tests are not promoted to passes; the known
Component crash probe is explicitly filtered. This completes the named ordinary
package gate, not the remaining elaboration targets, opt-in engine/SDK or resource
qualification, non-Rust repository gates or the whole assessment.

First new batch completed: `anvl-spec`; read `crates/anvl-spec/src/lib.rs`,
`tools/bindgen.ps1`, selected verification paths in `tools/specgen.ps1`,
`scripts/check.ps1` and generated/lexer consumers. Risk: generated bindings may
be stale or emit invalid Rust strings while internal-consistency tests stay green.
Discriminators: literal escape fixtures, existing `bindgen.ps1 -Verify`, scoped
Rust spec tests and registered-spelling lexer consumer. Finish with findings,
minimal reproduced repairs, dated two-host results and declared review limits.

Result: `ConvertTo-RustString` printed `.ToString(...)` inside its Unicode escape
instead of evaluating the integer's hex conversion. An independent U+000B literal
reproducer fails; a mixed literal/empty-string regression added to the existing
`-Verify` path also fails before the one-line fix, then passes. It covers NUL,
tab/LF/CR, three other controls, quote/backslash, accented text and a surrogate-pair
character. [Rust escape syntax](https://doc.rust-lang.org/reference/tokens.html#unicode-escapes)
and [PowerShell expression interpolation](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_quoting_rules)
support the exact expected spelling; no alternative serializer or dependency is
needed. The full binding producer and small Rust export/test module were read;
the large authority generator/generated data and lexer were reviewed only at the
named producer, verification and consumer cuts.

Windows and Ubuntu each pass two spec tests and one registered-spelling lexer
test. Executing the existing literal regression and `Build-Bindings` in isolation
also passes on both: generated Rust retains SHA256
`b90c4e8195f069cf1b9e4db5acbbdfd1db183edf7d4ccb5e061b068dc988d422`.
This is correspondence to the current on-disk authority, not authority freshness.
`pwsh -NoProfile -File tools/bindgen.ps1 -Verify` stops earlier in `specgen.ps1`
with `Authority asset is stale or modified: spec/spec-graph.json`.
A complete current normative-asset hash scan identifies one changed decision:
0042's already approved October8 preflight amendment. The graph still pins
`652aa43f...`; current decision bytes are `45808aa1...`, matching the prior
repair record. Authority/graph/generated bindings are left unchanged; reconcile
that approved amendment's generated metadata and affected current consumers
before claiming the full gate green. Earlier failed receipts remain untouched.
One AST-selector setup error and two WSL transport/PATH setup failures were
corrected; they are not ANVL failures or passing checks. No native campaign,
performance claim, full repository gate, deletion, commit or push.

October9 continuation (October10 UTC): `anvl-diagnostic` bounded review now covers
authority/completeness values, public span construction, report/origin/causal and
repair validation, resource counters, one-way LSP/SARIF projections, all existing
report tests, the conformance binary/gate and the actual syntax normalization
consumer. Library review is at these named cuts, not a whole-crate theorem. Keep
the typed implementation, tests, schema/decision and dated model inputs together;
no deletion or relocation is justified.

Four confirmed existing-contract defects were repaired in the shared library:
publicly constructed reversed spans could reach origins or panic in replacement
subtraction; conflicting same-identity snapshots could pass editor admission and
select stale text; canonical-size accounting omitted fact payloads; message/fact
nesting was absent from report depth accounting. Five focused targets fail first
(two span targets, one projection, one byte and one depth target), then pass after
small guards and reuse of existing depth/count/render helpers. Valid empty spans,
identical duplicate snapshots, a300-byte fact and exact depth2 remain accepted;
a6000-byte fact under4096 bytes and depth2 under limit1 are rejected. No ceiling,
public schema, source-language semantics or authority change.

Final Windows/Ubuntu report suites pass16 methods each, one actual syntax
normalization test each, and the existing deterministic conformance gate.
The conformance output agrees exactly between hosts (report ID
`07777c83fbb5cc7d05bb3fcb11034794f0e3e2fa39d44d05dcc8b8b5de7ae379`;
canonical counter751, LSP193, SARIF261). Rust formatting passes. One initial
usize/u64 compilation error is fixed through the existing checked-count helper;
its Windows/Ubuntu failures are not passes. The final small-payload control is
additionally checked after the last test edit. No performance superiority claim.

Limits: frozen48-case/30-mutation ID membership is an inventory test, not fresh
execution of all those cases or mutants. The dated envelope checker validates
its original11-test receipts; preserve them instead of repinning history to16.
Canonical/projected counters are structural accounting estimates, not exact
serialized-wire byte bounds. Raw typed vectors and recursive message visitors
remain caller-owned and are not a physical-memory/hostile-input containment
certificate; receipts are trusted-producer previews, not application authority.
Full compiler/real editor/actual transaction/release and aggregate qualification
remain separate. Source and record bindings are in the existing inventory.

October9 continuation (October10 UTC): the paired `anvl-syntax`/editor-position
cut reviews source UTF8/BOM/newline admission, lexer byte limits and selected
Unicode/literal recovery, parser lexical admission/operation/node/depth fallback,
green tree totals/builder/path-copy failure handling, formatter output/operation
limits, and incremental edit validation/reuse. Exact implementation paths are
`crates/anvl-syntax/src/{lib,lexer,parser,tree,formatter}.rs`; selected inspect
CLI, compilation-pipeline and service parse callers are included. Existing test
families supply literal layout/operator/error expectations and accepted/rejected
controls, not just agreement between dependent implementations.

Two editor tests fail first: bare CR reports the wrong line, and an offset inside
CRLF is accepted. `anvl-diagnostic`'s shared private converter now treats LF, CRLF
and bare CR consistently and rejects the unrepresentable interior offset. Literal
positions test all three negotiated encodings, mixed line endings, multibyte
scalars and valid empty boundaries. This uses the existing `invalid_text_boundary`
failure, not a new protocol version or diagnostic code. The primary
[Microsoft text-document implementation](https://github.com/microsoft/vscode-languageserver-node/blob/main/textDocument/src/main.ts)
and [LSP line-ending contract](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_specifications/specification-3-14.md)
resolve the named conversion uncertainty; no further language comparison is
needed. Raw `SourceText::position` byte-boundary behavior is unchanged.

Two parser admission tests also fail first: an encoding-rejected source can be
paired with an accepted lexical stream, and another source's `>>` token can split
inside a Unicode scalar and panic. Reject the source at the public parse entry
and compare fixed token spellings through the existing generated registry in
the existing lexical-input validation pass. No extra lexing, source copy/hash,
dependency, language feature or numeric ceiling. The original valid nested
generic and warning-only bare CR source remain accepted. Identifier/literal/trivia provenance is still a caller
obligation; this guard is not a complete authentication of arbitrary lexical
streams. Production compilation/service callers lex the same admitted source.

Existing tree and formatter tests now also distinguish exact from one-below
limits: literal tree totals8 bytes/9 elements/depth3, root replacement rejection
without altering the old tree, and literal canonical output at its exact byte
ceiling. Windows/Ubuntu syntax suites pass43 methods each (one manual performance
test remains ignored); the final changed tree/formatter methods are replayed on
both after the last edits. Final report suites pass18 methods each. These are
functional results, not a new performance or release claim.
Three affected real consumer methods pass on each host: source elaboration's
literal42/exact-graph test, production compilation's frontend exact/default
capacity test (both32/64-bit targets), and the service parse/snapshot quarantine/
resynchronization transcript. Final warning-only source acceptance is replayed
on both after its last test edit; formatting passes. No full service/compiler
suite or aggregate gate is inferred from these three selected consumers.

Review limits: public tree iterators and temporary allocations precede some
logical-limit checks; SourceText constructs its line map before the lexer limit.
Fallback construction, recursive parser/reuse/signature visitors and full reparse
followed by structural grafting are not physical-stack/memory/linear-time
certificates. Compiler source-size admission and service ingress provide separate
caller bounds; preserve their scopes. Generated/property and clean-parse agreement
checks complement literal/failure controls, but are not independent proofs of
the whole language. Keep implementation, tests and fixture together; no removal
is justified. Current source bindings and affected-consumer results are recorded
in the existing assessment inventory; dated16-method/11-method diagnostic receipts
above remain historical, not repinned to18.

Next bounded review at the syntax checkpoint was `anvl-resolve`; that review
and its affected downstream admission checks are recorded below. Generated-view refresh and aggregate gates
belong to stages4/5, not repeated whole-repository validation after each small fix.
The graph-freshness repair is a separate current-input follow-up, not permission
to revise decisions or repin historical outcomes.

October9 continuation (October10 UTC): the bounded `anvl-resolve` review covers
explicit graph/source admission, exact package/module keys and source identities,
symbol/variant collection and normalization, visibility/import collision guards,
the ordered binding worklist and grounded/ungrounded cycles, trusted log-stream
asset classification, pinned Unicode skeleton helpers, and the six existing
logical resource limits. Read implementation/caller/test cuts in
`crates/anvl-resolve/src/lib.rs`, its inspect CLI, both resolver test families,
and selected syntax/type/service/compilation consumers. This is not a package
manager, complete identifier-security engine or whole-compiler certification.

Three existing-contract defects are reproduced and repaired:

- The worklist announced only public exports, leaving a private same-module
  alias chain unresolved in adverse alias order. Announce each newly installed
  binding; lookup still enforces module visibility. Private alias chains settle
  without leaking private bindings. A16-alias adverse chain has an independently
  counted51-operation boundary (50 rejects); no counter ceiling or whole-graph
  rescanning is introduced.
- Complete/unrecovered parser status alone concealed lexer errors from semantic
  analysis. Carry the already-computed lexical-admission fact in `Parsed` and
  check it in resolver analysis, type analysis and both service compilation
  entry points. The service now returns actual L1010/L1012 errors without
  semantic facts; valid typed holes remain analysis-only. Parser-budget fallback
  retains honest lexical status. An independent downstream fault control uses
  matching source bytes but different lexical-admission facts: removing only the
  type guard makes its regression fail, restoring it passes on both hosts.
- A public alias could expose a never-public declaration, directly or through
  a private alias. Preserve original declaration visibility through existing
  bindings and reject the reexport with N2005; private targets stay inaccessible
  to other modules, while public declaration/reexport controls still resolve.
  This repairs [Decision0015's private-declaration contract](../../spec/decisions/0015-hermetic-module-resolution.md)
  with one private fact per binding, not repeated graph-wide identity searches.

Four focused targets fail before their fixes (private aliases, resolver lexical
admission, service lexical-diagnostic preservation, and private reexports).
The separate type-guard ablation also fails then passes after restoration. Initial
fixture setup errors (an absent test helper and imports placed after an item)
were corrected before counting the actual resolver failures. Existing
Decisions0015/0016/0018/0033 supply identity/privacy, bounded analysis and service
contracts; no new syntax, authority, public schema, dependency or stable ABI.
There is no new performance-superiority or physical-resource claim.

Final resolver suites pass29 methods per host; one release measurement remains
ignored. At the lexical-admission checkpoint, the existing32-method type family,
39 service protocol methods and9 parser methods pass on each host (three service
measurements/history probes remain ignored). The additional type guard control
passes separately on both after its last edit. After the final privacy repair,
real generic-import, service-analysis and log-stream type/materialization
consumers are rechecked; this last family validates profile shapes/imports, not
external-function execution or I/O permission. Formatting passes. Earlier full
consumer-family results are dated checkpoints, not claims that every consumer
family was rerun unchanged after the later privacy-only repair.

Limits: metadata validation, trusted Unicode initialization, tree/variant/import
collection and source snapshot materialization include work/temporary storage
outside the six logical counters. Symbol lookups on published slices remain
linear; the worklist does not establish whole-pipeline linearity, physical memory
or stack bounds. Exact asset/ID test vectors complement dependent-engine checks
but do not independently certify the whole resolver. Same source bytes do not
authenticate arbitrary caller-supplied lexical streams. Keep implementation,
tests and pinned assets together; no removal or historical repin is justified.
That resolver checkpoint handed off to `anvl-type`; its completed bounded review
follows. Stages4/5 remain pending.

October9 continuation (October10 UTC): the bounded `anvl-type` review covers
canonical types/IDs, bidirectional values and generic evidence, generated operator
selection and literal metadata controls, inline-storage summaries/cycles, constant
evaluation and expanded repeat accounting, affine initialization/joins/cleanup,
normalized access reservations and release, effect propagation/declared bounds,
and pattern constructors/usefulness/counters. Implementation cuts are in
`crates/anvl-type/src/lib.rs`, `const_eval.rs`, `ownership.rs`, `effects.rs` and
`pattern.rs`; selected independent and failure-boundary tests are bound in the
existing inventory. Real compiler stage-limit/source elaboration, trusted profile
materialization and editor analysis consumers are included. This is named
risk-selected review, not line-by-line certification of the entire component.

Three existing-contract defects fail their focused regressions before repair:

- Symbol recognition did not consistently enforce the exact SID spelling at
  canonical/equality/generic boundaries. Reuse one recognizer for the fixed
  `s:sha256:` prefix plus64 lowercase ASCII hexadecimal digits; malformed lengths,
  uppercase and nonhex characters reject, while valid controls still work.
- A failed canonical serialization was represented as response-limit-plus-one.
  With an explicit `usize::MAX` response ceiling, saturation allowed an invalid
  generic result to be accepted. Reject serialization failure directly, retaining
  the existing depth-limit and T3001 behavior; a valid primitive result still
  accepts under the same ceiling. No new ceiling or diagnostic code.
- Constant resource charges saturated rather than rejecting integer overflow.
  Use the existing checked-add house pattern for all four charged counters. A
  small preseeded unit fixture accepts the exact maximum, rejects the next charge,
  and checks K6104/nonacceptance without allocating huge inputs. Remove the now
  redundant repeat-only overflow check; expanded node charges remain unchanged.

The guide's SID/canonical/resource contracts and Decision0018 are reused; no
new semantic policy, dependency, public schema or stable ABI. An initial wrong
test-helper API was corrected before the real fail-first result and is not a
compiler defect. This batch adds three test methods with literal malformed/valid
inputs, exact arithmetic boundaries and acceptance expectations, not a new test
framework. Existing direct operator cases are independent of generated lookup
tables; generated-table sweeps are internal consistency, not independent proof.

Windows and Ubuntu each pass the152-method type suite at the repair checkpoint.
After the final valid-input controls, Windows replays the35-method canonical/type
family and shared-counter test; Ubuntu runs the full152-method suite. The final
duplicate-guard deletion is checked by13 repeat tests plus the shared-counter
test on each host. Compiler consumers pass10 stage-limit,7 source-elaboration,
6 trusted-profile shape/materialization and2 editor-analysis methods per host;
one frontend diagnosis remains intentionally ignored. Formatting passes. These
are dated scoped checks, not an aggregate repository gate or live external I/O
qualification; unchanged families are not repeatedly rerun merely for freshness.

Limits: recursive visitors/materialization and canonical serialization can use
temporary memory/work before or outside logical quotas; no physical-memory,
stack, benchmark or whole-pipeline complexity guarantee is established. Overflow
facts report `usize::MAX` as a lower bound, not the unrepresentable exact total.
Storage-cycle helpers are not complete public nominal-schema validation. Arbitrary
caller-supplied lexical streams still require provenance discipline. Retain the
implementation and distinct operator/value/flow/access/effect/pattern oracles;
no archive/removal is justified by this review. Frozen outcomes and census
metadata are unchanged. Next: `anvl-semantic` admission/provenance/materialization
and its real compiler/runtime handoffs. The remaining component areas and stages
4/5 stay open; generated-view reconciliation is intentionally grouped there.

October10 bounded `anvl-semantic` review: inspect descriptor/context parsing,
arena indexes and retained failures, provenance deduplication, checked counters,
canonical transcripts/SCC identities, public interfaces, source/profile/target
matching, expression classification/payloads/span selection, graph projections,
and closed-type comparison/substitution/Copy validation. Named source/test cuts
and current bindings are in the existing inventory; callers include source
elaboration, runtime/SSA admission, native layout and editor semantic queries.
This is risk-selected review, not whole-file correctness certification.

Three existing-contract defects were reproduced and minimally repaired:

- Plain closed-type validation admitted unsorted/duplicate/oversized function
  effects although comparison and substitution rejected them. Apply the same
  canonical three-effect set check, including nested containers and phantom
  generic arguments. All eight valid sets retain literal2-node acceptance and
  1-node rejection; both target widths are checked.
- The canonical transcript encoder minted graph/interface identities for those
  malformed effects. Reject them in the shared encoder before publication, rather
  than inventing a new normalization or digest domain. A valid function node's
  hash matches separately framed literal fields; retained v2/prelude/shape vectors
  still pass unchanged.
- Contextual integer spellings of floating-point values lost their literal
  payload. Valid f32 functions returning1 versus2 received the same exact subject
  (payload omission, not a SHA-256 collision). Preserve the checked value as
  explicit IEEE bits. Literal-byte tests cover1 and powers at f32/f64 precision
  boundaries; real source tests distinguish1/2 and equate1/1.0 at both target
  widths. Previously incorrect identities for this case must not be reused as
  exact current identities; no frozen receipt or expected hash was rewritten.

Four focused fail-first methods detect these defects; one initial wrong fixture
constructor was corrected before the real failures and is not a compiler defect.
Five test methods were added in existing families, with no new framework/file.
Decisions0026/0027 and0028's inspection/execution distinction are reused. The
numeric choice was checked against the [Rust integer-to-float cast contract](https://doc.rust-lang.org/reference/expressions/operator-expr.html#expr.as.numeric.int-as-float):
the checker already requires exact representability, so a standard direct cast
preserves the admitted value. Decimal reparsing adds work; a custom converter
would duplicate the standard operation without changing this checked result.
Literal IEEE/source controls discriminate the selected implementation; reopen
if those controls disagree or representability policy changes. No new dependency,
semantic authority, schema, ABI, numeric ceiling or floating-point execution
feature is introduced.

Final Windows/Ubuntu semantic suites each pass50 methods, with one opt-in
historical full-graph comparison intentionally ignored. The last nested metadata
test edit is replayed on both hosts. Per host, affected consumers pass7 source
elaboration,44 nominal/admission,6 trusted-profile materialization,7 runtime
repeat admission,34 SSA,4 native admission,5 native layout and3 service semantic
methods. Formatting passes. Native admission/layout is not native whole-app
execution; dependent-engine agreement is not independent semantic proof.

Limits: v1 `BuildGraph` is an inspection view, never executable by itself;
checked materialization/context plus subsequent executable admission is required.
Raw arena construction does not certify complete type/operation correctness.
Recursive syntax/SCC/encoding helpers, temporary collections, linear provenance
deduplication, containment scans and inspection/projection materialization include
work/storage outside logical counters; physical stack/memory and whole-pipeline
complexity remain unqualified. Existing inspection depth/output limitations and
arbitrary lexical-stream provenance obligations remain; no performance claim or
missing-capability promotion. Retain distinct identity/source/admission/oracle
tests and producers; no material removal is justified. Next: finish the bounded
`anvl-elaborate` lowering/unsupported-form/limit/copyback review. Other components,
current-view reconciliation and applicable aggregate gates remain open.

October10 bounded `anvl-elaborate` review: checked source/profile/target guards,
function indexes, dry preflight/construction, typed facts and lexical binders,
block/array/record/call/if/while/match lowering, argument reservations/copyback,
unsupported forms, shared compilation/input/output admission, and replay/live
request-response phases. Named source/test cuts and current hashes are recorded
in the existing inventory, not a new evidence framework.

One existing grouping-contract defect affected four consumers: source typing,
constant building, ownership walking and executable lowering scanned descendant
commas, mistaking grouped calls/arrays/records for tuples. The existing grammar
distinguishes tuples by commas directly inside those parentheses. Reuse direct
child tokens in all four recognizers; no syntax/semantics/ABI/dependency change.
Fail-first checks expose T3001, then Unsupported(tuple) after the checker-only
repair; a grouped read-only conditional exposes O4005, and grouped aggregate
constants expose T3001. An initial fixture used the reserved word `read` as its
function name; that setup error was corrected before the real ownership failure.
Three test methods were added and an existing private literal aggregate oracle
extended. Literal3/5/7 results, aggregate payloads, scalar/unit/true-tuple controls
and both target widths discriminate the repair. Genuine executable tuples remain
unsupported; checker support is not executable affine-record support.

Windows/Ubuntu each pass154 type methods and137 selected elaborate methods:
array-repeat14, CLI6, compilation-limits10 (1 diagnosis ignored), inout21,
log-stream bindings6/replay18/live14/source-boundary3, source arrays12/
elaboration7/output2/records-text14/unsigned4/while6. Formatting passes.
Literal oracles and malformed-input/effect-prefix/limit controls supplement
dependent-engine agreement; they are not independent whole-engine proof.
The bounded named review is complete; retain its distinct tests and producers.
No archive/removal is justified by this cut.

Limits: dry/build traversals and definition-by-syntax scans remain; physical
stack/storage, temporary collections and work outside logical counters are not
qualified. Larger diagnostic profiles are not production capacity guarantees.
The CLI is a W64 scalar developer adapter, not the native log app. Live callbacks
require their trusted owner's exact grant; this library supplies no OS containment
or automatic retry/rollback after effects. Public records, general tuples,
unsupported signatures/operators/ownership forms and native host/app integration
remain missing capabilities, not repaired features. Arbitrary supplied lexical
streams retain provenance obligations. Other components and stages4/5 remain
open; generated-view/aggregate-gate reconciliation stays grouped there.
Next: `anvl-runtime` value validation, limits, operation/continuation behavior,
mutation snapshots and source/SSA caller failure boundaries.

October10 bounded `anvl-runtime` review: graph owner/index/cycle/reachability and
repeat gates; immutable value/type/context/target admission and recoverable
input/output transfer; exact-version cache invalidation and copy-on-write
snapshots; shape/transition/local counters; call copyback and abrupt outcomes;
replay/live host and allocator boundaries; selected numeric/pattern helpers.
Source/test bindings are in the existing inventory. This closes named cuts,
not every operation/control path or raw-graph ownership obligation.

One existing Decision0028 resource-contract defect was reproduced: two entry
parameters could execute a host callback with a zero-local-slot budget because
only nested calls and local declarations checked that ceiling. Add the same
Locals rejection at entry, after the existing arity/target guards and before
body execution. The fail-first runtime control observes1 callback instead of0.
Caps0/1 reject without expression transitions/effects; exact cap2 still returns
true and preserves the inout value, on both target widths. A wrong-target control
caught the first patch's guard-priority regression; final placement preserves
TypeMismatch. One additional real typed-source caller test checks the literal
return/inout and stopped-output phases. No new limit, cost policy or host grant.

Windows/Ubuntu each pass65 runtime methods (one opt-in diagnosis ignored).
Affected callers pass source output3/elaboration7/inout21/nominal-admission44/
live source14 and SSA execution25 per host. The final narrow guard-order/test
edit reruns runtime65 and source output3 on both hosts; the other caller evidence
precedes that edit. Formatting passes. Existing independent literal/resource/
mutation/effect-prefix controls remain; comparisons are not whole-engine proof.
Retain the machine, admission/cache boundaries and distinct tests; no material
archive/removal is justified by this review.

Limits: the new check is logical, not physical pre-allocation containment;
Machine initialization still stores entry values before run. Raw graph/input
compatibility APIs do not provide complete checked type/ownership admission or
live authority. Typed wrappers bind immutable process-local context/type/target,
and executable admission remains a separate obligation. Builder ordinal and
definition scans, cloned control metadata, repeated shape/affinity/target scans,
temporary collections and drop/debug storage include unqualified work/memory.
Physical stack/OOM containment, broader cleanup-path qualification, native app,
ABI and performance remain separate. Frozen outcomes/census metadata unchanged;
other components and stages4/5 remain open. Next: `anvl-ssa` verifier, checked
linking, ownership/control-flow and interpreter caller boundaries.

October10 bounded `anvl-ssa` review: version/domain/ordinal/signature and edge
closure, checked products and terminals, CFG reachability/RPO/Cooper/dominance,
ownership/access/effect checks, source lowering/depth/binders/call reservations/
finalization/remapping, checked context/signature/internal/operation linking,
borrowed pattern substitution/projection guards, immutable interpreter storage,
parallel edge binding, live limits, committed inout and effect-prefix boundaries.
Named source/test bindings are in the existing inventory. Raw structural checks
and legacy linking remain distinct from explicit checked admission.

One existing Decisions0030/0031 access-contract defect was reproduced: a read
token crossing a block edge lost its root/mode, so an overlapping inout access
to the same SSA root was incorrectly verified. Preserve those origin facts in
a bounded worklist through token edges and initialize successor active-access
facts until EndAccess. Distinct origins remain distinct at joins; cycles dedup
facts. The existing shared PathWork budget charges propagation and fact/conflict
work; no-access functions skip construction. No source/schema/ABI/ceiling change.
Three public methods cover8 mode/root combinations, cyclic forwarding/release
and a two-origin join with a valid distinct-root/shared-read control. A private
helper control uses literal facts and exact6/one-below5 work boundaries. Only the
original cross-edge counterexample was run fail-first; later controls are not
retroactively claimed red-first. The existing private test module was renamed
for verification tests; no framework or new evidence files were added.

The [Swift ownership-SSA model](https://github.com/swiftlang/swift/blob/main/docs/SIL/Ownership.md)
provides a primary comparison for forwarding lifetime facts through control
flow, not an ANVL proof or replacement authority. Keeping block-local-only
facts fails the reproduction; forbidding token forwarding breaks valid pending
inout/checked-call cleanup. The selected bounded propagation retains those valid
paths. Reopen on a valid-source rejection, origin/fuel counterexample or material
measured verifier cost; do not raise ceilings merely to hide one.

Windows/Ubuntu each pass the full SSA79-execution suite, then final core37 after
one test-only join addition. Combined current coverage is80 test executions;
one projection method is compiled in two binaries, not80 independent cases.
Independent-semantics tests replay existing frozen TSG expected observations,
not textual-source coverage or a freshly generated independent oracle.
Per host, affected callers pass array-repeat14/compilation-limits10 (1 diagnosis
ignored)/inout21/log-stream replay18/live14/nominal-admission44/source-output3/
native-admission4/Wasm CLI-admission2. Formatting passes. These backend admission
checks are not native whole-app execution. Retain distinct structural, literal,
mutation, frozen-oracle, budget and caller controls; no removal justified.

Limits: exact SSA ValueId-root origins are not physical-address or source-place
alias analysis; conservative join unions do not retain all path correlations.
Raw verification/legacy linking is not source authentication or live authority.
Recursive lowering/pattern/equality helpers, legacy comparisons, retained SSA
bindings and metadata/materialization allocations include unqualified work and
storage. Added origin state/work is a correctness cost, not a performance win;
physical stack/OOM and whole-pipeline speed/memory remain unqualified. No optimizer,
missing-feature promotion or frozen-outcome rewrite. Other components and stages
4/5 remain open. Next: `anvl-wasm` admission, binary emission/validation and the
restricted-host/component projection boundaries.

October10 bounded `anvl-wasm` review: scalar observation/panic/inout/trace
codec and emitter admission; fixed bridge/call layout and no-recursion checks;
synchronous direct/indirect argument, realloc and result adapters; complete
bound nested-module/resource/import/export/canonical/instance closure; restricted
Core preflight and source/raw Component CLI callers. Exact named source/test
hashes and limitations are in the existing inventory. This brings documented
bounded review coverage to10 of22 original areas, **not**10 defect-free areas or
a percentage of language completion. The other12 and stages4/5 remain open.

Existing Core profile limits were checked too late: pinned wasmparser0.258.0's
type readers can reserve recursive-group/function-type storage before profile
refusal, and `read_locals` can expand local initialization before the4096 limit.
Two small shared private prechecks now reject non-Core type tags/oversized
arities before general decoding, and excessive locals including parameters
before local expansion. Full upstream validation and original profile checks
remain. Restricted locals retain the aggregate4096 limit; Component locals
retain the per-function4096 limit. No new numerical ceiling, local-group cap,
instruction policy, dependency, source feature, schema or ABI change.

Literal GC/subtype/struct and million-local controls fail first separately in
restricted then nested Component admission during staged repairs; all pass
afterward. Truncated oversized-arity controls were added after the first repair,
not retroactively claimed fail-first. Existing exact/one-above/aggregate/max-
artifact/parameter controls and intentionally accepted WASM1 float trap fixtures
still pass. This is guard-order hardening, not proof that GC was accepted, an
observed OOM, or a measured speed improvement. The added bounded scans have a
correctness/resource benefit and unmeasured cost. A stale generated-Core comment
was corrected; no frozen outcome or original census metadata was changed.

Windows/Ubuntu each pass54 affected checks: host private1/contract10/delivery5,
Wasm campaign1/CLI2/component4/core2/host4/source2/delivery5/emitter3/rejections5/
validation10. A test-only module writer was ignored; the external pinned-runtime
test was not selected. Actual restricted-host Wasmtime/Wasmi in-process fixtures
run, but this is not full Component engine/canonical ABI or OS containment
qualification. Final comment/diagnostic-only edits rerun validation10 on each
host, with the new diagnosis explicitly ignored. Formatting passes. Existing
literal/mutation/wrong-code controls complement dependent reference/SSA checks.

**Open defect:** a30017-byte Component type payload with10000 nested instance/type
declarations aborts a separate child on stack overflow on both hosts rather than
returning an admission error. The existing validation test file contains the
five-second opt-in reproducer `diagnose_deep_component_type_admission`.
Both opt-in runs FAIL (Windows child3221225725; Ubuntu raw wait status134);
normal-suite ignore is not a pass or accepted waiver. Ubuntu core dumps were
disabled. The upstream semantic defined-type depth100 check does not bound this
wire declaration recursion before decoding. The related historical
[upstream issue580](https://github.com/bytecodealliance/wasm-tools/issues/580)
concerns validation complexity and is closed; it is not this crash or a proven
fix. No new broad search/campaign/framework was started.

Recommended owner decision: narrow the experimental wire type profile to the
flat instance declarations currently emitted, allowing their function/primitive/
record/result/enum types but rejecting recursively nested instance/component/
Core module types before general decoding. Check already-forbidden sections
before upstream work too. This retains current emitted artifacts, with corpus
verification required; it rejects previously tolerated unused recursive type
scaffolding. A general stack-safe decoder/dependency change preserves broader
forms but is larger work. More stack or `catch_unwind` does not repair a process
abort. No narrowing or SDK change has been applied without owner approval.

Next: obtain that profile/hardening direction, then reproduce -> minimal repair
-> two-host valid/hostile controls -> update the open finding. Safe untrusted
in-process Component admission and this defect's closure remain blocked; existing
separate OS containment is mitigation, not proof that the library returns safely.
The review record is complete only at its named bounded depth, not a security
certificate. Other metadata allocations, physical stack/OOM, external full-engine
campaigns, performance and whole native app remain unqualified. Retain useful
layers/tests; no removal justified. The pending decision does not prevent the
independent host Core/control review below; no Component narrowing is implied.

October10 independent `anvl-host` batch, while the Component profile decision
remains pending: complete grant/subject/time/revocation/identifier/inout preflight,
shared control and both engine adapters; bounded worker framing/ready/effect/
final/measured-preflight lifecycle; raw supplied-handle transport and typed
source/argv/output adapter cuts. Private diagnostic worker/kernel-cap/Job query
and selected native supervisor consumer cuts are separately limited. Exact
paths/hashes/depths are in the existing inventory. At the host checkpoint,
bounded review coverage was11 of22 areas, not language completion or a whole-host
certificate; the later runner review below brings the current count to12.

Four existing-contract defect families were reproduced and repaired:

- ACKs could approve the next integer before an effect existed. Require the
  observed committed sequence and the next acknowledged step under the same
  effect -> acknowledgement lock order.
- Plain terminal state changes bypassed effect commitment and the acknowledgement
  predicate/wait critical sections. One shared stop path now holds both guards
  before first-wins state/notification; sequenced transitions retain their effect
  guard too. This closes the identified synchronization gaps without polling,
  retries, new terminal classes or a changed protocol.
- An unused trace import with the wrong Core signature passed preflight. Require
  existing type0 `i32 -> i32` only when the actual `Func(0)` import is present;
  preserve missing-import/pure-Core refusal order.
- An `i32` entry argument versus host `i64` value mismatch was mislabeled a guest
  trap. Both adapters inspect the existing signature and return the existing
  protocol failure before guest call for wrong argument/result types. Valid guest
  traps retain their original class; this is not a new ABI or failure policy.

Four methods actually fail first; the expanded same terminal method also fails
with the effect mutex held. Five new methods total include later valid/stale/
future sequence, five stop operations/two mutexes, first-terminal-wins, actual
pending echo release/exact42 prefix/no later7, valid-Wasm interface mutants with
fresh exact test grants, zero-effect refusal and valid42 controls. Additional
result-type/two-engine controls are not retroactively all red-first.
The [Rust Condvar contract](https://doc.rust-lang.org/std/sync/struct.Condvar.html)
supports mutex protection of the predicate/wait transition and non-buffered
notifications. The lock test uses finite100ms/1s channel checks, not a formal
scheduler/liveness proof or a reproduced production hang. Existing helper/locks
were reused; no framework, new file, dependency, schema, numeric limit or authority.
Added synchronization is a correctness cost, not a measured speed claim.

Windows/Ubuntu each pass83 selected executions: host private4/contract12/worker8/
portable2/delivery5/raw stream8/source adapter9/argv8 plus Wasm CLI2/component4/
core2/host4/delivery5/validation10. The argv totals match, but Windows unpaired
UTF16 and Unix invalid UTF8 cases differ. Actual Wasmtime/Wasmi and ordinary
child-worker tests run. Three ignored diagnostics/corpora remain unqualified:
compiler corpus, arithmetic module writer and the open Component depth probe.
The external pinned runtime, full OS campaign and private native query test
were not rerun. Formatting passes. Typed source/prefix controls complement raw
supplied-buffer/fault and engine tests; dependent agreement is not universal proof.

**Native supervisor follow-up — repaired October10:** the original Windows
`Launch` adopted a nonempty invocation/positive PID from ready and checked only
later self-consistency. Two private probe modes keep frames self-consistent while
reporting a different request ID or created PID. The actual contained supervisor
accepted both before repair; the regression failed with both names, and its
staging cleanup completed. This is now a native reproduction, not only source
inspection or an assertion that the honest worker misreports its identity.

The shared launcher now compares ready against the supplied request ID and
`CreateProcess`'s `PROCESS_INFORMATION.dwProcessId` before acknowledging or
accepting effects. Later self-consistency is tied to that trusted first binding.
The [Windows process-information contract](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/ns-processthreadsapi-process_information)
identifies the created process while its handle remains live. Linux compares the
requested invocation, but namespace PIDs prevent mechanically copying this
Windows check. No SDK public signature, schema, cap, Job/AppContainer policy or
frozen fingerprint was changed. Record
`@finding/windows-supervisor-ready-binding/2026-10-10` is fixed in this scope.

Current static Windows host/probe binaries and the existing request example were
rebuilt offline/locked. `supervisor-reader.tests.ps1 -ReadyBinding` passes19
controls: reader7, preflight capture7, two corrupt identity refusals with empty
effect prefixes and three valid contained executions (escape probe, actual
Wasmtime, actual Wasmi). Both real engines return literal encoded42/inout[42]/
trace[42]/effect[42]. Every launch uses the existing empty-Job cleanup; final
staging removal completed in26ms and the disposable profile was removed. The
existing memory/membership/admission campaign was not rerun; its dated evidence
above remains dated. Formatting and the bounded Ubuntu probe compile check
pass; the latter is compilation, not a fresh Linux containment run. This adds
no component-area count.

Next independent batch at this checkpoint was the runner, now reviewed below.
The Component profile decision remains separate;
do not silently narrow its accepted wire profile or repin published SDK snapshots.
Do not reopen unchanged literature/gates.

Limits: arbitrary supplied callbacks/handles can block and require external
deadline/kill/reap; private raw workers do not establish that boundary themselves.
Raw engine execution/transport is not complete typed observation authentication
or a general host grant. The portability helper still reads a trusted fixture file
before checking byte length, not hardened public ingress. Kernel-cap checks do not
authenticate a supervisor or watchdog. JIT/metadata/physical stack/OOM and parent/
post-exit memory/performance qualification, full log/native app and stages4/5
remain open. Retain distinct layers/oracles; no material removal is justified.

October10 bounded runner review: read the complete current std-only
`crates/anvl-runner/src/main.rs`, its dependency-free manifest, command-result
schema, the complete current runner-check/test/receipt helpers and two active
measurement wrappers. Inspect the aggregate check's caller and README contract.
Reuse the earlier bound lifecycle/publication fault evidence and preserve the
immutable historical wrappers. Risk: a receipt can differ from the actual child
environment, incomplete capture can appear complete, or publication can clobber
earlier evidence. Finish: confirmed repairs, affected caller checks, dispositions
and declared limits. This closes12 of22 areas at bounded review depth.

One new existing-contract defect: the runner's case-sensitive map accepted
Windows aliases such as `ANVL_CASE`/`anvl_case`, while Rust's command environment
merged them. The JSON receipt could describe two variables but launch only one.
The [Rust command environment contract](https://doc.rust-lang.org/std/process/struct.Command.html#method.envs)
documents Windows case-insensitivity versus other platforms. The Windows ASCII
fixture fails before repair; Ubuntu's distinct-name counterexample passes.
Validate the supplied map once using the same std `Command` environment identity
before spawn. This avoids custom Unicode folding or a dependency. Invalid alias
configuration uses the existing invocation-error path; schema/caps/ABI unchanged.
README now describes that platform behavior.

Final Windows/Ubuntu each pass five runner methods, including ASCII/accented
aliases, exact duplicate rejection and the finite inherited-pipe regression.
Only the first Windows alias case is actually red-first; later cases are not
retroactively claimed as such. The ignored finite fixture is invoked by the
active regression, not an unrun production qualification. Both hosts pass
`tools/runner-check.tests.ps1`: real success/nonzero/timeout/output-cap checks,
caller-environment restoration, exact real bytes, literal one-field binding/
capture faults, no-clobber live/dangling-link publication and current wrapper
collision guards. Formatting passes. No expensive measurement series, new file,
framework, dependency, goal, delegation, approval, commit or push.

The runner still kills/reaps only its direct child. Its bounded capture cleanup
does not provide process-tree containment, a total-memory bound or a hard
OS scheduling deadline. The receipt helper targets trusted local evidence
directories, not arbitrary hostile filesystem hierarchies. Platform command/
batch-file argument conventions are not an arbitrary untrusted-input sandbox.
Command configuration
validation adds one linear-sized std builder/map copy; no runtime/memory speedup
or comparative performance claim. Keep existing producer/oracle separation.
Next independent component: the native area, then change/service. Final repository
gates and link/cleanup reconciliation remain stages4/5.

October10 native review reconciliation closes13/22 areas at bounded depth.
Risks/cuts: verified-input admission versus execution authority, source-bound
scalar/aggregate emission and limits, tool/manifest/receipt boundaries, literal
fixture oracles versus reference-derived panic identities, actual caller and
historical-gate consumers. Twenty native code/test/example files match an
existing reviewed or qualified source binding; the manifest was parsed and read
directly. Reuse the full dated core/codec/layout/test, tool/parser, fixture and
shared Python/C-caller reviews. Newly selected reads cover current admission,
reachable-call/recursion/IR/scratch limits, the complete current tool adapter,
call/scalar/storage tests and actual gate wiring. No blanket new full-file or
fresh native-execution claim for the reused cuts.

Reconcile stale active entries: the failed part31 `memset` prerequisite is
resolved by the passed part32 runtime-helper work; private call/copyback and
SDK refresh are qualified in the bounded part33 Linux experiment; later native
gate metadata work resolves the stale M3 live-input/package pins. Original
failed receipts and each later qualification's exact source/scope remain intact.
Current source binding is not a new SDK/OS/guest/performance qualification.
Do not transfer part32 timing to the later emitter or label test-only checksum
observers as ANVL source returns.

No new native compiler defect was reproduced in this reconciliation. One
performance follow-up is source-confirmed but unmeasured: reachable dependency
ordering repeatedly scans all callees until it finds a full acyclic order. A
reverse-ordered call chain can require quadratic work; a queue/indegree approach
is the credible alternative. Reopen for an actual material compile-time/CPU
case and compare the same valid/cyclic/dead-function outcomes and memory cost.
Do not implement or claim a speedup without that discriminator. Whole-array
snapshot copies are another retained, measured-scope tradeoff, not universal
efficiency or a reason to remove alias/panic protections.

Keep distinct producer, oracle and transport layers; no proven material deletion.
Unchanged limitations: <=3-scalar external entry versus the actual nine-argument/
byte-array CLI; missing native host/Windows execution; explicit scratch accounting
is not physical stack safety; reference/SSA-derived panic provenance is not fully
independent; path-hash-to-use races, trusted directories and outer capture remain
named limits. Full repository gates, actual app/LOG005 and final cleanup links
remain pending. Native Rust/SDK/guest/benchmark campaigns were not replayed.
The native reconciliation handed forward to the verified-change review below.

October10 verified-change review closes14/22 areas at bounded depth. Named risks
are record/stage substitution, explicit admission, grant/base binding, create-only
publication and actual CLI/gate callers. Read proposal/validation/grant/application
record codecs, shared propose/validate/approve/revoke/apply/replay boundaries,
framing/identity/publication helpers, admitted/legacy source-evaluation handoffs,
the complete CLI and three active scripts. Inspect literal stage failures,
record mutations, admission exhaustion and the full ordinary CLI sequence; the
remaining private source-parser/expression-builder paths are not a full-file
audit. Decision0029 remains the accepted narrow private workflow authority.

Three confirmed existing-contract defects were reproduced and minimally repaired:

- A valid `propose` invocation with a trailing argument published `proposal.cap`
  and printed a stage result before returning an error. Validate argument
  exhaustion before publication/output in all eight commands. The initial
  proposal case is actually red-first; later command guards are expanded
  controls, not retroactive red claims. Exact exit2, empty stdout and unchanged
  fixture-file snapshots guard malformed invocations; the valid pipeline ends42.
- A correctly framed/hash-bound98305-byte validation context was accepted,
  despite the existing96KiB producer ceiling. Check the encoded field length
  before copying it. The literal98304-byte boundary passes; one byte over fails
  with `InvalidRecord`, while both complete records remain below128KiB. The
  over-limit case is actually red-first. No ceiling or encoding version changed.
- All three active scripts omitted mandatory `--admission-budget` arguments.
  The full conformance caller failed at its first task after the Rust tests
  passed. Supply the existing CLI-test allowance100000/10000/128, check each
  stage's process status, and make `-SkipRust` honestly report corpus metadata
  only rather than claiming24 executed workflows. Root check uses that mode.

Final Windows/Ubuntu conformance invocations each pass15 Rust methods and execute
all24 frozen task/mode workflows, with the same aggregate artifact hash
`sha256:a073fd0753c05c725616196d9f0127187d1a1d8c926b5a4d871de949725be535`.
The review caller passes both modes and a one-iteration measurement caller
completes24 workflows on each host; the final Ubuntu run includes the receipt
repair, while Windows review/measurement are the immediately preceding valid
receipt controls. `-SkipRust` reports12 tasks/24 declared cases/12 declared
rejection classes and explicitly no workflow execution. Formatting passes.
These are caller checks, not a new benchmark campaign or productivity claim;
five process starts and file IO are included, peak memory is not measured.

Retain source, linked private records, literal/mutation tests and distinct
human/raw views; no material removal is justified. Limits remain explicit:
zero-argument/u8 source slice, trusted local record producers/directories,
actor labels rather than cryptographic identities, CLI whole-file reads before
kernel size checks, hard-link filesystem requirements, and output publication
followed by a separate application-receipt write. This is not a two-file crash
transaction, general refactoring engine, hostile public protocol, independent
compiler proof or whole-repository/release gate. Historical experiment receipts,
numeric limits, schemas and approvals are unchanged. The ignored Component
crash diagnosis and pending profile change were not run or applied. Next
independent component: service; final cleanup/link and applicable aggregate
gate work remain stages4/5.

October10 service review closes15/22 areas at bounded depth. Named risks/cuts:
strict framing and negotiated JSON ingress, lifecycle and cancellation retention,
exact document synchronization/quarantine, query snapshot/limit boundaries,
semantic/source anchors, proposal/validation/approval/application/replay and
single-use/epoch enforcement. Read these implementation cuts, the complete
stdio entry point and manifest, literal recovery/stage failure tests, selected
query/compiler handoffs, the actual benchmark adapter service caller, and the
complete current schema/conformance/adapter scripts. Reuse prior source-bound
ingress and lexical-analysis cuts; not a line-by-line review of every query,
projection, hash wrapper, test or benchmark adapter function. Decisions0033,
0034 and0045 remain the authority; mutation stays one open in-memory document.

Three existing-contract defects were reproduced and minimally repaired:

- `didChange` treated its list as simultaneous sorted edits on the original
  text. A valid insertion followed by a shifted range quarantined the document.
  [LSP3.18](https://raw.githubusercontent.com/microsoft/language-server-protocol/gh-pages/_specifications/lsp/3.18/textDocument/didChange.md)
  requires notification-order changes against each preceding result. Reuse one
  private mutable string and commit only the complete, hash-checked candidate.
  Keep the single-full-sync fast path and check each intermediate byte ceiling
  before replacement; quarantine recovery still requires one exact full sync.
  Sorted non-overlapping verified-transaction edits are a different API and
  remain unchanged. Eight literal sequences run in both UTF8/UTF16, including
  shifted/overlapping/reverse-position, whole/ranged mixtures, Unicode and
  current-state range lengths. Only the first shifted case was red-first.
- Position conversion found only LF boundaries while the source reader already
  accepts bare CR with a warning. An exact line1 edit over bare-CR text failed.
  Recognize CR/LF and consume CRLF together, preserving scalar-boundary checks.
  Ten literal mixed-ending/encoding controls pass; the initial bare-CR/UTF8 case
  was red-first. [Microsoft's document implementation](https://raw.githubusercontent.com/microsoft/vscode-languageserver-node/main/textDocument/src/main.ts)
  independently corroborates the three newline forms. Existing source warnings
  and stricter ANVL no-rounding position policy are not relaxed.
- Read-only parse accepted a request with `max_response_bytes:1` and emitted a
  larger successful response. At the shared output boundary, use the resolved
  service-produced result limit intersected with the negotiated ceiling before
  writing the frame. Parse/cost controls require the existing `response_limit`
  stop and byte-identical initialization-only output. The first parse control
  was red-first; cost is an expanded consumer control. This does not turn peer
  metadata into authority. Existing precommit apply-response checks remain.

Final locked/offline Windows/Ubuntu crate runs each pass49 methods:43 protocol
tests plus6 adapter admission tests. Three opt-ins remain ignored: two release
measurements and the historical cancellation-retention characterization; they
are not new passes. Invalid later edits and an oversized intermediate followed
by a would-be shrinking edit retain the original base for full resynchronization.
Existing cancellation/applied-ID overflow, document isolation, new-host epoch,
grant reidentification/mutation, checked apply/replay and disconnect controls
pass. Both hosts pass `protocol-conformance.ps1 -SkipRust` (schema/metadata only)
and `recovery-closure-001/adapter-current-tests.ps1` (actual local child adapter
workflow). Historical130 cases/84 mutations and0.4.1 schema families remain
dated; current0.4.2 method/schema checks do not rerun that frozen inventory.
Formatting passes. No new file, dependency, authority/ABI/schema/version/limit,
goal, worker, automation, commit or push.

Keep the service, distinct caller/records/oracles and useful fault tests; no
material deletion is justified. Sequential string replacements can cost
O(edits*source_bytes); this correctness fix is not a measured speedup. Limits
are logical per message/source/work/result, not total retained/temporary heap,
physical stack, deadline or DoS containment. Serialization happens before its
byte check; generic blocking IO relies on the host. Cancellation is sequential,
used IDs are session-local and restart safety depends on a fresh trusted-host
epoch, not durable exactly-once semantics or cryptographic authentication.
Literal mutations discriminate policy guards but many identities/grants are
producer-generated; dependent compiler agreement is not an independent proof.
The benchmark host is not a general authenticated public MCP deployment, and
strict ANVL synchronization is not blanket LSP conformance. Full app/resource,
release and repository gates remain unqualified. The Component crash probe
and pending profile approval remain untouched. Next component: build/CI; the
seven remaining component areas and stages4/5 retain their full scope.

October10 build/CI review closes16/22 areas at bounded depth. Read the complete
505-line aggregate, both workflows, workspace/toolchain configuration, complete
portability controller/implementation validator, and selected schema/supply-chain/
progress/design/status consumer boundaries. Map fail-fast command propagation,
ordinary Rust tests versus explicit opt-ins, recorded/historical versus current
checks, task/evidence closure, logs, pinned/read-only workflow authority and
manual cross-ISA execution. Nested experiment engines and all hosted runner/action
implementations are not exhaustively reviewed. Dependency/security metadata and
authority assets retain their separate next component review.

One concrete reporting defect: the manual M2 verifier wrote a normalized
`four-cell-semantic-component-and-containment-agreement` record before checking
the containment status/count. The workflow could fail while its always-uploaded
bundle carried a success-labelled record. Reuse the existing local implementation
test and synthetic build/matrix fixtures to execute the actual workflow's
normalization tail. A failed24-case receipt reproduces the unwanted file before
repair. Move the existing check before publication; failed status and a passed
but23-case receipt now reject without an agreement file; passed24 publishes the
literal existing schema/status. This does not execute or newly qualify ARM.

The existing `-RecordedEvidenceOnly` caller now also runs those bounded current
controller/workflow controls before its immutable historical-record checks, so
the root aggregate cannot skip the new regression. Its output distinguishes
synthetic/local checks from the dated ARM campaign. Preserve all original
results/revision/pins; do not refresh those records into new passes. Owned GUID
test-directory cleanup now verifies the absolute target prefix/suffix before
recursive removal. No user source or retained evidence is deleted.

Windows passes the exact governing default local check (red before repair, green
after); Windows/Ubuntu each pass the root's recorded-mode consumer, including
the failed/short/passed normalization controls and original historical bindings.
Both hosts accept locked/offline workspace metadata. Three PowerShell source
parse checks pass. A real local child exit17 remains17 through the CI-style
`Tee-Object` pipeline; this is an exit-propagation control, not a hosted CI run.
The aggregate's initial metadata, workspace test and Clippy commands now use
`--locked`, matching its pinned lockfile purpose. This configuration hardening is
validation-first, not a newly reproduced Cargo-resolution defect. [Cargo docs](https://doc.rust-lang.org/cargo/commands/cargo-test.html#manifest-options)
confirm that locked inputs reject missing/changed dependency resolutions while
still allowing required downloads. Do not impose offline mode on a fresh CI
machine without populated dependencies. Current command AST checks verify the
three locked calls and no `--ignored`; no broad Rust/workspace/gate rerun merely
to count flags as completed validation.

Keep the aggregate, CI logs, manual portability workflow and distinct historical
validators/test controls. No evidence-backed material deletion. Regex/token
workflow checks are structural, not a complete YAML/Actions security proof;
normalization controls exercise only the selected real step with owned synthetic
inputs. Local Windows/WSL results are not current hosted ARM/CI qualification.
The ten-minute CI budget, artifact rerun/retention and mutable hosted image drift
remain operational limits; immutable action pins do not remove provider trust.
Private parent paths are trusted, not a hostile-filesystem sandbox. Full gate,
external credentials/cloud compute, native/resource/app qualification and final
cleanup/view freshness remain pending. The Component crash diagnosis stays
ignored and unrun. No new framework/file/dependency/approval/SDK/ABI/schema/cap,
goal/automation/worker/commit/push or workflow dispatch. Next component:
specification/supply-chain; six remaining areas and stages4/5 are still required.

October10 specification/supply-chain review closes17/22 areas at bounded depth.
Read the complete dependency/SBOM checker, current workspace/host manifests,
Dependabot configuration and security policy; selected generator serialization,
external-asset, graph/checksum and verification paths; binding producer/exports;
schema rejection/identity/design-ledger checks; and conformance/oracle authority
consumers. License review is the Apache header/manifest policy, not a dependency
redistribution audit. Most decision prose and schema semantics are not individually
reviewed: generated assets are grouped through producers, hashes and selected
positive/negative cases, not counted as implemented features.

Existing verifiers reproduce stale graph and design-ledger bindings for Decision
0042's already owner-approved October8 admission-containment amendment. The
disposable generator comparison changes only that decision hash in the graph and
its derived checksum: no rule, configuration, grammar, schema or language change.
Reconcile the graph/checksum, generated Rust graph constant, current ledger hash/
amendment note and current design-summary binding. Preserve the bound proposal,
original probes, scored results and qualification receipts. The current graph is
`7afbb48dadabc1289c8eee36742779a2681d4c0dcb86199db87c369161ec1f64`;
all157 normative-asset hashes agree. Do not retcon the earlier freshness failure.

Windows/Ubuntu both pass full authority/binding reproduction, the selected22-schema
110-check suite (three registries,22 experiment manifests,49 decision reviews,
34 frontier triggers), two Rust spec methods and one real service negotiation/
stale-authority method. Both dependency/SBOM checks pass for130 checksum-locked
packages. Ubuntu's initial offline metadata stop was four missing all-platform
cache packages; fetching the unchanged locked packages resolves that prerequisite.
Cargo.lock and SBOM are unchanged. No ignored test or Component crash probe runs.

Correct the dependency check's misleading advisory wording: it checks configured
version updates, not current vulnerabilities. [GitHub version-update docs](https://docs.github.com/en/code-security/concepts/supply-chain-security/dependabot-version-updates)
and [security-update docs](https://docs.github.com/en/code-security/concepts/supply-chain-security/dependabot-security-updates)
distinguish those mechanisms. This is a reporting correction, not a new scan or
security qualification. Regex configuration/action checks are structural; no live
GitHub settings, full YAML validation, current advisory DB, dependency-source or
redistribution/license audit is claimed. SPDX declared licenses and frozen creation
metadata are not a fresh security assessment.

The separate conformance manifest check still rejects older bindings at graph
`5ff4c5a...`, rules `9f305684...`, configuration `e4eef9f...`; the selected0047
i8 corpus/expectations use that older tuple too. They were already inconsistent
with the pre-repair graph's `dc4c4e9d...` and current rule/configuration hashes.
Do not simply repin them: tests/model review and stages4/5 must distinguish
historical outcomes from a justified current-input migration and verify relevant
rules and literal expectations. No full gate pass is claimed. Keep producers,
current authority/policy assets and historical receipts; no material deletion.
Next component: application; five remaining areas, stages4/5, actual app/native/
resource qualification and the unapproved Component profile issue remain open.
No new file/framework/dependency version/SDK/ABI/schema/approval, goal/automation/
worker, commit/push, cloud run or vulnerability-free claim.

October10 application review closes18/22 areas at bounded depth. Read complete
`application.anvl`, `stream.anvl`, `startup.anvl`, `fold-indexed.anvl`, invocation/
source assembly, Python batch oracle/fixture models and their acceptance tests;
selected kernel framing, processing, owned keys/comparison, JSON/object/record,
preflight, folding/order, decimal/report/escaping paths; complete controller replay
tests and selected renderer/report/framer consumers. Remaining scanner helper
branches and all kernel-support tests are not exhaustively reread or rerun. Reuse
the dated live CLI/containment boundary review above, not a new OS qualification.

No new existing-contract application defect is confirmed in these cuts. ANVL owns
the application work; launcher options remain typed runtime arguments, never
injected source. Line framing defers pending CR until LF/EOF, validation precedes
filtering, decoded used prefixes define identity, counter checks precede group
mutation, and the report starts only after valid EOF. Short writes send only the
unaccepted suffix; I/O failure preserves committed prefixes without retrying a
failed operation or recursively reporting a failed diagnostic. Output strings use
the existing bounded escaping/counting logic; no host parser or report shortcut.

Windows and Ubuntu each pass16 ordinary source-controller methods through both
logical pointer widths and both replay engines, with literal full request buffers,
committed stdout/stderr bytes, exits and effect counts. Two opt-in measurements
remain ignored. The ordinary process takes494.70s on Windows and295.21s on Ubuntu
in debug; these include repeated compile/admit/replay and are not startup,
throughput or live-app timings. Do not repeat the entire suite after an unrelated
small change. Both hosts also pass40 independent Python oracle/fixture methods,
including specific wrong-result duplicate/Unicode fault controls and bounded
child kill/reap fixtures. Those batch models retain input; boolean admission
seams and fixture children do not qualify ANVL memory, authentication or OS
containment. Overflow's controller witness checks only diagnostic mapping; actual
fold overflow is a separately tested small-counter seam, not a full-u64 live run.

Source-level scaling limits remain explicit: lookup uses binary search with
used-key byte comparisons, but distinct-group order maintenance can shift
G*(G-1)/2 small indices (8,386,560 at4096 groups). Wide-object duplicate detection
rescans prior member prefixes and can be quadratic in object size. These are
algorithm inspections, not measured total-runtime predictions: interpreter
validation, logical accounting and value representation add different costs.
Fixed buffers and passing small replays do not qualify the accepted maxima.
Keep the known actual sixteen-record ValueElements stop, original LOG005 gates,
physical memory/stack/output/deadline and missing native actual-app ABI/host work
open; do not raise limits or promote an experiment to erase those findings.

The fold companion matches the current kernel's fold/order text exactly but is
not a separately loaded live implementation. Startup's Workspace is an explicit
witness, not the live dataflow. Retain both with their experiment consumers;
possible consolidation is a stage4 recommendation, not deletion permission.
September29 alpha and October5 performance receipts retain their dates, failures
and bindings, not current whole-profile pass claims. No application/runtime/source
change, new file/test/framework/feature/approval/SDK/ABI/cap, goal/worker/automation,
commit/push, large capacity rerun or Component crash probe. Next component:
tests/independent models; four remaining areas plus stages4/5 still required.

October10 tests/independent-models review closes19/22 areas at bounded depth.
Read the seed model/authority consumer, selected M1F numeric/evaluation/checker/
test/corpus and adapter paths, operator model, root caller and dated PROCESS017
audit/repair maps; selected successful metamorphic, native eligibility and literal
shift/renderer/controller assertion families. Earlier scoped Rust/application
reviews remain dated at their declared depths. This does not reread every test,
model, proof or assertion, nor establish repository-wide absence of tautologies.
Shared-schema/table checks are integration evidence; independent observations,
literal expectations, nonempty successful anchors and specific wrong-result
controls are distinct. Native lowering eligibility still is not native execution.

Three confirmed defects are in independent assurance code, not new language
features. The small K04 certificate checker accepts correctly rehashed boolean/
float allocator cursors because Python numeric equality treats them as counters.
Twelve malformed-type subcases fail before repair; exact integer cursor types now
precede balance comparison. Valid fits/overflow records remain accepted and
string/null controls rejected. [Python numeric semantics](https://docs.python.org/3/library/stdtypes.html#boolean-type-bool)
explain the mechanism; a digest is neither field-type validation nor approval.

The M1F model also retained same-type counts and narrow-width shift Overflow after
accepted Decision0048. Eighteen hand-calculated W32/W64 subcases fail before
repair. Permit independently typed integer counts only for shifts, retain full
count bounds before execution narrowing, and reinterpret retained left-width
bits; ordinary mixed arithmetic/noninteger counts still reject. A separate
INT002 boundary reveals MIN%-1 returning zero. Ten signed-width/target cells
misbehave before the explicit Overflow guard; division, neighboring valid
remainders and existing arithmetic/mutant semantics remain intact. An in-memory
old-guard fault subsequently produces exactly10 assertion failures and zero setup
errors; restored positive control passes. No physical huge allocation is needed.

Both hosts pass the final18 Python model methods, including unchanged frozen
production-corpus, observation, mutation/minimization and smoke expectations.
Windows/Ubuntu also pass four Rust independent-adapter methods and seven existing
literal shift/invalid/arithmetic/control-flow methods. The PowerShell operator
model passes18 fixed cases/5886 primitive combinations per host; shared registry
data and metadata combinations do not independently prove frontend declarations
or5886 runnable features. No production Rust code, frozen corpus, mutation list,
scored historical result, authority contract, SDK or resource limit is changed.

Do not erase the conformance migration gap. Exact committed rule/configuration
bytes at `ec921608...` match the old fixture hashes. Comparing163 current indexed/
claimed rule IDs finds five changed texts: IMP005, INT003, PRO001, TSG003, TSG006;
current configuration advances source0.3.2 to0.3.4 and adds ARR002. The four-case
i8 seed's own DYN002/INT001 rules are unchanged, but that does not renew general
conformance. Existing versioned seed inputs/expectations, graph/rule/configuration
tuples and historical qualifications remain unchanged. Stages4/5 need an explicit
current-input migration with relevant rule/case checks, not blind hash replacement.

Current M1F accounting is also not renewed: four counted files now total1844
nonblank/noncomment lines, and the September30 replay/source bindings are stale.
Earlier adapter repairs already contributed to drift; these new regressions add
assurance coverage. October10 owner direction: "1800 ceiling? I think it should
be as big as necessary". The frozen1800 ceiling and its old outcomes remain
historical; current tests/adapters have no arbitrary maximum line count. Keep
necessary readable coverage, review needless duplication, and continue reporting
exact counts without minifying or dropping checks to meet the old experiment.
The current accounting consumer and input-bound replay still need migration;
this approval is not a passing replay or permission to raise runtime, memory,
security limits, or unrelated model/checker experiment budgets. Correctness
checks passing is not a current accounting gate pass.

Keep useful unit/integration/golden/differential/metamorphic/fault/certificate and
negative fixtures with explicit claim boundaries. No material deletion or new
file/framework/campaign/worker/automation/commit/push, full workspace/controller/
capacity replay, certificate campaign, external review or Component crash probe.
Next component: navigation/research; three remaining areas plus stages4/5,
owner Component-profile choice and actual application/native/resource gates remain.

October10 navigation/research review closes20/22 original areas at bounded depth.
Named risk: navigation or generated counts may promote retained research,
accepted choices, old receipts or bookkeeping into current implemented support.
Read README's entrypoint/quickstart/current status/conformance notes, DESIGN's
map/status vocabulary/current baseline/assurance/evidence gaps/upkeep, selected
CONTRIBUTING upkeep and inventory/research ownership sections, and the full
design/progress/traceability generators and their existing control suites.
The granular matrix producer and four controls were reviewed at missing-claim,
source-scope, ANVL-intent and parent/child-propagation cuts, not every research
claim or generator branch. The live65-subject roster and frozen62-subject ledger
remain distinct; documentary coverage is neither feature implementation nor
another delivery prerequisite. Current assessment ownership supersedes dated
delivery queues; retained campaign fields do not resume research or authorize
the LOG005/native/Performance Lab/FORGE backlog.

Corrected DESIGN's conformance row to label158/311 and111 as retained manifest
counts with older authority pins, not current qualification. README already
disclosed the migration gap but still named0.3.3; it now names current0.3.4.
No case, authority asset, support label or historical result was renewed.
All three scoped PowerShell control suites pass on Windows/Ubuntu: literal
task/feature/routes/hash witnesses, stale/tampered/missing/duplicate states,
path containment, scope-only versus exact ownership and read-only refusal.
Design controls reject21 invalid states; Ubuntu additionally verifies distinct
case-sensitive names and a literal-backslash filename. Four selected matrix
methods pass on each host, preserving unknown versus absent, unselected versus
implemented, and no child support inherited from a parent. These are bookkeeping
behavior controls, not scientific-quality or semantic qualification.

The old documentation snapshot differs from current reviewed handbook bytes.
Do not refresh it merely to silence that finding: the owning-plan/tracker and
remaining reviews must first reconcile. A live whole-repository structural link
scan was stopped after roughly three minutes without a report; it is uncompleted,
not a pass or proof of broken links. No unchanged scan is repeated in this batch.
Full structural/anchor coverage, every external citation/dossier/feature claim,
current matrix/snapshot cascade and repository gates remain unqualified. No
literature search, new file/framework/campaign/worker/automation/commit/push,
material deletion/relocation, language/ABI/SDK/profile change or Component crash
probe. The approved current tests/adapters line-policy migration remains separate
from its stale execution record. Next: experimental history, then delivery
tracking; two remaining areas and stages4/5 still required.

October10 experimental-history review closes21/22 original areas at bounded
depth. Named risk: deleting, repinning or replaying frozen inputs may destroy
reproduction or relabel old outcomes as current. Grouped the original census by
producer/consumer, not by reading every log: log-cli7483 and agent-usability2925
file rows dominate this family. Those are inventory counts, not reviewed-file
or implemented-feature counts. Read the scored freeze/replay policy and selected
reader, exact archived SDK/native capture reader and controls, selected decoder/
runtime attribution/ablation/metadata provenance and restoration paths, and the
shared slice receipt/historical-task consumer. All11 frozen scoring inputs match
the immutable ancestor `5c86790470dcaee31e1a3751d234430750b36e0f` using the existing
Git-byte reader. Cargo.lock and the benchmark MCP source legitimately differ
live; nine other inputs still match. Initial isolated-helper setup mistakes are
not historical hash failures; the complete helper definitions produce the final
matches. No scored cells, prompts, missingness, outcome or compiler qualification
was renewed. The archived SDK and current native capture reader/control hashes
still match the recorded October10 repair bindings; reuse its dated scope rather
than rerunning native/SDK campaigns.

Keep hash/path-bound source variants, red/green/fault logs, freezes, scored cells,
failed native receipts and their readers. Part31's missing-memset transcript is
real history; part32's plan now explicitly says no part31-results file was written,
and its own passed private-fill result is separate. Selected attribution and
metadata receipts still exist under ignored target storage, but existence is not
fresh hash validation or a remote backup. Their results correctly disclose local
source/binary archives; old part10 reproduction needs its archived script, not
the later profiler. Keep these bound local artifacts until an owner-approved
preservation/relocation plan exists. Do not rerun measurements merely to make
their source pins match today's tree. Bulk inactive outputs can be cold-archive
candidates only after their exact consumers/paths and failure witnesses are
preserved; no material deletion or relocation is approved or performed. Not every
cell/archive/report, old proof or capture is reread/rehashed; no broad provenance,
scientific-quality, native/capacity/security or current-execution claim follows.

October10 delivery-tracking review closes22/22 original areas at bounded depth.
Read the task/required-output/dependency/cycle and historical-quality receipt
consumers/control suites, full development/attestor and milestone status readers,
root gate calls and selected LOG/M3 tasks/quality/authority owners. Both hosts pass
eight task-closure and seven slice-receipt methods, including literal missing/
stale/tampered/control/unsafe-path/cycle/rename/completion-boundary cases. Before
the metadata-only edits, both hosts' actual record consumers verify84 tasks,
72 enforced development methods,13 method controls,44 completion classifications
and8 dependency controls. Nine quality records explicitly remain pending:
LOG002/003/004,M3001,PROCESS015/016/017/018,RELEASE001. Planned LOG005 needs no
fabricated execution receipt. These checks enforce recorded structure/freshness,
not truthful attestations, scientific adequacy, execution or full qualification.

The live milestone check fails because new `OBL-ARR-002` (Copy array repetition,
Decision0049/source0.3.4) is absent from retained Stage0 claims, while historical
M1-CLOSE001 is complete. Preserve that old closure; do not fabricate a claim,
reopen it silently, or blind-update authority tuples. Current migration must add
and execute the relevant ARR002 conformance witness under its already approved
contract, alongside the five changed rule texts/configuration identified above.
README's current authority table also held three old pins: updated only this
navigation table from the current graph/rule/config bytes. Case/claim/historical
pins remain untouched. Removed one duplicated SBOM allowed-path entry from the
planned LOG005 card without changing the effective permission set. Reconciled
M3001's still-pending reason with dated part31/32 and private part33 follow-through;
it does not promote actual nine-argument app, host, Windows or resource support.
Selected post-edit task-schema/status/current-tuple checks pass. No completion,
attestation, source semantics, ABI, SDK or runtime/memory limit is changed.

### Remaining assessment cleanup and validation order

1. Current M1F test/adapter policy, exact accounting, bounded canonical replay and
   historical/current source-and-measured-phase budget reconciliation are renewed
   below. Preserve the September30 replay and original scored results; the fresh
   measurements do not qualify a full application or resource lifecycle.
2. The four-case seed is migrated below. Resolve the remaining conformance/
   current milestone gap case by case. Preserve
   versioned seeds and expectations, inspect changed requirement/configuration
   effects and execute current witnesses before promoting claims or authority
   pins. ARR002 is implemented at bounded paths, not yet a conformance claim.
3. Reconcile remaining current documentation/code routes once, then refresh the
   existing generated matrix/progress/trace/snapshot and run applicable Windows/
   Ubuntu gates. Reuse unchanged scoped evidence; failed/blocked gates stay open.
4. The recursive Component admission abort and any profile narrowing still need
   owner direction. The crash probe remains disabled. Native actual-app/host,
   full LOG005 capacity/performance/resource, physical targets, external review
   and release work are separate implementation backlog, not assessment success.

Retention disposition: keep active code/authority/checkers/oracles and bound
historical inputs; retain research as reference, not implementation;3492 original
archive-candidate rows are screening recommendations, not consumer-free files or
deletion approvals. No material removal is recommended as safe on this bounded
review alone. Stages3/4/5 remain required;22 bounded reviews do not complete the
goal, establish a clean full-gate baseline or certify the repository.

October10 current composed-compiler capacity repair (`anvl-elaborate`): the
ordinary Windows/Ubuntu workspace runs reproduce the framing count assertion;
an exact run of the adjacent processing boundary also fails on both hosts.
The wrappers still match their historical qualified input hashes, but the kernel,
parent harness, semantic and elaboration sources do not. The old4177/4121/4177
and4167/4111/4167 checkpoints therefore are not current input qualification.
Retain their original receipts and outcomes, rather than rewriting that history.
Update only the two current test literals and the processing comment:
framing4170/4114/4170, processing4160/4104/4160 (nodes/child-edges/provenance).
No compiler implementation, source behavior, default or security limit changes.

`cargo test --locked --offline -p anvl-elaborate --test log003_kernel
compiler_capacity_boundary -- --nocapture --test-threads=1` exits0 on Windows
and Ubuntu: two methods each, both logical W32/W64, exact capacity accepts and
one-below each of the three limits rejects with its specific error. Literal
count checkpoints remain; counts are not a performance or independent behavior
oracle. Rustfmt passes. Current framing/processing hashes are
`c4b10d018f2928ee3a289b2468c5f96cae2e8418c7cb460c5f03d07c791b9bbf` /
`39d8a5cf19f526b5dbf5568f23d67e19e2a946db8a5be54c6bc9d8ad7809c45a`.
Kernel/parent hashes are
`9206452db21b11ca35ccea4b38aa659ff9e6e9e3f3f455d47258223f0ad19b37` /
`1c240eb3450346e8d05a8173c12613a511bfe3441b93f1868cdc7db24c3eac95`.

The broader invocations started before these repairs and remain live, not passes:
`cargo test --locked --offline --workspace --lib --bins --tests --
--test-threads=2 --skip diagnose_deep_component_type_admission` (Ubuntu through
Bash). No ignored probes, benchmarks, examples or doctests are requested.
Their pre-run549 selected inputs have digest
`3b2b97f2327da2b1714029fed85d39874d2b1b6be5291048857bf6d0ab4954d4`;
this selection is not the complete transitive fixture closure (the included
kernel/comparator assets are outside it). Resume the existing handles; do not
restart an unchanged run or count focused repairs as a complete workspace pass.
Comparison of the same549 paths immediately after the count repair finds only
the two declared wrapper changes; digest
`e83b3ddb6ca87145e6329a08661b99c9581afac862348cf5fed193cb08c6d1bf`.
The inventory at that checkpoint has13165 rows,13 fields, no duplicate keys;
all13164 original metadata identities retain digest
`61b84bff1512457d3a31c7467e22f607bac3197cd3692e0b59898fef1a0cdbe6`.
The pending PRO001 approval and disabled Component crash probe are unchanged.

October10 runner lint/fixture cut: the repository's existing strict Clippy gate
fails on both hosts at `inherited_pipe_fixture`, which intentionally starts a
finite2500ms child inheriting its pipes. The ordinary regression requires capture
failure within1500ms for direct-child exit,500ms timeout and64-byte overflow.
Waiting here would remove the direct-child-exit/held-pipe scenario; a background
wait thread would not establish reaping after that process exits either. Rust's
[Child warning](https://doc.rust-lang.org/stable/std/process/struct.Child.html#warning)
and [Clippy zombie-processes rationale](https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#zombie_processes)
support reaping ordinary children, not changing this deliberately adversarial
fixture into a cooperative one. Add one documented function-local lint exception,
not a crate-wide allowance or runtime lifecycle change. The holder remains finite;
this is not descendant-tree/OS containment qualification.

`cargo test --locked --offline -p anvl-runner --all-targets` exits0 on both
hosts: five ordinary methods pass, one direct subprocess fixture is ignored
by discovery and invoked explicitly by the held-pipe regression's three modes.
No Component crash probe or generic ignored-test run. Runner source hash
`86b7eca7ae9af2f08b3ce5b8e620207fbfa48e7a5cb6979503e4744253be7497`.
The strict workspace lint reruns exposed a second warning in the native LLVM
emitter's zero-substitution `format!` header. Replace it with a plain owned
literal, converting escaped `{{` to the emitted single `{`; strengthen the
existing scalar test to include that brace and `entry:` newline. No ABI, native
capability, codegen algorithm or resource limit changes. Final
`cargo clippy --workspace --all-targets --locked --offline -- -D warnings`
exits0 on Windows and Ubuntu; Rustfmt passes. Ordinary
`cargo test --locked --offline -p anvl-native --lib --tests` exits0 on both:
57 Windows/59 Ubuntu methods pass across ten suites, one actual pinned-SDK test
ignored each. The two extra Ubuntu methods check symlink/output-parent aliases
and exact resolved-library identities/sets. This is not fresh object/native
execution, app ABI/host/Windows, performance or physical-stack qualification.
Emitter/test hashes are
`34ce33869783aa850bc746d4f387cda253545588825d7c10456b49e1f49faacf` /
`e4bf9041ccedf9d1c35bcb3f0394cb83247744b9d2d03906ad99e312a4d5765b`.
Existing current native input pins now need the final coherent refresh; preserve
the dated SDK/call receipts and do not present new source hashes as fresh guest
execution. No repeated native campaign or repinning of old outcomes. The broader Rust
invocations are not immutable clean-baseline receipts: focused rebuilds occurred
after launch. Preserve their individual outcomes, then reconcile the changed
targets instead of claiming a clean final pass or restarting unchanged work.

October10 current M1F accounting repair: the existing positive synthetic control
first fails at the obsolete1800 ceiling. Remove that ceiling from the current
reader and its aggregate caller, while preserving exact counts/bytes, historical
1714/1800 fields, source/snapshot/command/output identity and failure controls.
Replace the stale14-Python-test assumption with standard-library discovery of
the current18 methods; rehashed missing-test/old-count records must still reject.
Both hosts pass22 accounting controls. Ubuntu initially stops before validation
because rg is absent; replace that undeclared dependency with native PowerShell
enumeration. The current Windows path sets match exactly336 files, including all
eight existing bytecode inputs; no package is installed or input silently dropped.
The full accounting closure has339 files after its existing root/tool additions.

The unchanged `tools/independent-semantics.ps1` then actually runs18 Python methods
and4 Rust adapter methods on each host with locked/offline Rust. Both canonical
summaries are byte-identical:328 exact frozen matches,316 complete agreements and
12 excluded classifications. The before/after339-file map is unchanged. Saved
command/input/separate stdout/stderr text is in
`../process-016/m1f-accounting-20261010/`; logs are UTF8/LF, and the tool itself
compares canonical host bytes before storage. The prior current-accounting JSON
is preserved byte-for-byte (SHA256 f4e0439b3be189c2f82fec631c27a362850f0bdfb6a241846d43bcf6bf8991cd)
in its existing September30 evidence directory. The new current record validates
on both hosts:1844 lines/100069 bytes,339 inputs, with no arbitrary current test
ceiling. Preserve the Ubuntu startup `source: not found` warning; all commands
still exit0. Three edited PS scripts parse; model/checker/source/corpus, original
TDD/results/platform/performance/certificate records and the replay tool stay
unchanged. No actual application/native/resource-capacity or whole-gate claim.

The full M1F caller still compares repaired model/checker against original
measurement identities/counts. Current model1062 versus original1057 lines and
checker40 versus38 are inside the unchanged1200/600 limits, but this does not
renew timing/memory/certificate measurements. Exact historical model/checker/tool
hashes are available at immutable `ec9216086f957bfa0d928dbeb66aa6242f1b96db` and
match the original records. Next use that separation and discriminating current
resource checks, not blind fingerprint replacement or another cap increase.
Current canonical accounting is renewed; full M1F/current repository qualification
is not. No semantic/ABI/SDK/default change, delegation, commit/push, material
deletion or Component crash probe.

October10 M1F historical/current measurement reconciliation: the repaired model
and checker remain1062/40 code lines, within unchanged1200/600 bounds. Original
1057/38 counts, source bytes and hashes are verified against immutable Git
`ec9216086f957bfa0d928dbeb66aa6242f1b96db`, not against replacement current bytes.
The original production/certificate/TDD/corpus/result/platform records are
unchanged; no old score, approval, mutation outcome or clean-build result is repinned.

The existing gate now separately validates
`../independent-semantics-001/current-measurements.json`, bound to the four Python
sources, their frozen corpus/smoke JSON fixtures and the small standard-library
measurement script. Five child runs per
host each execute all18 model tests, a1000-evaluation finite R04 baseline and a
1000-evaluation K04 check batch. Max-of-five nearest-rank p95 wall times are
0.455926s Windows /0.485315s Ubuntu, and measured-phase resident high-water is
27.738281/27.207031MiB, inside unchanged10s/256MiB budgets. K04 ratio of max check
to max finite baseline is0.146165/0.135300, below unchanged2.0. This is broader
work than the frozen14-test process measurement, with both local host captures
running concurrently; do not infer a speed improvement or robust distribution.
The earlier Python-only capture is retained as superseded data in the same
record, not final fixture-bound budget evidence. The final replay artifacts use
the `fixture-bound-*` names, with all341 inputs unchanged.
Memory is OS high-water through the completed workload, before final JSON/teardown,
not committed memory, descendants or full lifecycle qualification. Method verified
against [Windows counters](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters)
and the [Linux getrusage manual](https://man.archlinux.org/man/getrusage.2.en).

The new measurement reader first fails before implementation;14 synthetic
positive/fault controls then pass on both hosts, alongside the existing22 accounting
controls. Synthetic reader controls are not timing evidence. The first Ubuntu
control run correctly rejects a tracked input changed by this batch while the
run was active; its stable-source rerun passes. The renewed actual two-host replay
retains316 complete agreements/12 excluded/328 exact matches and18 Python/4 Rust
methods per host, with341 before/after inputs unchanged. Separate command/input/
stdout/stderr artifacts are in `../process-016/m1f-accounting-20261010/`; the
preceding current-accounting record is preserved byte-for-byte there with
SHA256 edf01508bd47a369c3a1b989a256acd3c612e860ca45027d69424626fe19057f.

Full M1F gate passes Windows and Ubuntu. Ubuntu's first direct PowerShell run
passes the model/history/accounting/measurement controls, then stops because
Cargo is not on that launch's PATH; the unchanged-source retry through the
existing Bash login environment passes the entire gate, including four Rust
adapter methods. The initial setup failure is not counted as a pass.
No installation, runtime/semantic/ABI/SDK/default change, arbitrary current test
ceiling, crash probe, commit/push, new agent or whole-repository qualification.

### Dated assessment and delivery evidence (retain original scopes)

October10 case-aware conformance review and repetition qualification:
all163 existing indexed/claimed rules exist in both current and immutable
`ec9216086f957bfa0d928dbeb66aa6242f1b96db` rules.158 requirement texts are
unchanged; IMP005/TSG003/TSG006 advance executable projection0.2->0.3, INT003
adopts approved0048 shifts, and PRO001 advances source version but still names
old protocol0.4.1. Current obligation count is312, not the historical311.
The actual conformance gate fails at old authority; the status gate fails at
unclaimed ARR002. Neither is counted as a pass or bypassed.

Reuse accepted Decision0049 and inspect the current type/constant, admission and
source/reference/SSA tests. Add the private case fixture
`../../conformance/cases/runtime/array-repeat.json`, consumed by the existing
runtime conformance gate:13 type/constant,7 runtime admission,14 source/reference/
SSA and2 Wasm CLI admission tests. All36 named methods actually pass per Windows/
Ubuntu, with no ignored tests in those four targets. They cover literal arrays,
N0/N1/N3 once-only effects/failure, independent sibling/original mutations,
target-sized lengths, Copy/affine rejection, exact/one-below expanded accounting,
zero-byte/nested values, terminal flow, forged facts and malformed SSA. Wasm CLI
rejection is tested with an accepted repeat and scalar signature; this is not
Wasm repeat execution. Native/full CLI/LOG005 and full OOM containment remain out.
Tighten the existing seed failure check to exact DivideByZero rather than any
panic. The named-target reader's absent implementation fails first; after adding
it, positive metadata and three reason-checked schema/target/test faults pass.
`-SkipRust` now explicitly labels metadata-only validation, never execution.

The old runtime reader reveals one stale reference: the earlier tautology pass
changed the false-guard test to a distinguishing false unreachable body and an
honest name, but its fixture still claims the old name/binding-release coverage.
Broadening source enumeration cannot fix a nonexistent old name and is reverted.
Preserve the old fixture byte-for-byte as
`../../conformance/cases/runtime/index-before-assessment-20261010.json`
(SHA2564f19a11cbe94f24ce733f7c4de1e70208d7b4031b37022f3bdd836a51b8b0d88).
Change only the one test reference; all eight literal runtime scenarios and the
remaining names are unchanged. The repaired full runtime gate passes per host,
including the exact eight-scenario binary comparison and the repetition targets;
the runtime crate's pre-existing ignored probe remains unrun, not a pass.
Rust commands in this changed gate are locked/offline. Rustfmt and PS parsing pass.

The existing semantic gate passes33 actual tests/1 ignored per host, preserving
its five classes/14 declared references. The protocol gate passes43 actual
tests/3 ignored per host plus current0.4.2 schema/method migration checks, retaining
old0.4.1 captured counts as history. This confirms the PRO001 authority mismatch,
not conformance to both contradictory versions. Add a literal runtime version
witness in the existing schema/cycle test:0.3 executes unit,0.2 and999 reject as
UnknownSchema, and expression-cycle rejection remains. Its one changed method
passes each host. It does not derive the expected version from the implementation
constant. No need to rerun the unchanged eight cases solely for this addition.

Request owner direction to align PRO001 with already approved Decision0045's
0.4.2 contract and regenerate derived authority records, without service behavior
change. Until approval, global case/implementation manifests remain byte-unchanged
at111 cases/158 claims and old authority, and ARR002 stays unclaimed. Preserve
historical M1 closure; do not weaken the live missing-claim gate or call it green.
The current runtime test edit also changes the broad M1F input hash; defer one
coherent accounting/cascade refresh until migration inputs settle. No production
language/ABI/SDK/limit changes, new framework, delegation, commit/push, material
deletion, or opt-in Component crash probe. This is progress toward qualification,
not current whole-repository closure or independent certification.

October10 checked-i8 seed consumer migration: `tools/oracle-check.ps1` first
fails because its0047 corpus does not match the approved current graph. Compare
the claimed DYN002/INT001 requirements against immutable
`ec9216086f957bfa0d928dbeb66aa6242f1b96db`: both exact requirement texts are
unchanged. The only semantic-configuration difference is core source version
0.3.2->0.3.4; arithmetic remains checked. Approved Decisions0048/0049 explicitly
retain ordinary arithmetic. No research or new semantic choice is necessary.

Add versioned `checked-i8-add-0049.json` and its literal expected envelope, using
the current three-part authority tuple with exactly the original four inputs/
outcomes:1+2=3,-128+127=-1,127+1 and-128+-1 panic Overflow. Preserve original,
0045,0046 and0047 files; the unchanged model and all eight historical fixture
files match the previous M1F input checkpoint byte hashes. The existing reader
now checks payload preservation against original/0046/0047 histories, preserves
their old rule/configuration equality, compares the two governing requirements
and rejects any unreviewed configuration change besides the approved version.
Fourteen checks pass per Windows/Ubuntu, including same-host byte determinism,
literal results/invariants, rejection of each stale authority field and rejection
of the actual0047 envelope. Rejections must contain the expected authority-error
reason; setup failures are not negative-control passes. The changed PS gate parses.

The model remains an i8-add seed, not a new operation or full Core-0 oracle.
No conformance claim, case index, specification/approval, runtime/default, ABI,
SDK or user task status is advanced by this batch. Larger manifests still have
111 cases/158 claims with old authority. OBL-ARR-002 remains unclaimed; the next
batch must inspect current behavior for its linked source/type/constant/runtime/
SSA paths and the five changed requirements, not simply update their hashes.
Broader M1F accounting inventory renewal waits for the coherent final cascade;
the prior341-file full M1F pass stays a dated checkpoint, not a current343-file
pass. No crash probe, commit/push, delegation, new framework or material deletion.

October9 gate metadata repair (October10 UTC; owner: "ok fix that gate meta data"):
the scoped M3 metadata gate now passes on Windows and Ubuntu. Six stale live
layout input pins were reviewed/refreshed; four current package bindings were
updated. The reader checks three previously updated controllers against their
exact historical Git bytes, not current substitutes; its regression fails first
then passes. All16 closeout tests, existing SDK drift/capture/failure controls
and46 receipt guards pass on each host. Existing comparison and owner checks
pass without changing the decision or the recorded approval.

Offline locked layout-producer builds and fresh correspondence pass both hosts:
18 frozen cells,306 complete observations,18 replays,40 transport faults and
three process rejections each; two codec/emission checks and54 mutation texts
also pass. Frozen source/native campaign, fixture, contract, comparison and owner
files retain their original hashes. This is current source/metadata validation,
not rerunning the old native campaign or expanding language/backend support.
No full-repository, strict retained-artifact, speed/capacity or release claim.

October9 continuation (October10 UTC; owner: "Sure"): part33 private calls and
ordered normal/panic copyback are **qualified for the bounded Linux experiment**.
The [six frozen source fixtures](native-calls-part33-plan.json) pass O0/O2:
17 literal source/reference/SSA rows plus seven invalid transport rows produce
48 exact ordinary native observations. Two separate test-only panic-output
observers pass eight checksum rows; five wrong-result controls are killed at
their independent discriminators. These observers do not add ANVL panic catching
or become source-return evidence. No emitter change was needed during this
qualification. Scoped checks remain Windows57/Ubuntu59 plus46 receipt guards
per host; the historical SDK unit test remains ignored, while19 actual objects
were compiled, inspected, linked and executed through the existing controllers.

The reviewed Ubuntu security update changed only two of37 SDK input pins:
prlimit and libsmartcols. Installed util-linux/libsmartcols1 version is
2.39.3-9ubuntu6.6; dpkg package-file verification reports no mismatch.
Primary release basis: [Ubuntu USN-8702-1](https://ubuntu.com/security/notices/USN-8702-1).
The current [local manifest](../native-backend-001/local-sdk.json) and Rust pin
bind SHA2562a2b75e2a2cec4cd200515c24e3b9d28960cd2dc864318b1bead67de265cebdb.
The [exact archived manifest](../native-backend-001/local-sdk-before-part33.json)
retains SHA256b0fba6def40e84c8228cade4f7def502fa0709ec015ae0152f3002552e5504e6;
old pins still fail closed. LLVM, runner, grants, ceilings and OS update settings
are unchanged. Existing contained I/O, four syscall-denial, framing, timeout
and output-ceiling controls pass; journal:
`target/native-backend-001/scalar-i4uugcpo/commands.json`.
No legacy native corpus or primitive-runtime campaign was repeated.

Preserve attempts01-04 as unqualified history (setup failure, owned stops for
driver overhead/metadata assertion, then correct stale-SDK refusal).
Attempt05 compiled all19 objects and passed ordinary source results, but its
receipt correctly failed when the checker misclassified the final test-only
checksum264 as an ANVL u8 return. The existing controller now keeps explicit
observer words separate from decoded source outcomes; strict u8 decoding still
rejects264. Attempt06 reuses byte-identical05 objects/IR in a fresh directory;
only artifact paths are rebound. Its passed receipt is
`target/native-toolchain-tests/part33-source-06/execution-calls-part33.json`,
SHA256910686562a7cbf1c9dca538d4260fcf325806f0f5cd5b33919205a2e24cda41b.
Failed05 receipt and source bytes remain intact; no overwrite or result retcon.

The historical M3 reader now checks the old SDK archive against original report
hashes; one focused fail-first regression passes both hosts and rejects missing/
changed archives. Only the two changed reader/test pins in its active package
were updated at that checkpoint. Frozen campaign/owner-review files are unchanged.
Its pre-existing stale live-input/package metadata stop is resolved by the
owner-authorized gate repair above; earlier failures remain recorded history.

The native call prerequisite is no longer the immediate blocker. Actual CLI
invocation still has nine arguments including a byte array, outside the unchanged
<=3-scalar experimental entry. Invocation/host integration, original LOG005
gates, physical-stack/accounting safety, full-size performance and native Windows
remain open. No whole-app, release, goal-completion, commit or push claim.

October9 bounded actual-CLI assessment (owner: "Ok let's do that next part"):
seventeen existing implementation/test files were read across the Python entry,
Windows bridge/helper/Job supervisor, Linux service supervisor, Rust worker,
invocation/source assembly, raw I/O adapter and kernel admission checks. This
log CLI is distinct from the restricted-Wasm host below: it compiles/interprets
repository-owned ANVL source inside its existing1GiB/60s diagnostic worker.
It has resource containment, not filesystem/network sandbox isolation; input
selection/open/read occurs in the admitted worker, not the Python parent.
No new runtime boundary defect was found in the inspected path and selected
controls; this is a bounded assessment, not a whole-system correctness claim.

Offline locked builds pass on Windows and Ubuntu/WSL. Existing literal CLI cases
pass10/10 on Windows and11/11 on Linux: empty/file/relative/stdin selection,
Unicode/quote/backslash arguments, encoding/invocation/open errors, closed stdin,
missing backend, Linux missing bus, and the known sixteen-record budget stop.
Exact exit/stdout/stderr triples are checked, not just native success. Existing
completion controls accept9 Linux and6 Windows projections and reject57/26 wrong
projections; fourteen malformed/missing/nonregular receipts are rejected, and
the ignored-flush fault is caught. Windows receipt reparse control is created.
Eight Windows lifecycle/selected-stream-release cases pass, including helper
death, cancellation, post-spawn descriptor cleanup failure and rejection of a
native-success report. Worker/helper reaping and pipe EOF are observed. Six Linux
supervisor controls pass for binary stdio, blocked read/write, descendant cleanup
and late/early control-query failure; these synthetic workers are not ANVL tests.
Linux missing-bus setup with full65536-byte stderr returns125 in123ms, preserves
only the filler and reaches EOF with no observed blocked client. Disposable
test evidence is removed; no new persistent experiment directory was introduced.

One concrete harness defect was reproduced: under Python `-O`, an in-memory
always-success completion fault still reports9 valid/57 rejected outcomes because
the assertions are absent. Two existing assert-based test modules now refuse
assertion-disabled startup before imports, argument parsing or launching workers.
One regression in the existing replay test fails first on all four module/flag
subcases (`-O`/`-OO`), then all seven replay tests pass on Windows/Ubuntu. Normal
completion/receipt/fault controls are rechecked after the guards. This repairs
test evidence, not CLI runtime, language semantics or the diagnostic resource
contract. [Python's assertion semantics](https://docs.python.org/3/reference/simple_stmts.html#the-assert-statement)
are the primary basis. One earlier shell-quoting setup error launched no CLI;
it was corrected without a source change and is not counted as an app failure.

The fresh sixteen-record diagnostic is still a real failure: native exit125,
reaped=true, no deadline,1167ms and86159360 peak committed bytes. Worker state
`stopped`, limit `ValueElements`, no invalid/adapter/boundary failure or output,
one host attempt/response/dispatch,255201 transitions and255937512 charged
elements (logical accounting, not resident elements). It is not OS memory
exhaustion, a new CLI error or a pass for useful workload capacity. The existing
limits remain unchanged. Next remains native calls/copyback and then actual
program requalification under the original LOG005 gates; changing limits to
make this diagnostic green is not authorized by this assessment. Source/binary
bindings and actual results are in the [existing inventory](../process-018/repository-first-pass-2026-10-07.csv).
No full acceptance/capacity/performance/60s Windows-deadline campaign, frozen
receipt rewrite, new feature/dependency/file/goal/agent, commit, push or LOG005
closure. This completes only the named CLI-boundary assessment slice.

October9 approved Windows console-detached repair (owner: "Sure approved"):
the shared launcher now uses `DETACHED_PROCESS`, rather than `CREATE_NO_WINDOW`,
for admission/execution and its trusted diagnostic smoke. This avoids console
setup; it is not Job breakaway. Creation-time AppContainer, Job/handle-list
attributes, explicit inherited pipes, controlled environment, active-process
limit1, both268435456-byte memory limits and all protocol/deadline checks remain
unchanged. No helper whitelist, quota increase or memory-oracle reinterpretation.

Two flag-only, in-memory candidate runs passed the fourteen native/configuration
controls but exited1 while deleting the staged probe. Both owned staging/profile
leftovers were subsequently removed using verified exact targets. The file owner
had full access and no surviving worker/crash reporter was found on later inspection;
the exact transient lock holder remains unconfirmed. Do not call these clean passes.
A third candidate with bounded staging deletion retry exited0; deletion completed
after2803ms. Only then was the shared flag fix applied. The existing test fixture
now retries IO/access-denied staging deletion with a5s retry window before rethrowing,
checks the verified directory is gone, and removes its owned profile. This changes
test-file cleanup only, not the launcher's1s empty-Job check or guest limits.
An actual locked-file check against this same cleanup block fails after5135ms
with `IOException`, retains staging, then removes it after the lock is released.
Persistent cleanup failures are not suppressed.

The applied source passes `supervisor-reader.tests.ps1 -Membership
-MemoryAccounting -Containment` with exit0:

- Fourteen original pipe/capture controls and fourteen native/configuration
  controls pass, including normal/exact1MiB admission, three exact rejections,
  escape restrictions, the original pressure oracle, five faults and two missing
  creation-attribute mutations. Every launch still verifies an empty Job.
- Complete measured Job census: only owned probe PID201292; wait258/exit259,
  successful identity/image queries, flag8968, active limit1 and both memory caps
  unchanged. No console helper in this observed invocation.
- Independent pressure check accepts253 one-MiB blocks (265289728 payload bytes)
  and denies the next; native process peak and Job peak both267669504 bytes.
  The separate original strict pressure assertion passes at267706368 bytes,
  below268435456. The literal assertion is preserved, not replaced by this observer.
- Normal admission:822ms/643072 peak committed bytes; exact1MiB admission:
  24ms/7020544 bytes. Staging removal completes after464ms; profile cleanup returns.

Five existing actual-worker checks also exit0: Wasmi and Wasmtime echo both
return42 with inout/trace/effect prefix `[42]`; revoke and cancel preserve exactly
one effect before their terminal classes; ordinary rejection starts no execution
and has no effects. Their execution observations are respectively25ms/741376
bytes,11ms/970752 bytes,15ms/708608 bytes and7ms/716800 bytes. These single local
samples and dated request-generator fixtures are not comparative benchmarks or
fresh compiler/CLI qualification. Read-only cleanup finds zero registered admission
or execution test profiles, zero staged execution directories and no recorded
candidate/applied probe PIDs. Current source bindings and raw results are in the
[existing inventory](../process-018/repository-first-pass-2026-10-07.csv).

The narrow Windows launcher/memory-oracle blocker is resolved by these controls.
Exact historical helper memory contribution remains unmeasured; no all-platform,
release, full-host or LOG005 completion claim. Linux, direct-commit replay and
full repository validation were not repeated for this Windows-only flag change.
Rust/probe sources and frozen proposal/research/approval/result receipts remain
unchanged. No new file/dependency, worker build, goal, agents, commit or push.
Primary basis: [process flags](https://learn.microsoft.com/en-us/windows/win32/procthread/process-creation-flags),
[explicit pipe handles](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/ns-processthreadsapi-startupinfow)
and [file deletion rules](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-deletefilew).

October9 bounded Windows Job membership census (owner: "Ok do that"):
the missing-observer control fails first, then one protected native `-Membership`
trial completes the PID census at the existing EOF fence without allocation
pressure. It queries only this owned Job's PID list and opens listed members
with query-limited/synchronize rights; `IsProcessInJob` rechecks identity and a
zero-time wait distinguishes running from terminated members. Original fourteen
pipe controls pass. The diagnostic remains failing on its single-running-worker
guard, but membership uncertainty is now resolved for this invocation:

| Member | PID | Zero-time wait | Exit status | Identity |
| --- | ---: | ---: | ---: | --- |
| Owned ANVL probe | 150632 | 258 (not signaled) | 259 (still active) | staged `anvl-host-probe.exe` |
| Windows console helper | 182992 | 258 (not signaled) | 259 (still active) | `C:\Windows\System32\conhost.exe` |

Both query successfully, are in the same Job, and are running; neither is a
terminated rejected-child reference. PID list assigned/returned count2 is
complete. Actual policy remains flag8968, active-process limit1 and both memory
limits268435456. These are probe observations, not a new full actual-worker or
cross-engine qualification. The October9 rejected-reference hypothesis is not
the explanation for these two observed members. No guest engine ran.

At this earlier census checkpoint the production launcher used `CREATE_NO_WINDOW` for its console workers.
That flag has not prevented a live console helper in this tested launch. The
helper explains the second member, but its exact committed-memory contribution
and the whole cause of the peak discrepancy are not established by this census.
No new native trials were run after the unexpected-live-member guard failed.

Historical repair recommendation, now owner-approved and executed above: first compare a test-only
`DETACHED_PROCESS` launch with the current launch; preserve all creation-time
AppContainer/Job/handle-list attributes, explicit inherited pipe handles,
environment, quotas, deadlines and cleanup. If the candidate removes the helper
and preserves real normal/max admission and protocol behavior, change the shared
launcher flag and rerun membership, the independent allocation check and the
original strict pressure assertion before the seven remaining controls. Do not
whitelist `conhost`, raise quotas or reinterpret failure to make a test pass.
Detached means console-detached, not Job breakaway. Candidate benefit is avoiding
unneeded console setup/process overhead; compatibility risk is altered stdio/
console behavior, which needs actual testing. No flag candidate or production
fix was executed/applied this turn; no claim the recommendation is yet verified.
Primary basis:
[process flags](https://learn.microsoft.com/en-us/windows/win32/procthread/process-creation-flags),
[explicit standard handles](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/ns-processthreadsapi-startupinfow),
[Job PID list](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_process_id_list)
and [termination status](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getexitcodeprocess).

Read-only cleanup verification finds neither recorded PID still present and zero
`ANVL.Admission.Test.*` profiles. Existing finally paths verify empty Job and
remove staging/profile; all census-opened handles are closed. Script parsing
and literal preservation of the original Job-peak assertion pass. Production
launcher SHA80755dbe... and probe SHA5cee8f30... remain unchanged. Full raw census
and source bindings are in the [existing inventory](../process-018/repository-first-pass-2026-10-07.csv).
No quota, authority, frozen receipt, worker build, new dependency/file, goal,
agents, commit, push, broad CLI/LOG005 closure or Windows qualification change.

October9 bounded Windows direct-commit investigation (owner: "Ok do that"):
one protected native trial uses the existing probe's measured EOF fence and an
in-memory launcher clone with unchanged containment policy. The parent uses `VirtualAllocEx` only
against its owned contained process, verifies every accepted one-MiB region with
`VirtualQueryEx`, and releases all owned regions before EOF. No Rust allocator,
new native fixture, dependency, worker rebuild or production launcher change.
Existing capture budgets/deadline, AppContainer/Job attributes, flag8968,
active-process limit1 and both268435456-byte memory limits remain unchanged.

The first control fails on missing staged observation. One test-only source
construction error drops a constant and fails compilation before any worker
launch; fixing the PowerShell expression permits the single native trial.
Fourteen existing pipe controls pass. The trial accepts/verifies253 private
one-MiB regions (265289728 payload bytes), denies the next commit with error1455,
and denies a268439552-byte commit with the same error. Recorded snapshots:

| Fence | Current private commit | Native process peak | Job peak |
| --- | ---: | ---: | ---: |
| Ready | 823296 | 823296 | 2035712 |
| Positive one-MiB control | 1871872 | 1871872 | 3084288 |
| Before denied one-MiB commit | 266629120 | 266629120 | 267841536 |
| After denied one-MiB commit | 266629120 | 267681792 | 268894208 |
| After denied oversized commit | 266629120 | 267681792 | 268894208 |
| All owned regions released | 823296 | 267681792 | 268894208 |

Thus a failed call raises both peak counters by1052672 bytes while retained
private commit is unchanged. This reproduces the Job peak crossing its cap on
a denied operation; it is not evidence of an accepted oversized region. It does
not prove absence of transient charges or qualify every allocation mechanism.
The oversized attempt adds no further peak. Do not claim native process peaks
exclude failed attempts: this experiment shows they can rise too.

The optional diagnostic itself remains failing: `ActiveProcesses` reports2 at
all six fences despite `ActiveProcessLimit=1`, stopping at its provisional
single-accounting-member guard before later assertions. Microsoft explicitly
[documents temporary increments for rejected associations](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_accounting_information).
The installed SDK26100 and C# field order/class1 agree; there is no demonstrated
layout error. Raw accounting count is not a census of executing workers. The
probe already attempts a denied child, but its identity/exit state was not
collected here; that explanation is plausible, not verified. No further native
trials or seven remaining qualification controls were run after this stop.

Next: one bounded Job PID/exit-state census at the existing EOF fence to
distinguish executing members from rejected/terminated references, then present
any corrected qualification oracle for owner approval. Keep the original strict
Job peak assertion and caps unchanged meanwhile. The optional `-CommitAttempts`
block is diagnostic/reusable, not a passing gate; its code marks the unresolved
accounting-count assumption. Snapshot/return semantics are grounded in
[VirtualAllocEx](https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtualallocex),
[VirtualQueryEx](https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtualqueryex)
and the existing Job/PSAPI primary sources. Parent cleanup verified empty Job;
all253 native regions were released and finally removed staging/profile. Initial
sandbox registry enumeration was denied (its zero count discarded); authorized
read-only retry confirms zero remaining `ANVL.Admission.Test.*` profiles.
Full trial details and source bindings are in the
[existing inventory](../process-018/repository-first-pass-2026-10-07.csv).
No original oracle/authority/frozen receipt, production source, limit, goal,
commit, push, broad CLI or LOG005 completion change. Outcome: investigated and
narrowed, not Windows containment qualification or a proven kernel defect.

October9 scoped admission-memory measurement implementation (owner: "Ok do the
next"): Linux now uses private `--preflight-measured`; the native parser flushes
the unchanged three-field admission record and waits for stdin EOF. The existing
supervisor reads the live cgroup `memory.peak` before closing stdin, then drains,
waits and verifies whole-boundary cleanup. Missing/invalid peak data fails closed;
there is no cached systemd/zero fallback. EOF adds no request/control bytes and
keeps the two-MiB input cap. Ordinary `--preflight`, execution/public result schemas
and all fixed OS limits remain unchanged. This is the exact kernel watermark at
the admission-completion fence, not a claim about later process teardown or a
strict all-time physical-memory bound. Post-exit execution metrics remain outside
this scoped repair.

Fail-first controls expose the absent mode/barrier/kernel reader and missing
Windows allocation counts. The rebuilt native workers pass eight Windows Rust
protocol tests (including exact two-MiB input, EOF retention and extra-byte
rejection), and Ubuntu passes all28 focused tests:21 pipe/dispatch/counter
controls and seven live methods/15 native/configuration cases. Live kernel peaks
are4087808 bytes for normal admission and7233536 for exact1MiB module input;
both have the required half-cap headroom. Missing-counter injection verifies
whole-unit cleanup. The OOM control still reports `oom-kill`/nonzero exit under
the unchanged256MiB cap; no owned admission units remain. Existing dated request
generators are fixtures, not fresh compiler-source binding.

Windows adds a separate `-MemoryAccounting` check in the existing test script,
with a read-only in-memory launcher clone for PSAPI telemetry. The production
C# launcher is unchanged (SHA80755dbe...). Literal probe counts show252 successful
one-MiB blocks/264241152 payload and capacity bytes, followed by allocation denial.
Native process peak commit267763712 is below268435456; actual Job policy readback
is flag8968, active-process limit1 and both memory limits268435456. Fourteen pipe
controls and this independent check pass. The original `-Containment` assertion
is unchanged and still fails after six passing native cases: Job peak268922880
exceeds its ceiling by487424 bytes; seven later controls remain unexecuted. The
independent check does not replace that failed oracle or certify Job-wide bounds.

Recorded in the [existing assessment inventory](../process-018/repository-first-pass-2026-10-07.csv).
Kernel/counter semantics reuse the pinned sources from the October8 investigation;
see [cgroup memory.peak](https://docs.kernel.org/admin-guide/cgroup-v2.html) and
[Windows native process commit counters](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex).
Static Windows/Ubuntu rebuilds and Rust formatting pass; frozen proposal/owner
review/research/implementation receipts retain their hashes. No OS upgrade, new
dependency/framework/file, agents, goal, commit, push, LOG005 closure or broader
CLI campaign. Next is resolution of the Windows aggregate-counter qualification
gate, not an arbitrary tolerance/cap increase or completion claim.

October8 bounded memory investigation (no production fix/limit change): Ubuntu
systemd255.4 on WSL kernel6.18.40.1 loses final peak accounting when pruning the
empty cgroup. Direct live kernel reads observe4153344 bytes for normal admission,
7495680 for exact1MiB input and268435456 for protected allocation pressure;
the corresponding cached service readings are1572864,1740800 and1490944 bytes.
These live reads are sampled high-water lower bounds, not exact final headroom
certificates. Fixed-policy readback confirms memory.max268435456/swap0/tasks2
and cpu.max100000/100000. Pinned upstream systemd255 caches CPU but not memory
before pruning; v256 adds the missing memory cache. This is a measurement/
lifecycle defect, not evidence that the allocation-pressure test used256K.

Windows10.0.26300 confirms both configured limits268435456 and flag8968.
Removable instrumentation retains252 successful1MiB blocks (264241152 logical/
capacity bytes) and observes denial of the next allocation. Native process peak
commit267739136 is below the cap, while Job peak268959744 is above. A marked
no-child ablation still has Job peak268939264 and process peak267710464, ruling
out the rejected child attempt as the sole cause. Exact aggregate-counter
semantics remain unresolved; this does not prove a Job-wide allocation bypass
or strict all-time physical-memory bound. The original failing assertion stays.
All temporary probe changes are removed byte-for-byte (original SHA35639bef...),
and the static Windows probe is rebuilt; production launchers/tests are unchanged.
Measurements and primary-source links are in the
[existing inventory](../process-018/repository-first-pass-2026-10-07.csv).
Next: choose reliable final memory capture (or verify a platform with the fixed
cache), and distinguish configured OS policy, successful allocation/denial and
peak telemetry before changing any qualification oracle. Owner approval is
required for a contract/limit/failure reinterpretation; no such change was made.
Containment qualification, remaining Windows controls and broader CLI/delivery
gates remain open. No goal, agents, OS upgrade, new dependency, commit or push.

October8 preflight containment repair (owner-approved Decision0042 amendment):
the separate native admission process now uses the same creation-time Windows
AppContainer/Job and Ubuntu bubblewrap/cgroup policy as execution, with unchanged
256 MiB/five-second limits. No execution-phase/schema reinterpretation. Shared
launch setup, bounded concurrent capture and whole-boundary cleanup replace the
raw parser launch. The fail-first Linux dispatch control reproduced that launch
before the repair. Sixteen Linux pipe/dispatch controls and six live test methods
(14 native/configuration cases) pass; fourteen Windows pipe controls and six
native normal/rejection/escape cases pass. Windows pressure qualification stops:
exit2 returns after allocation denial, but the Job peak counter reports268914688
bytes,479232 above its configured268435456-byte ceiling. The strict assertion
remains failing; seven later Windows live controls were not reached. Linux's
systemd memory display reports256K for the OOM fixture and is not reliable
headroom evidence; a cgroup peak fd becomes unavailable after group removal.
Implementation is present, not fully qualified. Resolve these memory measurement/
enforcement discrepancies before closing this repair or running broader delivery
gates. The frozen proposal/receipts remain unchanged; the
[assessment inventory](../process-018/repository-first-pass-2026-10-07.csv)
records commands, actual results and limits. No new goal, commit, push or LOG005
completion. Parent request parsing remains outside child containment.

October8 [private fill qualification and comparison](native-fill-runtime-part32-results.json)
fixes the retained memset prerequisite. The non-filling stub first failed47
nonzero fill rows; A/B/C each pass55 probe rows and six independent fault
controls, including verified destination-guard faults. Fifteen concrete runtime
binding controls reject stale/missing/unknown helpers. Forty-one focused receipt
checks pass on Windows/Ubuntu and are registered in the native check gate.
Both baseline A and selected C relink the unchanged23 objects: all ten update
sources at O0/O2 agree on98 normal rows and three wrong artifacts are caught
on17 control rows. The failed part31 receipt and qualified copy remain unchanged.
One bounded comparison uses14 scenarios, three screening repetitions and one
five-repetition confirmation. C uses small scalar stores through32 bytes and
REP STOSB thereafter; the labelled mixed batch median is0.07s vs A0.09s,
while rotating full-buffer medians are both0.17s. These are contained batch
timings on one Intel/WSL host, not app throughput, per-call precision or whole-app
physical-memory proof. The setup filename collision is retained; passing B/C
qualifications were reused. Part32 is complete for this slice. Next remains
private calls/copyback, restricted hosts/actual CLI and original LOG005 gates;
no broader goal, release, commit/push or whole-language completion is claimed.
The part32 input plan stays frozen; its results own the completion status.

October8 bounded harness/caller assessment: one shared dispatch guard now
rechecks named SDK tool bytes for ordinary and interactive launches, including
tools nested behind the timer. The [focused check](../native-backend-001/test-native-tools.py)
passes16 changed/missing-tool controls, two healthy captures and two failure
controls on Windows/Ubuntu. The same check now verifies that the legacy smoke
controller rejects assertion-disabled startup before SDK dispatch. C caller/startup
bytes remain unchanged. This is
dispatch admission evidence, not a new SDK, containment or native-app qualification;
runtime-library pins remain startup checks and hash-to-launch races are not eliminated.
The earlier dashboard refresh hit a Windows mapped-file lock on PROGRESS.md.
The October8 part32 refresh now succeeds; the owning records and generated
dashboard are reconciled without closing any broader task gate.

October7 assessment repairs: the runner capture wait and caller-environment cleanup
are fixed; current measurement writers refuse existing records and check envelope
bindings. Native emitter count/IR/scratch boundary regressions are added. See the
[existing assessment inventory](../process-018/repository-first-pass-2026-10-07.csv)
for the focused checks and remaining limitations; these are maintenance fixes,
not a new native-execution or performance qualification.

The preceding native update attempt [failed](native-update-part31-execute.txt) at
full_groups/O2 because the closed static link lacks memset. Its unchanged
failed receipt (local [path and SHA-256](native-fill-runtime-part32-plan.json))
contains17 matching normal artifacts and three caught wrong artifacts; the final
full_groups/O2 artifact and distinct_versions fixture were not executed.
All23 objects were produced, but that attempt did not qualify the update vertical.
The [part32 fill proposal](native-fill-runtime-part32-plan.json) now references
the actual failure, not an absent results file. October8 primary-source research
retains a minimal REP STOSB fill baseline and adds two optional baseline-ISA
comparisons under the same independent correctness/fault tests. Correctness and
the unchanged update relink come first; bounded tuning is not a delivery
prerequisite or a fastest-code claim. The proposal records sources, counterevidence,
measurement controls and stop/reopen conditions. That proposal is executed at
the part32 checkpoint above; its original failed predecessor remains evidence,
not the current blocker. No live goal or worker assignment is claimed.
LOG005/M3-001 remain open; next implementation is private calls/copyback, restricted hosts,
the actual CLI and original delivery gates. No app-speed, physical-memory,
public-language, release or whole-process-tree containment claim.

### Previous checkpoint: part31 start (dated, superseded by failed execution above)

October6 part31: [array replacement qualification](native-update-part31-plan.json)
is in progress. Existing ArrayUpdate semantics are implemented with owned compact
snapshots and branch-gated stores; first eligibility red/green and47 Windows
scoped checks pass. Full ten-source O0/O2 production is running; source/reference/
SSA/literal observations and three wrong artifacts still require complete native
execution, so no update promotion yet. Exact Unit-write source restriction stays
negative; existing-supported nested empty-byte-array elements test zero storage
with nonzero logical length. No source/SSA policy, entry ABI, cap or grant changes.
Initial replacement is O(array bytes), not an app speed claim. Read-only review
finds no material emitter/controller defect. Next finish this dependency, then
reachable private functions and alias-safe normal/panic copyback, hosts/real CLI
and original LOG005 gates. Goal active; no unchanged full validation/research.

### Previous checkpoint: part30 (dated evidence)

October6 part30: [private copy and source aggregate reads](native-memory-runtime-part30-results.json)
qualify the missing explicit static memcpy leaf and finish all seven frozen
ANVL-source O0/O2 read fixtures:80 normal rows,25 control rows/four wrong artifacts
caught. Reuse all18 original objects; failed part29 receipt stays unchanged.
The copy primitive passes26 independent byte/extent/ABI rows and five fault
controls, including the over-read mutant's own verified guard map. Seven stale/
missing/unknown-runtime/receipt controls reject. Reviewed receipt-symlink gap has
a separate failing/green regression and exclusive creation fix. No ambient libc,
SDK/backend/workload/ceiling/source/accounting/grant/default changes. This is
experimental Linux read execution, not log throughput, physical-memory safety,
production admission/accounting, native Windows or LOG005 closure. Dated46/48
Rust checks are reused, not re-run unchanged. Next: needed private aggregate
arguments/calls/update and alias-safe normal/panic copyback, then restricted hosts,
actual ANVL CLI and original gates. Goal active; M3-001 quality pending. No full
SDK/repository/matrix repetition or support/performance inflation.

### Previous checkpoint: part29 (dated evidence)

October6 part29: [memory-backed aggregate reads](native-memory-part29-results.json)
clear the full4096-group O0/O2 codegen failure. All29 source/reference/SSA/literal
rows agree; all18 objects compile. Native execution matches74 normal rows across
six original sources at O0/O2 and new swap O0; three wrong controls are caught.
Swap O2 linking fails with an optimizer-generated memcpy dependency; its snapshot
control is not executed, so the full read vertical is not promoted.46 Windows/48
Ubuntu scoped checks pass. Reviewed LLVM-name collision fixed by a failing/green
cyclic regression. Explicit group scratch1181312 bytes is not physical peak or
real4096-record log capacity. Next qualify the minimum explicit private static
copy leaf and reuse bound objects in a separate receipt, preserving this failure.
No ambient libc, lowered workload, raised ceiling, SDK/backend/semantic/default
change or owner blocker. Calls/update/copyback/hosts and original LOG005 gates
remain; goal active, M3-001 quality pending. Full repository/SDK/matrix repetition
and performance/support inflation remain excluded.

### Previous checkpoint: part28 (dated evidence)

October6 part28: [source aggregate-read candidate](native-aggregate-part28-results.json)
is implemented, but full-size native qualification failed. Source/reference/SSA
assertions agree on19 valid rows including the real Group[4096] shape. Nine partial
objects compile; pinned LLVM23 crashes during O0 SelectionDAG for full4096 groups
after opt succeeds. No final manifest, native aggregate execution or killed controls.
44 Windows/46 Ubuntu scoped checks pass, including caller fuel and the reviewed
aggregate-equality fail-closed fix. Those checks do not qualify the native candidate.
LLVM frontend guidance discourages wide aggregate values. Next: compact memory-backed
field/index lowering with snapshot-correct storage/parallel edges, reusing the same
six frozen sources and full4096 O0/O2 workload. No smaller-group substitution,
ceiling/SDK/backend/semantic change or owner blocker. Calls/mutation/copyback/hosts
and all original LOG005 gates remain. Goal active; no performance/support inflation.

### Previous checkpoint: part27 (dated evidence)

October6 part27: [compact checked-source native memory layouts](native-layout-part27-results.json)
are implemented and target-qualified. Current complete grouping source admits
with the existing diagnostic settings; layouts derive from its checked nominal
context. O0/O2 separate LLVM probes match43 independent size/alignment/offset/stride
queries; widened-byte and packed-record artifacts are caught.35 native-crate
checks pass on Windows and37 on Ubuntu, including exact scalar/nominal identity
and shared-fuel controls. Group[4096] layout is1179648 bytes with only eight metadata
nodes; these are allocation-layout sizes, not measured peak memory or speed.
No new ANVL aggregate/native app execution is claimed. Next: read-only aggregate
fields/indices/checked bounds, then real grouping calls/mutation/normal and failing
inout copyback, then restricted hosts. M3-001 quality and original LOG005 gates
stay open. No native Windows/full-M3 claim; delivery goal remains active.
Primary records are current; prior generated-progress/matrix failures remain
dated auxiliary limitations and are not retried without a changed condition.

### Previous checkpoint: part26 (dated evidence)

October6 part26: [checked unsigned native execution](native-arithmetic-part26-results.json)
passes on Linux. Four real ANVL source fixtures produce exact reference/SSA/literal
agreement on120 valid boundary rows. O0/O2 native runs match256 normal rows including
malformed inputs and exact PanicInfo definition/node/payload. Three valid-but-wrong
overflow, signed-order and same-payload wrong-site artifacts are caught.30 distinct
native-crate checks pass on Windows and32 on Ubuntu across all-target and added
full-fixture runs; no native Windows or broad language support inference.
Current source bitwise/unary and else-if gaps remain explicit; the fixture uses
supported nested blocks without frontend changes. Next: smallest real log-app
aggregate/call/panic prerequisite using the existing inventory, then restricted
host integration. M3-001 quality, production artifact/accounting/containment and
original LOG005 gates remain open. No speed/capacity claim; goal stays active.
Known matrix-snapshot failure stays auxiliary; direct records own evidence.

### Previous checkpoint: part25 (dated evidence)

October6 part25: [real-source native scalar/control-flow execution](native-scalar-execution-part25-results.json)
passes on Linux. Actual ANVL source traverses checked SSA, conservative LLVM and
a private static SysV caller outside the compiler. O0/O2 match frozen full-u64,
observable loop/branch and malformed bool/u8 rows. Branch, bool-guard and targeted
loop-phi wrong artifacts compile/run but fail independent literals. An exact
synthetic edge-identity regression catches an incoming-predecessor fault and is
restored.26 native-crate checks pass on Windows and28 on Ubuntu; no native Windows
target is inferred. The caller/security/framing controls remain test infrastructure,
not production runtime/accounting or log-app qualification. M3-001 quality and
delivery goal stay in progress. Next: checked arithmetic and source-accurate
artifact-owned PanicInfo, then the existing aggregate/call/host queue. No latency,
physical-memory/capacity or LOG005 completion claim. Prior matrix-snapshot write
failure remains auxiliary; primary records own current evidence.

### Previous checkpoint: part24 (dated evidence)

October6 part24: the [private scalar codec](native-scalar-contract-part24-results.json)
passes with real ANVL entry signatures, canonical bool/unit/unsigned words and
separate status/value/reserved output. It preserves the full u64 value range.
Two deliberate bool/width faults are caught and restored.22 native-crate checks
pass on Windows and24 on Ubuntu; the eight new codec tests are not native
execution. u16 is codec-only because current source elaboration excludes it.
The [contract reconciliation](native-contract-results.json) keeps M3-001 quality
pending: actual SysV caller/entry execution and emitter-owned artifact/panic
binding remain. Next: real verified-SSA scalar emission/contained execution,
then branches/checked arithmetic/cycles in the existing staged queue. SDK
qualification from part23 is reused without an unchanged rerun. No speed,
capacity, source-feature or LOG005 completion claim; delivery goal stays active.

### Previous checkpoint: part23 (dated evidence)

October6 part23: [closed compiler-tool qualification](native-toolchain-part23-results.json)
passes. The typed adapter reuses the pinned Linux SDK, existing runner and
prlimit; actual LLVM O0/O2 objects and invalid-input/stale-identity controls pass.
Fourteen native-crate checks pass on Windows and sixteen on Ubuntu, including
the four source-admission checks per host. Two deliberate boundary bypasses
are caught on Windows and restored. Compiler-tool evidence is not ANVL-native
execution: private scalar codec, actual source lowering and guest containment
remain pending. M3-001 and the delivery goal stay in progress. Next: implement
the frozen scalar calling contract, then actual scalar/control-flow execution.
No timing, capacity, source feature or LOG005 completion claim is added.
The results retain the loader failure/fix, review limits and selected bindings.

### Previous checkpoint: part22 (dated evidence)

October6 part22: the owner approved the replacement implementation goal with
"Ok let's make it a goal and make sure we're doing it correctly". The goal is
active. It explicitly authorizes the bounded internal native prerequisites
needed by the real ANVL app, following Decision0044 and M3 dependency order.
The part13 feasibility-only stop is historical; original LOG005 acceptance,
semantic/accounting/default contracts and later release gates still apply.
The [native delivery plan](native-delivery-plan.md) owns staged qualification.
The [first native admission slice](native-admission-part22-results.json) consumes
verified SSA and reuses checked source-context admission and the caller budget.
Four checks pass on Windows and Ubuntu; removing re-admission is caught by both
the missing-context and exhausted-budget tests, then restored. M3-001 is in
progress; the closed SDK/tool/target/private ABI boundary remains pending.
Next: qualify that boundary, then conservative scalar/control-flow LLVM emission
and real execution before aggregate/call/host integration. The existing pinned
controller is test infrastructure, not yet a production closed adapter. No new
executed native support, performance result or completed LOG005 gate is claimed.
Parts9/11-13/19-21 remain dated evidence; the rejected part21 packing candidate
is not reopened without a different hypothesis. Current native work takes
precedence over the part21 next-representation suggestion below.

### Previous checkpoint: part21 (dated evidence)

October6 part21: the owner approved all three follow-ups. The
[larger comparison and compact-buffer experiment](compact-buffer-part21-results.json)
are complete. Retain immutable identity sharing: actual128-record CLI elapsed
25.953s->6.141s on Windows and17.572s->3.823s on Ubuntu; native peak about60%/63%
lower. These are fresh single-pair screenings, not latency guarantees or4096-group
qualification. All variants preserve exact output and logical counters.

Do not retain this private compact-byte candidate. It reduces allocation in the
mutating-helper discriminator, but128-record CLI is7.38% slower on Windows and
only1.15% faster on Ubuntu, missing the predeclared10% benefit on both. Its
[reproducible patch](compact-buffer-part21-candidate.patch) and receipts are
archived; both runtime sources are restored exactly. One source-level snapshot
regression and two tightened allocation guards remain.252 scoped candidate checks
passed on Windows; Linux candidate coverage is limited to actual worker/CLI pairs,
not symmetric full qualification.14 retained checks and normal-limit contained
worker controls pass on both hosts. Normal worker limits/source/binaries restored.

Next: before another representation experiment, identify an avoidable expanded
materialization or generic aggregate transfer on the actual workload. Do not
repeat the same packing integration or broad research; part9 conversion
counterevidence remains relevant. Full capacity, helper-snapshot accounting,
worst-case reports and original LOG005 gates remain open. App goal status and
research/support/task counters are unchanged. Results own detailed evidence and
documentation limitations; the larger-counter approval blocker below is historical.

### Previous checkpoint: part20 (dated evidence)

October6 part20: [immutable identity storage](identity-storage-part20-results.json)
is retained after normal-limit small-input qualification. Sharing private immutable
digest fields shrinks RuntimeValue slots96->32 bytes and makes identity clones
allocation-free, without changing identities, payload semantics or logical charges.
Two-record actual CLI screening: Windows4.375s->2.422s, Ubuntu3.847s->1.030s;
physical peak falls about63% on both.290 checks per host pass, including the
corrected pre-existing affine-match diagnostic assertion, reproduced on baseline.
Single pairs are not latency guarantees or128-record/full-capacity qualification.
Auto-review rejected temporary larger counters; no worker limit edit occurred.
An explicit owner approval question is pending for the128-record comparison.
Normal worker source is unchanged and both normal binaries rebuilt/contained.
Next: larger comparison only with permission, then compact lifetime/copy work
preserving part9 counterevidence. Packed storage is not implemented by this slice;
a64KiB byte array still occupies2MiB in element slots. Original LOG005 gates and
app goal's blocked state remain unchanged; direct owner request authorized this
bounded improvement. Results own current evidence and documentation limitations.

### Previous checkpoint: part19 (dated evidence)

October6 part19: the owner approved accounting correction, preflight comparison,
bounded8MiB qualification and separate physical measurement. See the
[frozen plan](accounting-part19-plan.json) and [results](accounting-part19-results.json).
The explicit reference-only BorrowedIndexV1 policy and two-pass preflight are
implemented; legacy accounting and normal worker/launcher limits remain default.
Actual128-record CLI checks pass on both hosts. Full4096-group capacity still
fails:32M interpreter transitions,7.654B elements, no output, clean reaping.
The old whole-buffer charge is no longer the first stop; lowering a counter is
not a runtime speedup.8MiB streaming boundary tests pass, but worst-case report
rendering and8MiB launcher/native qualification remain open. Next: reduce actual
interpreter/copy work and qualify helper-snapshot/materialization accounting,
then revisit capacity; do not merely increase another ceiling or expand native
scope. Direct approval supersedes the owner questions below. The app goal remains
blocked in its UI record; this batch did not clear, replace or resume it. Original
LOG005 acceptance stays open. The results record owns final validation and
documentation freshness, not historical statements below.

### Previous checkpoint: part17 (dated evidence)

October6 part17: the LOG-005 goal remains active and its original acceptance is
not complete. The following checkpoints supersede the historical next-step text
below; none approves a stable profile or expands native implementation scope.

- [Part13 native feasibility](live-cli/native-preflight-results.json) compiled
  and admitted the real grouping source to verified W64 SSA, but stopped before
  native execution: loops, compact aggregates, u64 and aggregate calls/inout
  copyback need substantial backend work. No native speed or support claim.
- [Part14 actual CLI qualification](live-cli/qualification-part14-results.json)
  passed 80 CLI vectors per host plus 16/64/128-group worker/CLI pairs under the
  temporary diagnostic profile. Original worker source and binaries restored.
- [Part15 full-capacity check](live-cli/ceiling-part15-results.json) failed the
  4096-group acceptance case at the 32B logical-element allowance, without an OS
  deadline or physical-memory failure. Smaller successes do not close capacity.
- [Part16 capacity analysis](live-cli/capacity-envelope-part16-results.json)
  establishes that three current preflight passes alone require 40,069,321,800
  reference elements on that fixture. Sorting-only changes cannot close this
  gap. Permitted maximum report sizes also exceed the 1MiB output allowance;
  an 8MiB qualification candidate is proposed, not approved or adopted.
- [Part17 output boundaries](live-cli/output-boundary-part17-results.json)
  adds two interactions to the existing source-backed adapter suite. Nine tests
  pass per host; a premature-cap fault loses B from expected AB and is caught.
  Original production adapter restored exactly. This is scoped regression
  coverage, not maximum-output or full-CLI qualification.

Owner direction is pending on scoped native prerequisites versus further
source/reference work, and on qualification of the 8MiB output candidate. No
reply or approval is inferred from goal continuations. Preserve the existing
semantic/accounting/grant/default contracts and do not repeat profiling or full
gates while their known prerequisites remain unchanged. LOG-002's historical A1
closure was deliberately reopened for changed inputs; a narrow replay cannot
replace its required current qualification. Final A1/P03/routes, stable profile,
clean setup and repository gates remain. Part18 reconciles this main plan after
the earlier write failure. A documentation-only cascade follows; its command
result owns generated-view freshness, not the historical file-error records.

### Previous checkpoint: part13 (dated goal-start record)

October6 part13: the owner approved the replacement LOG-005 delivery goal with
"Okay make the goal you need to make and go". The app goal is active, replacing
the blocked historical goal. Original LOG-005 acceptance stays unchanged.
One bounded real-log-kernel compiled-execution feasibility investigation is now
an explicit exception to application-first/native-later ordering; full M3,
production-native promotion, new contracts and stable profiles are not approved.
First check source-to-verified-SSA and existing native adapter prerequisites.
Reuse Decision0044 and parts9/11/12; do not start another profiling campaign.
Stop the native branch if it needs substantial M3 work and present the exact
missing obligations; continue unaffected authorized delivery qualification.
This prerequisite review adds no executed native support or speed claim.

### Previous checkpoint: part12 (dated evidence)

October6 part12: [same-result baseline and post-cache profile](live-cli/post-cache-results.json)
is complete under the [bounded plan](live-cli/post-cache-plan.json); no further
production optimization was made. Python oracle warm128-record analyze+render is
1.110ms Linux/1.581ms Windows (median block means), with matching literal outputs.
It is batch-based and lacks ANVL compilation/admission/containment, so this is not
a whole-product speed ratio or streaming-memory comparison. Cold process costs
and ranges are recorded separately.

Current Linux128-record probe: compilation0.987s, execution8.285s. Within execution,
remaining scans take39.8%, COW26.9%, selected other copies0.3%, unassigned work32.9%.
Walker visits fall92.6% from dated part10 to457M; indexed shape-cache hits97.23%.
Compilation dominates the2-record case, not the128-record case. Probe timings vary
and are not an additional speedup claim.26 oracle tests per host,67 Linux runtime
tests, final4 probe tests/strict lint and10 saved-data checker faults pass.
808 worker/8 oracle archive bindings verify; four sources and both normal binaries
restore/match exactly. The part11 optimization is retained.

Recommended next experiment: scope one representative real log kernel through
the existing approved optimized-backend direction, explicitly covering compact
aggregate layout, boundary conversions and differential correctness. This is a
recommendation, not new M3/ABI/profile/goal authority. Do not assume that another
reference-cache tweak or removing compilation alone will close the millisecond gap.
No repeated profiling now; remaining LOG005 hostile/group/profile/backend/A1/P03
and full-repository gates stay open. [Documentation outcome](live-cli/post-cache-documentation.json)
owns generated freshness; research/support/task counters unchanged, no commit/push.

Prior completed part11:
October6 part11: [shared-value metadata reuse](live-cli/metadata-lifetime-results.json)
is implemented and retained under its [bounded plan](live-cli/metadata-lifetime-plan.json).
Actual128-record CLI falls44.625s ->14.250s Windows and30.986s ->7.714s Ubuntu
in single before/after screenings, not statistical latency guarantees. Small-input
time improves and native peak is near-flat. Shared-root metadata adds48 bytes,
not per element. Extra-call allocation falls3.253MB ->0.104MB.82 ordinary and6
isolated checks/probes pass per host, plus strict lint and two stale-cache fault
kills. Existing gate now includes snapshot allocation guards. Six receipts/2408
archive bindings reconcile. Original worker limits restored exactly; normal
binaries rebuilt and contained controls pass. Larger-input diagnostic limits do
not qualify normal-profile capacity. No semantic/profile/approval/counter/goal
change, commit or push. [Documentation outcome](live-cli/metadata-lifetime-documentation.json)
tracks generated freshness separately.

Next: remaining LOG005 hostile/group-distribution/stable-profile qualification,
backend/A1/P03 and final build-empty/full-repository gates. Stop this optimization
batch; reopen for a named failing workload/resource requirement. Packed storage
stays deferred; LOG005 remains open. Older next-step statements below are dated.

Prior completed part10:
October6 part10: [actual runtime attribution](live-cli/runtime-attribution-results.json)
is complete under the [bounded plan](live-cli/runtime-attribution-plan.json).
On128 records, shape/target/affinity checks visit6.189B nodes and take27.128s
of33.042s instrumented execution (about82.1%). The existing cache hits45055 of
80181 lookups (56.2%). Selected ordinary aggregate copies take0.033s; COW2.384s,
mostly nested4096-root aggregates. These are measured mechanism costs, not a
speedup: the worker is27.977s baseline/33.944s instrumented, one pair only.

Two/128-record baseline and probe preserve exact outputs, observed logical work,
return/flush/host/native/reaping checks.64 Linux runtime tests plus strict lint,
3 focused Windows checks, intended missing-hook reds and saved-data checker
faults pass.806 archived bindings verify; four temporary production files and
both normal worker binaries match their pre-batch hashes. No optimization,
profile, API, dependency, authority or historical counter change is retained.

Next: a compatibility-gated metadata-lifetime experiment, carrying successful
shape/target/affinity facts with the exact immutable shared value version across
reads/calls, with fresh budget charging and invalidation on mutation/rebinding.
Discriminate against the simpler scratch-free check; require actual worker gains
and bounded extra memory. Packed public storage remains deferred. Missing hostile,
group/profile/backend/A1/P03/final LOG005 gates remain open; the app goal is not
replaced/resumed. [Documentation outcome](live-cli/runtime-attribution-documentation.json)
records generated-view freshness separately. Do not rerun completed measurements.

Prior completed part9:
October6 part9: the owner's [three-factor ablation](live-cli/buffer-ablation-plan.json)
is complete at the **isolated byte-buffer prototype** level, not in eight full
interpreters. [Results](live-cli/buffer-ablation-results.json),
[prototype](../../crates/anvl-elaborate/examples/ablate_buffer_metadata.rs) and
[reproduction/checker](live-cli/buffer_ablation.py) preserve all8 combinations.
A=flat validation, B=metadata reuse, C=packed bytes.192 cells/1344 samples per
host cover four sizes, read-once/repeated-read/mutation and hot/cold boundaries.

There is no universalABC winner. For65536 bytes/32 reads including conversion,
AB's median is1.4072ms Windows/0.326075ms Ubuntu; ABC is2.8869ms/0.470545ms.
B/AB timing ranges overlap; AB deterministically removes the remaining worklist
allocation. Packed payload is96x smaller, but conversion-inclusive allocation
is12.714MB versus6.291MB forAB. Packed storage wins the tested mutation-heavy
screen and hot-resident operations; A overlaps with C and B loses reuse under
conservative mutation invalidation. These are mechanism results, not ANVL speedups.

Six tests/strict lint pass per host, with3 intended initial reds, a caught and
exactly restored stale-cache fault, and checker controls.67 below-resolution
Windows samples are marked, not discarded or called zero-cost; checker recovery
reuses saved CSV.714 bindings/358 distinct shared archives reconcile. Production
runtime and worker are unchanged; prior ownership moves remain retained. No
research/support/task completion counters or profile/goal authority changed.

Next: attribute actual log-runtime metadata/copy hot paths and existing cache
hits/misses before integrating A+B or an end-to-end packed lifetime. Avoid
repeated pack/unpack shims; require admission/alias/mutation/host/SSA/output
compatibility and actual-worker gains before adopting C. No fullLOG005 closure;
hostile/group/profile/backend/final gates remain open. One documentation cascade
is recorded in [batch documentation outcome](live-cli/buffer-ablation-documentation.json).

Prior completed part8:
October5 part8 (completed October6 UTC): the [owned-handoff comparison](live-cli/ownership-plan.json)
retains both small moves; [results and reproduction](live-cli/ownership-results.json).
Four versions compared: baseline, input move, final-inout move, both. For a65536-element
inout array, requested memory falls13.1115MB ->6.8200MB ->0.5286MB (either single
change has the middle cost); combined incremental allocation peak falls6.2952MB
to0.5263MB. Windows W64 handoff median3.5927ms ->0.3422ms is a focused screening
result, not whole-program throughput or total process memory. Target validation
still scans; value semantics, shared-snapshot copying and logical charges stay intact.

80 ordinary and5 isolated checks/probes pass per host, with strict lint and one
original-profile contained two-record worker control on Windows/Ubuntu. The new
allocation guard fails baseline and either one-sided version, passes combined,
and joins the existing live-budget gate automatically. No profile/approval or
historical research/support counters changed. Normal binaries were rebuilt.
The CLI only loses one small filter-entry copy, not its dominant per-record cost.

Next: attribute remaining inner-run payload copying and repeated metadata work
before selecting a compact-byte/shared-storage/fused-check experiment. Keep equal
validation/lifetime/accounting contracts; do not repeat rejected part7 or assume
millisecond whole-command performance. Hostile/group-distribution/stable-profile,
backend and finalLOG005 gates remain open. The app-owned blocked goal is unchanged.
Part7's saved tracking patch now applied successfully; no old measurements rerun.
One batch documentation cascade is recorded in [documentation outcome](live-cli/ownership-documentation.json).

Prior completed part7:
October5 part7: the owner-requested [traversal experiment](live-cli/traversal-plan.json)
is complete and rejected; [results](live-cli/traversal-results.json),
[receipts](live-cli/traversal-receipts.json) and [unapplied candidate](live-cli/traversal-candidate.patch).
Isolated65536-element affinity scratch requests fall524296->80 bytes, but the
contained128-record worker takes31.283s versus28.479s, with unchanged native peak.
One sample per variant/input is screening, not a statistically proven slowdown.
Original runtime/profile/normal binaries restore exactly; no speedup is retained.
60 candidate Windows runtime tests and3 allocation controls pass. The retained
nested metadata test catches a skipped child and passes original on both hosts.
1194 new archived bindings verify; no support/stable-profile/LOG005 claim.

Next: measure actual repeated metadata visits/copy traffic on128 records before
fused/reused checks or representation changes. Do not repeat the rejected generic
depth-stack candidate unchanged. Discussed1-5ms warm/10-100ms precompiled-command
targets are provisional aspirations, not current performance or acceptance budgets.
Remaining hostile/group-distribution, stable-profile/backend and fullLOG005 gates
stay open. Earlier compiler/inout improvements remain intact. No app-goal changes.

Prior completed part6:
October 5 part 6: the [fixed-capacity cross-host slice](live-cli/stream-growth-plan.json)
passes; [results](live-cli/stream-growth-results.json) and
[receipts](live-cli/stream-growth-receipts.json) retain all limits and failures.
16/64/128 one-service records pass on Windows/Ubuntu through both the supervised
worker and actual CLI. Input hashes and work counters agree across hosts;
128 records cross the input chunk boundary. Observed peak growth is0.0821%
(Linux cgroup) and0.3225% (Windows Job commit), not an arbitrary-stream proof.
Actual128-record commands take28.722s/35.329s for6272 bytes: throughput remains
a material usability risk, not a speedup or stable-profile claim.

The Windows test checker gap has an actual red/green and saved-evidence native
exit fault control. Eight receipts/3176 archived bindings verify. Worker source
and both normal executables restore exactly; no temporary profile remains.
The former plan/results write blockage is resolved without forced replacement.
Next: remaining acceptance/hostile/group-distribution checks under the frozen
candidate, retaining runtime cost as an explicit risk. No automatic limit raise,
new compiler rewrite, normative change or LOG005 closure. One documentation
cascade follows this batch; its outcome is recorded separately.

Prior completed part 5:
October 5 part 5 is complete: the [syntax-span index](live-cli/span-index-results.json)
is retained. Actual CLI medians fell18.7-23.0% on two measured workloads;
compiler allocation rose0.13%, peak memory was roughly unchanged, and the tiny
program control slowed85.8us.53 affected tests pass per host, with strict lint,
frozen graph witnesses and a caught/restored wrong-tie fault. This is not a
stable profile or LOG005 closure. [Receipts](live-cli/span-index-receipts.json)
preserve scoped evidence and limitations.

The owner's "So do next" authorized part6 above. Do not repeat these completed
slices or adopt permanent limits. The app-owned blocked goal is not recreated
here; its old dependency-approval wording is historical and superseded by
recorded approvals, not a new approval request.

Historical part 4 checkpoint (its next-step wording is superseded above):
October5 layer-review part4: [outer-phase plan](live-cli/phase-cost-plan.json),
[compiler-subphase followup](live-cli/phase-cost-compiler-plan.json) and
[measurements/reproduction](live-cli/phase-cost-results.json). Reused the archived
profiler on the same two reference-CLI inputs with unchanged limits. Compilation
takes57.2%/74.2% of instrumented worker time; execution42.0%/24.7%. The followup
locates52-53% of compiler time in semantic materialization,26% in elaboration,
16-17% in type checking and less than1% in parsing. These are local diagnostic
observations, not release benchmarks, a proven cache-regression cause or speedup.
Compiler requested allocations match exactly350893235 bytes across layouts.

Independent output/work/return/flush/reaping and silent bypass checks pass.
Final checker replay accepts four recorded workload positives and rejects wrong
work/swapped labels for each marker layout; this is checker validation, not
compiler mutation coverage. Four receipts/1576 archived bindings verify. All four
temporary production files and normal Linux worker restore by exact hash;
Windows/runtime/kernel stay unchanged. Restored normal CLI primary inputs and
two-record file control pass. No production optimization is adopted in this pass.

Next bounded part: test one per-module syntax-span lookup index in semantic
materialization against the current repeated full-list search. Preserve exact
priority/tie selection, graph identities, error/admission behavior and both
logical widths; measure allocation, compiler and actual CLI cost before retention.
The function's contribution inside the measured semantic interval is still a
hypothesis; repeated containment scans are countercandidates, not authorization
to rewrite everything. The JSON cache remains deferred. Larger-stream/cross-host
stable-profile and final LOG005 gates remain open. This direct owner-requested
slice does not clear/replace the app-owned blocked goal or re-request resolved
approvals. Source records are current; generated cascade is not yet claimed fresh.

October5 layer-review part3: the [preregistered key-span cache](live-cli/key-span-plan.json)
is tested and deferred; [results and reproduction](live-cli/key-span-results.json),
[receipt manifest](live-cli/key-span-receipts.json) and
[unapplied candidate](live-cli/key-span-candidate.patch). Actual reference-worker
charged work falls11.1%/27.1% on the two primary CLI workloads, but actual command
medians are5.20%/8.67% slower with broad variability and nearly unchanged native
peak memory. The primary numeric thresholds pass; the preregistered ambiguity
rule selects restoration because no end-to-end speed or physical-memory benefit
is demonstrated. Four candidate inputs pass; full candidate semantics/faults and
cross-host qualification were not run after deferral. The new eight-boundary
fixture test passes the original parser and is retained opt-in to avoid adding
38s to ordinary CI. This is not a fully qualified cache or proven regression.

Original kernel and rebuilt Linux worker match their baseline hashes; Windows
worker and prior inout optimization are unchanged. Restored two-record control
passes; eight receipts/3136 archived bindings verify. Baseline timing repeats
used the frozen baseline binary while candidate source stayed in the checkout;
the manifest explicitly binds embedded source through the initial binary/archive.

Part3 handoff (resolved by part4 above): attribute compilation/startup versus execution cost using
existing profiling tools on these representative reference-CLI inputs before
another parser algorithm experiment. The cause of the elapsed observations is
not established. Larger-stream/cross-host profile and final LOG005 gates remain.
Source tracking is current; generated PROGRESS/design views remain unrefreshed
after the prior mapped-file lock, with no unchanged retry in this batch.

October5 layer-review part2: [plan](live-cli/layer-cost-part2-plan.json) and
[results](live-cli/layer-cost-part2-results.json). Probe readiness is restored:
the current source needs141854 type-response accounting bytes; exact/one-below
controls identify that boundary. A response-only correction also exposed stale
semantic PropertyBytes. The probe now uses the existing private worker's
type/semantic/executable ceilings, with no production/default/runtime changes.
Its ordinary compilation-readiness test passes on Windows and Ubuntu, covering
logicalW32/W64; the Windows debug gate costs about11s in this local sample.

The bounded Ubuntu/W64 width survey produces18 rows: SSA1/4/16 and reference1/4
complete; reference16 stops at ValueElements. SSA4->16 median runtime grows18.71x
and allocation traffic7.55x; extra live heap stays about6MiB, not process RSS.
Two receipts/744 archived bindings verify. This is evidence of growth worth
investigating, not a formal Big-O proof, completed reference16 cost or speedup.

Part2 handoff (superseded by part3 above): preregister one ANVL per-object key-span-cache candidate
with overflow fallback, preserving decoded duplicate identity, nesting and error
precedence. Compare small/wide/long-value/deep/overflow cases and actual memory,
work and time before keeping it. Sorting/hash indexing remain alternatives,
not three speculative implementations. No algorithm change is delivered yet.
The older part2 queue below is superseded; compiler subphase attribution and
larger-stream/cross-host profile qualification remain later bounded work.

October5 layer-review part1: [bounded plan/research](live-cli/layer-cost-pass.json)
and [results](live-cli/layer-cost-results.json). The repository gate now selects
the two existing inout allocation regressions in release/single-thread mode;
orchestration failure controls and actual allocation tests pass on both hosts.
One existing Ubuntu/W64 JSON-width probe was attempted unchanged and stopped at
T3007 during source type checking, before any scaling rows.375 archived bindings
verify; no limits were raised and no current scaling result is claimed.
The updated contribution policy requires workload-specific growth, time/memory
and tradeoff evidence, not Big-O alone or speculative structure replacement.

Part1 handoff (resolved by part2 above): identify the exhausted checking budget and reconcile the old
probe with already approved application compilation settings; add cheap probe
readiness coverage before resuming scaling/algorithm comparisons. The current
JSON measurements remain historical. Compiler subphase attribution and bounded
larger-stream/cross-host qualification follow at their applicable decision gates.
This is not a new all-language research campaign or a permanent profile change.

October5 performance successor: the owner-approved [bounded pass](live-cli/performance-pass-batch.json)
is complete at its recorded scope; [results, counterevidence and reproduction](live-cli/performance-pass-results.json).
The retained private inout-entry snapshot optimization cuts actual Linux2/16-record
runtime allocation traffic15.2%/16.1% and cgroup peak about324->224MiB. Output,
logical work and compiler allocation stay unchanged.61 regular and2 isolated
allocation tests pass per host; raw ordering/alias literals and an intentionally
wrong-copyback fault discriminate behavior. The test-model refinement and2 mistaken
profiler-stderr fixture selections are explicitly retained, not hidden. Single-level
mutating-call allocation rises4.7% in the microcontrol; no universal/statistical
speedup claim. Existing profiler/fixtures were reused, not a new framework.

Temporary instrumentation and profile are removed; all3 temporary source files
match pre-pass bytes, and normal Windows/Linux worker binaries are rebuilt with
the runtime candidate. Seven-record/full-line private-profile controls and3 Linux
default-limit controls pass. This is physical-copy improvement, not reduced
cumulative logical charging or original-profile capacity qualification.

Pre-optimization capacity checkpoint: the owner approved the bounded capacity experiment
("Sure I approve the experiment"); [authority and frozen plan](live-cli/capacity-experiment-batch.json),
[results and reproduction](live-cli/capacity-experiment-results.json).
All three Linux W64/reference workloads pass: seven-record Unicode,16 records,
and one valid65536-byte ASCII line. Exact output, typed return0, flush and native
reaping are confirmed; supervisor elapsed2.966/4.241/3.674s, cgroup peaks about324MiB.
Temporary32B-element/64B-logical-byte/32M-transition allowances were used with the
unchanged1GiB/60s native caps. Source and normal binary are restored byte-for-byte.
This closes the approved experiment, not original-limit acceptance or LOG005.

Next decision: scope a bounded candidate-profile qualification across both hosts
and larger/hostile workloads before permanent adoption. Prioritize fixed-capacity
stream-length growth, not another small-input pass or blanket research. The closed
capacity and performance batches do not authorize permanent profile adoption or
an open-ended larger-workload campaign.
Whole-stream evidence, remaining I/O/backend exclusions, a measured stable profile
and frozen build-from-empty/A1/P03/full gates remain. LOG002/003/004 stay in_progress
and LOG005 planned. Earlier dependency/query/profiling/capacity approval blockers
are historical, not requests to reapprove them. Live app goal status is separate;
do not clear/recreate it to repair stale wording. Broad research and later alpha/
Performance Lab/FORGE remain outside this batch. The dated checkpoints below
preserve previous observations, not today's queue.

October 4 UTC, owner-approved implementation-led pathway: this plan is the
primary delivery queue again. The previous comprehensive research goal is
superseded as the next finish line, not completed or erased. Its accepted evidence
and untouched questions remain in the [research ledger](../process-018/comparative-research-progress.json).
Checkpoint 021 reconciliation is [closed](../process-018/comparative-research-checkpoint-021.json);
do not rerun it or start 022 or another blanket literature pass. The owner cleared
the old goal and created the replacement LOG-005 goal; live goal control remains
app-owned, not changed by these repository records. After the owner cleared the
blocked goal, the replacement LOG-005 goal was created active on October 4
(latest corrected goal created_at 1791135810). It includes the approved bounded model-routing policy:
Luna low/medium for mechanical work, GPT-6.1 Sol medium/high for implementation
and focused research, Astra high/extra-high for difficult semantics/security.
These are starting choices, not proven rankings; record actual assignments and
results, keep one primary plus at most one disjoint support implementation batch,
and keep builds/benchmarks serial. Model agreement is not an independent oracle.

Replacement goal contract: qualify useful ANVL-source log analysis through
[LOG-005](../../tasks/LOG-005.json), following existing LOG-002/003/004 dependencies
and accepted Decisions 0046-0049. Close current source/host integration gaps;
demonstrate the actual file/stdin CLI and failure paths with independent fixtures;
measure complete-workload compiler/runtime work, memory and timing on Windows and
Ubuntu; preserve accepted safety/resource gates and publish reproducible local
commands, results and limitations. Do not substitute raw-graph, diagnostic-profile,
startup-only or host-written application behavior for the claimed source workflow.
No automatic semantic/profile/dependency approval, external release, commit or push.
Completion means the existing LOG-005 acceptance is met, not all developer-alpha
stories or all research cells. Later milestones are developer-alpha validation,
one Performance Lab feedback loop and one bounded FORGE integration, each at its
existing prerequisites and authority gates.

The integrator admits one main delivery batch and at most one disjoint support
batch using the [efficient execution policy](../../CONTRIBUTING.md#efficient-execution-checkpoints).
Each batch names its requirement or material risk, exact next demonstration and
exit evidence. Research additionally states the unresolved decision, existing
sources, strongest alternatives/counterevidence, smallest discriminating check,
stop condition and revisit trigger. Apply existing focused TDD and fault controls;
check interactions and applicable security, resource, portability and human/agent
workflow effects. Reuse valid evidence and validate once per coherent qualification
boundary. Record capability gained or uncertainty resolved, next critical-path
item and unnecessary reruns; no progress means reassess before continuing.
These are review-enforced admission rules supported by existing freshness/closure
checks, not a new autonomous scheduler or an optimal-language guarantee.

## Current replay instructions

### Try the private applications

Use a disposable source-only copy of the full candidate on each host.
Include candidate-only files and `.cargo/config.toml`. F24 used the F26
snapshot with fresh targets. The [later results](results.json) include
F38's stricter receipt checks. A checkout of the base commit alone lacks
these changes.

Start at the copy root with Python 3, Rust 1.99.0 and the
[pinned SDK and host prerequisites](plan.md#run-both-private-applications).
Use a configured MSVC/Clang shell with PowerShell 7.3+ and Windows Jobs,
or unprivileged Ubuntu 24.04 on WSL2 with Linux-native storage and cgroup v2.
Keep a separate target per copy and host. Stop on setup or build failure.
Use only the supervised launchers. Keep the ordinary bounded profile.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $PWD 'target'
$PSNativeCommandArgumentPassing = 'Standard'
```

```bash
systemctl --user is-system-running  # expect running
export CARGO_TARGET_DIR="$PWD/target"
python() { python3 "$@"; }
```

Run these commands on either host with cached dependencies. Use fresh
evidence directories. The smoke check compares exits and both byte streams.
An invalid CSV number preserves the first row. A separate valid run then
checks recovery.

```sh
cargo build --release --locked --offline -p anvl-host --example anvl-log-worker
python -B -c '
import subprocess, sys
def check(app, data, expected):
    cmd = [sys.executable, "-B", f"experiments/log-cli-001/live-cli/anvl_{app}.py", "--", "-"]
    p = subprocess.run(cmd, input=data, capture_output=True, timeout=90)
    got = p.returncode, p.stdout, p.stderr
    print(app, got)
    if got != expected:
        raise SystemExit(f"{app} input {data!r} expected {expected!r}, got {got!r}")
log = b"{\"service\":\"api\",\"level\":\"info\",\"duration_ms\":2}\n"
report = b"{\"groups\":[{\"service\":\"api\",\"count\":1,\"duration_sum_ms\":2,\"duration_max_ms\":2}]}\n"
csv = b"name,value\napi,2\n"
row = b"{\"name\":\"api\",\"value\":2}\n"
check("log", log, (0, report, b""))
check("log", log+b"not json\n", (2, b"", b"anvl-log: json line=2\n"))
check("csv", csv+b"bad,4294967296\n", (2, row, b"anvl-csv: number line=3\n"))
check("csv", csv, (0, row, b""))'
cargo test --release --locked --offline -p anvl-elaborate --features cli --test log_application --test shared_codecs --test csv_application
cargo test --release --locked --offline -p anvl-host --test log_cli_program --test log_cli_adapter
python -B experiments/log-cli-001/live-cli/csv_tests.py --evidence target/csv-replay
```

For the shared edit, use service `a\u000b` in LOG and name `a` followed by
byte 11 in CSV. Save the exact bytes of
[shared.anvl](../../examples/log-analysis/shared/shared.anvl). In the disposable
copy change the single `87_u8 + low` to `55_u8 + low` and rebuild the worker.
Both outputs should change from literal `\u000b` to `\u000B`. Restore the
saved source even on failure, rebuild and require lowercase again. The
plain `api` controls must stay unchanged. A mismatched embedded source
requires rebuilding in the correct target before interpreting any result.

## Historical replay instructions

### Replay the E16 worker

Use the [host prerequisites](plan.md#run-both-private-applications) below.
Build from the repository root on each platform. Use a Linux-native copy
with a running systemd user manager on Ubuntu. Keep a dedicated Cargo target
per checkout and platform. Reusing another mirror's target returned a D29
worker and LOG test with stale embedded source. Exclude those outputs.

Set `$env:CARGO_TARGET_DIR = Join-Path $PWD 'target'` on Windows or
`export CARGO_TARGET_DIR="$PWD/target"` on Ubuntu in a fresh isolated
checkout. This puts the binary where the private launchers expect it.
For a separate build directory, copy the verified binary into that same
checkout-relative location as in the Ubuntu example below. Stop on failure.
Use `python3` and omit `.exe` on Ubuntu. Choose unused evidence directories.

```text
cargo build --release --locked -p anvl-host --example anvl-log-worker
python -B -c "from pathlib import Path as P; import os; w=P('target/release/examples/anvl-log-worker'+('.exe' if os.name=='nt' else '')); assert P('examples/log-analysis/application.anvl').read_bytes() in w.read_bytes()"
cargo test --release --locked -p anvl-elaborate --features cli --test log_application --test log_startup --test preflight_accounting --test shared_codecs --test csv_application
cargo test --release --locked -p anvl-host --test log_cli_program --test log_cli_adapter
python -B experiments/log-cli-001/live-cli/worker_tests.py --worker target/release/examples/anvl-log-worker.exe --evidence target/e16-log-replay --case fixed-capacity-192-records --case fixed-capacity-192-end-space --case fixed-capacity-192-before-digit --case bounded-exhaustion --case launcher-bounded-192 --case launcher-development-192 --case launcher-bounded-192-end-space --case launcher-development-192-end-space --case launcher-bounded-192-before-digit --case launcher-development-192-before-digit --case launcher-budget --case launcher-development --case shuffled-group-delivery-4096 --case distinct-group-delivery-4096 --case group-edges-4097 --case compact-mixed
python -B experiments/log-cli-001/live-cli/csv_tests.py --evidence target/e16-csv-replay
```

Use only the supervised launchers. For manual stdin checks run
`python -B experiments/log-cli-001/live-cli/anvl_log.py -- -` and
`python -B experiments/log-cli-001/live-cli/anvl_csv.py -- -`.
The LOG harness checks the 192-row bounded successes and the reordered
stop against development. The CSV harness checks both input routes and
recovery. The nine forced read cuts were a separate Windows diagnostic.

## Dated delivery checkpoints

Historical results and then-current next steps follow. Use Current execution
above for the live queue; superseded pending wording does not revoke an approval.

### Run both private applications

These D29 smoke commands are historical. Use the [current replay](plan.md#replay-the-e16-worker)
for E16 and keep each checkout's build outputs separate.

From the repository root use Python 3, rustup with the pinned Rust 1.99.0,
and the [build prerequisites](../../README.md#five-minute-quickstart).
The CLI test lane uses the [pinned SDK](../../crates/anvl-native/src/shared/native-sdk.json)
and Rust's rust-lld. The commands below reproduce a working tree and a
hash-matched Linux copy. Fresh checkout verification remains open.
Build first on each host. Never run the worker directly or share platform outputs.

Windows x64 requires PowerShell 7 on PATH, Windows Jobs, Clang 23.1.3, MSVC
14.44.35207 and UCRT 10.0.26100.0. Use the configured developer shell
(or load Enter-ANVL.ps1 first). Stop on any setup or build failure.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $PWD 'target'
cargo build --release --locked -p anvl-host --example anvl-log-worker
```

Ubuntu 24.04 x86-64 under WSL2 requires a Linux-native source directory, systemd
user manager, cgroup v2, gcc-13-x86-64-linux-gnu and libgcc-13-dev
13.3.0-6ubuntu2~24.04.2, static glibc 2.39-0ubuntu8.13. Use a separate
Linux target. The launcher requires the matching binary at a fixed
checkout-relative path. In a fresh mirror with no worker there:

```bash
set -e
systemctl --user is-system-running
export CARGO_TARGET_DIR="$HOME/.cache/anvl/anvl-alpha-linux"
cargo build --release --locked -p anvl-host --example anvl-log-worker
mkdir -p target/release/examples
test ! -e target/release/examples/anvl-log-worker
cp "$CARGO_TARGET_DIR/release/examples/anvl-log-worker" target/release/examples/
cmp "$CARGO_TARGET_DIR/release/examples/anvl-log-worker" target/release/examples/anvl-log-worker
```

Use `python -B experiments/log-cli-001/live-cli/anvl_log.py -- -` or
`python -B experiments/log-cli-001/live-cli/anvl_csv.py -- -` (use `python3` on Ubuntu). Replace the final
literal dash with a path for a single file. For exact bytes, run this
Python block from the root using `python -B -` (PowerShell here-string)
or `python3 -B -` (Bash quoted heredoc). Each invocation is independent. Expect
LOG success, CSV leading-zero error, then CSV recovery.

```python
import subprocess, sys
def check(app, data, code, out, err=b""):
    cmd = [sys.executable, "-B", f"experiments/log-cli-001/live-cli/anvl_{app}.py", "--", "-"]
    p = subprocess.run(cmd, input=data, capture_output=True)
    if (p.returncode, p.stdout, p.stderr) != (code, out, err): raise SystemExit(f"{app} mismatch, exit {p.returncode}")
    print(app, code, repr(out), repr(err))
check("log", b'{"service":"a b","level":"info","duration_ms":7}\n', 0, b'{"groups":[{"service":"a b","count":1,"duration_sum_ms":7,"duration_max_ms":7}]}\n')
check("csv", b"name,value\na,01\n", 2, b"", b"anvl-csv: number line=2\n")
check("csv", b"name,value\napi,2\n", 0, b'{"name":"api","value":2}\n')
```

Run these at the same root. Use python3 and omit .exe on Ubuntu. Choose
fresh evidence paths. The CSV harness checks both stdin and selected-file
delivery. The LOG budget control requires a stop. That input still fails delivery.

```text
cargo test --release --locked -p anvl-elaborate --features cli --test shared_codecs --test csv_application --test log_application --test log_startup --test log_stream_shared --test log_stream_source_boundary --test csv_fields --test csv_quoted
cargo test --release --locked -p anvl-host --test log_cli_program --test log_cli_adapter
python -B experiments/log-cli-001/live-cli/csv_tests.py --evidence target/csv-replay
python -B experiments/log-cli-001/live-cli/worker_tests.py --worker target/release/examples/anvl-log-worker.exe --evidence target/log-replay --case shuffled-group-delivery-4096 --case distinct-group-delivery-4096 --case group-edges-4097 --case compact-mixed --case fixed-capacity-192-records --case fixed-capacity-192-end-space --case bounded-exhaustion --case launcher-budget --case launcher-development
```

### Private log and shared module replay

2026-12-16, uncommitted integration candidate. B10 stopped on reverse order;
B15 handled reverse but did not establish order independence. L11 fixed the
space before `}` but still stopped on both Windows shuffles. G9 uses a hash
index with full-key comparison and sorts group indices once at EOF. A
duplicate at capacity updates the report; a new key on line 4,097 gives
exit 5 and no report. Only the tested orders and key shapes are covered.

Set the platform environment shown below before Cargo. From the source root
with the pinned toolchain, run these on each platform.
Use the checkout's absolute `target` on Windows (PowerShell 7, Job) and
a separate Linux Cargo cache on Ubuntu (WSL, systemd user manager, cgroup v2).
For the Linux launcher use a fresh Linux-native copy of the same sources
including untracked inputs and `.cargo/config.toml`; compare file hashes
and copy the matching worker into its `target/release/examples/`. Never
replace a Windows worker or run either worker outside its supervisor.

```text
cargo build --release --locked -p anvl-host --example anvl-log-worker
cargo test --release --locked -p anvl-elaborate --features cli --test log_application --test log_startup
cargo test --release --locked -p anvl-elaborate --features cli --test log_application measure_extra_terminal_render_controller_replay -- --ignored --exact --test-threads=1
cargo test --locked -p anvl-host --test log_cli_program
cargo test --release --locked -p anvl-elaborate --features cli --test csv_quoted --test csv_fields --test log_stream_source_boundary
```

Windows (after Enter-ANVL.ps1; substitute unused evidence paths for a rerun):

```powershell
$env:CARGO_TARGET_DIR = "$PWD/target"
$env:ANVL_RELEASE_LAUNCHER = "$PWD/target/native-launcher/anvl-launcher.exe"
python -B experiments/log-cli-001/live-cli/worker_tests.py --worker target/release/examples/anvl-log-worker.exe --evidence target/group-g9/win --case shuffled-group-delivery-4096 --case distinct-group-delivery-4096 --case group-edges-4097 --case compact-mixed --case fixed-capacity-192-records --case fixed-capacity-192-end-space --case bounded-exhaustion --case launcher-budget --case launcher-development
./experiments/log-cli-001/live-cli/windows-worker.tests.ps1 -Worker target/release/examples/anvl-log-worker.exe -EvidenceDirectory target/group-g9/ps -Only bounded-192,bounded-192-end-space,work-exhausted
```

Ubuntu (from the verified copy; use a fresh evidence directory on replay):

```sh
export CARGO_TARGET_DIR="$HOME/.cache/anvl/anvl-alpha-linux"
python3 -B experiments/log-cli-001/live-cli/worker_tests.py --worker target/release/examples/anvl-log-worker --evidence "$CARGO_TARGET_DIR/group-g9/results" --case shuffled-group-delivery-4096 --case distinct-group-delivery-4096 --case group-edges-4097 --case compact-mixed --case fixed-capacity-192-records --case fixed-capacity-192-end-space --case bounded-exhaustion --case launcher-budget --case launcher-development
```

G10 was a separate Windows CLI probe with hand-written expected bytes,
not part of those nine cases. C8b and C10 used ordinary two-module imports
at W32 and W64 in reference and SSA execution. They did not change the
trusted stream route. Recheck live corpus, long streams, retained memory
and the developer workflow on the combined sources before qualification.

October 4 approved controller checkpoint: [source and evidence](decoder-evidence/controller-successor.json)
connect ANVL-owned buffers, reads, framing, validation, aggregation, report pieces,
suffix writes, flush and redacted errors. All 62 affected tests across six suites
pass per host on Windows and Ubuntu. Sixteen controller tests cover 18 literal
scenarios at both logical widths on both interpreters; one scenario tests only
overflow diagnostic mapping, not a naturally overflowing input stream. Five
selected faults are caught per host with unchanged oracles, and restored positive
controls pass. These are bounded replay results, not live CLI qualification.
The receipt preserves original reds, historical snapshot limitations, all new
source variants and binaries, and the final formatting-only harness delta.

The complete assembled source is 68,366 bytes with 68 declarations including the
trusted library. This exposed fixed frontend caps outside the earlier approved
configuration scope. The [three-control proposal](decoder-evidence/controller-frontend-proposal.json)
and uncommitted pipeline keep all defaults and accounting unchanged.
**The owner approved this extension and its validation on October 4: "Okay let's
do all that".** Trusted-profile exact/one-below accounting and UTF-8/category/
precedence review gaps are now tested on both hosts; scoped strict lint passes.
No production numeric profile is approved. Complete two-record source replay
measures about 4.226 GB of cumulative allocation requests in reference and
1.176 GB in SSA, with 440.7 MB and 427.9 MB incremental requested-heap peaks.
Both hosts reproduce these counts. These include compilation/admission/output
validation, exclude already-live harness storage, and are not total process RAM,
RSS, throughput or hard memory containment. Warm-up and sample scope are explicit
in the receipt. The high cost remains an implementation risk, not a reason to
silently increase defaults.

October 4 allocation discriminator is [closed](decoder-evidence/controller-allocation.json):
both hosts reproduce the same counts. One extra terminal render call adds about
106.4 MB of whole-reference allocation requests versus 1.8 MB in SSA, including
about 1.3 MB of added compilation requests. This supports a reference argument-copy
contributor, not attribution of the entire baseline or a timing improvement.
The deliberately wrong terminal-byte check is caught on both hosts before flush;
byte-identical restoration passes at both widths/engines. Eight envelopes and their
source/binary bindings reconcile. This is a diagnostic-only harness change, not
a new full 62-test campaign or production optimization.

October 4 private reference snapshots have [scoped validation](decoder-evidence/reference-snapshots.json):
70 distinct regular tests per host, two deliberately broken implementations caught
per host, restored positives and 49 reconciled receipts including the earlier red.
The unchanged complete two-record replay now requests 2.208 GB in reference,
down from 4.226 GB (47.8%); SSA stays at 1.176 GB. Both hosts reproduce counts.
Peak incremental reference requested heap falls only from 440.7 to 434.3 MB;
this is not RSS, a throughput result or sufficient physical containment.
Public values, defaults, logical charges and grants are unchanged. Four controller
error/I/O/capacity cases were rerun, not the full historical 16-case campaign.
The original preregistration and all executed source/binary variants are retained.

October 4 raw live runtime boundary has [scoped evidence](decoder-evidence/live-dispatch.json):
69 affected tests pass per host, two isolated fault controls are caught per host,
restored positives pass and24 source/binary-bound receipts reconcile. One reference
callback path retains counters/digest instead of growing host/allocation/drop
history; deterministic replay remains intact. This is a low-level in-memory seam,
not trusted-source grant admission or OS qualification. Raw response preprocessing
can still scale with a supplied value; formatting omission is not containment.

October 4 trusted-source live admission has [scoped evidence](decoder-evidence/source-live.json):
64 affected regular tests pass per host across eight suites, two isolated fault
controls are caught per host, restored positives pass and 25 receipts reconcile.
The source boundary reuses checked compilation and existing entry/request/response
validation. It rejects missing grants before effects and malformed responses before
ANVL resumes, retains separate attempted/dispatched/validated counts, and preserves
bounded evidence, metrics and modified arguments after output-validation failure.
Fourteen source-live tests include partial I/O, EOF/closed errors, dependent counts/
padding, ANVL-owned suffix writes/flush, cumulative fuel and exact failure phases.
No live result is exposed as an empty-history replay observation. This is in-memory
source execution, not a contained file/stdin CLI or whole-controller qualification.

October 4 Windows resource-supervisor slice has [synthetic evidence](live-cli/windows-supervisor-results.json):
eight final checks, two behavioral fault controls, configured-limit rejection and
a separate suspended-child setup-failure/reaping check. Review exposed an invalid
stdio pseudo-handle bug; its failing regression and fix are retained. Real blocked
read/write workers terminate and are reaped; distinct byte streams and an unrelated
inheritable-handle sentinel qualify this narrow native layer. Ten receipts/55
bindings reconcile. These are synthetic workers, not ANVL CLI or stable-profile
qualification; no AppContainer/filesystem/network isolation is claimed.
The three internal host dev-dependency edges were pending at that checkpoint.
The owner subsequently approved them: [exact authority and scope](live-cli/owner-approval-internal-dev-edges.json).
They are now applied to existing workspace crates only; offline lockfile/SBOM
coherence passes, with no third-party package/version change or stable-profile approval.

October 4 Linux supervisor and source/transport adapter have [scoped evidence](live-cli/linux-adapter-results.json):
11 Linux synthetic checks and seven in-memory adapter tests per host pass. Two
adapter faults are caught on each host, and two Linux enforcement faults are
caught by unchanged behavioral oracles. Review-found peak collection, cleanup
and main-versus-hook outcome defects have preserved reds and fixes. The native
stop-post hook captures cgroup peak without intermediate polling or a resident
helper. Final cleanup assertions distinguish independently observed emptiness
from an unavailable control channel's unconfirmed report. Fourteen Linux receipts
and eight adapter receipts reconcile; archive/test-filename corrections are
disclosed. The adapter uses logical W64/reference live dispatch; Windows debug
and Ubuntu release results are not a performance comparison. These are component
checks, not actual ANVL file/stdin CLI, full-controller or stable-profile qualification.

October 4 private Linux worker has [scoped real file/stdin evidence](live-cli/worker-results.json):
eight final Linux cases pass; eight invocation tests pass per host. Fixed ANVL
source receives typed options, never interpolated user source. Linux actual-cap
checks precede compilation/opening. Separate file/stdin, filtered output, errors,
bare/forged bypass and blocked selected-file opening are exercised. Two deliberate
faults are caught and corrected code restored. Windows remains fail-closed pending
the separately requested private read-only native-query unsafe exception; the
three-dependency approval does not authorize it. No ANVL FFI feature is proposed.

The baseline fixed-capacity 16-record case still **fails** at the cumulative
ValueElements budget (255,969,583 charged; no output), not OOM or deadline. Initial
two-record file execution records 443,531,264-byte cgroup peak and 3,002ms including
supervision; the failing 16-record workload records 443,564,032 bytes and 3,015ms.
These are single diagnostic samples, not throughput, RSS or constant-memory proof.
Defaults/accounting remain unchanged; no stable numeric profile is approved.

October 4 [charge/growth diagnosis](live-cli/charge-growth-results.json) closes
the cause investigation: line-sized values contribute 89.2% of successful logical
element charges. Pure-index and shared-call reads together contribute 93.8%, a
separate overlapping classification, not a physical-allocation/time attribution.
A temporary higher-work diagnostic profile completes 16, 64 and 128 records with
independent exact output, flush and reaping under unchanged native bounds. The
128-record case crosses the host chunk boundary and takes 34,348ms with a
444,211,200-byte cgroup peak. These single one-group samples do not establish
general bounded memory or usable throughput. No further budget escalation.
Runtime/worker source and the rebuilt baseline executable are byte-identically
restored; reuse prior positive checks. Four new receipts/1,444 archived input
bindings reconcile. Their inventories omit preregistration notes: final note
hashes are retained, but do not independently prove pre-run chronology.

October 4 [stage attribution](live-cli/stage-profile-results.json) now separates
the paired 2/16-record costs: compilation requests are identical at 350,893,235
bytes; execution requests grow from 1.853 GB to 13.752 GB, with measured execution
time 0.761s to 4.323s. Execution includes I/O and host boundary checks. Six fixed
intervals include setup and teardown; requested-live peaks are not added together
or confused with cgroup memory. Both workloads preserve independent outputs,
original logical work, flush and reaping. Direct/forged bypass remains silent.
Two receipts/729 archived bindings include the pre-run plan. Temporary hook and
wrapper are removed, all production sources and baseline executable exactly
restored. This is diagnostic attribution, not an implemented optimization.

October 4 [inout-return candidate](live-cli/inout-return-results.json) now moves
the existing staged callee values before restoring all bindings and applying
updates in order. There are 88 distinct affected regular tests plus one isolated
allocation check per host. The measured seven-call increment falls from 6,216,084
to 3,463,572 requested bytes, preserving logical work and results. A deliberately
wrong restoration order is caught; restored positives, raw early-return and
nested resource-abort controls pass. Source explicit-return remains unsupported;
the transition-limit fixture is incomplete, not a language cleanup promise.
Eight original-limit Linux worker cases pass again. The two-record file sample
has a 339,660,800-byte cgroup peak versus the dated baseline's 443,469,824;
single timings are not statistical throughput evidence. The 16-record case still
fails at exactly the same cumulative logical budget. No default/accounting change.

The [actual blocked-I/O batch](live-cli/blocked-io-results.json) adds three Linux
checks: stdin read, stdout report write and pre-compilation invocation stderr
write. Each observes the real worker on the expected pipe in a kernel wait before
the native 5-second deadline terminates it; independent cgroup/unit and pipe-EOF
checks confirm reaping. An EOF-substitution negative fails the same blocking
oracle while the empty-input positive completes. Two receipts/736 archived
bindings reconcile. Harness-only change; no worker rebuild or higher limits.
This does not qualify blocked flush, ANVL-runtime stderr, Windows or LOG005.

The [actual stream-error batch](live-cli/stream-error-results.json) adds directory
read failure, broken stdout and broken ANVL-runtime diagnostic stderr, plus an
empty-input positive: all four pass. Failed diagnostics preserve the original
application error without recursion. A fixture-bypass control rejects ordinary
success. The first run exposed an incorrect test expectation: stdout accepted
an 11-byte header into buffering before the next write failed; accepted bytes
are not proof of delivery. The corrected five-call/error4/no-flush check passes
without changing production. Preserve that initial 3/1 result separately from
the final 4/0; three archives/1107 input bindings reconcile. Flush-only failures
and deterministic partial writes retain their component evidence, not a new OS
claim. Windows integration must also qualify inherited null/missing handles:
Job Object limits alone do not establish usable streams (see the linked source
and limitation). This does not authorize more unsafe APIs.

The [private diagnostic launcher](live-cli/launcher-results.json) now composes
the existing Linux worker and supervisor: 12 distinct Linux checks pass, plus
two Windows checks for the portable validator and unsupported-command failure.
All 11 supervisor regressions pass after opt-in native caller-directory support.
Preserved reds found and fixed relative-path, invalid-UTF8-argument and closed-stdin
integration bugs. An ignored-flush fault is caught; restored production passes.
Nine archives/3348 input bindings and three supervisor source archives reconcile.
This is not Windows worker qualification or a larger-workload capacity result.

Private Linux use, from the repository with the release worker already built:
`python3 -B experiments/log-cli-001/live-cli/anvl_log.py [OPTIONS] -- INPUT`
(`-` selects stdin). It requires the recorded systemd user/cgroup-v2 backend;
there is no implicit build, download or uncontained fallback. Existing diagnostic
limits are unchanged and 16 records still hit the known logical-work limit.
Windows returns125 until separately approved integration. The October 5
[setup-diagnostic followup](live-cli/setup-diagnostics-results.json) fixes a real
native-client error leak and full-stderr pipe block by disabling only systemd-run
logging, retaining worker diagnostics. Eight distinct actual CLI checks and all
11 supervisor regressions pass; final four-case replay includes a reviewed test
cleanup correction. Five archives/1865 bindings plus three supervisor sources
reconcile. This qualifies the tested native error path, not universal silence
from arbitrary tools, loaders or interpreter startup failures.

The October 5 [actual CLI acceptance corpus](live-cli/acceptance-cli-results.json)
reuses the existing hand-written oracle suite: 79 of 80 CLI-representable vectors
pass. Model-only counter-width/boolean-type seams and deliberate oracle mutation
remain explicitly excluded. The one failure is a valid **361-byte, seven-record**
Unicode/grouping fixture: exit125/no output, with a same-budget worker replay
confirming the cumulative ValueElements stop, not OOM or timeout. This is failed
acceptance, not a smaller successful language profile. All 376 archived inputs
and 160 actual output-stream hashes reconcile. No production or budget change.
Prioritize resource qualification over adding more small passing fixtures; retain
this case with the 16-record workload for the next affected rerun.

October 5: the owner approved both narrow requests, "Okay I approve both";
[exact scope](live-cli/owner-approval-query-and-profiling.json) resolves the prior
Windows-query and temporary-profile blockers. The three internal dev edges were
already approved. Do not clear/recreate the goal to correct its stale literal
dependency wording. The app goal was active at the October5 launcher checkpoint;
repository notes do not control its status or grant new authority.

The [paired inout comparison](live-cli/inout-stage-followup-results.json) is now
closed: execution allocation requests fall23.8%/25.0% for two/16 records, with
unchanged compiler requests, independent output and logical work. Timing is slower
than the dated samples, so no speedup is claimed. All profiler changes were removed
and exact prior source/configuration/binary restoration checked before the separate
Windows work. No permanent profile or accounting change is approved.

The [private Windows worker](live-cli/windows-worker-results.json) now has15 distinct
native checks, one query-policy unit check and nine affected Linux passes. The
read-only query stays in its approved unsafe module. Real null-startup/non-file
stdout tests exposed false completion; a private no-implicit-console child and safe
owned File streams preserve errors. Missing/invalid streams, wrong access, broken
stdout, actual file/stdin, bypass/cap rejection and pending-read deadline/reaping
have scoped evidence. One guard fault is caught and correct code restored. This
does not qualify Windows console handling, a public launcher, all blocked-I/O paths
or the complete log workload. Production Windows supervisor is unchanged.

October5 [full-line capacity check](live-cli/full-line-capacity-results.json):
one exactly65536-byte valid ASCII JSON record fails under the unchanged private
worker. The first stop is **Transitions at1M**, not ValueElements;77,955,786 elements
were consumed, no output/flush/validated return, no timeout and reaping confirmed.
Its138,661,888-byte cgroup peak describes only the incomplete prefix.380 archived
inputs reconcile. Conditional source-derived framing and UTF8 element floors
also exceed the current allowance, so removing one redundant validation pass
cannot qualify the promised ceiling. No production or profile change was made.

Next: obtain owner approval for the linked bounded accounting-preserving capacity
experiment:32B cumulative elements,64B cumulative logical bytes and32M transitions,
unchanged native1GiB/60seconds/one-task/1MiB output. These are exploratory limits,
not a stable profile or physical64GB allowance. Freeze the existing seven-record
Unicode,16-record and full-line fixtures, stop on any new limit/deadline without
escalation, archive variants and restore the original configuration. The previous
both-approval does not cover this new scope. Complete-workload evidence must decide
whether measured profile tuning can suffice or implementation work is needed;
new accounting remains a separate authority decision. The Windows entrypoint now
has the scoped evidence below; remaining hostile/blocked-I/O qualification is open.
Larger/hostile workloads, whole-workload measurements and stable-profile
approval, build-from-empty and current A1/P03/full LOG005 gates remain open. Reuse
closed component evidence; no blanket literature pass or unchanged campaigns.

October5 [Windows command integration](live-cli/windows-launcher-results.json):
15 selected Windows checks, five distinct failure/cleanup checks, nine native
supervisor regressions and15 affected Linux checks pass. A post-spawn descriptor
cleanup exception exposed an escaping helper; the same regression fails against
the archived old bridge and passes the correction. Failure tests independently
observe helper/worker exit and pipe EOF with stderr full. Their pending-input
witness is not a kernel blocked-read observation. Windows completion validates
native containment plus typed ANVL return/flush, never OS zero alone. Actual
symlink/reparse rejection and an ignored-flush call-boundary fault are exercised.
One final cleanup replay confirms a harness-only cleanup guard; it is not another
distinct case. All1953 archived input bindings plus six native receipt bindings
reconcile. Earlier Windows receipts retain a disclosed stale Linux scope label;
the harness label is corrected, not the archives. No Rust/profile/accounting change.

The private diagnostic entrypoint is `python -B experiments/log-cli-001/live-cli/anvl_log.py`
with the existing invocation options. Windows requires the built fixed release
worker, Python and `pwsh` on PATH; the trusted helper compiles the existing C#
supervisor. Tested application streams are files/pipes, not interactive consoles.
Ubuntu still requires the existing user-systemd/cgroup setup. Reproducible selected
commands and bindings are in the result record. This is useful cross-host command
integration, not a stable released CLI or full LOG005 qualification. Capacity
approval and the remaining gates above are still the critical path.

October5 [Windows command I/O](live-cli/windows-command-io-results.json) adds three
actual60s deadline cases (pending stdin, full stdout, full ANVL-error stderr),
three released controls and one affected cleanup regression, all passing. The
deadline cases return125 after native124, with independently observed helper/worker
exit and pipe EOF. Released controls yield the literal report or encoding error
and validated ANVL return. Forced early stdout release fails the unchanged timeout
oracle. Waiting-thread/CPU observations plus paired release support selected-pipe
dependence, not a kernel syscall trace. Initial deadline tests wrongly rejected
the worker's empty startup receipt; those three failures are retained and the
corrected no-completed-data oracle passes all three replays.55 archived inputs
across five receipts reconcile. Test-only changes; production and all limits are
byte-identically unchanged. Capacity proposal, remaining qualification and full
LOG005 gates stay open; no new stable-profile or completion claim.

October5 [Windows full-corpus checkpoint](live-cli/windows-acceptance-results.json):
the actual command passes79/80 independent vectors, exactly matching the dated
Linux inventory/expectations/exclusions. The valid361-byte/seven-record case is
still failed acceptance; a same-profile Windows diagnosis reproduces identical
logical counters and the ValueElements stop, with no deadline and native reaping.
One Windows diagnostic-helper control and one affected Linux helper check pass.
1161 archived bindings,80 inputs and160 actual stream hashes reconcile. No changed
oracle, production code, binary or limits. This closes the missing Windows corpus
observation, not the failed acceptance or full LOG005 gate.

The same capacity approval remains outstanding after the independently useful
Windows integration, I/O and corpus batches. Next critical-path execution requires
the owner's answer to the bounded32B/64B/32M proposal above. Small parser cleanup
cannot satisfy the recorded full-line charge floor; new accounting/transport or
reduced promised capacity is not implicitly authorized. Final stable-profile,
build-from-empty/A1/P03/full-repository qualification must follow capacity
resolution, not repeated gates on the known-failing profile. Preserve the full
goal and all original acceptance; do not accumulate more small passing cases as
a substitute. App-owned goal status remains separate from these task records.

October 1 execution refresh, authorized by the owner's "Ok update the goal and
go": keep the LOG-005 finish line and the ordered batches below, not the whole
developer alpha. The owner clarified "Yes add a new goal that we discussed
previously"; the replacement app goal was created with the LOG-005 finish line.
Its live app status is separate from these implementation records. Goal creation
does not complete any implementation milestone.
Reuse scoped completed evidence only where its inputs and claims still apply;
new ecosystem research is not a prerequisite unless it resolves a concrete
accepted-contract blocker. One root-owned implementation/build queue and at most
one disjoint support batch; no competing measurements. Retain failures, stop at
new authority boundaries, and update this handoff and results before cascading
the generated progress/traceability views. No commit or push.

October 2, closing the October 1 startup batch: source-owned workspace initialization
now passes on both hosts using
the explicit diagnostic profile. The ANVL initializer constructs all six buffers,
including Group4096, with no host arguments. Default element-budget rejection is
preserved. LOG-003/004 remain in_progress and LOG-005 planned: this is startup
storage, not an executable file/stdin CLI or a qualified production profile.
[Results](results.json) own acceptance; the full real-log CLI goal is unchanged.
Both proposals are [owner-authorized](owner-approval-startup-and-bindings.json):
the exact compact Copy-array startup proposal and narrow trusted-declaration
compiler scope. Their frozen proposals retain historical pending wording.

[Compact-array execution evidence](decoder-evidence/array-repeat-execution-successor.json):
179 affected tests pass per host across15 suites, with3 intended assertion faults
caught per host. Correct production is restored byte-identically and replayed.
All45 receipts/32 snapshots reconcile; one reconstructed intermediate test file
matches its original hash. Both engines execute one seed even atN0, make independent
copies and preflight fully expanded limits. Raw graphs require explicit bounded
Copy/type admission, and actual affine payload guards close the reviewed raw bypass.
Executable schema0.3 and bindings are regenerated. All exposed Wasm emitters and
CLI routes reject accepted repeat source. Windows child-process tests use explicit
recorded scratch after the cleared environment caused a retained setup failure.
Isolated256/4096/65536 buffers pass; this is not complete application startup,
physical performance, whole-profile qualification or total host-OOM containment.
The [startup successor](decoder-evidence/startup-successor.json) adds the actual
ANVL workspace and its bounded measurements. The manageable256-element comparator
returns independently expected values: repetition uses55 source bytes/3 semantic
nodes versus1325/258 for an explicit list. Full-kernel startup compiles to4070
semantic nodes,5841 executable nodes and3262 SSA instructions at both widths.
Instrumented startup execution plus structural output validation requests
118,242,491 bytes with111,594,832 peak incremental live bytes in reference;
SSA requests448,717,815 with326,050,348 peak. Both retain110,543,520 bytes for the
returned workspace. These are Rust requested-heap observations, not RSS,
uninstrumented timing, whole-stream memory or proof of practical CLI limits.
The return-materializing test path must not be mistaken for the eventual live
driver's dataflow. Explain or improve that cost before selecting its application
profile; do not raise defaults or repeat unchanged broad campaigns.
The final14 constructor and2 startup tests pass per host, with the separate
measurement also passing. Three representative faults are caught per host and
correct production is restored exactly. Return/Break seed qualification is raw
graph only; no source-support promotion. All20 receipts have reconciled sources
and streams, and all final/measurement/fault binaries are archived. One early
Windows13-test binary was overwritten; its reconstruction did not match and is
not claimed exact. The later archived14-test replay includes those13 cases.

[Prior compact-array frontend evidence](decoder-evidence/array-repeat-frontend-successor.json):
Decision0049 records the existing approval and precise per-engine schedule;
source authority0.3.4 and its grammar/rules/obligations/bindings are regenerated.
169 affected tests pass per host, one existing measurement ignored, and three
deliberate faults are caught per host. All 62 receipts reconcile with archived
source/authority; both mutated production files are restored byte-identically.
Distinct syntax, contextual/Copy checking, expanded constant accounting and
explicit semantic identity are qualified at logicalW32/W64. Grammar formatting
round-trips nested repeats. That checkpoint accepted N65536 without expansion while
executable lowering deliberately rejected array_repeat_pending_execution.
The successor above replaces that temporary rejection; this historical checkpoint
does not claim repeat execution, physical startup or current whole-profile support.
Prior trusted-call receipts remain dated after the authority/compiler change.

[Executable successor evidence](decoder-evidence/trusted-execution-successor.json):
119 affected tests pass per host, with one existing measurement ignored; three
deliberate assertion faults are caught per host. Both engines execute literal
Done/Failed responses at W32/W64. Exactly selected source modules, complete
checker/semantic binding and graph-owned operation identity feed existing HostCall.
The source-owned adapter validates the whole supplied transcript before execution,
including malformed results discarded before a later call. All three aliased
operations compile/admit; only parameterless flush replay is qualified. Replay
does not grant live I/O. Startup, read/write dispatch and the actual CLI remain open.
All 35 receipts, 25 snapshots and 344-346 source/tool inputs reconcile, including
a reconstructed pre-edit validator matched to its recorded full hash. Original
reds, six fault kills and the corrected reserved-keyword fixture failure remain
retained. Mutated production files were restored byte-identically; final strict
lint/formatting pass. No physical-performance, stable-profile or full-gate claim.

[Prior semantic evidence](decoder-evidence/trusted-semantic-successor.json):
97 final affected tests pass per host, including five focused semantic tests;
six intended assertion kills per host. All 38 receipts, 14 snapshots and 343
shared inputs reconcile. The original red and review-discovered checker-superset
red remain recorded. Correct production/test sources are restored byte-identically;
strict lint and formatting pass. Bodyless signatures, hashed catalog/type content,
Copy facts and transitive dependencies now materialize under existing budgets.
Both profile mismatch directions, exact checked source sets and duplicate module
paths fail closed. Literal graph-budget boundaries and independent hash framing
are checked. That campaign did not claim executable bindings, live I/O,
physical cost or full-profile qualification.
The regenerated trace view exposes eight stale historical watchpoints (previously
six); the two prior resolver/checker broad inventories now differ after this code
change. Keep them dated, not hash-refreshed into passes. The new semantic evidence
is linked separately; whole-profile/A1/P03 qualification remains ahead.

[Prior trusted declaration evidence](decoder-evidence/trusted-compiler-successor.json):
160 tests pass per host, including 12 focused resolver and 7 focused checker tests;
one existing measurement is ignored per host. Two deliberate checker faults are
caught per host. Correct production source is restored byte-identically; the final
7-test replay binds a test-only Clippy correction and passes both hosts. All 42
receipts and 19 source/test snapshots reconcile, with 341/342 shared inputs before/
after adding the checker target. Resolver red, checker fixture failure, actual
checker red and four assertion kills remain recorded. No executable binding,
physical-cost, live-I/O or full-profile qualification claim.

[Framing evidence](decoder-evidence/framing-successor.json) remains a dated scoped
pass: 27 tests, 188 reference/SSA pairs and 10 intended assertion kills per host;
75 receipts, 54 final passes. Supplied-buffer framing and processing/report
composition are implemented, not the live stream driver. Exact capacities and
composition-only allowances remain in that record; defaults are unchanged.
Historical sessions are terminal. Do not restart completed campaigns or relabel
their broad inventories as current after compiler/authority changes.

Ownership: root integrated startup and coordinates builds and measurements.
cli_evidence_triage added disjoint record/list/terminal qualification tests and
suggested bounded fault controls; root reviewed and executed the combined work.
Prior cli_profile_handoff execution review is retained. No delegated builds.
All batch processes are terminal. Use one main batch and at most one disjoint
supporting batch; no concurrent benchmarks.

The completed executable slice retains exactly pkg:cli/main plus the pinned
library, full source/profile matching and unchanged pure routes. Do not widen it
to general multi-package execution: expression IDs still omit package identity.
Extra-package shadow/reexport cases remain resolver-qualified only. The flush
adapter owns fresh source compilation and rejects non-flush operations even in
unreachable code; generic raw graph/input construction is not this trust wrapper.
Next critical-path batch is the source-owned live CLI and its real dataflow costs.

Checker test map remains in anvl-type/tests/trusted_log_stream.rs: frozen exact
signatures, Read/Copy facts, io inference, pure-caller rejection, wrong scalar/
buffer length, alias identity, no name-only privilege, profile/source/target
snapshots and exact/one-below operation budgets. W32/W64, both hosts, 10,000
checker operations; bounded runner 60 seconds/1 MiB. Independent anchors and
fault controls are in the successor record. Analysis-mode/stale-resolver guards
reuse existing coverage; no dedicated new Analysis campaign is claimed.

Startup's amendment, frontend/constant work and runtime/SSA construction have
scoped qualification under
[Decision0049](../../spec/decisions/0049-copy-array-repetition.md). Executable
schema0.3 was regenerated through specgen; the temporary elaboration rejection
is superseded. Evaluate the seed first;
N0 result shape is bytes0/elements1/depth1, otherwise N*seed-bytes,
1+N*seed-elements and seed-depth+1. Checked arithmetic precedes materialization.
Reference charges cumulative result shape; SSA includes all live bindings including
seed; const charges expanded result nodes even for shared constant references.
Preserve existing overflow/failure order and avoid a second constructor charge.
TDD must cover once-only effects/panic at N0/N1/N3, nested-copy independence,
expanded exact/one-below budgets and unsupported-route rejection; compare small
explicit lists and actual source-owned buffers. No Rust initializer shortcut.
The structural count for [Group;4096] alone is 1,073,153 logical elements,
exceeding the runtime1,000,000 and const262,144 defaults. Actual source-owned
startup now demonstrates default runtime rejection and diagnostic success at
8,000,000 elements, without changing the64MiB logical-byte allowance. Typed
input/output checks use explicit admission limits of16,000,000 nodes,
10,000 instantiations and depth128.
Those finite test allowances are not measured minima or a qualified CLI profile.

Keep a stable governing test-command pathname for the next red/green cycle;
archive each binary by checkpoint/hash separately. Distinct immutable archive
paths alone do not satisfy the development record's literal argv-equality check.
Archive every executed binary before its next build overwrites the Cargo path,
including supporting validation-first suites. A reconstruction must match its
original hash; otherwise retain the exception and qualify the archived successor.
Decision0049 is also in the risk-review ledger/results; do not confuse that
required evidence record with the generated design navigation snapshot.

October 2 security follow-through: the
[stream replay checkpoint](decoder-evidence/stream-replay-successor.json)
records typed read/write/flush admission and ANVL-owned write suffixes; replay is
not live dispatch or a qualified application profile. The
[security composition review](../process-018/security-composition.md)
maps the next checks to the existing Decision0046 acceptance, without changing
its API, grants, limits, alpha order or failure policy:

- Exercise the actual source-to-dispatch-to-selected-handle path, including denied
  binding/grant/channel/size before host calls. Raw transport's caller obligation
  must be discharged by the dispatcher, not assumed from a type or digest.
- Validate each live response before consumption/further effects. A live stream
  cannot use whole-transcript prevalidation; already committed prefixes remain
  committed. Check short-read/EOF distinction, repeated suffix writes, failure
  termination and stdout flush before successful process completion.
- Use independent literal byte/event histories and host-call spies, including
  malformed responses after valid progress. At the affected boundary retain a
  deliberate guard, suffix or flush-success fault and its intended rejection.
  Reuse unchanged replay controls only for their recorded scope.
- Qualify bounded observations and blocked-I/O termination/reaping on Windows and
  local Ubuntu; logical admission alone is not physical memory containment.
  Security/proof/package research beyond this accepted consumer stays deferred.

These composed live-path checks are pending, not results of the documentation
review. Then finish ANVL public errors/line numbers, read-loop/flush orchestration,
admitted live dispatch, bounded observations and blocked-I/O containment. LOG005
requires actual startup/build-from-empty, real-file/stdin commands, hostile
streams, physical work/memory/deadline measurements, reproducibility and broad
A1/P03/current-tree qualification. Do not rerun the aggregate while known
prerequisites remain unchanged. No support-label, native/release/self-hosting,
commit/push, new I/O permissions, stable ABI or production-limit promotion.

## Historical approval-blocked handoff (superseded above)

Current batch: ANVL string-token candidate and literal tests are written, but the
combined kernel stops at the compiler's fixed 512 provenance-record ceiling.
This is a retained unsuccessful green attempt, not an executed scanner pass.
The previous turn made progress: preflight passed both-host checks, SSA's stale
binding was revalidated and the next aggregate blocker was diagnosed.
The proposed PROCESS-016 scope addition for M1F's four checker/accounting paths
was rejected by the approval check; an explicit narrow owner approval is pending.
Do not mutate those paths or delegate that repair before approval. A second
explicit approval request covers semantic-limit configuration through the
existing compiler/source-reference APIs, with defaults unchanged. Do not implement
that requested API addition while the choice is pending. The preflight baseline
passed scoped Windows/Ubuntu checks before this larger candidate was added;
the bounded Core SSA canonical replay passes and its stale live binding is
reconciled. The aggregate now stops at M1F's stale exact test/adapter line count:
1724 current versus 1714 recorded, still below the frozen 1800-line ceiling.
Its current-evidence repair is the next supporting package; do not repeat the
aggregate unchanged. The
[metadata reuse checkpoint](metadata-reuse-results.md)
already provides passing scoped tests and measured gains. Default logical budgets
and current broad qualification remain open. Pure source work can continue under
the existing harness-only diagnostic limits: 16000000 cumulative reference value
elements and 1073741824 logical value bytes, other limits unchanged. Characterize
each slice, then freeze and qualify the complete application's supported profile
when its workload exists. This clarifies sequencing, not a new budget or a claim
that diagnostic success qualifies defaults, full-line capacity or safe live I/O.

| Assignment | Owner and permitted scope | Required result |
| --- | --- | --- |
| Core SSA successor qualification | `cli_evidence_triage`, completed disjoint implementation/evidence package | 42 focused tests per host; real canonical executable equals the unchanged fixture, altered-result controls reject, 242 dependency inputs unchanged; only the stale implementation binding refreshed |
| Kernel/profile and preflight review | `cli_profile_handoff`, completed read-only review | Existing authority permits pure source work; frozen green source and literal tests reviewed without a concrete defect; no full-line or external-review claim |
| Preflight and integration | Root agent; kernel/tests/LOG records and aggregate | Four kernel tests pass per host (two explicit measurement probes ignored); red/green, two restored fault controls and resource boundaries retained |
| M1F first-failure diagnosis | `cli_evidence_triage`, completed read-only follow-up | Ten added lines are documented PROCESS-017 test hardening; 1724/1800 is within budget. A dated, input-bound current accounting/replay is needed; old measurements stay intact |

Resume next after compilation-API approval: write default-preservation and
exact/one-below semantic-limit tests, then thread the existing SemanticLimits
through one pipeline and its source-owned reference adapter. Freeze one bounded
diagnostic profile before measuring the whole unchanged kernel; do not increase
defaults, strip source features or create another compiler. Rerun scanner literals,
then surrogate/hex faults, both-host affected checks and resource controls.
M1F resumes only after explicit approval of
the requested four-path scope addition; preserve its 1800 ceiling and historical
measurements. Do not repeat the aggregate until that first failure is resolved.
Root's application package is bounded JSON string scanning/decoding:
freeze raw/escaped scalar, surrogate-pair,
malformed-escape, control-byte, span and capacity expectations from LOG-001 and
the independent oracle before implementation. Keep test processes inside the
existing native runner's 60-second deadline; timeout is evidence, not permission
to raise a cap. All preflight builds/tests and the aggregate have exited; the
decoder review and M1F diagnosis are complete. No sub-agent is writing. Both
new read-only reviews are complete; no process remains live. Check
actual process/agent state before starting new work. Execution rules and the
dated evidence/handoff details follow below; use their results, do not restart
completed research or measurements.

## September 30 preflight checkpoint and handoff

String-scanner TDD preregistration: literal byte/status/cursor/Unicode tuples
exercise every short escape, upper/lower hex, scalar/surrogate boundaries,
pending-pair interruption, later malformed escapes, nonrecursive decoding,
raw controls, trailing punctuation, slash parity and truncation. Repeat at
three offsets on both logical widths/engines; add invalid spans and a closing
quote just outside end. Private statuses are 0 token, 1 invalid span, 2 syntax;
errors return original start/false, while a syntactically valid token can carry
false Unicode validity. UTF-8 is a preflight precondition, not revalidated by
this helper. Retain a constant-success/no-progress stub as the runnable red,
then implement and deliberately break surrogate deferral and hex rejection.
Use the same diagnostic limits and 60-second native-runner deadline. New evidence
goes to `string-scan-evidence`; prior preflight receipts remain historical.

String-scanner attempt: 46 literal tuples at three offsets plus three invalid
spans and one out-of-end quote per width are specified (284 cases / 568 engine
executions intended per host, not executed). `red-windows.envelope.json` records
the stub's real wrong cursor for the empty string. The implemented candidate's
`green-windows.envelope.json` exits 101 before execution with
`Source("LimitExceeded(ProvenanceRecords)")`. Its 8151-byte whole kernel exceeds
the default semantic materialization budget; admission/runtime fuel is a different
limit. Candidate source/test snapshots and a clearly post-attempt input inventory
are retained. No scanner green, fault-control or full-line result is claimed.

Bounded source review found no concrete scanner/cursor defect, including deferred
surrogate handling and span lookahead; this is inspection only. Separate API
review recommends using the existing SemanticLimits type in one parameterized
pipeline, passing it to materialization and source-interface construction alike.
Retain unchanged-default wrappers and private SourceReferenceOutput fields;
the explicit-limit adapter must compile its own original source and retain its
context through input/output admission. Begin with semantic limits only, not an
omnibus policy framework; observe other stage ceilings before extending them.
An internal diagnostic facility is not stable ANVL ABI/profile qualification.
The owner-facing approval request for the API addition is pending nonetheless.
Both approval boundaries are new this turn; no repeated-blocker status is claimed.

Preflight exit tests: start-only BOM rejection, interior U+FEFF preservation,
raw-CR and UTF-8 precedence, root-depth-one exact/one-over boundaries, mixed
containers, brackets within strings, escape/backslash parity, invalid spans and
outside-span sentinels. Preserve the oracle's signed lexical depth on malformed
closing prefixes; JSON grammar rejection follows later. Use literal outcomes and
complete reference/SSA observations on W32/W64, one representative exact/one-below
resource replay, and faults for ignored quote state and `>` changed to `>=`.
Actual CRLF stream consumption remains LOG-004. Follow preflight with bounded JSON
string scanning/decoding; do not call preflight a complete parser.

Evidence lane checkpoint: the dated [PROCESS-016 successor](../process-016/results.json)
binds actual `anvl-ssa-conformance` executable results, not its zero-test Cargo
harness, plus 34 Core SSA tests, seven approved shift tests and one changed
diagnostic unit test per host. Three altered canonical results reject per host.
Only the live implementation fingerprint changed; the other eight bindings and
historical campaigns remain intact. Root reviewed the replay and input scope.
The previous 293-test suites and metadata matrices were not rerun for this
ANVL-source-only slice. The activation turn resolved a circular sequencing risk;
this continuation adds executable application behavior and clears the SSA blocker.

Preflight TDD frozen before implementation: 33 literal byte/limit cases at three
span offsets plus three invalid spans, on both logical widths and admitted engines.
Private helper status codes are 0 ready-for-JSON, 1 invalid span/options, 2 line
limit, 3 encoding/BOM, 4 framing and 5 depth limit; these are not public compiler
diagnostics or new application categories. Use the unchanged diagnostic budgets
above and release test binaries for the bounded runner; builds are separate from
the 60-second test deadlines. Retain the initial constant-success stub only in
red evidence, replace it with the actual algorithm after an observed behavioral
failure. Results go to `preflight-evidence`, never overwrite metadata measurements.

Preflight outcome, 2026-09-30: all 204 literal cases per host pass on reference
and SSA (408 engine executions), including both logical widths. A representative
reference run passes exact transition/value-element/value-byte limits and stops
at each one-below limit. Observed counts are 403 transitions, 524601 elements,
524917 bytes on W32 and 525409 on W64; these characterize this run, not an
independent proof of total accounting. Final per-host kernel replay passes four
tests with two explicitly ignored measurement probes, in 29.07/25.27 seconds
(Windows/Ubuntu); these are test-suite times, not application throughput.
Strict lint and formatting pass. Input-bound receipts, runnable red/green source
snapshots and fault output are in `preflight-evidence`.

The constant-success stub genuinely failed the line-limit literal expectation.
Ignoring quote state and rejecting the exact allowed depth each failed a different
literal expectation; both faults were restored before final replay. Initial
unsupported signed-parameter and unary-negation forms are retained as setup
failures, not behavioral reds or newly fixed language features. The implementation
uses existing unsigned/bool operations and a bounded biased depth counter instead.
Agent review found no concrete correctness gap in this slice; it is not external
review. JSON grammar/decoding, full-line resources and actual CRLF consumption
remain unqualified. No historical test totals or performance rows were relabeled.

Historical failed attempt: the September 30 full aggregate stopped at the stale
`crates/anvl-ssa/src/lib.rs` production binding, before workspace tests; retained
in `metadata-reuse-evidence/aggregate.log`. The fresh SSA successor now clears
that binding, so one aggregate rerun is justified. Investigate/revalidate the next
affected requirement; never fix qualification by updating a hash alone.

Aggregate outcome: `preflight-evidence/aggregate.log` exits 1 at
`experiments/independent-semantics-001/check.ps1`'s exact test/adapter line-count
and ceiling assertion. Authority/schema/documentation, Core SSA and intervening
experiment checks pass. Workspace suites and downstream qualification have not
been reached. Distinguish a stale measured count from an exceeded frozen budget
before choosing the fix; do not change a ceiling or relabel the old campaign.

Bounded diagnosis resolves that distinction: four counted files total 1724
nonblank/non-comment lines versus the historical 1714, below the unchanged 1800.
`independent_semantics.rs` grew from 75 to 85 lines for PROCESS-017's nonempty/
exact corpus assertions and positive-before-mutation checks; the remaining
402/175/1062 counts did not change. The adapter separately tightens detection to
its expected signature failure. Source bytes are 92796 versus historical 92156.
The model and aggregate-tool measurement hashes still match. Reuse old timings
as historical, not current whole-suite measurements. Minimum fresh replay is
`tools/independent-semantics.ps1` (14 Python and three Rust comparison tests per
host plus canonical cross-host equality), with current dependency/corpus/policy
inputs bound. Add a validated successor rather than editing old TDD/measurement
counts; checker must still enforce exact totals, immutable ceiling and freshness.

Decoder handoff research, 2026-09-30: bounded question is the smallest private
representation preserving the accepted JSON/duplicate-before-Unicode ordering.
Rechecked [RFC 8259 sections 7 and 8](https://www.rfc-editor.org/info/rfc8259/):
JSON escape syntax admits unpaired surrogate escapes, and equality must compare
decoded content. The LOG contract separately rejects unpaired surrogates after
syntax and duplicates; the RFC does not set our application error precedence.
Six literal whole-record expectations agree with the unchanged Python oracle
(`preflight-evidence/decoder-oracle-handoff.log`), including a later bad escape,
duplicate surrogate keys and raw-versus-paired spelling. Research stops here;
the next need is executable ANVL witnesses, not a wider literature search.

Use a span-retaining string scanner first, returning private status, next cursor
and a deferred Unicode-valid flag in a Copy record. It checks its span and string
syntax, and consumes only through the closing quote; enclosing JSON remains a
later obligation. Preserve invalid surrogate units for later decoded-key checks,
not as valid UTF-8 output. A full decoded-byte buffer is an alternative, but adds
retention/copying and cannot encode those units as valid UTF-8. This selection is
an implementation hypothesis, not a measured speed claim; compare when complete
parser measurements justify changing it. Arbitrary keys/unknown strings do not
inherit the 256-byte service-value limit. Add malformed-after-surrogate, escaped
slash/quote parity, nonrecursive escapes and exact end-cursor literals. The
read-only reviewer agrees; no new language semantics or owner decision needed.

Execution rules for this goal:

- One primary implementation package and at most one independent supporting
  implementation package; one writer per owned area. Bounded read-only reviews
  can overlap. No competing benchmark processes. Agent review is not external
  review, owner approval or certification.
- Behavioral TDD uses literal/independent expectations, positive/negative/boundary
  cases and meaningful fault controls. Focused checks during edits; affected
  platform suites at coherent batches; complete required gates at qualification.
- Reuse evidence only within its unchanged input/dependency scope. Record why a
  rerun is needed. Repeated unchanged failures trigger diagnosis/replanning,
  not another identical command. New research states its question, evidence budget
  and stopping condition; defer unrelated feature ideas.
- At each meaningful checkpoint update the next action, acceptance closed or
  reopened, evidence/commands/input fingerprints, failed attempts/retry rationale,
  oldest blocker/resumption trigger and live agent/process assignments. Each
  batch must close accepted work or produce evidence that changes the next action.
- Existing approvals remain valid within scope. Seek owner decisions before new
  semantics, public contracts, host grants, stable resource policy or material
  scope expansion; continue independent authorized work when possible. Never
  weaken expectations or raise production defaults merely to pass a probe.

## Outcome and priority

Active source batch, 2026-09-29: LR17 unit results use the PROCESS-016 test map;
LOG-003 adds a pure ANVL UTF-8 span validator using the existing admitted
byte-array path. `log003_kernel.rs` fixes RFC 3629 section 4 byte-boundary
expectations, malformed/truncated sequences, invalid spans and buffer-end
sentinels before implementation. Reference/SSA and logical W32/W64 runs retain
the explicitly diagnostic budget; full-line/default-budget and live split-read
qualification remain separate open gates. This implements no new language
semantics, host decoder, source module system or stable resource profile.

Capacity probe frozen before execution: ASCII spans of 8 and 32 bytes within the
actual 65536-byte buffer, on both logical widths and both engines, under unchanged
default and existing diagnostic budgets. Record each engine separately; completion
requires literal `true`, and a stop is not success. For a completed reference run,
replay exactly its cumulative value-element count and one below with all other
limits unchanged. Also run the full 65536-byte ASCII span on reference with the
existing diagnostic cap; stop at that cap rather than increasing it during the
probe. SSA full-line cost, physical memory, streaming and whole-profile selection
remain separate. The ignored `utf8_capacity_probe` is an explicit measurement,
not a normal correctness test or new production budget.

Capacity follow-up preregistration: the first survey records 590292 elements for
8 ASCII bytes and 2164500 for 32, on either width (614/2390 transitions).
The inspected straight ASCII path suggests 65592 cumulative elements and 74
transitions per byte plus fixed overhead. Test that hypothesis on a full line
using one fixed experimental ceiling: 4400000000 logical value elements/bytes and
6000000 transitions, with all other limits unchanged. Both counters are logical,
not a physical-memory allocation request. Run reference/SSA on both logical
widths, using the actual 64-bit Windows/Ubuntu hosts, and retain completion or
failure without increasing the cap. This is a UTF-8-only capacity experiment;
it neither changes defaults nor selects LOG-004's eventual process limits.

Observed follow-up: the larger-cap Windows release run completed W32 reference
and SSA full-line cells; reference counts matched the preregistered linear
prediction (4298702868 elements, 4849686 transitions). The overall process was
stopped after 145.765625 CPU seconds while W64 full-line work was unfinished.
That CPU figure covers compilation-independent test-process work, including
three reference replays per completed cell; it is not a per-engine benchmark.
No full-matrix pass or performance qualification follows. A process snapshot's
32002048-byte working set is not peak memory. Retain the partial output.
The final harness separates the fast survey from an explicitly slow ignored
`utf8_full_line_probe` and avoids tripling the full-line reference replay. That
revised slow harness is not rerun here. Repeated `runtime_value_matches_target`
and `checked_shape` traversal in the pure-index path is the inspected cost
hypothesis, not a completed profiler attribution. Next: instrument/compare a
bounded metadata-reuse optimization with unchanged logical counters, snapshot,
target, invalidation and one-below controls before wider parser implementation.

The [blocker research and candidate comparison](alpha-research.md) supports this
next experiment and separates its three obligations: cheaper validation with
unchanged accounting, explicit application-profile qualification, and fresh
input-bound evidence. It compares narrow metadata reuse with fused traversal,
uses SSA's existing immutable metadata as design precedent, and specifies cache
lifecycle/fault controls. It selects no new budget or runtime implementation.

Measurement preregistration, 2026-09-29 (owner: "Ok let's do the measurements"):
no production optimization or profile change. Reuse the frozen allocation/read
comparator unchanged. Add uninstrumented release timings for lengths
16/256/4096/65536 and reads 1/32, both engines and logical widths, one warmup and
five retained samples with alternating engine order. Time compilation separately;
read execution includes input cloning and observation projection, as in the old
allocation harness. A test-only runtime probe compares the actual separate
target/shape helpers with a flat-byte-only fused scan and cold/hot metadata reuse.
Its traversal-node counts are derived from the known flat input, not dynamic
whole-interpreter attribution; no cache is inserted into either engine.

Time actual UTF-8 ASCII spans 0/8/32/256 under the previously frozen full-line
experimental limits (4400000000 logical elements/bytes, 6000000 transitions),
both engines/widths, one warmup and five retained samples. Separate compilation,
typed-input admission, execution and output validation. Full 65536-byte cells
are independent processes: one cold sample each, no warmup/replay, 60-second
wall deadline per cell; this is a bounded capacity observation, not a repeated
latency estimate. Other measurement processes have 60-second deadlines and
1048576-byte output ceilings. Use the existing native command runner, whose
direct-child termination is sufficient because measurement binaries spawn no
children; run it inside WSL for Linux. Timeout means incomplete, not pass.

Run sequentially on Windows then WSL on this same machine, retain all raw rows,
toolchain/input/binary hashes and failed attempts. Existing allocation/counter
gates remain unchanged; timing is observational, with no invented speed gate.
Do not claim process peak RSS, a whole application, default-budget success,
optimized-runtime performance or exact profiler attribution from these probes.

Metadata-reuse implementation preregistration (owner: "Ok do the next"):
use one private per-machine cache entry, keyed by the currently indexed binder
and target. An encapsulated environment invalidates that entry on matching
insert/remove/mutable access, including writes and all frame/scope restoration
paths; scalar updates to other bindings must not evict the indexed aggregate.
Only the existing pure-index path consumes it. Keep ordinary/effectful reads,
evaluation order, target/shape checks, failure precedence and all logical charges.
The one-entry ceiling intentionally trades multi-buffer hits for bounded storage.

Before implementation, retain a fresh baseline and require the large repeated
reference-read allocation to fall below 20000000 requested bytes in every sample.
The measured 63491244-byte baseline includes 31 avoidable pairs of traversal
stacks; removing those suggests roughly 15 MB, so 20 MB allows headroom while
rejecting no improvement. This is an experiment gate, not a new runtime limit.
Retain the old 10% allocation-regression and 150 MB ceilings and add a 10% peak
requested-live regression check. Freeze source lifecycle/oracle and exact-limit
controls; deliberately break invalidation and charging to show detection.
Rerun the same bounded matrices on Windows/WSL, recording results in a new
`metadata-reuse-evidence` directory without overwriting the original measurements.
Timing remains observational; reject an ineffective/unsafe candidate, do not
raise production budgets. Broader profile and stale-receipt work stays separate.

Implementation outcome, 2026-09-30: [bounded metadata reuse](metadata-reuse-results.md)
is now implemented and measured on both hosts. Large repeated-read allocation
traffic falls 76.8%, with unchanged peak requested-live bytes and logical charges.
All frozen gates and five deliberate fault controls pass; current affected-crate
checks pass 293 tests per host. Full-line W64 capacity samples fall to 0.864 seconds
on Windows and 0.429 seconds on Ubuntu under the existing experimental cap, not
defaults. Resource-profile qualification and current broad receipts remain open.
This supersedes the earlier recommendation to implement reuse, not its baseline
measurements or the unchanged R01-R12 acceptance criteria.

Checkpoint outcome: no new end-user CLI yet. Source routines can now validate
UTF-8 spans, and unit-returning functions execute. The short-byte boundary suite
uses literal RFC 3629 outcomes, both engines and logical widths; surrogate and
wrong-update faults are detected. R04 remains partial because encoding, JSON
escapes, shared modules and both applications are not delivered. No R01-R12 row
is promoted to qualified. The oldest delivery blocker remains application-scale
resource qualification; integration also stops at a stale historical SSA
artifact binding. Indexed inout stays unsupported and is not needed by this
whole-array/root-inout batch. There is no fresh real-user evidence.

The [ANVL FORGE and Performance Lab validation path](../process-018/ecosystem-validation-path.md)
connects this alpha to the broader application portfolio and future cross-language
tooling/measurement feedback. It retains this plan's scope and delivery order:
no FORGE implementation, Lab rewrite or new recovery subsystem is an alpha
prerequisite. Cross-project integrations need their own scoped tasks before
execution; existing source, I/O, failure and resource acceptance remains required.

### CLI-alpha outcome and story map — 2026-09-26

Owner direction: add user stories alongside technical tasks, research experiments
and cross-cutting quality requirements. This map connects the existing alpha to
programmer value; it is not a second task tracker, new language authority or a
change to the frozen R01-R12 exits below. S1-S5 are local navigation labels, not
new task IDs or a language-completion percentage. These are product hypotheses
from internal planning, not validated external customer demand.

| Story / user benefit | Concrete acceptance examples, subordinate to the frozen contracts | Existing acceptance and work home | Evidence gap / next demonstration |
| --- | --- | --- | --- |
| S1: As a CLI author, I can write a deterministic log summary in ANVL, so I do not need a Rust/Python application implementation. | Valid records produce exact sorted aggregates; empty input gives the specified empty summary; invalid or duplicate-key records are rejected even if a filter would exclude them. | R01/R02/R04/R05/R06; [LOG-003](../../tasks/LOG-003.json), then [LOG-004](../../tasks/LOG-004.json); A1 admission is a prerequisite. | [Decimal results](log003-decimal-results.md) and [indexed-read results](index-read-results.md) are partial witnesses, not the full parser or application. Demonstrate the complete [oracle corpus](test_oracle.py) through source and then the live CLI. |
| S2: As an automation caller, I can distinguish failure from success without leaking input, so scripts do not trust incomplete analysis. | Data errors report line/category without payload echo; later work stops; log validation failure emits no summary. CSV may retain completed rows and write failure may leave a partial output, exactly as its contract states. A separate valid invocation still works; no automatic replay. | R09/R10 with R06/R07/R08; [PROCESS-016](../../tasks/PROCESS-016.json), [LOG-002](../../tasks/LOG-002.json), LOG-004 and the A4 second-app mapping. Decisions [0046](../../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md)/[0047](../../spec/decisions/0047-complete-nominal-identity-and-admission.md) govern host/admission. | Existing [A1 evidence](../process-016/results.json) needs current consumer qualification; actual application/host errors remain unqualified. Replay malformed inputs, late output failure and short writes through each claimed route, not just the oracle. |
| S3: As a tool operator, I can process a growing input stream within documented limits and granted handles, so memory and authority remain bounded. | Selected file/stdin only; split UTF-8 and records, short reads/writes and EOF preserve contracted results; exact limits and one-over cases follow frozen errors. No retained input history or additional filesystem/network grants. | R08/R11 across S1/S4; LOG-004 then [LOG-005](../../tasks/LOG-005.json), plus explicit second-app scope. Existing contract/profile limits apply, not new performance thresholds. | [Stream contract](../../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md) is approved; live full-profile memory/runtime evidence is not. Compare increasing total input at fixed allowed line/group bounds and retain timing, allocation/memory and I/O-fault results. |
| S4: As an application/library author, I can reuse ANVL modules in a second CSV converter, so useful abstractions work beyond one application. | Frozen `name,value` CSV examples emit exact JSON Lines; quote pairs and multibyte splits work; malformed headers, numbers and encodings fail. Both apps import the same byte/text/number/format routines; copied code or source concatenation is not reuse. | R03/R04/R05/R07 plus R08/R10; A4. Shared module and second-app implementation/host/qualification scope must first be mapped into accepted task cards; LOG-004/005 do not silently authorize it. | A0 defines the workload, not its implementation. Freeze literal fixtures, resolve the existing module-lowering gap under accepted semantics, then demonstrate imported shared code and converter behavior on the declared routes. |
| S5: As a new ANVL programmer, I can follow documented steps to build, run and test both applications, so I can try the language without modifying its compiler. | Clean documented Windows/WSL prerequisites and commands work; an intentional source error has an actionable diagnostic and the corrected program runs; both apps and shared modules need no compiler patches. | R12, R10 and all required A0 rows; A5 / LOG-005 for the log portion, explicit second-app mapping for the rest. No new native or Wasm application support is promised. | Existing [README](../../README.md) is an entry point, not alpha proof. Retain clean-setup commands/results, supported routes and remaining limits; human usability/demand remains a separate validation question. |

Apply the [outcome-led planning and WIP rules](../../CONTRIBUTING.md). The existing
task owner/integrator owns each linked outcome's reconciliation; A4 scope gaps
remain owner-visible questions, not permission to start unscoped implementation.
Before executing a story, select its smallest useful example as the active batch,
link exact tests and evidence there, and retain the parent story's unmet examples.
Do not copy status into a parallel checklist. At this dated checkpoint no story
is represented as end-to-end qualified; use current task/quality records thereafter.

Cross-cutting requirements apply to every relevant story: accepted semantics,
independent expectations, ownership/admission, capability and supply-chain safety,
resource/error behavior, current supported-route evidence and documentation.
They are not optional stories to remove when behind schedule. R09/R11 and existing
quality gates retain their exact scope; engineering qualification is not adoption.

Near-term sequence (read with current task/evidence, not as another status ledger):

2026-09-29 research follow-through: the finite [language-learning campaign](../process-018/language-campaign.md)
has a [prioritized development handoff](../../research/feature-comparison-and-prospects-2026.md#completed-campaign-handoff--2026-09-29).
It retains this delivery order: current profile/full-line qualification before
claiming the complete LOG kernel, then host/second-app gates. It does not close
the wider PROCESS-018 repairs or reopen accepted semantics. Indexed-inout/unit
execution and current receipts stay prerequisites; native evidence has its own
producer/consumer requalification. Do not repeat the completed research survey
as a new prerequisite to every source slice.

1. **Now:** finish the scoped PROCESS-018 follow-through: validate the owner-endorsed
   LR12/LR17 direction and apply the owner-selected LR14 contract through its
   governed migration. Decision 0048 now implements the shift slice with
   [fresh compiler/runtime evidence](../process-018/shift-implementation.md);
   aggregate/current-input qualification remains separate. Indexed-`inout` and unit-return execution
   remain explicit source-subset gaps, routed to PROCESS-016/A1 before support
   claims. The [audit closeout](../process-018/audit-closeout.md) owns these results
   and the remaining governed repairs; P03/current
   receipt blockers retain their existing owners and are not waived by this map.
2. **Next delivery batch:** S1's LOG-003 default-budget/full-line capacity and
   complete source kernel, with required prerequisite/consumer requalification.
   Use the first failing accepted case, not a new unrelated feature survey.
3. **Then:** S2/S3 live I/O and failure behavior; S4 reusable modules/converter
   after task mapping; S5 integrated developer-alpha qualification. Dependencies
   control execution; independent fixtures/reviews may overlap within WIP limits.

For each completed batch, report the new runnable behavior (or explicitly no new
user capability), linked evidence, required exits still open, first failing layer,
oldest blocker and next batch in existing task evidence. Report acceptance-row and
end-to-end progress separately; do not infer an overall language percentage.

Real-user checkpoint: at the first runnable S1/S3 CLI candidate, the owner
coordinates a small consented trial with intended users outside the implementation
team; repeat the broader developer workflow when S5 is runnable. Prepare neutral
build/run/change/debug tasks as applicable, expected outcomes, allowed
help and observation limits first; record completion, errors, help needed and
explanations of behavior, plus whether the workflow solves a real problem for
them and what they currently use. Keep unfavorable feedback. Link resulting
changes or deferrals to these stories in this plan and the existing evidence.
No recruitment, participant execution, numeric usability target or public release
is authorized by this planning update. If participants are unavailable, leave
usability/demand unknown; an internal agent pilot is not a substitute. This does
not add a human-study gate to the frozen engineering alpha or replace RELEASE-001.

AI-native follow-through (2026-10-02): use the
[product contract](../process-018/ai-native-contract.md) at the existing batch
review. Identify the programmer/operator benefit and F/P/B route for relevant
slices, or report prerequisite work with no direct usability gain yet. Link the
actual source/CLI witness and independent expected behavior; compiler success
alone is not an AI productivity result.

At the first usable S1/S3 change/debug workflow, prepare one bounded comparison
using this application, the same model with ordinary compiler/search tools as a
baseline, and one proposed semantic-tool/context improvement. Freeze behavioral
and authority checks before scoring; account for setup, failed attempts, repair,
review and total task cost. Future human observations use the checkpoint above;
new agent trials retain their scoped authorization. Record unsupported and
inconclusive results, not just successful traces. Reuse S5 for the broader
workflow when runnable, then the existing Performance Lab/FORGE sequence.
This is a consumer trigger, not a new R01-R12 acceptance row, immediate model
trial, mandatory platform or change to the alpha critical path.

### Developer-alpha delivery methodology — 2026-09-09

The owner authorized consolidating a start-to-finish methodology into the existing
plan. This section governs scheduling and checkpoint preparation, not new source
semantics, host grants, release authority or a claim of mainstream feature parity.
Task cards remain authoritative for scope/status; results.json and existing task
evidence retain outcomes. No second task tracker or replacement receipts are added.

**Destination:** an experimental developer alpha in which a substantial CLI can
be written, tested and run in ANVL without changing the compiler or relocating
application logic into Rust. The frozen log-analysis application below is the
first required end-to-end witness, not by itself proof of a fully featured language.
Existing telemetry is the regression witness. A second independent, nontrivial
CLI using the same accepted facilities must test reuse before alpha qualification;
its exact workload and expectations are selected and frozen at checkpoint A0.
A network service is not silently substituted: that would need a host contract.

**A0 scope freeze v1 is recorded below (2026-09-09).** The following describes how to reconcile the existing feature
inventory into a finite executable acceptance matrix before broad feature batches
start. Each row records capability, accepted authority, representative source task,
supported path/target, positive/negative/boundary test, current evidence, dependency,
and disposition: required, deferred or approval-needed. Identify rows within this
plan and link tests/results; do not create another inventory of all language ideas.
Freeze the denominator and acceptance expectations, not an estimated completion date.

Capability-family overview (the numbered A0 matrix below controls the finite scope):

| Capability family | A0 baseline / gap (2026-09-09) | Required alpha witness |
| --- | --- | --- |
| Control and computation | Bounded functions, conditionals, while, checked arithmetic and mutation exist; combinations need qualification | Both application workloads use control/data operations end-to-end, with overflow, bounds and termination-limit controls |
| Data and text | Fixed arrays, basic records and limited text execute; full parser/codec and reusable collection needs remain | JSON decoding/encoding, UTF-8, sorting/grouping and bounded storage meet the frozen LOG contract without host-side algorithms |
| Reusable abstraction | General source generics/function types remain restricted; exact module/library needs not frozen | Second workload reuses shared ANVL routines without copying application implementations; missing abstractions mapped to existing authority or explicit proposals |
| Effects, ownership and failures | Existing machinery; Decision 0047 output/admission integration incomplete | Coherent typed outputs, preserved late-failure evidence, malformed inputs and affine/resource controls pass through actual adapters |
| Practical execution | Reference/SSA and restricted portable paths exist; streaming adapter pending | Document exactly which application/backend pairs work; approved file/stdin/output behavior and partial-I/O/error controls pass |
| Developer workflow | Existing CLI, diagnostics and tests; alpha workflow unqualified | A clean local setup can build/run/test both workloads using documented commands, with actionable errors and no compiler edits |

For the initial qualification matrix use Windows and local WSL Ubuntu, the
existing reference/SSA routes, and 32/64-bit logical-target tests where required
by current contracts. A logical 32-bit test is not a 32-bit physical deployment.
Keep existing Wasm regression gates; do not promise that all new application
features already lower to Wasm. A0 must explicitly select supported alpha routes.

#### A0 scope freeze v1 — 2026-09-09

Owner request: "Ok do that" following the bounded A0 planning recommendation.
Scope is a **bounded CLI developer alpha**, not a fully featured general-purpose
language. This freeze selects application acceptance, not new language semantics.
The destination is two useful source applications plus reusable library routines.
No new tool goal, implementation task completion, commit or release is implied.

Required routes: both application kernels on reference and SSA execution, on
Windows and WSL Ubuntu; live CLIs on both hosts through the approved interpreter-
hosted stream contract. Kernel tests cover logical 32/64-bit targets. Native
machine code and new Wasm application support are excluded; existing portable
telemetry and consumer regression gates must continue passing. Exact launch
commands must be recorded as runnable commands in R12 before qualification;
no currently nonexistent executable or CLI spelling is claimed here.

Baseline codes: **P** = partial implementation/layered evidence, **N** = no complete
application-level witness yet. A row becomes checked only when its full exit
condition passes on its required routes with current evidence. All twelve rows
are required; there are **0/12 fully qualified at freeze, 8 P and 4 N**. This is
an acceptance count, not an effort estimate or percentage of all language design.

| ID / capability | Baseline evidence and first gap | Frozen exit test (positive; negative/boundary) | Dependency / work home |
| --- | --- | --- | --- |
| R01 Control and integers | P: source_while.rs, source_unsigned.rs, log002_batch.rs; combined qualification/inferred-effect defect open | Both kernels use calls, branches, loops, mutation and u32/u64 computation; zero work, nesting, overflow and transition exhaustion behave as specified | A1, LOG-002 / PROCESS-016 |
| R02 Bounded data | P: source_arrays.rs, source_records_text.rs, log002_remaining.rs; complete combined storage path unqualified | Arrays and non-generic records carry application state through calls/updates; zero/full capacity, out-of-bounds and read-only/affine misuse rejected | R01, A1 |
| R03 Reusable source modules | P: accepted module/checker machinery; elaborator rejects multi-module shapes | Two separately authored apps import the same ANVL byte/text/number/format modules without source concatenation or copied implementations; unresolved imports, visibility and signature mismatch rejected | R01–02, A4 task mapping before implementation |
| R04 UTF-8 and byte/text codecs | P: text primitives/storage evidence only; complete codecs absent | Shared routines decode/encode valid UTF-8 and JSON escapes; invalid encodings, surrogates, truncated sequences and exact byte ceilings exercised by both apps | R01–02, A2/A4 |
| R05 Checked decimal conversion | P: log002_remaining.rs bounded arithmetic witness | Shared parser/formatter handles 0 and maximum u32/u64 as applicable; empty, sign, fraction, exponent, nondigit and overflow rejected without coercion | R01, A2/A4 |
| R06 Log application | N: frozen LOG-001 oracle is not application code | All existing LOG contract cases agree with independent expectations; duplicates, filtering-after-validation, sorting, empty input and capacity/error precedence pass | R01–05, LOG-003 |
| R07 CSV converter | N: contract selected below; no implementation | Exact converter contract below passes source-to-execution tests, independent fixtures and chunk-boundary variants; malformed quoting/header/UTF-8/numbers fail | R01–05, A4 task mapping before implementation |
| R08 Streaming I/O | P: Decision 0046 and contract models; live adapter pending | Both CLIs use selected input and inherited output only; EOF, every relevant split, short reads/writes, flush/error and forbidden-authority controls pass | R06–07, LOG-004 plus explicit second-app scope mapping |
| R09 Ownership/admission/output | P: nominal tests and consuming-conversion checkpoint; typed envelope/adapters pending | Actual engine outputs preserve exact types and recorded events; stale/target/generic mismatches, stopped runs, shared budget exhaustion and late failures meet Decision 0047 | A1, PROCESS-016 |
| R10 Diagnostics and recovery | P: compiler diagnostics/contract tests; full app error path absent | Correct source diagnostics and application categories on both apps; no payload echo or false success, no automatic execution replay, valid subsequent independent invocation still succeeds | R06–09, A3/A4 |
| R11 Resource/performance qualification | N: old slice measurements do not qualify apps | Full profile bounds plus repeated streaming corpus pass unchanged safety gates; retained memory does not grow with total input, measurements versus oracle/reference retained; no required performance gate regresses | R06–10, LOG-005 plus second-app qualification |
| R12 Developer workflow | N: existing CLI is not a clean alpha workflow witness | From documented prerequisites on both hosts, build/run/test both apps and shared modules without compiler edits; exact commands, expected outputs, supported routes and limitations work; full affected aggregate/receipts current | R01–11, A5 |

Evidence paths above are under `crates/anvl-elaborate/tests/`, except module
evidence in `experiments/module-system-001/`, and output/batch evidence in
`experiments/process-016/results.json`. These are starting evidence, not fresh
test runs or full-row qualification. Core behavior authority is the existing
specification graph/accepted decisions; R08 specifically uses Decision 0046 and
R09 Decision 0047. Application rules are this plan, not language grammar changes.
General module lowering must preserve the accepted resolver/type semantics;
if it requires a new semantic choice, pause that change for approval, not all work.

**Second workload: bounded two-column CSV-to-JSON Lines converter.** This is an
explicit small CSV dialect, not a claim of full spreadsheet/RFC compatibility.
One selected file or stdin; no other file/network/process grants. Header is exactly
`name,value` (LF or CRLF); empty input and other headers fail. Each subsequent
physical line has exactly two fields. Fields may be unquoted or double-quoted;
inside quotes a doubled quote denotes one quote. Commas inside quotes are data.
No embedded physical newline in a quoted field, spaces outside a closing quote,
bare quote in an unquoted field, blank record or bare CR. Final newline optional.
UTF-8 must be valid; reject BOM. `name` is nonempty and at most 256 decoded UTF-8
bytes. `value`, after CSV unquoting, is `0` or a nonzero decimal digit followed by
digits, at most u32::MAX; no whitespace trimming or number coercion. Duplicate
names are retained in input order. Each row emits exactly
`{"name":<JSON string>,"value":<decimal integer>}` followed by LF, fixed key order.
Escape quote/backslash and control characters for valid JSON, use short escapes
for backspace/formfeed/newline/CR/tab, otherwise lowercase `\u00xx` for U+0000–001F;
other Unicode is emitted as UTF-8, slash is unescaped. Header-only input succeeds
with no output. Maximum physical line is 64 KiB excluding terminator. Fixed
ceilings are not tunable upward for this alpha.

Validation order: line byte limit, UTF-8/BOM/framing, CSV structure/field count,
name validity/size, then integer validity/range. First error stops the converter.
Earlier complete output rows may remain on later data/I/O failure (unlike the
log tool's all-input-before-summary contract); a failed write may leave a partial
line. Diagnostics report physical line and category, not input contents. Reuse
LOG exit categories 0/2/3/4/5; out-of-range numeric values are data errors (2),
exceeded line/name resource ceilings are category 5. Streaming failure behavior
does not permit automatic reruns or duplicate writes of accepted prefixes.

Frozen examples: `name,value\napi,2\n` emits
`{"name":"api","value":2}\n`; `name,value\n"a,b",0\n` emits
`{"name":"a,b","value":0}\n`. Require escaped quote and multibyte-name positives;
wrong header, extra/missing columns, unterminated quotes, `01`, `-1`, `4294967296`,
invalid UTF-8 and name/line exact-versus-one-over negatives. Split input and output
at quote pairs, UTF-8 bytes, commas and terminators. Persist literal golden bytes
before implementation; an independent host oracle may aid tests but never ship
the application algorithm. App-specific CSV parsing is distinct from JSON parsing;
shared library identity/source dependencies must demonstrate actual reuse.

**Deferred, not forgotten:** general generics/traits, class inheritance/OOP,
closures/function values, async/concurrency, growable general-purpose containers,
general networking/FFI, production native output, self-hosting and broad package
ecosystem. Records/functions/modules and explicit bounded storage are sufficient
for this initial target. These exclusions define this alpha only; they do not
remove existing broader roadmap commitments or redefine "fully featured."

Dependency order: finish A1 output/admission and source gaps; implement log kernel;
qualify live I/O; implement shared modules and converter (independent fixture work
may occur earlier); then qualify both apps. Single integrator reconciles evidence;
independent writers get disjoint ownership, no competing performance workloads.
R03/R07 and second-app extensions must be mapped into existing tasks before code
changes; scope/semantic approvals remain explicit. A0 is a completed planning
checkpoint with known gaps, not additional execution authority. Current task
scope/status controls progress beyond the original stop point.

Research stop rule: no new broad survey for this freeze. Module implementation
needs a focused source-to-execution failing case first; only investigate external
alternatives if existing accepted semantics leave a material unanswered question.
R11 freezes representative workload and measurement protocol before tuning; there
is no invented universal speed/RSS threshold. Existing numeric gates remain binding.

| Checkpoint | Work and existing home | Exit / progress evidence |
| --- | --- | --- |
| A0: destination and baseline | Reconcile feature rows and freeze the second CLI, commands, routes and expectations here; reuse language-feature inventory and accepted decisions | No required row lacks an observable acceptance condition; baseline gaps, approvals and dependencies recorded; semantic additions approved before implementation |
| A1: finish current prerequisites | PROCESS-016 / LOG-002: approved output envelope, executable admission and current consumer gaps, parser source requirements | Existing task acceptance and current qualification pass; no toy/prototype result substituted for actual source/runtime tests |
| A2: first application kernel | LOG-003: ANVL parsing, filtering, aggregation and rendering with frozen oracle comparisons | Full corpus and malformed/overflow/capacity cases pass; application logic is ANVL, not the oracle or host |
| A3: usable CLI | LOG-004: already-approved streaming contract implemented and qualified | Selected file/stdin, partial reads/writes, errors, deterministic reports and bounded buffers work end-to-end |
| A4: generalize through reuse | Run the A0 second-workload tests; group genuine missing capabilities into dependency-ordered batches | Second CLI works using shared ANVL library code; each new batch is mapped to an existing task or an approved task extension before edits |
| A5: alpha qualification | LOG-005 qualifies its application; alpha additionally requires the frozen A0 matrix and second workload | All required rows have current passing evidence, clean setup succeeds, docs match behavior, no unresolved acceptance blocker; explicit limitations and reproducible measurements retained |

A0 preparation and independent fixture/review work may overlap A1; dependent
implementation does not skip gates. One writer owns each shared code area, one
integrator owns reconciliation. The original PROCESS-016/LOG-002 stop boundary
governed that prerequisite package. LOG-003 is now active under its own task;
LOG-004/005 remain planned. This methodology itself grants no wider execution
scope and does not create a new tool goal.

#### Batch execution loop

1. Name the capability/application behavior unlocked, dependencies, consumers,
   responsible writer and exit tests before coding. Reuse existing machinery.
2. Write positive, negative and boundary tests; run and retain genuine failures.
   A missing API compilation failure alone does not demonstrate behavioral TDD.
3. Implement the smallest accepted solution, iterate on failures, and run focused
   checks. Do not weaken expectations, conceal host work or expand semantics to pass.
4. At a coherent integration checkpoint, run affected suites across required
   routes/platforms. Freeze performance workloads and thresholds before tuning;
   retain baseline, runtime, allocation/resource metrics and measurement limits.
5. Run full aggregate, required performance gates and receipt reconciliation
   after the final relevant changes at the qualification boundary. A security or
   correctness regression blocks advancement; do not defer it as an optimization.
6. Record newly usable behavior, required rows passed/remaining/blocked, first
   failing layer, actual validation durations and next critical-path batch in
   existing results/task evidence. Changed inputs reopen affected qualification.

Apply CONTRIBUTING.md's existing TDD, freshness and closure requirements; this
cadence schedules checks rather than waiving them. Test counts and milestone-card
percentages are not usable-language percentages. Report acceptance rows separately
from end-to-end application progress; do not infer elapsed-time estimates from them.

#### Test-layer application — 2026-09-25

Apply the compiler testing strategy in [CONTRIBUTING](../../CONTRIBUTING.md).
This maps existing A0 rows to evidence and the next checkpoints; it does not
change their frozen exits, approve new semantics or claim new test executions.

| Scope / observable contract | Existing test or expectation home | Layer, gap and responsible checkpoint |
| --- | --- | --- |
| R01/R02/R05: decimal values, overflow and byte-index boundaries | [Kernel source tests](../../crates/anvl-elaborate/tests/log003_kernel.rs) and [indexed-read results](index-read-results.md) | Focused/source integration; retain literal anchors and reference/SSA, logical W32/W64 comparisons. LOG-003 must close supported/default-budget and full-line capacity; diagnostic-limit success is not that evidence. |
| R04/R06: full JSON validation before filtering, aggregation and exact rendering | [Frozen oracle expectations](test_oracle.py), [application source](../../examples/log-analysis/kernel.anvl) and LOG-001 contract above | LOG-003 owns source-to-admitted-execution replay of the complete corpus, malformed/limit cases and interacting parsing/filtering/grouping behavior on Windows/Ubuntu. Python remains an oracle, not the delivered program. |
| R08/R10: partial I/O, error precedence, no summary on failed input and no duplicate writes | [Contract fixtures](test_contract.py) and Decision 0046 | Model coverage is preparation. LOG-004 must exercise the actual public adapter, including chunk splits, authority rejection and stopped effects; exact commands and current evidence are recorded when implemented. |
| R09: typed admission/output and preserved late-failure observations | [CLI regressions](../../crates/anvl-elaborate/tests/cli.rs) and [A1 requalification plan](../process-016/plan.md) | PROCESS-016/LOG-002 own current consumer requalification: actual admitted routes, stale/type/target mismatches and shared-budget exhaustion. Legacy raw execution or a model cannot establish this boundary. |
| R03/R07: genuine shared-module reuse in a second application | Frozen CSV literals and acceptance rows above | A4 must map task ownership before implementation; source and CLI witnesses stay pending, with no copied implementation or new backend promise. |
| R11/R12: usable applications within supported limits and reproducible workflow | Existing alpha exits, measurement obligations below and telemetry regression | LOG-005 owns log qualification; A5 owns both-workload alpha closure on Windows/Ubuntu. Record actual build/run/test commands, costs and failures. Existing portable regressions remain required; new native/Wasm application support remains excluded. |

For each next slice, expand only the affected row into the contribution test-map
fields, including exact commands, independently derived answers and a plausible
fault control. Use bounded valid-program/interaction generation where it can find
missing cases; separately exercise malformed inputs and exhaustion. Retain seeds
and reduced failures. Requalify affected A1 and P03 inputs before claiming full
integration. Existing task/evidence records own results; this table is a routing
map, not a second completion counter or a claim that planned campaigns ran.

#### Research, scope and completion controls

Migration follow-through (2026-09-25): apply the migration-specific review in
[CONTRIBUTING](../../CONTRIBUTING.md), informed by the
[case comparison](../process-018/migration-lessons.md), at the next affected
LOG-003/004/005 checkpoint. Reuse the frozen corpus and R01-R12 map above: record
every required consumer/failure path, then replay it through actual ANVL source
and the approved byte adapter. Include affected numeric/evaluation boundaries,
ordinary resource ceilings, partial I/O and exact failure/output ordering in
representative debug and release runs. A dependency replacement must retain its
required semantics; no stub, skipped case or hidden host parsing may close a row.
Record gaps in existing task evidence and requalify current A1/P03 prerequisites.
This adds review expectations, not new corpus results, API scope or frozen exits.

Research only a concrete unresolved decision: record the question, existing
evidence, alternatives, discriminating experiment and stopping condition. Stop
when evidence selects a sufficient solution or exposes an owner decision; broaden
only if the evidence cannot distinguish the options. No mandatory broad survey
before implementing established accepted behavior. Compare alternative code only
where it could materially change correctness, complexity, memory, speed or usability.

New ideas enter the existing prospective-feature backlog unless they unblock a
required row or fix a correctness/security problem. Re-baselining requires a
recorded reason and, for semantic/scope changes, owner approval; preserve original
failures and expectations. Do not label a required failing feature "deferred" to close.

Production native backend expansion, self-hosting, additional runtime families,
general networking/FFI and mainstream feature parity are not prerequisites for
the first CLI delivery. Their existing roadmap obligations remain; no permanent
exclusion or automatic approval is implied. A0 must settle which abstractions are
needed for alpha instead of promising every feature from every comparator.

Alpha completion requires all frozen required rows and both workloads to pass
on declared supported routes, current safety/resource/consumer gates, documented
installation and limitations, and reproducible evidence. LOG-005 completion alone
does not satisfy this broader definition. External review remains required by
RELEASE-001 before public release; an internal experimental alpha is not a
certification, public release approval or an AI-productivity superiority claim.

A source-written streaming JSON-lines log analyzer: files or stdin, validation,
level/service filtering, per-service summary, human/JSON output, actionable errors
and bounded resource use. Parsing, filtering, grouping and report formatting belong
in ANVL. Host Rust may only provide approved byte I/O and containment. Python may
provide an independent oracle, never the delivered application implementation.

The owner approved application-first priority and one bounded native-feasibility
exception in part13. That investigation is complete and stopped before native
execution at concrete backend prerequisites; further native scope awaits owner
direction. M3 remains the accepted native sequence; the
[native plan](../native-backend-001/proposal.md) is not rewritten. Its contract
stage is not automatically authorized by the feasibility exception. Existing
reference/SSA/portable facilities are reused where actually supported; native
output is not an assumed capability or a newly imposed LOG-005 acceptance gate.

| Slice | Deliverable | Current state |
| --- | --- | --- |
| LOG-001 | Reviewed contract, frozen corpus/oracle expectations, gaps and approvals | Complete at its contract-preparation checkpoint: 23 oracle + 14 contract tests passed on Windows/Ubuntu and the Windows integration gate passed. These are not fresh full-application results. |
| LOG-002 | Source control/data capabilities needed by the application | Bounded A1 capability checkpoint passed on 2026-09-12; later LOG-003/runtime changes reopened current input-bound qualification. Task remains in progress for requalification, not because the original implementation was undone. |
| LOG-003 | ANVL parser, filter and aggregation working on supplied bytes | Implemented in ANVL; part14 actual diagnostic CLI corpus passes on both hosts. Part15 full-capacity acceptance fails; current input-bound qualification and stable-profile delivery remain open. |
| LOG-004 | Approved streaming host adapter and usable CLI | Private W64/reference file/stdin CLI and source dispatch work on both hosts with scoped I/O/containment evidence. Part17 strengthens partial-write/shared-budget regressions. Full capacity, maximum-output qualification and stable profile remain open. |
| LOG-005 | Windows/Ubuntu application qualification, measurements and handoff | Planned |

## Application contract: LOG-001 acceptance baseline, 2026-09-06

2026-09-29 research handoff: [B2's data review](../process-018/representation-contract-screening.md#b2-review-disposition-and-prioritized-development-handoff)
retains this contract. Before default/full-line claims, LOG-003 must distinguish
cumulative reference work from SSA live-value limits and qualify each profile;
the same numeric ceiling is not comparable resource evidence. The current
20-digit/64 KiB default-budget comparison stopped, while diagnostic correctness
passed. Next decoder tests include malformed/split UTF-8, escaped duplicate keys,
decoded byte caps and retained-key ownership through buffer reuse. Keep integer
totals and library-first decoding; no implicit normalization, decimal primitive,
changed defaults or host shortcut is approved. LOG-005 owns full-app costs.

Choose JSON Lines rather than inventing a log format. Sources accessed 2026-09-06:
[JSON Lines](https://jsonlines.org/) defines UTF-8 line framing;
[RFC 8259](https://www.rfc-editor.org/rfc/rfc8259) supplies JSON syntax and
interoperability guidance. The following are application restrictions, not rules
imposed by JSON or changes to ANVL source semantics.

- One JSON object per physical line. LF and CRLF accepted, final newline optional;
  empty input yields an empty summary. Blank lines, BOM and invalid UTF-8 are errors.
- Required fields: `service` nonempty string, `level` one of `debug`, `info`, `warn`,
  `error`, and `duration_ms` an integer-token value from 0 through 4294967295.
  Reject bool, fraction, exponent and null for duration rather than coercing them.
- Object key order is irrelevant; duplicate keys at any nesting level are errors.
  Unknown fields are syntactically validated and ignored. Strings handle JSON
  escapes and valid surrogate pairs; reject unpaired surrogates. No Unicode
  normalization or case folding; grouping uses decoded scalar sequences.
- Optional exact service filter and minimum-level filter; validate the complete
  record before filtering it. No regex or query-language subsystem in this slice.
- Per matching service: count, duration sum and maximum; checked unsigned 64-bit
  totals. Report services in deterministic UTF-8 byte order. No floating average
  or percentile requirements; those would need an explicit later numerical contract.
- Default JSON summary: `{"groups":[{"service":"api","count":2,"duration_sum_ms":12,"duration_max_ms":7}]}`.
  Fixed output key order as shown, UTF-8 and a final LF. Human table is a second
  rendering of the same results, not a separate aggregation implementation.
- Fail on the first invalid record with line number and stable application error
  category on stderr; no log payload echo. No summary is emitted before the input
  succeeds. Output write failure may leave a partial report and must return failure.
- Application exit categories: success 0, data error 2, invocation error 3,
  I/O error 4, resource/overflow failure 5. These are not compiler diagnostic codes.
- Configurable ceilings: 64 KiB per physical line excluding terminator,
  nesting depth 32, 4096 distinct matching services and 256 UTF-8 bytes per decoded
  service name. Bounds must be checked before allocation/retention. These are
  conservative initial parameters, not measured optimal numbers. LOG-001 fixes
  exact counting, validation precedence and host upper bounds before promotion.
- One named file or inherited stdin, stdout and stderr. No directory traversal API,
  output-file overwrite, network, process launch, environment access or plugin loading.
  An explicitly selected input is a host grant, not authority inferred from source.

The refinements and executable fixtures below freeze CLI spelling, rendering and
application resource counting. Decision 0046 owns the logical host signatures.
Do not silently weaken JSON support to fit the compiler. Changes to this baseline
must update expectations and reasoning; it is not an immutable public CLI promise.

### Acceptance baseline refinements, 2026-09-06

[test_oracle.py](test_oracle.py) contains hand-written acceptance expectations;
[oracle.py](oracle.py) is a separate stdlib-based reference, not ANVL application
code. It retains complete fixture input and cannot support streaming-memory claims.
The executable baseline now fixes these previously ambiguous details:

- Duration tokens are `0` or a nonzero decimal digit followed by decimal digits,
  at most 4294967295. In particular `-0` is rejected as an application restriction.
- CR is allowed only immediately before a framing LF; a final bare CR is an error.
- Root container depth is one. A lexical quote/escape-aware depth scan precedes
  JSON parsing. Resource exhaustion can therefore precede a JSON syntax diagnostic.
- Validation order per line is byte limit, UTF-8/BOM, framing, depth scan,
  JSON syntax/duplicate keys, Unicode scalar validity, required fields/service-byte
  limit, filters, group capacity, and checked counters. First failing physical line
  wins. No normalization means canonically equivalent service names remain distinct.
- Test/CLI-configurable resource ceilings may be lowered, never raised above the
  proposed defaults without a new profile qualification. The oracle's smaller
  counter maximum is a test seam only, not a production numeric semantic.
- Human output is an ASCII TSV with header
  `service\tcount\tduration_sum_ms\tduration_max_ms`. Service names use JSON string
  escaping (including non-ASCII) to prevent terminal controls or extra table cells.
  JSON output remains UTF-8 with fixed keys and compact separators.

Command for this independent baseline:
`python -B experiments/log-cli-001/test_oracle.py`.
The initial missing-oracle failure, numeric/string confusion regression, and
resource-ceiling red/green cycle are recorded in results. The full JSON escape
corpus and CLI/host contract-model fixtures now pass; actual ANVL adapter replay
and profile qualification remain LOG-004/005 work.

## Capability gap and reuse map

Use [F-IDs](../../research/language-feature-inventory-2026.md) and the
[comparison register](../../research/feature-comparison-and-prospects-2026.md).

| Need | Existing home | Gap / next action |
| --- | --- | --- |
| F02 loops/mutation | Core grammar, runtime Loop/While operations, source elaborator | Source while now lowers through existing reference/SSA operations; general loop/break/continue remain outside this implementation slice. |
| F03/F04/F15/F18 records, arrays, generics, modules | Existing checker, semantic graph and SSA | Audit exact executable combinations; avoid a second checker or hand-built IR masquerading as source support. |
| F05/F06 bytes/text and useful integer widths | Core types and runtime Text/Array values | Scalar CLI currently takes u8/bool only; audit source signatures, indexing, decoding and formatting. |
| F23/F24 failure/effects | Existing effects/resource contracts and host transcript | Existing source elaborator rejects effects other than panic; no general application I/O admission assumed. |
| F30/F33 streaming host | Current runtime HostCall and portable host boundaries | Decision 0046 approves the bounded API/profile and partial-I/O/error policy; implementing and qualifying the live adapter remain LOG-004/005 work. A HostCall enum is not a usable filesystem interface. |
| F32/F34 usable build/debug/repair | Existing CLI and verified-change tests | Use this application as held-out workload; do not repeat prior usability trials or claim AI advantage from test success. |

## Research and experiment sequence

Use demand to choose tasks, not to add all comparator mechanisms. First compare
JSONL with delimited text: JSONL reuses a documented interchange format and handles
escaped data, at higher parsing cost; delimited text is smaller but would narrow
interoperability. JSONL is the selected acceptance format. Next compare bounded fixed-capacity
storage against dynamic storage, incremental parsing against bounded line buffering,
and current execution adapters against the smallest approved host extension.
Keep rejected options and reopen triggers. Do not add traits, async, macros, GC,
a package manager or a new parser generator merely because comparators have them.

Core completion can reuse accepted meaning. Any new source operation, diagnostic
authority, profile, public schema/ABI or host grant must have an exact proposal and
owner approval before implementation. The application goal itself does not approve
those decisions. Pure source capability work can proceed independently where safe.

## Acceptance and measurement obligations

Fixtures cover empty input, multiple services, filters, reordered/unknown fields,
all escape classes, invalid encodings/JSON/required fields, duplicate keys,
overflow, each exact limit and one-past, short reads, read failure and broken output.
Keep hand-calculated cases separate from generated oracle cases. Mutations must
demonstrate that validators detect plausible wrong behavior.

Large-input qualification generates input outside the application and increases
record count at fixed line/group limits. Measure peak application/host memory and
time separately; prove memory does not grow with retained input history. No invented
threshold or claim of constant total process memory. Freeze budgets before final
measurements and report startup/runtime/compiler costs separately.

Every behavioral change has a recorded red test, smallest approved implementation,
green run and regression controls. Record commands, environment, exit codes, source
and artifact hashes, limitations and log paths in results/evidence. Preserve failed
attempts. Update task states only when lifecycle evidence supports them; no percent
complete derived from task count. Full repository integration is a closure gate.

## Historical implementation checkpoints

The entries below preserve the sequence of discoveries and then-current next
steps. Use the opening status and task table for current work; old "pending" or
"not complete" statements are not a second backlog.

### Historical LOG-002 implementation checkpoint

The source checker now owns a separate name environment for every block. Local
declarations cannot escape into siblings/enclosing scopes; outer mutation remains
valid. Missing local reads use existing N2001. Invalid match patterns stop their
dependent guard/body checks, avoiding secondary missing-binding diagnostics; the
existing invalid-pattern regression exposed and verified this adjustment.

Checked scalar facts now carry u32/u64 and target-specific usize values. The
elaborator reuses existing unsigned runtime arithmetic, calls, copyback and SSA
operations. Tests cover maximum values, overflow, mutation, loops and target widths;
32-bit oversized usize source literals now fail with existing T3002. No implicit
numeric conversion or new public schema was added. CLI entry arguments remain
u8/bool; tests exercise wider values in source programs, not a host-side calculator.

Fixed-array literals and one index suffix now lower through existing Array/Index
operations. A real source loop sums array values using a runtime usize index;
complete reference/SSA observations agree at 32/64-bit targets, including bounds
failure. No custom array runtime or backend was introduced. Array writes, aggregate
parameters/records, text operations, chained projections and general loop control
still need their own slices and evidence. The executable frontier controls in
source_unsigned.rs must become positive execution witnesses as those slices land.

The three fail-first cycles and regression failures are retained in results.json.
The scoped Windows checker/elaborator suite passes 142 tests and linting; platform
replay is recorded separately. The LOG-001 full gate is historical for this
checkpoint, not validation of these later compiler changes. LOG-002 is not complete.

### Source-loop prerequisite result, 2026-09-06

After owner approval, a bounded capability prerequisite reused the existing
`SemanticOp::While`, reference continuations and SSA loop-carried bindings.
No new loop semantics, dependency or execution engine was introduced. Blocks
without a tail now produce the existing Unit value, preserving their statements.
The new [source tests](../../crates/anvl-elaborate/tests/source_while.rs) compare
complete reference/SSA observations at both target pointer widths: zero/one/many
iterations, empty bodies, nested loops and reinitialized locals, and overflow.
Six tests pass on Windows and Ubuntu; all 26 Windows elaborator/CLI tests pass.
The original CLI probe now returns 3 and the scalar smoke still returns 42.

The initial red run also exposed a diagnostic gap: a loop-local name referenced
after the loop is not rejected by the source checker, but is rejected by SSA
admission (`Signature`). A separate regression retains whole-pipeline fail-closed
coverage without claiming an early diagnostic. Fix and test lexical-scope checking
before LOG-002 completion; do not broaden source execution around this rejection.
This previously discovered scope gap is now closed by the LOG-002 checkpoint above.
This work is prerequisite preparation permitted by the independent pure-source
capability lane above, not completion or formal activation of LOG-002. Its LOG-001
dependency remains intact. CLI/host contract fixtures were the next checkpoint
and are now implemented as the model described below.
No whole-repository gate or Wasm/native loop qualification is claimed here.

[Decision 0046](../../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md)
accepts the bounded live-stream profile, alternatives, partial-I/O semantics and
authority limits in the unchanged [proposal](decision-0046.md). The
[owner approval](owner-approval-0046.json) also records eventual ANVL implementation
with a replaceable Rust bootstrap. Port the adapter/runtime incrementally when
ANVL supports their needs; no host-side log-processing shortcut is permitted.
The oracle suite has 23 passing methods on Windows and Ubuntu, including all JSON
escape classes, first-error precedence and independent count-overflow checks.
Host behavior below now has executable model fixtures, not ANVL adapter evidence.

### CLI and host acceptance targets

Invocation: `anvl-log [OPTIONS] -- INPUT`; `INPUT` is a single file path
or `-` for stdin. The mandatory `--` cleanly separates paths from options.
Options are `--format json|table`, `--service NAME`, `--min-level LEVEL`,
`--max-line-bytes N`, `--max-depth N`, `--max-groups N`, and `--max-service-bytes N`.
Each takes one value; duplicates, unknown options, missing values, invalid UTF-8
arguments, empty service filter, invalid level/format or out-of-range integer
ceilings are invocation errors (exit 3) before opening input. Defaults are JSON,
all services, debug minimum and the profile ceilings. No successful invocation
without the required input, no implicit environment configuration.
Numeric options use positive ASCII decimal digits (leading zeroes allowed), not
signs, spaces, non-ASCII digits or fractional notation. Embedded NUL is rejected
in all arguments. An option value may itself be `--`; only `--` in option position
ends option parsing. These are application invocation rules, not language syntax.

Stable error rendering is `anvl-log: CATEGORY line=N\n` on stderr; N=0 for
invocation and pre-input I/O failures. It never includes source input or path text.
Data categories are encoding, framing, json, unicode and record (exit 2);
line_limit, depth_limit, service_limit, group_limit and overflow use exit 5.
Input/output I/O failure uses category io (exit 4); invocation uses invocation.
If stderr itself fails, retain the failure exit code without recursive reporting.

| Fixture | Expected observable behavior |
| --- | --- |
| Two Data chunks splitting a UTF-8 scalar, then End | Same summary as the unsplit bytes; decoding is not independently applied to each chunk. |
| Data shorter than requested, then more Data | Continue reading; no premature EOF or dropped bytes. |
| Valid prefix, then input Failed | Exit 4 and no summary; already consumed bytes cannot become a success result. |
| Write accepts 2 bytes of a 5-byte suffix, then 3 | Exactly the original five bytes, once; no duplication of the accepted prefix. |
| Write fails after an accepted prefix | Exit 4; prefix may remain, no automatic whole-report retry. |
| Empty successful Data or over-count write | Host contract violation, not successful processing or ordinary EOF. |
| Missing input grant or forged binding | Reject before reading or writing. |
| Blocked input/output at deadline | Runner terminates/reaps; never reports application success. |
| Unknown/duplicate option or missing --/INPUT | Invocation error before opening input. |

The [executable contract fixtures](test_contract.py) now exercise these expectations
against [a bounded model](contract_model.py). Its callbacks use byte prefixes,
not production padded 4096-byte records. Admission booleans represent the result
of trusted checks; they do not verify any binding identity. Tests cover 14 methods,
including every split point in a UTF-8 record, short writes, stopped effects after
failure, exact error rendering, option errors, and actual disposable pipe children
that the fixture runner terminates and reaps on timeout. The timeout cleanup uses
the standard [Python subprocess API](https://docs.python.org/3/library/subprocess.html#subprocess.Popen.wait),
reviewed 2026-09-06; a wait timeout alone does not terminate the child.

This is an executable acceptance baseline, not a substitute Python application.
The read model retains bounded complete fixture input; its 256-event and 65536-byte
report caps are harness-only bounds, not new ANVL profile ceilings. No production
binding authentication, padded-record validation, stderr failure delivery,
streaming retention or ANVL memory/work/deadline enforcement is established here.
Those must be tested against the actual adapter during LOG-004/005. The fixture
process deadline is not a chosen production deadline or an OS certification.

LOG-001 review: requirements, deterministic hand-calculated oracle expectations,
boundary controls, gap map and Decision 0046 approval route are recorded. The
four executable fixture/oracle files are frozen by SHA-256 in results.json.
The full Windows repository integration gate passed after the reference repairs
below; final status-only edits receive schema/development/design checks. No independent human
review is claimed. LOG-002 next starts with the discovered loop-local scope gap.

Integration found the live arithmetic oracle still bound to Decision 0045's graph.
The scope now includes a narrow oracle-envelope migration: new `-0046` corpus and
expected files, with original and `-0045` receipts preserved. `oracle-check.ps1`
selects the current envelope and still checks unchanged arithmetic/rule authority
and stale-graph rejection (four cases, ten checks pass). This adds no new arithmetic
meaning and does not re-score historical experiments. The first integration
failure is retained in results rather than hidden by changing a frozen receipt.
Later integration stages also exposed stale graph references in the two current
conformance manifests and the live M1 reconciliation envelope. Their current graph
references were advanced to 0046 without changing cases, claims, dispositions or
the dated post-closure assessment. Coverage remains 158/311, not an increased claim.
An intervening gate attempt rejected a documentation snapshot made stale by
concurrent progress edits; this failure is retained too. The successful gate ran
with its inputs held unchanged. All gate logs and final hashes are in results.json.

The initial smoke/loop baseline and its subsequent green run are retained.
The application corpus and oracle are frozen for implementation comparison;
new source/profile questions must still follow the explicit decision route.
No runtime/stdlib redesign is inferred from this plan. Current progress and pending
results live in [results.json](results.json), not in chat alone.

LOG-002 aggregate slice: fixed Copy arrays now cross function parameters/returns
and whole-value local/inout writes using existing operations. The fail-first test
also exposed SSA treating a statically safe index as effectful. Decision 0026 V08
already permits this pure case: verification now reconstructs the narrow proof
from an SSA usize constant and the fixed array type, including matching element
result type. It does not trust source effect claims, change the serialized operation,
remove runtime bounds checks, or claim general range analysis. A tampered SSA index
is rejected; dynamic and out-of-range source indices still require panic.
This replaces the obsolete unsupported-array-signature control with execution
witnesses, not a weaker error expectation. Tests compare full reference/SSA
observations on both target widths, and read parameters remain immutable.

Next is indexed assignment: the existing checked assignment-target API records
only unprojected roots, and runtime operations currently provide reads and whole
local writes, not indexed updates. Resolve checked projection facts, evaluation
order, failure atomicity and encoding before implementation; do not silently
invent a public operation. Record/text lowering and full integration remain open.

Indexed-write investigation found and fixed a source-checker omission: assignment
indices did not contribute their bounds panic effect. Read and write places now
share the existing exact-constant proof/effect rule. The actual runtime execution
test remains red and explicitly ignored pending approval of the
[narrow runtime extension](indexed-write-proposal.md). Automatic safety review
rejected that operation edit as outside current scope; it was not applied.
205 checker/elaborator/SSA tests pass on each OS with one pending test, not a
claim that indexed writes execute. LOG-002 remains in progress.

Subsequent owner approval is recorded in `indexed-write-approval.json`. The
single-index Copy-array write now executes in reference and SSA paths; the test
is no longer ignored. See [the implementation checkpoint](indexed-write-results.md)
for the implemented behavior and remaining qualification. Historical rejection/red
records above are retained, not current blockers. LOG-002 is still incomplete.

The requested adversarial tests and release measurement matrix are complete in
[index qualification](index-qualification.md). No runtime behavior was changed.
Measurements justify a subsequent storage/copy optimization experiment; do not
mistake one checked SSA operation for constant-time buffer execution.

The owner-requested [storage optimization](index-storage-results.md) now passes
the frozen observation matrix and allocation gate. Shared immutable values and
cached logical accounting remove repeated work without widening language semantics.
Remaining owned-operation/copyback copies and LOG-002 feature work are not closed.

The owner-requested [compact-byte follow-up](index-compact-results.md) meets the
next allocation targets on both OSs. Borrowed reads/shared entry-inout commits
alone missed the target; compact immutable byte arrays reached 2.50/2.56 MiB.
General arrays and call boundaries retain copying; records/text and application
qualification remain next, not additional speculative storage redesign.

The [first records/text slice](records-text-results.md) now connects private Copy
record construction/projection and affine text literals/locals/moves. Tests exposed
and fixed repeated-call effect facts and shorthand ownership checking. Public record
exports stay closed until interface shapes are complete. Nominal input/verifier
shape validation is the next prerequisite before widening record boundaries;
remaining field mutation, text operations and application qualification stay open.
