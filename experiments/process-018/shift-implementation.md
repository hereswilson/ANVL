# Decision 0048 shift implementation — 2026-09-26

Status: implemented and tested in the bounded paths below. PROCESS-018 and full
repository qualification remain open. No commit or push.

## Contract and evidence ownership

[Decision 0048](../../spec/decisions/0048-checked-count-fixed-width-shifts.md) records
both owner approvals, primary-source reasoning, alternatives, tradeoffs and
semantics version 0.3.3. It supersedes the pre-implementation LR14 inspection in
[audit-closeout.md](audit-closeout.md). The earlier proposal, policy model, results
and [count approval](owner-approval-lr14.json) remain byte-for-byte historical input;
their old authority hashes must not be silently replaced with current hashes.

The change accepts any of the 11 integer primitive count types, preserves original
values, checks against the left width before narrowing, and returns the left type.
Valid left shifts discard high bits. Signed right shift is arithmetic. Ordinary
arithmetic still checks overflow and does not acquire mixed-type conversions.
Constant failures retain K6103, execution failures retain InvalidShift, and malformed
input remains distinct from an ordinary language panic.

## Test map and implementation

| Contract / layer | Independent oracle and relevant tests |
| --- | --- |
| Static operands and literal context | `crates/anvl-type/tests/shift_policy.rs`: fixed 11-by-11 operand matrix for each direction, noninteger/mixed-add rejection, preserved suffixed/variable counts, usize literal overflow difference on logical W32/W64, compound and conditional count contexts. |
| Constant results/failures | Same file: literal u8 bit loss, signed sign-bit/reinterpretation, arithmetic right shift, full i128/u128 values, negative/width/huge count failures and checked-add/subtraction controls. |
| Reference machine and SSA | `crates/anvl-ssa/tests/shift_semantics.rs`: each engine separately compared with literal outcomes, then malformed values/graphs and pure-shift rejection. Every count type and LHS type, both targets/directions; bit-loss cases for every fixed width and usize; zero, width-1, width, negative and extreme counts. |
| Effect safety | `effects.rs` unit test and source regressions distinguish fixed-width results from mathematical multiplication, including nested zero-minus-one and signed MIN/-1. Reuse constant numeric semantics instead of a third shift implementation. |
| Admitted source execution | Two new tests in `authority_clarifications.rs`: literal outputs through reference and SSA typed-output boundaries on W32/W64; earlier left/right inout updates remain observable when a huge RHS count panics. |
| Backend boundary | `anvl-wasm/tests/rejections.rs` compiles actual checked shifts, verifies their presence and requires scalar emission to reject them on both targets. No Wasm/native shift emitter was added. |

TDD: the four original type/constant/effect tests failed for the old policy before
production edits; both admitted-source tests also failed. The runtime/SSA suite
initially passed two controls and failed three behavioral tests. A deliberately
removed SSA truncation mask changed u8(128)<<1 to the literal wrong result 256 and
was detected, then restored. [Runtime/effect red-green and mutation output](shift-runtime-validation.txt)
retains exact commands and outputs. [Main validation output](shift-validation.txt)
records subsequent frontend, platform and integration checks. Compiler borrow
errors during implementation are build fixes, not additional behavioral red evidence.

The internal adversarial review then reproduced conditional/generic count-context
regressions and two pre-existing numeric inconsistencies. Added regression tests
first; fixed context selection, narrow signed MIN % -1, and fixed-width bit-not
facts in the existing shared paths. The latter two restore already-required checked
arithmetic, not a new arithmetic policy. Unknown-width proofs remain conservative.
The follow-up red/green output is retained in the same two validation logs.

Two old-policy assertions were intentionally migrated: source shifts are no longer
in the blanket unsupported list, and generated positive operator combinations
increase from 229 to 449 (two directions times 11 left types times 10 additional
count types). Independent literal/pair expectations remain separate from that
registry-consistency count. Wasm rejection is a validation-first non-expansion check.

The minimal production change reuses the existing generated operator families,
left-to-right source/SSA lowering, runtime numeric dispatch, constant engine and
checked admission. Count literal context follows only the result-synthesis spine;
it does not coerce typed names or flow into unrelated call arguments. No dependency,
overflow-reporting API, wire shape, numeric limit or broad source primitive support
was introduced. The additional syntax walk is charged to the existing type budget.

## Observations and qualification limits

- Windows affected five-crate suite: **405 passed, 4 ignored**, exit 0. This includes
  the full anvl-type/runtime/ssa/elaborate/wasm suites at the initial integration,
  not merely the new tests. After the review fixes, the final **whole workspace
  passed 593 tests, with 10 ignored**, exit 0.
- Final Ubuntu/WSL: focused type 8/8, SSA 7/7, admitted-source 7/7 with 2 pre-existing
  ignored source-gap probes. Each suite exercises logical W32 and W64.
- `cargo clippy --locked --offline -q -p anvl-type -p anvl-runtime -p anvl-ssa
  -p anvl-elaborate -p anvl-wasm --all-targets -- -D warnings`: passed.
- Existing type-conformance runner: all 47 cases replayed deterministically and
  passed again after the review fixes; final replay is recorded in the log.
- These runs do not measure optimization superiority. Runtime shifts add no
  allocation and use a bounded number of integer operations by code inspection;
  test elapsed times are not benchmarks or default-budget application qualification.
- Effect facts still use the existing i128 exact-value domain. Nested shifts with
  unknown contextual widths, or unsigned results outside that domain, may retain a
  conservative panic effect rather than claiming a proof. Explicit-width nested
  positive and failure cases are tested. A separate typed-fact refinement would
  need its own evidence before removing additional panic effects.
- Source execution remains the existing unsigned subset, not all 11 integer
  primitives. Full-family tests at type/constant and typed runtime/SSA layers do
  not imply full source lowering. Existing unit and indexed-inout execution gaps
  remain ignored and open, not reclassified as passed.
- Wasm scalar and experimental native emitters remain unsupported for shifts.
  General restricted raw-Wasm admission is a different path; do not infer that it
  rejects all Wasm shift instructions from ANVL emitter limitations.
- Full aggregate and current authority-bound conformance/experiment reconciliation
  remain distinct gates. The changed guide/rules/configuration/bindings invalidate
  old live-input pins; preserve historical reports and rerun affected consumers
  before publishing successor receipts. P03 and the other audit findings are not
  waived by this slice. Wider check outcomes are recorded in the validation log.
