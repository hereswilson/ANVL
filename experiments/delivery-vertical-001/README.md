# DELIVERY-002: useful scalar source coverage

Contract frozen before production changes, 2026-09-05. DELIVERY-002 is complete at
the bounded scope below; results retain all failed attempts and the passing full
repository gate. The broader change/recovery/usability delivery goal is not complete.

The exact source is `examples/telemetry-validation/validator.anvl`. Inputs are
`reading, low, high: u8` and `valid, enabled: bool`. Result precedence is:
malformed `low > high` -> 2, unavailable (`valid` or `enabled` false) -> 1,
inclusive range -> 0, below -> 3, above -> 4. Every well-typed input returns;
there is no I/O, allocation, panic or safety-critical certification claim.

## Authority and smallest implementation

OP-001 and `spec/operators.json` already define u8 order/equality, boolean equality,
and lazy `&&`/`||`; EFF-001 still includes a potentially failing RHS's effects.
Decisions 0038/0039 fix the checked-fact-to-executable-TSG seam. The first-slice
records remain historical, not rewritten to pretend these operators already ran.
This task implements more of the specified scalar operations. It does not change
parsing, checking, language meaning, public schemas, capabilities or target claims.

Reuse existing `SemanticOp::Binary` and `SemanticOp::ShortCircuit`, whose reference
and SSA implementations already exist. A second boolean desugaring in the frontend
would duplicate the existing SSA branch lowering and complicate provenance. Eager
boolean evaluation is not an alternative: it violates skipped-RHS behavior.

For Wasm, use the existing admitted integer/control instructions and normalize
predicate results through an i64-valued `if`. Direct new comparison/conversion
opcodes could be shorter, but broadening admission is unnecessary for this slice.
No old artifact/profile is reinterpreted; instruction allowlists, limits, ABI and
zero-capability restrictions stay unchanged. Stop for an exact owner proposal if
implementation actually requires a wider normative profile or new semantics.

Primary cross-checks, read 2026-09-05:

- [Rust Reference: lazy boolean operators](https://doc.rust-lang.org/reference/expressions/operator-expr.html#lazy-boolean-operators)
  confirms the useful skipped-RHS test pattern. Rust borrowing/overloading rules
  are not imported into ANVL.
- [Wasm execution specification](https://webassembly.github.io/spec/core/exec/instructions.html)
  supplies integer/control execution rules. The live page describes Core 3.0;
  this work uses only the existing Core-1 instruction subset, not draft features.

## Fail-first validation contract

Actual source compilation precedes all tests; no hand-authored graph substitutes.
Test all six u8 comparisons, boolean equality/inequality truth tables, both lazy
operators, precedence, nested calls, skipped/taken panic and first-panic identity.
Compare complete reference/SSA observations and independently specified results
on source widths 32 and 64. Admit the emitted 32-bit-target Wasm without widening
its validator. Enumerate a boundary product for the application, preserving equal
bounds, all four flag states, 0 and 255. Reject invalid types and unsupported forms.
Real-engine differential runs and deliberate wrong-code/branch controls follow
before completion; successful encoding/decoding alone is not engine execution.

Report actual counts, limits, retained failures and two-environment results in
`results.json`. This is a bounded component, not evidence for databases, kernels,
general application suitability, AI productivity or native production support.
