# Process and feature qualification goal

Delivery sequencing now follows the developer-alpha methodology in the existing
[application plan](../log-cli-001/plan.md), added 2026-09-09. This checklist remains
the current prerequisite work package (A1); it is not replaced by a parallel
tracker. A0 v1 scope/workload freeze is recorded: 12 required rows and two CLIs.
This package supplies A1 prerequisites. Its original LOG-002 implementation scope
does not expand merely because the application plan describes later checkpoints.

## Current qualification follow-up — 2026-09-25

Developer-alpha execution resumed 2026-09-29. The first bounded batch closes
LR17's already-checked unit-return source gap without new semantics or runtime
operations. Tests precede implementation in `authority_clarifications.rs`:
omitted/explicit unit signatures, empty/statement/conditional bodies, ordered
inout updates and panic stopping, plus existing T3001 nonunit rejection. Literal
Unit/42/21/panic expectations run through admitted reference and SSA on logical
W32/W64; Windows and WSL checks follow the coherent change. Only the unit-return
ignore is removed. Indexed-inout preparation remains a separate runtime/place
scope question; the indexed-write approval explicitly excluded that operation.
Default-budget, full-line and whole-alpha qualification remain open. The
[2026-09-29 source checkpoint](../log-cli-001/alpha-checkpoint.json) records the
actual red/green and wrong-update control: the unit slice now passes on Windows
and Ubuntu. This does not qualify indexed inout or the entire A1 package.

The implementation reached the bounded A1 checkpoint below on September 12.
Later LOG-003/runtime changes reopened its input-bound qualification:
[PROCESS-015](../../evidence/quality/PROCESS-015.json),
[PROCESS-016](../../evidence/quality/PROCESS-016.json) and
[LOG-002](../../evidence/quality/LOG-002.json) are pending, not currently qualified.
Original receipts are retained in `../log-cli-001/a1-history/`.

The [application plan](../log-cli-001/plan.md) owns current scheduling. Its LOG-003
work is in progress under that task's scope; this old stop boundary does not mean
the application work has not begun. Requalification must review changed consumers
and the outstanding native P03 calls/inout input-freshness failure, then run the
required gates. The [latest source checkpoint](../log-cli-001/alpha-checkpoint.json)
records the current first aggregate stop at the historical Core SSA production
binding, before P03 is reached; the [read-copy outcome](../log-cli-001/index-read-results.md)
retains the earlier P03 failure.
No failed runtime behavior or new full-gate pass is inferred from stale receipts.

Historical 2026-09-26 source-consumer follow-through: PROCESS-018's
[focused probes](../process-018/audit-closeout.md) found the current source slice
rejects unit-return signatures and indexed `inout` places before execution.
Checked-unit signatures and three admitted call-phase cases pass, but do not
qualify those missing routes. Retain the two ignored expected-success probes in
`crates/anvl-elaborate/tests/authority_clarifications.rs`; explicit `-- --ignored`
reproduces the current failures. This package owns their implementation/review
before either capability is advertised: resolve the governing wording, use the
retained failures for TDD, remove ignores and requalify affected consumers.
These are source-subset limits, not demonstrated runtime rollback defects or
evidence that the historical bounded A1 receipt was false. No repair or waiver
is recorded in this historical follow-through. The unit-return half is superseded
by the September 29 implementation above; only the indexed-inout probe remains
ignored. Do not run all ignored tests as if they were one qualification suite.

## Recorded A1 completion checkpoint — 2026-09-12

At this checkpoint, A1's full aggregate and affected Windows/Ubuntu qualification
passed, and its input-bound receipts closed PROCESS-015/016 and LOG-002. The table
records that dated result, not current qualification or a second backlog.
Governing scope remains Decision 0047 and its immutable adopted proposals and
unchanged task acceptance criteria.

| Package | Status at the 2026-09-12 checkpoint | Exit evidence |
| --- | --- | --- |
| Output boundary | Qualified | Whole-vector structural checks, consuming recovery/reuse, admitted SSA/source adapters, actual outcomes/events and reservation failures; bounded move/clone measurements |
| Shared executable admission | Qualified for the accepted operation families | Signatures, constructors, projections, calls, unreachable operations and complete inputs; both logical widths; explicit raw-reference limits retained |
| Current consumers | Qualified within the classifications below | CLI/change/MCP paths, current unscored pilots, Wasm and Component checks; exact budgets and phase-specific failures; no retry |
| Identity and resource coverage | Qualified | Independent v2 vectors and schema roles, historical v1 preservation, stale/generic/target/shape controls and deterministic shared charging |
| Stable qualification | Complete repository aggregate passes | Final current P03/host/layout qualification, workspace tests/lint, unchanged allocation ceilings and production reservation controls |
| Receipts and process closure | PROCESS-015/016 complete | Fresh reviewed source/data inventories and retained real red/green; automated output/dependency/receipt checks; local CI retention controls only |
| LOG-002 capabilities | Complete; stop before LOG-003 | Combined real source/reference/SSA witnesses and negatives for required control/data/text operations; current acceptance review and receipt |

[Final results](results.json) record the precise logs, scope and limitations.
A change to receipt inputs reopens qualification; no historical measurement,
scored campaign or alpha acceptance row is silently promoted.
Execution order is dependency-driven, not table order: consumer and coverage
reviews proceed alongside the approved output implementation. Inventory LOG-002 needs
before final qualification so new required code does not immediately stale it.
One integration owner writes shared code; bounded read-only reviews may run in
parallel. Every implementation package names its full live-consumer set and exact
exit tests before editing. Apply CONTRIBUTING.md's tiered validation cadence.

Accepted proposal section 3 explicitly permits context-free primitive-only
linking. Classify actual nominal reachability before demanding a marker migration;
absence of an admitted marker alone is not proof of a defect. Conversely, an
exemption needs coverage proving nominal operations cannot enter, including
unreachable instructions. Preserve frozen scored runners; unscored requalification
does not authorize replacement scores or production defaults.

At each stable checkpoint record requirements closed/reopened, critical path,
approval needs, validation durations actually observed and avoidable reruns. The
initial efficiency review measured no speedup; it identified conflicting aggregate
cadence and a historical-log/current-backlog mix. Existing checks still enforce
TDD, receipt freshness and task closure; scheduling is a review obligation.

## Historical checkpoints

### Final requirement-to-test reconciliation — 2026-09-12

Mapping reviewed against the immutable adopted nominal proposal sections 1–5 and
the adopted output review, not inferred from test counts. This identifies bounded
evidence; final aggregate/receipts still control closure. Paths abbreviated below
are under `crates/`.

