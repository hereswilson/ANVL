# Blood

**2026-12-14 UTC · partial documentary review.** [Blood](https://blood-lang.org/)
here means [Kit Langton's Blood](https://github.com/anomalyco/blood/commit/5a34411bb54248d821159028fedd37de91f726ec). Its public
tree describes a self-hosting compiler but announces the source and standard
library for later. The [December 10–11 releases](https://blood-lang.org/changelog.md)
are five applications, not a compiler release. See the [source map](../language-matrix/profiles/blood.md)
and [individual questions](../language-matrix/detail-profiles/blood.md).
No installation or execution in this review.

## What is worth testing

- **When to skip work.** [bawk](https://blood-lang.org/bawk) recognizes
  particular AWK programs and otherwise uses its VM. [bjq](https://blood-lang.org/bjq)
  can follow a simple key chain without materializing a tree, but an optional
  step changes error handling and goes through the full evaluator. Duplicate
  keys also matter: a first-match shortcut can return the wrong value.
  These are application algorithms, not evidence that a compiler automatically
  optimizes arbitrary loops.
- **What the signature tells a caller.** [bdu](https://blood-lang.org/bdu)
  shows a required OS service separately from a possible error. [bgrep](https://blood-lang.org/bgrep)
  describes substituting a filesystem in tests and requiring a descriptor to
  be consumed on every path. An effect annotation, an actual host grant and a
  cleanup guarantee answer different questions.
- **What can be reused after an edit.** The [overview](https://blood-lang.org/index.md)
  reports 32 ms for a recheck using definition hashes. A hash by itself cannot
  say whether an unchanged caller is still valid. Neither this number nor
  [Markdown for agents](https://blood-lang.org/llms.txt) establishes a faster
  correct change. Compare [Unison](unison.md) for definition identity.

## Reuse existing comparisons

Proposals for the [existing owners](../feature-design-evidence-audit-2026.md),
not new requirements or approved syntax:

| Trigger | Smallest check and control | Decision |
| --- | --- | --- |
| Next native scan change (F04/F05/F33, B2/B10) | Compare an eligible word counter and one that also needs the previous character. Require literal expected outputs on empty, repeated-separator and split UTF-8 inputs, plus agreement with the general path. A forced wrong plan must fail. | Separate startup from throughput; record p50/p95, peak RSS and binary size. Keep fallback for unproved shapes. Drop any mismatch or win lost to startup or memory cost. |
| Next resource or service boundary (F17/F20/F23/F24, B4/B5/B6/B7) | Compare explicit provider plus typed result with a service/failure summary. Omit a grant, then fail after acquisition. Expect no unauthorized access and exactly one cleanup on the admitted failure path. | Keep current authority. Reject any missed denial, leak or changed error order. Revisit only if a real caller benefits or a compiler release supplies enforcement evidence. |
| Next edit-cache decision (F32/F34, P03/P06, B8) | Change a callee's service requirement without changing its return type; include an unrelated edit and a stale cache hit. Compare diagnostics and affected tests with a clean rebuild and a hand-labelled caller. | Reject missed invalidation. Measure cold and incremental latency, memory and total time to a correct edit. Keep full checking unless reuse is reliable and worthwhile. |

## Counterevidence and watch

The authors report an 8.2% gain from parallel filtering in bawk at a peak RSS
cost of 3.2 to 12.1 MiB, and slower tiny startup than system awk. The
[ANVL comparison](../../examples/native-tools/README.md) covers particular
ASCII workloads, not general AWK compatibility. For [bfd](https://blood-lang.org/bfd),
sorted equality does not demonstrate output order; for bdu, identical totals
can hide different hard-link attribution. Reported tool results are not
whole-language rankings.

Use the [shared watch](watch.md) to revisit the compiler and library when
a pinned release allows negative tests, clean bootstrap checks and review of
dependency invalidation. Keep application versions separate from compiler
versions. Do not infer safety or comparative speed from the project description.
