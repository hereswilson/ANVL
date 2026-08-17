# M1D-001 owner review packet

## Decision requested

Approve or reject the complete proposal in `proposal.md` for Decision 0030. Approval authorizes production M1D-001 implementation only; it does not authorize optimization, M1D-002 execution claims, a stable serialization/ABI, or any M2 backend.

## Recommended selection

- Typed block arguments and explicit successor operands over phi operations.
- Sealed-block lazy SSA construction, using structured TSG predecessor knowledge and deterministic trivial-parameter elimination.
- Ordered fail-closed verification that rebuilds CFG, definitions, uses, reachability, and dominance rather than trusting the producer.
- Cooper reverse-postorder immediate dominators in production, checked against an independent iterative-set model and guarded by a measured upgrade trigger.
- Explicit copy/move/drop/access operations with bounded path-state verification rather than ownership tokens or memory SSA.
- Closed internal checked outcomes immediately switched to success or explicit cleanup/panic control; ResourceAbort remains distinct and carries no cleanup promise.
- Dense transient ordinals plus exact TSG semantic subjects and separate report provenance.
- Internal version `anvl-core-ssa/0.1`, deterministic regeneration for migration, no stable wire-format promise, and no new dependency.

## Material tradeoffs

The chosen design spends more blocks and edges around checked/panicking operations in exchange for making every success, cleanup, and panic path verifiable. The M1D measurements must reopen this if expansion or execution cost dominates whole-system cost.

Rejecting unreachable blocks keeps every promoted function inside one reachability/dominance/ownership domain and simplifies fail-closed checking. It means builders and later transforms must omit dead tails before verification rather than store temporarily invalid final IR.

Cooper dominance gives up the best asymptotic bound for a substantially smaller algorithm with strong practical evidence on realistic CFG sizes. The independent full-set oracle and explicit 25% timing trigger keep the decision reversible.

Block arguments do not eliminate eventual parallel-copy work; they move that work to a later out-of-SSA/backend boundary where target constraints are known. Critical edges stay legal now and may be split later by a verified consumer.

## Evidence snapshot

- Frozen before scoring/models: 64 cases, 30 mutation holdouts.
- Research: 48 sources; 40 external primary/official; 15 research/mechanized; 29 contrary findings.
- Comparison: seven component axes, ten weighted criteria, hard failures first, selected candidate unchanged after removing any one criterion.
- Independent probe: all 4,096 four-node directed non-self-edge graphs; 2,432 fully reachable; zero dominance disagreements between Cooper-RPO and iterative-set algorithms.
- Supply chain: PowerShell experiment models only; proposed Rust production adds no dependency.

## Approval boundary

If approved, the record will name repository owner `hereswilson`, Decision 0030 will be written as accepted, and fail-first production implementation may begin. Any change to source semantics, ResourceAbort cleanup, terminator categories, public format stability, or owner authority requires a new decision or explicit amendment rather than being inferred from this approval.
