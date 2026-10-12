# COBOL

Screened 2026-09-29: business-data representation, decimal policy and migration.
F03/F05/F06/F18/F22/F23/F31; P05/P07; B2/B6/B7/B9.
[Index](README.md) · [Shared comparison](../../experiments/process-018/representation-contract-screening.md)

## Primary evidence and limits

The [GnuCOBOL programmer guide](https://gnucobol.sourceforge.io/HTML/gnucobpg.html)
explicitly documents the **July 2020 build of 3.1 RC-1**. Selected sections
6.9.37/42 and 7.6.6/7, not the entire manual, were inspected:

- REDEFINES provides overlapping physical storage, not a checked tagged variant.
- SIGN distinguishes display representations. An equal numeric value need not
  imply equal bytes or a compatible record layout.
- ROUNDED exposes different receiving-field policies; truncation and nearest-even
  are not interchangeable. ON SIZE ERROR enables arithmetic-failure handling;
  field overflow without it can be silent. Neither a decimal declaration nor
  ordinary successful examples establish a complete arithmetic contract.

The separate [compiler manual](https://gnucobol.sourceforge.io/doc/gnucobol.html),
rolling and not an executable version pin, was inspected at configuration options
and compiler identity. Strict/non-strict dialects admit different source sets;
individual flags can override configuration. Its compatibility language is
qualified, not a guarantee of identical behavior on another vendor's compiler.
Pin compiler build, dialect, effective options and encoding before migration tests.

Contrary-evidence search covered overflow/rounding, overlaid storage and dialect
compatibility. IBM's 6.3 SIZE ERROR page returned 403 and a 6.4 language-reference
PDF timed out. Search excerpts are leads, not an inspected full vendor contract:
intermediate precision and multi-receiver partial updates need vendor-specific
verification before a COBOL-equivalence claim. The older guide is not relabelled
3.2 because another landing page lists a newer PDF. No cobc command was found on
this Windows PATH; nothing was installed or executed.

Historical compatibility constraints are visible in supported dialects and
representation choices; no causal explanation of COBOL's longevity or obscurity
is established here. File organizations, copybook tooling, transaction monitors,
business libraries, OOP and the complete current standard remain outside scope.

## Overlap, hypothesis and development route

[C](c.md)/[Fortran](fortran.md) layout, [Perl](perl.md) packing and
[Gleam](gleam.md) checked decoding share the boundary problem. Reuse F06 numeric
and P07 adapter comparisons, not a COBOL-specific numeric subsystem. RI-ADT and
RI-PROGRAM-FAMILIES in the [historical portfolio](../recovered-ideas-portfolio-2026.json)
separate logical contracts from representation variants.

Our hypothesis: an explicit scale/rounding/range policy plus validated adapters
will serve a bounded business-data workload better than either implicit binary
float conversion or cloning record syntax. Compare scaled-integer/library code,
a maintained decimal implementation and generated checked adapters. Independent
decimal strings, malformed bytes and versioned layouts must precede speed claims.
AI may help generate adapters; it cannot infer an unspecified rounding or migration
policy from a field name. Measure total repair work and retained migration errors.

**Prefer library/interop; reuse explicit numeric and compatibility obligations;
defer native decimal syntax.** PROCESS-018 owns screening. B2 chooses the numeric
consumer before API freeze; B7 binds the wire/layout contract; B9/P05/P07 owns a
two-version migration with rejection and rollback; B6 preserves failure order.
The shared dossier supplies worked falsifiers and acceptance/stop rules. New
dependencies, representation promises or arithmetic semantics require approval.
Reopen for a real decimal/interoperability consumer or a mismatching boundary case,
not a popularity argument. No foreign runtime or ANVL decimal support is qualified.

## 2026-10-12 check

No corrections. ISO/IEC 1989:2023 (edition 3, published January 2023, replacing
the 2014 edition) is the current [ISO standard](https://www.iso.org/standard/74527.html);
ISO marks it "to be revised". The current GnuCOBOL release is still 3.2
(28 July 2023, [project page](https://gnucobol.sourceforge.io/)), which claims
NIST COBOL 85 results, the COBOL 2014 compiler-directing feature set and only
LINE SEQUENTIAL changes "per COBOL2023", not 2023 conformance. The HTML guide
fetched today still documents the July 2020 build of 3.1 RC-1. The 3.2 PDF guide
could not be refetched (robots disallowed). Added table SEARCH/SEARCH ALL/SORT,
bounds-check and declaratives detail claims; no execution.
