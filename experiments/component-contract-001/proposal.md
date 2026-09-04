# Proposed Decision 0041: bounded typed Component projection

Status: **repository-owner approval required**. This packet is not an accepted
decision or an implemented M2-004 backend. It remains outside `spec/decisions`
so preparing it does not change generated semantic authority. Decision 0040
and all existing `/0.1` restricted artifacts remain unchanged.

## Recommendation and approval scope

Approve a separately versioned, experimental synchronous Component projection
over the same verified-SSA-to-Core-Wasm semantic emitter. Start with `u8`/`bool`,
checked arithmetic, bounded direct calls and primitive `inout`; unsupported
types, effects, payloads and access forms must fail explicitly. This is a
delivery contract, not a stable native ABI or a redefinition of ANVL.

1. **Typed outcomes and updates.** Export typed parameters and an observation
   containing `result<value, panic-info>` plus updated `inout` values in declared
   parameter order. Both normal and ANVL-panic exits carry updates. Panic info
   preserves the complete definition digest, node-owner digest, structural
   ordinal and supported payload. The first payloads are overflow and division
   by zero; other payloads must reject until deliberately supported, never be
   dropped or relabeled. Fixed digests can use four explicitly little-endian
   `u64` words rather than allocating strings or lists.
2. **Access remains ANVL's.** Copying primitive values at this synchronous wire
   boundary does not permit aliases, turn `read` into a generic snapshot, or
   make affine values copyable. Checked ANVL bindings must reserve access for
   the whole call and apply all returned updates before propagating an ANVL
   panic. Foreign consumers see an explicit value/result API, not a promise
   that WIT itself enforces ANVL access rules. No re-entry, retained access,
   async calls, resource handles or raw pointers in this first projection.
3. **Separate bounded profile.** Add new Component target/profile/envelope
   schemas and adapter version `0.1`, without broadening or reinterpreting the
   old restricted schemas. The initial ceilings are 1 MiB complete Component,
   256 total defined Core functions, 4,096 locals per function, 100,000 operators
   per function, control depth 64 and operand stack 4,096. Charge all embedded
   modules and adapter scaffolding together: at most two fixed 64 KiB linear
   memory pages, no guest memory growth, at most four instantiated Core modules,
   no tables, resource handles, threads, GC, SIMD or async features. The existing
   one-million-fuel and 1,000 ms execution ceilings remain maxima, not speed
   claims. Exact actual counts must be recorded, and admission must reject if
   required enforcement is unavailable. A smaller measured implementation may
   use less; raising these ceilings requires another owner decision.
4. **Only a test capability.** Permit one explicitly granted, synchronous
   `anvl:test/trace@0.1.0` interface with `echo(u8) -> u8`: it records the ordered
   request/response in bounded host-owned test storage and returns the input.
   At most 128 calls and 16 KiB of logical trace storage per invocation, charged
   separately from guest memory. Declare its existing `io` effect; require an
   independent host grant before linking. Missing/unknown/revoked grants fail
   closed. No filesystem, network, environment, clock, random, process or
   ambient WASI authority. This is not a new general source intrinsic or a
   production I/O API. Other M2-005 services require their own approval.
5. **Exact version and identity binding.** Use the existing wasm-tools 1.258.0
   and Wasmtime 48.0.1 compatibility baseline, recording full binary hashes and
   the tested synchronous Canonical ABI subset. `WASI = none`; do not advertise
   the whole evolving Component specification as supported. Bind exact ANVL
   interface, semantic Core bytes, WIT, adapter bytes/configuration, Component
   bytes, producer/dependency pins, imports/capabilities/limits, provenance and
   rollback lineage. Generate deterministic collision-checked WIT names without
   making those names the ANVL semantic identity. An adapter may change its
   layout/version without silently changing old artifacts.

The tool-generated initializer fixup needs special scrutiny: permit only
exactly validated, bound initialization scaffolding with no observable host
effect, under the same admission/resource checks. Do not allow arbitrary start
functions merely because the encoder generated one. The semantic Core module
retains its independent strict validator; the Component and its scaffolding
need their own explicit validator/profile, not a global relaxation.

