# M2-005 restricted host proposal

Status: repository-owner decision required. This is a pre-authority design and
feasibility record, not an implemented host or production-isolation claim.

## Proposed Decision 0042

Adopt an experimental `anvl-restricted-host/0.1` contract built around one
**capability-sealed fresh worker per invocation**. The host executes only bytes
already admitted under Decision 0040's restricted Core target. It does not
reinterpret ANVL semantics, accept a general Wasm or WASI application, or make
artifact metadata into permission.

Keep Wasmtime 48.0.1 as the primary engine. Add Wasmi 1.1.0 as an independently
implemented interpreter with default features disabled, eager translation,
explicit Core-1 feature settings, deterministic fuel, bounded stacks and store
resources, ordered collections, and `extra-checks`. Retain pinned V8 as a third
differential consumer and SpaceWasm as an experimental compatibility oracle;
neither counts as the required second host engine.

The first host-capable restricted profile is new and separately versioned. It
does not change `anvl-m2-profile/0.1` or `core0-wasm-no-capabilities`. Its only
capability is the already approved test interface `anvl:test/trace@0.1.0`, and
its only Core import is module `anvl:test/trace@0.1.0`, name `echo`, type
`(i32) -> i32`, with both sides required to be canonical `u8` values. There is
no WASI, guest memory, table, start function, environment, clock, random,
filesystem, network, process, thread, dynamic-linking, or ambient host service.
Source host-call syntax remains deferred; the accepted semantic-graph/SSA host
fixtures remain honestly labeled.

## Three independent gates

Execution requires all three layers, in order:

1. **Admission:** independently recompute artifact bindings, validate the exact
   Core bytes/features/types/structure, and require the declared import closure.
2. **Authority and engine:** validate an independently issued capability grant
   against its exact subject, audience, resource, action, scope, policy, time
   window, lineage, generation, and current revocation state. Configure the
   selected engine's features, fuel, stacks, instances, memory, and tables
   explicitly. Engine defaults never widen the profile.
3. **Operating-system supervisor:** create one worker with its resource and
   authority isolation active before it receives any guest bytes. Send the
   admitted module, request, and current grant over bounded inherited pipes;
   pass no artifact path and clear the environment. The parent retains the
   deadline, cancellation, revocation, output-limit, and kill authority.

If any required checker, engine configuration, or platform mechanism is
unavailable, execution fails closed. There is no weaker fallback mode under
this profile.

## Platform containment

On Windows, create the worker directly with one `STARTUPINFOEX` attribute list:
a no-capability AppContainer security context, an inherited-handle allowlist,
and `PROC_THREAD_ATTRIBUTE_JOB_LIST`. Configure the Job before process creation
with active-process limit 1, no breakaway, process/job committed-memory caps, a
one-core-equivalent hard CPU-rate cap, accounting, and kill-on-close. The
supervisor's deadline remains an independent termination path. Do not use the
newer experimental `CreateProcessInSandbox` 0.1 API as stable ANVL authority.

On Ubuntu, create the worker inside a systemd user transient cgroup with memory
and swap ceilings, one-core CPU quota, task ceiling, accounting, and a setup
lifetime, and inside a fixed bubblewrap policy with new user, mount, PID, IPC,
UTS, and network namespaces, no-new-privileges, cleared environment, read-only
system runtime mounts, an exact read-only worker executable, private `/proc`,
`/dev`, and tmpfs, and no user or repository tree. The module enters only over
the inherited pipe. Landlock remains a future version-aware extra layer, not a
silent compatibility dependency.

These mechanisms defend against different problems: Wasm/import checks confine
the guest interface, engine limits bound guest constructs, Jobs/cgroups bound
the whole worker, and AppContainer/namespaces reduce the damage from an engine
or host-adapter defect. M2-005 still does not claim proof against every kernel,
microarchitectural, runtime, or configuration vulnerability.

## Revocation, cancellation, and effect ordering

The supervisor gives every control message an invocation identity and monotone
sequence. The worker has a one-way lifecycle:

```text
created -> ready -> running -> completed
                         \-> revoked | cancelled | deadline | failed
```

Revocation and cancellation are monotone; no message can restore running state.
Every host call performs complete mediation immediately before committing its
effect. A barrier-controlled test defines the revocation linearization point as
the worker's atomic transition to `revoked`. An effect committed before that
transition remains in the ordered host-owned prefix; no effect may begin after
it. The supervisor also terminates the worker so guest computation cannot
continue without permission. Cancellation uses the same monotone control path
but remains a distinct failure class. A wall deadline is selected only by the
supervisor's monotonic timer, not by guest time.

There is no automatic retry. A language panic, guest trap, engine failure,
revocation, cancellation, deadline, resource exhaustion, worker crash, or
protocol fault never rolls back, hides, duplicates, or replays a completed host
effect. A missing final reply is not proof that no effect occurred.

## Initial experimental limits

The first profile keeps the already approved semantic-module ceilings and adds
whole-host limits:

| Resource | Maximum |
| --- | ---: |
| admitted Core module | 1 MiB |
| defined functions | 256 |
| total locals | 4,096 |
| operators per function | 100,000 |
| control depth / operand stack | 64 / 4,096 |
| guest memories / tables / instances | 0 / 0 / 1 |
| engine fuel | 1,000,000 engine units |
| host requests / logical host trace | 128 / 16 KiB |
| setup deadline / running deadline | 5,000 ms / 1,000 ms |
| whole-worker committed memory | 256 MiB |
| worker CPU rate | one logical-core equivalent |
| active worker processes / child processes | 1 / 0 |
| worker protocol input / combined output | 2 MiB / 64 KiB |

