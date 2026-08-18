# M1E-001 proposal: bounded diagnostic reports and verified repair claims

## Decision requested

Approve an ANVL-native, transport-neutral diagnostic report as Decision 0032,
with explicit completeness and verified repair claims, plus one-way LSP 3.18
and SARIF 2.1.0 adapters. Approval authorizes the exact M1E-001 authority and
production boundary below. It does not authorize the M1E-002 service protocol,
M1E-003 patch application, agent authority, telemetry, or a new source feature.

## Why the bootstrap schema cannot be implemented honestly

The current `anvl-diagnostic/0.4.1` schema is useful scaffolding, but it is not
the guide's promised diagnostic contract:

1. It requires `primary.node_id`, although invalid UTF-8, BOM, bare CR, early
   lexer limits, and some parser failures exist before semantic nodes.
2. It has no `related`, `causal_chain`, or `suppresses` fields even though
   DIA-001, DIA-002, TYP-009, and guide section 16 require those facts.
3. Its arbitrary fact values mix semantic facts with presentation and have no
   data-minimization or redaction policy.
4. A repair has an intent class and impact, but no exact authority, document,
   target, operation, or validation preconditions. It cannot distinguish a
   safe repair design from a repair that is currently stale or unvalidated.
5. `semantic-completeness/1` is boolean, while DIA-004 requires `complete`,
   `approximate`, or `budget_limited`, bounded work, and honest minimality.
6. Independent flat items cannot say which document, phases, roots, or budgets
   were analyzed; an empty truncated response could be mistaken for no errors.

Using LSP alone would move authority to editor coordinates and opaque `data`.
Using SARIF alone would move an incremental compiler service into a large
run-oriented interchange model whose fix objects do not prove applicability.
Stuffing every missing ANVL field into either extension recreates an ANVL-native
schema less explicitly.

## Proposed authority boundary

### One immutable report

Publish `anvl-diagnostic-report/1` as the unit returned by a compiler analysis.
It contains:

- a domain-separated report identity;
- the exact specification-graph, rule-set, diagnostic-registry, schema, and
  language-edition hashes;
- document identity, nonnegative document version, and exact content hash;
- analysis mode, requested phases and roots, and the semantic view level;
- positive caller limits and checked work-used counters;
- report-level completeness and omission summaries;
- a bounded deduplicated origin arena;
- ordered diagnostics, suppressed-cascade records, and repair claims; and
- an export policy identifying the canonical, presentation, redacted, LSP, or
  SARIF view.

The whole report is validated before publication. Unknown schema versions,
fields, enum values, hashes, references, indexes, cycles, limits, or conflicting
identities fail closed. A failed builder publishes no partially authoritative
report. A budget-limited builder may publish a valid report only when the whole
report says `budget_limited` and names the omitted scopes it can know; it never
means that no additional diagnostic exists.

### Completeness is scoped and three-state

Use the same closed outcome vocabulary for report analysis, causal explanation,
constraint minimization, and repair search:

- `complete`: all work in the exact requested scope finished within declared
  deterministic limits;
- `approximate`: the computation finished but intentionally returned a bounded
  sufficient result rather than a certified optimum; and
- `budget_limited`: declared deterministic work or output limits prevented
  completion.

Every outcome records a stable reason, relevant limit and used count when
applicable, omitted or unresolved summary, and one minimality claim:
`not_claimed`, `locally_sufficient`, or `certified`. `certified` requires a
named checked certificate kind. Wall-clock cancellation and client disconnect
abort or produce an explicit incomplete transport response; they do not choose
ANVL semantic results.

An individual approximate explanation does not make a fully validated repair
unsafe by itself. Automatic applicability nevertheless requires the containing
analysis scope and all repair-required validations to be complete.

### Origins and causality

Each primary origin always contains an authoritative document byte span. It may
add one closed semantic anchor:

- none for byte-only source failures;
- syntax item/node;
- expression or binder identity;
- declaration ordinal or stable symbol;
- exact semantic subject; or
- internal verified operation identity for non-source failures.

Origins can point to existing TSG provenance records but never enter semantic
identity themselves. Derived origins name an exact rule and ordered input
origins. The arena is deduplicated, index-checked, acyclic for derivation, and
bounded by origin, edge, depth, and byte limits. Language cycles such as a
constant-dependency cycle are typed diagnostic facts, not illegal provenance
cycles.

Each diagnostic records code, severity, phase, category, exact governing rule
IDs, primary origin, related origins with typed roles, typed facts, causal
diagnostic IDs, explanation status, and repair IDs. Causes must precede their
dependents in the final order. Suppressed cascades are separate bounded records
containing the would-be code and origin plus the emitted causal diagnostic ID;
an omitted diagnostic is not assigned a fake emission ID.