Runtime traps, malformed ABI values, cancellation, resource exhaustion and
host failure are not ANVL panics. They must not manufacture an ordinary result
or imply that prior host effects were rolled back. Native engine allocations,
JIT/compiler memory, process isolation and host resource enforcement are not
bounded just by the two-page guest limit; M2-005 must enforce and test its
separate concrete host contract.

## Why this choice

The [research record](research.json) compares four alternatives under the
[preregistered constraints](preregistration.json):

| Approach | Benefit | Main tradeoff / disposition |
| --- | --- | --- |
| Value plus engine trap | Small boundary | Loses typed panic/update information; reject for language panics. |
| Packed integer plus sidecar | Reuses the compact current private encoding | Requires ANVL-specific decoding; retain internally, not as the public Component contract. |
| Typed outcome plus updates | Ordinary typed consumers can inspect results without parsing a custom error protocol | Requires bounded adapter memory and explicit copyback; recommended. |
| Mutable resource handles | Can support long-lived objects later | Adds lifetime/disposal/access/revocation machinery; defer, not proven inferior. |

Swift's value-result precedent is useful but not ANVL authority. Historical
RPC/IDL lessons reinforce explicit results and failure domains, not hidden
state or automatic retries. The project-specific improvement is to derive a
replaceable, hash-bound typed observation adapter from the existing semantic
pipeline, preserving independently checked semantics and separate host grants.
This is not a claim of a newly invented calling convention or universal best.

## What was actually tested

The disposable WIT/Core fixture passes six cases on pinned Wasmtime on Windows
and native Ubuntu/WSL: a normal result, two full structured panics with updated
state, and three engine failures for a bad pointer, bad discriminant and
`unreachable`. Both rebuilds produce the same 2,220-byte Component. It declares
one fixed 64 KiB page; its record occupies 88 bytes. These are artifact/layout
measurements, not measured native memory usage or application performance.

The fixture was test-first: the same checker initially rejected `ok(0)` with
state `0`, then passed after the intended wire representation was written.
The [results](results.json) bind the source, tool and output hashes. This is
handwritten adapter feasibility, **not** generated ANVL code, host execution,
inout semantic equivalence, another engine, another ISA or independent hardware.
The supplemental host-shape inspection only verified generated import/start
scaffolding and was performed after the preregistered cases.

## Implementation gates after approval

1. Freeze generated schemas/WIT/profile and test rejection before implementation:
   stale bindings, unknown imports/features, invalid identities/layouts, missing
   maxima, excessive nested resources and wrong adapter versions.
2. Extend the existing emitter for bounded direct scalar calls and inout outputs
   on both exits, preserving its old no-capability mode. Extend checked-source
   elaboration for the already accepted mutable/inout syntax; require a genuine
   checked-source call/update/panic example. Do not substitute hand-authored IR
   for source coverage.
3. Add actual verified-SSA `HostCall` lowering and the granted native test host;
   use existing semantic-graph fixtures for host effects without inventing new
   source syntax. Report that source-host integration remains unsupported.
   Require non-empty distinct ordered calls, short-circuit/panic prefixes,
   mutation-before-panic and nested-call copyback tests against primary, SSA
   and independent Python observations.
4. Generate the actual typed Component around the shared semantic module and
   compare complete observations in the pinned native host on Windows and
   Ubuntu/WSL. Include repeated calls, malformed/discriminant/range/pointer
   inputs, wrong-code and capability mutations, resource boundaries,
   deterministic builds and measured time/memory distributions. Fail and retain
   a minimized regression on any mismatch.
5. Update live input bindings, supply-chain records, task/evidence and aggregate
   checks. Only then complete M2-004 and continue to M2-005's restricted host,
   enforced cancellation/revocation/containment and independent second engine.

Approval authorizes that bounded implementation, not its completion. It does
not authorize broader WASI, native ABI freeze, public release, certification,
paid services or M2-006 physical-host/ISA claims. RELEASE-001 remains required.
No commit or push is included in this approval request.

## Rollback and reopening

Remove or replace the Component adapter while retaining old artifacts, the
shared Core emitter, checked-source/reference/SSA paths and every regression.
Reject unavailable adapter versions rather than guessing compatibility. Reopen
before supporting affine/aggregate/string/list types, async/reentrant calls,
real I/O or resources; when measurements exceed these ceilings; or when a
single shared lowering cannot preserve full observations. Do not solve those
problems by silently expanding this contract.
