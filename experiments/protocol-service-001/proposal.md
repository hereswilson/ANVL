# M1E-002 proposal: self-describing compiler service

## Decision requested

Approve a transport-neutral, self-describing ANVL compiler-service kernel as
Decision 0033, with a bounded LSP 3.18 stdio facade implemented in M1E-002 and
a final MCP 2026-07-28 facade deferred until M1E-003 has useful agent actions
and a real host can be tested.

Approval authorizes the exact protocol, incomplete-program, transaction,
capability, dependency, migration, TDD, and reopen boundaries below. It does
not authorize workspace patch application, remote service exposure, live
execution of incomplete programs, automatic approval, or an MCP server.

## Why this decision is needed

The bootstrap registry names eleven useful operations, but every payload is
still `deferred`. It cannot yet tell an implementation:

- which authority and schema family a request means;
- which exact document bytes an answer describes;
- whether a method is enabled, unavailable, or unknown;
- how LSP initialization and document notifications map to ANVL operations;
- how incomplete analysis differs from complete executable code;
- how proposals, validations, approvals, and applications remain separate; or
- why a capability requirement is not itself a grant.

Four authority conflicts also prevent a literal implementation. The guide
still says protocol 0.3.1 while current generated authority is 0.3.2; LSP
requires standard `initialize` before custom methods while the registry names
`anvl/initialize`; LSP document changes are notifications and cannot receive
errors; and M1E-003, not M1E-002, owns live transaction validation and apply.

Decision 0033 resolves those conflicts explicitly instead of allowing server
code or adapter convention to become accidental authority.

## Compared architectures

Five complete designs were tested against the same 22 hard constraints, 64
frozen cases, and 36 linked mutations:

1. **LSP custom methods as the canonical protocol.** Best direct editor fit,
   but editor positions, notifications, workspace edits, opaque extension data,
   and one-tool session assumptions cannot represent ANVL authority, snapshots,
   transactions, or actor grants exactly.
2. **Final MCP tools as the canonical protocol.** Best generic agent discovery,
   but final MCP is stateless and does not provide LSP document synchronization;
   tool descriptions and annotations are not compiler authority.
3. **gRPC/Protobuf plus an editor bridge.** Strong generated IDL, streaming, and
   binary efficiency, but adds HTTP/2, code generation, async runtime, generated
   clients, and a second editor bridge before ANVL has a remote requirement.
4. **A stateful ANVL JSON-RPC service plus adapters.** Small and workable, but
   hides authority in session state and duplicates lifecycle assumptions across
   LSP, reconnects, future agents, and multiple clients.
5. **A self-describing snapshot kernel with native facades.** Every checked
   operation names exact authority, snapshot, limits, and method availability.
   LSP retains its editor-native stateful lifecycle; future MCP retains its
   stateless per-request lifecycle. Session caches improve speed but authorize
   nothing.

The fifth design is recommended. It scores 243 against 209 for the conservative
stateful ANVL service and 184 for gRPC. It remains first when any one soft axis
is removed and when wire/state cost is weighted twice as heavily. LSP-only and
MCP-only fail hard requirements before weighted scoring can rescue them.

## Proposed service authority

### One strict native kernel

Publish versioned, closed ANVL service types independent of JSON-RPC, LSP, MCP,
HTTP, process handles, and editor state. Each authority-bearing request carries:

- one exact protocol/profile identity;
- the current specification graph, rules, diagnostic registry, schema set, and
  language-edition context or a content-qualified descriptor of that context;
- an exact document identity, nonnegative version, and content hash when the
  operation reads document state;
- an explicit requested scope, view, completeness policy, and positive limits;
- the exact method and its negotiated availability; and
- an optional non-authoritative correlation or cache handle.

The kernel resolves the context descriptor, rechecks every full hash and schema
version, validates the current snapshot, and then calls transport-neutral ANVL
compiler APIs. Unknown, missing, mismatched, stale, substituted, disabled, or
future values fail closed. Neither a JSON-RPC ID, LSP version alone, session ID,
editor capability, MCP metadata, URI, rank, model output, nor confidence grants
semantic or mutation authority.

Responses repeat the resolved context and snapshot descriptors, limits and work
used, completeness, method version, and typed result or typed failure. Public
wire JSON is an interchange encoding only. Existing domain-separated,
length-framed native transcripts remain the bytes used for ANVL identities.

### Protocol and schema version

The service pins protocol 0.3.2 because `spec/spec-graph.json`, generated rules,
schema constants, grammar, and `spec/protocol-methods.json` agree on 0.3.2.
Decision 0033 corrects the two stale 0.3.1 guide references. It does not add a
silent 0.3.1 alias. A client requesting 0.3.1 receives a supported-version
failure and can make an explicit compatibility choice later if one is ever
specified.

