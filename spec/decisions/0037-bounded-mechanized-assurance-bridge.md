# Decision 0037: Bounded mechanized assurance bridge

- Status: accepted
- Date: 2026-09-01
- Owner: hereswilson
- Milestone: M1F-002

## Decision

ANVL adds one narrow, test-only Lean 4 model alongside the existing Python,
source-Rust, and SSA-Rust M1F evidence. The project pins
`leanprover/lean4:v4.33.1`, uses only Lean's bundled core and standard
libraries, declares no axioms, admits no theorem, and introduces no ANVL
runtime or Rust dependency.

The model is limited to seven preregistered obligations: terminal partition
and functional stepping; normal-result-only ensures; active `inout` commit on
all complete outcomes; reverse, exactly-once panic cleanup for arbitrary
duplicate-free live lists; host cursor preservation on mismatch; capacity
preflight before allocation; and fuel exhaustion as incomplete. It must
cross-check all 72 frozen abstract states and selected M1F projections, and all
eight frozen mutations must fail a theorem or executable correspondence check.

The exact statements, mutations, correspondence mapping, line budgets,
resource budgets, two-host reproduction, trusted base, stopping rules,
rollback, and claim limits are governed by
`experiments/mechanized-assurance-001/preregistration.json`. A failed
cross-check is published as disagreement rather than resolved by majority.

## Consequences

The accepted experiment can establish unbounded facts about its small encoded
model, which finite tests alone cannot establish. It also adds a pinned
test-toolchain bootstrap, proof-maintenance cost, and an encoding-to-ANVL
correspondence obligation. The Lean kernel, binaries, model statements, and
mapping remain explicit trusted-base components.

This decision does not prove full ANVL semantics, compiler correctness,
lowering, optimization, code generation, memory safety, security, production
readiness, or correspondence completeness. It does not complete M1F-001 or
replace its required review by a genuinely independent person or organization.

## Rollback and reopen triggers

Rollback removes the Lean test directory and bootstrap integration while
retaining the research, bounded probe, disagreements, and mutation evidence.
Reopen or stop if a proof requires an axiom, `sorry`, hidden native oracle, or
external solver; if a frozen cross-check disagrees; if two bounded designs miss
any line, time, memory, or two-host budget; if a public format, production
dependency, semantic change, or full-language proof is proposed; or if the
layer provides neither an unbounded theorem nor unique mutation sensitivity.

Repository owner `hereswilson` approved the exact test-only boundary and the
pinned toolchain on 2026-09-01.
