# Process audit — 2026-09-06

Historical qualification note — 2026-09-12: the dated reconciliation below is
historical. Decision0047 is approved and implemented in bounded current paths;
PROCESS-015/016 and LOG-002 qualification must follow their live task/receipt
states and [current checklist](process-016/plan.md), not the old closure wording.
The final A1 aggregate passed at that checkpoint, including unchanged performance
gates and then-current consumer requalification. Later input changes reopened
PROCESS-015/016 and LOG-002; follow the linked current checklist and live receipts.
The historical findings, successful run and intermediate failures are preserved.
Hosted CI timeout/upload behavior and independent release review remain unclaimed.

## Historical reconciliation (PROCESS-016, before subsequent input changes)

The original findings and failure below are retained as historical evidence.
They are not the current integration status. PROCESS-016 implemented generic
safe-output/dependency closure checks and input-bound slice receipt verification;
both now run in the aggregate. The Windows aggregate at this checkpoint,
`target/process-016/aggregate-after-array.log` passed (exit 0, 450.4525056 seconds,
SHA-256 `1930ede206b729f9d9dd45c200cf11aa6ec4b1ad36e9a99f35be8456170df4da`).
It includes the unchanged live allocation ceilings and the closure/receipt tests.

The owner approved seven-day CI log retention; the configured wrapper passed
local success/failure and stdout/stderr controls on Windows/Ubuntu. No hosted
upload, branch-protection or hosted timing result is claimed. Local aggregate
durations of 470.8879375 and 450.4525056 seconds are not cold hosted-run bounds;
the existing ten-minute CI timeout has not been declared sufficient from them.

PROCESS-015's original red transcript and green output remain preserved. Its
current allocation-policy slice receipt now binds 297 reviewed inputs and retained
red/green output; the receipt verifier passes. PROCESS-015's four unchanged
acceptance criteria are now satisfied: preserved fail-first and optimized-Python
controls; live allocation wiring and current Windows/Ubuntu passes; contribution
checkpoint and honest audit; full Windows integration pass after code changes.
All ten required outputs exist and PROCESS-014 is complete. PROCESS-015 is closed;
this receipt is still not a full-aggregate input receipt.
The nominal defects
found during the broader feature audit also remain open pending owner approval
of the proposed semantic contract. See `experiments/process-016/results.json`.

Scope: local contribution rules, development/schema/status/design checks,
foundation and portability workflows, LOG-002 verification and allocation evidence.
This is an implementing-agent process audit, not independent certification or a
full compiler correctness/security audit. No new external research was performed.

## Findings and disposition

| Finding | Evidence / consequence | Disposition |
| --- | --- | --- |
| Live performance was not in the aggregate gate | `scripts/check.ps1` did not invoke indexed-write measurement or allocation budget checks | Added `experiments/log-cli-001/check-live-budget.ps1` to the aggregate, which CI already invokes |
| Improvement target could permit large regression | Old 50% reduction target used the intermediate, much larger storage baseline | New regression mode compares every cell against final compact baseline (+10% ceiling), retaining the 2x current-reference bound; historical improvement CLI remains supported |
| Python assertions could disappear | Budget checker used `assert`, disabled by optimization | Replaced with explicit validation; tests execute under `-O` and reject missing, duplicate, negative and inflated samples |
| No explicit per-slice combined checkpoint | Separate TDD/performance/verification requirements did not spell out closure of each slice within a task | Added a contribution checkpoint covering current TDD, adversarial tests, measurement, research, security, integration and limitations |
| Old red/green receipt can satisfy active long-running task | `Get-DevelopmentError` validates one cycle's shape, not source freshness or subsequent slices | Still a machine-enforcement gap. Before automating task closure, add per-slice input-bound receipts and tests; do not reinterpret old evidence as fresh validation |
| Required outputs and dependency graph are not generally enforced | Schema accepts path and dependency arrays; milestone-specific checks exist, but no generic existence/cycle/completion validator | Follow-up before automatic closure: test repo-safe output resolution and dependency graph validation; first reconcile historical output conventions, without blanket grandfathering new work |
| Recent feature qualification was scoped | Records/text report records affected-crate tests and clippy; full aggregate last passed before these slices | Full aggregate must be rerun; any failure blocks an integration-ready claim |
| Archived evidence can be mistaken for live qualification | Several aggregate experiment invocations use `-RecordedEvidenceOnly` | Preserve distinction in reports. Historical checks validate records, not current hardware behavior; rerun affected live qualification when inputs/toolchains change |
| Hashes do not establish truth or independence | Design freshness and external-attestation checks validate structure and declared provenance | Existing external review gate remains; agent-generated receipts cannot replace independent people or certify the language |
| Hosted enforcement unverified | Local workflow checked, not remote branch protection or actual hosted run | Do not claim required-check protection or hosted success. Check configuration at authorized publication/push readiness |
| Resource limits need measurement | Foundation CI has a ten-minute timeout and no failure artifact upload | Measure aggregate duration before changing timeout. Preserve local failures; add hosted retention when configuring CI observability |

## Priority and boundaries

Execution results: the live allocation gate passed on Windows and Ubuntu WSL,
including all 168 samples per platform. The Windows aggregate stopped at
`experiments/core-ssa-001/check.ps1`: its production implementation hash for
`crates/anvl-ssa/src/lib.rs` is stale. The failure is retained in
`target/process-015/full-windows.log` (SHA-256
`48e5b988e73e7640dd680d112b1d69a008fb07973c5f0108e9a5ea8fc3e9d1c3`).
Later aggregate stages were not reached; no full-pass or hosted-CI claim is made.
Reconcile current SSA changes with current qualification, preserving historical
TDD/mutation/measurement results, before refreshing production bindings. Then
rerun the aggregate; further failures may still be exposed.

A read-only inventory check found three obsolete M0-002 output paths under
`crates/ansl-spec/` and two RELEASE-001 dependencies without task records:
`M7-GATE` and `ADOPT0`. These demonstrate why generic validation needs explicit
renamed-output and future-roadmap handling. No historical records were rewritten.

First qualify the new live budget and rerun aggregate integration. Keep LOG-002
open. Next implement generic closure validation with a narrowly reviewed historical
migration; then input-bound per-slice receipts if automatic closure is required.
The written checkpoint applies immediately, but is not mislabeled as that automation.

Feature work still needs records/text boundary qualification before expanding
record input/export support. The current nominal SSA boundary and text APIs remain
language work, not something this process change silently fixes or approves.

Ponytail guided reuse of the existing benchmark, baseline, contribution workflow
and aggregate gate instead of a second task database or a new normative schema.
