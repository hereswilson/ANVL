# Decision 0033: Self-describing compiler service

- Status: accepted
- Date: 2026-08-20
- Owner: hereswilson
- Milestone: M1E-002

## Decision

ANVL uses a strict, transport-neutral, self-describing compiler-service kernel.
M1E-002 implements a bounded local LSP 3.18 JSON-RPC facade over standard input
and output. A final MCP facade remains deferred until M1E-003 exposes useful
agent operations and a real host can be tested.

Every semantic operation binds the exact protocol profile, authority context,
document snapshot, declared limits, completeness policy, and method
availability. Sessions, adapters, caches, editor capabilities, source metadata,
tool descriptions, model output, ranking, and confidence grant no semantic or
mutation authority.

Standard LSP `initialize` carries the one native ANVL initialization operation.
`anvl/initialize` reserves that native operation for a future direct facade; it
is not a second LSP handshake. Protocol 0.3.2 is authoritative, and stale guide
references to 0.3.1 are corrected without a silent compatibility alias.

M1E-002 enables initialization, document synchronization, parsing, analysis,
diagnostics, and cost queries. It publishes closed schemas for all eleven
registry methods and for immutable transaction and capability-lineage records,
but slicing, explanation, hole completion, patch validation, and patch
application return `method_unavailable` until M1E-003.

Incomplete syntax, typed holes, and sealed recovery are analysis-only and
explicitly approximate. They cannot build, run, validate or apply a patch,
satisfy an obligation, or grant a capability.

A future change has four immutable content-linked stages: proposal, complete
validation receipt, independent approval grant, and application receipt.
Checked capability requirements and deltas remain distinct from independently
issued grants. Grants may only intersect or attenuate and are rechecked at use.

The implementation uses safe standard-library framing and lifecycle code plus
locked `serde` and `serde_json` for strict typed JSON. It adds no LSP framework,
async runtime, HTTP or OAuth stack, Protobuf, code generation, unsafe code,
network listener, telemetry, credential store, ambient file traversal, or
arbitrary command execution.

Invalid document notifications cannot receive JSON-RPC errors, so they
quarantine only the affected document until an exact full resynchronization.
Recovery may discard reconstructible state but cannot invent source, semantic
truth, permission, approval, capability, or a transaction stage.

## Evidence

The frozen comparison covers 22 hard constraints, 64 cases, 36 linked
mutations, five integrated designs, 50 sources, 35 contrary findings, and an
independently written 4,320-state authority model. The selected layered kernel
scored 243, compared with 209 for stateful ANVL JSON-RPC and 184 for gRPC, and
remained first when any one scoring axis was removed or wire cost was doubled.

The ten-message structural proxy measured 3,908 framed bytes for explicit
snapshot requests versus 2,292 for the hidden-session design, a 70.51 percent
increase on deliberately small requests. This is a real explicitness cost, not
a production performance result.

## Consequences

ANVL pays additional schema, adapter, and request-byte cost to obtain replayable
authority, exact stale-state rejection, transport independence, multi-client
safety, and a testable separation between suggestions and permission. Compact
content-qualified descriptors and non-authoritative caches may reduce repeated
bytes without hiding authority.

M1E-002 supplies editor interoperability and bounded read-only compiler service
behavior. It does not authorize workspace mutation, patch validation or
application, automatic approval, package/build/deploy execution, remote
listeners, MCP conformance, live incomplete execution, formal-proof or security
certification claims, production-stability claims, real-user benefit claims, or
performance-superiority claims.

## Migration and rollback

Disable the service binary and restore the bootstrap registry while retaining
compiler-internal APIs and M1E-001 diagnostics. No source or compiled artifact
format depends on the service. Published schema versions are never silently
redefined; withdraw and replace a flawed version explicitly.

## Reopen triggers

Reopen this decision if an adversary can import session or transport metadata
as authority; stale, incomplete, self-approved, revoked, or widened state can
become applicable; explicit envelopes dominate representative end-to-end cost
after compression and response bytes are included; strict typed JSON cannot
meet the locked/offline and hostile-input boundary; a maintained LSP subset
library proves smaller and safer; a real deployment demonstrates a need for a
larger transport; incomplete-program work requires safe dynamic semantics; or
M1E-003 shows the transaction and grant families duplicate rather than simplify
authority.
