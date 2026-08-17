# Decision 0029: immutable verified-change capsules

- Status: accepted
- Date: 2026-08-16
- Scope: M1C-003 compiler-private proposal, validation, approval, apply,
  replay, capability-lineage, source-to-executable proof slice, and paired
  text/semantic workflow evidence
- Core source semantics changed: no; this selects a disposable private
  workflow over already accepted Core-0 semantics
- Experiment: `verified-change-001`
- Owner authorization: approved by repository owner `hereswilson` on
  2026-08-16

## Outcome

Represent each verified change with four immutable, content-addressed,
hash-linked compiler-private artifacts: `Proposal`, `ValidationReceipt`,
`ApprovalGrant`, and `ApplicationReceipt`. Every later artifact binds the exact
hashes of its predecessors. The proposer cannot approve the proposal, changing
any earlier artifact invalidates later stages, and a completed receipt cannot
be reinterpreted as an in-progress operation.

The proposal binds the exact workspace version and base hash, deterministic
versioned source edits, the typed repair, refactor, or hole-completion class,
affected exact subjects or diagnostic/hole identities, declared effects and
capabilities, expected impact, checked limits, and rollback preimage. Source
remains authoritative and is always available as the fallback. This decision
does not create a public AST, graph-patch, semantic-patch, or JSON-RPC format.

Use content-addressed obligation envelopes only to carry results from existing
local deterministic validators. Parsing, typing, ownership, access, effects,
contracts, resources, semantic graphs, reference execution, task tests,
authority, capability, and review remain distinct validators with explicit
discharged, open, or rejected results. No universal solver is introduced.

## Capability lineage and authorization

Compute a sorted typed transitive requirement graph from checked source effects
and the lifecycle adapters actually used by this proof. Metadata can describe
requirements but never grant authority. An independent `ApprovalGrant` must
cover the complete positive capability delta. Unknown mappings,
underdeclaration, self-approval, excessive child scope, revocation, and missing
grants reject. Live package, build, publication, signing, deployment,
credential, and service adapters remain separately gated.

For the bounded single-module proof, apply rechecks every content hash, stage,
completion state, obligation, and grant, then creates one new immutable output
generation at a previously absent path or creates no final output. It never
overwrites the base. Selecting the unchanged base is rollback. This is not a
claim of crash-consistent replacement for an arbitrary existing multi-file
workspace.

## Private record and executable slice

Use one strict, bounded, fail-closed compiler-private v0 record encoding with
domain-separated SHA-256 identities and a separate human inspection view.
Unknown fields, versions, stages, indexes, identities, or trailing data reject.
The bytes are disposable implementation evidence and cannot be cited as
M1E-002 wire compatibility or protocol conformance.

Add only the fail-closed pure Core-0 source-to-executable operations required
by the frozen twelve-task corpus. Reuse Decision 0027 exact semantic subjects
and Decision 0028 executable operations and reference machine. Unsupported
source shapes reject instead of guessing. General lowering, SSA, optimization,
ABI, layout, packages, host adapters, and native execution remain deferred.

## Evidence and stopping rule

The frozen experiment compared six component axes over 48 architecture cases,
20 holdout mutations, 42 sources, 2,048 exhaustive two-mode stage scenarios,
and 256 capability-order replays. Independent models reported no disagreement,
and all 30 distinct seeded mutations were detected. The linked-capsule
combination is the only candidate that satisfies the bounded authority boundary
without prematurely fixing the M1E protocol; it remains the soft-score leader
when each score axis is removed independently.

Run identical text-patch and semantic-capsule modes over four diagnostic
repairs, four semantics-preserving refactors, and four typed-hole completions.
Compare source-only context against bounded definition closure plus source and
publish correctness, rejection, determinism, bytes, round trips, analysis and
runtime costs, memory proxies, dependencies, security cases, portability,
review evidence, and every failure. The proof need not show an advantage. If
the semantic view adds no measured value or increases review burden, keep the
source-only workflow and remove the common private format rather than weaken
validation or expand the proof portfolio.

## Tradeoffs, rollback, and reopen triggers

Four explicit artifacts and exact lineage cost more bytes and checks than a
mutable record or plain patch. They buy stable identity, actor separation,
substitution resistance, deterministic replay, explainable authority, and a
truthful create-only application boundary. The narrow executable and
capability adapters deliberately limit the claim to what M1C can validate.

Rollback deletes the private capsule encoder, CLI, source-to-executable subset,
and twelve-task corpus while retaining authoritative source, complete compiler
checks, typed semantic graphs, the reference interpreter, local obligations,
and the text-patch control. Reopen if a simpler design passes every production
obligation; linked stages permit substitution, stale-state, self-approval,
incomplete-validation, or capability confusion; immutable outputs fail to give
a portable one-output-or-none boundary; lowering requires hidden compiler state
or guesses; semantic context harms review or workflow results; or security,
portability, representative-user, or multi-agent evidence finds a
counterexample.

This decision does not authorize public M1E payloads, cryptographic actor
identity, packages, build or deploy authority, multi-file live atomicity,
general structural patches, productivity claims, market claims, or superiority
claims.
