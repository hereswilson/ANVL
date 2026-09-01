# M1E-003 review packet

## Recommendation

Approve Decision 0034 as proposed in `proposal.md`, then transition M1E-003 to
fail-first production TDD. Do not enable any method or change a public schema
before that approval.

## Why this is the recommended boundary

- It resolves the current PAT-001 conflict instead of pretending byte offsets
  are semantic anchors.
- It preserves the M1E-002 exact-snapshot kernel and reuses the M1C semantic
  graph, M1E-001 diagnostics, and M1C-003 stage ordering.
- It makes the most important security limitation explicit: the compiler can
  validate a scoped approval record but cannot authenticate a human through a
  shared LSP pipe.
- It enables useful slices, explanations, and hole candidates without live
  execution of incomplete programs or a universal claim graph.
- It achieves atomicity at the scope the implementation can honestly prove:
  one open in-memory document.
- It adds no package, unsafe code, network service, policy engine, persistent
  database, or credential store.

## Evidence snapshot

- 24 hard constraints.
- 66 frozen cases and 48 linked mutations.
- 46 recorded sources; 42 external primary/official or original sources, 22
  research sources, and 46 explicit cautions/contrary findings.
- Five integrated candidates; three survive hard constraints.
- Selected score 243; feature-specific fallback 220; universal graph 184.
- No winner change under single-axis removal, doubled simplicity weight, or a
  five-point conservative bonus.
- 4,096 independent authority states; exactly one applicable, with zero stale,
  incomplete, self-approved, invalid-grant, or unauthenticated-host
  applications.

## Main tradeoffs for the owner

1. Security versus convenience: an authenticated host must mediate approval;
   the service will not offer a convenient self-approval command.
2. Correctness versus latency: complete recomputation is the initial baseline;
   incremental state waits for measured need and invalidation evidence.
3. Useful incomplete editing versus language expansion: an incomplete base may
   only be consumed by an exact sealed-hole transaction whose candidate becomes
   complete; incomplete execution remains forbidden.
4. Atomicity versus scope: the milestone proves one in-memory document, not
   durable multi-file workspace commits.
5. Reviewability versus compactness: records repeat exact hashes and lineage to
   remain replayable and reject stale state.
6. Generality versus trusted-base size: one anchored replace operation and
   generated authority views ship first; general AST commands, universal claim
   graphs, policy engines, and cryptographic credentials wait for evidence.

## Approval effect

Approval authorizes schema-v2 and protocol-0.4.0 production work under TDD. It
does not authorize a commit, filesystem mutation, remote listener, signing key,
package/build execution, external effect, production claim, or M1E-004
productivity claim.

