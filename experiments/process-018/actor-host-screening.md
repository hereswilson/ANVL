# Actor, recovery and host-boundary screening

PROCESS-018 C1 checkpoint, 2026-09-29. Four selected-mechanism screenings:
[Erlang](../../research/languages/erlang.md),
[Elixir](../../research/languages/elixir.md),
[Pony](../../research/languages/pony.md) and
[Roc](../../research/languages/roc.md). Their pages retain primary URLs, inspected
sections, versions/rolling limits and supported findings. This is source review
and worked reasoning, not foreign execution, a runtime selection or C3 closure.

## Evidence reconciliation

Erlang's process/server pages displayed OTP 29.1.1 and stdlib 8.1. Elixir's
Supervisor/GenServer pages displayed 1.20.4. Pony's selected .io tutorial pages
were readable but do not pin a compiler release; an alternate .org capability
URL failed. Roc's rolling-main platform page mixes explicitly distinguished
nightly/new-compiler and alpha4 examples; do not build a compatibility claim from
that combination. No referenced talk/video was reviewed or treated as evidence.

One actual documentation discrepancy matters: Elixir's GenServer call-timeout
paragraph gives an unqualified late-reply warning, while the underlying OTP
server reference dates alias-based suppression to OTP 24. Preserve that conflict
and pin wrapper/runtime versions before a direct test. Regardless of response
handling, suppressing a reply does not establish that the server's effect was
canceled. That latter distinction is our protocol inference, not a measured bug.

Historical lineage reuses RI-ACTORS, RI-SESSION-PROTOCOLS,
HC-SUPERVISION-MICROREBOOT, HC-SELF-STABILIZATION and HC-CAPABILITY-SEMANTICS in
the existing [recovered-ideas portfolio](../../research/recovered-ideas-portfolio-2026.json)
and [historical catalogue](../../research/historical-concepts-2026.json).
The concrete OTP version transitions are historical evidence; this pass is not
a historical actor-literature survey or a production incident-rate comparison.
BEAM and Elixir/OTP mechanisms are related evidence, not independent replications.

## Worked discriminators — not executed tests

These small counterexamples define questions for shared consumers. Outcomes are
derived from the explicitly stated toy histories, not from a simulated runtime
claim. Neither a hand trace nor a source excerpt qualifies production behavior.

| Case / stipulated input | Independent expectation and misleading shortcut | Consequence for the comparison |
| --- | --- | --- |
| Lost acknowledgement after commit | Start counter at 0; request ID q increments to 1, but its acknowledgement is lost. Blindly repeating the increment makes 2. A declared deduplicated logical-operation contract must still produce 1, or explicitly report an unresolved outcome. | Compare retry policy, durable request identity and reconciliation; mailbox cleanup alone cannot meet this contract. The dedup record and effect need an atomicity/crash story. |
| Dependency-scoped restart | Provider A, dependent B, independent C. Stipulate only B depends on A. A fails while B holds old-generation state. Restarting A alone leaves B stale; restarting C unnecessarily disrupts unrelated work. | An ordered child list is not an inferred dependency graph. Test a reordered list and explicit dependency closure; account for wider failure domains. |
| Cleanup versus forced exit | Resource acquired, external operation begins, worker is killed before its cleanup callback. A fresh worker ID says nothing about the old external operation. | Observe external owner/completion/reconciliation separately; inject generation overlap and a late callback. Normal-path release tests do not suffice. |
| Throttling versus control progress | B cannot drain work until it receives release r from A. A has a queued behavior that sends r but is paused due to downstream overload. | This abstract circular dependency can stall without shared-memory races. It is not a claim that Pony's runtime admits this exact trace. Check actual exemptions/scheduling before implementation claims; separate control/admission paths and explicit credits are alternatives. |
| Interface identity versus permission | Identical payload and adapter hash with a revoked grant; or a new legitimate adapter with different bytes. | The former must not gain authority from identity; the latter needs explicit compatibility policy, not arbitrary equality bypass. Independent trusted pins and effect logs are distinct checks. |
| Scheduling versus language safety | A finite but very long behavior or native call delays the only worker that can finish a control request. | Prove neither prompt cancellation nor latency from static alias safety. Freeze fairness/cooperation assumptions, then measure interference with bounded work. |

