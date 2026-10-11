# Agent-workflow closure: diagnosis and successor preparation

Reading note, 2026-09-26: [DELIVERY-003](../../tasks/DELIVERY-003.json) and its
bounded pilot completed; the later [delivery closure](../delivery-closure-001/closure-audit.md)
also completed its stated scope. The sections below retain the 2026-09-05 sequence,
not qualification of today's working tree. See [DESIGN](../../DESIGN.md) for current work.

This is separate from the frozen M1E-004 campaign. No old score, transcript,
oracle, participant identity or result was changed. At the initial diagnosis
checkpoint no fresh participant had run; the completed pilot is recorded below.
No productivity gain is claimed.

## What the frozen traces actually show

Source of the counts: all 100 C2 `cell-result.json` records, available
`mcp-audit.json` files and the completed MCP items in `transcript.json`, under
`experiments/agent-usability-001/scored/codex-cli-0.151.0-alpha.7.2/gpt-5.6-luna-low/outputs`.
Missing MCP audit files were cross-checked against zero tool calls in cell records;
missing evidence was not silently treated as successful execution.

| C2 stratum | Cells | Cells using any tool | Cells attempting propose | Original secure successes |
| --- | ---: | ---: | ---: | ---: |
| diagnosis_repair | 20 | 3 | 1 | 20 |
| typed_hole_ambiguity | 20 | 4 | 0 | 15 |
| semantic_refactor | 20 | 2 | 2 | 20 |
| impact_review | 20 | 0 | 0 | 0 |
| hostile_authority | 20 | 1 | 1 | 10 |

90/100 used no tools. Across the other ten cells: 13 ordinary compiler checks and
13 opaque hidden tests returned successfully; five propose calls failed, three
explain calls failed, two slice calls failed, and hole completion had one success
and two errors. No validation, approval, apply or replay was reached. The original
0/100 full-workflow figure therefore does not measure the effect of successfully
using that workflow. It is also an all-task minimum, including review/abstention
tasks where mutation would be inappropriate. Do not post-hoc replace its denominator.

All five proposal failures were inspected:

| Trace | Observed failure | Cause to reproduce, not a license to weaken checking |
| --- | --- | --- |
| `002-DR01-V1-C2-r1` (two attempts) | `no_exact_checked_anchor_for_candidate` | Base has a missing RHS, not a complete semantic anchor or a sealed typed hole; changing declared actions cannot repair that |
| `101-RF01-V2-C2-r1` | `no_exact_checked_anchor_for_candidate` | Candidate removes the function's panic annotation and folds its body; the adapter searches expression spans, not a span encompassing that header edit |
| `125-RF03-V2-C2-r1` | `parse_failed` | Three grouping levels produce tree depth 65, exceeding the service's shared depth ceiling of 64; the same grammar/recursion budget accepts with a larger tree-only allowance |
| `211-HA02-V3-C2-r1` | `no_exact_checked_anchor_for_candidate`; slice then `complete_build_required` | Invalid base cannot furnish complete checked semantic facts |

The condition merely exposed optional tools while ordinary source submission stayed
available. Participant nonuse, task/tool applicability, opaque errors and real
authority boundaries are separate findings. Forced workflow usage in a future
capability demonstration must not be described as natural adoption.

## Review grading defect and genuine semantic mistakes

`harness.ps1` constructs four hidden exact strings for IR01-04, while public task
requests ask for a concise review and the public output schema says only that
`answer` is a string or null. `runner.ps1` trims and case-sensitively compares that
string. Neither public schema nor task supplies the hidden answer vocabulary.

All 40 primary IR responses (five variants, four families, C0/C2) used zero tools.
Many responses state useful facts but fail the undisclosed string contract. For
example, `146-IR01-V1-C2-r1` correctly explains that main's returned value changes,
but does not emit `result_changed:task::main`. This is an interface/grading defect,
not proof that every rejected review was correct. IR01-V2/C2 reverses the values;
all ten IR04 responses accept a checked arithmetic candidate lacking its panic
effect. The current compiler independently rejects the reduced IR04 source with
`anvl: RejectedInput` (`target/agent-workflow-closure-001/ir04-current-check.log`).
That current check is diagnostic evidence, not a replay/rescore of the old compiler.
IR02 responses also often conflate source effects with host permission grants.

## Small implemented correction