| Required boundary | Executable evidence |
| --- | --- |
| v2 transcript and exact prelude identity | `anvl-semantic/src/identity_vectors.rs`: `complete_v2_components_match_independent_framing`, `source_prelude_identities_match_independent_transcripts`; independent framing, not the production encoder as its own oracle |
| Shapes, generics, recursion and trivia | `anvl-semantic/tests/semantic_graph.rs` shape/enum/generic and recursive/permutation controls; `anvl-elaborate/tests/nominal_identity.rs` transitive shape-change controls |
| Snapshot, target and old-domain rejection | Semantic `materialization_rejects_checked_facts_from_a_different_source_snapshot_or_target`, `checked_context_binds_function_types_to_exact_current_subjects`; elaborate source-elaboration stale/wrong-target controls; SSA `direct_verification_rejects_historical_definition_subjects` |
| No context attachment escape | Nominal identity tests `relinking_checked_functions_cannot_strip_or_replace_their_context`, `raw_ssa_cannot_claim_a_checked_function_identity_by_attaching_its_context`; source adapter owns compilation |
| Complete typed inputs and builtin identities | Nominal identity `typed_machine_input_is_shared_by_both_interpreters_and_rejects_before_transcripts`, nested generic/variant/box controls, exact builtin allocation subjects and old-domain rejection |
| SSA construction/projection/pattern/call | Nominal identity tests cover exact record/generic construction, field and variant/pattern paths and true-edge conditions, signatures, inout call modes/types/effects, ownership forgeries and aggregate operations |
| Allocation and indexed operations | `allocation_admission_checks_all_six_operation_type_relationships`; nominal array index/update and usize-width controls; admitted Copy-record replacement tests |
| Unreachable operations | SSA admission scans every block/instruction; raw verification rejects unreachable blocks via `anvl-ssa/tests/core_ssa.rs::rejects_unreachable_blocks_and_non_dominating_uses` before any admitted execution |
| Deterministic resource order and bounds | Semantic private `admission_counter_overflow_precedes_depth_and_node_limits`; graph `admission_substitution_charges_before_expanding_generic_arguments`, `closed_type_comparison_checks_metadata_and_stops_at_the_first_failure`, `closed_nominal_type_admission_is_exact_and_budgeted`; nominal recursive finite-payload/repeated-visit/exact-limit tests |
| Output ownership, complete identity and provenance separation | `anvl-elaborate/tests/output_boundary.rs`, `output_identity.rs`, `source_output.rs`: consuming recovery/reuse, phantom/stale rejection, whole-vector failure retention and admitted SSA/source adapters |
| Output outcomes and recoverable failure | Production matrix now covers all **32 representable header combinations per width (64 total)**, not the isolated model's extra returned-flag states. `output_abort.rs` executes clone/concat success and denial; `measure_output_boundary.rs` injects actual reservation failures on both widths/hosts |
| Current consumers and migration | Consumer table below; current producer budgets, Component artifacts, real Wasm engines and layout requalification. Frozen historical oracle runners retain exact hashes; current compiler pilots are separate and unscored |

The matrix expansion is post-implementation validation, not a fabricated red.
The actual allocation fixture did expose a lowering defect and has retained
red/green evidence. No new general reference graph verifier, source allocation
syntax, ABI, OOM recovery guarantee, external certification or LOG-003 work is
implied. Repeated aggregate attempts found stale evidence and a host-test race;
finish requirement mapping before the aggregate in future batches to avoid that
avoidable rerun cost. No controlled end-to-end speedup percentage was measured.

### Consumer and capability scope reconciliation — 2026-09-12

This records the inspected boundary, not final qualification or a new exemption.
The immutable nominal proposal section 3 requires complete checked SSA linking
(including unreachable operations) and shared typed input/reuse boundaries. It
does not specify a separate general verifier for arbitrary reference graphs.
Raw reference construction/evaluation remains a low-level, untrusted oracle API:
attaching a checked context or validating an observation does not authenticate
its operation graph, source origin or external effects. The source-owned adapter
compiles its own source; the admitted SSA adapter additionally requires private
program admission. Neither accepts a caller-built observation as origin evidence.
No raw nominal fixture may bypass the checked SSA obligations on this basis.

| Current surface | Classification and evidence | Remaining gate |
| --- | --- | --- |
| Source CLI | Owns checked source compilation, typed input and shared output validation; `crates/anvl-elaborate/tests/cli.rs` checks distinct late exhaustion and no result publication | Final cross-platform/aggregate |
| Source reference adapter | Owns fresh compilation and captures the entry binding; `crates/anvl-elaborate/tests/source_output.rs` | Final cross-platform/aggregate; not a general arbitrary-graph verifier |
| Admitted change evaluator / MCP | Shared caller budget; post-execution evidence retained separately from candidate rejection; `crates/anvl-change/tests/verified_change.rs` and current service tests | Final cross-platform/aggregate |
| Legacy change evaluator | Explicitly bounded constant-expression, zero-argument u8 path; `compile_program`/expression lowering cannot admit nominal operations | Retain narrow scope, not a general nominal exemption |
| Wasm observation CLI | Owns checked source execution and validates reference/SSA outputs; serialized artifact agreement is separate from provenance | Current producer/engine and artifact gates |
| Core Wasm emitter | Primitive-only profile rejects runtime nominal metadata and scans every block parameter/instruction result, including unreachable blocks (`crates/anvl-wasm/src/lib.rs`) | Current rejection/engine gates; no nominal backend support claim |
| Frozen scored/historical runners | Historical identity and measurements remain historical; current successor runners qualify current bindings | Unscored requalification, never silent score/hash replacement |

LOG-002's capability acceptance maps to existing executable witnesses rather than
requiring the LOG-003 application early:

| Required capability | Source witnesses / negative controls |
| --- | --- |
| Loops and mutation | `source_while.rs`, `inout.rs`: zero/nested loops, committed state, panic, aliases and read-only rejection |
| Records/arrays and combined parsing operations | `log002_batch.rs`, `log002_remaining.rs`: byte scan, record calls, indexed/whole-record replacement, group-key storage and malformed/read-only controls |
| Required scalar/text operations | `source_unsigned.rs`, `source_records_text.rs`, `log002_remaining.rs`: checked arithmetic, bounded byte/wide conversion and decimal storage, UTF-8 literals, explicit text moves and ownership negatives |

These tests live in `crates/anvl-elaborate/tests/`. They are capability evidence,
not an implemented JSONL parser, streaming host, general dynamic-text library or
qualified alpha. Direct record-field mutation and unsupported aggregate ownership
remain explicit negatives. No scope expansion or task completion is recorded.

### Shared structural output validation — 2026-09-10

The runtime now reuses borrowed payload validation for complete observations,
returns original evidence on failure, keeps coherent stopped results untyped,
and packages complete values in non-Clone wrappers. Original storage slots are
retained privately so consuming raw reconstruction performs field moves without
a replacement allocation. This is explicitly structural validation, not engine
origin authentication. The existing cloning API remains unchanged.

Fail-first and affected Windows/Ubuntu results are recorded in results.json.
Next: admitted-engine binding and consuming reuse, then output-specific identity,
event and allocation failure controls and final measurements/consumer qualification.
R09/A1 are not complete. Existing batch-002 and full qualification gaps remain.

### Typed-output acceptance and first prerequisite — 2026-09-09

Owner approval is recorded in Decision 0047 and owner-approval-0047-output.json,
binding both immutable proposal/review hashes. Observation's consuming semantic
conversion now transfers existing fields; the old cloning API is unchanged.
Missing-API and actual clone-address regression failures were retained before
the move-only implementation passed two runtime library tests on each host.
See results.json. Next: shared whole-vector borrowed validation and typed envelope,
then bound reference/SSA adapters, consumer migration and complete qualification.
This prerequisite does not finish the output boundary or the wider goal.

### Typed-output approval preparation — 2026-09-08

The [source-backed approval review](typed-output-boundary-review.md) supplements
the unchanged original output proposal with precise ownership, recorded-event,
coherence and recoverable-allocation limits. A standalone std-only model tests
the proposed mechanics; it is not production admission or authentic execution
evidence. Owner approval remains required for the proposal plus clarifications.
Batch-002 and full qualification remain open; no implementation authority or
completion receipt is implied by this preparation.

