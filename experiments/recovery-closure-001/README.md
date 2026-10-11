# DELIVERY-004 recovery closure — historical implementation evidence

Reading note, 2026-09-26: [DELIVERY-004](../../tasks/DELIVERY-004.json) and the
bounded [delivery closure](../delivery-closure-001/closure-audit.md) are complete.
The results below describe the 2026-09-06 checkpoint, not current-input
requalification. Use [DESIGN](../../DESIGN.md) for current status and limitations.

Checkpoint status (2026-09-06): Decision 0045 is accepted and implemented in protocol
0.4.2. [Migration evidence](protocol-042-checkpoint.json) preserves real red/green
cycles and separate successor schemas. The expanded suite passes 35 tests on
Windows and Ubuntu, including source checks immediately after rejected apply,
before close/reopen could hide an unintended mutation.
The current adapter's retained six-call preparation replay succeeds with no
approval/apply calls. No fresh participants or frozen scores were rerun.

| Property | Current bounded evidence / remaining boundary |
| --- | --- |
| STAB-PROP-001 | Ten composed fault classes and explicit full-source resync; exhausted sessions stop safely, not autonomously recover |
| STAB-PROP-002 | Quarantine remains latched before and after initialization, even for retained IDs or later initialization attempts |
| STAB-PROP-003 | Malformed/stale/reordered document events quarantine only an identified existing document |
| STAB-PROP-004 | Fresh-instance parse/analysis equality; client must resupply exact source |
| STAB-PROP-005 | No semantic cache; non-applicable until a cache is introduced and qualified |
| STAB-PROP-006 | Default/reduced cancellation ceilings, consumption, duplicates, lower negotiation rejection, four interrupted writes and two truncations; no mid-compute preemption |
| STAB-PROP-007 | Duplicates use no cancellation slot; close/reopen does not erase applied IDs; new work at the commit cap is rejected |
| STAB-PROP-008 | Both retained limits bind proposal identity; missing/zero/negative/string values and old protocol/payload initialization reject; used grants and old host epochs reject; no automatic authority creation |
| STAB-PROP-009 | Other-document results remain equal under composed document faults; session-wide cancellation exhaustion intentionally blocks every document |

The [acceptance audit](acceptance-audit.md) and
[delivery consolidation](../delivery-closure-001/results.json) record current
schema/adapter qualification, costs, full integration and final record status.
Defaults remain provisional. There is no full-service proof, durable replay
guarantee, DoS immunity or release claim.

## Historical pre-approval inventory (superseded by current status above)

The following records the original discovery and proposal state, not current
implementation status. Its uncapped insertion and approval-blocked descriptions
apply to the original capture-time source, whose hashes remain in results.json.

This inventory is not nine passing stabilization proofs. The [accepted
addendum](../protocol-service-001/stabilization-addendum.json) remains authority.
Two TDD fixes now enforce existing contracts: malformed document notifications
quarantine the identified existing document, and approval preflight rejects
already-consumed proposals just as apply does. No source meaning, new grant,
public limit or retry policy changed. [Decision 0045](decision-0045.md) proposes
versioned retained-state limits and exhaustion behavior; it is not approved.

The first real red exposed the recovery locator's strict close-message type:
it rejected a change's normal `version` field. Untagged parameters could also
decode as another method and escape quarantine. The recovery-only locator now
reads the URI and never accepts malformed source/version data as synchronization.
Five identifiable and three missing/unidentifiable notification controls pass.
The second red exposed consumed approvals returning applicable after close/reopen;
the existing used-proposal guard now also protects approval preflight.

## Confirmed retained-cancellation gap

`recovery_unmatched_cancellation_retention_probe` exercises the real wire path,
without private-state injection or initialization. It sends 1,024/2,048/4,096
distinct cancellation IDs before their corresponding requests; every ID later
produces `request_cancelled`. Duplicate cancellation does not consume it; a second
request after consumption reaches `server_not_initialized`. Small per-message
limits (JSON items=32, operations/nodes=16, documents/edits=1) do not bound retention.
Windows and Ubuntu reproduce all three sizes. These finite observations plus
the uncapped `Service.cancelled` insertion establish the design gap; they are not
an empirical infinity or a heap measurement. The ignored diagnostic's pass means
**defect reproduced**, not safety verified. Replace it with accepted bounded-state
regressions when the exhaustion policy is settled.

