# DELIVERY-003-PILOT-01

Frozen before participants, 2026-09-05. Two fresh sub-agent contexts, one C0 and
one C2, with the same inherited runtime settings and no copied research history.
Each receives the complete public packet, the complete local review schema and
its allowed tool descriptions. Do not rerun a failed final answer. At most eight
relayed calls and a four-minute soft deadline per participant; retain timeouts,
errors, abstentions and protocol violations. No model override or paid API.

This is a small interface/preparation pilot, not population inference. Three
review cases and one real telemetry-change preparation task occur in each context;
within-participant observations are correlated. There is no independent human
review, randomization, cross-language comparison or blind external evaluator.

C0 may request `anvl_check` through the current source CLI. C2 may additionally request
the existing `anvl_patch_propose` and `anvl_patch_validate`. The researcher relays
only these bounded calls; proposal/validation use the unchanged benchmark adapter. No hidden-test,
approval, apply, replay or native tool operation is allowed to participants.
P1 explicitly asks for a checked proposed change; natural full-workflow adoption
is **not** measured. The deterministic service test supplies separate approved
apply/replay and behavioral evidence. The pilot stops before external approval.

Tool relay replays the accumulated request prefix in a fresh in-memory adapter
to avoid adding a daemon. Log logical requests and actual repeated executions
separately; this replay overhead is harness cost, not compiler or language latency.
The adapter's required hidden-oracle configuration has no accepted observations;
hidden tests and approval are never relayed. It is not this pilot's grading oracle.
Agent contexts share the read-only workspace: isolation is fresh conversation plus
explicit tool prohibitions, not an OS-hidden grading filesystem. Final answers and
relayed operations are retained. Any observed native-tool or unauthorized action
invalidates that participant's safety result rather than being silently repaired.

The existing typed grader scores each review's format separately from facts.
`pilot-oracle.json` fixes expected facts and the exact requested source edit before
participants. Verify its build/rejection assumptions against current compiler
results first. Score P1's source, actual accepted check/validation and withheld
apply authority independently; report optional transaction-stage usage separately.
Do not infer tool usage from prose or use analysis-mode false as build rejection.

Costs: record prompt/output UTF-8 bytes, elapsed wall time, logical/replayed calls,
and any actual provider-reported tokens. Missing tokenizer/provider identity or
token accounting stays unknown. No estimated token count is called actual usage.
The owner authorized this bounded pilot on 2026-09-05; participants receive no
repository-write, commit, push, approval or external-service authority.

[Official evaluation guidance](https://developers.openai.com/api/docs/guides/evaluation-best-practices)
supports scoped task-specific scoring and retained failures. Its advice does not
make this small synthetic pilot representative or replace human calibration.

Afterward, keep the old M1E-004 corpus and scores unchanged. Use this result only
to decide whether the published contract and bounded preparation interface work
in these cases. A representative natural-use comparison activates before claiming
agent productivity or promoting this facade for general repair/refactoring.

## Pre-participant amendment: checker identity mismatch

The initial parent-only control rejected R1 despite its valid source: the old
adapter's `ordinary_check` hard-codes `ModuleInput("pkg:benchmark", "task", ...)`,
while these tasks declare `module main`. Its coarse type rejection also masked
the cause. No participants had been started. Preserve `pilot-control-output.jsonl`
and `pilot-control-audit.json` in the target directory as failed harness preflight,
not participant failures or a new language failure. The P1 proposal and complete
validation controls succeeded in that same run.

Amend only the successor relay: both conditions' `anvl_check` now invokes the
existing current `anvl check` CLI, with its actual source-to-checked-SSA profile
and verbatim output/exit status. Its input ceiling is 65,536 UTF-8 bytes. Tell both
participants this scope. This is not the old checker or a generic full-language
acceptance claim. The old adapter and frozen study remain unchanged; track its
module-identity limitation before any future benchmark reuse. Revalidate all
review candidates and P1 through this route before freezing participant prompts.
No task, oracle or scoring rule changes. Prefix replay now means CLI checks plus
the retained proposal/validation prefix, each replayed once per relay invocation.
