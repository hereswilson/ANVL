# Test-oracle audit follow-through

2026-09-26. Owner-requested repair of the subsequent Rust-suite audit, under
PROCESS-017. This is risk reduction, not new language capability or a new claim
that all tests are adequate. The reviewed baseline contained 603 tests in 77
Rust files, including 10 ignored tests. Preserve earlier audit results and frozen
experiment records.

## Current batch and completion checklist

- [x] Repair diagnostic/service safety, rejection and vacuity findings.
- [x] Repair constant payload/boundary and frontend success-anchor findings.
- [x] Repair decoder, mutation-detector, source-order/width/boundary findings;
  remove redundant allocator assertions without removing useful arithmetic tests.
- [x] Run focused positives and representative intended-fault controls, then the
  affected/workspace checks and required platform/aggregate checkpoint.
- [x] Review test organization; improve existing navigation and naming without
  moving frozen test paths or creating a new framework.
- [x] Reconcile this report, owning task/evidence and handbook review; retain
  failures, current-input blockers and explicit residual gaps.
- [ ] Full current-input integration qualification: the aggregate remains blocked
  by the historical core-SSA production hash; later gates were not reached.

Execution exception to the normal two-package WIP limit: three disjoint test-only
packages may be edited concurrently because the audit already identifies their
contracts and files. Ownership: diagnostic/service tests; type/resolver tests and
private constant-evaluation unit tests; integrator owns elaborate/change/runtime/
SSA tests plus documentation/evidence. The integrator alone schedules Cargo and
fault-control runs, reviews the combined changes and reconciles evidence. No
parallel performance workloads or shared-file edits. Integrate safety boundaries,
then frontend anchors, then execution helpers; no semantic changes are approved.

Validation-first applies to stronger tests of existing contracts: ordinary
positive tests must pass; a bounded deliberate production/observation fault must
reach the intended unchanged assertion and fail. Compile/setup failures do not
count as kills. Record exact commands, outcomes and restoration checks. No new
dependency, external research, authority change or performance claim is needed to
resolve these local oracle defects. If a test exposes a production defect, retain
its failing evidence and evaluate the smallest fix under the existing contract.

## Repair map and oracle basis

All rows are existing-contract tests, not new source semantics. File names below
are under the named crate's `tests/` unless marked `src/`. The Cargo navigation in
CONTRIBUTING supplies the focused command; exact fault commands are also retained
in [fault-controls.json](fault-controls.json).