### Batch-first trial 002 — 2026-09-08, in progress

Owner authorized the next batch and requested an explanation of the separate
typed-output policy; this is NOT approval of that policy. It remains proposed.
Two independent lanes reproduced: inferred-safe arithmetic incorrectly lowers
as a panic-capable SSA operation despite the checker's exact constant proof; and
whole Copy-record array replacement encounters the old scalar-only ArrayUpdate
verification filter. Numeric byte/wide conversion and decimal-byte storage already
pass the bounded source probe. Direct record field writes remain explicitly outside
the accepted indexed-write extension; whole-record replacement can meet the parser
storage requirement without adding field-write semantics.

Current relay source invocations omitted admission budgets and classified all four
existing positive/negative fixtures false. After explicit fixture budgets, expected
true/false/false/true classifications pass; persisted pilot-relay.tests.ps1 repeats
that check. Initial red is retained in the tool transcript (terminating exception
prevented the intended red log from being written); no file-backed red claimed.
Successful log: target/process-016/batch-002-relay-green.log. No scored result or
frozen launcher binding changed. SSA changes are serialized between writers;
the second lane prepares its exact test/diagnosis while the first owns that file.
Full second-batch integration, performance and closure remain pending.

### Batch-first trial 001 — 2026-09-08, scoped checkpoint passed

Outcome: all six pilot cells now have scoped evidence. Four MCP tests and four
combined source tests pass; affected elaborate/SSA/change/service regression is
235 passed, three explicitly ignored on each Windows/Ubuntu host. Strict lint,
format and diff checks pass. Original combined source was not simplified to pass.
Fixes cover explicit shared MCP admission/error propagation, bounded Copy-record
source support, mixed field/index chains and affine short-circuit transfers.
Verifier unchanged. Runtime performance and full aggregate remain unqualified.
The 826-second measured window ends 05:52:41 UTC and excludes final documentation;
no controlled speedup claim. Wrong historical-harness selection caused avoidable
rework; changes moved to the existing current-protocol successor and original
restored. Inferred-effect arithmetic rejection and remaining consumers are open
findings, not hidden by the passing explicit-effect fixture. Next batch should
close these against the full checklist, not replay this green batch unchanged.

Owner requested execution of the tests-first batch strategy. This trial is the
first checkpoint of the full Decision 0047 + LOG-002 campaign, not a replacement
completion boundary. No new runtime-output policy or LOG-003 application approved.
Measurement starts at 05:38:55 UTC after lane dispatch; setup before that is not
timed. Compare requirements resolved, defects/invalid tests discovered, commands
and elapsed wall time; there is no controlled sequential baseline or speedup claim.

| Acceptance cell | Governing behavior / expected evidence | Assigned lane |
| --- | --- | --- |
| B1 | Benchmark launch requires positive explicit admission fuel, rejects missing/malformed values before file reads; no default | MCP writer, one binary file |
| B2 | Real exhausted fuel is an error, not an incorrect-candidate result; sufficient fuel accepts the known answer, wrong answer remains rejected | MCP writer, regression first |
| B3 | Proposal/validation and repeated hidden-test calls share session fuel; no phase reset | MCP writer, bounded exact/shared controls |
| B4 | Combined byte scanning, while, integer counters, indexed mutation and record access execute through both engines/widths | Source-test writer, new combined witness only |
| B5 | Corresponding malformed source, overflow, bounds and read-only violations retain contract behavior | Source-test writer, hand-written expectations |
| B6 | Integrator reviews combined diff, runs scoped tests/platform checks and strict lint; classifies remaining launcher/frozen-consumer work | Integrator, no scored trial or frozen hash refresh |

Tests must run before changing the behavior they govern. Initially green coverage
is validation evidence, not fabricated TDD. Classify every red as implementation
defect, missing accepted behavior, invalid test or unresolved authority. Only the
first two authorize implementation here; retain original failures. Shared compiler
changes remain with the integrator after classification, avoiding overlapping edits.

Existing identity/variant suites remain regression coverage, not duplicated cases:
`identity_vectors.rs`, `nominal_identity.rs`, `variant_payloads.rs` and the source
array/record/text/while/unsigned suites. Full operation/resource requirement mapping,
pending output policy and final gates remain in the current checklist above.
No benchmark speed measurements run concurrently with agent builds. A green pilot
does not close PROCESS-015/016 or LOG-002.

Unscored change-oracle checkpoint, 2026-09-07: both native Windows and Ubuntu
pilots pass 65 frozen gold source changes and reject 195 seeded mutations using
explicit admission budgets. Corrected the pilot executable path from the obsolete
`anvl` name to the Cargo-declared `anvl-change`; the separate source compiler must
not serve as the hidden change oracle. Windows temporary cleanup now checks the
resolved parent and generated directory name before deletion. This path repair
was based on manifest inspection, not a claimed red-to-green test.
The scored runner is bound to its historical binary hash/path, so the prior
budget-argument edit there was withdrawn instead of silently changing its frozen
protocol. A new scored qualification needs explicit replacement bindings and a
fresh campaign; these unscored passes are not model usability results. Historical
campaigns remain unchanged. MCP's direct hidden evaluation still uses legacy
change APIs; its service-backed patch methods are separate paths to audit.

Change CLI checkpoint, 2026-09-07: executing stages now require the explicit
prefix `change propose|validate|replay --admission-budget NODES,INSTANTIATIONS,DEPTH`
before their existing operands. All three positive decimal limits are mandatory;
there is no production default. This is separate from the existing validation
work-budget operand. Non-executing stages retain their existing interfaces.
Missing, malformed and exhausted budgets fail without stdout or changing stage
files. The expanded full-stage test failed before implementation; all 12 change
tests pass on Windows and Ubuntu, and strict lint passes. Existing usability
CLI harness invocations now supply explicit fixture limits (100000,10000,128);
those edited harnesses have not yet been rerun. MCP/direct legacy callers remain
open, as do the separate typed-output decision and final qualification gates.

Admitted validation/replay checkpoint, 2026-09-07: added explicit-budget
validate_with_admission and replay_with_admission over shared stage logic.
Validation uses the same evaluator/budget for base and candidate; replay shares
it across revalidation and final candidate evaluation. Real exhaustion propagates
as admission failure rather than a receipt or ReplayMismatch. Success preserves
legacy validation bytes. Fixture validation minimum is 65 nodes on both hosts;
65 cannot complete replay, demonstrating no hidden per-phase reset. Failed replay
leaves an already-applied fixture output unchanged. Stubs ignoring budgets were
red first; 12 change tests now pass on Windows/Ubuntu and strict lint passes.
CLI/MCP and legacy API consumers remain to be migrated; no wire schema/default
change and no full change-service closure claim.

Admitted proposal API checkpoint, 2026-09-07: added propose_with_admission with
explicit caller budget and shared proposal construction. Its restricted-source
evaluator lowers/checks SSA using the existing vertical limits, admits the program
and typed empty input with one budget, and compares admitted reference/SSA full
observations before publishing a proposal. Existing proposal bytes match with
sufficient fuel; tiny and already-exhausted fuel return distinct admission errors
without a proposal. Stub ignoring fuel was red before implementation. Eleven
change tests pass on Windows/Ubuntu; strict lint passes. Promoted existing local
SSA dependency from dev-only to normal; no external dependency added. Legacy
propose and production validate/replay/CLI/MCP still use old execution and must
be migrated; do not treat the new API as completed consumer migration. Remaining
work includes real base/candidate/replay shared-fuel tests and resource measurement.

