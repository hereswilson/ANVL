# M1E-001 owner review packet

## Decision requested

Approve or reject `proposal.md` as Decision 0032. Approval authorizes a bounded
ANVL-native diagnostic report, explicit completeness, verified repair claims,
and one-way LSP 3.18/SARIF 2.1.0 projections for M1E-001 only.

## The short version

ANVL's current schema can label an error and attach a repair title, but it cannot
honestly answer three safety-critical questions:

1. Did the compiler finish the exact analysis scope, approximate it, or stop at
   a deterministic budget?
2. Why is this error primary, which later errors were suppressed, and how much
   of that explanation was actually computed?
3. Is a proposed repair merely plausible, or is it still current and proven
   behavior/type preserving against exact authority and document bytes?

The recommended design answers those questions in one immutable report. LSP and
SARIF remain adapters because neither format carries the full answer.

## What the comparison found

- **LSP-only fails:** excellent editor transport, but ranges are editor
  coordinates, `data` is opaque, and code actions do not prove authority,
  completeness, or safety.
- **SARIF-native fails:** excellent analysis interchange, provenance, paths,
  redaction, and fixes, but it is heavy for incremental feedback and a fix is
  not a current validated ANVL repair.
- **Flat ANVL item fails:** easiest migration, but cannot state aggregate scope,
  ordering, truncation, or no-more-diagnostics honestly.
- **Universal claim/evidence graph passes the hard constraints:** it is the most
  revolutionary candidate and could unify diagnostics with later obligations,
  but it creates a large generic ontology before M1E-003 and the obligation
  frontier demonstrate that cost is needed.
- **Bounded native report wins:** one report-level authority/snapshot/completeness
  envelope, compact deduplicated origins and causes, typed facts, conservative
  repair proof, and replaceable adapters.

The selected design scores 185 versus 147 for the universal graph and remains
first when any single soft-axis weight is removed. LSP-only, SARIF-native, and
flat-record candidates fail hard requirements before scoring can decide them.

## Exact safety rule for automatic repair

A repair is automatically applicable only when all of these are true:

- it is classified `machine_safe` and `preserving`;
- the containing requested analysis scope is complete;
- specification, rule, registry, and schema hashes are current;
- every document identity, version, and content hash is current;
- every target node/content hash or exact subject is current;
- every original replacement range still hashes to the expected bytes;
- operations are known, sorted, in-bounds, and non-overlapping;
- every required parse/analyze/build/effect/API/equivalence/test validation is
  complete and passing; and
- no unresolved obligation, behavior change, interface change, authority
  change, model judgment, or human choice is hidden.

The independent state model enumerated 144 combinations. Exactly one satisfies
that rule; zero unsafe, incomplete, or stale states become applicable.

## Evidence snapshot

- Frozen before scoring: 48 cases and 30 linked mutations.
- Research: 39 sources, including 21 external primary/official sources, 13
  research papers, and 23 contrary findings.
- Alternatives: five full designs, including a first-principles graph.
- Sensitivity: zero winner changes when removing any single scoring axis.
- Independent model: 144 applicability states, deterministic causal ordering,
  explicit LSP/SARIF loss sets, and no authority import.
- Supply chain proposal: safe Rust, standard library, no new third-party
  dependency, network, telemetry, or unsafe code.

## Main costs

The report is more explicit than existing editor formats, repair automation is
intentionally conservative, and emitters need normalization adapters. Those
costs buy honest partial results, exact stale rejection, data minimization, and
a clear line between suggestions and authority.

## Approval boundary

Approval does not authorize LSP server behavior, JSON-RPC payloads, workspace
writes, structural transactions, capability grants, automatic approval, typed
hole/slice services, telemetry, source-language changes, universal obligation
graphs, formal-proof claims, real-user/productivity claims, or performance
superiority. Those remain at M1E-002, M1E-003, M1E-004, and later frontiers.