| Owner / tests | Independent expectation and repaired blind spot |
| --- | --- |
| `anvl-diagnostic/diagnostic_report.rs` | Ten explicit repair-state examples vary one snapshot, original-byte, receipt or completeness condition at a time, with a valid control. Mixed SARIF inputs distinguish safe, choice-required, stale, unvalidated and unrelated-ready fixes; equality checks the sole fix's identity and operations. |
| Same diagnostic target | Two expected diagnostic keys anchor ordering. Different actual message templates/arguments must render differently without changing identity. Frozen-ID inventory test is named as inventory consistency, not live mutation detection. |
| `anvl-service/protocol_service.rs` | Recovery equality first requires successful nonempty parses, exact request/snapshot identity and no diagnostics. Every hole candidate is independently reconstructed, hash-checked and compiled at W32/W64; a remaining hole excludes candidates, and filling it supplies a positive control. Approval errors distinguish scope mismatch from revocation. |
| `anvl-type/constant_evaluation.rs` and `src/const_eval.rs` | Six aggregate constants have exact types and private tuple/array/record/variant payloads checked at both widths. A fixed 22-path integer inventory uses Rust fixed-width bounds and explicit target-dependent `usize`, never the ANVL table as its own numeric oracle. |
| `anvl-resolve/resolution.rs`, `anvl-type/pattern_usefulness.rs` | Permutations must successfully resolve the two named modules and expected symbols, or analyze one match/three arms without diagnostics, before comparing results. |
| `anvl-change/verified_change.rs` | Each of the four round-tripped record types is tested for trailing-data rejection by its own decoder. The shared production decoder remains shared; no new codec is introduced. |
| `anvl-elaborate/target.rs` | Valid near-boundary input, exact downstream boundary rejection and exact over-cap rejection distinguish source admission from later parser/resolver failure. See the budget clarification below. |
| `anvl-elaborate/authority_clarifications.rs`, `inout.rs` | Multiplication then addition gives 21, reversed effects give 22. Return values and panic payloads must agree across W32/W64, propagating callers' literal answers to both widths while allowing legitimate target-specific identities. |
| `anvl-elaborate/source_unsigned.rs`, `source_while.rs`, `index_read_optimization.rs`, `log002_batch.rs`, `inout.rs` | Overflow, bounds and divide-by-zero expectations are explicit, rather than accepting any panic. Existing engine comparisons are retained. |
| `anvl-ssa/m1f_adapter.rs`, `independent_semantics.rs` | Read-to-take fault detection requires the specific lowering-signature failure and a valid baseline; malformed schema is not a kill. Standalone corpus checks cannot silently accept empty groups. |
| `anvl-runtime/core0_machine.rs`, `anvl-ssa/ssa_execution.rs` | False-guard body differs from the selected body; test name no longer claims unobserved binding cleanup. Metamorphic results are anchored to successful signed 7 before comparing engines/shapes. |
| `anvl-runtime/src/lib.rs`, `anvl-ssa/src/interpreter.rs` | Remove artificial allocator counters that followed trivially from the error assertion. Keep exact W32 overflow and W64 extent arithmetic; these are not allocator-transcript proofs. |
| `anvl-semantic/src/lib.rs`, `anvl-ssa/src/lib.rs` | Stable incident tests check the expected public diagnostic shape, phase/code/message and incident fact, not merely successful construction. |
| `anvl-wasm/rejections.rs` | Checked-shift rejection distinguishes unsupported W32 operator from the W64 target-profile rejection. |

No public accessor was added just for a test; private constant payloads are checked
inside the existing module. No dependency, normative asset, runtime algorithm or
permanent mutation framework was changed. Temporary production faults were all
restored; production files containing unit tests have changed test sections.

## Actual fault controls

Fourteen Windows controls ran and reached their intended unchanged assertions:
12 temporary production mutations, one regression to the old overly broad test
detector, and one intentionally wrong-order source fixture. The latter is a
source witness, not a mutation of the production operand-order implementation.

The artifact records exact patches, commands, log hashes, assertion-file hashes,
intended failures and equal before/after source hashes. Cases cover stale repair
snapshots, partial receipts, both SARIF filters, presentation-dependent identity,
reversed constant-array payloads, wrong `u16::MAX`, trailing record bytes, missing
source-size guard, unrelated-error mutation kills, unchecked hole candidates,
error/error recovery equality, shared W32 frontend corruption and reversed shift
effects. All 14 were detected and restored. This is a bounded sensitivity check,
not an exhaustive mutation score or proof that all compiler faults are detected.

Historical `diagnostic-envelope-001/production-mutations.json` explicitly describes
counterfactual mappings. Those bytes remain unchanged and are not counted as
executed controls here. Likewise, old experiment results are not silently updated
to accommodate new test names, source hashes or line counts.

## Failed attempts and contract clarification

- `follow-through-focused-01.log` and `follow-through-boundary-diagnosis.log`
  retain the first boundary-fixture failure. The source-only cap is 65,536 bytes;
  the resolver separately charges source plus `pkg:cli` (7 bytes) and `main`
  (4 bytes) against its 65,536-byte input budget. The valid fixture at 65,525
  bytes succeeds; at 65,536 it reaches `LimitExceeded(InputBytes)`; at 65,537
  the source-only guard rejects first. No budget was weakened or production rule
  changed to make this test pass. The two budgets remain a current adapter limit.
- `follow-through-positive-01.log` is a missing-import compile failure in a new
  test, not behavioral red evidence. The import was corrected.
