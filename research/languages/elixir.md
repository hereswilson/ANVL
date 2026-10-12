# Elixir

C1 selected-mechanism screening: 2026-09-29. Selected official Supervisor and
GenServer pages, displayed Elixir 1.20.4; no Elixir/OTP runtime execution.
Earlier introduction/process/protocol notes remain breadth context, not a new
protocol-dispatch or whole-language review.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources, strengths and limits

- [Supervisor](https://elixir.hexdocs.pm/Supervisor.html), child specification and
  strategies: restart/shutdown policy is explicit; one-for-one, one-for-all and
  rest-for-one have different failure scopes. The last depends on start order.
  Restart intensity has a configured count/window; this is not a workload-derived
  recovery guarantee.
- [GenServer](https://elixir.hexdocs.pm/GenServer.html), call/cast and terminate:
  cast success does not confirm handling. The termination callback is not
  guaranteed on all exits, including brutal kill. Its call-timeout paragraph
  still warns of late replies without the OTP-version qualification found in the
  [underlying OTP reference](https://www.erlang.org/doc/apps/stdlib/gen_server.html).
  The latter documents alias suppression starting in OTP 24. This source
  discrepancy is not resolved by assuming a tested wrapper/runtime combination.

**Boundary:** restart policy reconstructs processes, not automatically durable
application state. Linked cleanup and external-effect reconciliation need their
own evidence. OTP and Elixir versions are two relevant pins; a current page
header does not make every inherited paragraph current.

## ANVL hypothesis and overlap

F12/F25/F26/F27/F30; B4/B5/B6/B7, P08. Reuse
[concurrency comparison](../../experiments/memory-model-001/concurrency-comparison-plan.md),
[shared screening](../../experiments/process-018/actor-host-screening.md),
RI-ACTORS and HC-SUPERVISION-MICROREBOOT. Erlang supplies the underlying runtime
lineage, not an independent second replication of the same recovery result.

**Hypothesis:** explicit resource/dependency scopes plus a library restart policy
can make failure handling inspectable without making every object an actor.
Compare independent workers, dependent worker groups and structured tasks.
Seed a child-order change, repeated failure, failure during cleanup and a lost
acknowledgement after commit. Check the required dependency closure and external
state, not only fresh process IDs. A bounded deterministic policy model can
precede a scheduler, but cannot establish runtime recovery latency.

**Disposition/owner:** B5/M6 before recovery policy/API freeze; B4/B7 for service
composition and host lifetime. Prerequisites: dependency graph, escalation/
shutdown policy, external-effect contract and runtime pin. Accept the declared
restart set, bounded retries, correct receipts and no stale authority; then measure
retention, recovery latency and API/repair burden. Source/runtime changes need
existing approvals. Reopen for a service workload, failure-history mismatch or
changed OTP/Elixir behavior; do not copy documentation default limits as ANVL policy.

## Remaining evidence

No supervision-policy winner, dispatch usability result or end-to-end recovery
qualification. F12 protocol dispatch remains inherited and needs its own B4
review if activated. Timeout documentation needs a pinned wrapper/runtime probe.

## 2026-10-12 check

The version is unchanged. Elixir 1.20.4 was released 2026-08-28 according to the
[v1.20 changelog](https://github.com/elixir-lang/elixir/blob/v1.20/CHANGELOG.md).
[v1.20.0](https://elixir-lang.org/blog/2026/06/03/elixir-v1-20-0-released/)
(2026-06-03) made every program gradually type checked by inference. Typed
structs and set-theoretic function signatures are still future milestones, so
"emerging" typing now means inference only, not declared types. The Supervisor
and GenServer statements above were not refetched today, so the
timeout-discrepancy note stays as it was. There are no corrections.