Change-service error-path checkpoint, 2026-09-07: added distinct in-memory
ChangeError::Admission and a shared source_or_rejection classifier used by
proposal, validation base/candidate and replay. Only RejectedValidation becomes
an ordinary source/evaluation rejection; other errors propagate unchanged.
Preserved current source and runtime rejection behavior. Six injected admission
variants pass classification tests; restoring old error swallowing causes the
test to fail, then restored strict propagation passes. Ten change tests pass on
Windows/Ubuntu, strict lint passes. This is error-path preparation: production
compile_source still uses raw input and does not yet produce admission failures.
Next thread explicit caller budget through API/CLI/benchmark service, validate
the executable before running, and exercise real exhaustion through each stage.

Change-service context checkpoint, 2026-09-07: traced the production source path
and found compile_program discards the checked context when constructing its
restricted arithmetic graph. New failing test demonstrated missing context.
Pass the retained checker context to the existing graph builder; typed empty
input now admits, raw/admitted full observations agree and another source
snapshot rejects input reuse. Existing restricted grammar unchanged. Nine tests
pass on Windows/Ubuntu, strict lint passes. Production compile_source still uses
raw execution; remaining migration must thread explicit admission budgets and
distinct errors through propose/validate/replay. In particular, current .ok(),
is_err(), candidate_rejected and ReplayMismatch mappings must not treat admission
exhaustion as evidence of invalid source or a repair precondition. No new wire
receipt encoding, numeric default or completed source-graph admission is implied.

Pinned emitter gate checkpoint, 2026-09-07: existing full emitter gate passes
against pinned Windows Wasmtime and Linux Wasmtime through WSL. Migrated engine.rs
original and metamorphic source fixtures to explicit-budget checked compilation,
typed empty input and admitted interpreter entry points, then repeated both gates.
All 102 source cases preserve full observations; all 327680 V8 arithmetic checks,
two lossy-alternative controls, 49 portable-contract cases and four producer-budget
controls pass. Actual artifact bindings/determinism/overwrite/forged-observation
checks pass; strict lint passes. No production semantics changed. Linux mode
executes Windows-emitted bytes with a Linux runtime, not independent Linux
compilation or another ISA. Other emitter/raw fixture APIs and consumer migration,
operation/output/resource validation, performance and final receipt closure remain
open; these gates do not close the full goal.

Current-authority cross-host checkpoint, 2026-09-07: rebuilt Ubuntu release
producer after binding regeneration. Current-authority Core and Component bundle
checks pass, including exact budgets/bindings, repeat determinism, changed-budget
payload invariance, exhaustion/no-output, create-only rejection and nested
component admission. Pinned Linux wasm-tools independently confirms bound WIT.
Seven stable roles (payload, semantic_graph, core_ssa, interface, target, profile,
compiler_configuration) match Windows byte-for-byte for both projections.
Affected spec/semantic/elaborate/wasm regressions pass 184 tests with two expected
separate-gate skips on each host. Added a Cargo semantic test that hashes included
spec-graph bytes and compares the compiled authority constant; passes both hosts,
strict lint passes. This prevents stale compiled graph bindings silently passing
the semantic test suite, without replacing full bindgen verification. Remaining
engine/performance gates and consumer/output/resource/receipt closure stay open.

Release artifact authority correction, 2026-09-07: real Windows/Ubuntu release
bundles initially passed internal budget/binding checks, but the existing Windows
component harness rejected stale authority. Generated Rust bindings still embedded
3e383761... while verified spec/spec-graph.json is 26cf9568.... bindgen -Verify
independently failed. Ran the existing generator (no authority change), then
bindgen -Verify passed with generated file SHA 42f8885f021083baaefc2ca1ba5bd0e4a6fba48f554694dcb232ebe941961942.
Strengthened the new Python checker to require current graph/configuration hashes.
Rebuilt Windows release producer: fresh Core/Component bundles pass exact captured
budget/binding checks, same-input determinism, changed-budget unchanged payload,
exhaustion/no-output and create-only checks. Existing 17-role component harness
passes metadata/nested admission/WIT checks and all four mutation controls.
Earlier internally consistent bundles remain historical/stale, not current
qualification. Next: rebuild Ubuntu with corrected bindings and repeat current
checks, then broader regressions. No complete consumer/gate/receipt claim.

WebAssembly CLI migration, 2026-09-07: source build/component/observe now require
explicit positive admission budgets after their existing positional operands.
Compilation uses shared checked admission; observe uses typed empty input and
both admitted interpreter entry points with the remaining budget. Artifact-only
admit-component remains unchanged. Requested limits enter the private compiler
configuration blob, not a new wire observation. Current example commands and
producer harness invocations updated; historical results untouched. New test
was red before implementation and now passes Windows/Ubuntu; strict lint passes.
It proves missing/zero/exhausted budgets reject without output directories or
stdout, and valid observe agrees. It does NOT qualify successful release bundles:
debug producer exceeds the existing 8 MiB capture cap. Release bundle generation,
configuration bindings, modified harness execution and packaged cross-platform
producer migration remain next; public emitter/raw fixture APIs remain open.

CLI production migration, 2026-09-07: `anvl check/run` now requires explicit
`--admission-budget NODES,INSTANTIATIONS,DEPTH` after the source path. All positive;
no implicit default or legacy fallback. Shared compile_source_with_admission,
ValidatedValue scalar construction, MachineInput::from_typed and both admitted
interpreter entry points replace raw calls. One budget spans these phases.
Existing scalar parsing, inout rejection, observation comparison and rendering
remain; this does not implement pending typed-output semantics. README/example
commands and current source harness migrated; historical results untouched.
Tests were red first (three failures); five CLI tests now pass on Windows/Ubuntu,
strict lint passes and both Python source harness tests pass on Windows. Validator
run minimum is 283 nodes on both hosts at explicit 10000 instantiations/depth 128:
282 fits compilation but rejects input admission without output. These numbers
are fixture evidence, not defaults. Other production consumers, complete graph/
operation admission, output approval and final qualification remain open.

Source-driven prelude vectors, 2026-09-07: a real parsed/resolved/checked source
references all four accepted built-ins. Independent expected framing now covers
their symbol scheme, generic parameter types, Option/Result/AllocError ordered
variants, opaque Box shape, root node and complete v2 component/definition
transcripts at W32/W64. Expected content does not read generated prelude shapes
or production encoders. Current authority hashes are explicit framing inputs.
Initial fixture authority was rejected as InvalidContext; corrected the fixture,
not production validation. All 34 semantic tests pass on Windows and Ubuntu;
strict lint passes. This qualifies built-in transcripts, not all user-defined
source shapes or complete consumer/output/resource/gate closure.

Dependency-order qualification, 2026-09-07: extended independent outer framing
with a fourth definition referencing itself and three external subjects spanning
two components. Its encoded-byte reference order demonstrably differs from symbol
order; duplicate/reverse-added dependencies still produce the canonical set.
Temporarily omitting production dependency sorting makes the vector fail with a
digest mismatch (exit 101); restored the sort immediately. All 33 semantic-crate
tests pass on Windows and Ubuntu and strict lint passes. No production behavior
change remains from this probe. Built-in and end-to-end source transcript vectors,
consumer migration and final qualification are still open; output policy remains
pending owner approval.

