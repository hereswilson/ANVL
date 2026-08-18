# Decision 0031: explicit executable Core SSA

- Status: accepted
- Date: 2026-08-17
- Scope: M1D-002 compiler-private Core SSA execution representation,
  interpreter, semantic-path differential generation, and conformance evidence
- Core source semantics changed: no; this repairs the internal lowering and
  execution contract to preserve already accepted Core-0 observations
- Experiment: `ssa-execution-001`
- Owner authorization: approved by repository owner `hereswilson` on
  2026-08-17

## Outcome

Adopt compiler-private `anvl-core-ssa/0.2` as a closed verified program rather
than an independently executable collection of type-only functions. A program
names its exact entry and callees, semantic target pointer width, and the exact
runtime nominal subjects required by fallible allocation. Function parameters
carry type, ownership, and `read`/`take`/`inout` mode.

Call operands carry their mode, and an `inout` operand identifies its active
access token. A non-panicking call produces its ordinary result followed by
updated `inout` values in parameter order. A potentially panicking call
produces a closed internal outcome whose success projection contains the result
and updated `inout` values and whose panic projection contains `PanicInfo` and
the same updated `inout` values. This product is not a source tuple, source
type, allocation, or catch mechanism.

`Return` carries the ordinary result and current entry `inout` values. `Panic`
carries `PanicInfo` and current entry `inout` values. Both are checked for exact
arity, type, ownership, dominance, access, and order. `ResourceAbort` remains
an immediate external abrupt result with the accepted no-cleanup promise and
does not invent panic unwind or call-frame `inout` propagation. A private
`CommitEntryInout` operation records each already-committed entry-state update
so invalid, incomplete, and `ResourceAbort` observations retain the exact root
entry state even while another call frame is active; its ordinal and type are
verified and it has no source value or effect.

Definition `requires` lower in ordinal order before the body. Every normal
exit, including explicit return, propagation, and fallthrough, passes through
one return-finalization boundary that binds the result, executes `ensures` in
ordinal order, and returns the final result and `inout` values. Contract checks
retain exact semantic subjects and are never removed merely because static
proof status says discharged.

## Verification and execution

Extend the ordered fail-closed verifier to check program closure, exact callee
subjects, entry and semantic target configuration, parameter modes, call
operands and access tokens, normal and checked call result projections,
terminal `inout` values, effects, and contract refinement coverage. A function
may be structurally verified alone, but calls become executable only after the
closed program check succeeds.

Implement the SSA interpreter as a separate direct iterative safe-Rust machine
with explicit function, block, instruction, value, call-frame, transcript,
target, and limit state. It may share immutable value, event, transcript, and
semantic-observation data definitions with the primary interpreter. It must
not share operation evaluation or control helpers, call the primary
interpreter, translate SSA back to TSG, use Rust recursion for language control,
or use a JIT/backend as its reference execution path.

Differential conformance compares complete return value, `PanicInfo`, or
`ResourceAbort`; ordered host requests and responses; ordered allocation
requests and responses; and ordered entry `inout` outputs. Implementation audit
counters are measured separately. Invalid or resource-incomplete runs never
count as semantic agreement.

## Generation and evidence

Generate small valid executable TSGs from authority-derived semantic-feature
and intended-path templates, then deterministically enumerate bounded values
and feature combinations. Record rule, feature-pair, branch/switch/loop,
checked success/panic, call-mode, ownership/access, effect, resource, seed, and
limit coverage. Raw case count is not an exit criterion.

Every reproducible disagreement becomes a durable regression and is reduced by
deterministic semantics-aware structural transformations. Required evidence
includes the 40 frozen cases and 24 linked mutations, metamorphics, adversarial
and limit cases, generator yield and coverage, measurements, exact replay, and
matching canonical Windows plus locked/offline Ubuntu/WSL artifacts.

Solver-backed semantic reification is deferred until measurements identify a
named supported semantic path or feature frontier that templates and bounded
enumeration cannot reach acceptably. Production adds no third-party dependency
or unsafe code without a separate measured and owner-approved change.

## Migration, rollback, and reopen triggers

Core SSA is private and disposable. Migration regenerates 0.2 from the
authoritative executable TSG rather than maintaining a long-lived 0.1 decoder.
Rollback restores 0.1 construction, removes the SSA interpreter, and makes
M1D-002 incomplete; source and TSG artifacts remain authoritative.

Reopen if a simpler explicit design passes every obligation; checked products
dominate measured whole-system cost; source/SSA observations or the independent
state models disagree; mutation survivors remain; coverage plateaus;
minimization loses a discrepancy; resource limits can be bypassed; a future
backend cannot express the interface; or cross-host canonical artifacts differ.

This decision does not authorize source-language changes, optimization,
out-of-SSA lowering, JIT or backend execution, public SSA serialization, ABI,
unsafe/FFI, concurrency, formal-proof or security claims, M1F completion,
production stability, or performance superiority.
