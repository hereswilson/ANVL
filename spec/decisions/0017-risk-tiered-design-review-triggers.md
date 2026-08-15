# Decision 0017: require risk-tiered design review triggers

- Status: accepted
- Date: 2026-08-09
- Scope: Decisions 0001 through 0016 and unresolved M1B through M7 design
  frontiers
- Core source semantics changed: no
- Experiment: `design-coverage-001`

## Problem and boundary

ANVL already requires primary research for unresolved external facts, TDD for
observable behavior, experiments for design promotion, and human approval for
authority changes. Those rules did not provide one checkable answer to two
questions: which earlier decisions have proportionate evidence, and when must a
deferred alternative be researched before implementation makes it expensive to
change?

The missing timing layer creates opposite risks. Re-running a full competing
prototype study for every reversible implementation choice adds ceremony
without confidence, while waiting for implementation tests alone can freeze a
type, ownership, interface, SSA, bootstrap, or package architecture before its
serious alternatives are compared.

This decision introduces a review and timing policy. It does not promote any
type rule, ownership rule, effect system, interface shape, SSA representation,
agent protocol, backend, bootstrap chain, package solver, or registry policy.
Those remain separate owner-gated tasks with executable semantic or ecosystem
evidence.

## Frozen comparison and result

The experiment manifest and four visible holdouts were fixed before the
decision audit. The comparison used Decisions 0001 through 0016 and the M1B
through M7 frontiers. It rejected two controls:

- a full experiment for every decision satisfies caution but fails
  proportionality by imposing the same cost on local, reversible choices as on
  language and ecosystem commitments; and
- implementation tests alone detect conformance defects but cannot establish
  that a difficult-to-reverse architecture was selected at the right time or
  that owner authority was preserved.

The selected policy is a risk-tiered, machine-checked trigger ledger. It passed
all four holdouts: a new decision without coverage, a high-risk frontier without
a latest safe point, and a semantic proposal without an owner gate are rejected;
a low-risk reversible choice with executable evidence and a measurable revisit
trigger is accepted without manufacturing a full design experiment.

- Manifest:
  `sha256:0bd16cfe2a2bd5b7b5f3ab04ca78d83b38c58024dc295998fa3316f64a686804`
- Holdouts:
  `sha256:f68975057027e55b411f8ba337c300b9edca118e6e97b9d5af0093fcad6ca3ed`
- Ledger: `experiments/design-coverage-001/ledger.json`
- Results: `experiments/design-coverage-001/results.json`

Visible holdouts prevent after-the-fact case selection but are not a secret or
independent evaluator. The primary-source review was performed by one agent and
does not claim consensus, human usability, or multi-model performance.

## Proportional coverage policy

Every numbered decision has exactly one record bound to its path and SHA-256.
Changing or adding a decision without updating the record is stale authority
and fails repository validation. Every record states risk, evidence depth,
primary or local evidence, material alternatives, executable checks, migration
and rollback, revisit triggers, owner gate, and current disposition.

Review depth is proportional to consequence:

1. Local evidence is sufficient for repository-specific, reversible choices
   when deterministic checks exercise the contract and alternatives and revisit
   conditions are explicit.
2. Bounded primary-source research is required when external standards,
   versioned platforms, security properties, interoperability, or established
   implementation behavior materially affect the choice.
3. A pre-registered competing-design experiment is required for high-cost or
   difficult-to-reverse semantic, public-interface, backend, bootstrap, package,
   registry, or workflow commitments.
4. Formal or genuinely independent evidence is additionally required when a
   choice underwrites memory safety, semantic equivalence, compiler correctness,
   bootstrap trust, or release security.

Link count is not a score. A source is useful only within its stated scope and
assumptions. Popularity, benchmark speed, or agent preference cannot compensate
for a failed safety, semantics, security, resource, migration, or authority
constraint.

Each unresolved frontier records its earliest useful review point, latest safe
decision point, activation tasks, evidence trigger, required depth, blocking
effect, serious alternatives, migration path, and repository-owner gate. A
deferred frontier becomes stale when an activation task starts without the
ledger being advanced. Time-sensitive external facts are rechecked when the
frontier activates rather than treated as permanently current.

## Audit disposition

Decisions 0001 through 0014 are proportionately supported. The first ten are
mostly authority, process, platform-direction, agent-boundary, and proof-policy
decisions; their current evidence and newly explicit triggers are enough without
reopening them as synthetic compiler experiments. Decisions 0011 through 0014
already compare serious lexer, tree, parser, formatter, and incremental designs
and preserve portable executable evidence.

Decision 0015's small hermetic resolver remains a sound M1B-001 implementation,
but Decision 0016 found one bounded correction due before cross-package API
freeze: the graph key should be `(package_instance_id,
package_local_module_path)` rather than a globally unique module path. The
repository owner approved that finding. A focused red-green repair must now
apply it before M1B-001 is accepted; it may not be hidden by putting a consumer
alias into canonical identity.

Decision 0016 has sufficient primary-source breadth, a pre-registered
experiment, migration analysis, and known limits. Its package-instance tuple is
accepted, while its illustrative import syntax, interface, solver, and package
pipeline choices remain separately timed and owner-gated. No other earlier
implementation needs wholesale rework from this audit.

