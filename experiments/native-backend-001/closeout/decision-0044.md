# Decision 0044: Reversible direct LLVM native baseline

Review-package draft only; move into generated specification authority only
after explicit repository-owner approval of the bound proposal.

- Status: proposed
- Date: 2026-09-05
- Owner: hereswilson
- Milestone: M3-GATE

## Proposed decision

Select N02: conservative direct LLVM lowering from verified Core SSA for the
first bounded production native backend. Retain backend-neutral source/SSA
authority, the existing M2 Wasm delivery path, N01 MLIR/LLVM as a future measured
domain alternative and N03 C/GCC as an experimental differential control.
Do not make the P07 closed-template evidence checker mandatory in production.

This is an explicit proposed departure from the guide's required initial
MLIR-to-LLVM route. The guide baseline remains unchanged until the repository
owner approves this exact proposal. No source semantics, public schema, stable
ABI, native target tier, runtime authority or release claim changes here.

The proposed contract and ordered M3-001 through M3-007 implementation sequence
are in `experiments/native-backend-001/proposal.md`, SHA-256
`05c8281fa57c3e1318d4625b1b7e9b98b13ab16b24d513d21d6b677d732df9d1`.
Approval would authorize the direction and first contract/TDD slice, not every
future ABI/schema detail, toolchain upgrade, SDK acquisition or platform claim.

## Evidence and reasoning

The frozen eight-candidate, ten-hard-constraint, eight-axis protocol was kept.
P01-P08 include three native lowering routes, complete observations, exhaustive
small-domain testing, compiled semantic faults, actual host effects/layout
queries, UB-aware interpretation, deterministic cross objects, bounded debug,
cost samples and model-free replay. Failed attempts and repairs are preserved.
Closeout adds exact report admission and independent inventory/statistic checks,
not another execution claim or a compiler-correctness theorem.

N02 avoids an extra conversion layer for already lowered SSA. N01 offers useful
future dialect infrastructure; N03 has the strongest measured compile-pipeline
cost result here. Cranelift and verified infrastructure remain credible, with
unqualified ANVL-specific obligations rather than invented failure scores.

There is no full central score or defensible runtime-speed winner. In the
explicitly partial view excluding the unknown runtime/memory/size axis, N02
scores 62.17/100 versus N03 56.30 and N01 56.09. Leave-axis-out judgments favor
N02, but plausible intervals overlap. This is a reversible engineering choice,
not a demonstrated universally best architecture.

## Boundaries and rollback

The proposal specifies semantic admission, conservative LLVM assumptions,
exact-version tool/target/SDK/cache identity, private ABI and runtime contracts,
source debug/provenance, native OS enforcement, validation and revisit triggers.
Object-only targets do not earn native execution tiers. Agent proposals never
approve themselves. Independent review remains required through RELEASE-001.

Keep reference/SSA execution, M2 Wasm, frozen probes and reduced failures.
The LLVM adapter can be disabled/replaced without changing source meaning;
incompatible native caches/ABIs must be rejected and rebuilt, not reinterpreted.
Reopen before domain optimization, measured latency needs, new target/debug/ABI
requirements, assurance advances or security findings make the choice expensive.

## Owner gate

No owner approval of this architecture has been recorded. Authorization to
execute the closeout process is not approval of this subsequently written
recommendation. M3-GATE remains in_progress until explicit owner approval of
the bound proposal and final validation/synchronization.
