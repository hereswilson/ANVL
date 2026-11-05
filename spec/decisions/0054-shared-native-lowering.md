# Decision 0054: One verified, interpretable native lowering

- Status: accepted; implementation awaits the separate go-ahead
- Proposed: 2026-10-20
- Accepted: 2026-10-21
- Owner: Wilson (hereswilson)
- Scope: compiler-private native lowering; no stable ABI or new host authority

Owner sign-off: Wilson's coding-agent message headed "Owner decisions on
proposed Decision 0054, 2026-10-21, after Claude's pressure test" accepts D1–D3
and directs the revisions below. It explicitly approves the LIFE-003 as-if
interpretation and the amendment to Decision 0050 G5. Review inputs are
`A-redteam.md` (§8), `B-audit.md`, `E7-README.md` and `E7.tgz` at
`C:\Users\Wilson\dev\anvl-basics\review\0054\`. Owner choices supersede
review recommendations where they differ. Claude checks this accepted revision
against the owner's list before implementation; acceptance is not that go-ahead.

Wilson approved the direction in B4 on 2026-10-18: Core SSA is lowered once
into a form fixing layout, the generic calling convention, and every check
and panic path, and both native backends start from that form. He explicitly
required this decision file before implementation and a STOP for sign-off.
[Decision 0053](0053-cranelift-dev-backend.md) records the separately accepted
backend, optimization, process, debug and sequencing choices.

## Boundary and target descriptor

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
separately. ISA features come from the descriptor: **x86-64-v2 per Decision
0051 C3**, never host detection for cached or shared objects. No backend may
derive source `usize` from its compiler host. There is no v1 32-bit
interpretation requirement; adding one requires a defined target descriptor.

Keep the existing SHA-256 semantic identities unchanged. Lowered indices are
local handles, not replacements for source/semantic/SSA identities. Retain the
binding from each lowered operation, check, call and storage fact to its
original subject. Use raw digests and compact shared tables. Production may
release earlier graph/SSA storage once the verified lowered program owns what
it needs; differential tests retain both inputs for comparison.

## What the shared form fixes

**Layout.** Resolve concrete record, tuple, enum, array, Box, text and scalar
representations once for the admitted target. Store size, alignment, field
offsets, padding, element stride/count, tags and valid discriminants explicitly.
Compute sizes and offsets with checked arithmetic. v1 uses explicit enum tags;
niches are deferred. Never assume equal sizes imply interchangeable layouts.
Any future niche mapping must be an explicit shared layout fact.

Represent memory operations by an admitted storage object, byte offset/stride,
width, alignment and access facts. Lower aggregate construction/projection,
copy, move, drop and access scopes to these operations and explicit helper
calls. Required arithmetic, bounds and validity guards precede the operation
they protect. An adapter cannot independently choose record order, enum tags,
niches, signedness, cleanup or ownership policy.

The v1 representation table fixes private implementation facts on the admitted
64-bit targets; it does not introduce source operations:

| Value or operation | v1 representation and contract |
| --- | --- |
| Scalars | Exact-width bits; unit has no lane, bool/char validity is explicit. u128/i128 use low/high u64 limbs, including at calls, without relying on a backend-native i128 ABI. |
| Records and tuples | Declaration-order fields and explicit offsets/alignment. Aggregates whose address is never taken stay scalar SSA components. Padding is not read as a value. |
| Text | Three target words: data pointer, UTF-8 byte length, static/heap storage kind. Static literals allocate nothing and are never freed. Heap text owns its byte storage and frees it once on normal drop. Clone/concat preserve the specified logical allocation requests and failures. |
| `Box<T>` | One owning pointer to aligned T storage. A zero-size T still makes the prescribed logical Box request and owns a tracked storage identity; its physical pointer may be an aligned non-null sentinel with no physical free. Move transfers ownership; normal drop drops T then releases its logical storage once. Recursive enums recurse through Box, not infinite inline layouts. |
| Function values | One code-entry pointer with a verified signature. v1 points at the concrete body; later sharing uses a context-supplying entry where needed. Function values remain non-comparable. |
| Enums, Option and Result | Explicit u32 declaration-ordinal tag and aligned active payload; inactive memory bytes cannot be read. Inactive wire payload lanes are zero-filled without loading inactive storage. Niches are deferred. `Option<u64>` and `Result<u32,u32>` use a tag lane plus payload lane. |
| Arrays of affine elements | Fixed count/stride, completed-element tracking during construction, and no affine copies. Moves transfer ownership; normal cleanup drops live initialized elements in the prescribed order with a bounded drop loop. |
| Structural equality | OP-003 declaration/index order, stopping at the first unequal component; no hidden allocation or user dispatch. Text compares bytes; aggregates read only active fields/elements. Box/function values remain non-comparable. |
| Pattern unpacking | Test tags before payload access and project by the recorded layout. Bindings copy, borrow or move as verified SSA prescribes, retaining partial-move/drop obligations and arm/guard order. |

Each primitive has **one pinned contract** for input domains, scalar bits,
storage/ownership, effects, checks and failures. An adapter may implement it
inline or with a pinned helper under that same contract. The descriptor must
resolve alignment, zero-size and ABI facts before emitting an object;
unresolved facts fail admission.

**G1 keys and G5 sharing — D3, accepted 2026-10-21.** For each generic definition
and concrete argument tuple, derive the per-function layout key from Decision
0050 G1: each argument's size/alignment, niche and enum facts,
calling-convention class, and identities
of the copy/move/drop routines that the body actually uses. Include the target
and private layout/ABI version in the enclosing sharing domain; compare full
key fields after any digest lookup. Do not insert nominal type names into the
key merely to defeat required sharing.

v1 computes and records G1 keys and emits **one body per concrete instance,
with PanicInfo constants baked in**. Its explicit-tag layouts record no niche.
This amends Decision 0050 G5's "from the start": body sharing is a separate
step, required **before Cranelift becomes the default dev backend**. When it lands:

- Only shared bodies whose panic sites or callees depend on the instance take
  **one hidden pointer to a static instance record**; other bodies take none.
  It supplies exact panic subjects and dependent callee/context bindings under
  verified common signatures. This is read-only metadata, not an allocation
  effect or host authority.
- Function values point to an instance's **context-supplying entry** where
  needed. Thunks are justified by per-instance PanicInfo subjects (ERR-004),
  not G5's conditional function-identity rule. Entries with identical behavior
  may be folded: function values are not comparable (guide §8.1,
  line 1182; LEAN-007; settled fn_values/35).
- Normalize and check operation/control-flow shapes before coalescing. A key
  or shape conflict **falls back to no sharing**, with an internal diagnostic
  that fails CI. Never silently merge unequal meaning. LLVM release still
  enables MergeFunctions explicitly under this context/entry contract.

Retain **G2's** growing-instantiation-cycle checks and **G3's** 8,192
per-definition cap, counts, diagnostics, warnings and program backstop before
sharing or lazy generation. Copies remain excluded from declaration limits.
Arithmetic on unconstrained type parameters remains rejected (generics/31);
this decision adds no specialization or type-dependent source operations.

**Private calling convention — D2, accepted 2026-10-21.** Fix a versioned logical
wire signature in the shared form, selected by layout and parameter mode, for
direct calls, indirect calls, thunks, returns and runtime helpers. For the
initial x86-64 version:

- Erase unit value slots while retaining their source ordinals in metadata.
- Pass integer scalars through 64 bits as canonical raw-bit integer lanes and
  f32/f64 through floating lanes. Narrow unsigned integers are zero-extended
  to 64 bits, signed integers sign-extended; receiving operations retain the
  exact source width with explicit masks/truncations. These are wire rules,
  not platform-C promotion or implicit source conversion (TYP-002). Char/bool
  validity is explicit.
- Values of **at most two scalar lanes** pass and return in registers:
  `Option<u64>`, `(u32,u32)`, `Result<u32,u32>`, and the two-limb u128/i128
  signature above. Aggregates whose address is never taken stay scalar SSA
  values in the shared form, because Cranelift has no stack-slot promotion.
- Values of **24 bytes and up go by address** (0050 G1). For other values under
  24 bytes that do not fit two lanes, v1 uses aligned addresses. Before LLVM
  migration, measure this remaining classification on bench kernels and
  record the choice as a descriptor fact, never an adapter heuristic.
- `take` transfers ownership. `read` retains its bounded, nonescaping access
  obligation even when Copy values travel in registers. A Copy by-value
  argument cannot become a mutable alias of caller storage.
- `inout` is an exclusive storage reference with **write-through semantics**
  (ACC-002, ACC-004). There is no copy-in or copy-out. Stores occur exactly at
  SSA assignment points. Never build a new value in place in inout-reachable
  storage across a panicking operation: evaluate the RHS successfully, then
  drop the old value and store (EXP-002). SSA commit points affect only
  incomplete-run reporting, not completed semantics (DYN-006).

Both adapters map the same explicit wire signature to the admitted platform
calling convention; they may not make separate aggregate/sret decisions. This
is not C FFI or a stable cross-version ABI. Object linking rejects incompatible
private ABI/runtime versions. Projected and indexed inout references obey the
same bounds, exclusivity and assignment order; an unsupported case remains a
reported coverage gap.

**Panic transfer — D1, accepted 2026-10-21.** Core-0 panics are non-returning
calls to the pinned runtime helper `panic(site, payload, text?)`. It records
the panic, flushes host output and the observation channel, and exits without
running drops. **Calls have no panic edge or post-call status check; there is
no memory outcome area.** Results use registers or an sret address according
to the wire signature. Checks still branch explicitly to non-returning panic
blocks. Native unwind tables support platform tooling, not language unwinding.

**LIFE-003 clarification.** The owner explicitly accepts this as-if reading
at the native Core-0 process boundary: ERR-004 forbids catching; LIFE-003 drops
cannot fail or invoke user destructors; OWN-001 affine ownership covers memory;
and deallocation is not observable under DYN-003, DYN-007 and ALC-004. After an
uncatchable panic, skipped drops only free memory that nothing can observe.
Native entries take only `read` scalars. Abstract drop order, normal-exit
cleanup and interpreter/embedding obligations outside this boundary remain.

Reopen D1, moving to a **versioned value-plus-status register return with drops
on panic edges**, before admitting any of: catchable panics, user destructors,
in-process test isolation, deallocation transcripts, or native entry `inout`
parameters. Do not extend the terminating convention to such a case silently.

Basis: E7's five call-heavy kernels on a Linux 2-vCPU Xeon VM, Cranelift 0.135.5
`speed`, measured the outcome area at **1.335× geomean** of V0 terminate and
register status at **1.066×** (five processes, median of best-of-15 interleaved
runs). Its clang 18 `-O2` recursive fib cross-check measured the outcome area at
**1.525×**. The red-team benchmark supports the same direction. These are
placement-sensitive microbenchmarks, not Windows laptop/full ANVL qualification.

**Checks and panics.** Expand language operations into explicit arithmetic,
comparison, branch, memory and helper-call paths. In particular, lower checked
overflow, division by zero and signed MIN/-1 (INT-001, INT-002), invalid shifts,
bounds, fallible allocation, conversion ranges/rounding/NaN/inf and contracts
before either adapter runs. Keep only primitive operation contracts with fully
defined input domains; no adapter may rely on a hardware trap or LLVM poison
to implement a language failure.

For example, a checked addition has a computed result and overflow predicate,
a normal successor, and a panic successor constructing the specified Overflow
information. A float-to-integer instruction is reached only after the shared
code establishes its rounding, finite-value and range premises. Wide arithmetic
and conversion primitives have pinned contracts common to both backends,
whether implemented inline or by a helper. Checked logical-size overflow
returns CapacityOverflow before any allocator request (ALC-002).

Every f32/f64 arithmetic result is canonicalized to the positive canonical
quiet NaN (**FLT-003**), unless the shared pass proves it non-NaN:
`0x7fc00000` for f32, `0x7ff8000000000000` for f64. Input/stored bits otherwise
retain their specified meaning. No adapter relies on hardware default NaN,
constant folding or an adapter-only flag. `round_from` uses ties away from
zero (0051 C3); Cranelift `nearest` uses ties to even and is not its direct
implementation.

Preserve source evaluation order and complete `PanicInfo`, including kinds,
payloads, explicit text and exact subjects (ERR-004). AssertionFailed and
Explicit stay distinct. Requires/ensures retain their order and
return-finalization boundary. A panic does not copy back `inout`: current
entry storage is the abstract `inout`
output at panic. The lowered interpreter reports it from virtual storage for
SSA comparison; this does not admit native entry `inout`. ResourceAbort
retains its separate no-guaranteed-unwinding semantics (ALC-001). Host and
allocation requests/responses and effect prefixes remain explicit. They are
two separately ordered lists, not a new semantic total order across the lists
(DYN-003, DYN-007, ALC-004).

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

## Native execution contract

This accepted contract governs the Cranelift execution step. Implement it in
that step and qualify it before default adoption; it does not describe an
already working runtime. Generated code always runs in its own child process
(0053 B3).

**Admission and authority.** Entries accept the CLI's typed `read`-only scalar
parameters, with exact target-width/range/validity checks. No native entry
`inout`, borrowed host pointers or ambient authority are admitted. The parent
admits the verified artifact, target/SDK/runtime versions, entry, inputs,
capability grants and resource bounds before starting it. Native host calls
use the pinned mediation layer, checking capability/action/scope and validating
each request as in `anvl-host`; declarations alone grant nothing. Object/runtime
import admission and OS containment enforce this boundary. The channel itself
is not a sandbox; the safety gate must establish enforcement on each platform.

**Observation transport.** Use a bounded framed child-to-parent channel separate
from stdout/stderr. Pin `anvl-native-observation/1` in the descriptor: a
little-endian header carries payload length, protocol version, record kind and
ordinal; the version fixes payload schemas and descriptor bounds. Record host
and allocator request/response events plus exactly one terminal outcome.
Corresponding parent-to-child response frames support mediation and replay.
Reject malformed, oversized, missing, extra, reordered or mismatched records;
never recover a semantic result by parsing printed text or an exit code.

A compile-time site table binds compact IDs to exact definition/node subjects,
payload contracts and provenance. Bind that table to the verified artifact in
the parent, which reconstructs semantic digests. Native panic records need only
a site ID, payload tag/data and explicit UTF-8 text. Symbols and formatted
backtraces never determine PanicInfo identity.

**Outcomes and failure.** Encode Return with its concrete type and canonical
value, Panic with a site and exactly one ERR-004 payload (text only for
Explicit), or ResourceAbort::OutOfMemory (ALC-001). DYN-007 value encoding
includes exact float bits and nominal subjects via tables, never host
addresses. Native entry `inout` outputs are empty. Crashes, stack overflow,
malformed/truncated channels, SDK/runtime failures and inconsistent process
exits are **infrastructure failures**, not invented PanicInfo or ResourceAbort.
Differential interpreter budget exhaustion is incomplete EvaluationLimit
(DYN-006), never a semantic pass.

**Replay.** Differential tests use exact host-response and allocation
transcripts (DYN-006, ALC-004), binding operation, fallibility, logical extent,
ordinal and response. Replay controls fallible success/failure independently
of the real allocator; scripted success still requires actual storage, whose
unavailability is infrastructure failure. CapacityOverflow consumes no
allocator entry. Infallible scripted failure gives ResourceAbort, not panic.
Missing/extra/mismatched transcripts are invalid input. Native and both
interpreters receive the same admitted fixtures; ambient allocator outcomes
cannot select a differential result.

**Helpers.** Pin the runtime artifact and `anvl-native-runtime/1` helper ABI
in the descriptor: symbols/signatures, primitive contracts, effects, failures
and versions. The logical panic helper above is non-returning and uses bounded,
prearranged reporting storage. It records the panic, flushes already-produced
host output and the observation channel, and exits. It performs **no further
ANVL host or allocation effect**, invokes no ANVL callback and runs no drops.
Flushing existing output is not a new host request. Reporting failure is
infrastructure failure. Allocation/free, text, wide arithmetic/conversion,
host mediation and outcome helpers each have one pinned contract and native
conformance tests. Incompatible helper, wire ABI, protocol, site-table or
runtime versions fail admission/linking.

### Ordinary-run recording level — proposed, 2026-10-23

Wilson's 2026-10-23 step-2 go-ahead requires the full recording level above
first, and requests this proposal and a measurement of both levels. This
paragraph is **not accepted**. Until separate owner approval, every native
CLI run and differential test uses full event records and response/replay
frames; there is no ordinary-run CLI switch.

Propose an ordinary level that reports buffered host output and exactly one
terminal outcome, without allocation/host event transcripts or replay.
Preserve the same entry/artifact/SDK admission, capability/action/scope checks,
resource bounds, primitive contracts and panic flushing. Necessary host
mediation still receives parent responses; suppressing a transcript never
grants authority or permits an unchecked local host operation. Ordinary
allocation uses the admitted real-resource policy, preserving fallible and
infallible failure contracts. Differential and test runs retain full recording
and exact replay. Reject incompatible recording/protocol versions explicitly.

Measure both levels on the same laptop, targets and inputs, including
allocation-heavy and host-call workloads, compile/object/link costs and
whole-process and kernel runtime. Report which mediation still requires IPC.
Benchmark-only experiments may exercise the proposal; they do not enable it
for ordinary `anvl run`. Submit the measured amendment for owner approval.

### Allocation-only recording measurement � proposal evidence, 2026-10-23

The step-2 test-only `ordinary_recording_spike` compares the same verified
Box/unbox loop and generated object with the full runtime and a local-request
fixture. These are medians of seven warm samples on the Ultra 9 185H laptop,
Windows and Ubuntu/WSL, with x86-64-v2 and sufficient resources. Each loop
allocates and unboxes one Box per iteration, then returns the checked sum.
Times are milliseconds; child wall time includes admission and containment.

| OS | Allocations | Full kernel | Local kernel | Full child wall | Local child wall |
| --- | ---: | ---: | ---: | ---: | ---: |
| Windows | 1,000 | 53.113 | 0.083 | 123.720 | 69.254 |
| Windows | 10,000 | 483.579 | 0.415 | 554.275 | 69.356 |
| Ubuntu/WSL | 1,000 | 36.635 | 0.029 | 39.349 | 2.725 |
| Ubuntu/WSL | 10,000 | 374.190 | 0.258 | 376.952 | 3.002 |

Both fixtures retain the same entry/SDK admission, OS boundary, allocation
bounds and normal-exit live-object check. The local fixture replaces only the
request round trip with successful local receipts; it exercises neither
resource failure nor replay. The generated object is unchanged, so a recording
level requires no new code-generation or object-writing work. These timings
isolate execution; the separate step-2 whole-build measurements include link.

This is **not approval or a complete ordinary-level implementation**. There is
no admitted native host-call surface in the current CLI subset, so no positive
host-call workload was measured. Capability denial stays unchanged; required
host mediation must still cross the parent boundary. Host workloads and real
allocation-failure behavior remain to be measured before accepting this
amendment. No CLI flag selects the fixture; every production native run keeps
full records and response/replay frames.

### Allocation recording amendment - accepted, 2026-10-25

Owner sign-off: Wilson's coding-agent message headed "Owner decisions,
2026-10-25" approves the allocation part of the ordinary-run proposal above.
Ordinary `anvl run --native` uses local allocation receipts under the admitted
real-resource policy, with the same admission, containment, bounds and
fallible/infallible failure contracts. Differential and test runs retain full
recording and exact replay.

This acceptance supersedes the proposal-only status above **for allocation
recording only**. Host-call mediation remains as specified until native host
calls exist and are measured. It does not approve the sufficient-resource
fixture as an implementation of real allocation failure, nor does it admit
new host authority. Interpreters remain the default under Decision 0053.

## Verification and an independent interpreter

The shared verifier checks bounded sizes/counts; layout arithmetic, alignment,
tags and legal offsets; CFG closure, dominance, exact types and edge
arguments; initialized storage and guarded loads; access lifetimes,
move/drop rules and nonescape; direct/indirect/helper wire signatures; context
bindings when sharing lands; complete source-subject/check coverage; and
write-through assignment order. **Discarded SSA panic paths may contain only
Drop, EndAccess, copies and pure operations**: no host/allocator operation or
other observable work may be discarded. Check the D1 terminal helper's effect
contract. Reject invalid IR before object generation.
Use deterministic traversal, errors and named resource limits. The verifier
does not get to waive a condition because an earlier pass normally creates it.

Implement a safe-Rust interpreter of this form, with its own iterative CFG,
call-stack and byte-storage machine. Pointers are allocation/storage identities
plus bounded offsets, never dereferenceable host addresses. Interpret tags,
strides, scalar bits, guarded operations and primitive/helper contracts
directly. It must not call the SSA/reference operation evaluators or translate
back to SSA. It may share immutable observation/value/provenance definitions
and an admitted deterministic host-response fixture, not evaluation logic.

Add an independent **memory-safety oracle** that rejects use after free,
double free, uninitialized reads, out-of-bounds access and leaks at normal
exit. Track initialized bytes, live storage and ownership separately from
semantic observations. D1 panic/ALC-001 ResourceAbort do not require leak-free
exit. On normal return, transfer the result to the outcome encoder and release
its owned storage after encoding before checking for leaks; static storage
is not a leak. Drops are not observations, and the SSA interpreter treats them as
no-ops; observation equality alone cannot catch a missing or duplicate free.

For **every executable probe**, compare the complete lowered-form observation
with the SSA interpreter on the same admitted inputs and target: returned
values or full panic/resource outcome, ordered host/allocation interactions,
effect prefixes and entry `inout` outputs. Keep the existing reference/SSA
comparison too. For rejection probes, compare front-end acceptance and exact
diagnostics before any lowered program exists. Run all 19 expected.json
corpora, including twins and real programs. The 495 settled expectations stay
unchanged; run accepted provisional cases (64 provisional cases in total)
through the differential comparison without treating their display notes as
settled language authority. Model SSA entry `inout` in virtual storage; do not
admit native entry `inout` just to fill a native comparison cell without
reopening D1. Unsupported native cells remain explicit gaps.

Resource-incomplete runs are not semantic passes, even if both engines stop.
Keep implementation audit counters separate from semantic observations and
use the authoritative float/value equivalence; do not loosen comparisons to
accommodate a backend. Exercise the admitted 64-bit descriptors and both native
target profiles where qualified. Also test 1/2/3/7/all-worker
determinism, all relevant budget boundaries and exact canonical transcripts.

Add conformance checks that observation equality alone cannot replace:

- Adapter tests per primitive, against the lowered interpreter: exhaustive
  8/16-bit input domains (including operand combinations, split into bounded
  runs), wider-integer boundary sets, and float specials, signed zero,
  subnormals, NaN payloads and rounding boundaries.
- Runtime-helper conformance against those same contracts, including failure,
  replay, flushing and capability denial.
- An ABI signature-shape generator covering mixed integer/float lanes,
  ScalarPair, wide limbs, unit erasure, register exhaustion/stack arguments,
  nested aggregates, aligned indirect values, inout and indirect calls on both
  targets. Check Windows shadow space, sret and unwind metadata.
- An LLVM attribute-justification checker: each semantic promise must cite a
  verified lowered fact; reject unsupported attributes rather than trusting
  the emitter.
- Negative verifier and directed-mutation controls: remove/invert a guard;
  corrupt signedness, stride/tag or rounding boundaries; read uninitialized
  storage; **omit or duplicate a drop; omit narrow-integer extension at a call;
  omit NaN canonicalization; implement round_from with ties to even; issue an
  allocator request before CapacityOverflow; perform a host or allocation
  effect at panic exit**; reorder effects; lose an ensures check; or insert an
  unjustified LLVM attribute. When sharing lands, also omit a used drop
  identity from a key or misbind a context. Each must fail verification, an
  independently specified observation, or the memory-safety oracle, including
  valid-but-wrong outputs. Drop mutations cannot be credited as detected by
  a comparison that ignores drops.

Structural verification alone is not proof of source-semantic preservation.

The shared-form exit covers its verifier, interpreter, memory oracle and
lowering mutations. Adapter/helper/ABI conformance and related mutations gate
each adapter/runtime when introduced; the LLVM attribute checker gates LLVM
migration. Their harnesses can be prepared earlier, but an unavailable backend
is a coverage gap, not a conformance pass. The default-adoption safety gate
requires the applicable native checks as well as G5 sharing.

## G4 and the LLVM transition

All modes share eager source checking, generic-cycle/count admission, verified
SSA, layout/ABI selection and explicit semantic lowering. Optimization level,
cache hits, sharing and lazy code generation cannot change source admission or
its diagnostics. Backend/tool/SDK failures remain distinct infrastructure
failures and never become invented language errors or silent interpreter
fallback. Changing the optimization flag cannot disable a check or contract.
G4 also forbids changes to results, panic kinds, effects, failing checks and
checked contracts; only its stack-depth, memory-use and timing exceptions
remain. Native execution is opt-in until 0053's seven-constraint safety gate
passes; the interpreters remain the default.

CI compares affected tests in Cranelift `none` and `speed`, with Cranelift's
verifier on, and the same lowered-program/SSA/reference observations. Once LLVM
is migrated, include its release configuration and run the entire corpus on
the nightly comparison required by G4. Gate changes on exact observations,
not just exit codes/checksums. Record unsupported or incomplete cells as gaps.
Retain independent Wasm comparisons within its supported frontier. This
specifies validation; GitHub Actions remains disabled at the owner's direction.

This amends [Decision 0044](0044-reversible-direct-llvm-native-baseline.md) and
its adopted proposal contract in three respects:

1. Replace the direct Core-SSA-to-LLVM route with verified Core SSA -> verified
   shared native form -> LLVM or Cranelift. The earlier rationale of avoiding
   an extra conversion layer no longer selects the architecture.
2. Move **M3-003's private call/panic/copyback/layout contract and production
   semantic lowering** into the shared form. D1 replaces panic propagation
   and D2 replaces copyback with write-through; LLVM must consume these choices
   rather than retain its old outcome-area convention.
3. Move **layout derivation** from the selected backend into the shared form.
   Retain backend consistency checks, such as LLVM DataLayout agreement,
   rejecting discrepancies rather than silently choosing another layout.

Keep LLVM as release optimizer, with conservative attributes, explicit
target/SDK/runtime closure, process/authority boundary, provenance, replay and
safety obligations. Do not rewrite the frozen proposal, closeout or experiments.
**Wasm keeps its own semantic lowering** from verified SSA. Reopen that choice
when Wasm goes beyond scalars; bounded existing private aggregates do not imply
full aggregate entry transport or consumption of this form.

Implement the common form and its interpreter/verifier first. Cranelift consumes
it next. The existing bounded LLVM emitter remains an experimental legacy path
until the separately authorized migration after the cache work: move its layout,
calls, checks and panic expansion into the common pass, then make it consume
only `VerifiedLoweredProgram`. Keep differential overlap during migration and
remove duplicate semantic lowering after coverage passes. Do not present its
current scalar frontier as a full-language release mode or claim complete G4
qualification while native comparison cells remain unsupported. Default dev
adoption also retains Decision 0053's separate seven-constraint safety gate.
G5 body sharing is a separate prerequisite to default adoption, not part of
shared-lowering v1.

## Cost, risks and implementation exit

Re-baselined estimate after removing outcome propagation, copyback and v1
sharing, and adding the representation, execution and oracle contracts:
**16–26 engineer working days**, not a delivery commitment. Allow 3–4 for
target/layout/key/ABI contracts; 3–5 for lowering; 6–10 for the verifier and
independent byte interpreter with memory oracle; and 4–7 for differential,
conformance, mutation, budget and performance coverage. By analogy with the
approximately 11,100 lines of SSA lowering/verifier/interpreter in B-audit §4,
budget roughly 8–10k implementation lines and 6–8k test lines, assuming about
600–1,000 reviewed lines per engineering day with coding assistance and no
major redesign. Size and velocity are unvalidated planning assumptions, not
evidence of progress. Re-estimate after the first complete representation
family. Cranelift integration/qualification, G5 sharing, runtime/SDK acquisition,
caches, LLVM migration and PDB work are excluded.

Use **per-definition passes, linear except bounded dataflow fixpoints**, with
interned layouts/keys and compact reused buffers. Measure lowering and
verification separately and together, with peak live memory. The initial
**15 ms combined lowering+verification budget** is a wall-time engineering
target on Wilson's Windows Intel Core Ultra 9 185H laptop (16 cores, 22 logical
processors), release compiler, **22 workers**, bench.py's 1,000-function input.
Also report **one-worker** wall time: 15 ms is not a single-worker gate or a
measured result. Under the 2026-10-23 amendment below it is a reported
engineering reference, not a component wall-time gate. Use seven samples
after warm-up; report the same single and
parallel measurements on a records/enums/generics workload. The shared pass
adds to Core SSA; it does not replace it.

Current baseline, measured 2026-10-21 at c24c8bc5 with the existing release CLI,
`ANVL_PROFILE_COMPILE=1`, exact `bench.py.generate("anvl", 1000, 500)` input,
one warm-up and seven alternating samples per worker count on that laptop:

| Existing stage / whole process | 1 worker median | 22 workers median |
| --- | ---: | ---: |
| Core SSA lower + link + verify (`SSA` timer) | 30.960 ms | 16.523 ms |
| Subsequent admission/re-verification | 3.007 ms | 2.760 ms |
| Whole-process `anvl check` | 248.328 ms | 162.992 ms |

Stage and process medians are separate, not additive measurements. B-audit's
11.45% of Callgrind instructions and approximately 19 ms laptop SSA estimate
were a useful prior reference, assuming uniform IPC and a cross-machine ratio;
they are not the direct stage measurement above. The new pass's 15 ms budget
is still unmeasured. Release earlier storage once the next stage owns its
inputs. The **under-300-MB figure was a reviewer target**, not an owner goal or
an established whole-build budget. Report per-stage and whole-build peaks.

**Scaling amendment — accepted 2026-10-23.** Owner sign-off: Wilson's
coding-agent message headed "Slices 2–6 verified independently at 72bbce56",
under "Owner decisions, 2026-10-23", item 2. This replaces the earlier
component wall-time scaling gate. The **10.5× 1k-to-10k wall-time gate applies
to the whole clean build**: checking, shared lowering, code generation,
object emission and linking. Report one-worker and all-worker medians.
Component stages are gated on **instruction-count linearity: ≤10.5× from
1k to 10k**, measured with Callgrind or an equivalent instruction counter.
Report their wall times without a component wall-time gate; memory-bound
wall-time excess is not evidence of superlinear instruction work. Fix inputs,
tool versions and worker counts within each comparison. Preserve deterministic
budgets. This does not replace the whole-build target of ≤ go-dev and c-dev.

The ABI performance gate is **≤1.10× geomean of E7 V0** on fib, loop2, optret,
pairarg and inout. Compare the implemented convention with V0 on the same
machine, compiler/settings and repetition/placement method. Run it for
Cranelift before adoption and LLVM at migration; report per-kernel results
and both native targets, not laptop milliseconds against historical VM times.

The Windows E6 spike at
`C:\Users\Wilson\dev\anvl-basics\backend\exp\E6-windows\README.md` measured
Cranelift speed at 100.649 ms (1 thread) / 27.459 ms (22 threads), COFF write
at 5.654 ms after the parallel compile, and rust-lld link at 51.316 ms, medians
of seven. The earlier approximately 160-ms front end was `anvl check` at
526508d5, 22 workers (161 ms; 244 ms with one worker), already including Core
SSA. The rough **244.4-ms sum assumes 22 threads** in both parallel stages and
combines separate runs, not an end-to-end measurement. With the same rounded
front end and one-thread Cranelift it is about 316.6 ms; with a one-worker
front end too it is about 400.6 ms, before the new pass and other unmeasured work.

The actual [dev clean-build target](../../examples/basics/PERFORMANCE-GOALS.md)
is **≤ go-dev and c-dev**. The 317 ms figure is the single laptop c-dev clean
build in [TOOLCHAINS.md](../../examples/basics/bench/TOOLCHAINS.md), not the
wording of an owner goal. E6 does not measure this lowering/verifier, line
tables or full panic/ownership/host observations. Neither that sum nor E7
qualifies the backend or proves call/return overhead in ordinary programs.

The remaining risks include layout and float/wide-operation correctness,
memory safety, adapter/helper drift, partial inout updates and effect/reporting
order, authority enforcement, shared bugs, extra peak memory, future G5
context binding and incomplete LLVM coverage. The verifier, independent
interpreter, mutation controls and ABI microbenchmarks address different
parts of these risks; none is a compiler-correctness theorem. A failed budget
or semantic comparison calls for a measured revision and another owner
decision where the contract changes,
not weakened expectations or a second semantic implementation in an adapter.

The shared-lowering implementation exit is: every existing probe accounted for,
complete executable observations equal to SSA/reference, the memory oracle and
intended mutations detected, verifier/budget/worker determinism passing,
workspace tests green,
495/495 settled scores unchanged, identities/transcripts unchanged, and reported
stage/memory/scaling measurements. Native code qualification is a later exit.

**STOP:** this accepted revision goes to Claude for checking against the
owner's 2026-10-21 list before implementation starts. No shared-lowering,
sharing, backend, cache or LLVM-migration implementation starts here. Each
subsequent phase still needs its separate owner go-ahead.
