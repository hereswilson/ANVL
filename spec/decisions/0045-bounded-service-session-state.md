# Decision 0045: Bounded compiler-service session state

- Status: accepted; implementation and qualification in progress
- Date: 2026-09-06
- Owner: hereswilson
- Scope: DELIVERY-004; no source-language or M3 architecture change

## Accepted contract

The owner approved the recommendation with "Ok I approve them as the recommended
way above" after clarification that the numbers are provisional, not measured
optima. The original proposal is retained at
`experiments/recovery-closure-001/decision-0045.md`, SHA-256
`b429b02eaf252d871920cf3dc23f61c9359132499a9888c06dc0fbb18ae82ea0`.
Its exact exhaustion, migration, authority and acceptance requirements are adopted
by this decision. The approval record is
`experiments/recovery-closure-001/owner-approval.json`.

Use independently named positive negotiated limits, intersected with the host
ceiling: `max_retained_cancellations` defaults to 4096 and
`max_applied_transactions` defaults to 65536. Measure actual retained memory and
session demand before tuning claims; raw ID payload size excludes heap overhead.

Duplicate cancellation IDs consume no extra slot; matching requests consume their
ID and receive `request_cancelled`. Before initialization the host ceiling applies.
Reject negotiation below existing retention without forgetting IDs. A distinct
cancellation beyond capacity permanently quarantines that session: notifications
receive no reply, subsequent requests cannot succeed and receive `budget_limited`
with a reason and `retryable:false`. No automatic restart, retry or authority repair.

At the applied-ID cap, new approval checks and applies fail with `budget_limited`
before mutation. Previously used proposals remain `transaction_already_applied`.
Never evict used IDs or reset that budget on document close/reopen. Healthy-session
read-only queries, source synchronization and validation remain available.

Fresh read-only sessions require initialization and exact source resupply. Mutation
after restart requires the trusted host to establish a fresh approval epoch and
obtain fresh independent approval. The service cannot mint or advance authority.
Hosts unable to maintain epoch freshness across restart must remain read-only.
This is not durable exactly-once execution or a new authentication mechanism.

## Versioning and evidence

Protocol 0.4.2 uses limits family 2, `anvl-service-limits-v2`, proposal family 3
and `anvl-transaction-proposal-v3`. Append the cancellation and applied ceilings,
in that order, to the existing canonical big-endian limit fields. Both values
are therefore bound into proposal identity. Missing or substituted values and
old contexts must fail closed before applicability.

Generate separate successor schemas: payload family 2 and response envelope 2;
initialize and patch result envelopes become version 2. Limit-bearing method
metadata is version 2; unchanged document synchronization methods remain version
1. Unchanged inner query results, grants and application field meanings do not
gain new authority. Historical schemas and captured benchmark receipts stay
unchanged and are not live-compatible by implication.

The retained proposal records primary-source research and the finite comparison
of unbounded retention, eviction, dropping overflow and fail-closed exhaustion.
The tradeoff is bounded safety history versus availability, not DoS immunity.
The finite model and local tests are not a whole-service proof. Complete the
specified boundary, isolation, epoch, schema and mutation controls on Windows
and Ubuntu, followed by integration and measured costs, before closing delivery.

Rollback may disable mutation or retain read-only operation; do not present the
old unbounded implementation as production-safe. Durable journals, concurrent
cancellation and wider mutation scopes remain separate gates. This approval
does not authorize commits, pushes, language redesign or release claims.
