# B7 host and foreign-boundary review

PROCESS-018, 2026-09-29. **Status: finite B7 review complete; development gates remain.**
The preregistration below preceded code and results; the dated synthesis follows it.
Research comparison only: no new ANVL syntax, wire format, ABI or capability.
The finite B7 review concerns F16/F22/F24/F29/F30/F33 and P07; B5/B6 own shared
lifetime/failure obligations and B9/B10 own deployment/qualification.

## Sources and evidence scope

Primary sources accessed 2026-09-29, selected sections only. These rolling pages
are explanatory evidence, not a frozen toolchain or complete language review.

| Source / inspected scope | Useful mechanism, limitation and ANVL implication |
| --- | --- |
| [Rust Nomicon FFI](https://doc.rust-lang.org/nomicon/ffi.html): signatures, callbacks and unwinding | A safe wrapper must establish foreign preconditions. Asynchronous callback teardown must prevent later use; foreign threads require synchronization. C and C-unwind are not interchangeable, and panic=abort still aborts. Inference: lifetime, thread, allocator and failure policy belong in each binding contract, not just its function signature. |
| [.NET native interop guidance](https://learn.microsoft.com/en-us/dotnet/standard/native-interop/best-practices): source-generated declarations, settings, handles and bool | Explicit signatures/encoding and resource-owning handles reduce ambiguity; the documented default Windows BOOL and C/C++ bool mapping differs in width. Inference: generation helps repeatability, but cannot invent a missing target/resource contract. No .NET execution or universal C bool-width claim. |
| [Go cgo](https://pkg.go.dev/cmd/cgo): passing pointers and runtime checks | Retained Go pointers require permitted pinned storage; strings/slices have additional restrictions. Incorrect escape annotations can corrupt memory. Inference: a collector does not remove lifetime obligations at a foreign boundary. No Go build or collector cost comparison. |
| [Component Canonical ABI](https://raw.githubusercontent.com/WebAssembly/component-model/main/design/mvp/CanonicalABI.md): load_string/load_list/record layout | Encoding, bounds, alignment and element-size arithmetic are explicit at lifting boundaries. This rolling design is broader than ANVL's approved primitive-only synchronous profile. Its bool rules are not assumed by the custom probe below. |

Historical continuity: C's small-machine origins and later portability goals are
already scoped in [C](../../research/languages/c.md); descriptor/stride and
business-record constraints are in [Fortran](../../research/languages/fortran.md)
and [COBOL](../../research/languages/cobol.md). Managed/native and actor interfaces
are covered in [managed screening](managed-screening.md),
[systems screening](systems-screening.md) and
[actor/host screening](actor-host-screening.md). Their mechanisms overlap; do not
add one ANVL mechanism per language. The above modern guidance does not establish
historical adoption causes.

## Current ANVL boundary and reused evidence

- [Decision0041](../../spec/decisions/0041-bounded-typed-component-projection.md)
  approves a bounded synchronous typed Component projection, not general resources,
  re-entry, async, pointers or new string/list transfer. WIT is not authority.
- [Decision0042](../../spec/decisions/0042-capability-sealed-restricted-host.md)
  requires byte admission, exact external grants, engine limits and OS containment.
  Its recorded Wasmi1.1.0 campaign is dated evidence: current Cargo uses Wasmi2.0.0.
  Current protocol replays below do not requalify the old Windows/Ubuntu containment
  campaign on the new closure.
- [Decision0046](../../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md)
  keeps selected streaming I/O in the host and parsing/application work in ANVL.
- [Native closeout](../native-backend-001/closeout/research.md) supplies dated
  P03 call/host/layout and P04 observations with independently queried layouts and
  wrong-oracle controls. Logical W32/W64 on x86-64 was not two native ABIs; emitted
  cross-target objects were not SDK/runtime qualification. Reuse those records
  unchanged, not a new general-FFI pass.
- [B5](memory-concurrency-review.md) and [B6](failure-effects-review.md) cover
  transfer, lost acknowledgement and cleanup composition. Synthetic drops are not
  foreign-resource release, and local consuming types are not distributed agreement.

## Frozen bounded comparison (before implementation)

Question: for a small validated record, is repeated schema interpretation necessary,
or can a reusable checked access plan remove its work while preserving rejection?
This tests an adapter mechanism, not code generation, reflection, native calling
conventions or in-process versus out-of-process performance.

Research-only bytes: version u8=1; active u8 exactly0/1; sequence u32 little-endian;
label byte length u16 little-endian, at most32; exact UTF-8 label bytes. The header
is8bytes; reject trailing bytes as well as truncation. Embedded NUL, false, zero,
empty text and multibyte Unicode are valid. No normalization. Maximum wire40bytes.
This is not WIT's encoding or an ANVL public serialization contract.

Three candidates return the same owned record:
1. Handwritten fixed-format validation.
2. Schema-to-plan validation on each message, then checked decoding.
3. The same schema validated once and its checked offset plan reused.

The schema contains version/active/sequence/length/label exactly once; label is last.
The four header fields may be reordered, so a second literal layout tests that the
plan actually follows schema. The handwritten comparator supports only the default
format. Plan construction is separately timed; no claim of generated source.

Validation-first/TDD:
- Freeze literal valid bytes and expected values independently of all decoders;
  no encode/decode round-trip oracle. Cover empty/false/zero, endian sentinel,
  multibyte+NUL and maximum-length records.
- Truncated header/body, trailing data, version, bool, oversize and malformed UTF-8
  must fail for all three candidates. Reject duplicate/missing field and non-final
  label schemas. Schema rejection precedes message decoding.
- Mutable input reuse must not change an already owned decoded record.
- First run unimplemented decoder/plan stubs against the tests; then implement.
- Deliberate faults: handwritten bool accepts2, reused-plan sequence reads big-endian.
  Require the intended assertion to fail and unaffected candidate tests to remain
  green. These two controls measure test sensitivity, not mutation-score completeness.
- Use the existing System allocator counter and its independent17/41/9 self-check.
  No new dependencies, unsafe decoder code or reflection framework.

Measurement after correctness: native Windows x86-64 Rust1.96.0 release optimization,
one process, three label lengths0/8/32, three candidates, one warmup plus five
measured rounds, 50,000 decodes per cell. Rotate candidate order by round.
Use identical input/value checksum and owned result consumption; record microseconds,
requested bytes, peak additional bytes and residual after drop. Exclude formatting,
input allocation and reused-plan setup; separately measure 100,000 plan constructions
per round (one warmup+five). Plan size is reported. Report all samples and medians;
no single-machine significance, RSS, OOM recovery or native-FFI speed claims.
Allocator instrumentation affects these timings equally but may mask small
differences. Stop on correctness failure, residual allocation, >60s probe runtime
or >128KiB captured output; preserve any failed result, amend before rerun.

## Current implementation replays (frozen selection)

Use locked offline targeted tests, one test thread, a120s outer deadline per cargo
command, captured output limited to128KiB postcapture. No competing measurements.
Select exact names, require one executed test per command:
- anvl-host contract: exact_external_grant_is_required;
  independent_engines_agree_on_value_inout_effect_prefix;
  invocation_transport_is_bounded_and_cannot_select_unaligned_memory.
- anvl-host worker_protocol: fresh_workers_use_bounded_acknowledged_effect_protocol;
  revocation_after_first_committed_effect_preserves_exact_prefix;
  cancellation_and_malformed_control_preserve_one_effect_and_one_final.
- anvl-wasm component_host: unapproved_host_interface_shapes_fail_closed;
  host_codec_rejects_missing_collection_and_malformed_events.

The contract engine test uses actual Wasmtime/Wasmi in-process engines. Worker tests
launch --sealed-worker directly: they check fresh-process protocol/effect behavior,
not AppContainer/Job or bubblewrap/cgroup enforcement. Component tests check
admission and codec rejection, not execution of a general Component/resource ABI.
This selection reuses independent literal value/effect expectations and malformed
inputs, not only implementation self-agreement.

## Interpretation and stop rule

Correct rejection is mandatory before cost comparison. A reusable plan is interesting
only if it retains the same checks and measurably reduces repeated setup; it earns
no recommendation over a simpler fixed decoder merely by being novel. Variable
schemas may justify it even without a speed win; ordinary fixed host APIs may not.
A plan/schema hash is representation identity, never a grant or stale-policy bypass.

Before B7 research closure, append outcomes, contrary evidence and dependency-ordered
dispositions covering copied codecs, scoped views, generated bindings, containment
versus native FFI, lifecycle/callback/unwind, allocation/target limits and authority.
Every deferred implementation gets an owner, consumer, probe, gate and reopen trigger.
No unrun production/target/OOM/foreign-callback trial is labelled passed.

## Results and B7 synthesis — 2026-09-29

**The finite B7 research/handoff review is complete.** This follows the
preregistration above; unrun target/resource/ABI qualifications below remain
consumer gates. [Source](host-adapters.rs), [full commands/output](host-adapters-results.txt)
and [validation](host-adapters-validation.txt) retain the checkpoint. No accepted
language or public-interface contract changed.

TDD: initial stubs failed5/10 tests; after plan construction, decoder stubs still
failed5/10 on expected records. Implemented adapters pass10/10. The permissive-bool
fault fails the handwritten malformed-input check (9 pass/1 fail); the byte-order
fault fails cached-plan literal and reordered-layout checks (8 pass/2 fail).
Unaffected candidates remain green. The input-reuse test preserves owned output.
Nine literal valid candidate cases, 51 malformed-message candidate cases
(17 per form), four rejected schemas and one alternate-layout record are bounded
examples, not exhaustive input coverage. The ownership and allocator checks are
additional. The two faults are not a full mutation campaign.

### Measured mechanism, not a language ranking

All54 cells completed: nine warmups plus45 measurements, 50,000 decodes each.
The table converts recorded nanoseconds to microseconds; each entry is the median
of five samples. Identical owned labels and checksums are required for all forms.

| Label bytes | Handwritten us | Per-message schema us | Reused checked plan us |
| --- | --- | --- | --- |
| 0 | 525.7 | 1028.5 | 534.0 |
| 8 | 3065.5 | 3880.6 | 3234.1 |
| 32 | 3180.6 | 3449.4 | 2960.3 |

Plan construction separately took a median948.8us per100,000 constructions,
allocated0bytes and produced a40byte stack value. Inputs and reused setup were
outside decode measurements. All forms requested0/400,000/1,600,000bytes per cell
at lengths0/8/32, peaked at0/8/32 additional bytes and left0 residual after dropping
outputs. These are allocation requests, not RSS, allocator reservation or OOM tests.
The existing instrumentation has overhead; short timings visibly vary by round.

**Conclusion:** a reusable validated plan avoided repeated schema work here. It
did not consistently beat a fixed handwritten decoder, and it did not reduce
owned-label allocation. Retain the handwritten/library baseline for fixed formats;
consider a bounded plan when genuinely variable schemas justify it. The test
deliberately makes per-message schema input opaque to prevent constant folding;
a compiler that specializes a fixed schema may remove that overhead independently.
This is not a comparison against generated code or optimized production serializers.
The prototype shares UTF-8/owned-copy finishing code, so agreement alone is not an
independent oracle; literal expected bytes/records and classified fault failures
supply the independent checks.

The plan is not generated source, reflection, a borrow/view, a permission token or
a cryptographically bound cache. Its schema is a closed internal enum with at most
five fields. Public untrusted schema parsing, large/deep layouts, offset arithmetic,
schema cache invalidation and generated-code correctness remain separate work.
The bounded header makes indexing safe only after this constructor's invariants.
Generalize with checked arithmetic and external schema validation, not by exposing
the private Plan representation.

### Current ANVL evidence and limits

All eight exact tests executed once and passed, under locked offline dependencies.
The two engines return the literal42/value-update-effect prefix; oversized transport
and unaligned access requests reject. Exact grants reject mutated identity/scope/
policy/time/generation fields and revoked lineages. Fresh-worker tests preserve
acknowledged effect order; revocation, cancellation and malformed control after the
first effect preserve that completed prefix and one terminal response. Component
checks reject unapproved import shapes and malformed/missing event collections.

These are current behavioral replays, not a rerun of the older sealed-OS campaign.
Inspection of the worker helper confirms direct --sealed-worker launches with
cleared environment/pipes, without the OS containment launcher. Thus new dependency
closure plus passing protocol tests does not certify current AppContainer/Job or
Linux bubblewrap/cgroup enforcement. The original records remain useful within
their recorded source/tool/platform closure. No regression was found by this
selection; no whole-runtime security claim follows.

B9's later [historical reconciliation](package-identity-review.md#historical-evidence-reconciliation)
also identifies the September4 Wasmi2.0.0 upgrade campaign, including actual
contained and ARM64 observations at5f67683. The original Wasmi1.1.0 campaign is
not the only historical platform evidence. Neither dated campaign nor these
current protocol replays alone requalifies today's full OS/dependency closure.

[Host authorization](../../crates/anvl-host/src/lib.rs) checks the exact external
grant and revocation separately from module digest and admission. A generated
adapter or cached layout must not cache permission as a property of a shape.
This implements part of the intended separation already; no authority rewrite is
recommended. WIT describes a boundary, not the application's least-authority policy.

### Options, strongest objections and actionable disposition

Copied wire adapters offer straightforward ownership and independent byte tests,
but incur validation/copy/allocation. Scoped views can remove copies but expose
alignment, buffer reuse, mutable alias, lifetime and foreign-write obligations.
Generated bindings reduce repetitive declarations but introduce generator/version/
schema trust and debugging costs. Reflection allows late discovery but adds open
shape validation, runtime metadata and deployment/trimming concerns. The three-form
probe exercises only owned decoding and bounded plan construction.

Native in-process calls can enable embedding and low call overhead; bad pointers,
foreign unwind, callback races and process-wide corruption cross the trust boundary.
Component/process isolation supports a narrower mediated boundary but adds adapters,
runtime closure, serialization/lifecycle and containment configuration. Neither
mechanism is universally superior. Match the trust/performance/deployment consumer;
do not reverse Decisions0041/0042/0044 from a wire microbenchmark.

| Priority / disposition | Owner, consumer and prerequisite / latest safe point | Acceptance probe | Approval and reopen trigger |
| --- | --- | --- | --- |
| Now: retain exact admission/grant/effect-prefix separation | B7/B6, current host and Decision0042; keep binding identities distinct from authority | Current eight replays plus existing OS campaign on its exact closure; on any host/dependency/launcher change rerun supported-platform enforcement before a containment claim | No semantics change. Reopen on missing mediation, stale grant or changed OS/dependency closure; protocol success cannot waive containment checks |
| Library-first owned codec; reuse checked plans only for variable formats | B2/B7, LOG-003/004/005 or first real external record consumer; explicit bytes/length/Unicode/failure contract before API freeze | Port literal/invalid/retained-input cases to admitted ANVL source and actual adapter; add every split, nested limit, malformed schema, failed allocation and output-on-error; equal end-to-end useful work | New format/API needs its existing owner gate. Reopen on required variability, duplicated repair work or measured decoding bottleneck; no syntax selected |
| Interop: target-bound generated declarations, not broad reflection by default | B6/B7/B9, actual repeated foreign signatures/schema and deterministic generator/tool closure | Handwritten versus emitted-source adapter with independent bytes/compiler layout, duplicate/missing fields, changed schema/generator, reproducible outputs, total compile/repair/code-size cost | Generation/dependency/public ABI requires approval. Reopen if real late-bound discovery cannot be expressed by a closed registry or if generation earns a measured maintenance benefit |
| Defer scoped borrowed/view adoption until lifetime consumer | B5/B7, actual retained/callback/buffer API and storage ownership; before zero-copy/public lifetime promise | Same copied baseline versus view: input reuse, bad stride/alignment/overflow, mutation/escape, wrong allocator/context and release-after-last-use; include copy/retention costs | Retained borrow/unsafe semantics need approval. Reopen on measured copy cost or unavoidable foreign view; bytes alone cannot qualify lifetime |
| Native FFI only at a narrow explicit embedding boundary | B7/B10 and M3 ABI work, named target/SDK/calling convention plus actual foreign client | Independent compiler layout and actual bidirectional calls with bool/aggregate/length/allocator/panic contracts; malformed inputs fail before memory access; rerun each claimed target | Stable ABI/Raw/unsafe/resource semantics require approval. Reopen for embedding/SDK need or measured process overhead; dated x86-64 logical widths are not another hardware ABI |
| Callback/resource lifecycle remains a distinct gate | B3/B5/B6/B7, real foreign resource; thread/re-entry/unregister/ownership/completion contract before publication | Late callback after unregister, callback racing release, foreign thread, body+cleanup failure, forced termination, partial acquisition and external release observation; C versus unwind policy explicitly tested without invoking UB | Callback, unwind and resource authority require approval. Reopen when first embedder needs these; synthetic drops do not certify release, and process exit cannot promise remote rollback |
| Reuse established domain libraries behind explicit host capabilities | B2/B7/B9, actual file/network/database/crypto requirement under Decision0046; profile/platform contract | Application logic stays ANVL; deny unauthorized path/operation, bounded I/O and cancellation, invalid foreign values and dependency fault; compare whole app startup/steady-state/memory | New host operation and dependency need approval. Reopen on concrete domain need; no general host suite, crypto or kernel capability inferred |
| Decline equating metadata/proof/hash with access permission; keep synthesis falsifiable | B7/B8/B9, machine-readable boundary contract view for agents | Compare ordinary contract+tests against checked obligation view on frozen wrapper-repair tasks; stale context/schema/target, denied grants and wrong cleanup must reject; measure total verified repair cost | Public schema/agent-authority changes need approval. Reopen only for measurable repair/prevention gain. No AI productivity result, novelty claim or automatic permission escalation |
| Preserve separate deployment/assurance qualification | B7/B10/M2/M3 and RELEASE-001, named native/Component/runtime target closure | Actual SDK/runtime, supported OS controls, allocation/pressure failure, repeated lifecycle and independent semantic correspondence; freestanding/atomics have separate target contracts | No all-target, hardened-sandbox or safety-certified claim. Reopen on requested deployment or material closure change; independent release review remains scheduled |

This is an incremental C5 handoff, not a second feature queue. F/P/B identities and
support labels remain unchanged. C3 now has six completed finite reviews
(B2/B3/B4/B5/B6/B7); B1/B8/B9/B10 and final C5 reconciliation remain.
B8's current compiler/effect finite-query comparison must execute before B8 closes,
not be postponed until source concurrency.