Ordering is causal dependency first, then authoritative document identity and
byte start/end, stable code, and diagnostic ID. The record rejects unresolved
causal references. Semantic diagnostic cycles are represented as facts rather
than cycles between emitted diagnostics.

### Identity and presentation

The report and diagnostic IDs are lowercase SHA-256 descriptors with distinct
domain separators. A diagnostic identity binds the authority context, exact
snapshot content hash, code, phase, governing rules, primary anchor, canonical
typed authority facts, and causal identities. It excludes timestamp, process,
allocation order, host path, source snippet, localized prose, editor range,
rank, model/provider, prompt, and confidence.

Human output and machine output derive from the same record. Presentation uses
a stable message-template identity and typed arguments; a renderer may produce
localized prose and excerpts under an explicit policy. Rendered prose is never
parsed to recover facts, edits, or authority and does not affect identity.

### Typed facts and data minimization

Replace unconstrained fact values with a closed value union sufficient for the
current producers: boolean, checked integer, stable text token, diagnostic code,
token kind, canonical type, effect set, access mode/place, symbol, exact subject,
origin reference, variant witness, limit fact, and ordered lists of those closed
values. Each fact kind defines which value form it accepts.

The canonical authority view contains no source snippet, credential, access
token, key, connection string, environment value, absolute host path, prompt,
conversation, or model output. Presentation and export views declare a policy
ID. Redacted values use typed redaction tokens and record the affected field,
reason, and whether replay information was lost. A redacted view is never
authority-bearing or replay-complete. Renderers escape control characters and
cannot turn diagnostic data into additional records or terminal control.

Internal compiler errors expose a stable incident identity and safe phase/rule
context, not process stacks, local paths, commands, environment, or secrets.

## Verified repair claims

A diagnostic has zero or more real repair claims; `none` is not a fake repair.
Each claim separates four concepts:

1. **Automation class:** `machine_safe`, `requires_choice`, or `unsafe`.
2. **Semantic impact:** `preserving`, `interface_change`, `behavior_change`, or
   `authority_change`.
3. **Current state:** `ready`, `stale`, `unvalidated`, or `unavailable`.
4. **Evidence:** exact preconditions, bounded operations, required validations,
   completed validation receipts, and deterministic rank evidence.

An M1E-001 repair operation is a preview only: replace one authoritative byte
range with canonical UTF-8 bytes in a named document snapshot. Insert and delete
are zero-width and empty-replacement special cases. Operations must be sorted,
non-overlapping, within bounds, and bind the original replaced-byte hash.
Multi-document previews may be represented, but M1E-001 cannot write them.
Structural operations, rename closure, isolated workspace validation, capability
deltas, approval, atomic application, and rollback remain M1E-003.

Every claim binds:

- the report authority hashes;
- document identity, version, and content hash for each affected document;
- target origin plus node content hash or exact subject when one exists;
- original bytes for every replacement by hash;
- the declared automation class and semantic impact;
- required checks drawn from parse, analyze, build, no-new-effects,
  public-API-unchanged, behavior-equivalence where available, and named tests;
  and
- immutable validation receipt hashes, outcome, completeness, and checked
  authority/base state.

`machine_safe + ready` is constructible only when impact is `preserving`, the
report and every required validation are complete, all exact preconditions are
current, operations are valid and non-overlapping, no unresolved obligation or
new effect/API change remains, and the repair-specific validator accepts it.
Rank, model confidence, editor preference, SARIF fix presence, or human wording
cannot upgrade this state.

Choosing a fallback, branch, value, behavior, public type, effect/`panic`
authority, unsafe authority, package, or owner policy is at least
`requires_choice`; an interface, behavior, or authority change can never be
`machine_safe`. `unsafe` means the compiler knows the preview violates a policy
or lacks a safe validation route and it is never automatically applicable.

## Adapter contracts

### LSP 3.18

M1E-001 tests a pure projection but does not implement the server. M1E-002 must
pin the exact 3.18 revision because the current 3.18 source still describes the
line as under development.

The adapter converts authoritative UTF-8 bytes to the position encoding
negotiated for the exact synchronized snapshot. Invalid boundaries, invalid
UTF-8, missing snapshot text, overflow, or stale versions fail conversion rather
than guessing. It maps code, severity, message, range, and related information,
and places only a small ANVL report/diagnostic/snapshot locator in opaque
`Diagnostic.data`.

Code actions are returned unresolved with ANVL IDs. Resolution rechecks the
server-held report and current preconditions. LSP `isPreferred` reflects rank
only; it never means safe. LSP output loses ANVL byte authority, full causal and
completeness metadata, proof receipts, and redaction receipts unless a separate
ANVL method is used. Client-supplied LSP objects are never imported as ANVL
authority.

### SARIF 2.1.0

