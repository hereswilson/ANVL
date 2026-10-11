# Kaikai research and consumer checks

Added 2026-10-05 at owner request. **Partial documentary screening; no compiler,
runtime or agent experiment executed locally.** The
[source record](../language-matrix/records/kaikai.json) owns scope/version limits;
[exact questions](../language-matrix/details/kaikai.json) classify twelve
subfeatures, not the whole language. See the [generated profile](../language-matrix/profiles/kaikai.md).
No ANVL support, accepted semantics or LOG-005 prerequisite changes.

## Findings and counterevidence

Kaikai's [overview](https://github.com/kaikailang-org/kaikai) combines effects,
optimized reference counting, isolated tasks and an integrated compiler workflow.
Reuse our [Koka record](koka.md) and existing actor/effect comparisons: the value
of this comparator is composition and practical boundaries, not relabelling
shared prior art as a new discovery. Self-hosting and C/native parity are
author-reported; shared frontend errors can survive both backends.

The [typed-hole contract](https://github.com/kaikailang-org/kaikai/blob/main/docs/typed-holes.md)
uses local-first context, explicit scope expansion and shallow candidate synthesis.
That is an ergonomic comparison for ANVL, not proof of better completions or a
hard token bound. Kaikai permits unfinished holes to reach runtime panic unless
strict checking is requested. **Retain ANVL's existing mandatory build rejection**;
this research does not approve changing it.

The [concurrency document](https://github.com/kaikailang-org/kaikai/blob/main/docs/structured-concurrency.md)
describes joining nurseries, cooperative cancellation and cross-thread copying.
It also records warning-only opaque brand flows and non-typechecking wrapper
examples. These are useful test boundaries, not evidence of complete isolation
or guaranteed bounded cancellation. Panic and recoverable task failure differ.

Most importantly, the [historical AI-authoring experiments](https://github.com/kaikailang-org/kaikai/blob/main/docs/llm-authorship-baseline.md)
report no supporting direction for JSON tooling on two small tested slices.
Tool use after completion, runtime diagnostics/source inspection and unequal
problem-solving paths limit causal interpretation. This is author-reported,
small/confounded counterevidence, not a universal rejection of structured tools.
The April/May study dates remain distinct from the October documentation read.

## Existing owners and proposed checks

These are unrun extensions to existing comparisons, not new prerequisites.

| Activation and existing owner | Alternative and discriminator | Measurements and stopping rule |
| --- | --- | --- |
| B3/B8/P01, next authorized completion or repair study | Existing ANVL context/plain text versus local-first expandable context and bounded candidates. Freeze independent behavioral tasks, model/docs/budgets and exact tools; include private-name leakage, stale context and a type-correct but wrong candidate. | Correct-change success, all tokens, elapsed/compiler time, repair rounds and review effort. Record actual tool use and failures before success, not commit times or lines/min. Retain no-advantage results; stop expanding interfaces without demonstrated demand. |
| B5/B6, next memory/task consumer | Current single-owner/scoped-join controls versus counting plus isolated task scopes. Independent event/drop histories cover cross-scope handles through helpers/containers, child effects, failed siblings and non-yielding cancellation. | Copy bytes, counting/retention, peak memory and latency tails. Distinguish cancellation requested, observed and joined. Stop on safety/progress failures; warnings cannot be silently counted as rejections. |
| B9/B10, next bootstrap or backend-parity gate | Existing bootstrap/reference controls versus self-host/C/native paths. Require independent literal semantic expectations and seeded wrong-lowering faults, not only matching outputs. | Build/rebuild time, memory and reproducibility with pinned inputs. Self-host fixed points and shared-frontend parity cannot establish complete correctness. |

Units, regions, refinements and pipe-family ergonomics were only seen at overview
level. They remain unreviewed comparison leads; no full implementation or
performance claims follow. At each activated owner, pin the implementation and
check current limitations before execution. Reopen for changed semantics,
measured user friction or a new real consumer, not a release number alone.

## Watch and disposition

Include Kaikai in the [shared language watch](watch.md). Prioritize effect/task
composition, copying/retention, strict-hole behavior, context/schema changes,
backend gaps and new independently interpretable authoring results. Route through
the [feature audit](../feature-design-evidence-audit-2026.md) and
[AI-native contract](../../experiments/process-018/ai-native-contract.md).
Disposition: **retain the comparator and contrary evidence; do not import its
safety defaults or claim an ANVL productivity result**. Frozen checkpoint 021 is unchanged.
