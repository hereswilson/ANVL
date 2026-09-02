# Decision 0036: Independent executable Core semantics

- Status: accepted
- Date: 2026-09-01
- Owner: hereswilson
- Milestone: M1F-001

## Decision

ANVL uses a dependency-free Python standard-library explicit abstract machine
as the broad independent executable oracle for the frozen `anvl-m1f0.1/1`
subset. The model defines its own typed-input decoder, values, state,
evaluation, control frames, contracts, panic and resource outcomes, transcript
consumption, allocation behavior, entry `inout` outputs, limits, and canonical
projection. It may use the normative specification and frozen typed corpus but
may not import, invoke, translate through, generate from, or copy executable
logic from either Rust interpreter.

The Python model, Rust source interpreter, and Rust SSA interpreter consume the
same versioned experiment-only semantic programs. Rust adapters may construct
source graphs, lower them through the existing checked SSA path, invoke the two
Rust machines, and project complete observations. They may not compute expected
results or supply Rust-produced answers to Python. The corpus envelope is not a
public interchange format or compatibility commitment.

Agreement is exact only when all three complete observations match: return
value or structured `PanicInfo` or `ResourceAbort`, ordered host events, ordered
allocation requests and responses, and ordered entry `inout` outputs. Invalid,
incomplete, unsupported, or limit-exhausted observations never count as
agreement. Every valid disagreement is preserved and minimized before the
claim is widened; majority vote does not decide semantics.

Production follows fail-first TDD and must cover all 48 frozen fixed cases, all
8 holdouts, at least 256 valid generated cases, all 8 metamorphic relations,
all 24 mandatory semantic mutants, named semantic paths and feature pairs,
deterministic replay and reduction, resource measurements, and byte-identical
canonical evidence on Windows and locked/offline Ubuntu/WSL. The claim remains
limited to `anvl-m1f0.1/1` and its explicit exclusions.

The implementation adds no runtime dependency, unsafe code, ambient host
effect, solver, proof-assistant requirement, or public serialization promise.
One existing-version test-only `serde_json` dependency in `anvl-ssa` is allowed
only if the adapter cannot remain smaller without it; it grants no runtime or
public-format commitment.

Four frozen certificate hypotheses are evaluated only after the complete
non-certificate baseline exists. A checker is retained only if it detects a
valid defect missed by independent execution, source/SSA differential
comparison, semantic mutation, metamorphic relations, bounded generation and
fuzzing, and deterministic minimization, while staying inside the frozen
trusted-base, dependency, artifact, build, runtime, memory, and maintenance
budgets. Zero-unique or over-budget certificates remain published negative
evidence.

Lean 4 remains a separately approved narrow mechanization trigger. It is added
only when a named theorem or certificate contributes unique evidence within
budget, or when `FORMAL-001` activates for unsafe code, FFI, atomics, or
concurrency. It is not an M1F completion dependency merely because an
assurance-heavy weighting prefers the hybrid.

M1F acceptance requires a genuine independent person or organization to review
the final provenance, algorithms, shared assets, assumptions, exclusions,
corpus construction, exact agreement, and claim language. The repository
owner and implementing agent cannot self-attest that review class.

## Evidence

The preregistered comparison evaluated twelve executable, semantics-DSL,
mechanized, hybrid, and control approaches using 34 sources across twelve
strata, including 28 external primary or official sources, 18 research or
mechanized sources, and 32 contrary findings. Python wins the frozen
cost-adjusted score at 137, followed by the staged Python-plus-Lean hybrid at
131 and PowerShell at 111. Equal-weight and doubled-assurance sensitivity
analyses select the hybrid; doubled supply-chain and maintenance weights select
Python. Lean therefore remains an explicit trigger rather than being discarded
or installed without demonstrated value.

Dependency-free Python and PowerShell probes both matched all sixteen frozen
observations, killed all six final semantic mutants, and reproduced canonical
bytes on Windows and Ubuntu/WSL. The first probe run exposed one
observationally equivalent evaluation-order mutant; the result and narrow
pre-scoring amendment are preserved.

The approved proposal is bound by
`sha256:5ae4570f0a7308384856c0aa1a08832657979a94b672aca20db0199e3e49251c`;
the owner review packet is bound by
`sha256:97d3d7defb5ba92abc6fd2ccae4712d251503d2ce8a00027ba352728d7b109ca`.
Repository owner `hereswilson` approved this decision on 2026-09-01.

## Amendment 1: bounded 32-bit capacity evidence