Protocol version, schema version, language edition, and transport version remain
separate fields. A compatible LSP or MCP transport cannot imply compatibility
with an ANVL schema or language edition.

## LSP 3.18 facade now

M1E-002 implements one local process over stdin/stdout using the final LSP 3.18
`Content-Length` framing and JSON-RPC 2.0 message model. The supported lifecycle
is standard `initialize`, `initialized`, requests and notifications while
active, `shutdown`, and `exit`. Requests before initialization, a second
initialization, requests after shutdown, and traffic after exit reject according
to the LSP lifecycle. JSON-RPC batch input is not supported in v1.

There is only one initialization operation internally:

- LSP sends ANVL negotiation data in `initializationOptions.anvl` and receives
  the resolved ANVL profile in `capabilities.experimental.anvl`;
- a future direct JSON-RPC facade may map `anvl/initialize` to the same native
  request and result types; and
- `anvl/initialize` is not a second handshake permitted before or after LSP
  `initialize`.

The facade advertises UTF-8 positions when the client supports them and may
negotiate UTF-16 for compatibility. ANVL byte offsets remain authoritative.
Every conversion is calculated against the exact synchronized content hash;
invalid code-unit boundaries, stale text, overflow, and invalid UTF-8 reject
rather than round or guess.

M1E-002 maps standard `textDocument/didOpen`, `didChange`, and `didClose` into
native document operations. Full open records exact UTF-8 bytes, version, and
content hash. Incremental change is accepted only against the expected base
version and content and produces a checked new version and hash. A malformed,
out-of-order, invalid-boundary, oversized, or substituted notification cannot
return a JSON-RPC error, so the affected document is quarantined. No semantic
request uses it until a valid full synchronization restores a known snapshot.

Only the local stdio process is authorized. It does not listen on TCP or HTTP,
resolve remote URIs, read files merely because a URI names them, traverse an
ambient workspace, access credentials, execute builds or packages, spawn
commands, emit telemetry, or perform network effects. Source arrives through
the synchronized document boundary.

### Framing, parsing, errors, and cancellation

Implement the small framing and lifecycle state machines with safe Rust and the
standard library. Framing requires one valid decimal `Content-Length`, bounded
headers, CRLF termination, a declared hard message cap, exact body consumption,
and no body read or allocation beyond the cap. Truncated, duplicated, malformed,
overflowing, or unsupported framing closes the stream safely.

Use locked `serde` and `serde_json` only for JSON encoding and strict typed
decoding. Decode directly into closed request types; do not first accept an
unconstrained `Value` as authority. Reject duplicate declared fields, unknown
fields, trailing data, non-integer IDs outside the supported range, invalid
Unicode, invalid numbers, excessive nesting, excessive arrays/maps/strings, and
oversized messages. Keep `unbounded_depth`, arbitrary precision, raw unchecked
values, preserve-order identity, and custom canonical-JSON identity disabled.
An ANVL nesting precheck is stricter than serde_json's built-in recursion cap.

Do not add `lsp-server`, `lsp-types`, `tower-lsp`, Tokio, an HTTP stack, OAuth,
Protobuf, or generated code for M1E-002. Define the final LSP 3.18 subset ANVL
actually supports and preserve unknown client capability data only where LSP
requires tolerant reading; it never crosses into native authority.

JSON-RPC parse, invalid-request, method-not-found, invalid-params, and internal
errors remain distinct from typed ANVL failures such as protocol mismatch,
method unavailable, stale snapshot, quarantined document, unsupported schema,
budget limit, cancellation, and incomplete analysis. Error messages are
data-minimized and never echo source, headers, credentials, paths, process
state, or full hostile input.

Cancellation stops avoidable work and returns the transport's cancellation
outcome. It does not select a timing-dependent partial result, roll back a
completed external mutation, or mean semantic incompleteness. Deterministic
caller budgets govern publishable partial analysis; wall-clock cancellation
does not become an ANVL authority fact.

## Method availability in M1E-002

Publish exact closed request and result schemas for all eleven registry methods,
plus shared context, snapshot, limits, completeness, error, transaction, and
capability types. Schema publication does not make a method executable.

The initial LSP facade enables:

- initialization and negotiated method discovery;
- open, exact-base change, full resynchronization, and close;
- parse and analyze over current synchronized snapshots; and
- bounded cost facts already supported by current compiler seams.

`anvl/slice`, `anvl/explain`, `anvl/hole/complete`,
`anvl/patch/validate`, and `anvl/patch/apply` have exact schemas but return a
typed `method_unavailable` result until M1E-003 passes its own owner-approved
fail-first TDD gate. Unknown methods remain JSON-RPC method-not-found. Clients
cannot infer availability from registry presence or schema discovery.

