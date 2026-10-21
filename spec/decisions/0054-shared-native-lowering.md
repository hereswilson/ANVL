# Proposed Decision 0054: One verified, interpretable native lowering

- Status: proposed; not accepted and not implementation authorization
- Date: 2026-10-20
- Owner sign-off: pending, after Claude's pressure test
- Scope: compiler-private native lowering; no source-language change or stable ABI

Wilson approved the direction in B4 on 2026-10-18: Core SSA is lowered once
into a form fixing layout, the generic calling convention, and every check
and panic path, and both native backends start from that form. He explicitly
required this decision file before implementation and a STOP for sign-off.
[Decision 0053](0053-cranelift-dev-backend.md) records the separately accepted
backend, optimization, process, debug and sequencing choices.

## Proposed boundary

Add a compiler-private lowered program and verifier in `anvl-native`, alongside
its existing target/layout admission. Do not add another public interchange
format or a new source representation. The pipeline is:

```text
checked source -> semantic graph -> elaboration -> verified Core SSA
  -> shared native lowering -> verified lowered program
       -> Cranelift adapter -> COFF/ELF -> pinned lld/runtime -> child process
       -> LLVM adapter     -> COFF/ELF -> admitted linker/runtime -> child process
```

Only `anvl-ssa::VerifiedProgram` plus an admitted, explicit target/runtime
descriptor may enter the shared lowering. Its output constructor is private;
adapters accept only `VerifiedLoweredProgram`, never unchecked IR. It is a
target-specific SSA-like CFG with integer-indexed functions, blocks, values,
storage objects, layouts and source/provenance tables. It is neither CLIF nor
LLVM IR. Each concrete instantiation is checked and accounted for before
sharing; lowering and verification are independent of backend selection.

The descriptor fixes pointer/source widths, endianness, scalar representations,
alignment, object format, private ABI version, runtime helper versions and
CPU requirements. Initially qualify Windows x86-64 COFF and Linux x86-64 ELF
separately. Interpreting a 32-bit descriptor does not qualify native 32-bit
execution. No backend may derive source `usize` from its compiler host.

Keep the existing SHA-256 semantic identities unchanged. Lowered indices are
local handles, not replacements for source/semantic/SSA identities. Retain the
binding from each lowered operation, check, call and storage fact to its
original subject. Use raw digests and compact shared tables. Production may
release earlier graph/SSA storage once the verified lowered program owns what
it needs; differential tests retain both inputs for comparison.

## What the shared form fixes

**Layout.** Resolve concrete record, tuple, enum, array, Box, text and scalar
representations once for the admitted target. Store size, alignment, field
offsets, padding, element stride/count, tags, valid discriminants and any niche
mapping explicitly. Compute sizes and offsets with checked arithmetic. Start
with explicit enum tags where no niche representation has been established;
never assume that equal sizes imply interchangeable layouts. A niche is an
explicit layout fact, not a backend optimization opportunity.

Represent memory operations by an admitted storage object, byte offset/stride,
width, alignment and access facts. Lower aggregate construction/projection,
copy, move, drop and access scopes to these operations and explicit helper
calls. Required arithmetic, bounds and validity guards precede the operation
they protect. An adapter cannot independently choose record order, enum tags,
niches, signedness, cleanup or ownership policy.

**G1 keys and G5 sharing.** For each generic definition and concrete argument
tuple, derive the per-function layout key from Decision 0050 G1: each argument's
size/alignment, niche and enum facts, calling-convention class, and identities
of the copy/move/drop routines that the body actually uses. Include the target
and private layout/ABI version in the enclosing sharing domain; compare full
key fields after any digest lookup. Do not insert nominal type names into the
key merely to defeat required sharing.

Copies of the same definition with equal keys use one lowered code body in
both modes. Preserve a concrete-instance table and distinct forwarding thunks
for every instance. A thunk supplies its instance context: source/panic owner,
concrete result/observation descriptors, and concrete callee/context bindings
where the shared body needs them. Keep that metadata separate from layout
identity, so sharing cannot change a panic subject or a nominal result's
display. Each context binding has a verified common wire signature. This is
static read-only compiler metadata, not a new language allocation/effect or
permission to dispatch arbitrary host code.

