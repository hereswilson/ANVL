# M1D-002 proposal: explicit executable Core SSA and differential semantics

## Decision requested

Approve a compiler-private `anvl-core-ssa/0.2` execution boundary and the
M1D-002 implementation plan below. This is an internal representation
amendment needed to preserve already accepted Core-0 behavior. It does not
change source-language semantics, publish an SSA format, or authorize an
optimizer or backend.

## Why Core SSA 0.1 is insufficient

The M1D-002 implementation audit found four observable facts that Core SSA 0.1
does not carry:

1. Function signatures lose `read`, `take`, and `inout` parameter modes.
2. Calls carry input values but not updated `inout` values. The source machine
   propagates an `inout` mutation on both normal return and panic unwind.
3. Lowering compiles `ExecutableDefinition.body()` but omits its ordered
   `requires` and `ensures`; an ensure may read the returned result.
4. A verified function has no closed callee environment, entry identity,
   target pointer width, or fallible-allocation nominal identities.

Restricting the differential corpus to programs without those features would
make M1D appear complete while failing TST-003. Reusing the primary interpreter
would make agreement correlated and fail ORACLE-001. The representation must be
repaired before the separate interpreter can make an honest equivalence claim.

## Proposed Core SSA 0.2 boundary

### Closed verified program

Add a compiler-private verified program containing:

- schema `anvl-core-ssa/0.2`;
- exact entry definition subject;
- target pointer width;
- the exact runtime nominal subjects required by fallible allocation, when
  those operations are present; and
- a unique, deterministic exact-subject map of verified functions.

Program verification rejects a missing or duplicate subject, missing entry,
unknown callee, call/signature mismatch, invalid target configuration, or
missing/extra fallible-allocation nominal configuration before execution. A
verified function remains independently structurally checkable; a function
with calls is not executable until the closed program check succeeds.

### Function and call modes

Replace the signature's type-only parameter list with closed parameter
descriptors containing type, ownership, and `read`/`take`/`inout` mode. Entry
block parameters must match those descriptors exactly.

Each call operand contains its SSA value and mode. An `inout` operand also names
the active access token whose root is that value. `read` and `take` operands
cannot carry an access token. The program verifier matches operands to the
callee signature, and the path verifier checks access and move state.

A non-panicking call produces one ordinary result followed by one updated value
for each `inout` parameter in parameter order. The lowering environment binds
those updated results back to the caller's corresponding source places before
ending access.

A potentially panicking call produces one closed internal checked outcome:

```text
success = ordinary result + ordered updated inout values
panic   = PanicInfo       + ordered updated inout values
```

Success and panic edges project components by checked index. On either edge the
lowerer first installs all updated caller values, then ends access and continues
or performs cleanup and propagates panic. This checked product is not a source
tuple, source type, allocation, or public exception mechanism.

`ResourceAbort` is different: it leaves the machine immediately and keeps the
accepted no-cleanup promise. It does not produce a checked panic product or
invent call-frame `inout` propagation.

### Terminal inout state and contracts

`Return` carries the ordinary result plus the current values of every entry
`inout` parameter in signature order. `Panic` carries `PanicInfo` plus the same
ordered terminal `inout` values. The verifier checks exact arity, type,
ownership, dominance, and live/access state.

Lowering executes each explicit `requires` node in ordinal order before the
body. Every normal function exit, including explicit `return`, propagation, and
fallthrough, goes to a shared return-finalization block. That block binds the
result binder, executes `ensures` in ordinal order, and then returns the result
and final `inout` values. A contract panic uses its exact TSG semantic subject
and current terminal `inout` values. No proof-status shortcut removes a runtime
check.

### Verification and migration

Extend the current ordered verifier rather than create a second verifier. It
must additionally check:

- program closure, exact subjects, entry, target, and runtime nominals;
- function parameter mode/type/ownership and terminal `inout` signatures;
- call operand modes, access tokens, callee signatures, effects, and result
  projections;
- success and panic checked-product projection indexes and types;
- current `inout` values on all return and panic paths; and
- explicit source-to-SSA coverage of definition contracts.

Core SSA 0.1 remains readable only by its existing tests and can be regenerated
from TSG. Production execution accepts only 0.2. Because the format is private
and disposable, migration regenerates verified SSA rather than maintaining a
long-lived compatibility decoder. Rollback restores 0.1 construction and makes
M1D-002 incomplete again; no source or TSG artifact is lost.