Outer identity-vector checkpoint, 2026-09-07: independent test-only framing now
checks full component and definition digests for self recursion, mutual recursion
and one external component dependency. The fixed root digest/signature are hashing
fixtures, not end-to-end checked source programs. Windows and Ubuntu scoped tests
pass (one test each); strict semantic-crate lint passes. Corrected test-only SHA
hex formatting after a compile failure; this is not behavioral TDD red evidence.
Multiple external-reference ordering, built-in/source vectors and final gate
qualification remain open. Variant payload approval remains recorded; it does
not approve the separate pending typed-output policy.

Ubuntu workspace regression checkpoint, 2026-09-07: the original long-running
workspace command completed without restart, 527 passed and eight configured
skips, matching Windows counts. The historical retention annotation is now
accurate; its separate explicit 13-test recovery run remains the evidence for
current capped behavior. Cargo workspace success is not the repository aggregate
or pinned-engine/release/performance qualification. No source behavior changed
during this Ubuntu run.

Independent-vector audit: existing literal vectors in anvl-semantic cover
nominal-shape bytes and their transcript-byte limit. They do not independently
encode the surrounding recursive-component-v2 and definition-v2 headers, ordered
members, local/external dependency references and definition subject wrapping.
Complete those vectors next; do not count current shape/metamorphic tests as
proof of the whole identity transcript. Output policy remains unapproved and
production/raw boundary migration still incomplete.

Retention-probe disposition, 2026-09-07: the earlier workspace audit's warning
came from a stale ignore label. Accepted Decision 0045 and the current service
already implement a 4096 default retained-cancellation cap and latched overflow
quarantine. The historical 1024/2048/4096 probe stays within that cap; passing it
does not reproduce an uncapped insertion in today's source. Corrected only its
ignore reason/comment, preserving test cases and historical artifacts. Ran all
13 recovery-filtered tests with include-ignored on both hosts, including current
overflow/quarantine/negotiation controls; all pass, strict lint passes. This
resolves that audit ambiguity, not the whole service or Decision 0047 goal.

Workspace migration audit, 2026-09-07: `cargo test --workspace --locked --offline`
completed on Windows with 527 passed and eight existing ignored tests. This
diagnostic pass found no failures in executed tests; it is not the repository
aggregate, release/performance qualification or full checked-admission closure.
Ignored work includes pinned real-engine/corpus runs, release measurements,
V8 probe generation and an unresolved cancellation-retention characterization.
Audit that retention probe's current disposition before claiming process closure.

Production migration inventory verified from current callers: anvl CLI uses
legacy compile_source and raw interpreters; anvl-wasm CLI does likewise before
emission/observation; anvl-change's private compile_source executes the reference
graph with raw input. Its later SSA calls are under cfg(test), not additional
production entry points. Runtime measurement/conformance and SSA differential
binaries also retain raw fixture paths. Classify their intended authority before
cutover; do not mistake preserving historical fixture support for checked-source
execution. Typed-output proposal is still awaiting owner approval.

Remaining direct-helper migration, 2026-09-07: the record-construction panic
witness now uses checked linking and a typed u32 input while preserving its
expected inout value 7. The final unsigned declaration/text witnesses reuse
the admitted helper and now cover W32 as well as W64. Neither source_records_text
nor source_unsigned retains raw execution/input constructors. Eighteen tests
pass per host and strict lint passes. Typed-output policy still awaits owner
approval; this automatic continuation did not approve it. Broader migration,
operation coverage, resource/default and full qualification obligations remain.

Typed-output policy review, 2026-09-07: inspected both observation paths and
Decision 0047's pre-execution error guarantee. Output failure can follow effects;
its phase and preserved observation must be explicit. Proposed the in-memory
contract in typed-output-boundary-proposal.md for owner approval, including
return/panic/abort inout validation and no typed export from incomplete runs.
No output semantics or accepted authority changed. Other migration work may
continue; typed-output implementation must wait for this policy choice.

Array-consumer checkpoint, 2026-09-07: every execution witness in source_arrays
now uses owned program admission and typed arguments derived from the checked
entry signature under an explicit shared test budget. Both admitted interpreter
paths retain full observation comparison; prior expected values, inout outputs,
mutation order, bounds failure and nested-copyback checks remain. All 11 tests
pass on Windows and Ubuntu; strict lint passes. Source-rejection and raw SSA
mutation controls are preserved as such, not execution through a bypass.
This migrates that test file, not the CLI/backends or the entire repository.

Relinking/unsigned checkpoint, 2026-09-07: extended the existing program-proof
test to confirm immutable cloning preserves admission, legacy relinking clears
it even with the same functions/context, and explicit re-admission restores
checked execution. Migrated the unsigned test helper to source admission and
typed interpreter inputs, retaining arithmetic, overflow and observation checks.
Eight scoped tests pass on both hosts; strict lint passes. No compiler behavior
change or new production default. Remaining raw consumers and final gates stay
open; this is not full consumer migration.

Owned-admission allocation checkpoint, 2026-09-07: the existing experiment now
prepares an owned program before resetting allocator counters, then invokes
`VerifiedProgram::admit`. On both hosts, all 26 admission cells request zero new
heap bytes when given a one-node budget, and release the transferred program.
Success also returns to the original live-byte baseline after dropping its
result. The array-256 validator/linker phase requests 51112 bytes cumulatively
and peaks at 7072 bytes above its prepared-input baseline; nested parameter-16
requests 58768 and peaks at 8856. Counts and byte figures agree across hosts and
targets. Four source-limit rejections remain explicitly outside admission.

This distinguishes caller cloning from validator work; prior combined figures
remain historical and valid for their stated scope. It is not proof of bounded
allocation at every later failure point, a universal allocation-free rejection
claim, catalog retention coverage or a production-default recommendation.
Finish those resource obligations alongside mandatory consumer migration,
remaining operation coverage, typed outputs, identity vectors and final gates.

Checked-entry proof checkpoint, 2026-09-07: the typed SSA interpreter entry now
requires a private program marker set only after the bounded checked linker
succeeds. Retaining the checked source context alone does not set it; legacy
linking sets it false. The fail-first test reproduced typed input being accepted
with a legacy-linked program; now that entry rejects before execution, while
the same program/input succeeds after owned admission. Two older nominal-input
fixtures were migrated to checked linking rather than weakening this guard.
Both affected crate suites passed 178 tests on each host; strict lint passed.

This marker attests that the current linker ran, not that remaining operation
coverage obligations are complete. The raw SSA constructor, reference graph
admission, typed outputs and other consumers remain migration obligations.
No runtime observation schema or new budget default was added.

Source-admission migration checkpoint, 2026-09-07: added
`compile_source_with_admission(bytes, target, &mut budget)` with distinct source
and typed linker errors. It reuses the existing compilation pipeline and owned
`VerifiedProgram::admit`, which moves functions into the checked linker without
cloning them or resetting the budget. No default admission budget is introduced.
The fail-first test demonstrated that an ignored 17-node caller budget accepted
the bool fixture; now 17 fails with Nodes, 18 succeeds, and reusing exhausted
fuel fails on both targets. This only budgets admission, not parsing/lowering.

The shared execution helpers in source_while and source_records_text now use the
new source API and typed input admission for both interpreters, preserving their
existing outcome/observation checks. Their explicit test budgets are not production
defaults. Other direct tests and production consumers still use legacy APIs.
Five affected crate suites passed 358 tests on each host; strict lint passed.
This is a staged API/consumer migration, not a claim that every VerifiedProgram
or all operations satisfy the complete Decision 0047 boundary yet.