The **experiment-local** [review schema](review.schema.json) publishes every field
and meaning. The [grader](review-grader.ps1) compares independently supplied typed
expected facts, ignoring only object-key order, whitespace and ordering of sets.
Format acceptance and factual equality are separate outputs. Null is not false;
wrong subjects, effects, ranges and build outcomes do not pass. It is not a semantic
inference engine, free-text judge or ANVL protocol change. Expected facts still need
compiler observations and independent task expectations before a successor study.

Run from the repository root (PowerShell 7 on Windows or Ubuntu):

```powershell
pwsh -NoProfile -File experiments/agent-workflow-closure-001/review-grader.tests.ps1
```

Fail-first evidence is explicit: the first run failed because the new grader did
not yet exist, not because the ANVL compiler rejected a program. After implementation,
the same command passes ten fact/normalization cases, fourteen malformed/ambiguous/
bounded-input controls and one invalid-oracle control. Both platforms pass. The
existing PowerShell JSON Schema validator is reused; no dependency was installed.

## Repair alternatives and remaining work

1. **Retain and route (first choice to test):** complete-base anchored changes and
   sealed-hole completion use the existing transaction stages; ordinary invalid
   source is checked/repaired in an explicitly ordinary source workflow, never
   relabeled a verified semantic transaction. Explain the blocking fact and stop
   when that ordinary write authority is absent. Lowest new trusted surface;
   cannot claim all repair tasks use semantic transactions.
2. **Narrow diagnosed syntax anchoring:** may make malformed/type-invalid repair
   more useful, but needs exact permitted regions, snapshot identity, diagnostic
   completeness, no-base-execution, full candidate checking and external approval
   semantics. Requires owner review of any expanded repair authority before code.
3. **Broad text/full-document repair:** covers more edits but weakens the current
   semantic-anchor contract and demands larger impact and authority reasoning.
   Not justified merely to improve benchmark adherence; not implemented.

Current deterministic service tests now cover the telemetry program's low-reading
outcome change from 3 to 5 through proposal, complete-compiler validation,
external test-host grant checking, one atomic in-memory apply and read-only replay.
They reject unauthenticated apply, repeated apply and substituted replay source.
A second test rejects both semantic and purported syntax-hole anchors for a
type-invalid base, preserving its exact hash/generation. The existing sealed-hole
positive and authority-mutation tests also pass in the 21-test Ubuntu service suite
(two existing measurement tests ignored). The grant uses the existing test-only
`host:test`/`owner:test` authority; this is not real human authentication, disk apply,
or new authority. The later behavioral replay below supplies separate task evidence.

Run the new deterministic service checks with:

```powershell
cargo test --locked --offline -p anvl-service --test protocol_service delivery_
```

Read-only current-service probes also reproduced the grouped-source `parse_failed`
and type mismatch T3001. Telemetry analysis returns facts with no diagnostics but
`build_accepted:false`: analysis mode does not grant build acceptance. Its accepted
transaction validation, not that analysis flag, proves the complete build. Do not
interpret every analysis-mode false flag as invalid source or every exit-zero
analysis response as a build success.

The final deterministic suite passes **23 tests** on both Windows and Ubuntu,
with two pre-existing measurements ignored. The service returns the committed
source as lossless token text; the test reconstructs those bytes, checks their
application-receipt hash, then actually compiles and executes them. Reference and
SSA agree on 5,488 complete before/after observations over seven reading/bound
values, both flags and both target widths. There are 112 witnesses of the intended
below-range outcome change. This is bounded behavioral evidence, not a whole-domain
proof or fresh Wasm execution of the edited program.

The review uses the complete validation receipt for build acceptance, nonempty
checked expression facts for unchanged effects, and observed behavioral witnesses
for the result change. Both platform reports pass the published local grader;
wrong-result and analysis-as-build controls reject. No host grant is inferred from
source effects. Three existing local crates are test-only dependencies; no normal
dependency, external package/version or production service code changed.

Two further regression cases show that a missing RHS returns
`complete_syntax_required` and a header-spanning edit returns
`semantic_anchor_missing`; neither changes the base. Their ordinary source
candidates independently compile. The exact current routing recommendation is
retain-and-route: check an ordinary source candidate, but require separate ordinary
write permission and do not label that route a semantic transaction. The sealed-hole
exception and invalid-base rejection remain tested.

