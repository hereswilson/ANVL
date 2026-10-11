# Remaining native-gate experiment batch

Owner requested this workflow on 2026-09-05: build the remaining experiments
with focused red/green checks, then run the broader matrix and iterate on its
failures. This changes scheduling, not the frozen semantic or evidence gates.
No production backend or parallel subagents are authorized by this workflow.

## Dependency and execution policy

- Fix P04's wrapper storage first. The failed raw 33-case layout run allocated
  separate 1,024-byte input and 1,032-byte output buffers per case in one frame,
  exhausting the unchanged 65,536-byte interpreter memory limit. Reuse one pair
  and clear both before every case. Preserve every comparison, all cases, and
  every limit. Prior controller and test snapshots are retained alongside the
  failed attempt. A 64-case regression must first reproduce the failure.
- Freeze P05-P08 details and build their independently testable modules before
  waiting for every expensive campaign to pass. Do not edit historical emitters,
  producer pins, or recorded results. New code imports existing interfaces.
- A sequential batch collects independent experiment failures. Missing/stale
  shared toolchain or containment prerequisites stop affected execution. A failed
  dependent artifact is marked blocked-by-prerequisite, never passed or silently
  substituted. Independent groups may continue and their logs remain separate.
- Performance runs are exclusive of heavy campaign work. Retain warmup and five
  measured repetitions, original samples, exact tools/commands, timer floor,
  machine interference, and failure status. Do not infer speed from correctness
  campaign timings or treat subprocess-wrapper RSS as isolated guest RSS.
- After a fix, rerun the failed group and all groups affected by shared changes;
  finish with focused and aggregate gates. Passing metadata is not fresh native
  execution. Negative scientific findings are valid results, not bugs to erase.

## Batch boundaries

P04 covers UB interpretation and its retained safety/admission complements.
P05 inspects reproducible cross-target object identities and bounded debug
metadata; unavailable platform SDK/link/run evidence remains explicitly absent.
P06 compares compile/runtime costs of frozen, runtime-dependent source-derived
probes using the existing three backends. P07 evaluates a deliberately bounded
independent structural translation/receipt checker and its unique detections,
false-premise controls, limitations and cost; it may be rejected as not worth
its complexity. P08 tests exact replay/binding and provenance-loss detection.

Detailed frozen cases live in `batch-probes.json` before affected execution.
Candidate comparison, sensitivity analysis, ordered production slices and
Decision 0044 follow the evidence. M3-GATE stays in progress until its complete
acceptance conditions and owner approval are satisfied.
