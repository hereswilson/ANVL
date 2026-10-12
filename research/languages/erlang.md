# Erlang

C1 selected-mechanism screening: 2026-09-29. Selected official process and
server references, displayed OTP 29.1.1 / stdlib 8.1; no Erlang execution.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources, strengths and limits

- [Process reference](https://www.erlang.org/doc/system/ref_man_processes.html),
  aliases, signal delivery, priority queues and directly visible resources:
  same-sender/destination signal order is preserved, but distribution failure can
  lose signals. OTP 28 priority messages can alter mailbox order without altering
  signal arrival order. Deactivating an alias drops later arrivals, not messages
  already queued. A disconnected linked peer may still be alive. Dirty native
  execution can outlast process exit; released language resources are a narrower
  claim than all external work having stopped.
- [Generic server](https://www.erlang.org/doc/apps/stdlib/gen_server.html),
  call/receive_response/wait_response: OTP 24 introduced alias-based late-reply
  suppression for calls; abandoning a response differs from merely waiting.
  The qualified documentation discrepancy with Elixir is retained in the
  [shared screening](../../experiments/process-018/actor-host-screening.md).

**Boundary:** isolation, failure detection, response suppression, cancellation and
durable effects are distinct. Supervision is not a proof of self-stabilization.
Historical compatibility limits are concrete here: pre-24 replies and post-28
priority behavior cannot be collapsed into one timeless mailbox rule.

## ANVL hypothesis and overlap

F25/F26/F27/F33; B5/B6/B7, P08. Reuse
[concurrency comparison](../../experiments/memory-model-001/concurrency-comparison-plan.md),
RI-ACTORS, RI-SESSION-PROTOCOLS, HC-SUPERVISION-MICROREBOOT and
HC-SELF-STABILIZATION. Go/Swift structured work and Pony transfer are competing
mechanisms, not extra mandatory runtimes.

**Hypothesis:** a bounded library protocol with explicit accepted/committed/replied
states, revocable reply handles and independently checked receipts may improve
recovery diagnostics without new actor syntax. Compare sequential control,
structured tasks and supervised owners with the same external-effect contract.
Inject a committed write followed by lost acknowledgement, partition with a live
peer, stale reply and old/new generation overlap. An empty mailbox must not count
as canceled work or exactly-once completion.

**Disposition/owner:** reuse the B5/M6 protocol comparison and B7 host lifecycle
gate; retain existing ANVL semantics. Prerequisites: pinned runtime/API, fault/
scheduling model, durable-operation policy and bounded histories. Accept only
declared legal histories with bounded queue/retention and no unauthorized effect;
measure costs afterward. New concurrency/recovery guarantees need existing
owner/FORMAL-001 gates. Reopen on a required distributed consumer, lost-work
incident, authority escape or runtime contract change.

## Remaining evidence

No BEAM throughput, memory, native-stop or distributed-recovery qualification.
C3 should first inspect current service/transaction receipts and falsify confused
state transitions; a local model does not certify partitions or native shutdown.

## B5 shared-state cost follow-through — 2026-09-29

[OTP29.1.1 persistent_term](https://www.erlang.org/doc/apps/erts/persistent_term.html)
documents a read-optimized mechanism whose complex-value replacement can schedule
heap scans and copying for retaining processes. This is a concrete caution against
treating cheap shared reads as cheap updates or reclamation. It is not a claim
that every Erlang message copies, nor a measurement of BEAM.

[The B5 cache slice](../../experiments/process-018/memory-concurrency-review.md)
therefore records read/write mix, live snapshot retention and caller versus cache
lifetime separately. Its measurements are Rust prototypes, not Erlang rankings.
B5/B9/B10 must retain real workload/runtime/version closure before cost promises.

## 2026-10-12 check

The version is unchanged. Erlang/OTP 29.1.1 is the latest release on
[erlang.org/downloads](https://www.erlang.org/downloads).
[Native records](https://www.erlang.org/doc/system/ref_man_native_records.html)
are a distinct term type with module-private fields unless exported, and are
documented as experimental in OTP 29, with incompatible changes possible in OTP 30.
The `maybe` expression has been enabled by default since OTP 27. Process,
gen_server and persistent_term statements above were not refetched today.
There are no corrections.
