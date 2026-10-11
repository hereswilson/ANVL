# PROCESS-017: test oracle and vacuity audit

2026-09-25. Scoped cleanup implemented and verified; integration qualification
remains open. No full-repository absence-of-defects claim.

For the subsequent 2026-09-26 whole Rust-suite review and focused repairs, see
the [audit follow-through](follow-through.md). The results below retain this
earlier risk-selected checkpoint and are not silently restated as current runs.

## Current checklist

- [x] Search Rust/Python test assertions and selected PowerShell gates; inspect
  high-risk generated expectations, repeated execution, mutation inventories,
  source application tests and qualification checks.
- [x] Strengthen confirmed findings while retaining useful differential,
  determinism, round-trip and table-integration checks.
- [x] Demonstrate disappearing mutation controls are caught after cleanup.
- [x] TDD the existing receipt gate's oracle/fault-evidence requirement.
- [x] Affected Windows/Ubuntu checks, documentation review and aggregate outcome.
- [ ] Full integration qualification: existing P03 current-input inventory is
  stale for `crates/anvl-runtime/src/lib.rs` from the earlier read optimization.

Scope: source search across `crates`, `tools`, `experiments`, `semantics`, excluding
generated build outputs and the unrelated PDF. Manual review is risk-selected,
not every assertion in this repository. No external research is needed to establish
these local failure modes. Existing operator authority, mechanization registration
and TDD decision are the contract sources; no new semantic choice is being made.

## Confirmed findings and cleanup

| Location | Blind spot | Change |
| --- | --- | --- |
| `experiments/mechanized-assurance-001/test_probe.py` mutation inventory | Expected names came from `PROBE.MUTANTS`; empty, missing and duplicate inventories all passed the focused test. | Bind to the separately frozen preregistration, require eight unique entries, exact reported list and hand-counted per-mutant counts. |
| `crates/anvl-type/tests/operator_typing.rs` direct metadata examples | Repeated generated-table expectations already used by implementation and table-integration tests. | Replace with 15 explicit contract cases covering all 11 operator groups and signed/unsigned/float failure distinctions; check result, evaluation, failures, const eligibility and diagnostics. |
| `crates/anvl-runtime/tests/limits_and_metamorphics.rs` larger-limit invariant | Two identically wrong/incomplete outcomes could agree. | Require successful `true`, no host events and full semantic-observation equality, retaining transition comparison. |
| `crates/anvl-service/tests/protocol_service.rs` transcript determinism | Equal empty/error transcripts could satisfy the comparison; repeated context construction supplied no success anchor. | Require two responses, correct request IDs, successful parse and exact snapshot binding, while retaining byte determinism. |
| `crates/anvl-elaborate/tests/log003_kernel.rs` default-budget diagnostic work | 19 cases x two widths ran an extra expensive path that only printed either success or failure. | Remove those 38 unasserted executions; retain 19 hand-calculated cases on both engines/widths under explicitly diagnostic limits. Historical default-budget evidence remains unchanged. |

These are not all literal `assert(x == x)` tautologies. They include circular
oracles, vacuous comparisons and non-discriminating diagnostic work. The old
aggregate mechanization gate independently compared the inventory to frozen
results and would catch inventory drift; the focused unittest was the weak link.

Retained after review: lexer registered-spelling checks verify table consumption;
direct spellings and conformance provide separate anchors. Generated operator
matrices remain useful integration coverage. Formatter clean/incremental
comparisons check a meaningful metamorphic relation. Source/reference/SSA/Wasm
agreement checks are valuable but cannot prove a shared frontend correct.
The existing indexed-read tests pair accounting comparisons with frozen
pre-optimization literal counters and independently expected semantic results.
The small probe's replay comparison is intentionally a determinism property,
not evidence that its model correctly implements the entire language.

## Verification and prevention

- `receipt-red.log`: same Python command later run green; nine rejection
  assertions failed for the intended behavior, not missing code/imports.
- `receipt-green.log`: all seven receipt tests pass. Qualified slices now need
  `test_oracle.basis`, `failure_mode` and a successful, hash-bound `control` record.
  Existing aggregate integration already invokes this checker; no new framework.
  Pending records and immutable historical receipts are not rewritten.
- `faults-before.log` / `faults-after.log`: the actual probe unittest accepted
  all three in-memory inventory faults before cleanup and rejects all three now.
  A normal positive control must pass; import/setup errors do not count as kills.
- `rust-windows.log` and `ubuntu.log`: 54 affected Rust tests pass per host,
  three intentionally ignored. Seven receipt and three probe tests also pass
  per host, with three inventory-fault controls separately checked. These runs
  precede only a nonbehavioral local type-alias Clippy cleanup.
- `clippy.log` retains the type-complexity failure; `clippy-green.log` passes.
- `final-windows.log` / `final-ubuntu.log`: the final operator test file passes
  after the type-alias cleanup. Receipt tests also pass with Python `-O` on both
  hosts (Windows output in `receipt-optimized.log`); enforcement does not rely on
  Python's removable `assert` statements.
- Performance: compiler/runtime code and workloads are unchanged. No language
  speed/RSS claim or new benchmark is appropriate; 38 removed executions are
  a count of unnecessary test work, not a measured speedup.
- Security/supply chain: no dependencies/network/authority changes. Faults are
  in-memory; no frozen records or production code are mutated. Existing dirty
  changes were preserved. No commit or push.

The contribution rules require oracle provenance, realistic failure modes,
nonempty coverage, meaningful rejection reasons and fault controls per changed
behavior/trust boundary. A reviewer must inspect their substance. The receipt
gate enforces presence and integrity, not semantic truth; no heuristic scanner
can guarantee that future tests never become tautological.

## Final integration outcome

`pwsh -NoProfile -File scripts/check.ps1` exited **1**. Retained output:
`aggregate.log`, SHA-256
`2e67ac294b382cd4da36fd22f7871f69dd3fed030a1697cbb9a1da225813210b`.
The workspace Rust suites, affected mechanization checks and conformance checks
passed before `experiments/native-backend-001/test-p03-current.py` rejected
`missing or changed current input inventory`. Direct inspection of the record's
bound inputs found the earlier change to `crates/anvl-runtime/src/lib.rs`; no
production compiler file was edited in this audit. This reproduces the already
recorded LOG-003 integration blocker. Later aggregate stages were not reached.
The receipt-policy tests and live metadata/closure checks were run separately.

Task/evidence schemas, methodology enforcement, task closure, current/pending
receipt policy and `git diff --check` pass. The design review records 136 local
references, 47 decisions and 82 task states. Historical records, authority and
quality cutover remain unchanged; no hash refresh waives the P03 failure.

PROCESS-017 remains in progress until current integration qualification is
available. Its scoped code/test cleanup is done; integration requalification,
not another approval of source semantics, is the remaining dependency. No full
Ubuntu aggregate, hosted CI, universal test-quality proof or independent external
review is claimed by this pass.
