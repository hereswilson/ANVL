# Fortran

Screened 2026-09-29: array assignment, numerical contracts, locality and foreign
descriptors. F04/F06/F19/F22/F25/F26/F33; B2/B5/B6/B7/B10.
[Index](README.md) · [Shared comparison](../../experiments/process-018/array-screening.md)

## Primary evidence and limits

[J3/23-007r1](https://j3-fortran.org/doc/year/23/23-007r1.pdf), 13 June 2023,
is a **draft**, not an assertion of installed compiler support or a complete review
of the published standard. Inspected selected text in 10.2.1.3, 11.1.7.4.3/5,
18.5.3-4 and 18.6-8:

- Intrinsic assignment has an as-if-before-definition evaluation contract; this
  matters for overlapping array sections, irrespective of whether a physical
  temporary is needed.
- DO CONCURRENT iterations may occur in any order; locality/reduction and effect
  restrictions matter. This is not a guarantee of concurrent hardware execution.
- C descriptors include dimension/stride information and have update, allocation
  and lifetime constraints. Shape plus a raw address is not the whole interface.

Additional implementation sources, accessed on the screening date:

- Flang's [localization analysis](https://flang.llvm.org/docs/DoConcurrent.html),
  historical Fortran 2008/2018 argument and examples: indirection and procedure
  access complicate automatic localization. Its 2020 compiler-status paragraph
  is historical, not a current support claim.
- [DO CONCURRENT to OpenMP](https://flang.llvm.org/docs/DoConcurrentConversionToOpenMP.html),
  usage/current-status and limitations/next-steps: host/device mapping is explicit;
  its LLVM 22 paragraph reports expanded but partial support. Lower sections still
  describe some of that work as TODO and leave basic support unchecked. Record
  this documentation inconsistency: do not use either section alone to certify a
  release. Pin a compiler and execute locality/nesting/reduction cases first.
- [Aliasing implementation note](https://flang.llvm.org/docs/Aliasing.html),
  complications, inlining and INTENT(IN): argument-association assumptions have
  exceptions and need preservation across transformations. INTENT(IN) is not an
  unrestricted deep-immutability guarantee. We did not reproduce all cited holes.
- GNU Fortran's [IEEE modules](https://gcc.gnu.org/onlinedocs/gfortran/IEEE-modules.html):
  supported platforms and compiler options are part of its arithmetic contract.
  Library availability alone is not reproducible numerical behavior.

No Fortran compiler command was found on the current Windows PATH; none was
installed or executed. No broad OOP, coarray memory-model, I/O/legacy-migration or
numerical-library audit is claimed. The older localization analysis and later
explicit locality controls illustrate evolving constraints, not a causal account
of Fortran adoption or proof that every modern implementation resolves them.

## Overlap and development hypothesis

[Chapel](chapel.md) placement and [Futhark](futhark.md) consuming operations
offer related capabilities with different semantics. Reuse F04/F06 and the
existing access, foreign-boundary and optimizer comparisons; don't implement an
array mechanism once per language. Fortran library interoperability may be more
valuable than cloning an entire numerical ecosystem.

Our hypothesis: an explicit logical shape/view contract plus checked access and
descriptor adapters can support efficient numerical libraries without leaking
foreign alias assumptions into ANVL. Compare copied contiguous adapters, bounded
strided views and generated validated adapters; use snapshot overlap, transpose,
empty/over-limit shapes, wrong strides and escaped temporary/context controls.
Measure copies, retained memory and end-to-end calls, not ABI syntax alone.

**Reuse precise assignment/numeric/descriptor obligations; prefer interop/library
comparison; defer coarray or new parallel syntax adoption.** PROCESS-018 owns
screening; B2 owns a numeric/array consumer before API publication, B5/B6 locality
and failure order, B7 descriptor/lifetime admission, B10 lowering metadata before
optimizer qualification. Scalar strictness remains ANVL authority; compiler flags
cannot silently relax it. Reopen on a real kernel/interop need or contract failure.
Freeze target/compiler/options, corpus and budgets; new dependencies, public ABI
and semantic changes require approval. Shared host witnesses do not execute Fortran.

## 2026-10-12 check

- Correction of emphasis: Fortran 2023 is a published standard (ISO/IEC 1539-1:2023,
  November 2023; Corrigendum 1 is WG5 N2244, per the
  [WG5 Fortran 2023 page](https://wg5-fortran.org/f2023.html)). J3/23-007r1 above
  is the draft whose clause text was read; "draft" describes the document
  inspected, not the standard's status.
- Next revision: WG5's June 2026 work item list
  ([N2261](https://wg5-fortran.org/N2251-N2300/N2261.txt)) accepts generic
  programming templates with strong requirements (US17) and generic subprograms
  (JP01) for Fortran 202Y; the WG5 site lists a non-public Fortran 2028 committee
  draft (N2258, July 2026). These are plans, not current standard features.
- The matrix details now add enumeration types (Fortran 2023), abstract types with
  deferred bindings, procedure pointers/internal procedures, FINDLOC and the
  experimental fortran-lang stdlib sorting/hash maps, each labelled by scope.
