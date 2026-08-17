# M1D-001 Core SSA proposal

## Outcome proposed for owner approval

Promote a small, closed, target-neutral `anvl-core-ssa/0.1` in-memory contract based on typed block arguments. A function is an ordered arena of typed basic blocks. Its first block is the entry; entry parameters are the function parameters. Every other block has zero or more typed parameters. Every successor edge has its own ordinal and supplies an exact typed argument list, bound to the destination parameters simultaneously. Two edges from one terminator to the same destination remain distinct. Instructions define zero or more typed values exactly once. The only final control categories remain return, jump, branch, switch, and panic.

This is not LLVM IR, machine code, a stable bytecode, or a public ABI. It contains no poison, undef, physical addresses, data layout, calling convention, register class, target intrinsic, or optimization-only flag.

## Why this representation

Traditional phi nodes and block arguments are expressively equivalent, but phi operations require special top-of-block placement, predecessor bookkeeping, edge-use rules, and simultaneous semantics. Block arguments make the same relation look like a typed call from each predecessor and unify function inputs with join inputs. MLIR, Swift SIL, and Cranelift provide independent production precedent. The frozen comparison kept traditional phi nodes as a hard-pass alternative; block arguments won every weighted and one-axis-removed comparison.

Rust MIR and WebAssembly demonstrate that non-SSA portable IRs can work very well, but the accepted ANVL guide specifically requires unique SSA definitions and dominance as the shared M1D comparison point. CPS is closely related to SSA but adds continuation scope and conversion machinery. RVSDG and sea-of-nodes provide genuinely different optimization-oriented possibilities; they do not win the first verified, no-optimizer Core boundary, especially around effects and explicit control. They remain reopenable later rather than being designed out.

## Construction

Lower only validated complete `anvl-tsg-exec/0.2`. Use source structure to create deterministic blocks and predecessor edges, but use a bounded sealed-block SSA algorithm for mutable source variables, joins, and loop-carried values. A block is sealed only after all predecessors are known. Reads in unsealed blocks may create incomplete parameters; sealing supplies edge arguments and removes a parameter only when it is provably trivial. This produces pruned SSA without first building a mutable-slot IR or requiring a global dominance-frontier pass.

Construction omits unreachable TSG tails and rejects any promoted function with an unreachable block. It accepts critical edges, duplicate-target edges with distinct ordinals, reducible or irreducible closed CFGs, and infinite control-flow SCCs. Validity does not assert termination.

## Explicit panic, effects, and resources

An operation that can produce language PanicInfo returns a closed internal checked outcome. It must be consumed immediately by the block's final switch: success passes the produced value to a normal successor; panic passes PanicInfo into an explicit cleanup path ending in the panic terminator. The internal outcome is not a source type, cannot be stored, copied, returned, sent to a host call, or inspected by user code. This keeps the guide's terminator categories, avoids undefined success values, and makes panic/drop paths visible to the verifier.

Fallible allocation remains an ordinary source `Result`. Host ResourceAbort remains distinct from PanicInfo and has no cleanup promise, so it is an external abrupt execution outcome of applicable operations rather than a language-catchable CFG edge. Explicit panic source constructs may jump directly into the cleanup path.

Copy, move, drop, begin/end access, checked arithmetic, bounds, allocation, host effects, and contract checks are closed explicit operations. Each lowering-relevant/effectful operation retains the exact TSG semantic subject. The verifier recomputes the closed effect set and requires it to be a subset of the function's declared upper bound; unused declared effects remain a later lint.

## Ownership and access

Keep ordinary typed SSA values plus explicit Copy, Move, Drop, BeginAccess, and EndAccess operations. Do not add general ownership tokens, memory SSA, lifetime syntax, or alias semantics. A deterministic bounded path-state analysis checks initialization, move-after-use, copyability, access overlap/scope, and exactly-once drop completion on every reachable normal and panic path. Exclusive branch edges may forward the same live affine value because only one edge executes; destination block parameters normalize incoming ownership. ResourceAbort does not acquire a cleanup guarantee.

## Verification and trust boundary

Unverified data and builder caches never reach an interpreter or backend. Verification is recoverable and ordered:

1. Check schema, nonzero limits, dimensions, entity domains, closed indexes, and fallible reservations.
2. Check blocks, instruction/terminator placement, successors, edge identities, exact parameter arity, and edge types.
3. Check unique definitions, closed instruction signatures, result arity/types, operand types, and same-block definition-before-use.
4. Rebuild reachability, successors, and predecessors in canonical order; reject unreachable blocks.
5. Compute reverse postorder and immediate dominators with the simple Cooper algorithm.
6. Check every ordinary and edge-position use for dominance.
7. Run bounded ownership/access/drop/panic path-state verification.
8. Recompute effects/resources/contracts and compare declared upper bounds.
9. Check exact TSG subjects, provenance separation, and lowering coverage.

Production uses Cooper reverse-postorder dominance because it is small and measured to fit realistic compiler CFGs. Conformance independently recomputes full dominator sets. The preregistered model enumerated all 4,096 directed non-self-edge graphs on four nodes; both algorithms produced the same dominance relation hash, including 2,432 fully reachable graphs. Reconsider Lengauer-Tarjan or checked certificates if dominance exceeds 25% of total verification time on the representative accepted corpus or valid functions exceed the measured envelope.

## Identity, limits, migration, and rollback

Function-local dense checked ordinals identify blocks, edges, instructions, and values. They are not stable semantic identities. Exact TSG semantic subjects provide semantic traceability; source coordinates and other report provenance remain separate and cannot grant authority.

Callers supply nonzero limits for functions, blocks, block parameters, instructions, values, edges, edge arguments, operands, path states/work, provenance, and diagnostics. Counts use checked arithmetic and are charged before growth. Limit exhaustion produces an explicit incomplete construction/checking result; it never returns a partially verified object, an ordinary value, PanicInfo, or ResourceAbort.

Unknown versions, tags, fields, identities, types, effects, and indexes reject. Version `0.1` is an internal contract, not a stable external serialization promise. Until a persistent consumer is approved, migration means deterministic regeneration from the authoritative TSG. Rollback removes the SSA crate and generated SSA artifacts without changing source, TSG, the primary interpreter, or accepted semantics.

## Evidence and limits of the proposal

The experiment froze 64 cases and 30 mutations before scoring or models, reviewed 48 sources including 40 external primary/official and 15 research/mechanized sources, recorded 29 contrary findings, found no dominance disagreement across the exhaustive four-node corpus, and selected no new dependency. These are bounded design and implementation-risk findings. They do not prove lowering correctness, interpreter agreement, performance superiority, compiler security, or suitability for every workload. Production fail-first tests, mutations, measurements, independent checks, and Windows plus locked/offline Linux reproduction remain required after owner approval.
