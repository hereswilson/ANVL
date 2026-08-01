# Decision 0009: establish a lifecycle-wide agent plane

- Status: accepted
- Date: 2026-07-28
- Decision owner: repository owner
- Core source semantics: 0.3.1, unchanged
- Authority release: 0.4.1 development candidate
- Affected rules: AGENT-006, AGENT-009, AGENT-012, AGENT-SEC-001,
  AGENT-SEC-003, TOOL-001, TOOL-002, EVAL-002, EVAL-003, SUPPLY-001,
  SUPPLY-002, LEAN-001, LEAN-004, LEAN-005, REPRO-001

ANVL already defines agent-oriented syntax, semantic queries, structural
patches, evidence, migration, experimentation, and compiler review. These
facilities will form one optional agent control plane across authoring,
debugging, testing, verification, security, optimization, migration,
interoperability, portability, packages, publication, deployment, operations,
documentation, compiler work, and language evolution.

The deterministic toolchain remains the semantic and execution authority.
Agents translate intent, retrieve bounded state, search alternatives, propose
versioned actions, explain tradeoffs, and prepare evidence. The same structured
operations remain available to humans and ordinary automation, and accepted
results must replay from source, manifests, lockfiles, configuration, tests,
proofs, and evidence without the originating model or prompt transcript.

All repository, package, documentation, diagnostic, log, network, tool, and
model content is untrusted data rather than instruction authority. Capabilities
are explicit and scoped. Agents cannot silently acquire dependencies, expose
secrets, sign, publish, deploy, administer a registry, approve unsafe authority,
or claim target support. Dependency, tool, SDK, and generated-input changes use
the deterministic resolver and applicable hash, provenance, license, advisory,
capability, target, sandbox, lockfile, and reproducibility gates.

Evaluation covers the whole system. Agent tokens/cost/latency and repair effort
are reported with compiler time and peak memory and with delivered runtime
speed, memory, startup, size, dependencies, and energy where material. Safety,
semantics, security, and resource ceilings are hard constraints; improvements
in agent efficiency cannot conceal regressions in the resulting software.
Alternatives retain measured Pareto tradeoffs rather than one opaque score.

M1E establishes the common protocol, M2/M3 connect target and optimization
work, M6 connects governed design experiments, and M7 connects package,
publication, deployment, operations, and documentation workflows. This decision
does not require an AI runtime in ANVL programs, select a model provider, grant
agents external authority, or change Core-0 source or runtime semantics.