- `follow-through-positive-02.log` and candidate rerun logs retain test-fixture
  corrections: the full-fidelity hole node owns bytes 34..42 including preceding
  whitespace; the independent executable adapter requires the `main` module;
  unresolved syntax holes reject before type checking. These were test assumptions,
  not discovered production defects. Exact span/hash and a filled-hole positive
  control now anchor the test; `follow-through-candidate-green-03.log` passes.
- `follow-through-final-focused.log` passes the final source-order/inout/service
  targets (54 passed, 5 explicitly ignored). Earlier logs are not overwritten.
- The first attempted evidence update was rejected before writing because the
  silent formatter had not created a log, and an error message was mistaken for
  a hash. The formatter was rerun with an explicit exit-status record; all hashes
  were then checked as 64 hexadecimal digits before the schema-validated update.
  This bookkeeping failure is not a behavioral test or a fault-control kill.

## Organization review

Crate/layer ownership and feature-named integration targets are sound. The useful
improvement is discoverability: CONTRIBUTING now maps test locations to commands,
scope and prerequisites, distinguishes ignored-test reasons, and explains that
the fail-fast aggregate can stop before Cargo. Large mixed files can be selected
by descriptive test prefixes; no broad relocation or shared framework is justified.

The `m1f_adapter.rs` helper is also auto-discovered as an empty Cargo test target.
Its stable path and line accounting are evidence-bound, so relocation is deferred
until a planned evidence migration; new helpers belong in subdirectories. Current
test hardening increases the old M1F test/adapter line accounting. That historical
exact-count check requires successor reconciliation: current 1,724 nonblank,
noncomment test/adapter lines versus the recorded 1,714, still within the 1,800
budget. This is evidence drift, not a budget overrun. Keep it visible alongside
the pre-existing core-SSA/P03 current-input blockers; do not fabricate a refresh.

## Qualification status and residual limits

| Final check | Outcome / retained log |
| --- | --- |
| Windows `cargo test --locked --offline --workspace --all-targets --no-fail-fast` | 595 passed, 0 failed, 10 ignored; `follow-through-windows.log`. |
| Ubuntu/WSL same workspace command, `CARGO_TARGET_DIR=target/m1e004-wsl` | 595 passed, 0 failed, 10 ignored; `follow-through-ubuntu.log`. |
| `cargo fmt --all -- --check` | Exit 0; `follow-through-format.log`. |
| `cargo clippy --locked --offline --workspace --all-targets -- -D warnings` | Exit 0; `follow-through-clippy.log`. |
| `pwsh -NoProfile -File scripts/check.ps1` | Exit 1 at `core-ssa-001`: stale `crates/anvl-ssa/src/lib.rs` production hash; `follow-through-aggregate.log`. Later stages, including Cargo and live allocation gates inside this invocation, were not reached. Separate workspace runs above did execute. |
| Schema / handbook / development / status / task closure / quality policy | Passed; aggregate/preflight and `follow-through-development.log`, `follow-through-status.log`, `follow-through-receipts.log`. Pending receipts are not qualification. Handbook tests include 21 stale/invalid controls. |

The final aggregate reproduces the first previously recorded blocker. The later
native P03 blocker is retained from earlier evidence, not claimed as freshly
reached here. Current M1F line-count drift was separately inspected as above.
Frozen production results, budgets, approvals and quality-cutover exemptions were
not edited. The cleanup does not close PROCESS-017 while aggregate qualification
is outstanding. Validation command timings are in the retained logs; no measured
parallel-productivity gain is claimed.

Performance measurement is inapplicable to test-only repairs: no runtime algorithm
or workload changed and no speed, RSS or allocation improvement is claimed. The
aggregate's existing live resource gates remain required when reachable.

This is not a full rewrite of generic frontend rejection tables, external-engine
campaigns or ignored execution gaps. Broad error-category checks outside the
listed repairs still need their focused diagnostic suites and future slice review.
Binding cleanup is covered by the existing independent corpus, not the renamed
false-guard unit witness alone. No external review, certification, hosted CI,
commit or push is claimed.
