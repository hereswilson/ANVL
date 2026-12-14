# Blood

**2026-12-14 UTC · partial documentary review.** [Blood](https://blood-lang.org/)
here means [Kit Langton's Blood](https://github.com/anomalyco/blood/commit/5a34411bb54248d821159028fedd37de91f726ec). Its public
tree describes a self-hosting compiler but announces the source and standard
library for later. The [December 10–11 releases](https://blood-lang.org/changelog.md)
are five applications, not a compiler release. See the [source map](../language-matrix/profiles/blood.md)
and [individual questions](../language-matrix/detail-profiles/blood.md).
No Blood installation or execution in this review.

## What ANVL already does

| Shared problem | ANVL today | Useful difference to test |
| --- | --- | --- |
| Removing unnecessary checks | [Native code generation](../../examples/native-tools/README.md) can omit fixed-array checks after certain constant, mask, remainder or branch tests. Unknown indices keep the check. | Blood describes refinement types. Before generalizing, change an index after the comparison: an old fact must not authorize the new value. See [Vx](vx.md). |
| Avoiding unnecessary computation | The [native scan recognizer](../../crates/anvl-native/src/shared/native/codegen/scan/proof/whole.rs) derives a bounded transition table from checked code. The [opt-in Linux launcher](../../examples/native-tools/README.md) handles eligible word count and search; other programs retain worker isolation. | Explain which condition enabled or prevented a fast path, then show time **and** allocation cost. Do not assume a fast path is safe from a workload name or benchmark. |
| Dependencies, errors and ownership | [ANVL](../../DESIGN.md) distinguishes effects, explicit host authority, read/inout access and ownership transfer. [Typed result propagation](../../crates/anvl-elaborate/tests/source_propagation.rs) can report a recoverable failure, distinct from panic. | Show the required provider, possible errors and actual grants side by side. A closed effect set is not a service dependency list, and preventing double use is weaker than requiring consumption on every path. |
| Incremental checking | The [resident compiler](../../README.md) reuses work in memory. [Regression tests](../../crates/anvl-elaborate/tests/source_functions.rs) already catch a callee acquiring a panic effect while the caller text stays fixed. | Test transitive callers and stale diagnostics. A persistent definition cache is a separate design choice, not a prerequisite. |
| Building a compiler in its own language | ANVL has [bootstrap components](../../examples/bootstrap/README.md), not a complete self-hosted compiler. | Require a clean rebuild and compare outputs before drawing any conclusion from a self-hosting claim. |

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
| Next edit-cache decision (F32/F34, P03/P06, B8) | Extend the direct-call control to a three-function chain. Add a panic at the leaf, shift an unrelated span, then undo. Compare affected callers and diagnostic locations against hand-labelled expectations and a clean build. | Reject missed invalidation or stale locations. Measure warm and cold latency, memory and time to a correct edit. Fall back to full checking when dependencies are uncertain. |

## Counterevidence and watch

The authors report an 8.2% gain from parallel filtering in bawk at a peak RSS
cost of 3.2 to 12.1 MiB, and slower tiny startup than system awk. The
[ANVL comparison](../../examples/native-tools/README.md) covers particular
ASCII workloads, not general AWK compatibility. For [bfd](https://blood-lang.org/bfd),
sorted equality does not demonstrate output order; for bdu, identical totals
can hide different hard-link attribution. Reported tool results are not
whole-language rankings. The existing bgrep comparison fixes the ANVL search
literal at compile time but passes it to bgrep at runtime. Treat this as a
utility comparison, not a general regex or compiler result.

**Freshness control (B8):** the [machine-readable index](https://blood-lang.org/index.md)
listed bfd 0.1.1 and bdu 0.1.0 while the [changelog](https://blood-lang.org/changelog.md)
listed 0.1.2 and 0.1.1. If publishing ANVL agent examples, bind them to the
actual CLI revision. Try an older example against a changed command and flag
the mismatch before recommending a fix; a second hand-maintained API would
recreate the problem.

Use the [shared watch](watch.md) to revisit the compiler and library when
a pinned release allows negative tests, clean bootstrap checks and review of
dependency invalidation. Keep application versions separate from compiler
versions. Do not infer safety or comparative speed from the project description.
