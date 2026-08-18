# Decision 0032: bounded diagnostic reports and verified repair claims

- Status: accepted
- Date: 2026-08-18
- Scope: M1E-001 diagnostic authority, structured completeness, repair claims,
  data minimization, and pure one-way LSP 3.18 and SARIF 2.1.0 projections
- Core source semantics changed: no; this replaces incomplete bootstrap
  diagnostic metadata without adding a source-language feature
- Experiment: `diagnostic-envelope-001`
- Owner authorization: approved by repository owner `hereswilson` on
  2026-08-18

## Outcome

Adopt immutable, transport-neutral `anvl-diagnostic-report/1` as the unit of
compiler analysis. Each report binds exact specification-graph, rule-set,
diagnostic-registry, schema, edition, document identity, document version, and
content hashes; requested phases and roots; deterministic limits and work used;
scoped completeness; a bounded deduplicated origin arena; ordered diagnostics;
suppressed cascades; repair claims; and an explicit export policy.

Completeness uses the closed outcomes `complete`, `approximate`, and
`budget_limited`, with stable reasons, omissions, relevant counters, and
`not_claimed`, `locally_sufficient`, or certificate-backed `certified`
minimality. Empty results mean no findings only for their exact complete scope.
Cancellation aborts or produces an incomplete transport result and never
selects semantic output by wall clock.

Every primary origin has an authoritative document byte span and may have a
closed optional semantic anchor. Derived origins name an exact rule and ordered
input origins. Bounds, references, indexes, and acyclicity fail closed.
Diagnostic causes precede dependents; remaining order is document, byte span,
code, then stable identity. Suppressed cascades are explicit records rather
than fake emitted diagnostics.

Diagnostic and report identities use separate lowercase SHA-256 domains and
exclude prose, locale, snippets, editor coordinates, rank, timestamps, paths,
process data, prompts, models, and confidence. Human and machine views derive
from one typed record; prose is never parsed back into authority.

## Completeness, repair, and security boundary

Publish `anvl-diagnostic/1`, `anvl-diagnostic-report/1`,
`anvl-repair-claim/1`, and `anvl-semantic-completeness/2` as fail-closed
authority schemas. Facts use a closed typed value union. The canonical view
excludes snippets, credentials, tokens, secrets, absolute host paths,
environment values, prompts, conversations, model output, stacks, and process
details. Redacted views carry typed loss receipts and are neither
authority-bearing nor replay-complete. Rendering escapes control characters.

A repair claim separates automation class (`machine_safe`,
`requires_choice`, or `unsafe`), semantic impact (`preserving`,
`interface_change`, `behavior_change`, or `authority_change`), current state
(`ready`, `stale`, `unvalidated`, or `unavailable`), and evidence. Preview
operations are sorted, non-overlapping byte replacements bound to exact
document snapshots and original-byte hashes. M1E-001 does not write them.

`machine_safe + ready` is constructible only for a preserving repair when the
containing analysis and every required validation are complete, authority and
document preconditions are current, operations are valid, and the
repair-specific validator accepts them. Rank, wording, model confidence,
editor preference, or the presence of an LSP/SARIF fix cannot upgrade the
claim. Choice-bearing, behavior-changing, interface-changing, or
authority-changing repairs are never automatically applicable.

## Adapter and implementation boundary

LSP 3.18 and SARIF 2.1.0 are pure one-way projections. UTF-8 byte-to-editor
conversion is pinned to the exact synchronized snapshot and negotiated
encoding and fails rather than guessing. LSP data carries only ANVL locators;
resolution rechecks server-held state. SARIF fixes are omitted by default and
may include only ready machine-safe source replacements when explicitly
requested. Every projection declares deterministic information loss. Neither
format can be imported as ANVL authority or application permission.

Implement the contract in dependency-light safe Rust with checked builders,
deterministic validation and ordering, closed values, bounded counters,
data-minimized rendering inputs, and pure projection models. Do not add a JSON,
LSP, SARIF, async, telemetry, network, or unsafe dependency. Keep existing
phase-local diagnostic surfaces while adapting representative lexical, parser,
resolver, type/constant/pattern, ownership/access/effect/contract, semantic,
and verifier facts into the shared report.

## Migration, rollback, and reopen triggers

The bootstrap schemas have no accepted external compatibility promise.
Migration regenerates authority bindings and adapters into the new versions;
legacy fixtures may remain only where they test explicit migration. No upgrader
may invent missing causes, completeness, authority, or repair evidence.
Rollback restores the bootstrap schemas and removes the diagnostic crate while
marking M1E-001 incomplete; source, TSG, SSA, and executable semantics remain
unchanged.

Reopen if a simpler design passes every frozen obligation; report storage or
context dominates representative compiler cost; exact safe repairs are
impractically rare; adapter loss removes a required capability; redaction
prevents necessary local diagnosis; a causal-cycle, stale-state, limit, or
cross-host counterexample appears; mutations survive; M1E-003 must duplicate
the claim model; or measurements show that a universal claim/evidence graph is
both smaller and more useful.

This decision does not authorize the M1E-002 server protocol, M1E-003 patch
application, capabilities, approval, telemetry, universal evidence graph,
source changes, formal proof, security/privacy certification, real-user or
agent-productivity claims, production stability, or performance superiority.
