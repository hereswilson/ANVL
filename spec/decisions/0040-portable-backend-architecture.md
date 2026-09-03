# Decision 0040: Layered portable backend architecture

- Status: accepted
- Date: 2026-09-02
- Owner: hereswilson
- Milestone: M2-GATE

## Decision

Adopt C09: one lowering from verifier-approved Core SSA to a strict,
independently validated Core WebAssembly semantic module, with separately
versioned Component/WIT and restricted-Core delivery projections.

ANVL source semantics and public interface identity remain authoritative.
WIT, the Canonical ABI, WASI, runtime engines, and OCI are replaceable
integrations, not definitions of the language. M3 native lowering remains a
separate consumer of verified Core SSA; OCI remains optional artifact transport.

The accepted contract and implementation sequence are the unchanged proposal
at `experiments/portable-backend-001/proposal.md`, SHA-256
`06b937d809069ff66e622d7e81a30109abb2954fee397d9f0a3c0b7c28f1d1ac`.
The owner-review record binds that exact proposal to this approval.

## Evidence and reasoning

The frozen experiment records 38 sources across twelve strata, ten candidate
architectures, ten hard constraints, nine weighted axes, 36 cases, and twelve
detected comparison mutations. C09 scores 476/500 versus 393 for separate
emitters and 363 for LLVM/MLIR, and remains first when each scoring axis is
removed. These are structured engineering judgments, not performance
benchmarks or proof of a universally optimal architecture.

The hand-authored proof artifacts agree at `42` with the ANVL reference/SSA
pipeline under pinned Wasmtime on Windows and Ubuntu/WSL and pinned SpaceWasm.
Core and Component rebuilds are byte-identical. Restricted-profile controls
reject ambient imports, unbounded memory, and SIMD; execution budgets stop an
infinite loop in both tested runtimes. This establishes a small feasibility
probe, not an implemented ANVL-to-Wasm compiler or full-language correctness.

The research matrix, pins, limitations, observations, and results are retained
under `experiments/portable-backend-001/`. No production dependency is added
by this decision.

## Required boundaries and tradeoffs

The emitter must accept only verified SSA, generate deterministic bytes, and
validate output independently. The first implementation should use exactly
pinned `wasm-encoder` and `wasmparser` versions from the audited wasm-tools
release line. Tool upgrades require differential and mutation checks.

Every artifact binds its semantic inputs, target, profile, capabilities,
accepted features, imports, resource limits, producer versions, provenance,
and rollback identity. Component adapter scaffolding and host resources are
charged to its own profile; ambient WASI imports are never implicitly granted.
Restricted Core starts from Core 1.0 with an explicit allowlist and rejects
unknown features/imports, missing bounds, and unavailable required enforcement.

Owning a small direct emitter postpones LLVM's mature optimization machinery
but limits initial complexity and duplicate semantic logic. Two delivery
projections cost adapter/profile tests; they must not become two independent
semantic emitters. Restricted profiles sacrifice convenience and newer
features for a smaller, explicit runtime contract.

In-process Wasm alone is not a complete security boundary. Host capability
closure, resource limits, cancellation/revocation, trap handling, and stronger
isolation where the threat model requires it remain mandatory. SpaceWasm is
an experimental compatibility target, not flight qualification.

## Authorized next work and claim limits

Approval authorizes the architecture and the first versioned target/profile
and artifact-contract schema/TDD slice. Later emitter, validation, Component,
restricted-host, and portability slices follow the proposal's ordered tests,
independent semantic oracles, mutations, and stopping rules. Any backend
mismatch blocks publication and becomes a minimized regression.

This decision does not itself implement the backend, accept a stable ABI,
grant broad WASI authority, alter native M3 behavior, or establish production
correctness, representative performance, a second ISA, independent physical
hardware portability, production isolation, safety certification, or public
release readiness. RELEASE-001's genuine independent review remains required.

## Migration, rollback, and reopen triggers

Keep semantic modules and ANVL interfaces separate from exact-version adapters.
Replace or remove an adapter without redefining language behavior. A failed
backend can be removed while retaining the checked-source, reference, and SSA
paths and all mismatch regressions; artifact versions must not be silently
reinterpreted.

Reopen the architecture if representative workloads miss owner-approved
runtime, memory, compile-time, code-size, or feature thresholds after measured
local improvements; if projections need duplicated semantics; if independent
validation or required capability/resource enforcement cannot be maintained;
or if another hard-pass architecture meets the same constraints with materially
less complexity. LLVM/MLIR is the measurement-triggered optimization escape
hatch; a custom VM requires evidence that restricted Core cannot meet the
constrained-host contract. Raising portability or assurance claims requires
new target and independent evidence, not merely this approval.

Repository owner `hereswilson` approved Decision 0040 on 2026-09-02:
"Ok I approve decision 40".
