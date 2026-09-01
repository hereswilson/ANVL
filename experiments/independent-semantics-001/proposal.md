# M1F-001 production proposal: independent executable Core semantics

## Decision requested

Approve a dependency-free Python standard-library explicit abstract machine as
the broad M1F-0.1 oracle. It will consume a versioned, experiment-only typed
semantic corpus; compute its own values, control state, panic/resource outcomes,
transcript consumption, entry `inout` outputs, and limits; and share no Rust
execution or result-computation code with either production interpreter.

Approve one test-only `serde_json` dependency in `anvl-ssa` if the adapter cannot
stay smaller without it. The exact version is already locked by `anvl-service`.
It parses frozen test inputs and independent results only; it is not a runtime
dependency or public interchange commitment. The Rust adapter may construct the
source graph, lower it to verified SSA, and invoke each existing interpreter,
but it may not calculate expected outcomes.

Keep Lean 4 as a named, separately approved narrow mechanization trigger rather
than an M1F completion dependency. Do not install or retain Lean merely because
assurance-heavy scoring favors the hybrid. Admit it only when a concrete theorem
or certificate detects a unique valid defect or discharges a future
`FORMAL-001` unsafe/FFI/atomic/concurrency gate within the frozen build, trusted
base, artifact, and maintenance budgets.

Evaluate the four frozen certificate hypotheses after the non-certificate
baseline exists. Retain a checker only when it catches a valid defect missed by
independent execution, source/SSA differential comparison, semantic mutations,
metamorphics, and bounded generation/fuzzing. A zero-unique or over-budget
certificate is rejected or deferred and its negative result remains published.

M1F is not complete until a genuine independent person or organization reviews
the final provenance, algorithms, shared assets, assumptions, exclusions,
corpus construction, exact agreement, and claim language. Repository owner and
implementing-agent review do not satisfy that class.

## Evidence and tradeoffs

The frozen comparison covered 12 candidates, 34 sources across 12 strata, 30
contrary findings, 48 production cases, 8 metamorphics, 8 holdouts, 24 semantic
mutants, and 4 certificate hypotheses. Python and PowerShell prototypes both
matched all 16 probe observations, killed all six final probe mutations, and
reproduced byte-for-byte on Windows and Ubuntu/WSL. The first run honestly
exposed one equivalent evaluation-order mutant; Amendment 2 made only the
already intended order distinction observable before scoring.

Python wins the frozen cost-adjusted score 137 to the staged hybrid's 131 and
PowerShell's 111. It adds no runtime dependency, is natively installed on both
hosts, uses arbitrary-precision integers for checked-width modeling, has direct
JSON and fuzz/test support, and gave the fastest local fresh-process feedback.
It is still ordinary executable software, not a proof. One-agent authorship,
shared normative prose, frozen inputs, adapter mistakes, incomplete generated
domains, Python runtime bugs, and model/spec correspondence remain explicit
blind spots.

Equal-weight and doubled-assurance sensitivity analyses prefer the Python-plus-
Lean hybrid. That is why Lean remains a concrete trigger. Installing it now
would add a new pinned toolchain and proof-maintenance obligation before any
unique theorem or defect exists, violating the frozen stopping rule and
certificate decision rule.

Redex and K offer stronger semantics-specific tooling; Rocq and Isabelle offer
mature proof/extraction paths; Lem offers multi-prover output; Sail has excellent
ISA precedent. None is installed on either required host, and none currently
beats Python on broad executable overlap per unit of trusted/build/maintenance
surface. This is a staged ANVL decision, not a universal ranking of those tools.

## Exact production boundary

- Claim only `anvl-m1f0.1/1` and every explicit exclusion in `cases.json`.
- Use fail-first TDD with the same Python unittest command red and green.
- Feed the same typed semantic inputs to Python, source, and SSA; never feed
  Python a Rust-produced expected result.
- Compare complete return/PanicInfo/ResourceAbort, host events, allocation
  events/responses, and entry `inout` outputs exactly.
- Never count invalid or incomplete observations as agreement.
- Require 48 fixed cases, all 8 holdouts, at least 256 valid generated cases,
  named rule/path/feature-pair coverage, all 24 mandatory mutants killed,
  deterministic replay, metamorphics, and deterministic minimization.
- Publish every valid disagreement before widening the claim; majority vote does
  not select truth.
- Add no runtime package, unsafe block, ambient host effect, solver, or public
  serialization promise.
- Reproduce canonical outputs on Windows and locked/offline Ubuntu/WSL.

## Migration, rollback, and reopen triggers

The Python model is test/conformance infrastructure and remains outside the
compiler runtime. Rollback removes its adapter and model while preserving the
research, negative certificate evidence, and original M0 seed. The source and
SSA interpreters remain unchanged and usable; M2 simply stays blocked.

Reopen the selection if Python cannot cover a claimed observation within the
line/resource budgets; a valid disagreement cannot be minimized; mutation or
feature-pair coverage plateaus; Python and Rust share hidden generated execution
logic; a proof/semantics tool demonstrates equal coverage within 2.0 times cost;
a certificate uniquely detects a valid defect; `FORMAL-001` activates for unsafe,
FFI, atomics, or concurrency; the corpus envelope leaks into a public format; a
runtime dependency becomes necessary; two-host reproduction fails; or external
review finds correlated assumptions or overstated claims.

Approval authorizes fail-first implementation and the bounded experiment only.
It does not approve a positive agreement result, full Core-0 proof, backend or
compiler correctness, M2, public formats, security/safety certification,
production stability, unsafe/FFI/concurrency, or a performance-superiority claim.
