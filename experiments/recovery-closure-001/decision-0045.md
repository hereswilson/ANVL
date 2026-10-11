# Proposed Decision 0045: explicitly bounded service session state

- Status: proposed — owner approval required; no limit/schema change implemented
- Owner: hereswilson
- Scope: DELIVERY-004 compiler service; no source-language or M3 change

## Recommendation

Keep ANVL's tested pre-cancellation and one-use approval behavior, but give their
retained state separate, explicit negotiated limits. Fail closed at exhaustion;
never evict an ID or silently forget a cancellation or used proposal. Reuse the
existing service, sets, typed errors and trusted-host epoch boundary. No dependency,
async runtime, background retry, persistent store or new approval issuer.

| New limit | Default server ceiling | Meaning |
| --- | --- | --- |
| `max_retained_cancellations` | 4,096 | Distinct unmatched cancellation IDs in this session |
| `max_applied_transactions` | 65,536 | Distinct committed proposal IDs retained for this session |

These positive maxima are independently named and intersected with the server
ceiling, not aliases for JSON, parser or tree budgets. Defaults are conservative
starting engineering choices, **not measured optimal values**. Raw ID payloads
alone are 32 KiB for cancellation integers and about 4.44 MiB for 65,536 rendered
SHA-256 IDs; collections/string overhead and peak process memory are additional.
Test reduced ceilings to exercise exhaustion cheaply; measure real costs in
DELIVERY-005. Raising a deployment ceiling later requires documented resource
evidence, not an AI-generated permission or a claim of unbounded capacity.

## Exact exhaustion behavior

1. Duplicate cancellations do not use another slot. A matched request consumes
   its retained cancellation and returns `request_cancelled`, as today. Before
   initialization use the server ceiling; initialization that would lower the
   negotiated cap below already-retained state fails without discarding IDs.
2. An additional distinct cancellation at capacity latches session quarantine.
   Notifications receive no JSON-RPC response. No later semantic result, source
   change, approval check or apply may succeed; requests return the existing typed
   `budget_limited` code with a reason and `retryable:false`. Do not resume merely
   because some retained IDs are consumed: the overflow ID was not retained.
   Ignore further notifications in the quarantined session; the client closes
   the stream. No automatic restart or retry.
3. At the committed-proposal cap, reject a **new** approval-check/apply with
   `budget_limited` before mutation. Used proposals still return
   `transaction_already_applied`. Keep all used IDs. Ordinary read-only queries,
   source synchronization and validation can continue if the cancellation state
   is healthy. Document close/reopen does not replenish this safety budget.
4. A fresh read-only session requires ordinary initialization and exact source
   resupply. For mutation, the trusted host must establish a fresh approval epoch
   and obtain fresh independent approval. The service must not mint or advance
   authority itself. The existing epoch check rejects old grants; the host must
   maintain freshness across restart or stay read-only. This is not durable
   exactly-once execution, a credential store or automatic human authentication.

## Versioning and migration

Use protocol 0.4.2 and a new limits family/identity domain (`anvl-protocol-limits/2`,
`anvl-service-limits-v2`). Version the proposal family to 3 because it embeds these
limits; version affected enclosing native payload schemas/method envelopes where
their required shape changes. Unchanged grant/application field meanings do not
need invented capabilities. Bind both new fields in canonical order and reject
missing, stale or substituted limit/context identities before applicability.
Do not silently redefine published schema families or reinterpret an old grant.

Approval permits the corresponding scoped authority/registry/generated-asset,
adapter, test and evidence updates. Preserve old study scores and captured
receipts; requalify current tooling separately. Old-profile fixtures remain
historical, not automatically valid under the new context. This does not authorize
commit/push, language redesign, native-backend changes or an enlarged mutation scope.

## Evidence and alternatives

- Real wire tests retain 1,024/2,048/4,096 cancellations even before initialization.
  Existing per-message limits do not bound a session. A new real workflow commits
  65 distinct proposals with at most one open document, then rejects all 65 used
  grants after reopening. These finite cases plus uncapped insertions establish
  the gap, not an empirical infinity or a production load benchmark.
- The [finite comparison](retention-policy-model.py) uses capacity two, three IDs
  and up to six transitions. Unbounded retention exceeds the cap; eviction and
  dropped overflow produce lost-cancellation/reused-grant counterexamples. The
  fail-closed candidate has no such violation in the explored model, at the
  explicit cost of quarantine/denial. It is not a proof of the Rust service.
- [LSP 3.18 source](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_specifications/lsp/3.18/specification.md)
  permits implementation-dependent handling of `$/` notifications, acknowledges
  synchronous cancellation limits, and requires a response for a canceled request.
  [lsp-server's request queue](https://docs.rs/lsp-server/latest/src/lsp_server/req_queue.rs.html)
  cancels registered pending requests. That is a useful alternative, not authority
  to silently discard ANVL's existing pre-cancellation behavior.
- [CWE-770](https://cwe.mitre.org/data/definitions/770.html) supports explicit
  resource/exhaustion limits and a safe failure posture, not these particular caps.
- Switching to pending-only cancellation would simplify state, but change behavior
  and provide no mid-compute cancellation in this synchronous implementation.
  Global non-reused generation allocation could remove the used-ID set, but would
  change cross-document generation/receipt rules and still need overflow/restart
  authority rules. Durable replay journals add storage and recovery scope. Keep
  those as alternatives before long-lived/high-throughput or concurrent service
  promotion, not speculative machinery in this bounded local slice.

The principal tradeoff is safety and bounded memory versus availability: a hostile
or defective peer can force quarantine, and sufficiently long mutation sessions
must obtain a fresh host epoch and approvals. Small limits never grant permission
to evict or auto-reapprove. This proposal does not claim DoS immunity.

## Acceptance after approval

Use fail-first real service tests for cap−1/cap/cap+1, duplicates, consumption,
pre-initialization negotiation, latched overflow, no notifications-as-responses,
no late success or source mutation, used-ID preservation across close/reopen,
read-only operation at the apply cap, stale/missing/substituted limits, and fresh
host epoch behavior. Reproduce on Windows/Ubuntu, retain mutation controls and
model limits, then run the aggregate delivery gate. If these fail, keep the goal
incomplete; do not raise limits or weaken checks merely to pass.

Rollback: retain read-only local service and disable mutation if necessary. Do
not restore unsafe unbounded retention as a production-ready fallback. M3 and
RELEASE-001 keep their existing gates.
