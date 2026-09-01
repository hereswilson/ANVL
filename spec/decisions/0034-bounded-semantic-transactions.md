# Decision 0034: Bounded semantic transactions

- Status: accepted
- Date: 2026-08-20
- Owner: hereswilson
- Milestone: M1E-003

## Decision

ANVL uses content-addressed staged semantic transactions for bounded compiler
queries and verified changes. The approved lifecycle separates proposal,
complete validation, externally issued approval, atomic application, and
verification-only replay. An AI model, prompt, ranking, cache, transport,
editor session, and service-issued string grant no semantic or mutation
authority.

Version-2 edits use readable UTF-8 replacement text plus exact context,
document version, generation, length and hash, and a semantic or syntax node
anchor containing the node identity, kind, content hash, byte range, and
original-byte hash. Complete programs require semantic anchors whose source
provenance equals the edited span. Snapshot-local syntax anchors are permitted
only for exact typed holes or diagnosed incomplete regions. Published
byte-only version-1 proposals remain readable but non-applicable under PAT-001;
they are not silently redefined.

`anvl/slice` returns a bounded deterministic dependency projection with
explicit completeness, omissions, and `minimality: not_claimed`.
`anvl/explain` links exact diagnostics, rules, obligations, and semantic
subjects to generated authority and snapshot-pinned facts and rejects unknown
subjects. `anvl/hole/complete` returns a finite canonical frontier of
individually compiler-checked candidates; ambiguity remains explicit and
ordering, confidence, examples, and model output grant nothing.

Incomplete programs remain analysis-only. One narrow transition permits an
exact sealed-hole proposal to consume an incomplete base only when complete
validation proves that the candidate removes every targeted incomplete
obligation and is a complete build. Incomplete, recovered, ambiguous,
unsupported, or budget-limited candidates cannot validate or apply and cannot
execute.

Validation reconstructs the complete candidate in isolation, rechecks bases
and anchors, runs the complete compiler, and derives interface, effect,
capability, resource, and obligation results. Capability requirements and
deltas come only from closed checked adapters. Proposal annotations are claims,
not authority; unknown effect or host-action mappings reject.

The compiler service validates but never authenticates an owner or mints an
approval grant. A trusted editor or CLI host authenticates the owner, issues
and withholds the grant, and does not expose raw apply authority to an
untrusted proposer. Grant use rechecks the exact proposal, validation, issuer,
subject, audience, resource, actions, scope, policy, document generation,
lineage, attenuation, revocation epoch, and current state. This milestone makes
no cryptographic actor-identity claim.

Application is one exact compare-and-swap transition over one already-open
in-memory document. The full candidate is constructed before commit; every
precommit failure preserves the exact state; success replaces the document
once and advances generation once; repeated application rejects. Rollback is a
new independently validated inverse transaction bound to the exact external
preimage, not a hidden mutation or crash-recovery claim. Replay is read-only
verification from ordinary records and exact source and cannot repeat a
mutation.

Protocol 0.4.0 adds proposal, approval-check, and replay operations and enables
the M1E-003 query and change methods only after their focused TDD gate passes.
The implementation reuses safe Rust, the standard library, serde, serde_json,
generated authority, and existing compiler crates. It adds no dependency,
unsafe code, persistent query database, snapshot store, policy engine,
credential store, filesystem mutation, network listener, or external command.

### Version-2 record identity

Version-2 identities are language-neutral SHA-256 transcripts, not JSON text
hashes. `H(domain, fields...)` concatenates the unsigned 64-bit big-endian byte
length of the UTF-8 domain, the domain bytes, and then for each field its
unsigned 64-bit big-endian byte length followed by its bytes; the result is
rendered as lowercase `sha256:` plus 64 hexadecimal digits. Strings use UTF-8,
unsigned integers use exactly eight big-endian bytes, booleans use one byte
(`00` or `01`), and optional values use a one-byte absence/presence tag followed
by the present value encoding. A sequence identity is `H(sequence-domain,
item-identities...)` in the record's canonical order. Identity-bearing sets are
sorted by UTF-8 bytes and duplicate-free before hashing.

