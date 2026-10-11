# Approved prerequisites: September 30 results

## Current type-checking configuration successor

The owner approved this narrow extension after the research/tradeoff review.
CompilationLimits now includes existing TypeLimits; the shared check_modules
call receives it. The original seven defaults remain128/100000/1024/4096/128/
4096/65536. All old entrypoint signatures, syntax/resolution limits, accounting,
admission and source-owned output/context construction remain unchanged. The
public struct gains a field; exhaustive Rust struct literals must supply it
or use the existing Default update form. No new dependency, source syntax,
diagnostic code, automatic growth or production resource profile was added.

type-red-windows executes a literal42 control, then fails because the forwarding
stub wrongly accepts an operation budget one below39. Its source/tests are
type-red-pipeline.rs and type-red-tests.rs. The first type-green attempt also
fails: a patch-context mismatch left the forwarding hunk unapplied. Both failures
remain intact. Corrected type-green2 passes. Final tests measure the literal's
39 operations/55 response bytes on W32/W64 and reject each one-below allowance
before admission/input handling through all three configured paths.

Read-only review found no production defect and requested a discriminator for
allowances above the old ceiling. The added frozen-source test proves131072 is
forwarded: checking succeeds and reaches the unchanged semantic-provenance stop,
while65536 still reports T3007. It does not claim whole-program success. Historical
semantic/elaboration witnesses now bind the exact frozen json-green.anvl; newer
source's earlier frontend failure cannot erase these earlier-stage tests.

type-qualified-{configuration,source-output,target}-{windows,ubuntu} pass8+2+4
tests per host, with strict scoped lint. These are configuration/source-boundary
checks, not production/CLI qualification. Final source/test snapshots are
type-green-pipeline.rs and type-green-tests.rs. The real record application now
executes under explicit diagnostic allowances; its separate successes and retained
next-stage stops are in [the record report](../decoder-evidence/results.md).

## Historical stage-configuration successor

The owner's later "Ok do that" approved explicit existing stage limits, with
unchanged defaults/safeguards and deferred production tuning. CompilationLimits
groups the existing semantic, executable-elaboration and SSA-lowering types.
Three additive entrypoints share one compiler/source-owned adapter. All original
signatures and default values remain unchanged; frontend limits, runtime logical
accounting, admission and private output construction are untouched. No new
dependency, alternate compiler, automatic limit growth or CLI profile added.

TDD: stage-red-windows is an executed two-failure/three-pass run against forwarding
stubs. They ignore the new fields, incorrectly accepting a two-node allowance for
a three-node addition and still rejecting the whole kernel. Exact red source/test
copies are stage-red-pipeline.rs and stage-red-tests.rs. stage-green-windows then
passes all five tests; the final version adds all three invalid zero elaboration
field cases after read-only review. Both logical widths accept exact executable
node/SSA instruction boundaries and reject one below before admission/execution.
The literal expected arithmetic result is 42. Structural counts characterize
current lowering; they are not an independent proof of accounting totals.

The whole kernel measures 924 stored semantic nodes/provenance records, 1345
executable nodes, nine functions and 713 total SSA instructions on each width.
Its diagnostic semantic profile remains 1024 nodes/2048 provenance; only its
diagnostic executable cap increases from 1024 to 2048. All SSA limits remain at
their original defaults. Old APIs still reject at their original boundaries.
This is enough for this source and its test wrappers, not a production limit
recommendation. LOG-005 now explicitly tracks measured production-limit tuning.

Each host passes 19 focused tests: five compiler-limit, two source-output, four
target/admission and eight kernel tests. See [bound receipts](stage-successor.json):
22 successful envelopes bind the same 320 source/tool inputs, verified unchanged
after the final runs, plus each binary/runner fingerprint. Every kernel test ran
separately inside the unchanged 60-second/1MiB process bound. Windows and Ubuntu
strict Clippy passed for the library and all four test targets. No ignored
capacity probe was run. The [decoder results](../decoder-evidence/results.md)
detail the 296 literal cases and fault controls. Test elapsed times are not
application performance measurements. Read-only review found no concrete defect;
it prompted zero-limit test coverage and independently checked decoder counts.

Remaining: representative multi-unit decoder costs, complete ANVL JSON/duplicate
handling/filtering/grouping/rendering, real streaming I/O and LOG-005 qualification.
No full aggregate was rerun; reconcile affected receipts after coherent integration,
including M1F/P03 and broad A1. Historical receipts are not silently rehashed.
No LOG task, production profile, release or whole-goal completion is claimed.

## Historical semantic-only prerequisite checkpoint

The following records describe the earlier source and campaigns, before the
decoder expanded the kernel. Their numbers and failed aggregate remain history.

Both owner-approved changes are implemented and pass their focused checks.
LOG-003/004/005 and the whole-repository qualification are not complete.

## Compiler and scanner

