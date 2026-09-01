# M1F-001 owner review packet

## Approval requested

Approve Decision 0036 exactly as proposed in `proposal.md`. Approval authorizes
fail-first implementation and the bounded M1F-0.1 experiment; it does not
approve any positive result.

## What approval authorizes

1. A dependency-free Python standard-library explicit abstract machine as the
   independent executable oracle for the frozen `anvl-m1f0.1/1` subset.
2. The same typed experiment inputs for the Python model and the Rust source and
   SSA adapters, with no Rust-produced expected results and no reuse of either
   Rust interpreter's execution logic.
3. Exact comparison of complete outcomes, host and allocation transcripts, and
   entry `inout` outputs across 48 fixed cases, 8 holdouts, at least 256 valid
   generated cases, 8 metamorphic relations, and 24 semantic mutants.
4. One test-only `serde_json` dependency in `anvl-ssa` only if a smaller adapter
   is not practical; no runtime or public-format commitment follows.
5. Evaluation of four frozen certificate hypotheses, retaining one only for
   unique valid-defect detection within the frozen budgets.
6. Windows and locked/offline Ubuntu/WSL reproduction, publication of every
   valid disagreement, and stopping at genuine independent-person review.

## What approval does not authorize

Approval does not assert three-way agreement, full Core-0 proof, compiler or
backend correctness, security or safety certification, public format stability,
M2, production readiness, performance superiority, unsafe code, FFI, atomics,
or concurrency. It does not let a majority vote decide semantics. Lean remains
a separately approved future trigger, not an M1F dependency.

## Evidence before this gate

- Twelve approaches were compared against frozen hard constraints and weights
  using 34 sources across all 12 required research strata.
- Python and PowerShell independently matched all 16 probe observations and
  killed all six final probe mutants on Windows and Ubuntu/WSL.
- The first probe run exposed an observationally equivalent evaluation-order
  mutant; its result and the pre-scoring amendment are preserved.
- The production corpus, holdouts, mutations, metamorphics, certificate
  hypotheses, budgets, stopping rules, exclusions, and reopen conditions were
  frozen before implementation.
- No production independent interpreter, Decision 0036, agreement result, or
  external-review claim exists yet.

## Central tradeoff

Python provides the broadest independent coverage per dependency, portability,
and maintenance cost, but it remains ordinary executable software sharing the
same normative specification and corpus authorship. The required mutation,
differential, generated, cross-host, and independent-person checks reduce that
risk without pretending to eliminate it. A proof assistant is deferred until a
narrow theorem or certificate contributes unique evidence worth its larger
trusted and maintenance base.