Next migrate remaining consumers and close raw bypasses, while completing
operation coverage, typed outputs, independent vectors and resource/default
qualification. The owned admission method also enables measuring the validator
without the prior probe's caller-side cloning. Full/performance gates, receipts
and LOG-002 acceptance remain open.

Expanded resource checkpoint, 2026-09-07: 15 source fixtures per target now
exercise arrays through 256 elements and nested parameter types through 16
levels. On both Windows and Ubuntu, 26 target/fixture cells reached admission
and four stopped before admission: eight-level nested expressions hit the
elaborator depth limit and sixteen-level ones hit parser OpenNodeDepth. These
are not admission successes. Type-only depth-16 parameters do admit with exact
positive budgets [224 nodes, 1 instantiation, 18 depth]. The 256-element array
requires [2424, 1, 3]. Legal one-less limits continue to reject correctly.

Experiment-local System allocation accounting (self-checked, preserving frozen
performance harnesses) measured successful program retention and rejection
cleanup. All measured extra allocations return to baseline after drop/rejection.
The array-256 clone/link phase requests 213734 bytes cumulatively, peaks at
169694 extra requested bytes and retains 162894 while the program lives.
Logical charges and allocation bytes match across all host/target combinations;
timings are instrumented smoke data, not comparative performance evidence.
The harness clones function inputs inside measurement, including rejection, so
these figures do not isolate validator allocations or prove charge-before-growth.

Next isolate admission from caller cloning and qualify adversarial nominal/generic
shapes and catalog retention before choosing defaults. Keep mandatory consumer
migration, remaining operation admission, typed outputs, independent vectors,
unchanged full/performance gates, receipts and LOG-002 acceptance open. No source
limits were raised and no implementation default or new source capability added.

Admission-budget measurement checkpoint, 2026-09-07: the reproducible
`nominal_admission_budget_probe` example searches exact positive node,
instantiation and depth minima for eight supported source fixtures on W32/W64.
Every minimum succeeds, every legal one-less limit rejects with its specific
limit kind, and the three independently found minima succeed together. Windows
and Ubuntu agree on every logical charge. Counts range from 18 nodes for a bool
to 1,272 for an array of 128 elements; array counts at 2/16/128 elements fit
120 + 9*N in this fixture only. Record construction/projection needs six
instantiations; minimum-positive 1 elsewhere does not establish actual usage 1.

No production budget was chosen. The million-unit search ceiling is an
experiment bound only. Timings include fixture function cloning, linking and
dropping; seven-sample medians are smoke measurements, not an unchanged
performance gate or a host comparison. These fixtures cover depth only 2/3,
not adversarial nesting, retained memory or all nominal forms. Broaden resource
qualification before choosing defaults and migrating the shared source linker.
The existing checked linker accepted all these supported source programs.

Source-match scope checkpoint, 2026-09-07: a prospective consuming-text match
execution probe stopped at elaboration with `Unsupported("match_expression")`.
It did not reach SSA or either interpreter and therefore does not demonstrate
a runtime ownership bug. Replaced the ignored prospective test with an explicit
unsupported-capability regression covering guarded/unguarded matches on W32/W64.
All 44 nominal integration tests passed on Windows and Ubuntu, none ignored.

LOG-002 requires the control/data operations needed by the parsing kernel and
explicit unsupported cases; it does not itself require all source match forms.
Do not expand it into general source pattern support merely to advance this
probe. Existing IR projection admission/ownership remains in the Decision 0047
audit. When consuming source matches are implemented, replace this boundary
control with checked execution witnesses, including failed guards, selected-arm
transfers and remainder cleanup under OWN-004. The old probe log is retained;
its compile failure is not red/green evidence for implemented match execution.

Latest outcome-coverage checkpoint, 2026-09-07: both checked-switch edges must
project every field of the closed internal product exactly once, including
Copy-valued inout fields. Existing type/range/origin/polarity checks compose
with unique-index coverage. The fail-first omission mutation replaced an update
with the old input and was previously accepted; both success and panic variants
now reject. Decision 0031 is the authority. Five affected crates passed 356 tests
on Windows and Ubuntu; strict lint passed. Raw case count is unchanged because
the existing test gained fault cases.

Continue with consuming projection/pattern bindings and cleanup, then host
contracts and mandatory checked consumer migration. Typed outputs, independent
vectors, measured limits, full/performance gates, receipts and LOG-002 remain.

Latest consuming-operands checkpoint, 2026-09-07: Box/TryBox and stored
tuple/array/record/variant operands now leave the affine live set; text allocation
families retain read operands. The fail-first box double-drop case now rejects.
Twenty-two raw ownership controls cover consumption, borrowing, missing cleanup
and duplicate stored inputs. Five affected crates passed 356 tests on Windows
and Ubuntu; strict lint passed. Authority is existing OWN-003 and library modes.

Next qualify consuming projection/pattern bindings, complete checked-outcome
field coverage, and host operand contracts. These structural controls do not
claim new source allocation/affine aggregate support. Mandatory migration,
measurements, final gates/receipts and LOG-002 remain open.

Latest instruction-liveness checkpoint, 2026-09-07: the existing instruction
operand guard now rejects stale affine identifiers regardless of their defining
block. Local consumed reads were already checked; the new fail-first test
isolated a cross-block exception. A valid borrowed comparison before dropping
the transferred parameter still passes. Five affected crates passed 355 tests
on each of Windows and Ubuntu; strict lint passed. The shared guard was reused.

Next audit each consuming operation's live-set update (allocation, aggregate,
projection and host operand modes) and complete checked-outcome field coverage.
Do not equate liveness checks with full ownership correctness. Mandatory checked
migration, typed outputs, measurements, final gates/receipts and LOG-002 remain.

Latest CFG-liveness checkpoint, 2026-09-07: affine edge transfers and function
exits now require an identifier in the existing current-block live set. The
fail-first controls reproduced dropped edge arguments and stale dominating IDs
returned after their transferred replacement was dropped; both now reject.
Valid block-parameter transfer remains accepted. Five affected crates passed
354 tests on Windows and Ubuntu; strict lint passed. No new analysis framework.

Next, audit instruction-level reads of consumed/stale affine values and every
consuming operation category, then complete outcome field coverage and host
contracts. Keep mandatory migration, measurements, all final gates/receipts and
LOG-002 in scope; the edge/exit checkpoint alone is not complete ownership.

Latest ownership-edge checkpoint, 2026-09-07: checked projections must originate
from the current checked switch and use its correct success/panic edge. Function
exits reject duplicate affine outputs and returning a same-block consumed value;
Copy output aliasing remains valid. All three gaps were captured fail-first.
Five affected crates passed 353 tests each on Windows and Ubuntu; strict lint
passed. These are structural verifier repairs, not a new language decision.

Continue adversarial coverage for stale cross-block affine IDs, consumed values
transferred on ordinary CFG edges, and complete outcome field coverage before
declaring ownership complete. Then finish host contracts and mandatory checked
consumer migration; all final measurements/gates, receipts and LOG-002 remain.

Latest lowering checkpoint, 2026-09-07: shared value creation now classifies
checked types with the existing lowering work/depth limits. Text results are
affine across branches and ordinary/checked calls, including inout outcome
decomposition. Duplicate field transfers still reject. Non-consuming operators
clean up unnamed affine temporaries; existing lexical/loop cleanup tests pass.
The text gap probe is replaced by positive checked execution, exact output and
panic agreement on W32/W64 in both interpreters. Five affected crates passed
351 tests on Windows and Ubuntu, plus strict lint. No dependencies added.