## Incomplete programs

Typed holes and recovered partial syntax are analysis inputs, not runtime
values. Parse and analyze may return a sealed partial view marked `approximate`
with recovery provenance, omitted scopes, unresolved obligations, and exact
limits. A caller must explicitly negotiate that view; otherwise incomplete
input returns diagnostics without pretending a complete semantic result.

No incomplete or approximate state may build, publish, deploy, execute, satisfy
a proof obligation, validate a patch, or grant a capability. M1E-003 may return
deterministically bounded hole candidates only after checking each candidate
against the exact expected type, effects, access, ownership, scope, obligations,
authority, and document state. Ranking or model confidence never upgrades a
candidate. Hazel-style live incomplete execution and capability-sealed hole
closures remain research alternatives, not v1 semantics.

## Public semantic-transaction shape

Publish four immutable, content-linked stage families:

1. `Proposal` states actor, exact bases, intent, typed operations, claimed
   impact, declared requirements, and validation request.
2. `ValidationReceipt` binds the exact proposal and complete isolated compiler
   and policy state, recomputes effects and transitive capability deltas, and
   records all obligations and checks without granting approval.
3. `ApprovalGrant` is independently issued for the exact validated content,
   actor, audience, scope, capability delta, policy, expiry, and generation. A
   proposer or validator cannot approve itself merely by filling a field.
4. `ApplicationReceipt` binds proposal, validation, approval, pre-mutation
   generation, declared rollback, atomic outcome, and final generation.

Stage identity binds typed native transcripts, not serialized JSON field order.
Stage records are append-only. A later stage references immutable prior IDs and
rechecks their content; it never edits an earlier record in place.

The first public payload kind is exact source edit: document identity, base
version and hash, sorted non-overlapping UTF-8 byte replacements, and original
range hashes. Other typed payload kinds receive their own versions rather than
expanding an unbounded universal object. Exact schemas are published in
M1E-002, but validation and application stay unavailable until M1E-003.

## Capability requirements and grants

Keep these concepts as different closed types:

- a `Requirement` is derived from checked source or a named lifecycle adapter;
- a `Delta` is the canonical transitive difference between current and proposed
  requirements;
- a `Grant` is independently issued authority for an exact subject, audience,
  resource, action, scope, policy, validity interval, and approval;
- a `Revocation` removes a named grant or lineage branch; and
- `Lineage` records attenuation and delegation without widening a parent.

Requirements compose by deterministic union. Grants compose only by
intersection and attenuation. At use time the service rechecks issuer authority,
subject, audience, resource, action, scope, policy, validity, revocation,
approval, and current generation. Unknown effects, adapters, issuers, policies,
resources, actions, or mappings fail closed. Source annotations, effect sets,
package metadata, OAuth scopes, editor trust, MCP descriptions, session handles,
and model output can describe requirements but cannot issue a grant.

M1E-002 read-only analysis and in-memory document synchronization require no
workspace-write grant because they cannot read or mutate the workspace. The
public grant schemas are forward authority for M1E-003; no broad ambient grant
is invented to make the first server convenient.

## Experiment evidence

The research record contains 50 sources: 29 external primary or official
sources, 15 research papers, and 35 explicit contrary findings. The sources
include final LSP 3.18, final MCP 2026-07-28, JSON-RPC and JSON standards, JSON
Schema, JSON Patch, gRPC/Protobuf, Cap'n Proto capabilities, typed-hole and
incomplete-program systems, semantic patches and edit transactions, Macaroons,
Capsicum, in-toto/SLSA/TUF, workspace trust, and agent-tool security.

The independent model exhaustively checks 4,320 combinations of lifecycle,
document state, program completeness, validation, approval, grant, and method
availability. Exactly one future state is applicable: current complete program,
complete validation, independent current approval, exact covering grant, and an
enabled apply method. M1E-002 permits zero application states. Zero stale,
incomplete, self-approved, revoked, or widened-grant states become applicable.

The wire experiment compares ten representative messages. The layered design
uses 3,908 framed bytes versus 2,292 for hidden-state ANVL JSON-RPC: a 70.51%
increase on deliberately tiny requests, while reducing hidden authority facts
from three to zero and repeating exact snapshot hashes. LSP-only hides five;
stateless MCP uses 7,329 proxy bytes. These are structural proxies, not production performance claims;
real diagnostics and semantic results are likely much larger than the request
envelopes. The result justifies descriptor compression and cache handles, not
hidden authority.

## Production plan after approval

