# Kaikai research and consumer checks

Added 2026-10-05 at owner request. **Documentary review completed 2026-12-14 UTC
across F01–F34; no compiler, runtime or agent experiment executed locally.** The
[source record](../language-matrix/records/kaikai.json) owns scope/version limits;
[exact questions](../language-matrix/details/kaikai.json) cover 12 subfeatures
on 2026-10-05, 150 on 2026-10-12 and 168 classified on 2026-12-14, plus two
investigated but unresolved. Uncited questions and unrefreshed book-era
examples are not claims about the current release.
See the [generated profile](../language-matrix/profiles/kaikai.md).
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

The initial screening saw units, regions, refinements and pipe-family ergonomics
only at overview level. See dated updates below. No full implementation or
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

## 2026-10-12 check

Re-read the README, VERSION, homepage, typed-holes document and authorship
baseline, and read the companion book's source on GitHub (chapters 1-9, 11-16
and appendix D; validated against 0.139.6, Hanga Roa edition). No execution.
The repository now reads **0.141.0**, and its main branch page shows a single
commit, so the earlier v0.130.0 pin may no longer be browsable.

Not read (HTTP 429 from the fetch proxy): the kaikai-lang.org book pages
(`/en/book/ch03`-`ch06`), `llms.txt`, and the repository reference docs
`docs/design.md`, `docs/effects.md` and `docs/structured-concurrency.md` (S3).
The record then remained a **partial review**: every broad cell had a
classification, but it rests on a book that calls itself "a reading book, not a
reference manual", in an edition the README calls unstable.

- Corrections: Perceus reference counting, effect rows/handlers, nursery
  joining with cooperative cancellation, and per-fiber isolation moved from
  partial to `language` (the book documents them); native compilation moved to
  `tooling`.
- Newly established, with sources: no classes or inheritance; no `for`/`while`
  statements (recursion with a tail-call guarantee); exhaustiveness is a compile
  error; `Option`/`Result` with postfix `!` and no exceptions; protocols with an
  orphan rule, `#[derive]` and no higher-kinded parameters; contracts use an
  interval evaluator plus runtime asserts (no SMT solver); no borrow checker or
  garbage collector; `extern "C"` behind an `Ffi` effect without callbacks;
  handler `finally` clauses that do not run on panic; no async/await.
- Book points to confirm against the reference: the tour's "no `var`" wording
  versus `var` cells with `:=`; default `Int` overflow; `Vec` bounds; whether
  `and`/`or` short-circuit; cycle handling under Perceus.

## 2026-12-14 UTC: targeted 0.207.0 recheck

[Snapshot](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/VERSION) (S24–S38): source inspection only.
The following supersedes conflicting October notes, not the whole review.

- **B3/B8/P01: compare suggestions, not permissions.** The
  [hole report](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/typed-holes.md) separates candidates
  needing effects from immediately usable ones. An open row admits any effect.
  A pattern hole reports one witness against **earlier** arms, `[]` for none,
  or `null` for unknown/inapplicable. The example omits `remaining` even though
  the [validator](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/scripts/validate_holes_json.py) requires it.
  At the next authoring trial, give the same expected type to a correct pure
  choice, a wrong pure choice and an effectful choice outside the allowed set.
  Check the buckets independently, then run the task oracle. Reject any grant
  expansion or unknown treated as exhaustive. Keep plain diagnostics unless
  correct first repairs or total repair cost improve at equal safety. The
  [older comparisons](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/llm-authorship-baseline.md)
  still show no benefit on their tasks, not a 0.207.0 result.
- **B5/B6: check the boundary.** [Effect rows](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/effects.md)
  support callback variables but specify one-shot resume, contrary to the
  older book. A parent Clock override does not reach
  [children](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/structured-concurrency.md); observe the
  child's effects separately. The [FFI](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/ffi.md) now
  accepts top-level C callbacks, not closures. At a comparable resource
  boundary, retain an alias through cancellation and check exactly one
  destructor call after the last release, not just successful return.
- **B9/B10: verify actual paths.** [Git locks](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/packages.md)
  exclude local paths; the resolver compares refs lexically. Record the selected backend
  before claiming parity: C fallback is not LLVM. The inspected runtime
  [wraps Int addition](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stage2/runtime/core_ops_io.h)
  and [traps invalid Vec indices](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stage2/runtime/perceus_vec.h).
  Keep ANVL's own checked arithmetic oracle.

The reference also confirms mutable `var` cells and no protocol defaults.

## Same-pin completion: what changes for ANVL

- **B2/B10, text traversal.** Both October slicing descriptions are obsolete.
  In [core.string](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stdlib/core/string.kai), `slice` uses byte offsets and
  panics on a split codepoint; `byte_slice` can return `None`. Repeated
  `char_slice` calls walk from the start. Reuse ANVL's
  [text cases](../../crates/anvl-elaborate/tests/source_text_queries.rs):
  in `aé🦀`, the crab starts at byte 3, scalar 2. If repeated scalar queries
  become hot, compare indexed lookup with a forward scan on doubling inputs.
  Measure bytes visited, elapsed time and peak scratch space. Reject a mixed-up
  index, altered logical read charge or no useful end-to-end gain.
- **B5/B10, ownership during lowering.** The [compiler pass](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stage2/compiler/perceus_payer.kai)
  releases a payload on a skipped edge when only the right operand reads it.
  The [fixture](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/examples/perceus/short_circuit_read_2146.kai) and
  [C harness](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stage2/Makefile) check output and tolerate fewer than
  100 reported leaks, not exact balance. At the next related lowering change,
  compare a guarded read with explicit branching. Require zero reads when
  skipped, one when taken and one eventual release either way for a sole owner.
  Force eager evaluation and omit the skipped release separately; reject a
  test that misses either. Compare retained bytes and build/runtime cost.
- **B7, only if outbound HTTP is authorized.** [net.http](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stdlib/net/http.kai)
  layers redirects over sockets. Origin checks strip named credentials but
  not custom secret headers; a cancellation annotation cannot interrupt the
  default blocking read. Against single-hop denial, simulate a redirect to
  an ungranted origin. Require zero second sends, even with credentials removed.
  Stop on an escaped effect. No host grant or networking feature is proposed.

The same pin also documents [stable list sorting](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stdlib/core/list.kai),
[tagged JSON sums](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stdlib/encoding/json_bind.kai) and
[bulk arena release](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/stage2/runtime/heap.h). The latter does not settle
arbitrary strong cycles. The [library map](https://github.com/kaikailang-org/kaikai/blob/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247/docs/stdlib-layout.md) assigns
restart trees to `ahu`; actual escalation limits remain unverified. Reopen
those questions at a relevant consumer or a changed implementation contract.
Neither source inspection nor the dated author study qualifies emitted backend
behavior, performance or current agent productivity.