`Service.applied` also lacks an insertion bound. A real campaign now commits 65
distinct proposals with at most one open document, then rejects all 65 consumed
approval checks and all 65 reapplications after close/reopen. Never evict this
protection to save space. Two restart tests show old-epoch approvals reject when
the trusted host supplies a new epoch; the service does not advance it. Protection
is in-memory, not durable, and host freshness is an explicit external dependency.

## Property inventory

Named tests are in `crates/anvl-service/tests/protocol_service.rs`. Windows/Ubuntu
now pass 28 service tests, including five new normal recovery regressions, with
two old measurements and the separate retention diagnostic ignored. Counts do
not add platform repetitions or individual observations. Strict Clippy passes.

| Property | Starting evidence | Remaining work |
| --- | --- | --- |
| STAB-PROP-001 finite convergence | `recovery_fault_sequences_preserve_other_documents_and_require_full_resync`: ten fault classes, two fresh instances each, ten responses each; transport safe-stop test | Retained-state exhaustion still open; no total self-stabilization claim |
| STAB-PROP-002 closure | Each sequence rejects partial recovery, accepts exact full replacement, rejects a duplicate rewind and recovers again | New exhaustion-state closure after approval |
| STAB-PROP-003 update quarantine | Wrong version/hash, future/stale version, empty changes, wrong result hash, invalid range, malformed change/version and wrong-method parameter shape | Fixed malformed notification route; retain these regressions |
| STAB-PROP-004 restart equality | Telemetry parse/analysis/recovery results are equal in fresh instances for every sequence and transport recovery | Client resupplies exact source; no persistent/distributed recovery |
| STAB-PROP-005 cache integrity | No semantic cache in `Service` | Non-applicable; activate corrupt/missing/wrong-snapshot controls before adding one |
| STAB-PROP-006 cancellation/disconnect | One-shot cancellation; four response-write failure offsets, two truncations, no subsequent complete response/retry; retained-state violation remains | Proposed caps/exhaustion require approval and TDD; no mid-compute preemption |
| STAB-PROP-007 duplicates | Exact didOpen no-op and stale full replacements in composed sequences; 65 used approval/apply rejections after close/reopen | New limit boundary duplicates still to test |
| STAB-PROP-008 authority | Existing grant/revocation/unauthenticated controls plus new preflight, epoch and isolation checks | Finite retention-policy mutations are not full service verification; cap boundary mutation controls remain |
| STAB-PROP-009 isolation | Every composed sequence compares another document's complete result/snapshot before fault and after recovery; malformed notification tests also isolate | Closed at these finite cases, not all schedules |

Persistent diagnostic-publication bookkeeping is absent; request-local results
still require response-write failure tests. Framing failure ends the stream;
client/operator restart and exact source resupply are dependencies, not automatic
useful recovery. No background retry, cache healing, distributed convergence,
Byzantine tolerance or arbitrary-memory recovery is claimed.

## Policy comparison and approval boundary

- Evict IDs: reject this direction; losing cancellations or used-grant protection
  is not safe resource management.
- Ignore unknown cancellations: changes ANVL's tested pre-cancellation behavior;
  do not silently switch it or imply synchronous work becomes preemptible.
- Independent retained-ID caps with fail-closed exhaustion: recommended in the
  exact proposal. The [finite policy model](retention-policy-model.py) finds
  lost-cancellation/reused-grant counterexamples for eviction and dropped overflow,
  and count overflow for unbounded retention. Fail-closed has no enumerated safety
  violation, but denies work. Both platforms produce the same semantic outcomes;
  this capacity-two/three-ID/six-step model is not a production proof or benchmark.

[CWE-770](https://cwe.mitre.org/data/definitions/770.html) supports defining resource
limits and acceptable exhaustion behavior while retaining a safe failure posture.
It does not select ANVL's cap or contract. A public limit/profile or authority
change requires an exact owner proposal; the pilot approval does not authorize it.

Run the diagnostic, not a fix verification:

```powershell
cargo test --locked --offline -p anvl-service --test protocol_service recovery_unmatched_cancellation_retention_probe -- --ignored --nocapture
```
