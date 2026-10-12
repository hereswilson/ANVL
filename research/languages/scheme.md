# Scheme

Screened 2026-09-29: tail-space guarantees, hygienic expansion and continuation
re-entry for B3/B5/B6/B8/B10 (F07/F19/F23/F28/F32). Not an audit of every Scheme
dialect, library, compiler or formal model.

[Index](README.md) · [Shared comparison and replay](../../experiments/process-018/interactive-screening.md)

## Primary evidence and contrary search

[R7RS-small report](https://standards.scheme.org/official/r7rs.pdf), retrieved
edition cover February 13, 2021. Inspected introduction/history, sections 3.5,
4.1.3, selected 4.3 macro rules, 6.10 `dynamic-wind` and the start of 6.11;
the full denotational semantics and implementations were not reviewed or run.
R7RS-small is not all R6RS or every implementation extension.

The report requires proper tail recursion, including unbounded active tail calls.
Its pattern macros preserve lexical bindings through hygiene. Conversely,
procedure operator/operand evaluation order is unspecified within a sequentially
consistent ordering; that cannot replace ANVL's accepted left-to-right contract.
`dynamic-wind` runs before/after procedures on entry/exit; continuation re-entry
can run them again. Transferring control into/out of those procedures through
captured continuations has unspecified cases. The introduction describes a
small/large split following disagreement over R6RS, not a controlled explanation
of adoption. These are semantic and scope constraints, not evidence of poor design.

## Overlap and improvement hypotheses

[Racket](racket.md) supplies an implementation/tooling comparison for language
extensions; [Common Lisp](common-lisp.md) supplies a different recovery/cleanup
model. Hygiene addresses accidental binding capture, **not** build sandboxing or
permission. Tail recursion is a space contract, not just an optimizer finding a
fortunate case. Re-entry is not an affine resource guarantee.

Our hypotheses: use library/generation baselines before hygienic DSL syntax; keep
ordinary loops/explicit results unless an actual consumer needs resumable control.
A resource acquired, released and then re-entered cannot safely reuse its old
handle. Compare explicit loop state, scoped cleanup and an explicitly one-shot
operation before considering multishot continuations. The shared dossier owns
literal acquisition/effect traces and wrong-behavior controls.

The historical [Self](self.md) debugger's stack-reconstruction policy offers a
useful conflict: an unbounded-tail-call promise and retaining every old call frame
cannot both have bounded total storage without a restricted observation contract.
Before promising either, compare loop and mutual-tail-call workloads with exact
result/cleanup traces and measured stack/heap retention across supported backends.
Agent-generated code does not eliminate those resource or debugging obligations.

## Disposition and next evidence

**Reuse small explicit semantic contracts; retain current evaluation order;
defer continuations and macro syntax pending a demonstrated consumer.** B3/B5/B6
owns callable/re-entry/cleanup choice before ABI freeze; B6/B9 owns generation
hygiene and build authority; B8/B10 owns debugging/optimization observations.
PROCESS-018 owns this screening, not feature approval.

The shared replay checks ANVL's existing source-transaction authority only. It
does not execute Scheme or test tail-call support. Reopen on a real state-machine
or DSL port that the baseline handles poorly; pin an implementation, source
contract and numeric trial budgets first. New semantics need approval. Tail-space
and macro cost/ergonomics claims remain unmeasured; this C1 record closes no batch.

## B6 staging/control handoff — 2026-09-29

[The finite B6 review](../../experiments/process-018/failure-effects-review.md)
retains the distinction between hygiene, execution authority and dynamic re-entry.
B6/B7/B9 must test generated-source capture, repeated effects and denied build
access on the actual adapter consumer before expanding staging. B3/B5 owns
resumption/resource and tail-space consumers. No Scheme run, continuation
implementation, macro sandbox or new ANVL syntax follows from this handoff.

## 2026-10-12 check

- Standard status: R7RS-small was completed in 2013 (the official PDF's title
  page is dated February 13, 2021); R7RS-large is still in development. Its
  Foundations volume has public drafts only (Macrological Fascicle Public Draft #1,
  2024-10-02; Procedural Fascicle Draft #1, May 2026); Batteries and Environments
  have no published drafts ([r7rs.org](https://r7rs.org/), [drafts](https://r7rs.org/large/)).
  Nothing above depends on R7RS-large.
- Implementation status: Chez Scheme's current release is 10.4.1 (May 2026); the
  record's Chez claims remain scoped to the 10.0 guide they cite.
- No corrections to the prose above. The matrix details now separate R7RS-small,
  R6RS-library and SRFI evidence for collections, sorting and failure handling.
