# Decision 0042: capability-sealed restricted host

- Status: accepted
- Date: 2026-09-03
- Owner: hereswilson
- Milestone: M2-005

## Decision

Adopt the experimental `anvl-restricted-host/0.1` contract in
`experiments/restricted-host-001/proposal.md`, SHA-256
`dfa71bb55bad20d09aaddc3f7d303cbdf8a179a25faf8b74d8a29d2eae4d2e69`.
The separate owner-review record binds the exact proposal bytes to this
approval; the proposal remains frozen with its pre-approval status heading.

Use one capability-sealed fresh worker per invocation. Wasmtime 48.0.1 is the
primary engine; eager Wasmi 1.1.0 with default features disabled and
`extra-checks` is the independently implemented second engine. Pinned V8 stays
a third differential consumer and SpaceWasm stays an experimental compatibility
oracle. Neither substitutes for the Wasmi requirement.

Execution requires independent byte/artifact admission, a current exact
external grant, explicit engine limits, and operating-system containment active
before the worker receives guest bytes. The new restricted profile exposes only
the already approved `anvl:test/trace@0.1.0`, `echo(u8) -> u8` test capability.
It does not alter the existing zero-capability restricted profile, add source
host-call syntax, or grant WASI, files, network, environment, time, randomness,
processes, credentials, or other ambient services.

Windows requires creation-time no-capability AppContainer and Job assignment;
Ubuntu requires the fixed bubblewrap namespace policy and systemd/cgroup-v2
resource controls. Missing required enforcement fails closed. Every host call
completely mediates the grant and monotone revocation state immediately before
committing an effect. The parent retains independent cancellation, deadline,
output-limit, and process-tree termination authority. Completed effects remain
an ordered host-owned prefix and are never silently rolled back or retried.

The exact initial limits, terminal failure classes, process/control protocol,
test plan, mutations, measurements, stopping rules, tradeoffs, claim limits,
and reopen triggers are part of the bound proposal and are not restated with a
second potentially divergent definition here.

## Evidence and authorization

The pre-authority packet compares eight candidates against twelve hard
constraints and six soft tradeoff axes, reviews 27 local, official, upstream,
security, historical, and platform sources, and preregisters twenty mutations.
Three disposable OS-mechanism probes pass; the actual Windows AppContainer
worker remains an implementation gate, not presumed evidence.

This approval authorizes the experimental public schemas, exact dependencies,
workers, local dependency retrieval, and creation/removal of a no-capability
test AppContainer profile necessary for M2-005. It does not mark M2-005
complete or authorize a commit, push, public release, service, broad WASI,
user-file or network authority, credentials, spending, permanent external
state, certification, or any excluded claim.

Implementation must use fail-first TDD and must stop on the proposal's stated
authority, containment, resource, advisory, valid-profile, or cross-engine
failures. Any broader capability/profile, limit increase, engine change,
failure reinterpretation, worker reuse, or weaker fallback requires another
owner decision.

Repository owner `hereswilson` approved Decision 0042 on 2026-09-03 with
"I approve" after reviewing the decision and its researched tradeoffs.