The exporter maps stable code/rule identity, safe message, physical and logical
locations, related origins, bounded causal paths, stable partial fingerprints,
tool/run provenance, and redaction tokens. By default it omits fixes. An explicit
export option may include only `machine_safe + ready` source replacements, with
ANVL snapshot and authority locators in versioned properties and a warning that
external application is not an ANVL validation or authorization receipt.

Every export records a deterministic loss ledger. SARIF inputs and SARIF fixes
cannot reconstruct an authority-bearing ANVL report or grant application
permission.

## Production shape, TDD, and limits

After owner approval:

1. Add a dependency-free, safe-Rust `anvl-diagnostic` crate containing closed
   value types, checked builders, deterministic validation and ordering,
   completeness and repair-state computation, data-minimized rendering inputs,
   and pure LSP/SARIF projection models. It may reuse existing ANVL digest and
   coordinate types but no JSON, LSP, SARIF, async, telemetry, or network
   dependency.
2. Publish fail-closed `anvl-diagnostic/1`, `anvl-diagnostic-report/1`,
   `anvl-repair-claim/1`, and `anvl-semantic-completeness/2` authority schemas.
   The nested schemas remain replaceable behind the versioned report boundary.
3. Normalize representative source, parse, resolver, type/constant/pattern,
   ownership/access/effect/contract, semantic, and verifier facts without
   deleting their current phase-local test surfaces.
4. Freeze a governing test first: a report containing byte-only invalid UTF-8,
   a poisoned type cascade, an approximate explanation, one truly safe marker
   repair, one choice-bearing effect repair, and stale/hash-substituted variants.
   The same focused command must fail before the crate exists and pass after the
   minimum implementation.
5. Exercise all 48 frozen cases and kill all 30 mutations, add property and
   metamorphic tests for permutation, presentation changes, localization,
   redaction, and adapter round-trips, and record exact red and green commands.
6. Measure validation/order/adapter time, retained records/edges/bytes, canonical
   and projected response sizes, context bytes, and hostile-limit behavior.
7. Reconcile schemas, rules, obligations, generated authority, conformance,
   guide, frontier, task/evidence, hashes, and status; reproduce canonical
   artifacts on Windows and locked/offline Ubuntu/WSL before completion.

Initial caller limits cover documents, diagnostics, origins, derived edges,
causal links, suppressions, typed facts, repairs, operations, validations,
message arguments, nesting depth, canonical bytes, and projected bytes. Counters
use checked arithmetic and charge before growth. Default numeric values are
measured implementation policy, not language semantics.

The selected M1E-001 production design adds no new third-party dependency,
network service, telemetry path, unsafe code, or ambient workspace authority.

## Material tradeoffs

- The native report duplicates some fields that LSP and SARIF already have, but
  keeps semantic authority, stale-state checks, and completeness independent of
  transport.
- Exact repair proof is more conservative than rustc/Clang suggestion labels;
  fewer fixes will be automatically applicable, but false automation is the
  more damaging failure.
- A compact causal arena is richer than a flat list but much smaller than the
  universal claim/evidence graph. It preserves a path to the latter without
  freezing that ontology prematurely.
- Typed facts and data minimization require emitter adapters and may omit
  convenient raw source context. Renderers can request policy-scoped excerpts
  without placing them in authority or identity.
- Report-level completeness makes empty and partial results honest, at the cost
  of a required envelope around diagnostics.
- LSP and SARIF projections are intentionally lossy. This avoids pretending that
  lowest-common-denominator formats can carry ANVL authorization or proof.
- A new internal crate and schema versions add code and migration work, but keep
  the phase crates, transports, and future transaction implementation from
  depending on each other.

## Migration, rollback, and reopen triggers

The bootstrap schemas have no accepted external compatibility promise. Regenerate
authority bindings and adapters into version 1/2; retain frozen legacy fixtures
only for migration tests. Do not write an automatic upgrader that invents missing
causes, completeness, or repair evidence. Rollback restores the bootstrap schema
and leaves M1E-001 incomplete; source, TSG, SSA, and executable semantics are
unchanged.

Reopen the design if representative reports make the arena or schemas dominate
compiler memory/context cost; a simpler flat design passes every frozen
obligation; exact safe repairs are impractically rare; LSP/SARIF mapping loses a
required editor/static-analysis capability; redaction prevents necessary local
diagnosis; a causal cycle or stale-state counterexample appears; mutations
survive; cross-host identities diverge; M1E-003 cannot consume the claim without
duplication; or obligation-fabric measurements show the universal claim/evidence
graph is both smaller and more useful.

This proposal does not claim formal proof, global-minimal explanations,
exhaustive repair correctness, real-user benefit, agent productivity, privacy or
security certification, production stability, or performance superiority.