The field order is the published schema property order with every `id` field
omitted. Nested records contribute their verified identity. The explicit
domains are `anvl-protocol-context-v1`, `anvl-service-limits-v1`,
`anvl-transaction-snapshot-v2`, `anvl-source-anchor-v2`,
`anvl-source-edit-v2`, `anvl-source-edit-payload-v2`,
`anvl-capability-requirement-v1`, `anvl-transaction-proposal-v2`,
`anvl-capability-delta-v2`, `anvl-transaction-validation-v2`,
`anvl-transaction-approval-v2`, `anvl-transaction-application-v2`, and
`anvl-transaction-replay-v2`. Replay fields are proposal, validation, approval,
pre-snapshot identity, and post-snapshot identity in that order. Sequence
domains are `anvl-source-edit-sequence-v2`, `anvl-capability-actions-v1`,
`anvl-capability-transitive-v1`, `anvl-transaction-bases-v2`,
`anvl-transaction-requirements-v2`, `anvl-transaction-impact-v2`,
`anvl-capability-before-v2`, `anvl-capability-after-v2`,
`anvl-capability-added-v2`, `anvl-capability-removed-v2`,
`anvl-capability-requirements-v2`, `anvl-interface-before-v2`,
`anvl-interface-after-v2`, `anvl-validation-obligations-v2`,
`anvl-validation-evidence-v2`, and `anvl-approval-actions-v2`. Distinct domains
prevent interchange between record components. Any unrecognized domain, field
order, encoding, missing nested identity, or non-canonical set rejects rather
than being normalized during validation.

## Evidence

The preregistered comparison covers 24 hard constraints, 66 cases, 48 linked
mutations, five integrated designs, five controlled component comparisons, and
46 primary, official, research, contrary, and local sources. The selected
staged design scored 243, compared with 220 for feature-specific structural
commands and 184 for a universal claim graph. It remained first under every
single-axis removal, doubled implementation-simplicity cost, and a five-point
conservative-candidate bonus.

An independently written 4,096-state applicability model admits exactly one
applicable state and no stale, incomplete, self-approved, invalid-grant, or
unauthenticated-host state. The approved proposal is bound by
`sha256:d6e71d06d71bea8e57f36eab9ff45f2f251a59d06b13062284ced5bfaaef06e2`;
the review packet is bound by
`sha256:6f48366d6615c5d4045c49ff1f0b087b2b9ee789f81ce33f54729638cce12dbc`.

## Consequences

ANVL gains an inspectable separation between suggestion, compiler truth,
owner authority, mutation, rollback evidence, and replay. It pays for more
schemas and records, repeated hashes, larger envelopes, complete
recomputation, explicit trusted-host responsibility, and a deliberately narrow
one-document mutation boundary.

This decision does not authorize disk or multi-document mutation, package or
build execution, processes, network access, credentials, signing, publication,
deployment, external state, live execution of incomplete programs, MCP
conformance, cryptographic identity, crash durability, production stability,
formal verification, productivity benefit, or superiority claims.

## Migration and rollback

Disable the M1E-003 methods and return typed `method_unavailable` results while
retaining M1E-002 parse, analyze, diagnostics, and cost behavior. Published
schema versions are withdrawn or superseded, never silently redefined. The
feature-specific structural-command design remains the architectural rollback
if the staged protocol cannot meet its production gates.

## Reopen triggers

Reopen this decision if production evidence permits a stale or partial commit,
self-approval, grant widening, ambiguous-anchor application, incomplete
candidate authorization, non-replayable receipt, cache-dependent result, or
cross-platform difference; if exact envelopes dominate representative cost;
if a typed operation, incremental database, persistent snapshot, policy engine,
or cryptographic credential is measurably smaller or safer; or when mutation
scope expands beyond one local in-memory document.
