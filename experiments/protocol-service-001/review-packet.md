# M1E-002 owner review packet

## Decision requested

Approve or reject `proposal.md` as Decision 0033. Approval authorizes a strict,
transport-neutral compiler-service kernel, an LSP 3.18 stdio facade, exact
protocol/transaction/capability schemas, and the limited M1E-002 method set.

## The short version

ANVL needs an editor service now and an agent service later. Making either LSP
or MCP the compiler's source of truth would leak transport assumptions into
language authority. The recommended design puts one exact checked kernel below
both:

- LSP keeps its normal stateful editor lifecycle;
- future MCP keeps its normal stateless tool lifecycle;
- every semantic answer still binds exact ANVL authority and document bytes;
- session and cache handles improve speed but grant nothing; and
- all write authority remains disabled until M1E-003.

## What the comparison found

- **LSP-only fails:** it synchronizes editors well, but positions,
  notifications, workspace edits, opaque extension data, and session assumptions
  do not encode ANVL snapshots, approval, or actor grants.
- **MCP-only fails:** it discovers agent tools well, but final MCP 2026-07-28 is
  stateless and does not replace LSP editor synchronization; tool descriptions
  are untrusted metadata.
- **gRPC passes hard constraints but is premature:** generated IDL and binary
  efficiency cost an HTTP/2/async/codegen stack plus an editor bridge.
- **Stateful ANVL JSON-RPC passes but hides too much:** reconnects, multiple
  clients, and future agent calls can accidentally depend on session state.
- **The layered kernel wins:** it preserves each ecosystem's native facade while
  exact authority, snapshots, limits, completeness, transactions, and grants
  remain transport-neutral.

The selected design scores 243 versus 209 for stateful ANVL JSON-RPC and 184 for
gRPC. It remains first when any one scoring axis is removed and when wire cost
is weighted twice.

## Exact scope after approval

M1E-002 will implement:

- local LSP 3.18 JSON-RPC over stdin/stdout;
- standard initialize/shutdown/exit and document synchronization;
- exact authority/profile negotiation at protocol 0.3.2;
- snapshot-pinned parse, analyze, diagnostic, and cost operations;
- quarantine and full resync after invalid document notifications;
- bounded framing, strict JSON, cancellation, errors, and output limits; and
- exact schemas and availability for all eleven registry methods.

Slice, explain, typed-hole completion, patch validation, and patch application
will have exact schemas but return `method_unavailable` until M1E-003. There is
no file-system traversal, workspace write, build, command, network, telemetry,
credential, HTTP, OAuth, or MCP behavior.

## Four conflict resolutions

1. Current machine authority is 0.3.2, so correct stale guide text that still
   says 0.3.1; do not invent a silent compatibility alias.
2. LSP standard `initialize` carries the ANVL negotiation. `anvl/initialize`
   names the same native operation for a future direct facade, not a second LSP
   handshake.
3. Invalid LSP document notifications cannot receive responses, so quarantine
   their document state and require full resynchronization before analysis.
4. Publish transaction and capability schemas now, but leave validation and
   application unavailable until the M1E-003 TDD and owner boundary.

## Incomplete programs, transactions, and grants

Incomplete syntax and typed holes may be analyzed only. Recovered results are
explicitly approximate and cannot build, run, validate a patch, satisfy an
obligation, or grant authority.

A future change uses four immutable linked stages: proposal, complete validation
receipt, independent approval grant, and application receipt. The first payload
is an exact source edit. M1E-002 defines those types but cannot apply them.

Checked capability requirements and deltas are separate from independently
issued grants. Requirements union; grants only intersect or attenuate. Source,
metadata, effects, OAuth scopes, editor trust, tool descriptions, sessions, and
models cannot issue a grant.

## Dependency choice

Use safe standard-library code for the small Content-Length framer and lifecycle
machine. Add only locked `serde` and `serde_json` for strict typed JSON. Do not
add an LSP framework, async runtime, HTTP stack, OAuth, Protobuf, or generated
code.

This is the smaller security boundary: hand-writing full JSON would recreate
Unicode escaping, numbers, duplicate names, depth limits, trailing-input rules,
and long-term parser maintenance. Serde is still not trusted with policy: ANVL
adds a stricter nesting precheck, byte/count limits, closed structs, semantic
validation, and native content identity. Optional unbounded/raw/canonicalization
features remain off.

## Evidence snapshot

- Frozen before scoring: 64 cases and 36 linked mutations.
- Research: 50 sources, including 29 external primary/official sources, 15
  research papers, and 35 contrary findings.
- Alternatives: five integrated designs and four sets of component alternatives.
- Sensitivity: zero winner changes when removing any one soft axis; the winner
  also survives a doubled wire-cost penalty.
- Independent model: 4,320 authority states, exactly one future safe apply state,
  and zero M1E-002, stale, incomplete, self-approved, or invalid-grant applies.
- Wire proxy: explicit snapshot requests cost 3,908 bytes versus 2,292 for the
  hidden-session design on ten tiny messages, a 70.51% increase. This is a
  deliberate worst-case structural proxy, not a production benchmark.

## Competitive-floor audit

A post-scoring addendum checks the recommendation against current Go/gopls,
Rust/rust-analyzer, TypeScript, MoonBit, and Mojo product floors. It finds no
reason to redo or rescore the frozen architecture experiment: those systems
reinforce fast incremental analysis, LSP/editor integration, integrated
tooling, and version-matched agent guidance, while none makes editor sessions,
prompts, skills, or model output semantic authority. The addendum does expose
future gaps rather than claiming parity: M1E-002 must measure the bounded
read-only service; M1E-003 supplies semantic queries and verified application;
M1E-004 tests their causal value; COMP0 performs the fair cross-language
comparison; and ADOPT0 supplies the public provider-neutral agent kit and
developer preview.

## Recovery contract

`stabilization-addendum.json` adds a production constraint without changing the
frozen score. It defines exact operational and quarantined states and requires
finite convergence for restart, cache mismatch, stale or malformed document
updates, cancellation, interrupted publication, and valid full
resynchronization. Recovery can discard reconstructible state; it cannot guess
source or create semantic truth, permission, approval, or a transaction stage.

The production suite must inject every included fault, prove closure from valid
states, check clean-restart equivalence and idempotence, contain recovery to the
affected request/document/process, and kill mutations that retry without a
bound or synthesize authority. Code and root-of-trust corruption, lost source,
continuing hostile faults, permanent starvation, distributed recovery, and
external effects are excluded rather than hidden behind a “self-healing” claim.

## Main tradeoff

We spend more request bytes and schema surface to make authority replayable and
transport independent. The wire experiment says that cost is real. It also
shows why the design uses compact content-qualified descriptors and caches—but
never lets those caches become permission or truth.

## Approval boundary

Approval does not authorize workspace mutation, patch validation/application,
automatic approval, remote service exposure, MCP conformance, live incomplete
execution, packages/builds/deploys, arbitrary commands, telemetry, credentials,
formal proof, security certification, production stability, real-user benefit,
or performance-superiority claims.