## Current research findings and scheduled choices

The current primary-source pass establishes the alternatives and timing for the
largest remaining risks:

- Bidirectional typing gives predictable synthesize/check boundaries and local
  annotations, while Rust's explicit coercion sites warn against unbounded
  expected-type propagation. M1B-002 must also keep canonical checked types
  suitable for public-interface hashing. [Bidirectional typechecking](https://arxiv.org/abs/1306.6032),
  [Rust coercions](https://doc.rust-lang.org/reference/type-coercions.html)
- Constant evaluation should use a target-defined finite subset with cycle and
  resource diagnostics. Rust documents such a subset; Zig's branch quota is
  evidence that compile-time evaluation needs an explicit budget. [Rust const
  evaluation](https://doc.rust-lang.org/reference/const_eval.html), [Zig
  evaluation quota](https://ziglang.org/documentation/master/#setEvalBranchQuota)
- Pattern usefulness can drive both redundancy and exhaustiveness, but ANVL
  needs its own bounded constructor and range rules. [Maranget](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/3165B75113781E2431E3856972940347/S0956796807006223a.pdf/warnings-for-pattern-matching.pdf),
  [rustc usefulness checking](https://rustc-dev-guide.rust-lang.org/pat-exhaustive-checking.html)
- Oxide supplies a formal Rust-like ownership precedent; Swift and Hylo broaden
  the value-semantics and access design space; Koka demonstrates the additional
  power and complexity of row-polymorphic effects. Hylo and Koka are research
  candidates, not production authority. [Oxide](https://arxiv.org/abs/1903.00982),
  [Swift declarations](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/declarations/),
  [Hylo bindings](https://hylo-lang.org/docs/user/language-tour/bindings/),
  [Koka](https://koka-lang.github.io/koka/doc/book.html)
- Public semantic interfaces must be separate from compiler-private caches.
  Swift module interfaces and GHC fingerprints are precedents, not formats to
  copy. [Swift library evolution](https://www.swift.org/blog/library-evolution/),
  [GHC separate compilation](https://ghc.gitlab.haskell.org/ghc/doc/users_guide/separate_compilation.html)
- LLVM establishes verifier and SSA obligations; MLIR block arguments remove
  phi special cases, while its bytecode documentation warns that generic
  serialization stability requires dialect versioning and upgrades. M1D must
  compare these representations against ANVL verifier and lowering cases.
  [LLVM LangRef](https://llvm.org/docs/LangRef.html), [MLIR LangRef](https://mlir.llvm.org/docs/LangRef/)
- LSP, MCP, SARIF, and OpenTelemetry cover different transport, tool, result,
  and trace concerns. MCP explicitly treats tool annotations as untrusted, so
  ANVL's capability and owner authority cannot be inferred from tool metadata.
  [LSP 3.18](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.18/specification/),
  [MCP tools](https://modelcontextprotocol.io/specification/2025-11-25/server/tools),
  [SARIF 2.1](https://www.oasis-open.org/standard/sarif-v2-1-0/),
  [OpenTelemetry traces](https://opentelemetry.io/docs/specs/otel/trace/)
- Rust and Go show practical staged compiler portability; reproducible builds,
  diverse double compilation, and CakeML show that convergence, reproducibility,
  seed diversity, and formal bootstrap answer different trust questions.
  [Rust bootstrap](https://rustc-dev-guide.rust-lang.org/building/bootstrapping/what-bootstrapping-does.html),
  [Go bootstrap](https://go.dev/doc/install/source), [DDC](https://arxiv.org/abs/1004.5548),
  [CakeML](https://cakeml.org/)
- OCI, TUF, SLSA, SPDX, and Sigstore are complementary transport, update-trust,
  provenance, bill-of-materials, and signature layers. None replaces exact
  package identity, resolver policy, capability-sandboxed builds, or
  authorization. [OCI](https://opencontainers.org/), [TUF](https://theupdateframework.github.io/specification/latest/),
  [SLSA 1.2](https://slsa.dev/spec/v1.2/), [SPDX 3.0.1](https://spdx.github.io/spdx-spec/v3.0.1/scope/),
  [Sigstore verification](https://docs.sigstore.dev/cosign/verifying/verify/)

The ledger keeps detailed pins, cautions, activation tasks, and alternatives.
Future execution must recheck moving specifications, especially MCP, WASI, OCI,
TUF, compiler backends, and package security standards.

## Enforcement and consequences

`tools/schema-check.ps1` validates the fail-closed generated ledger schema,
exact decision coverage, decision hashes and paths, unique source and frontier
identities, source references, owner gates, and activation-task staleness. The
focused TDD cycle first failed on intentionally missing Decision 0016 coverage
and passed after the ledger was completed. The check uses only PowerShell's
standard facilities and replays offline after research evidence is recorded.

This policy adds planning authority and validation, not Core-0 semantics. A
ledger state such as `active`, `researched_deferred`, or
`owner_decision_required` cannot approve its own proposal. The repository owner
still promotes decisions, and semantic behavior still requires the applicable
task, conformance cases, red-green evidence, compatibility analysis, and
generated authority update.
