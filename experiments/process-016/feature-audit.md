# Existing feature qualification audit

Current checkpoint, 2026-09-12: the owner adopted Decision0047 and its output
amendment. Nominal identity/admission, typed output/reuse and live consumer
migrations are implemented with scoped evidence; the table below preserves the
original discovery questions. Use [the live checklist](plan.md) and dated
[results](results.json) for current status. Output fault/measurement work and
actual allocation-abort coverage exposed a text-allocation temporary-cleanup bug;
its fix and final aggregate qualification pass, with current task receipts.
No original research, measurement or failed test below is retroactively replaced.

In-progress audit, 2026-09-06. This inventories evidence, not language completeness.
The initial 223-test affected-crate suite and its later 231-test reconciliation
passed on Windows and Ubuntu. The full Windows aggregate subsequently passed in
470.8879375 seconds (`results.json::aggregate_after_format`). That pass does not
close pending slice qualification or the additional controls below.

| Priority / slice | Existing evidence inspected | Remaining qualification |
| --- | --- | --- |
| Highest: SSA nominal input boundary | `crates/anvl-ssa/src/interpreter.rs::value_matches_type` accepts Record, Variant or LogicalBox for any CanonicalType::Nominal. Runtime records carry definition digests, while nominal types carry symbol strings and type arguments. | Construct adversarial cross-kind, wrong-definition, field-count/type and ordinal cases. Determine authoritative symbol-to-definition/layout mapping; do not guess one or expose unsupported source record signatures. |
| Highest: record construction/projection | Ten `source_records_text.rs` tests include evaluation order, first failure, shorthand, malformed fields and public-export rejection. | Mutate verified/lowered input independently of the source checker. Test layout/identity drift and projection shape checks. Existing frontend success is not proof of hostile SSA admission safety. |
| High: affine text and shorthand | Source tests cover explicit take, non-consuming equality and rejection of implicit shorthand copies; shared ownership walker changed. | Exercise branch joins, loops, repeated moves, shadowing and failure paths. Compare full reference/SSA outcomes, not only return values. |
| High: array updates / effects | Eight `source_arrays.rs` tests include RHS-first evaluation, read-only targets, malformed updates and independently checked bounds proof. Live frozen allocation gate passes on both platforms. | Retain invalid SSA mutation controls and test nested supported Copy arrays, bounds failure copyback and target widths. Runtime and requested-heap evidence remain separate. |
| Medium: while / lexical scope | Six `source_while.rs` tests cover zero/nested iterations, state, arithmetic failure, invalid conditions and scope escape. | Add interaction cases with affine lifetimes and record/text locals; measure representative repeated construction, not just scalar loops. |
| Medium: integer widths / calls | Four `source_unsigned.rs` tests cover full bits, overflow, inout and frontend mismatches. | Preserve W32/W64 distinction and cross-path diagnostics; future wider/native profiles need separate qualification. |
| Cross-cutting: native layout qualification | Initial aggregate rejected stale bindings; the owner subsequently approved live-pin reconciliation. Current producer requalification passed on Windows/Ubuntu, followed by the Windows aggregate. See `owner-approval-followthrough.json`. | Preserve frozen campaigns; requalify again after future relevant input changes. These producer checks report zero native executions, not fresh native campaign coverage. |

## Measurement plan

Use fixed record/text workloads with hand-calculated outcomes and both interpreters.
Measure requested allocations and elapsed execution separately; disclose compile
and input-setup inclusion, target width, build profile, sample counts and baseline.
Do not set retrospective budgets solely to make the current implementation pass.
When a deficiency is demonstrated, compare the current implementation with the
smallest applicable alternatives and retain failed experiments. The prior byte-array
benchmark does not qualify record/text performance or RSS.

## Boundaries

### Audit follow-through

The initial rows above retain the original qualification questions. Actual nominal
admission and omitted-layout identity defects are now reproduced in
`nominal-boundary-findings.md` and `nominal-context-proposal.md`; the revised exact
authority patch remains unaccepted and these defects remain open. Branch/loop
controls and fixes are in `branch-ownership-results.md`; exclusive-arm affine
transfer and rejected reuse are in `match-ownership-results.md`. Neither report
qualifies every affine pattern binding or guard side effect.

The missing nested Copy-array and failed-write copyback controls have now been
added to `source_arrays.rs`. They exposed the single-index-suffix lowering
limitation; retaining checked intermediate types and emitting the existing Index
operation per suffix fixes consecutive indexing. Eleven array tests, including
exactly-once index evaluation and first-failure suppression, and all 234 affected
tests pass on Windows/Ubuntu. Strict lint and layout-producer requalification also
pass. Exact logs and historical failures are in `results.json` under
`array_interactions` and `chained_index_*`; the subsequent full Windows aggregate
passed in 450.4525056 seconds (`aggregate_after_array`). Pending slice receipts
and the approval-dependent nominal defects are not closed by that pass.
Mixed postfix chains, projected nested writes, affine aggregate storage and public
nominal exports are not added by this fix and remain separate implementation gaps.

### Current measurement follow-through

`records-text-measurements.md` records four 504-row campaigns on Windows/Ubuntu
and a retained instruction-borrowing improvement. Full observations and 117
affected tests pass per host; unchanged array allocation gates also pass. Requested
allocation volume fell, but timing is exploratory and includes a contrary Ubuntu
cell. This does not close the nominal admission or full integration requirements.

No new semantics, nominal serialization, metadata schema, source export support or
performance superiority is approved by this inventory. Authority-changing solutions
require researched tradeoffs and owner approval. These items remain open until
their actual tests and measurements are executed and the results reconciled.