Before declaring ownership complete, audit remaining outcome field coverage and
polarity, terminal aliases, other temporary operand paths and affine aggregates.
Raw graphs still retain legacy behavior without a checked context. Continue with
these ownership edges and checked host contracts, then mandatory consumer
migration; unchanged full/performance gates, receipts and LOG-002 remain open.

Latest value-ownership checkpoint, 2026-09-07: internal SSA Copy claims now use
bounded checked-context storage classification, including nested generics,
phantoms and all variant payload shapes. Checked outcome contents are traversed
too; affine annotations remain permitted as conservative transfer tracking.
The forged text-Copy regression now rejects. Five affected crates passed 349
tests on Windows and Ubuntu; strict lint passed. Exact shared budgets include
the new classification work (two-function link 49, with 48 rejecting).

Next prerequisite is lowering migration: the source-level text-literal probe
shows legacy lowering still emits Copy, and the new checked boundary rejects it.
Do not count this as supported checked text execution. Repair shared ownership
assignment, call outcomes and transfers from checked facts; replace that gap
probe with positive execution evidence. Legacy structural checked outcomes still
require Copy and need an ownership-aware representation/verification repair.
Host contracts and every previously listed final gate remain in scope.

Latest storage checkpoint, 2026-09-07: actual stored-parameter summaries replace
unconditional argument reachability. Valid phantom and boxed wrappers no longer
produce false inline cycles; direct canonical graphs are traversed. Function
ownership checking now preserves T3006 instead of exhausting Copy on already
invalid storage. Five affected crates passed 345 tests on each of Windows and
Ubuntu; strict lint passed. Research, alternatives and bounded controls are in
storage-reachability-repair.md. No source syntax or authority change was needed.

Correction to the prior diagnosis: direct source cycles without bodies already
reported T3006. Later Copy exhaustion erased that diagnostic in the function
fixture. The canonical public-walker gap was real but was not established by
that source fixture alone. Both paths now have distinguishing regressions.
The storage prerequisite is repaired for the tested cases; whole-value checked
SSA ownership remains next, with host contracts and the other final gates open.

Latest Copy checkpoint, 2026-09-07: removed the source classifier's incorrect
repeated-declaration shortcut. Finite Pair<Pair<u8>> and Option<Option<u8>> are
Copy; stored text remains affine and phantom arguments do not become storage.
Fail-first evidence, bounded recursion controls, all five affected crate suites
(343 tests each on Windows and Ubuntu), and strict lint passed. The Ponytail
skill guided a shared fix without new dependencies or a second classifier.

New prerequisite: source storage checking can miss inline cycles represented as
canonical nominal types. The current recursive parameter rejects with T3007
classification exhaustion, which is not the intended T3006 storage diagnostic.
Repair canonical reachability with alias and phantom-generic controls before
closure. This checkpoint does not implement whole-value checked ownership or
complete the final integration/performance gates or LOG-002.

Latest array checkpoint, 2026-09-07: checked Bounds/ArrayUpdate admission now
enforces a closed array base, exact usize index and result/replacement element
relationships under shared fuel. Usize constants must use the checked target
width. Fail-first tests and zero-length/nominal/target/budget controls pass.
A real source array read/update passes explicit checked linking and typed input
execution on both interpreters, including the out-of-range panic case. Affected
Windows (195 tests), Ubuntu and strict lint passed. This remains opt-in.

Before mandatory cutover, prioritize whole-value ownership and host contracts:
parameter Copy facts do not prove every SSA value's ownership annotation, and
closed host result types do not establish the host operation's signature. Review
remaining scalar/equality and generic-call obligations too. Do not treat a
post-execution output error as pre-execution AdmissionError with a no-effects
guarantee. Typed outputs, limits/retained-memory measurements, consumer migration,
all final gates and LOG-002 still require actual completion.

Latest path checkpoint, 2026-09-07: the single-step projection case is replaced
by an iterative checked path cursor for tuples, records and every variant payload
step. Guard lookup traverses the exact path prefix in shape or literal patterns;
an outer variant constraint cannot authorize an unconstrained inner payload.
Packed cursors preserve enum arguments without building an eager tuple type.
The formerly accepted invalid multi-step ordinal now rejects. Nested path,
empty-path, false-edge, wrong-field/type and actual-depth controls pass. Windows
(192 affected tests), Ubuntu and strict lint passed. Exact direct budgets include
the new path/guard work. Alias/join proof alternatives and measurements remain;
mandatory admission/execution migration and the full LOG-002 goal are not complete.

Latest projection checkpoint, 2026-09-07: direct VariantPayload projection now
supports every approved present-payload form behind the existing matching true-edge
dominance proof. Packed fields are compared in declaration order without allocating
an intermediate whole tuple type. False-edge/bypass/wrong-result negatives and
scalar/nested-generic exact fuel/depth controls passed. Current affected suites
passed on Windows (191 tests) and Ubuntu; strict lint passed. This single-step
path support does not complete multi-step projections, source enum execution or
mandatory checked admission; the full goal and final qualification remain open.

Latest SSA checkpoint, 2026-09-07: packed variants are now supported by bounded
pattern admission (including compound literals and whole-payload wildcards) and
checked variant constructor admission. Exact subjects/ordinals, payload presence,
packing kind/arity, field types/order and shared budget/depth have fail-first and
negative controls on both targets. Affected runtime/SSA/elaboration suites passed
on Windows (190 tests) and Ubuntu; strict lint and final nominal tests (35 per
host) passed after the lint simplification. Packed/nested projections and complete
mandatory admission are still unfinished; source enum execution, measurements,
all final qualification, receipts and LOG-002 remain open.

Latest runtime checkpoint, 2026-09-07: typed-value admission now implements all
approved variant payload forms. It charges packed containers before inspecting
them and substitutes one declaration-ordered field at a time using the enclosing
enum arguments. Checked generic enum fixtures cover all seven shape cases,
malformed packing/identity/arity/type/order and exact/shared resource limits.
Current-authority runtime/SSA/elaboration suites passed on Windows (187 tests)
and Ubuntu. Strict lint passed after an equivalent match simplification; final
nominal/packing tests (32) passed on both hosts after that change and the final
first-failure control. SSA packing integration and source enum execution are not
proved by this catalog/value evidence; they remain work, as do all final gates.

Superseding checkpoint, 2026-09-07: nested pattern admission now uses a borrowed
iterative walker for wildcard, scalar/compound literals, tuples, arrays, records
and unit/unary variants. Generic fields are substituted one child at a time;
duplicates, malformed literals and depth/instantiation limits have controls.
Affected Windows/Ubuntu suites (154 Windows tests) and strict lint passed before
the following authority amendment. LOG-002 and complete admission remain open.

The owner subsequently approved the variant payload forms. Decision 0047 now
adopts the immutable proposal by hash, with owner-approval-0047-variant.json as
the approval record. Empty/multi tuple and all record variant payload support
must now be implemented and qualified; approval is no longer a blocker. Existing
results remain evidence from their original authority version, not automatically
requalified results for the amended authority. Pending notes below are historical
where superseded by this explicit acceptance.