One source pipeline now takes explicit finite SemanticLimits, including source
materialization and interface construction. Original APIs delegate with all old
defaults unchanged. The source-owned reference adapter still compiles original
bytes itself, owns the context through input/output admission and keeps output
construction private. No alternative compiler, fabricated graph, source feature
stripping, language semantics, runtime accounting or admission default changed.

The frozen diagnostic profile changes only max_nodes from 512 to 1024 and
max_provenance_records from 512 to 2048. The whole unchanged 8151-byte kernel
compiles at 663 stored nodes and 663 provenance records on both logical widths.
All three original API routes retain the original provenance-limit rejection.
This is diagnostic sufficiency, not a recommended stable capacity profile.

Each host passes 16 focused tests: four compilation-limit tests, two source-owned
output tests, four target/admission tests, and six kernel tests. Windows and
Ubuntu strict Clippy pass; workspace formatting and whitespace pass. Each kernel
test has its own unchanged 60-second/1MiB native-runner bound; builds are separate.
The two opt-in capacity probes were not executed in this batch.

The scanner executes 284 literal cases / 568 reference-and-SSA runs per host,
including W32/W64, offsets, invalid spans, all escapes, hex/surrogate boundaries,
truncation and deferred Unicode failure. Matrix test time was 26.23s on Windows
and 19.78s on Ubuntu, not application throughput. Two in-memory source faults
(accept pending high surrogate, accept invalid hex) complete execution and return
specified wrong fields while original-source controls return specified correct
fields. Setup failure cannot count as killing these mutants. Working source was
never mutated by these controls. Preflight's representative exact/one-below
runtime-budget replay still passes unchanged; no scanner/full-line resource or
peak-RSS qualification is inferred.

`red-windows` retains three behavioral failures against forwarding stubs that
ignore explicit limits. `green-windows` and `boundary-diagnosis-windows` retain
the failed first exact-boundary assumption: max_nodes also bounds dependency
traversal, so the two-node literal program needs three traversal units. Source
inspection established function/return/expression type charges; corrected tests
require exactly three nodes-budget units and two provenance units, rejecting
one below each. No compiler accounting was changed to satisfy the test.

Governing envelopes/input hashes: `final-v2-{windows,ubuntu}`, `output-final-*`,
`target-final-*` and the six named kernel-test envelopes. The runner inventories
source/tool inputs before execution and verifies unchanged files afterward.
These are local integrity records, not signed provenance or external review.
Read-only agent review found no concrete plumbing defect.

## M1F evidence reconciliation

The [current accounting record](../../independent-semantics-001/current-accounting.json)
binds 318 inputs, the pre-run snapshot and actual command/output logs. Eighteen
checker controls pass, including old replay with refreshed hashes and mixed
command/log records. Actual Windows/Ubuntu replay passes 14 Python and three
Rust tests per host; canonical summaries agree with frozen expectations.
Current accounting is 1724/1800 lines, preserving historical 1714 and all original
performance/corpus/mutation/certificate campaigns. The M1F checker passes.

## Remaining work

The aggregate ran once and exited 1 at `semantics/independent/operator-model.ps1:12`:
the independent fixture's operator-registry hash is stale. It passed the repaired
M1F checker, subsequent source assurance checks and `cargo test -p anvl-elaborate`.
The whole-workspace gate and downstream P03 checks were NOT reached. This is an
authority-binding guard failure, not an observed compiler result mismatch. Log:
`aggregate.log` (SHA-256 c5977c6e823da31ba4f90d5e096ab2496b53dd74fea4e9bbe695f6494b98c462).

Next reconcile the operator fixture/model against the approved authority change
with preserved history and independently anchored replay; do not just replace
its hash. Separate read-only P03 triage found 11 changed and two new live inputs
(98 required versus 96 recorded), with all ten frozen pins unchanged. Its existing
two-host capture/validator supports later requalification, but that is not the
current first failure and was not run or rebound by this batch.

Operator diagnosis: approved Decision 0048 changes a shift count from exact
`usize` to any integer primitive and clarifies checking invalid counts before
narrowing. The model already supports that constraint. Its primitive typing
matrix must become 449 accepted / 5437 rejected of 5886 (previously 229 / 5657):
two shifts times 11 left types times ten additional count types = 220 additions.
Existing ten fixed cases are unchanged. The August 15 experiment pins original
fixtures/expectations; preserve them and add current successors with independently
specified mixed-count/invalid-noninteger cases before replay. Reuse the existing
model and focused Rust operator-typing tests on both hosts. This proves typing,
not negative-count execution. No new semantic decision is needed; no operator
repair or fresh replay was performed in this approval batch.

Continue source-written decoding/JSON, duplicate-key handling, filtering,
aggregation and rendering, followed by LOG-004 I/O and LOG-005 qualification.
Supported resource profiles, actual memory measurements, full-line/application
capacity and broad current evidence remain open. No commit, push or release.
