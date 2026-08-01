# Decision 0010: adopt a staged proof-application portfolio

- Status: accepted
- Date: 2026-07-28
- Decision owner: repository owner
- Core source semantics: 0.3.1, unchanged
- Authority release: 0.4.1 development candidate
- Affected rules: PROOF-001, PROOF-002, PROOF-003, PROOF-004,
  PROOF-005, DOMAIN-001, DOMAIN-002, DOMAIN-003, DOMAIN-006, EVAL-002,
  EVAL-003, EVAL-004, TST-002, TST-004, TST-006, LEAN-004, LEAN-005,
  ROADMAP-001, AGENT-LIFE-005, AGENT-LIFE-006, REPRO-001

ANVL will validate broad applicability through useful staged reference programs
rather than feature checklists or one artificial benchmark. The portfolio
includes an everyday CLI, portable component system, native service, drop-in
library, embedded transactional database, self-hosted integrated toolchain,
freestanding kernel or unikernel, embedded real-time controller, distributed
message system, numerical/ML pipeline, convention-based web platform, native
mobile/desktop application, and agent migration/maintenance system. A
hostile-input parser and critical bounded component remain smaller conformance
programs.

Names such as Bun-like, SQLite-scale, Rails-like, and kernel describe workflow
or comparison classes; they do not claim source, API, ecosystem, or feature
compatibility. Each program begins with a bounded useful vertical slice after
its semantic, runtime, target, and safety prerequisites exist. Work may prepare
tests or designs earlier, but it cannot make a later workstream a release
dependency of an earlier milestone.

Every comparison fixes its correctness oracle, comparable workloads, targets,
hardware, configuration, dependencies, tuning budget, security/recovery cases,
and stopping rule before optimization. Correctness, durability, safety,
security, and declared resource gates precede speed, memory, size, energy,
portability, productivity, or agent-efficiency claims. Results preserve failed
candidates and report the whole system rather than a favorable microbenchmark.

Findings are classified as implementation, library, target, runtime/backend,
language, domain, or suitability issues. They are addressed at the narrowest
governed layer. A proof program cannot silently redefine semantics or place a
domain mechanism in Core-0; an honest result may retain a foreign component or
state that ANVL is currently unsuitable.

This decision creates no compatibility promise, public support claim, benchmark
result, or immediate requirement to implement the portfolio simultaneously. It
changes no Core-0 source or runtime semantics.
