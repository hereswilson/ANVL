# CLU

Screened 2026-09-29 for abstraction, traversal and failure boundaries. Historical
design screening, not a modern compiler qualification or whole-language review.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Shared comparison/probe](../../experiments/process-018/callable-screening.md)

## Primary evidence and contrary search

Barbara Liskov, [A History of CLU](https://publications.csail.mit.edu/lcs/pubs/pdf/MIT-LCS-TR-561.pdf),
cover April 1992 (archive report issued later). Inspected sections 2.2, 3.1,
3.9-3.11 and 4 plus the cluster description in 3.4; not the entire reference
manual, bibliography or compiler. Links in RI-ADT remain historical lineage,
not new independent experimental evidence.

The designer's account supports representation-hiding operations, incremental
traversal and explicit interfaces. It also supplies contrary evidence: restricted
iterators sacrifice composition for a single-stack implementation; the intended
program library was approximated with compiler specification files rather than
fully built. Exceptions terminate calls; unhandled exceptions become a general
failure. The evaluation names missing closures and recursive type definitions,
portability difficulty and omitted practical facilities. Its commercialization
explanation is a participant's retrospective, not a controlled adoption study.

These are different kinds of limits: iterator restrictions are a semantic/cost
tradeoff; the unbuilt library is implementation scope; portability and practical
tooling are delivery issues. No evidence here says obscurity implies poor ideas,
or that reviving the entire language would improve ANVL.

## Overlap and improvement hypothesis

F07/F08/F10/F18/F23/F24, B3/B4/B6; reuse RI-ADT and the existing type/access/effect
research. [OCaml](ocaml.md) signatures and [Gleam](gleam.md) opaque constructors
are related representation boundaries, not three features ANVL must implement.
[Rust](rust.md) pull iteration supplies a serious contrasting composition model.

Our hypothesis: an explicit scoped traversal can remain simple for one-stream
work, while a separate explicit cursor handles lockstep consumers without forcing
materialization. Simpler control: ordinary state and loops. The shared dossier's
two-stream and early-stop examples can falsify a proposed universal callback
iterator. Memory, retention and cleanup must be measured, not inferred from a
historical implementation description.

Modern backend infrastructure reduces some portability work, and tooling could
expose interface contracts, but neither removes callback lifetime obligations or
the need for usable libraries. This is a changed-condition hypothesis, not an
AI productivity result or a causal account of CLU's reception.

## Decision route and open evidence

**Recommendation: reuse abstraction principles; compare traversal mechanisms;
defer new syntax and decline an automatic exception-policy transplant.**
PROCESS-018 owns screening; B4 owns the valid/invalid two-provider client before
public abstraction freeze, B3 owns two-stream/early-exit/escape tests before
callable ABI freeze, and B6 owns observable failure mapping. The common comparison
specifies literal oracles, wrong-behavior controls, metrics and stop conditions.

No CLU execution or performance result. A deeper iterator proposal requires a
versioned implementation/reference inspection, full cleanup/non-local-exit rules
and approved representative ANVL callable support. Reopen on a real consumer that
cannot use the accepted baseline, not because historical syntax looks attractive.
New semantics retain owner approval. These scoped answers satisfy C1 screening;
B3/B4/B6 deep reviews and integration remain open.

## 2026-10-12 check

No corrections. Re-read the Portable CLU reference text (CLU-DOC: signals
clauses, resignal, failure conversion, where clauses, tagcase, arrays) and a
course-archive copy of Liskov's *A History of CLU*
([copy](https://www.cs.tufts.edu/~nr/cs257/archive/barbara-liskov/clu-history.pdf);
the MIT host needed a permission prompt that went unanswered). Both confirm the
statements above: procedures have no free variables and no closures, iterators
are nested-only, exceptions use the termination model (resumption was considered
and rejected) and unhandled exceptions become `failure`. Additional reference facts
now in the matrix: where clauses accept any type that has the listed operations
(structural), arrays grow and shrink at both ends (addh/addl/remh/reml), and
`array$fill` shares one element object while `fill_copy` copies it per slot.
