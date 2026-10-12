# Kotlin

Catalogued 2026-09-29 from earlier inventory/routing work. Deepened 2026-09-29:
null boundaries, cancellation and resource transfer.
F07/F09/F16/F20/F23/F25; B2/B3/B4/B5/B6/B7/B8. Selected questions only.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Primary evidence and contrary limits

The rolling [null-safety documentation](https://kotlinlang.org/docs/null-safety.html)
distinguishes nullable values and guarded use, but explicitly lists initialization,
not-null assertion and Java interop exceptions. Platform types or a Java mutation
of a generic collection can bypass the apparent non-null invariant. Smart casts
also depend on the checked value not changing. This is stronger everyday guidance,
not a universal foreign-input proof.

The official [coroutines overview](https://kotlinlang.org/docs/coroutines-overview.html)
separates language suspension from the kotlinx.coroutines library's larger task API.
The [cancellation guide](https://kotlinlang.org/docs/coroutines-cancellation.html),
dated 2026-07-27 when inspected, says cancellation is cooperative. A custom
suspending operation need not cooperate; swallowing cancellation can break
propagation. It distinguishes cancel requests, joining completion, interruptible
blocking adapters, prompt cancellation losing a returned resource, and protected
cleanup that must finish. A suspending signature alone is not a stop guarantee.

The older cancellation URL returned no text; the upstream repository's redirect
note led to this current guide. Do not reuse stale snippets as if its example/API
surface were frozen. These rolling pages are not a pinned kotlinx.coroutines
binary, Kotlin compiler/runtime support matrix or JS/Native/JVM parity result.
No Kotlin command was returned by the checked Windows PATH query; none installed.

Strength: concise optional-value handling and explicit parent/child lifetime
conventions. Costs: foreign nullability and cooperative boundaries still need
contracts; a cancellation-aware return can complicate resource ownership.
Historical adoption/compatibility causes and full coroutine implementation behavior
remain outside this selected pass. The docs' worked examples are not our executions.

## Overlap, hypothesis and development route

[C#](csharp.md), [Gleam](gleam.md) and [Swift](swift.md) cover related optional/
typed API goals; [Go](go.md)/[Java](java.md) cover task completion. Reuse the
[shared dossier](../../experiments/process-018/managed-screening.md) and
[concurrency plan](../../experiments/memory-model-001/concurrency-comparison-plan.md),
not a Kotlin-specific scheduler candidate.

Our hypothesis: explicit acquisition/transfer states, combined with concise
checked optional handling, reduce forgotten edge cases without a separate feature
for every API. Compare variants/callbacks and ordinary cleanup against scope-bound
suspension and a checked transfer adapter. The same malformed foreign value,
cancel-after-acquire-before-delivery, repeated cancellation and delayed cleanup
histories must have declared results before measuring annotations, repair effort,
latency or retained resources. A generated wrapper must expose its ownership state.

**Reuse nullable-boundary and cancellation tests; compare library/API ergonomics;
defer new source suspension.** PROCESS-018 owns screening; B2/B7 before imported
data claims, B3/B4/B8 before call ergonomics, B5/B6 before task/cleanup publication.
B6 must consider feasible Rust/installed-host lifecycle probes without requiring
a Kotlin install; multi-target coroutine claims still require actual target work.
Freeze source/library/compiler and budgets at activation. New syntax, runtime or
dependency changes require approval. Reopen on a real async consumer, leaking
transfer, swallowed cancellation or changed upstream contract.

## B4 follow-through — 2026-09-29

The [shared abstraction review](../../experiments/process-018/abstraction-review.md)
adds the rolling official extension guide: static extension-receiver selection,
member precedence and the distinct dispatch receiver for member extensions.
Method notation therefore requires resolution/evolution tests. This is source
evidence, not a Kotlin execution or productivity result. B4/B8/B9 compare free
functions, discovery and unchanged call selection before any ANVL syntax gate.

## B5 acquisition/cancellation follow-through — 2026-09-29

The refreshed suspendCancellableCoroutine page displays kotlinx.coroutines 1.11.0.
Its resource-return and custom-interceptor limits inform
[B5's completed finite review](../../experiments/process-018/memory-concurrency-review.md):
13 Rust host witnesses include acquired-resource cancellation, a bounded worker
ignoring cancellation, lost acknowledgement after commit and payload release.
These execute the distinctions, not Kotlin's dispatcher or continuation behavior.
Generated/typed APIs must still expose ownership between acquisition and delivery;
source suspension and new cancellation guarantees keep their existing gates.

## 2026-10-12 check

No corrections. Current stable Kotlin is 2.4.21 (2026-10-08; 2.4.0 language
release 2026-06-03) per the [releases page](https://kotlinlang.org/docs/releases.html).
The [feature-status page](https://kotlinlang.org/docs/kotlin-language-features-and-proposals.html)
lists context parameters as Stable since 2.4.0 (explicit context arguments still
Experimental), when guards as Stable since 2.2.0 and rich errors only as KEEP
discussion. kotlinx.coroutines and multiplatform parity statements above were not
re-run; the cancellation guide was not re-fetched in this check.
