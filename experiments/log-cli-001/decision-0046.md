# Proposed Decision 0046: source application and bounded streaming host

Status: proposed, awaiting owner approval. Date: 2026-09-06.
Scope: LOG-001 through LOG-005. Not an accepted normative asset.

## Recommendation

Approve a separately named experimental `log-stream-0.1` source execution profile,
initially interpreter-hosted, with exactly one supplied input stream and inherited
stdout/stderr. Keep all record parsing, validation, filtering, aggregation and
formatting in ANVL. Complete necessary already-specified core constructs through
the existing checker/semantic graph/reference/SSA pipeline. Do not redesign the
core, add general FFI, or widen existing pure Wasm admission.

The goal's first useful program is the JSON-lines application specified in
[plan.md](plan.md). JSON syntax remains RFC 8259 plus the explicit application
restrictions there. Choosing application requirements is not changing ANVL syntax.

## Why a decision is necessary

The current source CLI admits only narrow scalar entry arguments and rejects
effects other than panic in elaboration. Existing runtime HostCall/transcript
machinery represents effects but does not provide a live streaming application API.
It retains host events. The restricted portable profile deliberately admits no
imports or linear memory. Reusing that profile name would misrepresent support.

## Alternatives evaluated

| Candidate | Benefit | Cost / finding |
| --- | --- | --- |
| Read all input / preload complete transcript | Reuses the current deterministic input model | Retained input grows with total input size, contradicting the streaming goal; retain only as bounded test oracle. |
| Feed ANVL one byte/chunk from a driver | Explicit state transitions; potentially bounded I/O | Requires application state persistence and an entry-call protocol; risks moving control/formatting into the host. Keep as an alternative if live host seams prove disproportionately complex. |
| Minimal live byte-stream host, recommended | ANVL controls the application, with bounded chunk transfers | New reviewed execution/binding contract and bounded observation mode; no automatic portable-backend support. |
| Full WASI/OS API now | Broader future compatibility | Pulls in unrelated facilities and memory/resource lowering; premature for this application. Use standard stream semantics as prior art, not a claim of WASI compatibility. |

This is a structural feasibility comparison and primary-source review, not a
performance benchmark or implemented host experiment. Streaming behavior must be
qualified before completion; the oracle cannot establish it.

Primary references accessed 2026-09-06:
[Rust Read](https://doc.rust-lang.org/std/io/trait.Read.html) and
[Write](https://doc.rust-lang.org/std/io/trait.Write.html) document partial I/O;
[WASI streams](https://github.com/WebAssembly/wasi-io/blob/main/wit/streams.wit)
separate stream state and errors. In particular, empty nonblocking WASI reads need
not mean EOF. The proposed blocking adapter below uses explicit EOF instead.

## Exact proposed semantic boundary

Trusted, versioned library bindings expose the following logical operations; these
are API contracts, not permission to introduce new grammar productions:

- `read_chunk(max: u32) -> ReadResult`: request 1 through 4096 bytes from the single
  supplied input. Results are `Data(used, bytes)`, `End`, or `Failed(kind)`.
  Data has `1 <= used <= max`; bytes is a fixed 4096-byte value, unused positions
  zeroed. A short read is ordinary data, never EOF. No empty successful data.
- `write_chunk(channel: u8, bytes: [u8; 4096], used: u32) -> WriteResult`:
  channel 1 is stdout, 2 stderr; used is 1 through 4096. Returns `Accepted(n)` with
  `1 <= n <= used` or `Failed(kind)`. Only that prefix is committed; ANVL retries
  the remaining suffix. No hidden retry of an already accepted prefix.
- `flush(channel: u8) -> FlushResult`: `Done` or `Failed(kind)`; successful process
  completion requires successful stdout flush. No durability/fsync promise.
- Closed I/O error kinds for this profile: `Interrupted`, `Unavailable`, `Failed`.
  Zero-progress writes map to Failed; interrupted or would-block OS operations
  are surfaced, not retried without a budget. The application treats them as I/O
  failure in this first slice. Failed operations expose no successful byte count;
  preceding successful operations cannot be rolled back.

Every operation requires the existing `io` effect AND the exact host grant.
Missing grant, invalid sizes/channels, forged binding identity or impossible host
response fails before further effects; do not coerce it into an ordinary log error.
Result types are trusted library records/variants using existing core constructs.
Binding names, type definitions and content identities must be published and tested
as versioned assets before use; source-defined functions cannot impersonate them.
No path-opening operation is exposed to ANVL. The launcher opens the explicitly
selected input once and supplies the resulting handle; stdin is explicitly selected
with `-`. No output-file creation/overwrite, directory enumeration, network,
subprocesses, environment API, reflection, general FFI or additional grants.

Invocation parsing in the launcher may select streams and validate options; it
must not interpret log records. ANVL receives validated option values and performs
all data processing and report construction. The launcher alone maps containment
failures to process exit status; it may not fabricate a successful ANVL result.

## Streaming, observations and containment

Normal live runs execute one selected qualified engine, not reference and SSA
sequentially against consumed stdin. Bounded recorded fixtures compare both engines
with identical supplied responses before qualification. Each actual output write
occurs once. A full replay transcript is opt-in, size-limited test evidence only.

Live mode must not retain all input, all interpreter host events, or a full execution
trace. Retain bounded counters and incremental digests; make the loss of full replay
explicit. Existing full-observation test modes remain intact. Bound value copies,
frames, allocations and diagnostic output, not just byte buffers.

Application ceilings are 65536 bytes/line, depth 32, 4096 matching service groups
and 256 decoded UTF-8 bytes/service, reducible by invocation options. These are
provisional engineering bounds, not measured optima. Their exact counting and
validation order are in the plan and acceptance tests. Qualify larger ceilings
separately. Fixed chunks do not imply fixed or small total process memory.

The trusted runner must have explicit memory/work/deadline limits and be able to
terminate and reap blocked I/O. Fail admission if enforcement is unavailable.
Freeze platform-specific accounting and numerical qualification budgets before
claiming the profile runs safely on that platform. This is not OS-sandbox
certification or permission for unrestricted filesystem access.

## Approval and completion boundaries

Approval selects the logical API/profile and permits implementing and testing it;
it does not approve a stable ABI, new source syntax, a Wasm profile, new memory
family, release or optimality claim. Any newly discovered semantic gap beyond
this boundary needs a separate proposal. Preserve accepted authority history.

Required before LOG-004/005 completion: frozen trusted bindings, checked source
witnesses, wrong-grant/type/size controls, all short-read/write/EOF/error fixtures,
blocked-I/O termination, bounded observation retention, no hidden host parser,
Windows/Ubuntu replay, source/application tests and full repository gate.

Rollback disables the new profile; do not relabel live effects as pure execution.
M3's native sequence remains unchanged. A future Wasm projection must separately
qualify memory/imports and cannot inherit approval from this interpreter-hosted API.
