# M1E-003 owner proposal: bounded semantic transactions

Status: owner decision required  
Proposed decision: 0034  
Prepared: 2026-08-20

## Decision requested

Approve `content_addressed_staged_semantic_transaction` for M1E-003, with the
conservative `feature_specific_structural_commands` design retained as the
rollback. The universal claim graph remains a research frontier, not a public
format.

The selected design composes five small mechanisms already present in ANVL:
exact snapshots, semantic/syntax node identities, complete compiler checking,
immutable content-linked stage records, and externally supplied least-authority
grants. It does not put an AI model, editor session, cache, or transport in the
trusted acceptance kernel.

## Query boundary

- `anvl/slice` returns a bounded dependency projection for exact complete
  definition roots. It reports completeness, omissions, and `minimality:
  not_claimed`; it is not advertised as a mathematically minimal slice.
- `anvl/explain` resolves an exact diagnostic code, rule ID, obligation ID, or
  semantic subject to generated authority and snapshot-pinned facts. Unknown
  subjects reject; the service never invents a causal explanation.
- `anvl/hole/complete` identifies one exact hole and returns a finite canonical
  frontier of individually parsed, resolved, typed, effect/access/contract/
  resource-checked candidates. Multiple valid candidates remain explicitly
  ambiguous. Ordering, confidence, examples, and model output grant nothing.

The first candidate constructor is deliberately small: literals and visible
zero-effect values that the existing checker can prove inhabit the expected
type. It is extended only when a new constructor is separately checked and a
real workload shows value.

## PAT-001 and anchored edits

The published byte-only `anvl-transaction-proposal/1` remains readable but
cannot become applicable because it does not satisfy PAT-001. M1E-003 adds a
new version rather than silently redefining version 1.

Each v2 edit contains readable replacement UTF-8 plus:

- exact context and document version, generation, byte length, and hash;
- an anchor kind (`semantic` or `syntax`), node ID, node kind, exact node
  content hash, byte range, and original-byte hash;
- a declared operation (`replace_node` initially); and
- deterministic operation and response limits.

For a build-accepted base, every edit requires a TSG semantic anchor whose
source provenance equals the edited span. A syntax anchor is permitted only for
an exact typed hole or diagnosed incomplete region. Its ID is snapshot-local
and binds document hash, syntax kind, ordinal path, range, and exact bytes. It
cannot establish semantic truth.

## Incomplete-program boundary

Decision 0033 remains unchanged for execution and ordinary builds: incomplete
programs are analysis-only. Decision 0034 would add one narrow transition. An
exact sealed-hole proposal may consume an incomplete base, but validation must
show that the candidate removes every targeted incomplete obligation and is a
complete build. The base is never executed or accepted; an incomplete,
recovered, ambiguous, or budget-limited candidate cannot validate or apply.

## Transaction stages

1. `anvl/patch/propose` checks current anchors and constructs a canonical v2
   proposal. It does not approve or validate the candidate.
2. `anvl/patch/validate` reconstructs all edits in an isolated string, checks
   exact bases and anchors, runs the complete compiler, derives interface,
   effect, capability, resource, and obligation results, and emits an immutable
   receipt. A partial receipt never authorizes apply.
3. `anvl/patch/approval/check` checks an externally issued approval grant
   against exact proposal, validation, subject, audience, resource, actions,
   scope, policy, document generation, lineage, attenuation, and revocation.
   It never issues approval.
4. `anvl/patch/apply` reconstructs the candidate and rechecks current state,
   receipt lineage, grant, and revocation. Only after every check succeeds does
   it replace the one in-memory document and advance its generation once.
5. `anvl/patch/replay` is verification-only replay and therefore read-only.
   Given ordinary records and the exact base
   source, it recomputes identities and outcome evidence without mutating a
   document or requiring the originating model, prompt, cache, or process.

The protocol grows from 11 to 14 registry operations and moves to protocol 0.4.0.
All formerly unavailable M1E-003 methods become enabled only after the
focused production gate passes. Version-1 transaction schemas remain explicit
non-applicable legacy records; v2 files and method payloads are separately
versioned.

## Approval and authentication boundary

The local compiler service cannot authenticate a human from an `approver`
string or from another message on the same stdio stream. It therefore does not
mint owner approval. A trusted editor/CLI host must authenticate the owner,
issue and withhold the grant, and avoid exposing the raw apply capability to an
untrusted proposer. M1E-003 validates that grant's exact scope but makes no
cryptographic actor-identity claim.

