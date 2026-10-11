# DELIVERY-005 measurement procedure — frozen before collection

Date: 2026-09-06. Preparation may proceed while DELIVERY-004 final integration
is still in progress; this document is not completion evidence.

## Retained cancellation memory

Use the real release-profile `anvl-service` subprocess with default limits and
no host approval. Five fresh processes for each of 0, 1024, 4096 and 4097 distinct
pre-initialization cancellations, in that fixed order per repetition. No tuning
between runs. A request/response round trip before and after ingestion establishes
that the service processed the messages; no arbitrary sleep is used as readiness.
At or below 4096 expect server_not_initialized for an unrelated request; at 4097
expect budget_limited and retryable:false. Never initialize or grant mutation.
Collect memory before and after ingestion, then close stdin and require clean exit.
Bound each child to 20 seconds; preserve failures rather than replace samples.

Windows: report working set and private committed bytes from
[PROCESS_MEMORY_COUNTERS_EX](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex).
Linux: report RSS and private clean+dirty bytes from
[`/proc/PID/smaps_rollup`](https://www.kernel.org/doc/html/latest/filesystems/proc.html).
These are process-level observations including runtime and allocator behavior,
not exact set allocations. Windows commit and Linux private resident pages are
different metrics. Preserve all samples, median and range; no cross-OS winner.
Record executable hash/size, platform, runtime and source revision/context.
Elapsed ingestion time includes host serialization and pipe transfer, not pure
compiler CPU time. No memory claim for applied transactions follows from this test.

## Remaining delivery measurements and comparison

Measure source/wire/artifact bytes for the exact telemetry source and authorized
3-to-5 literal change; retain functional expectations and reference/SSA/Wasm
checks. Compare only equivalent source variants on the same accepted subset and
same inputs. Existing defect closures do not prove an optimal language design.
Compiler/runtime measurements need repeated release-profile executions, explicit
warmup/startup scope and exact tool/engine identities. Applied-ID retention costs
need a separate real authorized test-host campaign or a clearly labeled allocation
experiment; raw string-length arithmetic is not observed heap use.

Use a real installed tokenizer only when its implementation and vocabulary are
available offline and identifiable. Otherwise token counts remain unavailable;
never substitute bytes/4 or guessed provider billing. Provider participant totals
remain unavailable even if a local vocabulary can count the visible text.
Preserve the fresh pilot and original study as frozen capture-time evidence.

No defaults, source syntax, authority or benchmark outcomes may be adjusted to
improve these measurements. Any changed procedure gets a successor record before
new collection. Full integration and current-state evidence reconciliation remain
required before closing the goal.