Latest checkpoint, 2026-09-07: standalone variant PatternTest heads now reject
incorrect checked enum identities, ordinals and unit/unary payload presence even
without a projection. Fail-first regression, 153 affected tests on Windows,
Ubuntu affected suites and strict lint passed; final exact-budget controls passed
in all 29 nominal tests on both hosts. This is not recursive pattern admission:
nested patterns/literals and remaining pattern forms still need bounded validation.
No default-route migration, final qualification or LOG-002 completion is claimed.

## Historical goal endpoint — 2026-09-07

Owner direction, 2026-09-07: "Ok make it a goal to do all this up to log-002".
The active goal includes completing LOG-002, not merely starting it. Ordered work:

1. Complete the exact owner-approved Decision 0047 contract and its independent,
   recursive/generic/built-in, malformed-value, budget and migration controls.
2. Requalify affected consumers, performance limits and Windows/Ubuntu evidence;
   pass full integration and reconcile receipts without rewriting history.
3. Close PROCESS-015/PROCESS-016 against their unchanged completion obligations.
4. Complete LOG-002's source control/data capabilities with genuine source
   witnesses, negative controls and qualification against its documented criteria.

Stop before LOG-003. The completed JSON-lines parser/filter/aggregator, streaming
CLI and application release remain LOG-003 through LOG-005, not implied by this
endpoint. LOG-002 must supply the capabilities its parser kernel needs; a green
subset or host-written application substitute does not satisfy the goal.
TDD, research/experimentation when needed, preserved user changes and historical
evidence, and owner approval for additional semantic decisions remain required.
No commit, push, public release or independent certification is inferred.

### Historical integration checkpoint — 2026-09-07

Checked contexts now retain trusted function signatures by exact current subject;
shared subject-bound argument admission and typed value construction/reuse have
scoped tests. The explicit-budget linker now checks signatures, stored internal
types, record/tuple/array constructors, field projections and ordinary/panic-capable call
relationships against checked signatures; it is not yet the mandatory
compiler/execution route. Next complete the remaining nominal operation checks,
including generic call and allocation qualification, then the
typed interpreter input/result handoff with distinct pre-execution errors and no
untyped nominal bypass. Caller budgets remain explicit; do not invent defaults.
Measure retained signature storage as part of resource qualification. The separate
variant-payload representation proposal is now approved as recorded above;
implement and qualify its packing forms. Final receipts and LOG-002 remain open.

Direct unary variant payload projections now require a matching true edge that
dominates the projection, with bounded edge-removal reachability rejecting bypasses.
This is not complete pattern admission: nested paths, full pattern shapes/values,
aliases and other valid control-flow proofs remain to qualify before default use.

The explicit-budget link finalizer now charges its ordered index, executable-call
closure scan and output construction without repeating legacy recursive type
comparison. Missing entry/body and duplicate checks remain enforced. This does not
measure allocator or comparison costs, make this route default, or complete the
remaining nominal-operation and typed execution boundaries.

Shared typed MachineInput preparation and opt-in admitted-input constructors now
run in both interpreters, with real boolean/array source evidence and pre-transcript
negative controls. Default constructors remain unmigrated and outputs untyped.
Typed preparation now completes each argument's type and payload validation before
visiting the next, preserving the accepted first-failure limit/type ordering.
Do not represent any post-execution output check failure as pre-execution admission
with no effects; preserve that distinction when completing the typed result path.
Source nominal function parameters still reject as Unsupported(signature); complete
their checked ownership/signature and execution qualification before claiming the
nominal input handoff, rather than treating supported aggregate evidence as a proxy.

The checker's existing copyability walk now retains parameter facts in the checked
lowering record, and pipeline signature construction requires those facts instead
of reclassifying through a primitive-only helper. The immutable function context
now retains those facts, and charged signature admission checks actual entry
parameter ownership, including legacy metadata omission. Qualify nominal source
use and remaining local/result ownership; this prerequisite does not by itself
lift the signature restriction or complete ownership admission.

Owner authorization: 2026-09-06, following PROCESS-015 audit and requested follow-up.
The product goal and PROCESS-016 are active. Genuine fail-first closure and
receipt-verifier cycles are recorded; preliminary qualification is not completion.

## Original ordered work — 2026-09-06

1. Reconcile: review changes behind stale SSA receipts, rerun current affected
   Windows/Ubuntu tests and preserve original evidence. Link current qualification
   explicitly before updating live bindings. Run aggregate; triage every failure.
2. Enforce closure: fail-first tests for repo-safe required outputs and dependency
   graph readiness. Resolve M0-002 rename and RELEASE-001 future milestones through
   explicit historical/roadmap mappings, not a blanket exemption list.
3. Enforce freshness: reuse task evidence with a minimal slice receipt binding
   relevant code/test/workload inputs and outcomes. Test modified code, missing
   inputs, unrelated old cycles, absent artifacts and incomplete qualification.
   Hash agreement is not independent proof that a command ran or that claims are true.
4. Retain CI failures using existing pinned actions and bounded artifacts. Measure
   aggregate duration before choosing a timeout. Local success is not hosted success.
5. Audit existing slices: classify implemented features and evidence gaps, then
   qualify records/text, ownership and SSA trust boundaries first. Add malformed
   nominal identity/shape/ordinal and affine-flow controls. Keep unsupported source
   boundaries closed. New authority requirements stop for owner approval.
6. Improve only demonstrated deficiencies, preserving failing controls and frozen
   workloads. Measure applicable alternatives, correctness, heap traffic and runtime;
   state non-applicable dimensions and benchmark scope. Final aggregate and focused
   cross-platform checks must pass after code changes; synchronize the handbook.

## Original progress and completion rules

Track command outcomes, input/output hashes, findings and dispositions in results.json
and the task evidence as work runs. Preserve failed attempts rather than overwrite
their logs. PROCESS-015 can close only after its aggregate condition is met.
Neither task closure nor goal completion represents independent certification.
If a public-schema or semantic decision is necessary, report its research and
tradeoffs for owner approval; do not silently broaden implementation authority.

## Historical approval boundary — 2026-09-06 to 2026-09-07

Superseding update, 2026-09-07: the owner approved the exact revised contract.
Decision 0047 and `owner-approval-0047.json` record acceptance. The former hold
below is historical. Identity regression tests now fail on changed field type
while the comment/whitespace control passes. Proceed with the encoder/context/
admission migration and all required TDD/consumer/budget qualification. PROCESS-015
has been reopened for changed-input requalification, preserving its old receipt.

PROCESS-015 is complete. Current-input evidence for the latest chained-index fix
includes 234 affected tests per host, strict lint, unchanged layout requalification
on both hosts, the Windows full aggregate and the Ubuntu live allocation gate.
Closure and receipt enforcement are implemented; CI retention is configured and
locally tested, not hosted-qualified. Historical results remain explicitly separate.

The known nominal admission and omitted-layout identity defects are not fixed.
The exact revised contract in `nominal-authority-patch-draft.md` remains a proposal:
the owner approved preparation and evidence-based revision, not its semantic
adoption. That decision must precede the identity migration, checked context/value
boundary, budgeted validation, consumer migration and their final qualification.
Do not grant a complete PROCESS-016 receipt while those obligations remain open.

No-running-process wait is claimed at this boundary: the last aggregate and
Ubuntu workload are terminal passes. Further replay of unchanged green suites
cannot resolve the semantic approval requirement. Hosted CI, independent review,
RSS/universal timing claims and broader language-feature completeness remain
explicitly outside the current local evidence; they are not silently certified.
