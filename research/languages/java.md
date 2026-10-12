# Java

Catalogued 2026-09-29 from earlier inventory/routing work. Deepened 2026-09-29:
resource-failure precedence and structured-task lifetime.
F10/F12/F15/F18/F19/F20/F21/F23/F25; B4/B5/B6/B9/B10. Selected questions only.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Primary evidence and contrary limits

[JLS SE 25, 14.20.3](https://docs.oracle.com/javase/specs/jls/se25/html/jls-14.html#jls-14.20.3)
defines acquisition left-to-right, closing in reverse, and closing already
initialized resources after later acquisition failure. A body exception remains
primary when closing also throws; closing failures become suppressed exceptions.
Other resources still get their close attempt. This preserves diagnostic context
but does not roll back effects or guarantee that a failing close actually released
the resource. The same selected rule was checked in
[SE 11](https://docs.oracle.com/javase/specs/jls/se11/html/jls-14.html#jls-14.20.3);
the whole specifications were not audited.

[StructuredTaskScope in JDK 25](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/concurrent/StructuredTaskScope.html)
is explicitly a **preview API**, not a timeless Java language requirement.
It confines child lifetime to scope closure and uses interruption for cancellation.
An unresponsive child can delay closure indefinitely; a configured timeout
requests cancellation, not guaranteed total-operation completion by that deadline.
Scoped value binding lifetime likewise does not make a mutable referent safe
without suitable synchronization. These are library/runtime contracts, not proof
that Java syntax, GC or virtual threads alone ensure safe sharing.

Direct JEP 505/491 retrieval/find attempts did not yield usable text in this pass;
the versioned API above supports the narrowed task claims. Search excerpts about
pinning changes were not promoted into a current scheduler-support claim. No
claim that old virtual-thread limitations remain true in every later release.

Strength: explicit resource/error context and task lifetime structure. Costs:
failure aggregation policy must be learned, cooperative work can defeat bounded
shutdown, and shared object graphs still need coordination and reclamation
measurement. This selected review does not cover all generics/modules, GC/JIT
implementations, platform interop or historical adoption causes.

## Overlap, hypothesis and development route

[C#](csharp.md), [C++](cpp.md) and [Common Lisp](common-lisp.md) expose
different cleanup/failure outcomes; [Kotlin](kotlin.md)/[Swift](swift.md)
supply related structured-lifetime alternatives. They are not interchangeable
desugarings. Our hypothesis: an explicit completion record or library adapter
could preserve ANVL's approved failure result while retaining useful secondary
cleanup diagnostics. Compare current Result/cleanup, scoped acquisition and
an explicit event/secondary-error record before selecting new syntax.

The [shared dossier](../../experiments/process-018/managed-screening.md) supplies
literal event/exception counterexamples and routes B6's feasible local replay.
Windows PATH exposes javac/java under an Adoptium JDK 11 installation directory;
no compiler version command or witness was executed here. That is a lead for
SE 11 cleanup, not availability of JDK 25 preview concurrency. Pin binaries and
budgets before any trial. No installation is required merely to finish C1.

**Reuse resource-lifetime/diagnostic lessons; defer preview API transplantation.**
PROCESS-018 owns screening; B4/B6 before abstraction/failure ABI freeze, B5/M6
before task/shared-state promotion, B9/B10 before deployment/performance promises.
Use the [existing concurrency comparison](../../experiments/memory-model-001/concurrency-comparison-plan.md)
for equal accepted-work, blocked-child and graph/resource histories. New exception,
scheduler/GC or dependency contracts require approval. Reopen on a real service,
lost failure context, cancellation mismatch or measured graph cost; AI-generated
handling code must pass the same independent histories.

## B6 executable follow-through — 2026-09-29

[The focused B6 review](../../experiments/process-018/failure-effects-review.md)
now pins and executes installed Temurin 11.0.32.1+1. Three cleanup mechanisms pass
nine matched literal histories each; two intended fault variants reject.
Native self-suppression and disabled-suppression boundaries also pass. This
supersedes only C1's no-execution status for this narrow cleanup question, not
its preview-concurrency/deployment limits. Synthetic resources do not qualify
OS release reliability, cancellation, performance or ANVL source cleanup.
The owning handoff recommends a bounded completion-record comparison under B5/B6,
not Java exceptions or changed ResourceAbort guarantees.

## 2026-10-12 check

No corrections; the JDK 25 statements above remain scoped to JDK 25. Later
releases have shipped: JDK 26 ([release notes](https://www.oracle.com/java/technologies/javase/26-relnote-issues.html),
2026-03-17) and JDK 27 ([release notes](https://www.oracle.com/java/technologies/javase/27-relnote-issues.html),
2026-09-15). StructuredTaskScope is still a preview API in both (sixth and seventh
previews), so the "defer preview API transplantation" disposition stands.
Scoped values were finalized in JDK 25 ([JEP 506](https://openjdk.org/jeps/506)).
Value classes ([JEP 401](https://openjdk.org/jeps/401)) are not in JDK 26 or 27.
No JDK was run for this check.
