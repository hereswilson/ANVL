# JavaScript

C1 selected-mechanism screening: 2026-09-29. Fresh specification inspection plus
a bounded installed-Node witness; not a whole-engine or platform assessment.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources and actual observations

[ECMAScript abstract operations](https://tc39.es/ecma262/multipage/abstract-operations.html)
was retrieved as a rolling 2027 draft. Selected IteratorClose and CopyDataProperties
rules inform the preregistered
[API witness](../../experiments/process-018/dynamic-api-screening.md); no new
draft syntax, DOM or server I/O is exercised.

[Actual results](../../experiments/process-018/dynamic-api-witnesses-results.txt)
on Node 24.19.0 / V8 13.6.233.17-node.51, Windows x64:

- Breaking the test iterator invokes close. A close failure replaces break, but
  the already-thrown body error survives when both body and close throw.
- Spreading the test object invokes its getter immediately, stores an ordinary
  data property and retains the nested object alias.
- Four literal-oracle cases passed. Substituting descriptor copying failed the
  intended observation without changing fixtures or expected results.

Strength: iteration and object protocols offer compact, composable user APIs.
Contrary evidence: generic cleanup does not mean one universal error precedence;
copying values, preserving descriptors and cloning object graphs are different
operations. These small traces demonstrate those differences, not throughput,
whole-engine correctness or the desirability of adopting the same semantics.

## ANVL hypothesis and overlap

F07/F08/F13/F25/F30/F33; B2/B3/B4/B5/B6/B7/B8.
Existing [component context](../../experiments/component-contract-001/research.json)
and [shared API comparison](../../experiments/process-018/dynamic-api-screening.md)
own the next work. Cleanup overlaps Rust/C++/Java/Python; callbacks overlap Ruby/
Gleam; typed adapters overlap TypeScript. One common contract, not duplicate tasks.

**Hypothesis:** explicit copy/alias/effect contracts and bounded resource scopes
can preserve convenient APIs without making optimizations or generated adapters
silently change behavior. Compare ordinary explicit operations against protocol/
generated forms on identical effect, cleanup, malformed-value and re-entry cases.
Reject altered trace, state or final error before measuring glue, tokens or cost.

**Disposition/owner:** reuse these discriminators in B3/B6 cleanup and B2/B4/B8
copy/serialization reviews; B7 handles host adapters before callback/ABI freeze.
Prerequisites are agreed observable effects/lifetimes and pinned host behavior.
New copy, scheduling or failure policy needs approval. Reopen on an actual
lowering/boundary bug or demonstrated ergonomic cost.

## Limits and next evidence

Two processes, one attempt each; the fault repeats the same iterator cases, so
there are four distinct observations, not seven. Old-space and timeout bounds
are recorded with their limits; no process-memory benchmark or ANVL feature
implementation. Engine histories and browser/server compatibility remain outside
this screening. A rolling draft is not a release-wide support guarantee.

## 2026-10-12 check

No corrections to the observations above. Proposal status rechecked against the
[TC39 finished-proposal list](https://github.com/tc39/proposals/blob/main/finished-proposals.md):
explicit resource management (`using`/`await using`) reached full Stage 4 at the
2026-05 meeting (conditional Stage 4 came in 2025-05) and Temporal is also listed for ES2027; ES2026 adds upsert,
iterator sequencing, `Error.isError`, `Array.fromAsync`, Uint8Array base64 and
`Math.sumPrecise`. The value-equality
[Record & Tuple proposal](https://github.com/tc39/proposal-record-tuple) is
withdrawn, pattern matching remains Stage 1 and decorators are listed at
Stage 2.7. The record's F20 cell now credits Stage-4 scoped disposal alongside
iterator closure; engine support still has to be pinned. No new runtime trace.
