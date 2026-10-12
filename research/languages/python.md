# Python

C1 selected-mechanism screening: 2026-09-29. Deepens the inherited 2026-09-06
inventory; this is not a whole-language or interpreter qualification.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources and findings

Primary references inspected in the versioned 3.14 documentation (retrieved
heading 3.14.7; not an installed-interpreter claim):

- [Compound statements](https://docs.python.org/3.14/reference/compound_stmts.html):
  definition-time defaults can share a mutable object across calls. Context
  managers make scoped cleanup reusable, but their exit method may suppress an
  exception. A finally return can replace a pending outcome; 3.14 adds a warning
  for return/break/continue there.
- [Typing](https://docs.python.org/3.14/library/typing.html): annotations do not
  enforce runtime input validity. NewType's runtime operation preserves the
  supplied object's identity; nominal checking is not a validating constructor.
- [contextlib](https://docs.python.org/3.14/library/contextlib.html): aclosing
  provides deterministic async-generator cleanup on early exit in the same
  execution context. Iteration syntax alone must not be assumed to supply that
  lifetime contract.

Strength: ordinary library protocols can support readable resource/stream APIs.
Contrary boundary: concise calls do not reveal all evaluation and cleanup policy,
and annotations cannot establish a foreign value's validity. The explicit
factory/decoder/scope alternatives add code but make those obligations visible.
These are different design tradeoffs, not evidence Python is generally unsafe.

## ANVL hypothesis and overlap

F05/F07/F08/F09/F23/F32; B2/B3/B6/B8. Reuse the
[log workload](../../experiments/log-cli-001/plan.md) and
[shared API comparison](../../experiments/process-018/dynamic-api-screening.md).
Rust/Gleam/Ruby cover the same callable question; Java/C++ cover cleanup, and
Gleam/TypeScript cover validation. Do not add a new mechanism per comparator.

**Hypothesis:** options records plus explicit factories/scoped library operations
can achieve comparable usable density while keeping state sharing, input checking
and early-exit release explicit. Compare with defaults/generator/block notation
on identical repeated-call and failing/early-stopped log tasks. A concise design
loses if it changes the required input set, shares unwanted state, misses cleanup
or increases total diagnosis/repair cost. Measure retention and allocations as
well as source tokens; no measurements are available here.

**Disposition/owner:** library-first comparison, B2/B3/B6/B8 before call/stream/
decoder API freeze. Prerequisites are a pinned implementation, literal effects
and acceptance fixtures, and equal cleanup semantics. New syntax or failure
policy needs approval. Reopen for a real awkward API or observed lifetime bug.

## Limits and next evidence

No Python program executed. The 3.14 warning is a documented evolution example,
not a claim about all older interpreters or adoption history. Historical adoption
causes and alternative-checker diagnostics remain unassessed. During B3/B6 review,
select the repeated mutable-default versus factory and early-close cases if they
distinguish ANVL choices; do not wait for a new concurrent runtime to study calls.

## 2026-10-12 check

No corrections to this note; the statements above stay scoped to the 3.14
documentation. (Matrix: F12 now credits the `abc` module, not only checker
Protocols.)
Python 3.15.0 was [released](https://www.python.org/downloads/release/python-3150/)
on 2026-10-09 and docs.python.org/3/ now shows 3.15.0. [What's New in 3.15](https://docs.python.org/3/whatsnew/3.15.html)
adds explicit `lazy` imports, a UTF-8 default for text I/O without an encoding,
a built-in `frozendict` (hashable only when its contents are, order-insensitive
equality) and a `sentinel` builtin. The 3.14 `finally` warning cited above is
unaffected. The 3.15 execution model still states the termination model of
error handling (no resume-and-retry from a handler). Typing, exceptions and
Hypothesis pages could not be fetched today (rate limit), so those remain
open questions in the matrix. No interpreter was run.
