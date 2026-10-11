# Documentation audit closeout — 2026-09-26

The reading audit is complete; not every finding is repaired. The original
145-file / 22,675-line Markdown baseline was read to EOF, including all 47
decisions and the 4,345-line guide. The later migration dossier, this closeout and
the shift-policy comparison are separately reviewed additions. Exact coverage, original hashes, edited-file
review and dispositions are in [line-review.json](line-review.json).

The main agent read the guide and integrated three bounded, read-only agent reviews
of the remaining 77 dossiers (8,200 lines). Review checked local status, authority,
links, important counts and selected raw measurements. It did not rerun every
experiment, revalidate all external literature, visually render all Markdown,
prove all empirical claims, or supply independent external certification.

## Corrected now

- The current handbook explicitly distinguishes historical guide checklists,
  illustrative schemas/commands and superseded architecture from current authority.
- Unbound workflow/recovery/portable/process navigation now dates its observations
  and points to current owning records; frozen proposals, reports and results stay intact.
- LOG-004 is classified agent-executable under existing Decision 0046. Its
  `owner_decision` completion class is retained: completion evidence must cite the
  existing owner attestation. This is not another approval request or permission
  to widen the contract; LOG-003 remains its incomplete prerequisite.
- The existing handbook freshness gate now binds repository Markdown inventory
  and bytes, including unlinked notes. Changed, added and removed documents trigger
  review. Tests first reproduced the missing detection, then passed after the fix.
  A reviewer additionally identified case-sensitive filename loss; its dedicated
  Linux controls accompany the repair. No language/runtime behavior changed.

## Governed repairs still needed

These findings do not authorize changing accepted rules. PROCESS-018 owns their
preparation; the repository owner approves the resolution. Apply the approved
patch and regenerate/requalify affected authority consumers before claiming a
coherent specification or relying on these disputed edges in new feature work.

| Finding | Evidence and recommended resolution | Tradeoff / required validation |
| --- | --- | --- |
| LR09: malformed Decision 0011 table | Six header cells but seven separator cells. Remove one separator cell only. | Presentation-only, but the decision is hash-bound: regenerate bindings through the authority workflow, not manual hash edits. |
| LR10: TYP-007 table pipes | Inline-code concatenation contains unescaped pipes. Escape the Markdown table delimiters while preserving the same hash transcript. | `specgen.ps1` copies the requirement text verbatim. Inspect generated text and rule/config hash consequences; keep independent canonical-type vectors unchanged. Do not blindly rebind frozen evidence. |
| LR12: failed call wording | Decision 0025 rule 7 and ACC-003 conflate failure before callee entry with panic after entry. Clarify: failed argument/place preparation prevents entry; after-entry panic preserves completed effects and committed `inout` updates under ACC-004/PAN-001 and Decision 0031. | Avoids a false rollback promise. Preserve earlier argument effects and separate ResourceAbort/incomplete behavior. Require positive/pre-entry-failure/after-entry-panic observations and fresh consumer checks; old raw-entry tests alone do not qualify admission. |
| LR14: shift counts | Decision 0048 reconciles the operator matrix and INT-003, approves fixed-width bit loss and implements the checked-integer count slice; see [current evidence](shift-implementation.md). | Fresh Windows/Ubuntu checks cover typing, constants, reference/SSA and the existing unsigned source subset. Full aggregate/current-input qualification remains pending; no Wasm/native shift emission or full integer source support is claimed. |
| LR17: omitted return annotation | TYP-005 says every return type is explicit; normative grammar makes `-> type` optional, and `parse_source_function` defaults omission to `unit`. Recommend explicitly defining omission as `unit`, with no body-inferred return type. | Keeps existing grammar and concise unit functions. Requiring `-> unit` instead improves uniform explicitness but rejects existing accepted forms. Owner must resolve this, with omitted-unit / explicit-unit / omitted-nonunit positive and negative controls. No new runtime result is inferred from code inspection. |

Owner follow-up (2026-09-26): "Okay those recs sound good" endorses retaining
LR12 and LR17 subject to focused validation, and pressure-testing LR14 before
asking for a shift-policy approval. This is recorded direction, not an applied
authority patch or completed qualification. The two table repairs can travel in
the narrow governed patch. Freshness checks do not grant semantic approval.

### Research follow-up and bounded validation plan

The follow-up distinguished existing evidence from fresh primary-source checks:

- LR12: Decision 0031 and 12 retained `inout` tests support preserving completed
  mutations. Their raw-entry harness has empty host/allocation traces, so it does
  not qualify current admission or host effects. [Java evaluation order](https://docs.oracle.com/javase/specs/jls/se22/html/jls-15.html#jls-15.12.4.2)
  separates argument failure from method entry; [Rust unwind safety](https://doc.rust-lang.org/std/panic/trait.UnwindSafe.html)
  warns about partially modified state. Validate pre-entry failure, after-entry
  panic, completed effects/updates and skipped later work through current admitted
  paths; keep ResourceAbort distinct. Fresh follow-through results appear below.
- LR17: [Rust functions](https://doc.rust-lang.org/reference/items/functions.html#items.fn.implicit-return)
  default an omitted output type to unit; [Kotlin block-bodied functions](https://kotlinlang.org/docs/functions.html#return-types)
  likewise allow omission for Unit. This supports concise, body-independent
  signatures, not a measured AI advantage. Validate omitted-unit and explicit-unit
  equivalence and omitted-nonunit rejection; do not silently discard a result.
- LR14: prior operator/constant tests assume the registry policy rather than
  comparing it. [Rust shifts](https://doc.rust-lang.org/std/ops/trait.Shl.html)
  support multiple integer count types; [Go](https://go.dev/ref/spec#Arithmetic_operators)
  permits integer counts with runtime rejection of negatives, but its oversized
  shift behavior differs from ANVL. [Zig 0.15.2](https://ziglang.org/documentation/0.15.2/#Operators)
  supplies a width-related count-type alternative. These are precedents, not
  evidence that one policy is universally best.

Before selecting LR14, compare exact `usize`, directly checked integer counts,
and width-bounded unsigned counts in one bounded proposal/prototype corpus.
Separate operand typing from runtime range semantics: hold ANVL's proposed
`InvalidShift` boundary constant for the first two candidates; document the
compile-time/construction rejection required by the bounded-count alternative.
Use signed/unsigned variables, contextual literals, bit-manipulation loops,
negative counts, 0, width-1, width and large counts at logical W32/W64. Compare
required conversions, diagnostic clarity, accepted/rejected programs and checker/
lowering complexity. Use literal expected outcomes and rejection-reason controls,
not expectations generated from the candidate itself. Record results and limits;
do not infer performance or human/AI usability from a policy model. Owner selection
precedes any production rule change. This was the frozen comparison plan; the
bounded model below now executes its type/range-policy portion, not its compiler
performance or usability questions.

### Executed follow-through — 2026-09-26

No new programmer-visible feature was implemented in this batch. It tested the
recommendations and exposed the first unsupported layers instead of treating
agreement between old tests as complete admission evidence.

The new [authority-clarification tests](../../crates/anvl-elaborate/tests/authority_clarifications.rs)
have **five passing tests and two explicitly ignored probes** on
both [Windows](clarification-checks-windows.txt) and [Ubuntu/WSL](clarification-checks-linux.txt).
Each admitted execution case uses logical W32/W64, the source-owned reference
adapter and admitted SSA with validated output, and literal expected results:

- LR12: successful preparation enters the callee; a later argument panic leaves
  earlier `inout` updates intact but does not enter it; after-entry panic keeps
  completed updates and skips subsequent caller work. These three tests pass.
- LR17: at the checker layer, omitted and explicit `unit` signatures both have
  exactly the independently specified unit function type. Omitted nonunit bodies,
  explicit-unit nonunit bodies and nonunit use of a unit call reject with T3001;
  an explicit `u8` result executes and returns 42. These two tests pass.
- The intended indexed-`inout` preparation test instead stops at elaboration with
  `Unsupported("inout_place")`; current lowering only carries root copyback binders.
  This does **not** demonstrate indexed-place runtime behavior.
- The intended omitted/explicit-unit execution equivalence probe instead stops
  at `Unsupported("signature")`; the executable source-subset filter excludes
  unit return signatures. The omitted form fails first; the shared guard's
  exclusion of explicit-unit returns was inspected, not reached in this probe.
  The checked signature result is **not** executable unit-function qualification.

The [initial failures](clarification-initial-failures.txt) are preserved. The two
expected-success reproducers carry reasoned `#[ignore]` labels so ordinary CI is
not falsely presented as implementing those capabilities. An explicit
`cargo test --locked --offline -p anvl-elaborate --test authority_clarifications -- --ignored`
replay on Windows still [fails both probes](clarification-open-probes.txt), at the
same first unsupported layer. Each stops at its first W32 reference compilation,
so later targets/engines and the explicit-unit branch are not execution evidence.
They are open work, not waived acceptance or TDD
green. PROCESS-016/A1 owns the source-consumer implementation follow-through:
retain these failing tests, implement under the resolved contract, remove the
ignores and requalify before advertising either execution capability.

Fifteen [neighboring Windows regressions](clarification-neighbors.txt) also pass:
12 existing `inout`, two source-output and one admitted allocation-abort test.
They retain their original scope; they are not new host-I/O evidence. The source
adapter does not accept host/allocation transcripts. External host-effect order,
indexed `inout`, unit execution, full consumer/back-end coverage and the full
aggregate remain unqualified here. The engines share the compiler pipeline, and
the call fixtures do not test skipped later side-effecting argument expressions.
The initial harness accessor typo was fixed
before the recorded semantic probes; it is not a product defect or a TDD red run.

LR14's [comparison and tradeoffs](shift-policy-review.md) now retain 35 literal
cases across three policies and logical W32/W64: **210 matched modeled outcomes,
10 rejected injected faults**, with [exact replay](shift-policy-check.txt).
Recommendation for owner consideration: directly checked integer RHS values,
unchanged `usize` literal context and left result type, no implicit conversion,
and negative/oversized `InvalidShift` before backend narrowing. Exact `usize`
remains the lower-change alternative. The model does not prove lower compiler
cost, speed, readability, AI usability or a universal winner; `Count<N>` is a
hypothetical bounded alternative, not implemented syntax. The subsequent owner
approval below resolves selection; Decision 0048's implementation checkpoint below
supersedes the then-pending migration status.
Existing operator/constant consumers must be requalified, not silently rebound.

### LR14 owner selection — pre-implementation checkpoint, 2026-09-26

The owner replied **"I do approve"** to the checked-integer recommendation.
[The approval record](owner-approval-lr14.json) binds the reviewed proposal, model
and results by exact SHA-256. The proposal's original proposed/unselected wording
is preserved as historical input, not a request for approval again.

The selected contract permits all 11 current primitive integer RHS types without
implicit conversion. Unsuffixed count literals keep `usize` context; the result
keeps the left operand's type. At the shift operation, validate the mathematical
count against `0 <= count < left bit width` before backend narrowing; otherwise
panic `InvalidShift`. Preserve operand evaluation order and arithmetic signed /
zero-filling unsigned right shift. "Before execution" in the short recommendation
means before performing the shift, not before evaluating the program or operands.

This checkpoint records approval and traces consumers; it does not modify the
generated authority or production compiler. PROCESS-018 owns the governed
contract reconciliation; implementation must have a scoped TDD package covering
the affected consumers before it changes them. No new approval of this exact
count contract is needed. Broader semantic choices still need their own evidence.

Migration order and exits (inspection, not fresh implementation evidence):

1. Preserve the frozen comparison and approval. Reconcile INT-003, the generated
   operator RHS family/failure condition and literal-context contract together;
   use the existing generator and versioned authority process, not hand-edited
   generated files or refreshed historical scorer inputs.
2. Add failing independent type/constant tests for every integer RHS family,
   unchanged result/literal typing, negative, width and huge counts at W32/W64.
   Update the shared `source_operand_context`, operator checking and constant
   engine consumers; keep noninteger rejection and K6103 failure attribution.
3. Address runtime and SSA operand-shape checks, validation and count handling
   together. Admit before execution and check before narrowing. Add literal
   result/failure/state controls through every claimed route. Source elaboration
   currently rejects shifts; ANVL Wasm/native emitters must remain explicitly unsupported
   until their own scoped implementation and admission evidence exists.
4. Reconcile affected conformance, current callers, authority bindings and
   documentation, then run required Windows/Ubuntu and aggregate qualification.
   Existing P03 and ignored source-gap probes remain open; approval waives none.

The read-only consumer review traced runtime `apply_binary`, SSA
`valid_checked_operation` / `checked_binary`, and their shared left-to-right
lowering path. SSA currently rejects unequal operand types and both interpreters
dispatch on same-type arithmetic. Pure shifts must remain rejected by SSA
verification; ordinary mixed-type arithmetic must not broaden. Source signatures
currently support only the tested `u8/u32/u64/usize/bool` subset, so full RHS-family
tests belong at typed/constant and admitted SSA layers until source support grows.
The restricted raw-Wasm admission path uses general WASM1/resource validation;
the closed ANVL emitters do not imply every raw-Wasm path rejects shift opcodes.
This internal review ran no builds or experiments and does not qualify these paths.

Consumer tracing also exposed an existing **left-shift bit-loss mismatch**:
constant evaluation masks the fixed-width result, whereas runtime/SSA helpers
can report `Overflow`. The count-policy approval does not decide that separate
question. Reconcile the existing authority and retain a discriminating boundary
case (for example, shifting unsigned 128 left by one at width 8) before claiming
end-to-end shift conformance; do not silently choose a policy during this migration.

## Current reading corrections for preserved records

### Subsequent approved shift implementation — 2026-09-26

The owner's follow-up approves the recommended fixed-width bit-loss rule as well
as applying the selected count policy. [Decision 0048](../../spec/decisions/0048-checked-count-fixed-width-shifts.md)
records the exact contract, source-backed distinctions, tradeoffs and versioned
migration. [Implementation evidence](shift-implementation.md) records fresh TDD,
literal oracles, mutation sensitivity, affected suites and Windows/Ubuntu checks.
This supersedes only the shift implementation/approval-pending statements in the
dated inspection above. Old policy/model bytes stay frozen; old live-input replay
bindings are not evidence for the newly changed authority. Other audit repairs,
source gaps and full qualification remain open. No commit or push.

### Preserved-record navigation

These are navigation corrections, not rewritten experiment outcomes. Dates and
revision bindings of the linked records remain authoritative for their observations.

| Preserved record | How to read it now / responsible next checkpoint |
| --- | --- |
| [Component implementation README](../component-projection-001/README.md), implementation and host-research notes | Its `-RecordedEvidenceOnly` prose says live bindings, but the checker reads the exact `results.json.evidence_revision` using `git show`. It checks historical bindings and nine negative controls, not today's source or a new engine run. M2-004/005 completed bounded tasks; the latter's second engine is restricted Core, not a second Component engine. Correct the bound text on its next governed evidence revision. |
| [Independent semantics overlap dossier](../independent-semantics-001/overlap-and-assumptions.md) and original review/proposal | Decision 0036 Amendment 2 moves genuine external review from M1F completion to RELEASE-001. The original review packet remains unchanged; no external review has occurred merely because internal engineering completed. |
| [Verified-change review packet](../verified-change-001/review-packet.md) | Its helper is historical and currently incompatible: `tools/change-review.ps1` omits required `--admission-budget` on propose/validate, and deletes the temporary optional-context artifact on exit. The current binary is `anvl-change`, not `anvl change`. Do not advertise that helper as runnable until its next-use repair/qualification; use current README entry commands for supported demonstrations. Script behavior was inspected, not freshly executed. |
| [Delivery vertical](../delivery-vertical-001/README.md) and [Wasm validation](../wasm-validation-001/README.md) | Their next-task language describes earlier checkpoints. DELIVERY-005 and M2-004/005 subsequently completed their bounded scopes; this does not finish LOG, M3 production, or release qualification. |
| [LOG decimal results](../log-cli-001/log003-decimal-results.md), [indexed-write results](../log-cli-001/indexed-write-results.md), [records/text results](../log-cli-001/records-text-results.md) | Later indexed-read/compact-storage and A1 reports supersede their next-work instructions, not their measurements. The current application plan still requires default-budget/full-application work and input requalification. |
| [Nominal boundary findings](../process-016/nominal-boundary-findings.md), [context proposal](../process-016/nominal-context-proposal.md) and old probes | Decision 0047 and the 2026-09-12 A1 checkpoint implement the migration. Old `definition-v1` probes and their historical outcomes are not current reproductions. Preserve bound reports; requalify current paths at the A1 consumer gate. |
| Accepted proposal drafts: [0037](../mechanized-assurance-001/proposal.md), [0040](../portable-backend-001/proposal.md), [0043](../portable-hardware-001/proposal.md), [0044](../native-backend-001/closeout/decision-0044.md), [0046](../log-cli-001/decision-0046.md), [0047](../process-016/nominal-authority-patch-draft.md) | Their proposed/approval-required language is preserved input, not a new approval blocker. Read the accepted numbered decision and current task/evidence. Approval is not blanket implementation or qualification. |

## Ongoing upkeep and exit limits

Use the single [CONTRIBUTING](../../CONTRIBUTING.md) batch checklist: update the
owning record, reconcile current summaries, date observations, check commands and
links, record unresolved findings, review the diff, then explicitly record and
verify the handbook snapshot. The existing aggregate already invokes these tests
and the checker; no extra scheduler, dependency or parallel record system is added.

The gate detects changed Markdown, not every code change requiring prose, the
truth of prose, arbitrary transitive broken links, or empirical validity. Those
remain reviewer obligations. Build/dependency directories are excluded explicitly.
Never blindly refresh snapshots or rewrite a historical audit as a new reading.

PROCESS-018 remains unqualified while the governed findings and existing integration
blocker remain open. The known native P03 current-input mismatch is separate from
documentation reading and is not repaired or waived here. Passing upkeep tests
do not imply a passing full repository aggregate. Retained validation outputs and
exact limitations are linked from the task's agent evidence. No commit or push.
