# Decision 0020: layer content-verified obligations over dual semantic identity

- Status: accepted
- Date: 2026-08-14
- Scope: M1B-002A shared obligation representation, exact semantic content
  identity, logical names, public-interface fingerprints, compatibility,
  evolution lineage, and their boundary with M1B-002
- Core source semantics changed: no
- Experiment: `obligation-identity-001`
- Owner authorization: the repository owner approved this decision as proposed
  on 2026-08-14

## Outcome

Adopt two related but separate architecture boundaries.

First, keep each domain's compact native checks and validator as the source of
truth. At composition, persistence, replay, or trust boundaries, adapt their
results into immutable, typed, content-verified **obligation envelopes**. A
small deterministic composer validates the envelope's exact subject, domain,
schema, validator and policy versions, evidence descriptors, authority base,
causal prerequisites, state, completeness, rollback, and requested apply
transition. It does not reinterpret or replace domain soundness.

Second, maintain distinct identity layers:

1. exact canonical semantic content identity;
2. human-facing package, module, declaration, and alias names;
3. compiler-private session IDs, interners, caches, and incremental keys;
4. a public-interface fingerprint over the exact governed public projection;
5. an independently checked compatibility judgment; and
6. an immutable lineage identity connected by explicit successor evidence.

A rename changes discovery metadata, not exact content. Changed content always
gets a new exact identity. It remains in the same intended lineage only when a
successor record binds the exact predecessor and successor, governing policy,
compatibility or migration evidence, authority, and approval. Lineage never
asserts behavioral equality, and compatibility never follows merely from a
name, version number, shared lineage, or agent proposal.

This is an architecture selection, not an exact public schema. The canonical
bytes, recursive-component algorithm, hash policy, signature mechanism,
compatibility relations, successor payload, storage API, transaction payload,
and protocol wire format remain separately gated before M1C or M1E publishes
them.

## Preserved type-checking boundary

Decision 0018's bounded bidirectional checker remains the conservative
M1B-002 implementation design. It keeps `CanonicalType`, invocation-scoped
inference variables, hole obligations, diagnostic-backed error poison,
interning, and caches distinct.

M1B-002 may later adapt a complete canonical type judgment into the common
obligation boundary, but its call-local substitutions, work counters,
allocation identity, caches, and incomplete private state do not enter an
envelope or public identity. The adapter is downstream of the hot-path domain
validator. No common graph, proof term, serializer, or cryptographic operation
is required for every local type-checking step.

Repository-owner acceptance of this decision and Decision 0018 now authorizes
the focused M1B-002 authority patch and red-green implementation. It does not
authorize a stable public obligation format, TSG identity format, binary ABI,
semantic-transaction payload, package identity, or agent protocol.

## Pre-registration and executable comparison

The manifest, research protocol, and 42 visible hard scenarios were frozen
before candidate capability encoding, expanded research synthesis, evaluator
implementation, or scoring. The dependency-free model evaluated four
obligation designs, four identity designs, and all sixteen pairings.

| Obligation candidate | Hard cases | Modeled operations | Record-byte proxy | Result |
| --- | ---: | ---: | ---: | --- |
| Feature-local records | 7 / 18 | 80 | 304 | Retain behind adapters; reject as the cross-domain representation |
| Typed evidence graph with registry keys | 15 / 18 | 178 | 736 | Reject as proposed: retrieved evidence is not independently content-verifiable |
| Universal proof calculus | 10 / 18 | 454 | 1280 | Retain as a discharge mode; reject as the universal transport |
| Content-addressed obligation envelopes with domain adapters | 18 / 18 | 214 | 928 | Recommend |

| Identity candidate | Hard cases | Modeled operations | Record-byte proxy | Result |
| --- | ---: | ---: | ---: | --- |
| Logical names | 0 / 16 | 45 | 112 | Retain for discovery; reject as exact semantic identity |
| Exact content only | 8 / 16 | 122 | 256 | Retain as the exact layer; incomplete for compatibility and succession |
| Compiler-private IDs plus public fingerprints | 8 / 16 | 138 | 288 | Retain for implementation and interfaces; incomplete for names and lineage |
| Exact content plus explicit lineage | 16 / 16 | 170 | 496 | Recommend |

Only the recommended pair passes all eight composition scenarios. Across all
axes, the replay covers 264 candidate/scenario rows. The model is deliberately
transparent: a scenario lists required capabilities and every candidate lists
the capabilities and cost parameters it claims. The checker detects changed
inputs, missing rows, nondeterministic replay, weak research coverage, and a
changed recommendation.

The operation and byte counts are architecture proxies, not optimized Rust
measurements. Their purpose is to expose relative boundary shape after hard
constraints—not to manufacture a performance win. The first production corpus
must measure compiler time, memory, allocations, persisted bytes, invalidation,
and review cost before accepting defaults or mandatory persistence.

## Research synthesis

Thirty primary, official, first-party, or local authoritative sources cover ten
pre-registered strata.

- Proof-carrying code, Lean, CompCert, and translation validation show several
  ways a complex producer or transformer can emit results checked by a smaller
  consumer. They also show why proof techniques remain domain-specific rather
  than one automatic answer for all obligations.
- in-toto, DSSE, SLSA, RATS, W3C Verifiable Credentials, Macaroons, and TUF
  distinguish subjects, typed claims, evidence, authentication, authorization,
  freshness, appraisal policy, delegation, thresholds, status, and replay.
  A signature or fluent explanation is never itself truth or permission.
- OCI descriptors, Nix, Dhall, CID, Git, and Unison demonstrate practical
  content addressing, typed/domain-qualified digests, dependency closure,
  semantic normalization, immutable content, separate names, and the need for
  hash-agility planning.