1. Record Decision 0033 and correct only the stale protocol prose and generated
   registry/schema authority authorized by it.
2. Add one focused fail-first framing, initialization, sync, and stale-snapshot
   conformance test before production server code.
3. Implement a small safe-Rust service crate with standard-library framing and
   lifecycle plus locked `serde`/`serde_json`; record the dependency diff,
   licenses, advisories, offline lock behavior, feature closure, and why the
   manual JSON alternative was rejected.
4. Publish shared and per-method JSON Schema 2020-12 records, generated registry
   links, application errors, transaction stages, capability types, and adapter
   mappings. Validate schemas structurally and semantically.
5. Implement standard LSP initialize/shutdown/exit, exact document sync and
   quarantine, parse/analyze/cost dispatch, diagnostics projection, cancellation,
   output bounds, unavailable methods, and data-minimized errors.
6. Exercise every frozen case, kill all 36 mutations, fuzz or property-test
   framing and hostile JSON boundaries, test permutations and replay, and run
   LSP transcript conformance against the exact 3.18 pin.
7. Measure parser/framer CPU, allocations, maximum retained bytes, request and
   response sizes, repeated context, cold/warm dispatch, dependency count, binary
   size, and hostile-limit behavior without claiming broad superiority.
8. Reconcile task, evidence, guide, rules, schemas, registry, generated authority,
   conformance, decisions, frontiers, hashes, and status. Reproduce canonical
   transcripts on Windows and locked/offline Ubuntu/WSL before completion.

The same governing focused command must fail before implementation and pass
afterward. No production behavior is accepted only because the design model or
an adapter test passed.

## Costs, rollback, and reopen triggers

The selected design has more schemas and request bytes than a hidden session,
requires exact adapter mapping, and initially supports fewer LSP types than a
large library. Transaction and grant records are deliberately explicit even
while their live methods are unavailable. These costs buy replayable authority,
stale rejection, transport independence, future agent compatibility, and a
testable separation between suggestions and permission.

Rollback disables the service binary and restores the bootstrap registry while
leaving compiler-internal APIs and M1E-001 diagnostics intact. No source or
artifact format depends on the service. Published schema versions are never
silently redefined; a flawed version is withdrawn and replaced explicitly.

Reopen Decision 0033 if:

- a frozen or production adversary can import transport/session metadata as
  authority or make stale, incomplete, self-approved, revoked, or widened state
  applicable;
- the explicit envelope dominates representative end-to-end cost after
  descriptor compression and result bytes are included;
- strict JSON parsing cannot be implemented with the approved small dependency
  boundary, locked/offline reproduction, and declared limits;
- a maintained LSP subset library proves smaller and safer under measured
  maintenance, dependency, and conformance cost;
- an actual remote or high-throughput deployment demonstrates that HTTP, MCP,
  gRPC, binary encoding, streaming, or cryptographic actor identity is needed;
- representative incomplete-program work requires safe dynamic semantics rather
  than analysis-only holes;
- M1E-003 shows the four stages or capability lineage duplicate rather than
  simplify validation and application; or
- final MCP, LSP, JSON, Rust dependency, or relevant security guidance changes
  materially.

## Authority-bounded stabilization addendum

The production design also adopts the non-scoring contract in
`stabilization-addendum.json`. Operational and quarantined states are both
legitimate: a restart, stale or inconsistent derived cache, invalid document
update, cancellation, or interrupted response must converge through a stated
finite operation bound to exact-snapshot service or typed quarantine. A valid
full replacement is the only recovery from document-version quarantine.

Recovery may discard and recompute session or cache state, but it cannot invent
source, initialization pins, semantic facts, capability, approval, or any
transaction stage. It uses the ordinary validators, has no autonomous retry
loop, and stays scoped to the affected request, document, or clean process
restart. Production tests must cover convergence, closure, restart replay,
idempotence, cross-document isolation, cascade bounds, and mutations that try
to create authority. Corrupted code or roots of trust, lost authoritative
source, continuing hostile faults, permanent starvation, remote/distributed
operation, and external side effects remain explicitly outside M1E-002.

This does not reopen or rescore the frozen comparison because it is compatible
with the selected kernel's existing authority/reconstructible-state boundary.
An implementation incompatibility with the addendum would trigger the ordinary
reopen rule before promotion.

## Approval boundary

Approval authorizes Decision 0033 and M1E-002 production work only. It does not
authorize M1E-003 validation/application, automatic approval, ambient workspace
access, package/build/deploy execution, remote listeners, OAuth, credentials,
telemetry, arbitrary commands, live incomplete execution, MCP conformance,
formal proof, security certification, production stability, real-user benefit,
or performance superiority.
