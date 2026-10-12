# Common Lisp

Screened 2026-09-29: conditions, recovery policy and cleanup for B6/B8
(F23/F24/F32, P02). This is a selected ANSI Common Lisp reference review, not a
whole-language, implementation, performance or ecosystem qualification.

[Index](README.md) · [Shared comparison and replay](../../experiments/process-018/interactive-screening.md)

## Primary evidence and contrary search

Inspected HyperSpec [condition-system concepts](https://www.lispworks.com/documentation/HyperSpec/Body/09_a.htm),
[restart-case](https://www.lispworks.com/documentation/HyperSpec/Body/m_rst_ca.htm)
description/options/examples/notes, and
[unwind-protect](https://www.lispworks.com/documentation/HyperSpec/Body/s_unwind.htm)
description/examples/notes. Hosted reference pages are rolling; no Lisp compiler
was installed or run. This review does not cover the entire condition protocol,
implementation bugs, concurrent handlers or a complete macro/object-system audit.

The condition description separates signaling situations from the dynamically
established handlers that respond. Conditions need not be errors; returning from
a handler declines to handle. This is useful separation of mechanism and policy,
not proof that arbitrary recovery is safe.

`restart-case` exposes dynamically available control choices with reports,
optional interactive arguments and visibility tests. Selecting a clause unwinds
the dynamic state before its body, so those restarts are no longer active there.
Multiple same-named restarts can exist. Our inference: an agent-facing recovery
description needs explicit identity, scope and effects; a name or visibility test
is not authorization to perform an external action.

`unwind-protect` performs cleanup before leaving its protected form, including
non-local exits. Contrary evidence is in the specification itself: that cleanup
is not protected by the same construct; an unconditional decrement can be wrong
if an earlier increment did not finish. A cleanup transfer can override the
original transfer, and some extent interactions are undefined. Cleanup syntax
therefore does not remove the need to track acquisition and failure precedence.

## Overlap, improvement and comparison

Related to [Koka](koka.md) handlers, [Rust](rust.md)/[Gleam](gleam.md) explicit
results, and [Scheme](scheme.md) control/cleanup, but not interchangeable.
Restart selection is not transactional rollback; interactive choice is not a
human or host grant. Preserve the existing failure/effect and P02 transaction
research instead of implementing separate mechanisms for each language name.

Our falsifiable hypothesis: data-only recovery proposals can preserve useful
choices while avoiding captured dynamic execution state. Compare explicit
Result plus manual repair, a library-level choice, and a checked proposal carrying
preconditions. A parser retry after a successful external write must not duplicate
that write; stale suggestions must not act on a new state. The shared dossier
owns common oracles, negative controls, cost axes and stop rules. Modern agents
can help construct/explain choices, but do not relax idempotence, scope or authority.

## Disposition and next evidence

**Reuse policy separation and acquisition-aware cleanup lessons; compare a
library/tooling representation; defer runtime restart semantics.** PROCESS-018
owns screening; B6/B5 owns cleanup/error precedence before API freeze, B8/P02
owns repair suggestions before productivity or live-authority claims.

The shared six-test ANVL replay concerns already implemented transactions, not
Common Lisp execution or a new recovery API. A deeper proposal needs a real
consumer, complete non-local-exit/effect semantics, a pinned implementation and
the shared comparison's frozen budgets. New public semantics require approval.
Reopen when ordinary Result/control flow cannot meet the consumer contract or a
retained authority invariant fails. Historical adoption causes are not established
by this reference review. C1 is scoped; B6/B8 deep reviews remain open.

## B6 recovery handoff — 2026-09-29

[The finite B6 review](../../experiments/process-018/failure-effects-review.md)
keeps recovery choices as data-only proposals until checked and authorized.
B8 owns replay/retry, stale authority and non-rollback acceptance before extending
automatic recovery; ordinary Result/manual recovery remains the baseline.
This completes the scoped B6 handoff, not B8 review, a Lisp execution or adoption
of first-class restarts. Historical C1 no-execution/coverage limits still apply.

## 2026-10-12 check

No corrections to the statements above. Version context: the standard is ANSI
Common Lisp (X3.226-1994) as rendered by the HyperSpec; the implementation
cited in the matrix is SBCL 2.6.9, released 2026-09-26 ([SBCL news](https://sbcl.org/news.html)).
The matrix details add HyperSpec-backed claims on DEFSTRUCT/EQUALP, sorting,
traversal side effects, closures, DEFMETHOD extension and condition slots; these
were read through a Harlequin-edition HyperSpec mirror because the LispWorks host
could not be fetched that day. No Lisp execution.