Fuel units are engine-specific operational counters, not portable ANVL
semantics. Both engines must complete the supported corpus within the ceiling
and fail closed on unbounded work; exact fuel consumption need not match. The
256 MiB process limit is intentionally much larger than the zero-memory guest
profile because it includes runtime and compiler state. It is an experimental
ceiling, not a measured optimum or proof that every valid 1 MiB module can be
compiled cheaply.

Before completion, record cold setup/invocation distributions and whole-process
memory for both engines on both platforms. If a valid maximum-profile artifact
cannot run or normal baselines consume more than half the process ceiling, stop
and return with measurements instead of silently raising authority. A later
representative throughput gate may justify worker pooling, but pooling must
first prove clean reset, no grant/cache leakage, and identical failure behavior.

## Failure contract

Exactly one terminal host result uses one of these classes:

- `success`: a complete validated ANVL observation;
- `language_panic`: a complete validated ANVL `PanicInfo` observation;
- `capability_denied`: execution never began because no exact current grant
  authorized the import;
- `capability_revoked`: a previously valid grant was monotonically revoked;
- `cancelled`: the trusted caller cancelled the invocation;
- `deadline_exceeded`: the supervisor's running deadline elapsed;
- `fuel_exhausted`: the selected engine exhausted its deterministic work cap;
- `guest_trap`: a validated guest executed a non-language Wasm trap;
- `resource_exhausted`: a declared guest, host, process-memory, CPU, trace, or
  protocol resource rejected or terminated execution;
- `worker_crash`: the engine process exited or was killed without a more
  specific supervisor-owned cause;
- `protocol_violation`: worker framing, identities, ordering, or final record
  were malformed, duplicated, stale, unknown, or oversized.

Admission and configuration failures occur before this execution result and do
not imply that a worker ran. Unknown classes reject; they are never normalized
to `guest_trap`, `language_panic`, or `success`. The trusted supervisor records
the committed host-effect prefix independently from the guest and binds it to
the result even when no trusted worker final record exists.

## Why this choice and what it costs

Fresh workers cost startup and compilation time compared with in-process calls
or pooling. That cost buys a simple reset boundary: runtime state, stacks,
memory, cached grants, and poisoned instances disappear after every invocation.
This is inspired by supervisor and self-stabilization principles but is not a
formal self-stabilization proof.

Two engines and minimal Wasmtime compilation dependencies increase build time,
binary size, SBOM size, and advisory work. Wasmi's `extra-checks` can cost up to
20 percent execution time, and an interpreter can be much slower than JIT code.
That is acceptable for the secondary safety/differential role. Wazero remains a
strong zero-CGO portability candidate, and WAMR remains an embedded candidate;
neither is rejected forever.

AppContainer and bubblewrap/cgroup adapters add platform code and deployment
requirements. Jobs alone would not deny filesystem/network authority on an
engine escape, while namespaces alone would not bound total memory. Requiring
both layers is more work but matches the threat model. The fail-closed tradeoff
means this exact profile will not execute on a host missing them; another
explicitly weaker profile would require a later owner decision.

Deterministic fuel adds runtime overhead, while the independent wall timer may
end at different instruction points. Only complete language observations and
ordered effects are semantic; cancellation/deadline/fuel outcomes are explicit
operational failures. Exact no-WASI/no-memory scope makes the first host much
less convenient, but sharply limits authority while the contract is proven.

## Required implementation evidence

Implementation must begin with fail-first tests and must include exact-grant and
revocation mutations, barrier-controlled mid-run revocation, cancellation at
multiple phases, infinite work, traps, memory/output/process exhaustion, worker
crash and malformed protocol cases, missing-containment fail-closed cases, and
filesystem/network/environment/process escape probes. It must compare complete
supported observations and host-effect prefixes with the primary interpreter,
SSA interpreter, independent Python model, Wasmtime, and Wasmi; keep V8 as a
third consumer; run on Windows and native Ubuntu/WSL; minimize every mismatch;
and refresh schemas, specification graph, checksums, SBOM, task/evidence records,
status, focused gates, and aggregate gates.

The exact Wasmtime and Wasmi features and full dependency closure must be locked
and advisory-checked. Approval authorizes local dependency retrieval and the
creation/removal of a no-capability test AppContainer profile needed to test the
contract. It does not authorize a commit, push, public release, service, broad
WASI, user files, network, credentials, spending, or permanent external state.

## Claim limits and reopen triggers

Passing M2-005 would establish a bounded local restricted-host implementation
on Windows and Ubuntu/WSL x86_64 with two engines. It would not establish a
second physical host or ISA, full-language coverage, representative production
performance, hard real time, side-channel resistance, formal sandbox proof,
safety/flight qualification, certification, or public-release readiness.
M2-006 and RELEASE-001 remain required for stronger claims.

Reopen before adding any capability, WASI, memory, table, async operation,
reentry, worker reuse, remote transport, broader isolation tier, limit increase,
engine version, or failure-class reinterpretation. Reopen immediately if an
escape, authority race, effect loss/duplication, unexplained cross-engine
mismatch, uncontained process, current advisory, or valid-profile inability is
found.

## Approval requested

Approve proposed Decision 0042 exactly as above, or reject it with the boundary
that should change. Approval authorizes M2-005's experimental schemas,
dependencies, workers, local containment tests, and implementation; it does not
pre-approve completion or any excluded claim.