Normalize and verify the copies' lowered operation/control-flow shapes before
coalescing. Equal keys with incompatible shapes are a compiler defect to
report and reduce, not permission to silently stop sharing or merge unequal
meaning. The current checker rejects arithmetic on an unconstrained type
parameter (generics/31); this design does not add generic specialization or
type-dependent source operations. Such an extension would need its own design.

Never count a shared body instead of its concrete instances: retain G3's
8,192 per-definition limit, cycle checks, counts, diagnostics, warnings and
program backstop before sharing or later lazy generation. Copies remain
excluded from declaration limits. Keep thunk identity even when two instances
share a body; backends/linkers cannot fold those entry identities in a way
that changes function-value behavior. The later LLVM pipeline explicitly
enables MergeFunctions for bodies, retaining the thunks required by G5.

**Private calling convention.** Fix a versioned logical wire signature in the
shared form, selected by layout and parameter mode, for direct calls, indirect
calls, thunks, returns and runtime helpers. For the initial x86-64 version:

- Erase unit value slots while retaining their source ordinals in metadata.
- Pass integer scalars through 64 bits as canonical raw-bit integer lanes and
  f32/f64 through floating lanes. Narrow integer lanes have explicitly defined
  extension/masking; sign interpretation remains an operation, not ambient
  platform-C promotion. Char/bool validity is explicit.
- Pass aggregates and 128-bit integers by aligned address initially, including
  all medium/large values. Decision 0050's 24-byte experiment boundary is not
  silently made a universal ABI constant. This conservative small-aggregate
  policy is a proposed tradeoff that the owner should review.
- `read` and `inout` use bounded, nonescaping storage references with their
  access obligations; `take` transfers ownership. A Copy by-value argument
  cannot become an alias to mutable caller storage. `inout` state publication
  and copyback follow Core SSA's ordinals and commit points exactly.
- A hidden instance-context argument carries the metadata described above.
  A caller-provided outcome area represents the ordinary result, current
  `inout` values and, for a fallible call, the success/panic tag and full panic
  information. The shared call descriptor fixes its layout and address passing.
  The caller checks the tag before reading a success-only result and follows
  an explicit normal or panic edge. No uninitialized success value may be read
  on failure. Infallible signatures omit the panic variant, by the shared
  effect/signature decision, not an adapter's guess.

Both adapters map the same explicit wire signature to the admitted platform
calling convention; they may not make separate aggregate/sret decisions. This
is not C FFI or a stable cross-version ABI. Object linking rejects incompatible
private ABI/runtime versions. The outcome-area policy favors correspondence
with existing SSA over speculative call optimization; its cost, especially
recursive scalar calls, is an early implementation measurement requirement.

**Checks and panics.** Expand language operations into explicit arithmetic,
comparison, branch, memory and helper-call paths. In particular, lower checked
overflow, division by zero and signed MIN/-1, invalid shift counts, bounds,
fallible allocation, conversion ranges/rounding/NaN/inf and contracts before
either adapter runs. Keep only primitive operation contracts with fully
defined input domains; no adapter may rely on a hardware trap or LLVM poison
to implement a language failure.

For example, a checked addition has a computed result and overflow predicate,
a normal successor, and a panic successor constructing the specified Overflow
information. A float-to-integer instruction is reached only after the shared
code establishes its rounding, finite-value and range premises. Wide arithmetic
and conversion helpers are selected in this pass and have pinned, specified
contracts common to both backends.

Preserve source evaluation order and complete `PanicInfo`, including kinds,
payloads/messages and subjects. AssertionFailed and Explicit stay distinct.
Requires/ensures retain their order and return-finalization boundary. A panic
edge publishes the same ordered `inout` state and prescribed cleanup as SSA;
it does not use C++/SEH exceptions to invent language unwinding. ResourceAbort
retains its separate abrupt/no-cleanup semantics. Host and allocation requests,
responses and effect prefixes remain explicit and ordered.