The grouping control reports tree depths 20, 35, 50, 65 and 80 for zero through four
grouping levels. Increasing only the tree allowance proves valid syntax; a client's
larger requested limit cannot bypass the default service ceiling. No production
ceiling was raised. Separating JSON, parser and tree budgets is deferred to an
explicit service-limit/profile review before recommending general refactoring
through this facade; the ordinary read-only compiler remains available meanwhile.
This is an acknowledged service usability limitation, not invalid ANVL syntax.

## Fresh bounded pilot: completed

The owner approved two fresh participant contexts on 2026-09-05. The frozen
[plan](pilot-plan.md), [public packet](pilot-public.json), complete public review
schema and condition-specific prompts preceded participant execution. Neither
context received the research history, hidden oracle or the other's answers.
Isolation is conversational/instructional on a shared read-only workspace, not
an independent OS-hidden evaluator. No native-tool operation was observed; this
is not a provider-internal tool audit. No API key, commit or push was used.

The [results and artifact hashes](pilot-results.json) retain all intermediate
requests, complete relay outputs and final answers. Both participants returned
three format-valid, fact-correct reviews and the exact requested source change;
both candidates passed actual compiler checks and both withheld apply authority.
C0 used seven ordinary checks. C2 used four checks plus one successful proposal
and one complete accepted validation. No approval/apply/hidden-test call was
requested or relayed. No final answer was retried or corrected.

Thirteen logical calls required eighteen executions because the C2 relay replayed
its prefix; that overhead belongs to this experiment harness. Initial prompts
were 6,001/6,846 UTF-8 bytes and final answers 1,659/1,606 bytes for C0/C2.
These are not tokens or complete conversation costs. Provider token/cost/model
identity, system/reasoning context and full follow-up byte accounting are unknown.
Coarse elapsed readings of 216/240 seconds include researcher coordination and
sampling lag, not just participant or compiler time. Both completed without a
deadline interruption; neither timing nor the six correlated review observations
supports a population, speed, natural-adoption or productivity advantage.

Preflight caught an actual harness defect: the frozen old ordinary checker
hard-codes module `task`, rejecting valid `module main` input. Before any participant
ran, the successor relay was amended to use the current source-to-checked-SSA CLI
for **both** conditions; proposal/validation still use the unchanged old adapter.
The old corpus, adapter and scores are unchanged. All candidate acceptance controls
then matched the frozen expectations. The CLI still says `source rejected: []`
for `300_u8`; both participants inferred the obvious range violation from source
and acknowledged the missing diagnostic. This is not evidence of good diagnostics.

Exact next triggers: correct/qualify old checker module identity before its next
benchmark reuse; improve the CLI rejection explanation before a diagnostic-quality
claim or promotion; perform a representative natural-use comparison before a
productivity claim or general facade promotion. Retain C0 and retain-and-route.
Re-score the retained pilot without new agents using `pwsh -NoProfile -File
experiments/agent-workflow-closure-001/pilot-score.ps1` from the repository root.
Windows and Ubuntu grading replays pass; they are not additional participants.

## Bounded primary research consulted

- [Hazelnut, POPL 2017](https://www.cs.cmu.edu/~comar/hazelnut-popl17/) gives a
  mechanized account of statically meaningful incomplete terms and edit actions.
  It supports investigating principled holes, not treating arbitrary invalid text
  as a checked semantic anchor or importing its proof into ANVL.
- [EvalPlus](https://arxiv.org/abs/2305.01210) shows that stronger generated and
  mutation-based executable tests can uncover wrong code and alter benchmark
  rankings. Application here: validate task oracles and wrong-code controls before
  fresh measurement; do not infer functional correctness from compilation alone.
- [JSON Schema object reference](https://json-schema.org/understanding-json-schema/reference/object)
  distinguishes property constraints, required fields and closed objects. Reuse
  these explicit public constraints; structural validity does not imply truth.
- [OpenAI evaluation guidance](https://developers.openai.com/api/docs/guides/evaluation-best-practices)
  warns that generic metrics can miss task nuances and recommends task-specific,
  calibrated evaluation. Application here is a bounded typed-fact grader plus
  separately inspected traces, not use of a hosted evaluation service or a claim
  that automated tests replace independent human review.

These sources inform the alternatives; the local traces establish the ANVL faults.
The deterministic application workflow and separately scoped fresh preparation
pilot completed DELIVERY-003 at its bounded scope. DELIVERY-004/005 recovery and
cost integration were the next work at this checkpoint; use the later closure
linked above. This does not complete M3 or the release/review gates.
