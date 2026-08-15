# Decision 0019: unify lifecycle changes as verified semantic transactions and move innovation gates earlier

- Status: accepted
- Date: 2026-08-10
- Scope: project-wide authority, design-frontier timing, agent protocol boundary,
  proof-application sequencing, and research architecture
- Core source semantics changed: no
- Owner authorization: the repository owner requested the project-wide course
  correction while explicitly preserving sound completed foundations

## Problem and preservation boundary

ANVL already specified deterministic authority, typed semantic graphs, typed
holes, structural patches, effects, capabilities, contracts, evidence,
supply-chain policy, migration, reproducible builds, and agent-independent
replay. A project-wide audit found that these were adjacent mechanisms rather
than one explicit architecture. It also found three concrete authority gaps:

1. the guide claimed `spec/conversation-traceability.json`, but the generated
   asset did not exist;
2. PRO-001 referenced `schemas/protocol-methods.schema.json`, but no generated
   registry schema existed and the method registry was only a string list; and
3. the guide said exact protocol payloads were already defined even though the
   typed semantic graph, incomplete-program behavior, transaction format, and
   M1E protocol experiment remain unresolved.

The audit did **not** find a reason to rewrite the Rust Stage-0 bootstrap,
authority generator, deterministic runner, source model, lexer, full-fidelity
tree, parser, formatter, incremental reparse, or hermetic resolver. They remain
the conservative foundations and controls for later experiments. An accepted
decision or implementation is reopened only by concrete incompatible evidence,
not by a desire to make every subsystem novel.

## Chosen architecture boundary

ANVL's unifying research thesis is:

> Humans and optional agents propose capability-safe, evidence-carrying
> semantic transactions outside a small deterministic kernel; only the kernel
> validates obligations and authorizes atomic application.

This is an architecture boundary rather than a claim that the final wire
format, type system, memory model, or proof technique has been selected.
`spec/semantic-transaction-model.json` records the common lifecycle scopes,
phases, obligation domains, discharge modes, states, fields, invariants, and
frontier identities.

A semantic transaction has exact authority and base preconditions, intent,
change payloads, declared effects, requested capabilities, affected targets,
impact, obligations, evidence, rollback, validation result, and approval. It
moves through propose, validate, and apply. Validation uses complete
deterministic state; a budget-limited result cannot authorize apply; application
is atomic; unknown authority fields fail closed; unresolved obligations remain
explicit; and an agent or proposer cannot authorize itself.

The shared obligation fabric is a vocabulary, not one universal solver. It
covers types, effects, access, contracts, resources, interface evolution,
unsafe/FFI, packages and supply chain, builds, deployment, and authority. Each
domain's experiment decides which discharge modes are sound: static checking,
mechanized proof, independent semantics, translation validation, conformance
testing, checked runtime guards, or required human approval.

Existing `spec/rule-obligations.json` remains the registry of specification
conformance obligations. It is not silently repurposed as program-state or
transaction evidence. The M1B/M1C/M1E experiments must define the relation and
exact instance schemas before public compiler or protocol types are frozen.

## Alternatives and why they remain controls

The audit retained three alternatives for later experiments:

- feature-by-feature machine records keep each subsystem locally simple but
  cannot answer cross-lifecycle questions such as the transitive capability
  delta of a dependency plus source plus deployment change;
- agent judgment inside the trusted boundary may be flexible but is
  non-replayable, provider-dependent, and unable to grant authority safely; and
- one universal proof system would be uniform but would force unrelated type,
  resource, supply-chain, deployment, and human-approval claims into an
  inappropriate proof model.

The selected obligation fabric preserves local validators and evidence while
standardizing how their claims are carried, composed, explained, and gated.
The feature-by-feature design remains the implementation-cost control in every
transaction experiment.

## Research basis and limits

The course correction is supported by primary or project-owner sources, with
their limits retained:

- [Proof-Carrying Code](https://people.eecs.berkeley.edu/~necula/ISSS02/)
  demonstrates that an untrusted producer can supply evidence checked by a
  smaller consumer-side verifier. It does not imply that all ANVL obligations
  are proof-carrying or that human authority can be automated.
- [Hazel](https://hazel.org/) gives incomplete programs static and dynamic
  meaning and reports typed-hole integration with language models. ANVL build
  mode still rejects holes, and live execution requires its own safety,
  capability, resource, and usability experiment.
- [Unison's content-addressed code model](https://www.unison-lang.org/docs/the-big-idea/)
  motivates separating exact content identity from human names. It does not
  establish ANVL's evolution/lineage identity or package compatibility model.
- [Scala capture checking](https://docs.scala-lang.org/scala3/reference/experimental/capture-checking/index.html)
  shows type-level tracking of captured capabilities. Its experimental Scala
  surface is not an end-to-end build, agent, runtime, and deployment authority
  model.
- [MLIR](https://arxiv.org/abs/2002.11054) supports progressive,
  domain-specific intermediate representations rather than requiring one
  immediately universal graph. It does not select ANVL's FSG schema.
- [Semantic patches](https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ECOOP.2019.22)
  show that meaning-aware transformations can express and automate API changes.
  They do not provide ANVL's authority, capability, or proof obligations.
- [Perceus](https://www.microsoft.com/en-us/research/publication/perceus-garbage-free-reference-counting-with-reuse-2/)
  and [Spegion](https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ECOOP.2025.15)
  demonstrate serious non-Rust memory-management candidates. Neither is
  promoted; they justify comparing ownership/memory architecture before M1B
  fixes public ownership state.

This review was performed by one agent using visible evidence. It does not
claim novelty priority, formal soundness, human usability, multi-model
consensus, or product-market fit. Those remain executable frontier questions.

## Earlier innovation gates

The design ledger adds explicit frontiers for:

1. a common obligation representation before M1B-002 promotion and M1B-008;
2. ownership/memory architecture before M1B-006 and M1B-007;
3. semantic content and evolution identity before M1C-001 public hashes;
4. incomplete-program semantics before M1E payloads and executable holes;
5. semantic-transaction payloads before authority-bearing M1E operations;
6. source-to-deployment capability lineage before M1E apply;
7. universal versus dialect-family FSG architecture before migration schemas;
8. profile/runtime composition before stable alternate storage/runtime packs;
9. paired human/agent usability before productivity claims; and
10. one early adoption vertical before broad proof-application investment.

At activation, every difficult-to-reverse frontier compares a conservative
baseline, serious established alternatives, and at least one first-principles
or synthesized candidate. Search may propose designs but cannot alter frozen
hard constraints, evaluators, authority, or owner promotion.

M1B-002's bounded bidirectional design remains the conservative checking
baseline and is not discarded. Its owner promotion remains pending until the
shared-obligation and semantic-identity boundary is tested. The M6 Core-1 lab
continues, but it no longer postpones memory/access architecture questions that
would already be fixed by M1B.

## Early vertical proof and stopping rule

M1C-003 adds a verified-change CLI over one hermetic workspace and at least
twelve frozen repair, refactor, and typed-hole tasks. It exercises propose,
validate, apply, replay, obligation reporting, stale/unauthorized rejection,
capability deltas, and source/text-patch versus semantic-transaction
measurement without requiring JSON-RPC or an AI runtime.

The proof passes only when accepted changes check and pass task tests, seeded
invalid/stale/unauthorized changes are rejected, evidence hashes reproduce on
supported Windows and Linux hosts, budget-limited validation cannot apply, and
all measured outcomes and failures are published. It need not demonstrate an
ANVL advantage on its first run. If the common transaction model adds no
measurable correctness, explanation, authority, replay, or workflow value over
the feature-by-feature control, keep the local mechanisms and revisit the
unifying public format rather than expanding it.

## Consequences

The authority generator now produces the missing traceability file, a
fail-closed schema for it, a structured protocol method registry and schema,
and the semantic-transaction model and schema. The protocol registry explicitly
marks exact request/result schemas deferred to M1E-002, eliminating the earlier
false readiness claim without inventing premature wire semantics.

Decision 0017's risk-tiered review policy gains an innovation policy and the
new frontiers. The guide and backlog move the relevant experiments before their
latest safe architectural points and move one thin proof application to M1C.
All exact semantic and public-interface choices remain separately owner-gated.