There is no global unchecked switch. Proven-safe constant operations follow
the checker/SSA rule of Decision 0051 C4. A failing constant in a function body
retains a runtime failure path. Backend optimizations may eliminate only checks
established unable to fail, preserving provenance for the release check report;
they cannot remove a check just because a source effect annotation is narrow.

## What each backend owns

Cranelift and LLVM still choose instructions, register allocation, spills,
stack-frame construction, scheduling, block placement, native optimizations,
machine relocations and target-specific unwind/debug encoding. They translate
the fixed layouts, wire signatures, runtime imports and explicit CFG rather
than rediscovering source meaning. Shared storage objects describe size,
alignment and lifetime, not a mandatory stack offset or register.

Keep native pointer/alignment/alias attributes conservative. LLVM `nsw`, `nuw`,
`exact`, `inbounds`, `nonnull`, `noundef`, `noalias`, fast-math and similar
promises require established premises. Cranelift trusted-memory flags need
the corresponding established facts too. Neither adapter may independently
add an allocation, host request, panic kind or contract omission. Backend
verification supplements the common verifier; it does not replace it.

## Verification and an independent interpreter

The shared verifier checks bounded sizes/counts; layout arithmetic, alignment,
tags/niches and legal offsets; CFG closure, dominance, exact types and edge
arguments; initialized storage and guarded success-only loads; access lifetimes,
move/drop rules and nonescape; direct/indirect/helper wire signatures; context
and thunk bindings; complete source-subject/check coverage; and ordered normal
and panic `inout` publication. Reject invalid IR before object generation.
Use deterministic traversal, errors and named resource limits. The verifier
does not get to waive a condition because an earlier pass normally creates it.

Implement a safe-Rust interpreter of this form, with its own iterative CFG,
call-stack and byte-storage machine. Pointers are allocation/storage identities
plus bounded offsets, never dereferenceable host addresses. Interpret tags,
strides, scalar bits, guarded operations, helper contracts and outcome areas
directly. It must not call the SSA/reference operation evaluators or translate
back to SSA. It may share immutable observation/value/provenance definitions
and an admitted deterministic host-response fixture, not evaluation logic.

For **every executable probe**, compare the complete lowered-form observation
with the SSA interpreter on the same admitted inputs and target: returned
values or full panic/resource outcome, ordered host/allocation interactions,
effect prefixes and entry `inout` outputs. Keep the existing reference/SSA
comparison too. For rejection probes, compare front-end acceptance and exact
diagnostics before any lowered program exists. Run all 19 expected.json
corpora, including twins and real programs. The 495 settled expectations stay
unchanged; run accepted provisional cases through the differential comparison
without treating their display notes as settled language authority.

Resource-incomplete runs are not semantic passes, even if both engines stop.
Keep implementation audit counters separate from semantic observations and
use the authoritative float/value equivalence; do not loosen comparisons to
accommodate a backend. Exercise both semantic pointer widths in interpretation
and both native target profiles where qualified. Also test 1/2/3/7/all-worker
determinism, all relevant budget boundaries and exact canonical transcripts.

Add negative verifier and directed-mutation controls: remove/invert a guard,
use the wrong signed operation or rounding boundary, corrupt a stride/tag,
read an uninitialized result, omit a used drop identity from a sharing key,
misbind a thunk's panic/callee context, reorder copyback/effects, and lose
an ensures exit. Each must be rejected or caught by an independently specified
observation, including valid-but-wrong outputs. Structural verification alone
is not proof that lowering preserves all source semantics.

## G4 and the LLVM transition

All modes share eager source checking, generic-cycle/count admission, verified
SSA, layout/ABI selection and explicit semantic lowering. Optimization level,
cache hits, sharing and lazy code generation cannot change source admission or
its diagnostics. Backend/tool/SDK failures remain distinct infrastructure
failures and never become invented language errors or silent interpreter
fallback. Changing the optimization flag cannot disable a check or contract.