## Separate direct SSA interpreter

Implement a safe-Rust, dependency-free, direct iterative machine over a verified Core
SSA program. Its explicit state contains the current function/block/instruction
position, dense SSA value table, block-argument transfer, call frames,
transcript cursors, target configuration, terminal entry frame, and checked
limits. Loops and calls never use Rust recursion.

The SSA engine may share immutable data definitions such as `RuntimeValue`,
`PanicInfo`, transcript entry types, and a semantic-observation projection. It
must separately implement operation evaluation, target checks, value charging,
allocation extent, transcript consumption, call/return/panic behavior, block
binding, and result computation. It must not call the primary interpreter,
translate SSA back to TSG, or reuse the primary binary/allocation/host/control
helpers.

The exact differential projection contains:

- complete return value, PanicInfo, or ResourceAbort;
- ordered host requests and responses;
- ordered allocation requests and explicit responses; and
- ordered entry `inout` outputs.

Primary-machine continuation counts, SSA instruction counts, peak tables, and
drop audit data remain separately measured implementation evidence; they are
not required to be numerically identical. A generated run that is invalid or
resource-incomplete on either side is reported and never counted as semantic
agreement.

## Semantic-path differential generation

Start with small authority-derived templates that construct valid executable
TSGs and inputs for a named intended path. Deterministically enumerate bounded
values and feature combinations around those templates. Each case records rule
IDs, semantic features, feature pairs, branch/switch/loop path, checked success
or panic, call mode, ownership/access transition, effect/resource event, seed,
and limits.

The initial ledger must cover all supported Core-0 operation families and the
frozen rare interactions, especially nested `inout` panic, contract result
binding, 32/64-bit allocation overflow, ResourceAbort, host/allocation ordering,
and block-argument parallel binding. An uncovered supported row blocks M1D
completion or is recorded as a named unsupported gap; raw case count cannot
close it.

Add authority-valid metamorphics such as alpha-renaming, dead pure-let
insertion, and equivalent branch shape. Every disagreement is stored as a
durable regression and reduced deterministically with template-aware structural
steps. Generated cases must validate as TSG and SSA before comparison; a valid
reproducible mismatch cannot be reclassified as generator noise.

Do not add a solver initially. Semantic reification and solver-backed path
synthesis reopen only when measurements identify a named semantic path or
feature frontier that templates plus bounded enumeration cannot reach at an
acceptable valid-yield and cost.

## TDD, evidence, and completion

After owner approval, freeze a focused test that compiles a small `inout` callee
which mutates and then panics, plus definition contracts that wrap an explicit
return. The same focused command must fail against 0.1 and pass after 0.2 and
the interpreter exist.

M1D-002 completes only after positive, rejection, adversarial, metamorphic,
mutation, deterministic-limit, coverage, minimization, and measurement evidence
passes; all 40 frozen cases and 24 seeded mutations are accounted for; canonical
artifacts match on Windows and locked/offline Ubuntu/WSL; task, evidence, guide,
decision, frontier, conformance, schemas, hashes, and aggregate checks
reconcile; and no third-party dependency or unsafe code has been added.

## Material tradeoffs

- Explicit dual-exit `inout` projections add call results and edge operands, but
  make state visible to the verifier, interpreter, and future backends.
- A second semantic implementation intentionally duplicates logic, but that
  duplication is what gives differential agreement value.
- A direct reference interpreter will be slower than a JIT, but it is smaller,
  portable, deterministic, reviewable, and not a deployment-performance tier.
- Templates give high valid yield and reviewable intent, but may omit unforeseen
  combinations; the feature/path ledger, bounded enumeration, mutation tests,
  and explicit symbolic-synthesis trigger limit that risk.
- Bumping a private IR causes regeneration churn, but avoids freezing a known
  incomplete call contract into every later optimizer and backend.

## Reopen triggers and non-claims

Reopen if explicit checked products dominate measured IR/execution cost; a
simpler representation passes every frozen obligation; source/SSA observations
disagree; either independent state model disagrees; mutation survivors remain;
coverage plateaus; minimization loses discrepancies; limits can be bypassed; a
future backend cannot express the interface; or cross-host artifacts diverge.

This proposal does not claim formal proof, exhaustive equivalence, external
independent review, user evidence, security certification, performance
superiority, production stability, or fitness for every workload. M1F remains
the second-oracle gate and M2 remains the first portable backend gate.
