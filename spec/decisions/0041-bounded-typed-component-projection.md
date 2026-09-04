# Decision 0041: bounded typed Component projection

- Status: accepted
- Date: 2026-09-03
- Owner: hereswilson
- Milestone: M2-004

## Decision and exact contract

Adopt the experimental synchronous typed Component projection described in
`experiments/component-contract-001/proposal.md`, SHA-256
`deac5724d83b711cd08546bad84f92318524f0f40f0b04b97597594299254865`.
The proposal is frozen with its original pre-approval heading; the separate
owner-review record binds its exact bytes to this acceptance.

Keep one verified-SSA-to-Core-Wasm semantic emitter. The Component adapter is
separately versioned and replaceable, not the definition of ANVL semantics or
a stable native ABI. Existing restricted `/0.1` schemas and artifacts retain
their meaning and their zero-memory/no-capability restrictions.

The first typed boundary supports `u8`/`bool`, checked arithmetic, bounded direct
calls and primitive `inout`. Both normal and ANVL-panic exits carry updated
values in parameter order; supported panic information retains the definition,
node owner, ordinal and payload. Overflow and division by zero are the first
payloads. Unsupported forms reject explicitly. ANVL access checking and whole-
call exclusivity are unchanged; foreign callers receive explicit value/results,
not an implicit guarantee that WIT enforces ANVL ownership.

New Component metadata binds exact semantic Core bytes, ANVL interface, WIT,
adapter, producer and dependencies, accepted features, capabilities, limits,
provenance and rollback lineage. Use the tested synchronous overlap of the
pinned wasm-tools 1.258.0 and Wasmtime 48.0.1 baseline; WASI remains absent.
Admission checks all nested scaffolding, including narrowly validated,
effect-free initializer fixups; it does not globally permit start functions.

The approved maxima are 1 MiB complete Component, 256 total defined Core
functions, 4,096 locals and 100,000 operators per function, control depth 64,
operand stack 4,096, two fixed 64 KiB guest-memory pages, four instantiated Core
modules, one million fuel and 1,000 ms. Tables, guest memory growth, handles,
threads, GC, SIMD, async and reentrant calls are excluded. These are experimental
ceilings, not measured optimal settings or bounds on total native process memory.

The only new capability is an independently granted, synchronous in-memory
test interface `anvl:test/trace@0.1.0`, `echo(u8) -> u8`, with the existing `io`
effect. Bound it to 128 requests and 16 KiB logical trace storage per invocation.
Unknown, missing or revoked grants reject. This neither defines a new source
intrinsic nor grants filesystem, network, environment, clock, random, process,
ambient WASI or production I/O authority.

## Evidence and tradeoffs

The frozen research compares raw traps, the existing packed private result,
typed outcomes with updates, and mutable resource handles. Typed outcomes retain
inspectable information at the cost of adapter code and bounded memory. Resource
handles are deferred, not proven inferior. Exact pins aid reproducibility but
require explicit upgrades; synchronous scalar scope postpones richer interop.

The six-case test-first handwritten fixture passes on Windows and native
Ubuntu/WSL Wasmtime, produces identical 2,220-byte Components, and declares one
fixed 64 KiB memory page. It verifies wire feasibility, not actual ANVL lowering,
source `inout`, native host effects, another engine, representative performance,
total process containment or full-language equivalence. The initial budgets
are conservative implementation limits, not an optimized benchmark result.

## Required implementation and stopping rules

Approval authorizes M2-004 implementation and its fail-first schema, emitter,
adapter, source elaboration and host tests. It does not complete the milestone.
Require genuine checked-source mutable/inout programs, actual SSA host calls,
non-empty ordered events, mutation-before-panic and nested copyback, and full
supported observations compared with the primary, SSA and independent models.
Retain malformed-input, wrong-code, capability, resource, determinism,
Windows/Ubuntu and aggregate freshness gates. Reuse the semantic emitter;
duplicating language lowering or dropping an observation blocks completion.

Runtime traps, cancellation, resource exhaustion, invalid ABI values and host
failures remain distinct from ANVL panics. They cannot imply rollback of prior
effects. M2-005 must supply and verify its concrete host containment contract
and independently implemented second engine; this approval is not that evidence.

Reopen before raising limits or adding affine/aggregate/string/list types,
resources, async/reentrant calls or real I/O, or if measurements/equivalence
invalidate the chosen boundary. Roll back the adapter independently, preserve
old artifacts and mismatch regressions, and reject unavailable versions instead
of guessing compatibility. Native ABI freeze, M2-006 hardware/ISA evidence,
release, certification, spending, commits and pushes are not authorized here.
RELEASE-001's genuine independent review remains required before public release.

Repository owner `hereswilson` approved on 2026-09-03 with "Ok I approve", in
response to the explicit Decision 0041 research/tradeoff review and proposal.
