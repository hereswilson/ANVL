# Decision 0045 and recovery acceptance reconciliation

The accepted decision and owner-approval record govern protocol 0.4.2. Original
proposal, red/green logs and intermediate captures remain historical evidence.
Current qualification is the 35-test bound-authority Windows/Ubuntu runs in
`protocol-042-checkpoint.json`, plus the final aggregate delivery validation.

All named tests below are in `crates/anvl-service/tests/protocol_service.rs`.

| Required property | Direct evidence / boundary |
| --- | --- |
| STAB-PROP-001 convergence | `recovery_fault_sequences_preserve_other_documents_and_require_full_resync`: ten fault classes, two fresh runs each, exact full source resupply. Exhaustion is safe-stop, not autonomous recovery. |
| STAB-PROP-002 closure | `recovery_active_cancellation_overflow_rejects_late_work` and `recovery_cancellation_overflow_latches_before_initialization`: quarantine stays latched, including attempted initialization and requests using retained IDs. |
| STAB-PROP-003 quarantine | `recovery_malformed_document_notifications_quarantine_only_identified_documents`: five identifiable and three missing/unidentifiable controls; composed stale/reordered/hash/range faults. |
| STAB-PROP-004 restart equality | `recovery_disconnect_and_truncated_transport_never_continue_the_stream`: four failed-write offsets, two truncated inputs, fresh exact read-only resupply. |
| STAB-PROP-005 cache integrity | Non-applicable: no semantic cache. Mandatory corrupt/stale/full-recompute controls before cache introduction. |
| STAB-PROP-006 cancellation and disconnect | Default 4096 and reduced limits; cap/overflow, duplicate/consume/refill controls, nonretryable exhaustion and transport safe-stop. Synchronous message boundaries only. |
| STAB-PROP-007 duplicate behavior | `recovery_applied_limit_preserves_used_ids_and_read_only_access` and `recovery_used_grants_survive_document_close_and_reopen`: cap two with third proposal rejected, 65 distinct real commits with used-ID rejection, no close/reopen reset. |
| STAB-PROP-008 authority | `recovery_retained_limits_are_bound_into_proposal_identity`, `recovery_missing_zero_and_stale_limits_fail_closed`, `recovery_restart_with_new_host_epoch_rejects_old_approvals`: substitutions, missing/invalid values, old protocol/payload and old epoch rejected. Host must preserve epoch freshness or stay read-only. |
| STAB-PROP-009 isolation | Composed faults preserve another document's complete results and snapshot. Cancellation overflow deliberately quarantines the entire session. |
| Negotiation | `recovery_host_ceilings_intersect_and_reject_zero`, `recovery_retained_limits_negotiate_without_forgetting_cancellations`: host intersection, positive limits and no negotiation below retained state without forgetting. |
| No late mutation | Apply-cap test checks content hash and generation immediately after rejection, before close/reopen; active cancellation overflow is checked before dispatch. No automatic restart, retry, approval or eviction. |
| Migration and current tooling | Separate schema successors, `schema-migration-check.ps1`, current full synthetic adapter test and retained preparation replay; historical schemas and study scores preserved. |

Notification silence applies to valid JSON-RPC notification envelopes, including
malformed method parameters. Invalid transport/JSON or unrecognizable envelopes
are handled by the earlier framing/shape boundary, not misrepresented as valid
notifications. This is bounded recovery testing, not a proof over all schedules,
arbitrary memory corruption, durable exactly-once behavior or DoS immunity.

Memory measurements in DELIVERY-005 do not establish an optimal limit: defaults
4096/65536 remain provisional negotiated ceilings. All mutation grants in these
tests come from an explicit synthetic trusted host, never from service recovery.
