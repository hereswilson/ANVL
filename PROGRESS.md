# ANVL progress

Generated view — edit the owning records, not this file. After reviewing changes,
run `pwsh -NoProfile -File tools/design-check.ps1 -RecordReview` to cascade the
updates into this dashboard and the documentation snapshot. Normal checks are
read-only and reject a stale view; there is no background watcher.

This reports recorded status, not newly executed tests. Task completion is bounded
by its acceptance contract; it is not full-language, native-backend or release
completion. Quality status is reported separately and is not requalified here.
Counts are bookkeeping, not a percentage of a finished language.

Research-to-delivery connections and current-input gaps are in the
[generated trace report](experiments/process-018/traceability.json), with
[owning routes and evidence watchpoints](research/feature-design-evidence-audit-2026.md#executable-trace-routes).
Its code scopes are not function-level test coverage; stale observations stay
unqualified until their owning checks are reconciled.

## At a glance

[Current execution](#current-application-execution) · [Task details](#task-details)
· [Features](#language-features) · [Native roadmap](#native-compiler-roadmap)
· [Programs](#proof-program-portfolio) · [FORGE and Performance Lab](#ecosystem-path)

| Task family | Complete | In progress | Blocked | Planned | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| CONF | 1 | 0 | 0 | 0 | 1 |
| DELIVERY | 5 | 0 | 0 | 0 | 5 |
| DIAG | 1 | 0 | 0 | 0 | 1 |
| LOG | 1 | 3 | 0 | 1 | 5 |
| M0 | 7 | 0 | 0 | 0 | 7 |
| M1 | 1 | 0 | 0 | 0 | 1 |
| M1A | 6 | 0 | 0 | 0 | 6 |
| M1B | 11 | 0 | 0 | 0 | 11 |
| M1C | 3 | 0 | 0 | 0 | 3 |
| M1D | 2 | 0 | 0 | 0 | 2 |
| M1E | 4 | 0 | 0 | 0 | 4 |
| M1F | 7 | 0 | 0 | 0 | 7 |
| M2 | 7 | 0 | 0 | 0 | 7 |
| M3 | 1 | 1 | 0 | 0 | 2 |
| NAME | 1 | 0 | 0 | 0 | 1 |
| PROCESS | 14 | 4 | 0 | 0 | 18 |
| RELEASE | 0 | 1 | 0 | 0 | 1 |
| SRC | 1 | 0 | 0 | 0 | 1 |
| UPGRADE | 1 | 0 | 0 | 0 | 1 |

84 task cards. Milestone gate completion is not completion of every subsequent implementation slice.

## Open tasks

Statuses come directly from task cards. Dependency warnings also appear for completed cards below.

| Task | Status | Scope | Dependencies not recorded complete | Recorded quality |
| --- | --- | --- | --- | --- |
| [LOG-002](tasks/LOG-002.json) | in_progress | Connect accepted control flow and data operations needed by a source-written parsing kernel. | none recorded | [pending](evidence/quality/LOG-002.json) |
| [LOG-003](tasks/LOG-003.json) | in_progress | Implement ANVL-source JSON-line parsing, validation, filtering and bounded aggregation. | LOG-002 (in_progress) | [pending](evidence/quality/LOG-003.json) |
| [LOG-004](tasks/LOG-004.json) | in_progress | Deliver the log CLI with an approved minimal streaming host adapter and deterministic output. | LOG-003 (in_progress) | [pending](evidence/quality/LOG-004.json) |
| [LOG-005](tasks/LOG-005.json) | planned | Qualify useful source-written log analysis and publish reproducible results and native handoff. | LOG-004 (in_progress) | not recorded |
| [M3-001](tasks/M3-001.json) | in_progress | Admit checked native inputs and qualify a closed x86-64 Linux target/tool/private-ABI boundary for the bounded log-delivery native path. | none recorded | [pending](evidence/quality/M3-001.json) |
| [PROCESS-015](tasks/PROCESS-015.json) | in_progress | Make the existing indexed-write allocation qualification a live aggregate gate, require per-slice quality review, and audit process enforcement gaps without claiming unimplemented automation. | none recorded | [pending](evidence/quality/PROCESS-015.json) |
| [PROCESS-016](tasks/PROCESS-016.json) | in_progress | Close the process-audit gaps and qualify high-risk existing feature slices through evidence reconciliation, test-first enforcement and measured improvements before further feature expansion. | none recorded | [pending](evidence/quality/PROCESS-016.json) |
| [PROCESS-017](tasks/PROCESS-017.json) | in_progress | Audit self-confirming and vacuous test patterns, strengthen confirmed weak checks, and require oracle/fault-sensitivity evidence at future slice qualification. | none recorded | [pending](evidence/quality/PROCESS-017.json) |
| [PROCESS-018](tasks/PROCESS-018.json) | in_progress | Make the concurrency and soundness comparison actionable, audit planned language capabilities and cross-cutting designs, consolidate document navigation and reusable pressure-test/compiler-testing/migration processes, carry forward source-backed migration lessons and language-selection capability requirements at named consumer gates, and perform the owner-requested line-by-line documentation review with explicit coverage and unresolved findings. Finish audit dispositions, detect unlinked Markdown drift, and generate one cascading progress dashboard from existing task, quality, feature and application owners. | none recorded | [pending](evidence/quality/PROCESS-018.json) |
| [RELEASE-001](tasks/RELEASE-001.json) | in_progress | Obtain a genuine independent technical review of the fixed release candidate and M1F semantic-assurance packet before ANVL's first public release or any independent-review or independent-reproduction claim. | M7-GATE (no task card); ADOPT0 (no task card) | [pending](evidence/quality/RELEASE-001.json) |

## Current application execution

Owner: [LOG delivery plan](experiments/log-cli-001/plan.md#current-execution). Only its current section is reproduced; dated evidence stays dated.

### Approved repository assessment goal — October9,2026

Owner: "ok I approve that goal". Finish the existing repository assessment and
in-scope repairs, not LOG005, the whole language or missing native application
features. Reuse this plan and the [assessment inventory](experiments/process-018/repository-first-pass-2026-10-07.csv).
No new campaign, dashboard, automation, delegation, commit or push is implied.

| Stage | Finish condition | Current state |
| --- | --- | --- |
| 1. Reconcile | Separate fixed, historical, open and missing-capability findings; retain dated evidence | Reconciled queue below; source binding checks accompany each subsequent batch |
| 2. Review | All22 original component areas have named risk, implementation/caller/test coverage, disposition and limits | In progress; initial component maps are not completed reviews |
| 3. Repair | Reproduce confirmed existing-contract defects, minimally fix and verify affected consumers | Interleaves with stage2; carry forward scoped repairs below |
| 4. Reconcile cleanup | Evidence-backed keep/archive/remove recommendations and coherent current links | Pending; no material deletion or relocation without owner direction |
| 5. Validate/handoff | Applicable Windows/Ubuntu gates and an ordered implementation backlog with honest blockers | Pending; dated scoped passes are not a full repository gate |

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
  parent/post-exit resource measurement limits and unreviewed component risks.
- **Missing capability, not an existing-contract repair:** native invocation of
  the actual nine-argument/byte-array app, native host integration and native
  Windows execution. This goal classifies these; it does not silently build them.
- **Cleanup limits:** five previously checked snapshots remain path/hash-bound;
  3492 archive-candidate classifications are proposals, not deletion permissions.
  The original census is13024 paths; subsequent file rows do not retcon it.

Frozen component queue ("partial" means retain only the recorded bounded cuts):

| Existing component area | Carry-forward depth / next discriminating review |
| --- | --- |
| anvl-spec | Bounded binding/consumer review complete; escape bug repaired, graph freshness follow-up open |
| anvl-diagnostic | Bounded origin/repair/projection/counter review complete; four defect families repaired and two-host checks pass |
| anvl-syntax | Initial map; encoding, parser/tree/formatter limits and literal oracles |
| anvl-resolve | Initial map; identity/import resolution and bounded failure behavior |
| anvl-type | Initial map; operator/ownership/effect/pattern acceptance and rejection |
| anvl-semantic | Partial handoffs; admission/provenance/materialization boundaries |
| anvl-elaborate | Partial handoffs; source feature rejection and compilation limits |
| anvl-runtime | Partial handoffs; budget, mutation/alias and observation invariants |
| anvl-ssa | Partial handoffs; verifier, edge/call/copyback and malformed inputs |
| anvl-wasm | Partial host ingress; emission/admission/transport oracles |
| anvl-host | Partial ingress/admission/launcher; remaining lifecycle/grant failures |
| anvl-runner | Full named lifecycle/capture review and scoped repair carried forward |
| anvl-native | Named core/tool/producers/call review carried forward; missing app ABI separate |
| anvl-change | Initial map; proposal approval/application and failure atomicity |
| anvl-service | Partial ingress fixes; remaining lifecycle/cancellation/authority review |
| build-and-ci | Initial map; actual gate consumers, failure propagation and offline inputs |
| specification-and-supply-chain | Initial map plus reviewed SDK drift; authority/lock/license consumers |
| application | Actual CLI boundary reviewed; source algorithm/output/capacity review remains |
| tests-and-independent-models | Named oracle/fault fixes; remaining representative test-family consumers |
| navigation-and-research | Initial map; current claims/owners versus retained research proposals |
| experimental-history | Five snapshot bindings reviewed; group remaining assets by active producers/consumers |
| delivery-tracking | Starting queue reconciled; current closure claims and generated consumers remain |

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

Next bounded review: `anvl-syntax`, encoding admission and parser/tree/formatter
resource/error boundaries; reuse literal corpora and actual diagnostic consumers.
Include source-to-editor line-ending agreement; the current UTF16 fixture is not
qualification for every newline or negotiated encoding.
The graph-freshness repair is a separate current-input follow-up, not permission
to revise decisions or repin historical outcomes.

### Dated assessment and delivery evidence (retain original scopes)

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
The [six frozen source fixtures](experiments/log-cli-001/native-calls-part33-plan.json) pass O0/O2:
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
The current [local manifest](experiments/native-backend-001/local-sdk.json) and Rust pin
bind SHA2562a2b75e2a2cec4cd200515c24e3b9d28960cd2dc864318b1bead67de265cebdb.
The [exact archived manifest](experiments/native-backend-001/local-sdk-before-part33.json)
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
bindings and actual results are in the [existing inventory](experiments/process-018/repository-first-pass-2026-10-07.csv).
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
[existing inventory](experiments/process-018/repository-first-pass-2026-10-07.csv).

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
and source bindings are in the [existing inventory](experiments/process-018/repository-first-pass-2026-10-07.csv).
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
[existing inventory](experiments/process-018/repository-first-pass-2026-10-07.csv).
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

Recorded in the [existing assessment inventory](experiments/process-018/repository-first-pass-2026-10-07.csv).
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
[existing inventory](experiments/process-018/repository-first-pass-2026-10-07.csv).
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
[assessment inventory](experiments/process-018/repository-first-pass-2026-10-07.csv)
records commands, actual results and limits. No new goal, commit, push or LOG005
completion. Parent request parsing remains outside child containment.

October8 [private fill qualification and comparison](experiments/log-cli-001/native-fill-runtime-part32-results.json)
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
tools nested behind the timer. The [focused check](experiments/native-backend-001/test-native-tools.py)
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
[existing assessment inventory](experiments/process-018/repository-first-pass-2026-10-07.csv)
for the focused checks and remaining limitations; these are maintenance fixes,
not a new native-execution or performance qualification.

The preceding native update attempt [failed](experiments/log-cli-001/native-update-part31-execute.txt) at
full_groups/O2 because the closed static link lacks memset. Its unchanged
[failed receipt](target/native-toolchain-tests/part31-source-01/execution-update-part31.json)
contains17 matching normal artifacts and three caught wrong artifacts; the final
full_groups/O2 artifact and distinct_versions fixture were not executed.
All23 objects were produced, but that attempt did not qualify the update vertical.
The [part32 fill proposal](experiments/log-cli-001/native-fill-runtime-part32-plan.json) now references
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

October6 part31: [array replacement qualification](experiments/log-cli-001/native-update-part31-plan.json)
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

October6 part30: [private copy and source aggregate reads](experiments/log-cli-001/native-memory-runtime-part30-results.json)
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

October6 part29: [memory-backed aggregate reads](experiments/log-cli-001/native-memory-part29-results.json)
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

October6 part28: [source aggregate-read candidate](experiments/log-cli-001/native-aggregate-part28-results.json)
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

October6 part27: [compact checked-source native memory layouts](experiments/log-cli-001/native-layout-part27-results.json)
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

October6 part26: [checked unsigned native execution](experiments/log-cli-001/native-arithmetic-part26-results.json)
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

October6 part25: [real-source native scalar/control-flow execution](experiments/log-cli-001/native-scalar-execution-part25-results.json)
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

October6 part24: the [private scalar codec](experiments/log-cli-001/native-scalar-contract-part24-results.json)
passes with real ANVL entry signatures, canonical bool/unit/unsigned words and
separate status/value/reserved output. It preserves the full u64 value range.
Two deliberate bool/width faults are caught and restored.22 native-crate checks
pass on Windows and24 on Ubuntu; the eight new codec tests are not native
execution. u16 is codec-only because current source elaboration excludes it.
The [contract reconciliation](experiments/log-cli-001/native-contract-results.json) keeps M3-001 quality
pending: actual SysV caller/entry execution and emitter-owned artifact/panic
binding remain. Next: real verified-SSA scalar emission/contained execution,
then branches/checked arithmetic/cycles in the existing staged queue. SDK
qualification from part23 is reused without an unchanged rerun. No speed,
capacity, source-feature or LOG005 completion claim; delivery goal stays active.

### Previous checkpoint: part23 (dated evidence)

October6 part23: [closed compiler-tool qualification](experiments/log-cli-001/native-toolchain-part23-results.json)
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
The [native delivery plan](experiments/log-cli-001/native-delivery-plan.md) owns staged qualification.
The [first native admission slice](experiments/log-cli-001/native-admission-part22-results.json) consumes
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
[larger comparison and compact-buffer experiment](experiments/log-cli-001/compact-buffer-part21-results.json)
are complete. Retain immutable identity sharing: actual128-record CLI elapsed
25.953s->6.141s on Windows and17.572s->3.823s on Ubuntu; native peak about60%/63%
lower. These are fresh single-pair screenings, not latency guarantees or4096-group
qualification. All variants preserve exact output and logical counters.

Do not retain this private compact-byte candidate. It reduces allocation in the
mutating-helper discriminator, but128-record CLI is7.38% slower on Windows and
only1.15% faster on Ubuntu, missing the predeclared10% benefit on both. Its
[reproducible patch](experiments/log-cli-001/compact-buffer-part21-candidate.patch) and receipts are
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

October6 part20: [immutable identity storage](experiments/log-cli-001/identity-storage-part20-results.json)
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
[frozen plan](experiments/log-cli-001/accounting-part19-plan.json) and [results](experiments/log-cli-001/accounting-part19-results.json).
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

- [Part13 native feasibility](experiments/log-cli-001/live-cli/native-preflight-results.json) compiled
  and admitted the real grouping source to verified W64 SSA, but stopped before
  native execution: loops, compact aggregates, u64 and aggregate calls/inout
  copyback need substantial backend work. No native speed or support claim.
- [Part14 actual CLI qualification](experiments/log-cli-001/live-cli/qualification-part14-results.json)
  passed 80 CLI vectors per host plus 16/64/128-group worker/CLI pairs under the
  temporary diagnostic profile. Original worker source and binaries restored.
- [Part15 full-capacity check](experiments/log-cli-001/live-cli/ceiling-part15-results.json) failed the
  4096-group acceptance case at the 32B logical-element allowance, without an OS
  deadline or physical-memory failure. Smaller successes do not close capacity.
- [Part16 capacity analysis](experiments/log-cli-001/live-cli/capacity-envelope-part16-results.json)
  establishes that three current preflight passes alone require 40,069,321,800
  reference elements on that fixture. Sorting-only changes cannot close this
  gap. Permitted maximum report sizes also exceed the 1MiB output allowance;
  an 8MiB qualification candidate is proposed, not approved or adopted.
- [Part17 output boundaries](experiments/log-cli-001/live-cli/output-boundary-part17-results.json)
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

October6 part12: [same-result baseline and post-cache profile](experiments/log-cli-001/live-cli/post-cache-results.json)
is complete under the [bounded plan](experiments/log-cli-001/live-cli/post-cache-plan.json); no further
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
and full-repository gates stay open. [Documentation outcome](experiments/log-cli-001/live-cli/post-cache-documentation.json)
owns generated freshness; research/support/task counters unchanged, no commit/push.

Prior completed part11:
October6 part11: [shared-value metadata reuse](experiments/log-cli-001/live-cli/metadata-lifetime-results.json)
is implemented and retained under its [bounded plan](experiments/log-cli-001/live-cli/metadata-lifetime-plan.json).
Actual128-record CLI falls44.625s ->14.250s Windows and30.986s ->7.714s Ubuntu
in single before/after screenings, not statistical latency guarantees. Small-input
time improves and native peak is near-flat. Shared-root metadata adds48 bytes,
not per element. Extra-call allocation falls3.253MB ->0.104MB.82 ordinary and6
isolated checks/probes pass per host, plus strict lint and two stale-cache fault
kills. Existing gate now includes snapshot allocation guards. Six receipts/2408
archive bindings reconcile. Original worker limits restored exactly; normal
binaries rebuilt and contained controls pass. Larger-input diagnostic limits do
not qualify normal-profile capacity. No semantic/profile/approval/counter/goal
change, commit or push. [Documentation outcome](experiments/log-cli-001/live-cli/metadata-lifetime-documentation.json)
tracks generated freshness separately.

Next: remaining LOG005 hostile/group-distribution/stable-profile qualification,
backend/A1/P03 and final build-empty/full-repository gates. Stop this optimization
batch; reopen for a named failing workload/resource requirement. Packed storage
stays deferred; LOG005 remains open. Older next-step statements below are dated.

Prior completed part10:
October6 part10: [actual runtime attribution](experiments/log-cli-001/live-cli/runtime-attribution-results.json)
is complete under the [bounded plan](experiments/log-cli-001/live-cli/runtime-attribution-plan.json).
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
replaced/resumed. [Documentation outcome](experiments/log-cli-001/live-cli/runtime-attribution-documentation.json)
records generated-view freshness separately. Do not rerun completed measurements.

Prior completed part9:
October6 part9: the owner's [three-factor ablation](experiments/log-cli-001/live-cli/buffer-ablation-plan.json)
is complete at the **isolated byte-buffer prototype** level, not in eight full
interpreters. [Results](experiments/log-cli-001/live-cli/buffer-ablation-results.json),
[prototype](crates/anvl-elaborate/examples/ablate_buffer_metadata.rs) and
[reproduction/checker](experiments/log-cli-001/live-cli/buffer_ablation.py) preserve all8 combinations.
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
is recorded in [batch documentation outcome](experiments/log-cli-001/live-cli/buffer-ablation-documentation.json).

Prior completed part8:
October5 part8 (completed October6 UTC): the [owned-handoff comparison](experiments/log-cli-001/live-cli/ownership-plan.json)
retains both small moves; [results and reproduction](experiments/log-cli-001/live-cli/ownership-results.json).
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
One batch documentation cascade is recorded in [documentation outcome](experiments/log-cli-001/live-cli/ownership-documentation.json).

Prior completed part7:
October5 part7: the owner-requested [traversal experiment](experiments/log-cli-001/live-cli/traversal-plan.json)
is complete and rejected; [results](experiments/log-cli-001/live-cli/traversal-results.json),
[receipts](experiments/log-cli-001/live-cli/traversal-receipts.json) and [unapplied candidate](experiments/log-cli-001/live-cli/traversal-candidate.patch).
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
October 5 part 6: the [fixed-capacity cross-host slice](experiments/log-cli-001/live-cli/stream-growth-plan.json)
passes; [results](experiments/log-cli-001/live-cli/stream-growth-results.json) and
[receipts](experiments/log-cli-001/live-cli/stream-growth-receipts.json) retain all limits and failures.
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
October 5 part 5 is complete: the [syntax-span index](experiments/log-cli-001/live-cli/span-index-results.json)
is retained. Actual CLI medians fell18.7-23.0% on two measured workloads;
compiler allocation rose0.13%, peak memory was roughly unchanged, and the tiny
program control slowed85.8us.53 affected tests pass per host, with strict lint,
frozen graph witnesses and a caught/restored wrong-tie fault. This is not a
stable profile or LOG005 closure. [Receipts](experiments/log-cli-001/live-cli/span-index-receipts.json)
preserve scoped evidence and limitations.

The owner's "So do next" authorized part6 above. Do not repeat these completed
slices or adopt permanent limits. The app-owned blocked goal is not recreated
here; its old dependency-approval wording is historical and superseded by
recorded approvals, not a new approval request.

Historical part 4 checkpoint (its next-step wording is superseded above):
October5 layer-review part4: [outer-phase plan](experiments/log-cli-001/live-cli/phase-cost-plan.json),
[compiler-subphase followup](experiments/log-cli-001/live-cli/phase-cost-compiler-plan.json) and
[measurements/reproduction](experiments/log-cli-001/live-cli/phase-cost-results.json). Reused the archived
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

October5 layer-review part3: the [preregistered key-span cache](experiments/log-cli-001/live-cli/key-span-plan.json)
is tested and deferred; [results and reproduction](experiments/log-cli-001/live-cli/key-span-results.json),
[receipt manifest](experiments/log-cli-001/live-cli/key-span-receipts.json) and
[unapplied candidate](experiments/log-cli-001/live-cli/key-span-candidate.patch). Actual reference-worker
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

October5 layer-review part2: [plan](experiments/log-cli-001/live-cli/layer-cost-part2-plan.json) and
[results](experiments/log-cli-001/live-cli/layer-cost-part2-results.json). Probe readiness is restored:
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

October5 layer-review part1: [bounded plan/research](experiments/log-cli-001/live-cli/layer-cost-pass.json)
and [results](experiments/log-cli-001/live-cli/layer-cost-results.json). The repository gate now selects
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

October5 performance successor: the owner-approved [bounded pass](experiments/log-cli-001/live-cli/performance-pass-batch.json)
is complete at its recorded scope; [results, counterevidence and reproduction](experiments/log-cli-001/live-cli/performance-pass-results.json).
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
("Sure I approve the experiment"); [authority and frozen plan](experiments/log-cli-001/live-cli/capacity-experiment-batch.json),
[results and reproduction](experiments/log-cli-001/live-cli/capacity-experiment-results.json).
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
and untouched questions remain in the [research ledger](experiments/process-018/comparative-research-progress.json).
Checkpoint 021 reconciliation is [closed](experiments/process-018/comparative-research-checkpoint-021.json);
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
[LOG-005](tasks/LOG-005.json), following existing LOG-002/003/004 dependencies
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
batch using the [efficient execution policy](CONTRIBUTING.md#efficient-execution-checkpoints).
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

## Task details

<details>
<summary>All task cards and dependency warnings</summary>

| Task | Status | Scope | Dependencies not recorded complete | Recorded quality |
| --- | --- | --- | --- | --- |
| [CONF-001](tasks/CONF-001.json) | complete | Separate normative conformance obligations from per-implementation coverage and provide an authority-pinned Stage-0 claim path. | none recorded | not recorded |
| [DELIVERY-001](tasks/DELIVERY-001.json) | complete | Enable honest planned-task records using the existing gates, reconcile current-stage audit findings and stale summaries, and bind every finding to a concrete delivery task or explicit later trigger without claiming implementation completion. | none recorded | not recorded |
| [DELIVERY-002](tasks/DELIVERY-002.json) | complete | Demonstrate a bounded telemetry-validation component written in ANVL source; connect the needed already-specified u8 comparisons and boolean short-circuit operations through checker-owned elaboration, reference execution, verified SSA and admitted Wasm. | none recorded | not recorded |
| [DELIVERY-003](tasks/DELIVERY-003.json) | complete | Resolve the known agent-workflow delivery gaps with diagnosed causes, deterministic end-to-end change/review demonstrations, minimal fixes and a separate fresh evaluation without altering the frozen M1E-004 results. | none recorded | not recorded |
| [DELIVERY-004](tasks/DELIVERY-004.json) | complete | Close the compiler-service recovery evidence gaps by mapping all nine stabilization properties to current code, exact tests, explicit non-applicability or bounded follow-up work, and distinguishing safe quarantine from useful recovery. | none recorded | not recorded |
| [DELIVERY-005](tasks/DELIVERY-005.json) | complete | Integrate the useful source component, secure change workflow and recovery evidence; measure their costs and close the delivery checkpoint with accurate capability and limitation reporting before broader M3 implementation. | none recorded | not recorded |
| [DIAG-001](tasks/DIAG-001.json) | complete | Assign stable diagnostics to the already-specified UTF-8 BOM rejection and bare-CR portability warning before implementing the source reader. | none recorded | not recorded |
| [LOG-001](tasks/LOG-001.json) | complete | Freeze the streaming log CLI contract, acceptance corpus, capability-gap map, research alternatives and approval boundaries. | none recorded | not recorded |
| [LOG-002](tasks/LOG-002.json) | in_progress | Connect accepted control flow and data operations needed by a source-written parsing kernel. | none recorded | [pending](evidence/quality/LOG-002.json) |
| [LOG-003](tasks/LOG-003.json) | in_progress | Implement ANVL-source JSON-line parsing, validation, filtering and bounded aggregation. | LOG-002 (in_progress) | [pending](evidence/quality/LOG-003.json) |
| [LOG-004](tasks/LOG-004.json) | in_progress | Deliver the log CLI with an approved minimal streaming host adapter and deterministic output. | LOG-003 (in_progress) | [pending](evidence/quality/LOG-004.json) |
| [LOG-005](tasks/LOG-005.json) | planned | Qualify useful source-written log analysis and publish reproducible results and native handoff. | LOG-004 (in_progress) | not recorded |
| [M0-000](tasks/M0-000.json) | complete | Create an honest v0.4.1 authority-bootstrap bundle from the available v0.4 guide without claiming the unavailable v0.4 hashes. | none recorded | not recorded |
| [M0-001](tasks/M0-001.json) | complete | Establish the governed repository foundation for ANSL development. | none recorded | not recorded |
| [M0-002](tasks/M0-002.json) | complete | Generate dependency-free Rust bindings for the v0.4.1 authority graph. | none recorded | not recorded |
| [M0-003](tasks/M0-003.json) | complete | Validate the task, evidence, target, profile, experiment, authority-context, and slice-completeness schemas as fail-closed authority records. | none recorded | not recorded |
| [M0-004](tasks/M0-004.json) | complete | Generate a rule-to-obligation coverage report and fail the aggregate CI gate on orphaned or stale normative assets. | none recorded | not recorded |
| [M0-005](tasks/M0-005.json) | complete | Create a deterministic command runner with a versioned, fail-closed JSON result envelope. | none recorded | not recorded |
| [M0-006](tasks/M0-006.json) | complete | Establish a separately executable independent-semantics track, frozen seed evaluator, and provenance/overlap dossier before static semantics expand. | none recorded | not recorded |
| [M1-CLOSE-001](tasks/M1-CLOSE-001.json) | complete | Reconcile and close every M1A through M1E rule obligation before M2 activation, repair the milestone gate, resolve implementation and conformance gaps in dependency order, and leave an immutable evidence-bound pre-M2 closure record. | none recorded | not recorded |
| [M1A-001](tasks/M1A-001.json) | complete | Implement the Stage-0 Rust UTF-8 byte source model, deterministic source coordinates, and source-encoding diagnostics with executable conformance claims. | none recorded | not recorded |
| [M1A-002](tasks/M1A-002.json) | complete | Freeze and implement the Stage-0 Rust lossless lexer with Unicode 17 identifiers, nested and documentation comments, trivia, longest-match tokens, normalized literals, stable recovery diagnostics, and bounded deterministic behavior. | none recorded | not recorded |
| [M1A-003](tasks/M1A-003.json) | complete | Freeze and implement the safe Stage-0 immutable full-fidelity green tree, navigable red wrappers, checked builder, opaque allocation identity, and observable path-copy reuse required by the future parser. | none recorded | not recorded |
| [M1A-003R](tasks/M1A-003R.json) | complete | Close the M1A-003 review by making tree conformance inputs implementation-neutral and adding a deterministic freshness gate for derived repository status. | none recorded | not recorded |
| [M1A-004](tasks/M1A-004.json) | complete | Implement the complete Core-0 EBNF as a dependency-free full-fidelity precedence parser with deterministic bounded recovery. | none recorded | not recorded |
| [M1A-005](tasks/M1A-005.json) | complete | Complete the M1A syntax milestone with a dependency-free canonical formatter, syntax round-trip and idempotence properties, and reuse-aware single-edit incremental reparse equivalent to a clean parse. | none recorded | not recorded |
| [M1B-001](tasks/M1B-001.json) | complete | Implement a hermetic bounded module graph with deterministic explicit-import, visibility, re-export, symbol-ID, and scoped Unicode-security behavior. | none recorded | not recorded |
| [M1B-001A](tasks/M1B-001A.json) | complete | Apply the approved package-instance and package-local module tuple correction to the M1B-001 resolver without prematurely adding package-alias syntax. | none recorded | not recorded |
| [M1B-002](tasks/M1B-002.json) | complete | Implement the owner-approved bounded bidirectional Core-0 checked-type boundary with canonical identity, local generic inference, causal diagnostics, typed-hole obligations, recursive-storage validation, and deterministic resource limits. | none recorded | not recorded |
| [M1B-002A](tasks/M1B-002A.json) | complete | Research, pre-register, execute, and validate the owner-gated comparison of shared obligation representations and semantic identity/evolution models before M1B-002 or M1C fixes public identity. | none recorded | not recorded |
| [M1B-003](tasks/M1B-003.json) | complete | Implement exact Core-0 unary and binary operator typing from the normative generated registry, including contextual literals, structural equality eligibility, stable diagnostic precedence, and downstream evaluation/failure metadata. | none recorded | not recorded |
| [M1B-004](tasks/M1B-004.json) | complete | Implement the owner-approved finite Core-0 constant engine over checked types and generated authority, including target-aware values, deterministic cross-module dependencies and cycles, checked failures, poison suppression, and explicit resource limits. | none recorded | not recorded |
| [M1B-005](tasks/M1B-005.json) | complete | Implement the owner-approved bounded Core-0 typed-pattern, qualified-constructor, usefulness, and exhaustive-match phase over canonical checked types and closed variants, with stable diagnostics, witnesses, poison suppression, and deterministic resource limits. | none recorded | not recorded |
| [M1B-005A](tasks/M1B-005A.json) | complete | Compare safe ownership, mutable-value, region, reference-counting, managed-graph, restricted-borrowing, and explicit hybrid memory/access architectures under one frozen cross-profile protocol, then obtain repository-owner approval for the Pareto frontier and the implementation seams M1B-006 and M1B-007 may rely on. | none recorded | not recorded |
| [M1B-006](tasks/M1B-006.json) | complete | Select, obtain owner approval for, and implement the smallest private Core-0 affine move and definite-initialization analysis that preserves explicit take, exact Copy derivation, whole-place moves, conservative control-flow joins, deterministic drop facts, stable causal diagnostics, and bounded checking. | none recorded | not recorded |
| [M1B-007](tasks/M1B-007.json) | complete | Select, obtain owner approval for, and implement the smallest private Core-0 nonescaping read/inout access analysis that enforces projection-aware exclusivity, exact call and match-arm lifetimes, deterministic evaluation, stable diagnostics, and bounded checking without introducing reference values or public lifetime state. | none recorded | not recorded |
| [M1B-008](tasks/M1B-008.json) | complete | Select, obtain owner approval for, and implement the smallest bounded Core-0 effect, contract, and allocation-resource analysis that infers exact closed effects, validates executable contracts, preserves explicit failure/resource boundaries, and materializes stable private facts for M1C without introducing open effect rows, handlers, or public runtime formats. | none recorded | not recorded |
| [M1C-001](tasks/M1C-001.json) | complete | Select, obtain owner approval for, and implement the smallest bounded typed semantic graph that materializes complete checked Core-0 semantics, publishes transport-independent exact identities and importer-facing interface fingerprints, retains explanatory provenance, and exposes deterministic bounded agent projections without freezing compiler-private caches or future protocol formats. | none recorded | not recorded |
| [M1C-002](tasks/M1C-002.json) | complete | Implement the owner-approved complete executable typed-semantic-graph projection and an independent safe-Rust iterative Core-0 reference interpreter with exact runtime values, panic cleanup, allocator and host transcripts, deterministic dimensional limits, portable floating-point observations, and fail-closed outcomes. | none recorded | not recorded |
| [M1C-003](tasks/M1C-003.json) | complete | Implement and honestly measure the owner-approved bounded verified-change CLI vertical: immutable propose, validate, approve, create-only apply, and replay stages; typed transitive capability requirements; a fail-closed pure Core-0 source-to-reference-execution slice; and identical text-patch and semantic-capsule workflows over twelve frozen tasks. | none recorded | not recorded |
| [M1D-001](tasks/M1D-001.json) | complete | Research, owner-approve, specify, and implement a bounded typed Core SSA representation, TSG-to-SSA construction boundary, and fail-closed verifier that preserves Core-0 source authority, explicit effects and resource operations, ownership and drop obligations, panic edges, provenance, determinism, security, and future backend independence. | none recorded | not recorded |
| [M1D-002](tasks/M1D-002.json) | complete | Research, owner-approve, specify, implement, and reproduce a closed executable Core SSA 0.2 program, separate direct iterative SSA interpreter, and semantic-path differential corpus that preserve the complete Core-0 source observation without sharing executable semantics with the primary interpreter. | none recorded | not recorded |
| [M1E-001](tasks/M1E-001.json) | complete | Research, owner-approve, specify, implement, and reproduce a bounded transport-neutral diagnostic report with honest scoped completeness, causal ordering and suppression, typed data-minimized facts, exact verified repair applicability, and pure one-way LSP 3.18 and SARIF 2.1.0 projections. | none recorded | not recorded |
| [M1E-002](tasks/M1E-002.json) | complete | Research, owner-approve, specify, implement, and reproduce a bounded self-describing transport-neutral ANVL compiler-service kernel with a conforming LSP 3.18 stdio facade, exact authority-pinned initialization and document snapshots, strict method availability, analysis-only incomplete programs, public immutable transaction and capability-lineage types, and no M1E-003 application authority. | none recorded | not recorded |
| [M1E-003](tasks/M1E-003.json) | complete | Research, owner-approve, specify, implement, and reproduce bounded semantic slicing, obligation explanation, typed-hole completion, exact semantic-transaction validation, transitive capability-delta reporting, independently authorized atomic in-memory patch application, rollback evidence, and model-independent replay over the M1E-002 compiler-service boundary. | none recorded | not recorded |
| [M1E-004](tasks/M1E-004.json) | complete | Preregister, owner-approve, execute, reproduce, and publish the first 100-task causal ANVL-internal benchmark comparing identical source-only agent workflows with bounded semantic slices, explanations, typed-hole candidates, and verified semantic transactions. | none recorded | not recorded |
| [M1F-001](tasks/M1F-001.json) | complete | Implement, compare, measure, reproduce, and internally accept the owner-approved dependency-free Python M1F-0.1 abstract machine against the existing Rust source and SSA interpreters, evaluate the frozen certificate hypotheses without widening the evidence claim, and preserve the external review packet for RELEASE-001. | none recorded | not recorded |
| [M1F-001R](tasks/M1F-001R.json) | complete | Audit and preregister M1F-001; research and experimentally compare independent executable, semantics-DSL, mechanized, hybrid, and certificate approaches; and present a bounded evidence-backed production proposal for owner decision without changing language or compiler behavior. | none recorded | not recorded |
| [M1F-002](tasks/M1F-002.json) | complete | Implement and reproduce the owner-approved bounded Lean 4 assurance bridge for seven high-risk M1F obligations, with fail-first tests, exact correspondence checks, theorem-killing mutations, explicit trusted-base limits, and no substitution for independent review. | none recorded | not recorded |
| [M1F-002R](tasks/M1F-002R.json) | complete | Audit the completed agent-executable M1F evidence, research assurance resources not covered by the original M1F survey, compare bounded mechanization and verification bridges, run a dependency-free feasibility probe, and preregister a smallest-credible proposal without claiming independent review or installing a new toolchain. | none recorded | not recorded |
| [M1F-003](tasks/M1F-003.json) | complete | Establish a bounded local source-to-outcome vertical-assurance gate over the existing u8 arithmetic execution slice, using real ANVL source, the production front end, source and checked-SSA execution, an independent Python oracle, semantic-coverage-driven source variants, fail-first TDD, and two-host reproduction without widening the language or M1F claims. | none recorded | not recorded |
| [M1F-004](tasks/M1F-004.json) | complete | Implement Decision 0038's bounded checked-source elaboration stage using compact checker-owned facts, structural binder identity, validated executable TSG output, fail-first TDD, independent expectations, mutation controls, and locked/offline two-host reproduction. | none recorded | not recorded |
| [M1F-004R](tasks/M1F-004R.json) | complete | Audit the checked-source-to-executable-TSG gap, research staged lowering architectures broadly from primary and official sources, compare plausible ANVL placements with a frozen dependency-free probe, and preregister the smallest useful locals/control-flow/calls source slice for a later owner-approved implementation without changing compiler behavior or activating M2. | none recorded | not recorded |
| [M2-001](tasks/M2-001.json) | complete | Implement Decision 0040's first versioned target/profile and artifact-metadata slice with fail-first tests, exact input bindings, bounded strict parsing, focused primary-source research, and honest separation of metadata validity from execution authority. | none recorded | not recorded |
| [M2-002](tasks/M2-002.json) | complete | Implement a target-aware checked-source pipeline and the smallest independently validated deterministic Core Wasm emitter from verified SSA, preserving checked arithmetic and complete value/PanicInfo observations through a compiler-private experimental observation encoding. | none recorded | not recorded |
| [M2-003](tasks/M2-003.json) | complete | Harden the first verified-SSA Core Wasm slice with bounded independent validation, exact empty import closure, deterministic hostile-input and semantic differential campaigns, and permanent minimized regressions. | none recorded | not recorded |
| [M2-004](tasks/M2-004.json) | complete | After owner approval of the bounded Component contract, implement a separately pinned WIT/Canonical-ABI projection around the same verified-SSA/Core-Wasm semantic emitter, preserving complete supported outcomes, checked scalar inout and actual ordered host effects. | none recorded | not recorded |
| [M2-005](tasks/M2-005.json) | complete | Implement the owner-approved capability-sealed restricted Core-Wasm host with independent admission, exact grants and revocation, two independently implemented engines, fresh workers, native Windows and Ubuntu containment, bounded resources, stable failure classes, and replayable security/supply-chain evidence. | none recorded | not recorded |
| [M2-006](tasks/M2-006.json) | complete | After exact owner approval, establish the bounded M2 portable backend on a separate provider-operated native ARM64 Linux host using a private GitHub Actions two-builder/two-host crossing matrix, durable hash-bound evidence, honest containment decomposition, and no bare-metal performance overclaim. | none recorded | not recorded |
| [M2-GATE](tasks/M2-GATE.json) | complete | Select the smallest secure and reversible M2 portable-backend architecture through current primary-source research, a frozen competing-design comparison, and executable Core WebAssembly, Component, constrained-runtime, capability, resource, portability, and supply-chain probes before any production backend is implemented. | none recorded | not recorded |
| [M3-001](tasks/M3-001.json) | in_progress | Admit checked native inputs and qualify a closed x86-64 Linux target/tool/private-ABI boundary for the bounded log-delivery native path. | none recorded | [pending](evidence/quality/M3-001.json) |
| [M3-GATE](tasks/M3-GATE.json) | complete | Qualify a reversible native-backend architecture after current dependency requalification, using primary-source research, a frozen comparison and test-first semantic, security, resource, tooling and portability probes before owner promotion. | none recorded | not recorded |
| [NAME-001](tasks/NAME-001.json) | complete | Adopt ANVL, the AI-Native Versatile Language, as the project identity before public release. | none recorded | not recorded |
| [PROCESS-001](tasks/PROCESS-001.json) | complete | Require every new task to use recorded red-green TDD for observable behavior changes or declared validation-first evidence for non-behavioral work. | none recorded | not recorded |
| [PROCESS-002](tasks/PROCESS-002.json) | complete | Record risk-triggered verification gates and define ANVL artifact, interface, transport, cross-build, and publication contracts. | none recorded | not recorded |
| [PROCESS-003](tasks/PROCESS-003.json) | complete | Establish a lifecycle-wide optional agent plane with deterministic validation, security and supply-chain boundaries, and whole-system efficiency evidence. | none recorded | not recorded |
| [PROCESS-004](tasks/PROCESS-004.json) | complete | Adopt a milestone-gated proof-application portfolio with fair comparison, whole-system evidence, and governed issue classification. | none recorded | not recorded |
| [PROCESS-005](tasks/PROCESS-005.json) | complete | Compare established module, package, and hermetic build-system designs and recommend a migration-safe long-term architecture for ANVL. | none recorded | not recorded |
| [PROCESS-006](tasks/PROCESS-006.json) | complete | Audit ANVL design-decision coverage, research material gaps, and establish a risk-tiered machine-checked trigger ledger before M1B-002. | none recorded | not recorded |
| [PROCESS-007](tasks/PROCESS-007.json) | complete | Research and experimentally compare the M1B-002 type-representation and checking strategies deeply enough to make an owner-gated implementation decision. | none recorded | not recorded |
| [PROCESS-008](tasks/PROCESS-008.json) | complete | Complete the project-wide course correction by repairing authority claims, formalizing the verified-semantic-transaction and obligation boundary, moving innovation gates before dependent architecture freezes, and defining the first measurable adoption proof without rewriting sound foundations. | none recorded | not recorded |
| [PROCESS-009](tasks/PROCESS-009.json) | complete | Make agent capability boundaries explicit and fail closed when a task depends on repository-owner authority, genuinely independent review, real users, physical hardware, legal or certification judgment, or external accounts and credentials. | none recorded | not recorded |
| [PROCESS-010](tasks/PROCESS-010.json) | complete | Make current language and toolchain leaders an explicit moving adoption floor while requiring ANVL to test measurable beyond-baseline and first-principles advances before public positioning. | none recorded | not recorded |
| [PROCESS-011](tasks/PROCESS-011.json) | complete | Establish a dated, source-backed survey of how mainstream and AI-forward language ecosystems positioned and delivered AI-assisted development from 2025-01-01 through 2026-08-18, then assign each material competitive gap to an ANVL milestone. | none recorded | not recorded |
| [PROCESS-012](tasks/PROCESS-012.json) | complete | Adopt authority-bounded self-stabilization where ANVL state can safely converge, audit older computing concepts for evidence-backed modern value, assign every selected concept to an executable milestone, and reject concepts whose original assumptions conflict with ANVL authority, safety, or simplicity. | none recorded | not recorded |
| [PROCESS-013](tasks/PROCESS-013.json) | complete | Search broadly across historically constrained or underused ideas in programming languages, compilers, verification, interaction, concurrency, runtimes, operating systems, databases, AI, and software evolution; record what changed; and convert only the strongest combinations into owned, falsifiable ANVL experiments. | none recorded | not recorded |
| [PROCESS-014](tasks/PROCESS-014.json) | complete | Create one readable, non-authoritative design handbook linking current accepted choices, implementation evidence, reasoning, limitations and revisit triggers; enforce reference and review freshness through the existing repository gate. | none recorded | not recorded |
| [PROCESS-015](tasks/PROCESS-015.json) | in_progress | Make the existing indexed-write allocation qualification a live aggregate gate, require per-slice quality review, and audit process enforcement gaps without claiming unimplemented automation. | none recorded | [pending](evidence/quality/PROCESS-015.json) |
| [PROCESS-016](tasks/PROCESS-016.json) | in_progress | Close the process-audit gaps and qualify high-risk existing feature slices through evidence reconciliation, test-first enforcement and measured improvements before further feature expansion. | none recorded | [pending](evidence/quality/PROCESS-016.json) |
| [PROCESS-017](tasks/PROCESS-017.json) | in_progress | Audit self-confirming and vacuous test patterns, strengthen confirmed weak checks, and require oracle/fault-sensitivity evidence at future slice qualification. | none recorded | [pending](evidence/quality/PROCESS-017.json) |
| [PROCESS-018](tasks/PROCESS-018.json) | in_progress | Make the concurrency and soundness comparison actionable, audit planned language capabilities and cross-cutting designs, consolidate document navigation and reusable pressure-test/compiler-testing/migration processes, carry forward source-backed migration lessons and language-selection capability requirements at named consumer gates, and perform the owner-requested line-by-line documentation review with explicit coverage and unresolved findings. Finish audit dispositions, detect unlinked Markdown drift, and generate one cascading progress dashboard from existing task, quality, feature and application owners. | none recorded | [pending](evidence/quality/PROCESS-018.json) |
| [RELEASE-001](tasks/RELEASE-001.json) | in_progress | Obtain a genuine independent technical review of the fixed release candidate and M1F semantic-assurance packet before ANVL's first public release or any independent-review or independent-reproduction claim. | M7-GATE (no task card); ADOPT0 (no task card) | [pending](evidence/quality/RELEASE-001.json) |
| [SRC-COORD-001](tasks/SRC-COORD-001.json) | complete | Define deterministic source coordinates and bind every source-level lexical policy to its stable diagnostic before implementing the source reader. | none recorded | not recorded |
| [UPGRADE-001](tasks/UPGRADE-001.json) | complete | Requalify the dependency integration at 5f676832363f674f7521ef8674cf125d3634f9a8 before starting M3-GATE, preserving completed M2 evidence at its original immutable revisions. | none recorded | not recorded |

</details>

<details>
<summary>Recorded quality reasons (not a fresh qualification run)</summary>

### LOG-002 — pending

[evidence/quality/LOG-002.json](evidence/quality/LOG-002.json)

LOG-003 changes the broad A1 input inventory. Completed receipt preserved in experiments/log-cli-001/a1-history/LOG-002.json and below; changed-input requalification is pending, not a demonstrated A1 regression.

### LOG-003 — pending

[evidence/quality/LOG-003.json](evidence/quality/LOG-003.json)

Framing successor retains its dated scoped27checks/188pairs/10intended assertion kills per host and75 receipts. LOG004 startup-successor now qualifies ANVL-owned workspace storage under explicit diagnostic allowances, not the live driver. Complete stream integration, actual commands/whole-stream physical resources and broad A1/P03/current-tree qualification remain incomplete. Existing defaults/accounting are unchanged; historical broad receipts are not relabeled current.

### LOG-004 — pending

[evidence/quality/LOG-004.json](evidence/quality/LOG-004.json)

Private Linux and Windows file/pipe launchers have scoped evidence. Query/profiling, three-workload capacity and bounded performance approvals are resolved at their recorded scopes. Original-limit full acceptance is still unqualified; temporary-profile7/16/full-line success and retained runtime physical-copy savings do not change logical work or permanently adopt a profile. Larger-stream/cross-host qualification, applicable exclusions, measured stable profile, build-from-empty and current A1/P03/full LOG005 gates remain. No completion inferred from component counts.

### M3-001 — pending

[evidence/quality/M3-001.json](evidence/quality/M3-001.json)

Part30 qualifies the explicit hidden static copy leaf and all seven source aggregate-read fixtures at O0/O2:26 primitive rows/five faults;80 normal rows/four wrong artifacts caught. All18 source objects reused unchanged and part29 failed receipt preserved. Guard-map and receipt-symlink review corrections validated; no ambient libc. Dated46 Windows/48 Ubuntu ordinary checks reused, not native Windows. Explicit scratch is not measured physical peak/stack/accounting or real log4096-record capacity. Needed aggregate calls/update/copyback/hosts, production artifact/reproducibility/accounting/containment and original LOG005 gates remain. Goal active; see native-memory-runtime-part30-results.json and native-contract-results.json.

### PROCESS-015 — pending

[evidence/quality/PROCESS-015.json](evidence/quality/PROCESS-015.json)

LOG-003 changes the broad A1 input inventory. Completed receipt preserved in experiments/log-cli-001/a1-history/PROCESS-015.json and below; changed-input requalification is pending, not a demonstrated A1 regression.

### PROCESS-016 — pending

[evidence/quality/PROCESS-016.json](evidence/quality/PROCESS-016.json)

LOG-003 changes the broad A1 input inventory. Completed receipt preserved in experiments/log-cli-001/a1-history/PROCESS-016.json and below; changed-input requalification is pending, not a demonstrated A1 regression.

### PROCESS-017 — pending

[evidence/quality/PROCESS-017.json](evidence/quality/PROCESS-017.json)

2026-09-26 Rust-suite follow-through passes on Windows and Ubuntu (595 passed, 10 ignored each), with 14 detected/restored Windows fault controls and clean formatting/Clippy. Full aggregate exits 1 at the previously known core-SSA hash mismatch for crates/anvl-ssa/src/lib.rs, before later stages. M1F exact test-line evidence is also stale but remains within its budget; earlier P03 qualification remains open. No frozen pins were refreshed. See experiments/process-017/follow-through.md; earlier audit evidence remains historical.

### PROCESS-018 — pending

[evidence/quality/PROCESS-018.json](evidence/quality/PROCESS-018.json)

2026-09-26: Approved Decision 0048 is implemented in authority 0.3.3, typing/constants/effect facts, existing source lowering and both typed execution engines. Final Windows workspace: 593 passed, 10 ignored; focused Ubuntu: 22 passed, 2 ignored; clippy, bindings, schemas and 47 type-conformance cases pass. Full scripts/check.ps1 exits 1 at core-ssa-001: the recorded production hash for crates/anvl-ssa/src/lib.rs is stale. Historical receipts and authority pins are preserved, not silently rebound. Current-input experiment/conformance qualification, unit/indexed-inout source gaps, LR12/LR17/presentation repairs, LR19 before reuse and P03 remain open. Bounded implementation is not full PROCESS-018 completion, wider backend support, performance qualification or certification. No commit or push. See shift-implementation.md and shift-validation.txt under experiments/process-018.

### RELEASE-001 — pending

[evidence/quality/RELEASE-001.json](evidence/quality/RELEASE-001.json)

Genuine independent pre-release review remains outstanding.

</details>

## Language features

Owner: [feature inventory](research/language-feature-inventory-2026.md#normalized-feature-coverage). Bounded support is not universal support; proposed probes are not executed tests.

- **B — bounded executable evidence:** a named source workload works on its tested
  path. This does not generalize to every type, combination or backend.
- **L — specified/layered:** present in the accepted core or individual compiler
  layers, but broad source-to-execution coverage is not established here.
- **D — deferred direction:** explicitly outside the current core or deferred by
  existing design records. This is not permanent rejection.
- **U — unassessed:** this survey does not establish an accepted, complete ANVL
  solution. It is not proof that no relevant code exists anywhere in the repository.

Mixed entries separate an existing foundation from a missing broader capability.
Do not turn these labels into a readiness percentage.

Evidence keys used below:

- **G:** [normative graph](spec/spec-graph.json),
  [grammar](spec/grammar/core0.ebnf) and the historical
  [guide](anvl_unified_development_guide_v0_4.md), read with accepted patches.
- **E:** [current source elaborator](crates/anvl-elaborate/src/lib.rs),
  [while witnesses](crates/anvl-elaborate/tests/source_while.rs),
  [array witnesses](crates/anvl-elaborate/tests/source_arrays.rs), and
  [record/text witnesses](crates/anvl-elaborate/tests/source_records_text.rs).
  Bounded while, fixed Copy-array and non-generic record/text paths now execute
  through reference/SSA. This corrects the original survey's stale exclusions;
  it does not establish general loop/match/generic/callable support or backend
  parity. Grammar and hand-built IR acceptance are not source execution evidence.
- **V:** [telemetry source workload](examples/telemetry-validation/README.md),
  [delivery results](experiments/delivery-vertical-001/results.json) and
  [host execution tests](crates/anvl-host/tests/delivery_vertical.rs).
- **T:** [type-checker evidence](experiments/type-checker-001/results.json),
  [module evidence](experiments/module-system-001/results.json) and
  [pattern research](experiments/pattern-usefulness-001/research.json).
- **M:** [memory alternatives](experiments/memory-model-001/results.json),
  [affine flow](experiments/affine-flow-001/README.md) and
  [access model](experiments/access-model-001/README.md).
- **R:** [effects/contracts/resources](experiments/effect-contract-resource-001/results.json).
- **H:** [handbook dimensions and open questions](DESIGN.md), including backend,
  tooling, recovery, interoperability and release boundaries.

34 tracked capability rows. Prospective ideas and shared experiments remain in the [comparison register](research/feature-comparison-and-prospects-2026.md) and [design audit](research/feature-design-evidence-audit-2026.md).

| ID | Programmer capability; useful comparators | ANVL status and evidence | Smallest useful coverage probe |
| --- | --- | --- | --- |
| F01 | Bindings, arithmetic, conditions, direct functions; all surveyed families | B for the delivered scalar subset; L for the larger operator/type surface (G, E, V). | Boundary arithmetic and lazy conditional execution, with overflow and wrong-type negatives. |
| F02 | Repetition, early exit, iteration; Rust, C, Python, Go | B for source while, nesting, mutation and zero iterations on reference/SSA; L for other grammar forms; no general iterator/for capability established (G, E). | Extend the bounded scan with every claimed early-exit form and ownership/failure interactions. |
| F03 | Records, variants, tuples, destructuring and exhaustive matching; Rust, OCaml, Haskell, Scala | B for non-generic Copy-record source paths and authenticated fixed Copy stream-enum matching/payload bindings; L for general variant/match/generic forms. The stream SSA slice requires a final irrefutable arm; layered admission is not complete source coverage (G, T, E; [scoped audit](experiments/process-018/anvl-basics-audit-002.json)). | Parse a record/variant command and handle every case; reject a missing case. |
| F04 | Fixed arrays, slices, growable sequences, maps and sets; C, Zig, Python, JavaScript | B for fixed Copy-array literals, indexing, writes and tested calls on reference/SSA; U for a complete dynamic-collection API (G, E, H). | Extend bounded-buffer evidence to a frequency map; bounds, allocation, retention and copyback failures. |
| F05 | Text, bytes, Unicode, formatting, regex and binary packing; Perl, Python, PHP | B for decoded text literals, moves/equality and LOG-local unsigned decimal conversion; U for a general processing library. The [granular audit](experiments/process-018/anvl-text-numeric-audit-004.json) separates application helpers from public APIs and fresh execution (G, E, H). | UTF-8 log parser plus binary round-trip; invalid encoding and size limits. |
| F06 | Numeric range/precision, decimal/big integers, vectors; C, C++, JavaScript, Python | B for tested unsigned scalar widths, checked operations and bounded shifts; L for broader signed/float source rules despite runtime IR support, U for broad numeric-library coverage. See the [granular audit](experiments/process-018/anvl-text-numeric-audit-004.json) for exact limits (G, E, H). | Money arithmetic and wide-integer round-trip with explicit rounding/overflow. |
| F07 | First-class functions, closures/captures, higher-order APIs; Rust, JavaScript, Ruby, Haskell | L for function-type notation; U for a complete callable/capture solution. Direct declaration calls execute, but the source signature filter excludes function-valued parameters/results (G, E). | Capturing callback used by a collection operation; escaping/lifetime negatives. |
| F08 | Generators, lazy sequences and comprehensions; Python, JavaScript, Haskell | U for general sequence/callback APIs. Existing LOG stream stepping and selection/fold helpers are bounded building blocks, not generator, iterator-cleanup or fusion qualification (G, E, H). | Streaming transform of input larger than available memory with early termination. |
| F09 | Named/default/variadic arguments and ergonomic API calls; Python, Kotlin, Ruby | U for these conveniences; core direct calls are not equivalent coverage (G, E). | Configurable API with defaults; compare source size, ambiguity and diagnostics. |
| F10 | Encapsulation, construction and composition; C#, Java, Swift, Ruby | B for bounded record initialization, Copy-value independence and record/array composition; L for field-visibility syntax, with public record source export still rejected; U for a usable opaque public API or complete object model (G, E, T). | Stateful component with private invariants and a public operation API. |
| F11 | Methods, properties and extensions; C#, Swift, Kotlin, Scala | U beyond record-field syntax and free functions (G). | Extensible domain API; compare free functions, methods and extension resolution. |
| F12 | Interfaces, traits, protocols and constrained polymorphism; Rust, C#, Swift, Go, Haskell | D for traits; L for explicit generics without a claim of this broader abstraction (G, T, H). | Two storage implementations consumed by one generic client. |
| F13 | Runtime polymorphism, plugins and heterogeneous collections; Java, C++, TypeScript, Elixir | D for dynamic dispatch; U for a complete plugin/object protocol (G, H). | Runtime-selected provider with an explicit allocation and failure contract. |
| F14 | Class inheritance, overriding, mixins and delegation; C++, C#, Ruby, PHP | U: no class/inheritance production in the current grammar (G). | Port a small hierarchy; compare inheritance, delegation and composition fairly. |
| F15 | Generic reuse, inference and specialization; Rust, Java, OCaml, Zig | B for existing monomorphic local inference witness; L for bounded generic checking, not source generic execution/specialization; implicit generalization and trait constraints excluded in Core-0 (G, T, E). | One generic algorithm instantiated at two types, including a rejected misuse. |
| F16 | Structural/union typing, narrowing and nullable values; TypeScript, Kotlin, Scala | L for nominal/Option and structural tuple/array/function contracts; U for broader structural-record/subtyping/narrowing mechanisms (G, T). | Validate an external JSON-shaped value and narrow safely without unchecked casts. |
| F17 | Advanced type relations, associated types, GADTs and type-level computation; Rust, OCaml, Scala, Haskell | U beyond the bounded core type system; traits remain D (G, T, H). | Typed expression evaluator or typed pipeline; measure proof burden and checker cost. |
| F18 | Modules, visibility, namespaces and abstraction boundaries; OCaml, Java, Rust, Perl | L with module-checking evidence; not a complete package ecosystem (G, T, H). | Multi-module API with private implementation, aliases and dependency errors. |
| F19 | Ownership, borrowing and alias control; Rust, C++, Swift | L for affine/read/inout foundations and bounded execution cases (M, E). | Mutate through a scoped access; reject conflicting access and use after move. |
| F20 | Deterministic resource cleanup; C++, Zig, Python, Go | L for built-in infallible affine drops and panic unwinding; D for custom destructors; U for general user-facing cleanup (G, M, H). | Acquire two resources; verify release on success/failure; separately qualify cancellation and abort boundaries. |
| F21 | Shared/cyclic data and automatic memory management; Java, C#, OCaml, Swift | D for broader memory families; existing directions are not production support (M, H). | Cyclic object graph with bounded retention and reclamation measurements. |
| F22 | Low-level layout, pointers, FFI, atomics and freestanding use; C, C++, Zig | D for general unsafe/FFI; experimental backend bridges do not supply a general source facility (G, H). | Call a small C ABI and round-trip a layout; isolate unsafe authority and target assumptions. |
| F23 | Recoverable failure, absence, exceptions and propagation; Rust, Java, Python, Zig | L for Option/Result, propagation and failure distinctions; exceptions D (G, R, E). | Failing multi-step operation with typed recovery; preserve distinct resource aborts. |
| F24 | Contracts, effects and explicit authority | L with bounded contract/effect machinery (G, R); broader effect systems D. | Pure API calling an I/O operation must fail checking; contract violation must be observable. |
| F25 | Async tasks, structured concurrency and cancellation; C#, Swift, Kotlin | D for async/concurrency; compiler service cancellation is not source-language async (G, H). | Concurrent requests with timeout, cancellation and no leaked children/resources. |
| F26 | Channels, actors, isolation and synchronization; Go, Elixir, Erlang | D for actors/concurrency (G, H). | Bounded producer/consumer with backpressure, race and deadlock controls. |
| F27 | Supervision, restart, distributed recovery and upgrade | D for supervisors; U for general application-level recovery (G, H). | Inject worker failure and stale state; prove stated recovery bounds and authority preservation. |
| F28 | Compile-time computation, macros and derivation; Zig, C++, Rust, Scala | L for bounded constant evaluation; D for general macros/reflection (G, H). | Derive a serializer; measure expansion limits, diagnostics and reproducibility. |
| F29 | Reflection, annotations and dynamic adaptation; C#, Java, PHP | D for reflection; U for a complete metadata/derivation API (G, H). | Schema-driven serialization without unchecked type assumptions or ambient capabilities. |
| F30 | Files, processes, networking, databases, time and cryptography | U for a supported general-purpose library suite; explicit host boundaries exist (H). | Small file-processing CLI and bounded HTTP service with explicit permissions. |
| F31 | Packages, dependency resolution, publishing and compatibility | D for a package registry/stable ABI; repository supply-chain controls are not an ANVL package manager (G, H). | Hermetic two-package application with a reproducible dependency update and rollback. |
| F32 | Formatting, diagnostics, debugging, tests, REPL and editor workflows | B/L for specific tooling paths; U for a complete everyday developer experience (H). | Build, diagnose, repair and debug a failing source program from a clean environment. |
| F33 | Native, portable, embedded and host-language integration | B for delivered portable workload; native routes experimental and production native work still planned (V, H). | Same source workload on each claimed target, with startup, size and memory measurements. |
| F34 | AI-readable structure, safe edits, reproducible repair and recovery | B for bounded service/workflow evidence, not demonstrated universal AI advantage (H). | Frozen edit tasks, independently scored correctness, exact token usage when available and stale-edit negatives. |

## Native compiler roadmap

Owner: [accepted architecture proposal](experiments/native-backend-001/proposal.md#ordered-implementation-slices-after-approval). A slice without a task card is roadmap-only, not implemented or qualified. Existing cards take over its status automatically.

| Slice | Task status | Depends on | Deliverable and exit condition |
| --- | --- | --- | --- |
| M3-001 Native contract/admission | [in_progress](tasks/M3-001.json) | accepted 0044 | Bounded target/SDK/internal-ABI and result contracts, compatibility/unsupported diagnostics and closed tool adapter. Test missing/stale/escaped SDKs, bool/integer ambiguity, identity and authority controls before any lowering. Public schema/ABI decisions still require explicit approval. |
| M3-002 Scalar native vertical | roadmap only (no task card) | M3-001 | Production verified-SSA-to-conservative-LLVM for the approved scalar subset; compile/link/run on declared x86-64 Linux profile. Complete source/SSA/independent/native equality, guarded failures, O0/O2 and valid-but-wrong controls pass. |
| M3-003 Calls, inout and aggregates | roadmap only (no task card) | M3-002 | Versioned private call/panic/copyback/layout contract and production lowering; actual offset/stride/alignment queries and value-preserving faults qualify it. Reject unsupported alias/FFI/unwind shapes. |
| M3-004 Restricted native host/runtime | roadmap only (no task card) | M3-003 | Explicit capability/runtime profile, independently recorded effects, partial I/O and panic prefixes; hostile-input/process containment, resource ceilings and fail/reap controls. No general networking/FFI/concurrency implied. |
| M3-005 Source debug and reproducibility | roadmap only (no task card) | M3-003; M3-004 for host traces | Actual source PC/line/backtrace/variable and PanicInfo maps, deterministic diagnostics/cache admission and same/different-root rebuild tests; provenance-loss/stale-debug controls. Not just SSA line-1 markers. |
| M3-006 SDK/cross-target qualification | roadmap only (no task card) | M3-004, M3-005 | x86-64/AArch64 Windows/macOS/Linux per-target SDK/license closure, object/link/execution and target-specific ABI/debug evidence. Account for missing SDK/host cells explicitly; acquire authority for external hosts/services as needed. Object-only or emulated evidence cannot silently earn native tiers. |
| M3-007 Optimization/assurance closure | roadmap only (no task card) | M3-002 through M3-006 | Supported translation-validation checks, generated semantic-path/metamorphic fuzzing with reductions, directed UB/fault controls, representative compile/runtime/memory budgets and full M3 audit. Revisit alternatives where evidence changes. All guide target/tier gates accounted for before declaring M3 complete; RELEASE-001 unchanged. |

## Proof-program portfolio

Owner: [guide portfolio](anvl_unified_development_guide_v0_4.md). These are intended validation workloads and earliest eligible stages, not implemented-program counts. Active application status is above; later applications need their own scoped tasks.

| Reference program | First bounded slice | Primary proof surface | Earliest stage |
| --- | --- | --- | --- |
| Everyday AI-assisted CLI | File/configuration processing, deterministic tests, useful native or interpreted command | Language ergonomics, diagnostics, agent repair, startup, memory, size | M1C/M1E |
| Portable component system | Sandboxed plugin host plus independently built WebAssembly Components | Capability security, versioned interfaces, composition, portable deployment | M2 |
| Native backend service | HTTP/JSON service with persistence, observability, load and failure tests | Native backend, networking, concurrency prerequisites, deployment cost | M3 |
| Drop-in native library | Compression, serialization, parsing, or image operation callable through generated C and language bindings | ABI/FFI, zero-copy boundaries, packaging, incremental adoption | M3 |
| Embedded transactional database | Page store, index, transaction log, crash recovery, and bounded query subset before server or distributed features | I/O semantics, allocation, durability, fuzzing, recovery, performance | M3 core; M6 concurrency |
| Self-hosted compiler and integrated toolchain | ANVL frontend plus one executable for run, check, test, build, package, watch, and explain workflows | Expressiveness, bootstrap, incremental analysis, Bun-like integrated experience without JavaScript-compatibility scope [R112] | M4/M5; M7 packaging |
| Freestanding kernel or unikernel | QEMU boot, allocator, interrupts, tasks, syscalls, filesystem, and selected virtual devices rather than a Linux-compatibility claim | Bare metal, strict provenance, unsafe boundaries, atomics, drivers, reproducible system images [R115] | M6 after required gates |
| Embedded real-time controller | Sensor, control, or audio pipeline on simulation and at least two boards with fixed memory and deadline/power evidence | MMIO, interrupts, DMA, memory pools, timing, energy, OTA and hardware portability [R116] | M6 after required gates |
| Distributed message system | Three-node persistent queue with replication, partitions, leader loss, replay, duplicate handling, and backpressure | Memory model, cancellation, consensus, networking, partial failure, observability [R117] | M6/M7 after concurrency gate |
| Numerical or ML pipeline | Image/tensor or small inference workload progressing from scalar to SIMD and validated accelerator lowering | Numeric semantics, layouts, vectorization, device transfer, Python/native interop [R109] | M6 experimental pack |
| Convention-based web platform | Generated application with routing, models, migrations, validation, templates/JSON, authentication, jobs, tests, and deployment | Rails-like productivity, secure defaults, packages, database integration, operations [R114] | M7 |
| Native mobile/desktop application | Offline-first inventory or notes application with lifecycle restoration and native packaging | UI state, callbacks, platform bridges, resource limits, accessibility, form factors [R118] | M7 |
| Agent migration and maintenance system | Translate, verify, and maintain a real Rust, Go, or TypeScript component through the Foreign Semantic Graph | Semantic migration, structural patches, cross-language adoption, agent-independent replay | M1E substrate; M7 product |

## Ecosystem path

Owner: [ANVL / FORGE / Performance Lab path](experiments/process-018/ecosystem-validation-path.md). Planned integration is not an implemented product or authorization to change other repositories.

Build a useful, versatile language and a coherent development experience, then
improve both through real applications and independently checked measurements.
The goal is demonstrated capability and worthwhile tradeoffs across workloads,
not a claim that one language or implementation wins every job.

| Project | Intended responsibility | Boundary |
| --- | --- | --- |
| ANVL | Express programs; compile and execute them with defined semantics, resource behavior and useful diagnostics. | A working application must exercise ANVL source, not hide its algorithm in the host implementation. |
| FORGE | Offer consistent project, environment, dependency, build, test, diagnosis and packaging workflows across supported languages. | Language-independent, not JavaScript-only or ANVL-only. Preserve native ecosystem semantics and escape hatches; unsupported capabilities stay explicit. No commands or adapters are implemented by this plan. |
| Performance Lab | Measure applications and toolchains, investigate failures and costs, and verify candidate improvements. | Measurements inform decisions; they do not supply their own correctness oracle or authorize autonomous repair. |

The projects should remain independently usable. Neither FORGE nor a Performance
Lab rewrite becomes a prerequisite for current ANVL delivery. Eventually porting
useful Lab/tooling components to ANVL is a dogfooding direction, subject to the
[migration review](CONTRIBUTING.md) and
[incremental bootstrap decision](spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md),
not an immediate full rewrite. FORGE is a working name, not a branding clearance.

1. **Finish the existing developer alpha.** Follow the
   [application plan](experiments/log-cli-001/plan.md): qualify prerequisites and the complete
   log-analysis kernel, then streaming I/O, shared modules, the second CSV workload
   and the documented developer journey. Its frozen acceptance rows and platform
   scope remain unchanged; research completion is not application completion.
2. **Close one measured feedback loop.** After the required source and I/O support
   exists, scope a Lab measurement of an actual ANVL workflow and a small ANVL
   consumer, such as processing recorded measurements. Compare with the incumbent
   using independent expected outputs. Retain a reproducible baseline, a finding,
   a bounded change and its verification, or a justified rejection of that change.
   Keep measurement collection independent of the ANVL component being evaluated.
3. **Validate a small cross-language FORGE workflow.** Start with reproducible
   setup/build/test/measure operations over existing tools. Before claiming
   cross-language support, exercise ANVL plus a contrasting established ecosystem
   selected at the experiment checkpoint, not only JavaScript variants. Compare
   against each ecosystem's ordinary workflow, including overhead, diagnostics,
   locking, offline behavior and interrupted-operation handling. Treat consistent
   commands as an interface hypothesis, not evidence that underlying models match.
4. **Expand by a different demand.** Use the accepted
   [application portfolio](spec/decisions/0010-staged-proof-application-portfolio.md):
   services, database, integrated toolchain, web platform, kernel/embedded,
   distributed, numerical and other workloads after their prerequisites. Select
   the next useful vertical slice for the new capability or interaction it tests;
   do not start all applications together. Reuse the same measurement and evidence
   workflow without making that workflow the sole judge of correctness.
5. **Validate use and maintainability.** Preserve the alpha plan's real-user
   checkpoints and the existing [release review](tasks/RELEASE-001.json).
   Test clean setup, explanation/debugging, upgrades and recovery with users and
   bounded agent evaluations as separately authorized. Self-hosting, broad adoption,
   certification and universal performance remain separate, unproven outcomes.

The alpha and release checks retain their existing task mapping. New cross-project
integrations and ports do not yet have executable task scopes. Before executing
one, its owning repository needs a bounded task, responsible integrator, interfaces,
allowed inputs/actions, independent oracle, budgets and exit criteria. This map
adds no parallel tracker or changes to other repositories.
Independent preparation can overlap within CONTRIBUTING's work-in-progress limits.

For each slice use the existing cycle: real need, fixed acceptance examples,
decision-changing comparison where needed, behavioral TDD, integration and
measurement, then a recorded disposition and regression protection. Keep failed
and inconclusive candidates. Route fixes to the narrowest responsible layer:
application, library, compiler, runtime, tooling or language design. New semantic
or authority choices retain their approval gates.

### Application-to-language feedback carry-forward

Added 2026-10-05: [Sun's application-feedback example](research/languages/sun.md)
reinforces the existing cycle above. In each application's existing results or
upgrade record, retain the exact compiler/library/target, minimal reproduction,
workaround and measured cost, responsible language/library/tool/host layer, and
resolution or reopen trigger. Link the owning issue/experiment rather than create
a parallel tracker. At a relevant packaging upgrade include native linker/ABI
versions; at a tutorial change prefer tested source examples over drifting copies.
These are review duties for actual friction, not a new mandatory trial, another
LOG-005 gate, or permission for a Lab/FORGE rewrite.

### Convex-informed results-service candidate

Added 2026-10-01: the [Convex ecosystem research and unrun comparisons](research/languages/typescript.md#convex-ecosystem-follow-through--2026-10-01)
refine the existing database/web-service portfolio and possible Performance Lab
feedback loop. A future bounded results service could submit a synthetic run,
commit its pending analysis job atomically, recover interrupted work and update
a live result view through an isolated analysis component. Compare ordinary
queries/polling and explicit transactional job state first; the dossier owns
the alternatives, independent histories, failure controls and cost measures.

Current alpha closure stays first. Activate only after the required source,
host, storage and (when used) concurrency support has evidence and a real
consumer is selected. The owning repository still needs its bounded task and
cross-project authority. No Convex dependency/service, Lab implementation or
FORGE deployment is created here. Stateful components and durable workflows are
candidates, not mandatory language machinery or universal self-stabilization.

### Comparators for the existing application sequence

The October 1 [application ecosystem deep dive](experiments/process-018/ecosystem-comparison.md) adds
source-backed alternatives and unrun tests to this sequence, without starting
another portfolio. At the first resource-owning library consumer, use the shared
ZIO/Cats Effect/Effect composition comparison. For the cross-language FORGE slice,
compare ordinary pinned commands and explicit manifests with Dagger-style execution
graphs and Encore-style application models. Keep source-derived requirements
separate from grants, expose local/provider differences and test a native-tool exit.

For the results-service candidate, compare explicit transactional job state with
Temporal/Restate-style durable work and Convex/SpacetimeDB operation boundaries.
Add Zero-style optimism, Orleans-style actors or Materialize-style maintained
views only when the actual consumer needs their responsiveness, state ownership
or repeated-query benefit. Test each addition separately. The shared dossier
owns exact alternatives, independent histories, negative controls and costs.

The new requirements distinguish acknowledgement from authoritative observation,
include replay after code/schema changes and deduplication expiry, test revocation
and client-data retention, and measure cold reconstruction as well as steady work.
Benchmark samples must represent genuine identified execution, never cached output
relabeled as new measurements. No new toolchain, database, scheduler or service
is selected; alpha remains first and cross-project implementation still needs
its own bounded task and authority.

### Hybrid testing consumer gate

The October 1 [TesterArmy e2e comparison](experiments/process-018/ecosystem-comparison.md#hybrid-application-testing)
adds an optional application/FORGE testing route, not language machinery or an
alpha dependency. Activate when a real supported interface needs adaptable
journey tests; keep the current CLI's deterministic public-command tests and do
not invent a UI or adapter for this study. Compare ordinary scripts, live hybrid
steps and checked replay using identical fixed outcomes and required paths.
The shared review owns independent state fixtures, hidden faults, cost measures,
replay/authority limits and stop criteria. Performance Lab could measure those
trials, but its measurements cannot be their sole correctness oracle. Agent
workarounds must not hide broken required interactions. Cross-project execution, dependencies and
model usage still need the consuming task's scope and authorization. No trial ran.

### Agent tooling consumer gates

The October 2 [agent-engineering review](experiments/process-018/agent-engineering.md) assigns all eighteen
suggestions to existing B6-B10 owners and five shared, unrun comparisons. Reuse
durable jobs and hybrid testing above rather than creating parallel projects.
Context/memory/routing activates at the next authorized B8 usability trial;
tool authority/recovery at a changed action boundary; spend/privacy at the first
metered or sensitive-data consumer. Serving/cache/speculation requires a measured
bottleneck and actual provider/runtime control. Model training or a production
canary requires its own demonstrated need, data authority and release/rollback
scope. These are triggers, not newly opened implementation tasks.

Language/runtime foundations remain in ANVL; workflow, context and memory policy
belong in libraries/tools; model-serving optimization belongs to the serving
implementation. Agent logic, tool execution and storage have distinct authority
and lifecycle responsibilities, but need not be separately deployed. Compare a
single bounded process before distributing them. Independent storage maintenance
must not gain tool credentials or rewrite approval/effect history.

Finish the current alpha first. Later Lab/FORGE consumers may evaluate these
mechanisms under the existing cross-project scope gate; neither a Lab rewrite
nor a custom agent infrastructure stack is a prerequisite. All new comparisons
remain unrun, with no claims of model productivity, security or cost improvement.

## Ownership and limits

Use [DESIGN.md](DESIGN.md) for the full document map, accepted decisions and research. Update status, scope and evidence in the linked owners, then review and regenerate. This generator does not approve decisions, infer completion from test counts, execute programs, reconcile contradictory claims or prove evidence remains valid. Those remain explicit review and qualification duties.
