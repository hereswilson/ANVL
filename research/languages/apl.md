# APL (Dyalog baseline)

C1 selected-mechanism screening: 2026-09-29. Dyalog 20.0 reference plus selected
sections of Iverson's 1980 notation essay; not every APL dialect or interpreter.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Historical idea and concrete semantics

- [Iverson, Notation as a Tool of Thought](https://www.jsoftware.com/papers/tot1.htm),
  selected section 1: composable operators and array expressions can make
  patterns and derivations easier to express. Economy includes a small reusable
  vocabulary, not merely fewer characters. This is design reasoning, not a
  controlled human/AI usability experiment.
- [Dyalog 20.0 reshape](https://docs.dyalog.com/20.0/language-reference-guide/primitive-functions/reshape/):
  output consumes elements in row-major sequence, cycling when needed; empty
  inputs use fill and zero dimensions yield empty arrays.
- [Dyalog 20.0 index origin](https://docs.dyalog.com/20.0/language-reference-guide/system-functions/io/):
  namespace-scoped origin can be zero or one and is an implicit argument of
  relevant operations. The retrieved pages identify v20.0:662a331439.

Strength: reusable whole-array operations expose structure that scalar bookkeeping
can obscure. Contrary boundary: a familiar name such as reshape may have a
different size policy elsewhere; axes, empty shapes and context influence meaning.
Compact glyphs do not establish token efficiency, repairability or bounded memory.

## ANVL hypothesis, overlap and action

F04/F06/F08/F09/F34; B2/B3/B8/B10, P09. Reuse
[agent-usability research](../../experiments/agent-usability-001/research.json),
[array screening](../../experiments/process-018/array-screening.md) and
[shared screening](../../experiments/process-018/evaluation-abstraction-screening.md).
Futhark/Julia/Fortran are complementary array/cost comparators; Perl supplies
compact notation versus implicit work. No separate glyph feature queue.

**Hypothesis:** named array combinators plus an inspectable scalar/shape expansion
can preserve the useful algebra while improving unfamiliar human/agent repairs.
Compare explicit loops, named pipelines and compact notation on the same
transform. Include mismatched size, empty and scalar shapes, origin variation,
overflow and early-stop demand; keep any differing resize policies in separate
contract cells. Check independent outputs and shape first, then actual tokenizer
counts, edit-to-correct effort, allocation/retention and runtime.

**Disposition/owner:** library-first B2/B3/B8 at collection/density review; B10
validates lowering against accepted arithmetic/effect order. Prerequisites:
common shape/order/size policy, pinned interpreter and tokenizer for their claims,
fixed context and task budget. New indexing/syntax or numeric policy needs
approval. Reopen for a measured real-workload density or repair benefit.

## Limits and historical constraints

The first essay URL returned no body; the chapter page above was inspected.
No Dyalog execution or historical hardware/adoption causal study. A modern
implementation cannot retrospectively prove why an old notation spread or did
not. Better editors/semantic views and AI assistance are opportunities to test,
not a reason to assume glyph-heavy syntax wins.

## 2026-10-12 check

- Version and dialect context: Dyalog 20.0 remains the latest Dyalog release
  ([news](https://www.dyalog.com/news.htm)), and docs.dyalog.com lists only the
  v20.0 documentation. ISO/IEC 13751:2001 (Extended APL) is a separate,
  still-current standard ([ISO catalogue](https://www.iso.org/standard/22817.html),
  confirmed 2024); it was not reviewed, and Dyalog semantics above (reshape, index
  origin, dfns) are not claimed to be ISO behavior.
- No corrections to the prose above. The matrix details add Index Of, Unique,
  Interval Index and Grade Up search/sort claims.
