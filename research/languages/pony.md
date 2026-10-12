# Pony

C1 selected-mechanism screening: 2026-09-29. Selected rolling official tutorial
sections; no pinned compiler/runtime or Pony execution. The alternate .org
capability URL failed to open; the existing .io primary pages were inspected.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources, strengths and limits

- [Passing/sharing](https://tutorial.ponylang.io/reference-capabilities/passing-and-sharing.html):
  iso transfers readable/writable access; val permits immutable sharing; tag
  carries identity and can send actor behaviors. Readable box alone is not the
  globally immutable sharing guarantee. Static access checking is a useful
  mechanism; the tutorial's cost claims are not ANVL measurements.
- [Scheduling caveat](https://tutorial.ponylang.io/gotchas/scheduling.html):
  non-preemptive behaviors and long foreign calls can monopolize scheduler threads.
- [Backpressure](https://tutorial.ponylang.io/runtime-basics/backpressure):
  overload can mute sending actors until downstream queues recover; muted actors
  affect quiescence. This explanation gives no application-specific hard byte
  bound or measured fairness guarantee.
- [Trust boundary](https://tutorial.ponylang.io/object-capabilities/trust-boundary):
  C FFI is trusted code that can violate language guarantees. The documented
  safe-package allowlist restricts which packages may make those calls, not what
  arbitrary permitted native code can do.

**Boundary:** access safety, I/O authority, scheduling progress, overload recovery
and foreign trust must not be merged. No current bug rate, historical deployment
comparison or universal deadlock claim was established by this tutorial screening.

## ANVL hypothesis and overlap

F19/F21/F25/F26; B5/B7/B10, P08. Reuse
[concurrency comparison](../../experiments/memory-model-001/concurrency-comparison-plan.md),
[shared screening](../../experiments/process-018/actor-host-screening.md),
RI-ACTORS, RI-SESSION-PROTOCOLS and HC-CAPABILITY-SEMANTICS.
Rust/Futhark ownership and Erlang messaging address overlapping but distinct parts.

**Hypothesis:** owned transfer/immutable sharing plus bounded admission and an
inspectable authority/lifetime summary could improve safe service composition
without adopting a universal actor runtime. Keep copied messages and locked
state as serious controls. Test aliases hidden in wrappers, illegal use after
transfer, long bounded behavior, downstream overload and a needed control message
whose sender is throttled. Test FFI authorization separately from reference access.

**Disposition/owner:** B5/M6 for sharing/progress, B7 for foreign authority and
B10 for model-to-code claims. Prerequisites: equal capacity/effect/completion
contract, compiler pins and independent history/resource checker. Reject unsafe
aliases, unauthorized effects, lost accepted work or budget excess before cost
scoring. Preserve Decision0023/FORMAL-001 and existing source/runtime gates.
Reopen on real payload-copy/retention costs or required concurrent service work.

## Remaining evidence

No compiler diagnostic, RSS, backpressure-liveness or native-containment result.
A bounded protocol model can expose a circular dependency but cannot validate
Pony's scheduler or ANVL weak-memory behavior. Pin implementation before trials.

## 2026-10-12 check

The current ponyc release is 0.75.0 (2026-10-11, per
[GitHub releases](https://github.com/ponylang/ponyc/releases)). The tutorial
remains rolling. No corrections to the statements above. Two facts were added
to the matrix:

- [Equality](https://tutorial.ponylang.io/expressions/equality.html): `==`
  calls `eq`, and the default `eq` is identity (`is`).
- [Match](https://tutorial.ponylang.io/pattern-matching/match.html): a match is
  exhaustive only when its type-only patterns cover the operand. Otherwise a used
  match result silently gets `else None`, unless the `\exhaustive\` annotation is
  present.

The [reference-capabilities page](https://tutorial.ponylang.io/reference-capabilities/reference-capabilities.html)
lists iso, val, ref, box, trn and tag, with defaults `ref` for classes, `val` for
primitives and `tag` for actors.