A post-approval, pre-affected-result audit found that frozen cases R04 and X03
cannot materialize their 32-bit `try_text_concat` capacity overflow within the
frozen 256 MiB peak-working-set budget. Both Rust machines derive capacity from
the actual byte length of `RuntimeValue::Text`; the smallest overflowing input
therefore requires more than 4 GiB of live text. No affected fixed-corpus,
holdout, generated, mutation, metamorphic, certificate, measurement, platform,
or production-agreement result existed when this conflict was found.

R04, X03, and U19 remain preserved verbatim. One bounded target-32 text-concat
program replaces R04 in the 48-case exact three-way count, and one bounded
fallible text-allocation/cursor program replaces X03 in the eight-holdout exact
three-way count. The original capacity boundary is instead evaluated as a
separately labeled symbolic logical-length witness in the independent Python,
source-runtime, and SSA-runtime implementations. It is never counted as
ordinary same-program agreement.

U19 intentionally survives the non-certificate baseline. K04 is evaluated only
after that baseline and is retained only if its bounded balance certificate
uniquely detects allocator consumption before `CapacityOverflow` and remains
inside every frozen certificate budget. M1F cannot complete if the total
portfolio does not detect U19.

This amendment changes no language or runtime semantics, public observation,
dependency, resource budget, remaining frozen case, mutation identity,
certificate rule, claim boundary, or external-review gate. Repository owner
`hereswilson` approved this amendment on 2026-09-01; the review packet is bound
by `sha256:3a10fe00d30d879255ed24752fd2f96e22622b139a64f9ccf43fc35b1f840e6b`.

## Amendment 2: defer independent review to the public-release gate

The independent-person review is moved from M1F engineering completion to the
first public-release gate. M1F may complete, and M2 research or implementation
may begin under its own owner gate, once the frozen three-implementation
agreement, mutation, mechanization, reproduction, budget, provenance, and
overlap evidence passes and the repository owner accepts its bounded internal
claim. This timing change does not turn owner or agent review into independent
review and does not widen the evidence claim.

`RELEASE-001` now owns the unchanged external review packet. A genuinely
independent person or organization must review the then-current release
candidate and its provenance, algorithms, shared assets, assumptions,
exclusions, corpus construction, exact agreement, and claim language before
the first public release or any claim that ANVL has been independently
reviewed or reproduced. Material findings must be corrected or explicitly
block that release. Waiting until a stable release candidate makes the review
cover more representative compiler, backend, packaging, and documentation
surfaces and avoids treating an early review as permanently current.

Independent technical review improves credibility but is not legal, safety,
security, flight, or regulatory certification. Any certification claim remains
separately gated on a named qualified authority, applicable standard and
profile, fixed reviewed revision, and required operational evidence under
AGENT-015 and ADOPT-017. Repository owner `hereswilson` approved this timing
amendment on 2026-09-02.

## Consequences

ANVL gains a broad third execution path with a different implementation
language and runtime, rapid local feedback, arbitrary-precision checked-width
modeling, native availability on both required hosts, and no new package. It
pays for a second maintained semantic implementation and adapter surface.
Python is ordinary executable software, not a proof; shared normative prose,
typed inputs, corpus authorship, adapter mistakes, bounded generated domains,
and Python runtime defects remain explicit correlated risks.

Approval authorizes the bounded implementation and experiment only. It does
not approve positive agreement, full Core-0 proof, frontend, compiler, lowering,
optimizer, backend, or M2 correctness, public formats, security or safety
certification, production readiness, unsafe code, FFI, atomics, concurrency,
performance superiority, or independent-person attestation.

## Migration and rollback

The Python model remains test and conformance infrastructure outside the
compiler runtime. Rollback removes its model and adapters while preserving the
research, disagreements, negative certificate evidence, and original M0 seed.
The source and SSA interpreters remain usable and M2 remains blocked; no source
or compiled artifact migrates.

## Reopen triggers

Reopen this decision if Python cannot cover a claimed observation within the
line or resource budgets; a valid disagreement cannot be minimized; mutation,
semantic-path, or feature-pair coverage plateaus; Python and Rust share hidden
generated execution logic; a proof or semantics tool demonstrates equal
coverage within twice the cost; a certificate uniquely detects a valid defect;
`FORMAL-001` activates; the corpus leaks into a public format; a runtime
dependency becomes necessary; two-host reproduction fails; or independent
review finds correlated assumptions or overstated claims.
