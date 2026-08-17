# Decision 0030: bounded block-argument Core SSA

- Status: accepted
- Date: 2026-08-17
- Scope: M1D-001 compiler-private Core SSA representation, deterministic TSG
  construction, fail-closed verification, identities, provenance, and resource
  limits
- Core source semantics changed: no; this selects an internal representation
  and checker for already accepted Core-0 semantics
- Experiment: `core-ssa-001`
- Owner authorization: approved by repository owner `hereswilson` on
  2026-08-17

## Outcome

Adopt a closed, compiler-private `anvl-core-ssa/0.1` in-memory contract. A
function is a flat typed control-flow graph with typed block arguments and
explicit successor operands. The entry block arguments are the function
parameters. Each successor ordinal is a distinct edge, including two edges to
the same target, and its arguments bind the target parameters simultaneously.
Critical edges are valid. A promoted verified function contains only blocks
reachable from entry; construction deterministically omits unreachable TSG
tails. Reachable infinite strongly connected components remain valid because
verification does not assert termination.

The format is closed and disposable. Unknown versions, kinds, fields,
identities, indexes, signatures, effects, limits, or provenance relations
reject. It is not a public serialization format, cache contract, target ABI, or
backend interface stability promise.

## Construction and verification

Use sealed-block lazy SSA construction over the structured predecessor facts
provided by the TSG, with deterministic trivial-parameter elimination. The
builder uses dense checked function-local ordinals and retains the exact TSG
semantic subject for every semantic operation. Human-facing report provenance
is stored separately and cannot replace semantic identity.

Verification is ordered and fail-closed:

1. Check schema/version, nonzero dimensional limits, entity domains, closure,
   checked allocation, and charge limits before growth.
2. Check block layout, complete terminators, successor closure, edge identity,
   argument arity, and argument types.
3. Check unique definitions, closed instruction signatures, operand and result
   types, and same-block definition-before-use order.
4. Reconstruct reachability and the control-flow graph deterministically.
5. Compute reverse postorder and immediate dominators with the Cooper algorithm.
6. Check definition dominance, treating successor operands as uses on their
   particular edges.
7. Solve bounded ownership, initialization, access, drop, and panic-cleanup
   path states to a fixed point.
8. Recompute closed effects, resource obligations, contracts, and declared
   effect upper bounds.
9. Check exact TSG subjects, separate report provenance, and complete
   source-to-SSA refinement coverage.

Conformance independently recomputes full dominator sets with an iterative
algorithm. Recompare Lengauer-Tarjan dominance or checked certificates if
dominance exceeds 25 percent of total verifier time on the accepted
representative corpus or valid functions outgrow the measured Cooper-RPO
envelope.

## Explicit operations and abrupt control

Core SSA makes `Copy`, `Move`, `Drop`, `BeginAccess`, and `EndAccess` explicit
and verifies their path state. Checked integer operations, bounds checks,
allocations, host effects, contracts, and resource operations also remain
explicit.

A potentially panicking operation produces a closed internal checked outcome.
Its result must be consumed immediately by the block's final switch, which
selects either success or an explicit cleanup-and-panic path. This is an
internal total encoding, not a source-visible exception, catch construct, or
type. Fallible allocation remains the language-level `Result` behavior already
specified. `ResourceAbort` remains a distinct external abrupt outcome for which
cleanup is not promised.

The verifier recomputes the closed inferred effect set and requires it to be a
subset of the function's declared effect upper bound. An unused declared effect
is valid and may be reported by a later lint.

## Limits, implementation, and evidence

Every verification and construction dimension has a caller-supplied nonzero
limit. Work is charged before allocation or worklist growth with checked
arithmetic. Exhaustion produces an incomplete checking outcome; it never
produces verified SSA or an ordinary language result. Production uses safe
Rust and adds no third-party dependency.

The frozen experiment compared typed block arguments, traditional phi nodes,
continuation/expression form, a regional value/state graph, and typed non-SSA
control. Seven component comparisons were stable when any one soft-score axis
was removed. The primary Cooper model and an independently implemented
iterative dominator-set model agreed over all 4,096 directed non-self-edge
graphs on four nodes, including 2,432 fully reachable graphs. All 30 frozen
mutations were detected across 64 cases and 48 research sources.

## Tradeoffs, rollback, and reopen triggers

Block arguments simplify edge typing and avoid phi predecessor-label
duplication, but can add parameters and successor operands. Sealed construction
is compact and local, but depends on correct predecessor sealing. Cooper-RPO is
simple and independently checkable, but asymptotically weaker than
Lengauer-Tarjan on sufficiently large hostile graphs. Explicit ownership,
effects, and panic outcomes increase IR size in exchange for local,
fail-closed verification and observable semantic correspondence.

Rollback removes `anvl-ssa` and regenerates no Core SSA; the accepted source,
typed semantic graph, and primary reference interpreter remain authoritative.
Reopen this decision if a simpler design passes every production obligation;
the independent dominance oracle disagrees; sealed construction needs hidden
state or nondeterministic repair; panic encoding dominates measured whole-system
cost; a concrete optimizer or backend cannot safely express a required
transformation; resource charging is bypassed; exact TSG refinement cannot be
established; or security, portability, mutation, or differential evidence
finds a counterexample.

This decision does not authorize an optimizer, out-of-SSA lowering, SSA
interpreter, backend, target ABI, public wire format, poison or undefined
values, fast-math semantics, formal proof, or performance or superiority claim.