- rustc and GHC demonstrate stable private fingerprints and dependency-aware
  incremental reuse; Swift and SemVer demonstrate that interface, ABI, source,
  and declared compatibility are different promises.
- W3C PROV and Unison update workflows treat revision or update as a relation
  between distinct immutable entities. Neither makes succession equivalent to
  compatibility or authority.

The sources support the components, not the combined ANVL architecture's
formal soundness, novelty, performance, usability, or adoption. Those remain
future executable questions.

## Minimum representation boundary

The future authority patch should preserve these categories without yet fixing
one JSON or binary layout:

- `DomainObligation`: compact validator-native claim and causal state;
- `SubjectDescriptor`: identity domain, schema version, hash algorithm, digest,
  and optional size/type facts for exact canonical semantic content;
- `EvidenceDescriptor`: typed content descriptor plus exact subject, validator,
  policy, authority, completeness, and replay-context bindings;
- `ObligationEnvelope`: immutable composition record carrying claims, causal
  edges, evidence descriptors, states, explanations, and validation result;
- `NameBinding`: separately authorized mapping from a human name to exact
  content or a lineage head;
- `InterfaceFingerprint`: domain-separated digest of the governed public
  semantic projection;
- `CompatibilityResult`: validator- and policy-bound judgment about a specific
  before/after pair and compatibility class; and
- `SuccessorEvidence`: immutable before/after relation within a lineage,
  carrying exact subjects, compatibility/migration evidence, authority, and
  approval.

Unknown domains, versions, algorithms, evidence modes, authority fields, or
apply states may be preserved as untrusted transport data only when the future
protocol explicitly permits that. They cannot discharge an obligation or
authorize apply. Cyclic discharge dependencies, stale subjects, incomplete
validation, revoked or expired authority, and proposer-supplied approval fail
closed.

Content addressing uses canonical *semantic* bytes, not raw source text. The
identity states exactly which governed representation was hashed; it does not
claim that two different identities have different observable behavior or that
one identity is safe. Recursive semantic components require a deterministic
SCC/canonicalization experiment before public identities are accepted.

## Alternatives retained

Feature-local records remain the default internal implementation. They are the
rollback path if the shared boundary adds no measured cross-domain value.

A typed evidence graph remains a viable storage or query view. If each external
evidence reference is upgraded from a trusted registry key to a typed,
algorithm-qualified content descriptor, it converges on the recommended
envelope boundary rather than remaining a distinct losing design.

Mechanized proofs remain an important evidence mode for types, contracts,
optimizations, independent semantics, and other formalizable domains. They are
not forced onto human approval, runtime observation, supply-chain attestation,
or rollback planning.

Logical names, versions, stable compiler paths, and fingerprints remain useful
for discovery, compatibility communication, and incrementality. They simply do
not carry all meanings under one identifier.

## AI-agent, security, and efficiency consequences

An agent may propose obligation, compatibility, or successor records, but it
cannot choose the governing policy, validate its own evidence, satisfy required
approval, or apply a transaction. Deterministic tools expose exact missing and
rejected claims so agents and humans receive the same bounded facts.

Content descriptors make stale or substituted evidence detectable and permit
deduplication, offline replay, and independent retrieval. They do not remove
the need for signatures where origin matters, TUF-like freshness and revocation
where authority changes, privacy minimization, resource budgets, or
domain-specific validation.

The layered boundary avoids cryptographic hashing, graph construction, and
serialization on every type operation. Envelope creation occurs only when a
result crosses a composition, persistence, replay, cache, package, build,
deployment, or authority boundary. Representative profiling may move or remove
those boundaries before they become public.

## Verification and validity limits

- Manifest and schema validation fail closed.
- Thirty sources cover all ten frozen research strata with at least three
  sources per stratum and explicit cautions.
- Eighteen obligation, sixteen identity, and eight pair scenarios replay twice
  identically; all input and row-set hashes are checked.
- The repository gate runs the experiment with PowerShell standard facilities
  and no dependency installation.
- Windows and Linux/WSL must reproduce before M1B-002A is recorded complete.

Visible holdouts, capability declarations, and a single-agent implementation
can overfit. This experiment is not a formal proof, production benchmark,
human study, multi-model replication, or complete threat analysis. M1B-002,
M1C, M1E, and the early vertical proof must add independent implementations,
generated and mutated adversaries, representative repositories, and measured
human/agent outcomes at their recorded gates.

## Promotion, rollback, and revisit triggers

Repository-owner approval was recorded on 2026-08-14. The architecture-selection
frontiers are satisfied, while exact production and public encodings remain
subject to the staged implementation and later gates:

1. M1B-002 promotes and implements bounded bidirectional checked types with a
   private domain-obligation boundary and no public envelope schema.
2. M1C-001 compares exact canonical definition/SCC/interface encodings and
   implements only the approved identity layers.
3. M1C-003 tests envelope and successor concepts in the frozen verified-change
   vertical before M1E publishes authority-bearing payloads.
4. M1E-002 decides exact transaction and protocol schemas only after the
   incomplete-program and capability-lineage experiments.

Rollback keeps domain validators, canonical type bytes, ordinary names, and
private compiler fingerprints while removing the common envelope or public
lineage relation. Reopen this decision when:

- a domain cannot preserve its soundness or explanation through an adapter;
- exact content cannot be canonicalized within deterministic resource bounds;
- recursive identity or hash migration cannot be implemented safely;
- the vertical proof shows no correctness, rejection, replay, explanation,
  invalidation, deduplication, or workflow benefit over feature-local records;
- profiling shows unacceptable compiler, storage, network, or review cost; or
- independent implementation, formal review, adversarial testing, or user
  evaluation finds a material failure in the frozen model.