Do not adopt exactly-once effects, dependency-directed supervision, priority
mailboxes or preemption as ANVL policy from these cases. They are falsifiers for
overbroad claims and alternatives to evaluate under the consuming contract.

## Shared handoff and priority

PROCESS-018 owns this screening. Development stays with existing B batches;
F19/F21/F22/F24/F25/F26/F27/F30/F33 and P07/P08 keep their identities. Elixir's
inherited F12 dispatch question stays in B4 and is not closed by supervision.

| Priority / owner / disposition | Baseline, serious alternative and improvement hypothesis | Prerequisite / independent acceptance / approval and reopen |
| --- | --- | --- |
| Now, B6/B7/B8: retain/reuse current authority/receipt boundaries | Existing explicit transaction state and trusted epoch; challenge with raw retries and response-only bookkeeping. A data-only lifecycle/receipt explanation is the synthesized candidate, not extra execution authority. | Inspect current production-path tests first. Literal expected state plus tampered/stale grant and substituted-history cases must fail closed. New explanations must not mint permission. Reopen on a current counterexample; semantics changes still require approval. |
| Before service recovery API freeze, B5/M6 and B6: library/protocol comparison | Sequential control, structured tasks, supervised owner; compare runtime tagged states with bounded protocol checking and explicit accepted/committed/replied generations. | Freeze fault, durability, cancellation and dependency contracts. Wrong controls duplicate a committed effect, lose accepted work or reuse old authority. Check complete histories; measure bounded recovery, restart scope and repair effort only after correctness. Runtime/recovery and FORMAL-001 gates remain. Reopen for a real service consumer or failed receipt invariant. |
| Before shared-memory/runtime freeze, B5/B10: compare, no adoption | Copied messages/locks versus owned transfer/immutable sharing; explicit admission/credits versus runtime overload feedback. Add an inspectable control-progress obligation only if it exposes faults beyond ordinary checks. | Pin actual runtime and policy. Illegal wrapper aliases, full queue, slow consumer, long bounded behavior and blocked control are controls. Count payload bytes, actor/task retention and quiescent release; throughput alone cannot win. No new dependency or concurrency semantics without gates. Reopen on measured copy/retention costs or required concurrency. |
| Before second host/profile contract, B7/B9: narrow adapter first | Current checked adapter versus injected platform interface; separately isolated host only where supported. A requirement/identity/permission manifest is a hypothesis to compare with ordinary explicit configuration. | Same computation and permitted effects on two adapters; denied grant, stale identity, incompatible replacement and post-close callback must be detected independently. Charge glue, startup, allocation and deployment. Stable ABI/profile changes require approval; reopen on second consumer or bypass. |

The synthesized views/checks must justify their own API, implementation and
maintenance cost. Keep ordinary tagged state, explicit configuration and existing
diagnostics when they deliver the same observable benefit. Neither AI assistance
nor a larger feature count is evidence that a more complex candidate wins.

## Feasible follow-through and limits

The earlier [interactive screening](interactive-screening.md) already inspected
and replayed six current service tests, including exact semantic-anchor binding,
grant-field mutation, derived capability delta, atomic/single-use application,
read-only replay and stale host-epoch rejection. Those dated results remain at
their original input hashes, not refreshed evidence for this pass. C3 can inspect
the current service entry points and develop discriminating receipt/protocol
comparisons without installing BEAM/Pony/Roc. Reuse
[protocol_service.rs](../../crates/anvl-service/tests/protocol_service.rs) and
the [portable contract](../portable-contract-001/README.md), whose successful
metadata binding explicitly does not authorize execution.

At execution, preregister supported candidates, exact source/target/toolchain,
literal histories, fault controls, numeric time/memory/output bounds and stopping
rules before producing results. Start with finite schedules and existing local
implementations; then require real threaded/host evidence for runtime claims.
Do not relabel a protocol model as scheduler, distributed durability or sandbox
qualification. Human/agent repair benefit needs matched tasks and budgets.

This pass found no erl/elixir/ponyc/roc commands on the current Windows PATH;
that is not a whole-machine/WSL inventory or grounds for blanket deferral. No
install, source-language semantics, code behavior, runtime benchmark or independent
review was performed. C1 becomes 42/50 after integration; C3 remains 0/10.
