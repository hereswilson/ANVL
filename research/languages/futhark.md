# Futhark

Screened 2026-09-29: efficient functional arrays, explicit parallel operations and
foreign lifecycle boundaries. F04/F06/F07/F19/F24-F26/F33; B2/B3/B5/B6/B7/B10.
[Index](README.md) · [Shared comparison](../../experiments/process-018/array-screening.md)

## Primary evidence and contrary cases

The stable manual served **0.27.0**; rolling pages and dated design articles were
read, not a pinned compiler checkout. No Futhark compiler/runtime was executed.

- [Language reference](https://futhark.readthedocs.io/en/stable/language-reference.html),
  array representation and higher-order size restrictions: multidimensional array
  values must have regular shape. This is a deliberate compilation constraint,
  not evidence that ragged application data disappears.
- [Uniqueness design account](https://futhark-lang.org/blog/2022-06-13-uniqueness-types.html),
  2022: consumption enables updates without copying a whole array while preserving
  value semantics. The author documents higher-order/consuming-call and captured
  array difficulties; copying can restore expressibility at a cost. This dated
  account is design rationale, not proof that every limitation remains unchanged.
- [Performance guide](https://futhark.readthedocs.io/en/stable/performance.html),
  selected nested-parallelism, histogram, layout and fusion sections: execution
  strategy depends on backend/work size. Irregular GPU work may sequentialize or
  fail compilation; sparse updates to huge dense histograms can be expensive.
  Internal layouts and fusion remove some traffic, not every intermediate cost.
- [C API](https://futhark.readthedocs.io/en/stable/c-api.html), errors, context,
  array values and general guarantees: values are context-bound despite identical
  C types; operations can be asynchronous and release needs completion. Allocation
  failure reporting has host-overcommit limits. Unsafe updates defeat isolation.
  Pure source is not sufficient assurance for an unchecked embedding.
- [Numerical optimization correction](https://futhark-lang.org/blog/2024-09-05-folding-floats.html),
  2024: closed-form floating summation changed results relative to its interpreter;
  the team disabled that transformation. Even order-relaxed reduction must respect
  its permitted-result contract. Author report, not our compiler reproduction.
- [Optimization removal](https://futhark-lang.org/blog/2023-12-04-end-of-an-optimisation.html),
  2023: a complex copy-related pass had incomplete legality checks and was removed
  after another mechanism subsumed its benefit in the author's measurements.
  No ANVL speedup, complete modern bug audit or universal simplification rule follows.

Scope excludes a full type-soundness proof, backend implementation audit, library
survey and reproduced GPU benchmarks. The numerical article's www URL failed;
the canonical non-www page was read. Historical mechanisms addressed efficient
parallel arrays; this pass does not explain broad market adoption.

## Overlap, hypothesis and disposition

Reuse [Bend 2](bend2.md), [Rust](rust.md), [APL](apl.md), RI-DATAFLOW-IR and
RX-BOUNDED-SPECIALIZATION. Uniqueness, affine captures and consuming containers
overlap but do not imply identical callable or runtime contracts. [Chapel](chapel.md)
emphasizes explicit parallel/locality abstraction; [Fortran](fortran.md) supplies
different assignment and descriptor boundaries. One shared comparison owns them.

Our hypothesis: a small checked array-operation plan can expose enough ownership,
shape and dependence information for reuse/fusion while leaving the backend and
serial fallback replaceable. Compare explicit snapshot loops, consuming/disjoint
operations and checked-plan lowering. The shared dossier's overlap, checked
overflow, duplicate scatter and binary64 cases falsify invalid transformations.
Measure total transfers, retained bytes, compilation and application cost; count
unsupported ragged/closure cases as unsupported, not zero-cost wins.

**Reuse cost-contract distinctions; compare library/internal-IR mechanisms; defer
core uniqueness syntax or GPU adoption.** PROCESS-018 owns screening; B2/B5 owns
the actual array consumer, B3/B6 capture/effect composition, B7 completion/lifetimes,
B10 optimizer ablation before M3-007 qualification. Reopen on a measured copy or
kernel bottleneck or an accepted-contract failure. Pin toolchain/backend and
numeric budgets at activation; dependencies, source semantics and formal expansion
remain approval-gated. Local host witnesses are not Futhark or ANVL execution.

## 2026-10-12 check

Correction: functions may now be recursive. The 0.27.1 and 0.28.1 language
references allow self-recursion (no mutual recursion; restrictions on
recursive higher-order functions). The readthedocs "stable" alias still served
the 0.27.0 text that forbids recursion. The current release is 0.28.1 (11
October 2026, [release archive](https://futhark-lang.org/releases/)), not the
0.27.0 shown above. Uniqueness types still use `*` for consumption and
freshness, but the author's 2026 posts
([aliasing](https://futhark-lang.org/blog/2026-09-22-aliasing.html),
[follow-up](https://futhark-lang.org/blog/2026-10-11-what-we-did-about-aliasing.html))
report a soundness hole involving abstract types and self-aliased tuples, a
narrowly inferred-freshness fix, and a Rocq proof that covers only a tiny
subset. The 2022 account above is therefore historical. No execution.