CI compares affected tests in Cranelift `none` and `speed`, with Cranelift's
verifier on, and the same lowered-program/SSA/reference observations. Once LLVM
is migrated, include its release configuration and run the entire corpus on
the nightly comparison required by G4. Gate changes on exact observations,
not just exit codes/checksums. Record unsupported or incomplete cells as gaps.

If accepted, amend only Decision 0044's **direct route**: native production
lowering becomes verified Core SSA -> verified shared lowered form -> LLVM
or Cranelift. Keep LLVM as the release optimizer, its conservative assumptions,
explicit target/SDK/runtime closure, process/authority boundary, provenance,
replay and safety obligations. Do not rewrite the frozen Decision 0044 proposal,
closeout evidence or experiment history. The Wasm delivery route is unchanged.

Implement the common form and its interpreter/verifier first. Cranelift consumes
it next. The existing bounded LLVM emitter remains an experimental legacy path
until the separately authorized migration after the cache work: move its layout,
calls, checks and panic expansion into the common pass, then make it consume
only `VerifiedLoweredProgram`. Keep differential overlap during migration and
remove duplicate semantic lowering after coverage passes. Do not present its
current scalar frontier as a full-language release mode or claim complete G4
qualification while native comparison cells remain unsupported. Default dev
adoption also retains Decision 0053's separate seven-constraint safety gate.

## Cost, risks and implementation exit

Planning estimate for one engineer, not a delivery commitment: **14–24 working
days** for the shared form through its own gate: target/layout/key/ABI contracts
3–5; lowering and explicit check/call/storage paths 4–7; verifier and independent
interpreter 4–7; differential, mutation, budget and performance coverage 3–5.
This excludes Cranelift integration/qualification, runtime/SDK acquisition,
cache work, LLVM migration and PDB work. Later LLVM migration is roughly a
further 3–6 days for its existing frontier, with full-language expansion and
target qualification estimated only after the common form is implemented.

Use one linear traversal plus interned layouts/keys, compact buffers and
per-definition work. Measure lowering and verification separately, along with
peak live memory. An initial engineering budget is **15 ms combined at 1,000
benchmark functions**, linear growth to 10,000 and the existing under-300-MB
10,000-function front-end goal; these are proposed targets, not measured
results. Avoid retaining full SSA and lowered arenas together in production
after verification. Preserve the 10.5 scaling gate and deterministic budgets.

The Windows E6 spike at
`C:\Users\Wilson\dev\anvl-basics\backend\exp\E6-windows\README.md` measured
Cranelift speed at 100.649 ms (1 thread) / 27.459 ms (22 threads), COFF write
at 5.654 ms after the parallel compile, and rust-lld link at 51.316 ms, medians
of seven. Adding a 160-ms front end gives a rough 244-ms sum of separate
medians against the owner's 317-ms whole-build target. E6 does **not** measure
this lowering, its verifier, line tables, the proposed calling convention or
full panic/ownership/host observations. Its scalar panic path exits the process.
It cannot establish the expected call/return overhead or the safety gate.

The main risks to pressure-test before sign-off are the outcome-area and
small-aggregate ABI cost; sound G1/G5 sharing with concrete panic/callee context
and distinct function identities; byte-layout/niche and float/wide-conversion
correctness; preserving partial `inout`/effect observations on failure; common
bugs shared by all consumers; extra peak memory; and the period before full
LLVM coverage. The verifier, independent interpreter, mutation controls and
early ABI microbenchmarks address different parts of these risks; none is a
compiler-correctness theorem. A failed budget or semantic comparison calls for
a measured revision and another owner decision where the contract changes,
not weakened expectations or a second semantic implementation in an adapter.

The shared-lowering implementation exit is: every existing probe accounted for,
complete executable observations equal to SSA/reference, intended mutations
detected, verifier/budget/worker determinism passing, workspace tests green,
495/495 settled scores unchanged, identities/transcripts unchanged, and reported
stage/memory/scaling measurements. Native code qualification is a later exit.

**STOP:** this file is proposed for Claude's pressure test and Wilson's sign-off.
No shared-lowering, layout-sharing, backend, cache or LLVM-migration
implementation is authorized by this draft. Each subsequent phase still needs
the separate go-ahead specified by the owner.