This is a deliberate limitation, not a paperwork substitute for security. The
effect is contained because M1E-003 can mutate only an already-open in-memory
document. Disk, packages, builds, processes, network, credentials, signing,
publication, deployment, and external state remain unavailable until an
authenticated host and the relevant authority assets are separately designed
and tested.

Grant validity uses document generations and an explicit revocation epoch,
not ambient wall-clock time. A future remote host may add cryptographic
credentials and time validity as an outer adapter without changing ANVL source
semantics.

## Capability delta

The validator always derives `document:write` from the requested lifecycle
operation. It derives program effect requirements from the checked before and
after graphs and computes sorted set differences. Proposal annotations are
claims only and must contain the checked result; they cannot create or suppress
authority. Unknown effect or host-action mappings reject.

The M1E-003 adapter recognizes only the closed current source effects and the
in-memory document mutation. Package, build, unsafe, FFI, signing, publication,
deployment, credential, service, and external-state mappings stay unavailable.

## Atomicity, rollback, and replay

Atomic means one in-memory document transition: build the complete candidate
first, then compare-and-swap against exact context/version/generation/hash, then
replace the `Document` value once. Any precommit failure preserves all document
state. Repeating an application rejects without advancing generation.

Before apply, the proposal declares rollback as `validated_inverse_transaction`
and binds the exact preimage hash. The ordinary base source is retained outside
the service record; rolling back is a new independently validated transaction,
not a hidden mutation. The application receipt binds pre/post state and the
rollback preimage. This is rollback evidence, not filesystem crash recovery.

## Controlled recovered mechanisms

| Mechanism | M1E-003 result |
| --- | --- |
| Typestate/session protocols | Keep closed tagged wire states. Add private typestate only if it uniquely kills a production mutation. |
| Incremental facts/views | Use complete bounded recomputation now. Reopen after M1E-004 shows a latency or memory Pareto need and fault injection proves invalidation. |
| Persistent snapshots/MVCC | Keep one current snapshot plus ordinary records and external preimage. Retention, privacy, and authority costs are not justified yet. |
| Examples and structural operations | Promote one readable node-anchored `replace_node`; add feature-specific operations only when they eliminate measured ambiguity or review work. |
| Explicit candidate frontiers | Promote bounded unordered checked candidates. Defer ranking and example selection to M1E-004 causal tests. |
| Universal claim graph | Defer. Reuse generated rules, M1E-001 causality, and M1C semantic projections. |

## Evidence and tradeoffs

The preregistered comparison contains 24 hard constraints, 66 cases, 48
mutations, five integrated candidates, five controlled component comparisons,
and 46 sources across standards, official implementations, research, and local
evidence. The staged design scores 243 versus 220 for feature-specific commands
and 184 for a universal graph. It remains first when any soft axis is removed,
implementation-simplicity cost doubles, or the conservative design receives a
five-point bonus. A separately written 4,096-state applicability model permits
exactly one fully valid state and zero stale, incomplete, self-approved,
invalid-grant, or unauthenticated-host states.

Costs are real: more schemas and records, repeated hashes, complete
recomputation, larger requests, an external trusted-host responsibility, and
only a narrow one-document mutation boundary. The benefit is an inspectable
separation between suggestion, compiler truth, owner authority, and mutation,
with deterministic replay and no new dependency.

## Migration, rollback, and reopen triggers

Disable the five M1E-003 query/change methods and return their typed
`method_unavailable` result; retain M1E-002 parse/analyze/cost behavior and the
private M1C-003 proof. Published schema versions are withdrawn or superseded,
never silently redefined.

Reopen this decision if production evidence finds a stale or partial commit,
self-approval or grant widening, ambiguous anchor application, incomplete
candidate authorization, non-replayable receipt, cache-dependent result, or
cross-platform difference; if exact envelopes dominate representative task
cost; if a typed operation, incremental database, persistent snapshot, policy
engine, or cryptographic credential is measurably simpler or safer; or when the
scope expands beyond one local in-memory document.

## Owner choices

Approval accepts all of the following as one safety boundary:

1. node-anchored v2 edits and non-applicable byte-only v1 records;
2. the narrow sealed-hole-to-complete-candidate transition;
3. complete bounded recomputation and explicit ambiguity;
4. four immutable stages plus proposal, approval-check, and replay operations;
5. external authenticated-host approval with no service authentication claim;
6. generation/revocation validity rather than wall-clock or cryptographic time;
7. checked closed capability derivation and unknown-mapping rejection;
8. one-document in-memory compare-and-swap atomicity;
9. rollback as a separately validated inverse transaction using the exact
   external preimage; and
10. no new dependency, persistent cache, filesystem mutation, or broader
    security/productivity claim.
