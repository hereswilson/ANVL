
<!-- Canonical agent-readable rendering of the same governing content as the DOCX. -->
<!-- Unified Guide version 0.4; frozen Core-0 source semantics version 0.3.1; companion machine assets version 0.4. -->

LANGUAGE DEVELOPMENT STANDARD

# AI-Native Versatile Language

## Unified Development Guide v0.4 and Core-0 Specification v0.3.1

One authoritative development contract for humans, coding agents, research agents, interpreters, and optimizing backends

| Status | Value |
| --- | --- |
| Release status | Development Candidate - Core-0 hardened and normative; semantic migration, lean-runtime, domain-qualification, and adoption standards integrated; their implementations remain evidence-gated |
| Version / date | Guide 0.4 / Core source semantics 0.3.1 / extension schemas 0.4 / 27 July 2026 |
| Supersedes | Unified Development Guide v0.3.1 and every earlier design-basis or implementation-candidate guide |
| Primary readiness target | M0 through Core-0 M1F, followed by portable/native backends, semantic-migration substrate, lean-runtime baselines, and evidence-qualified domain pilots |
| Not yet claimed | Production stability, production-grade automatic translation, stable native ABI, complete standard library, verified optimizing compiler correctness, or support for every named domain |
| Companion artifact | ANVL Unified Implementation Kit v0.4, generated from the same authority graph as this guide |
| Specification graph hash | `sha256:f08de8b97907171748060d89c46181658d6d8f109fcb81325ae1c6b89158163d` |
| Rule-set hash | `sha256:843e8c0a9a8e7754ad8f2ca99c523d4055cd9acdb33e2798546b5cf05b537d90` |
| Semantic-configuration hash | `sha256:aa9cd3712504424ecaecd9769217823922c1a84c2fb18e4707b0a33dfcb0f3e8` |

| Unified readiness claim: this document and the companion authority graph form one governed specification system. The prose is the human rendering; the machine graph, generated registries, schemas, grammar, obligations, and fixtures make the same decisions executable. Neither implementation behavior nor AI-generated text may silently become language law. |
| --- |

ANVL is pronounced "anvil." The design, evidence, and conformance process take precedence over branding.


## Front matter

### Document authority and normative vocabulary

Core-0 requirements use MUST, MUST NOT, SHOULD, SHOULD NOT, and MAY in the BCP 14 sense when those words appear in capitals. [R4] [R5] Each normative rule has a stable rule ID and an entry in the machine-authoritative specification graph. Illustrative examples are non-normative unless a linked conformance obligation states otherwise.

The authority model is deliberately singular. `spec/spec-graph.json` identifies the exact normative rule set, grammar, operator registry, constant-evaluation rules, resource model, semantic schemas, diagnostics, and conformance obligations for this release. The DOCX and Markdown are generated human renderings of those assets plus architecture and process material. If a generated rendering disagrees with the authority graph, the build fails and the release is invalid; implementation behavior is never an additional source of semantics.

The order of authority is:

1. the signed/versioned specification graph and the exact normative assets it hashes;
2. accepted specification patches that regenerate that graph;
3. generated human renderings and generated conformance material;
4. implementation behavior, which may demonstrate a defect but cannot define a new rule.

Authority-bearing schemas for semantic nodes, patches, target descriptions, capabilities, executable manifests, and package metadata fail closed on unknown semantic or authority fields. Presentation-only diagnostic extensions may be negotiated as forward-compatible optional fields.

### What “implementation ready” means here

| Question | v0.4 answer |
| --- | --- |
| Can a team write a deterministic lexer and parser? | Yes. Encoding, tokens, grammar, precedence, disambiguation, and bounded recovery obligations are frozen for Core-0. |
| Can two teams build type checkers with the same acceptance boundary? | For the Core-0 feature set, yes in principle. Operator typing, constant evaluation, ownership/access, effects, matching, and conversions are now explicitly covered. Independent implementation testing is still required. |
| Can programs be executed without guessing evaluation behavior? | Yes for Core-0. Strict evaluation, short-circuiting, checked arithmetic, panic unwinding, drop order, resource assumptions, matching, text, arrays, and constants are specified. |
| Can an AI agent receive stable compiler feedback? | The transport-independent method surface, authority classes, semantic-transaction invariants, and design gates are specified. Exact request/result payloads and an implemented service remain M1E deliverables and are not claimed by the bootstrap authority. |
| Can optimized/native backends be called conforming immediately? | No. M2 conformance requires source/SSA agreement plus a second independently implemented or mechanized semantic oracle. |
| Can existing programs be translated automatically today? | The semantic migration architecture, statuses, manifests, and evidence gates are specified. Production-grade translators remain implementation work and may claim only the fidelity proven for their source-language subset. |
| Is small, fast, and simple now an enforceable goal? | Yes as a development policy: runtime tiers, pay-for-use linkage, footprint baselines, release budgets, cost attribution, and a language-complexity budget are normative. Their numerical baselines are established by implementation evidence. |
| Is the whole long-term language ready? | No. Traits, first-class references, unsafe/FFI, concurrency, managed graphs, macros, reflection, and stable ABI remain gated research areas. |

### Contents

1. Part 0 - Agent execution contract and operating model

1. Part I - Research-grounded decisions and freeze boundary

1. Part II - Core-0 normative source language

1. Part III - Semantic representation, diagnostics, and agent protocol

1. Part IV - Reference implementation and conformance

1. Part V - Deferred design, governance, and release gates

1. Part VI - Unified architecture, profiles, and runtime modes

1. Part VII - Platform, target, backend, ABI, and portability model

1. Part VIII - Bootstrap, self-hosting, and reproducible builds

1. Part IX - Compiler, runtime, toolchain, package, and ecosystem engineering

1. Part X - Agentic language-design laboratory and experimental governance

1. Part XI - Development roadmap, work breakdown, release gates, and risk control

1. Part XII - Research basis, source-to-practice matrix, and prior decisions

1. Part XIII - Semantic migration, lean runtime, domain qualification, and adoption

1. Appendices - EBNF, diagnostic catalog, schemas, references, decision traceability, and templates

## Part 0 - Agent Execution Contract


## 0.1 Purpose and authoritative answer

This guide supports human-led and agent-led implementation. Agents MUST operate through small machine-readable context bundles, rule-linked tasks, deterministic tools, and executable acceptance gates. Loading a large prose document into a model and asking it to build the language is explicitly not the development method.

| Question | Authoritative answer |
| --- | --- |
| Is there one development guide? | Yes. This document is the human governing guide, generated and checked against one machine-authoritative specification graph. |
| Is the DOCX or Markdown alone sufficient? | No. The authority graph, rules, registries, schemas, grammar, obligations, fixtures, and evidence manifests make the guide executable. |
| Can implementation behavior resolve an ambiguity? | No. Ambiguity creates a specification issue and a bounded proposal; the implementation must not choose silently. |
| Is the whole long-term language frozen? | No. Core-0 source semantics remain frozen at v0.3.1. Guide v0.4 adds migration, lean-runtime, domain, and adoption contracts around that core; later memory, concurrency, traits, GC, FFI, and profile choices remain experimental. |
| Can an agent make design decisions? | It may propose and prototype alternatives. It may not alter constitutional guarantees, authority assets, hidden evaluators, or accepted semantics without the governed proposal process. |

> Agent optimization principle: provide the smallest sufficient semantic slice, exact authority and rule hashes, the acceptance tests, and structured compiler feedback. Do not substitute context volume for precision.

### 0.1.1 Machine-authoritative specification graph

`spec/spec-graph.json` is the release root. It records the specification version, edition, rule-set hash, semantic configuration hash, normative file hashes, schema IDs, and generation policy. A release is valid only when every generated artifact and conformance manifest names the same graph hash.

| Rule | Requirement |
| --- | --- |
| AUTH-001 | One machine-authoritative graph. All normative human and machine artifacts MUST be generated from, or verified against, one versioned specification graph. Two independently edited normative sources are forbidden. |
| HASH-001 | Domain-separated semantic hashes. A semantic content hash MUST use SHA-256 over a typed length-framed transcript independent of transport and compiler memory. The transcript begins with schema, hash domain, language edition, semantic schema version, normative rule-set hash, and semantic-configuration hash, then includes node kind, resolved symbols, properties, and ordered child hashes. Each field has a one-byte type tag and big-endian u32 byte length; lists also carry a checked u32 item count; canonical sets sort by complete encoded element bytes. Every digest descriptor states schema, domain, algorithm, and lowercase hexadecimal digest, and unknown values fail closed. |
| SCHEMA-001 | Fail-closed authority schemas. Unknown fields or enum values in authority-bearing semantic, patch, capability, target, package, and execution records MUST be rejected unless a negotiated schema version explicitly defines them. |

The graph itself does not hash its own bytes. The release checksum manifest hashes the graph, and the graph hashes all other normative inputs. This prevents a circular digest while still making the complete release tamper-evident.

## 0.2 Non-negotiable agent rules

| Rule | Requirement |
| --- | --- |
| AGENT-001 | Specification authority. An agent MUST NOT invent behavior that is absent or ambiguous. It records an ambiguity proposal with alternatives, affected rules, tests, and a recommended default. |

| Rule | Requirement |
| --- | --- |
| AGENT-002 | Smallest change. An implementation task MUST be decomposed into the smallest independently verifiable semantic increment. Broad rewrites require an accepted architecture proposal. |

| Rule | Requirement |
| --- | --- |
| AGENT-003 | Test-linked work. Every task MUST declare whether it changes observable implementation behavior. Behavior-changing implementation tasks MUST use red-green-refactor: record the smallest governing check failing for the intended reason, implement the minimum change, record the same check passing, and refactor only while green. Non-behavioral authority, documentation, generated-asset, and infrastructure tasks MUST declare validation_first and record deterministic passing validation; they MUST NOT manufacture a meaningless failure. Every change names its governing rule IDs and adds or updates positive, negative, diagnostic, runtime, schema, or reproducibility checks as applicable. |

| Rule | Requirement |
| --- | --- |
| AGENT-004 | Deterministic tool loop. The agent MUST establish a clean baseline, run the narrowest relevant checks after each change, and run the required aggregate gate before proposing completion. |

| Rule | Requirement |
| --- | --- |
| AGENT-005 | No self-approval. The agent that proposes or implements a semantic change MUST NOT be the sole evaluator. Independent review or a frozen deterministic evaluator is required. |

| Rule | Requirement |
| --- | --- |
| AGENT-006 | Evidence over persuasion. A proposal is promoted by executable evidence, not by the fluency or confidence of its explanation. |

| Rule | Requirement |
| --- | --- |
| AGENT-007 | No hidden semantic switches. Build profiles may alter optimization, instrumentation, and available capabilities, but MUST NOT silently reinterpret ordinary source semantics. |

| Rule | Requirement |
| --- | --- |
| AGENT-008 | Bounded authority. Agents receive only required repository scope, tools, network access, execution budget, and package authority. Build and test code runs in a sandbox by default. |

| Rule | Requirement |
| --- | --- |
| AGENT-009 | Reproducible record. Every completed task emits an evidence packet containing inputs, commands, versions, changed rules, test results, hashes, and known limitations. |

| Rule | Requirement |
| --- | --- |
| AGENT-010 | Rollbackability. Every accepted experimental change MUST have a migration and rollback plan before it can affect a stable edition or profile. |

| Rule | Requirement |
| --- | --- |
| AGENT-011 | Model independence. Agent-facing formats MUST be versioned, typed, and usable by multiple model families. A feature is not accepted solely because it helps one tokenizer or model. |

| Rule | Requirement |
| --- | --- |
| AGENT-012 | Human governance. Constitutional changes, stable-edition promotion, target Tier-1 claims, unsafe authority, and public-registry policy require human approval. |


| Rule | Requirement |
| --- | --- |
| AGENT-013 | Authority pinning. Every agent task that can affect semantics MUST name the specification-graph hash, rule-set hash, edition, and schema versions it was evaluated against. A stale or mismatched authority context invalidates the patch. |

| Rule | Requirement |
| --- | --- |
| AGENT-014 | Timed design coverage. Every numbered decision MUST have a machine-checked risk-proportionate review record, and every unresolved material frontier MUST name its evidence trigger, earliest review point, latest safe decision point, blocking effect, migration or rollback path, and repository-owner gate. Starting a recorded activation task with a stale deferred frontier MUST fail validation. Research or ledger state MUST NOT promote semantics by itself. |

| Rule | Requirement |
| --- | --- |
| AGENT-015 | External completion boundaries. Every new task MUST declare whether its implementation is agent-executable and list every completion dependency that requires a repository-owner decision, independent person or organization, real user or design partner, physical-hardware operator, qualified legal or certification authority, or external-account/credential owner. Agent-produced simulations, alternate implementations, research, or evidence MUST NOT satisfy those external classes. A task that requires external evidence cannot become complete until its evidence packet records a matching attestor kind, named attestor, and durable artifact for every declared class. |

## 0.3 Agent context hierarchy

An agent receives context in the following order. Each layer is requested only when the preceding layer is insufficient.

| Layer | Contents | Purpose |
| --- | --- | --- |
| 1. Project manifest | Edition, profile, target, branch, tool versions, current milestone, safety policy | Prevents assumptions about environment and scope |
| 2. Task card | Goal, non-goals, rule IDs, allowed files, acceptance tests, output schema | Turns intent into a bounded engineering contract |
| 3. Specification slice | Only referenced normative rules and directly dependent rules | Provides semantic authority without flooding context |
| 4. Repository slice | Symbols, callers, tests, generated assets, and recent relevant decisions | Supplies implementation facts |
| 5. Tool feedback | Structured parse, type, ownership, effect, SSA, test, and performance records | Supports focused repair and validation |
| 6. External research | Primary sources required by an experimental task | Used only for unresolved design questions |

The language service SHOULD expose anvl/slice and the build system SHOULD expose a repository task-context command so an agent does not repeatedly ingest unrelated files.

## 0.4 Canonical task card

```text
schema: anvl-task/0.3
id: M1A-PARSER-014
status: ready
objective: Parse nested block comments without losing trivia.
non_goals:
  - No formatter changes.
  - No change to comment syntax.
rules: [SRC-005, FST-001, FST-003]
depends_on: [M1A-LEXER-006]
allowed_paths:
  - compiler/syntax/**
  - tests/parser/**
acceptance:
  - test: parser.nested_block_comments.valid
  - test: parser.unclosed_block_comment.diagnostic
  - property: lossless_round_trip
  - command: anvl test --task M1A-PARSER-014 --json
required_outputs:
  - code
  - tests
  - evidence/agent/M1A-PARSER-014.json
development:
  behavior_change: true
  strategy: tdd
  rationale: Parser acceptance and diagnostics are observable compiler behavior.
constraints:
  semantic_change: false
  public_schema_change: false
  network: denied
```

Task cards are versioned data. The human issue description may render this information, but the machine form is authoritative for the agent run.

## 0.5 Required development loop

1. Resolve the task card and verify every dependency is complete.

1. Load the named specification and repository slices; do not load the entire repository by default.

1. Run the baseline command and preserve its machine-readable result.

1. Apply the declared development method. For tdd, record the smallest governing check failing for the intended reason. For validation_first, preserve a deterministic baseline and do not manufacture a failure.

1. Implement the smallest change that satisfies the rule and test.

1. Run parser/type/ownership/effect/SSA validation appropriate to the change.

1. Run adversarial and metamorphic checks named by the task.

1. Generate an evidence packet and a concise human explanation of semantic and non-semantic impact.

1. Receive independent review; apply only validated fixes.

## 0.6 Definition of done

| Dimension | Completion requirement |
| --- | --- |
| Specification | All affected rule IDs are named; no behavior depends on an undocumented implementation choice. |
| Implementation | Code follows subsystem invariants, has no disabled checks, and introduces no untracked unsafe or host authority. |
| Correctness | Required positive, negative, diagnostic, execution, differential, and property tests pass. |
| Agent interface | Diagnostics and protocol records remain schema-valid; repairs describe applicability and semantic impact. |
| Performance | Compile-time, memory, and runtime changes are measured when the task can affect them; regressions are explained. |
| Portability | Required target tiers pass or the change is correctly gated and documented. |
| Reproducibility | Generated assets and required artifacts reproduce from declared inputs. |
| Review | Independent review has no unresolved correctness or constitutional objection. |
| Evidence | A machine-readable evidence packet is committed or attached. |

## 0.7 Agent roles and separation of duties

| Role | Responsibility | May not do alone |
| --- | --- | --- |
| Orchestrator | Selects ready tasks, assembles context, enforces budgets, and coordinates dependencies | Change language semantics |
| Research agent | Finds primary sources, competing designs, and prior failures | Promote a preferred design |
| Design agent | Creates formal alternatives and predicted tradeoffs | Control the final evaluator |
| Implementation agent | Implements one accepted task and its tests | Approve its own semantic change |
| Formalization agent | Writes judgments, operational rules, invariants, and proof obligations | Assume implementation behavior is correct |
| Adversarial tester | Generates counterexamples, fuzz inputs, and cross-target failures | Edit the candidate to hide failures |
| Performance agent | Measures cost and explores validated schedules | Use performance to establish semantic validity |
| Reviewer | Checks obligations, evidence, maintainability, and impact | Override a failed deterministic gate |
| Archivist | Stores decisions, rejected candidates, manifests, hashes, and provenance | Delete inconvenient negative evidence |

## 0.8 Tool and security policy

Agent development is treated as untrusted code contribution. The default execution environment denies network access, host secrets, arbitrary package installation, unrestricted filesystem access, and publication authority. Capabilities are granted per task and recorded in the evidence packet.

| Rule | Requirement |
| --- | --- |
| AGENT-SEC-001 | Compiler, test, benchmark, and generated-code execution MUST occur in a resource-bounded sandbox unless a task explicitly requires hardware access. Time, memory, disk, process, and network limits are recorded. |

| Rule | Requirement |
| --- | --- |
| AGENT-SEC-002 | A proposal agent MUST NOT modify hidden tests, frozen evaluators, scoring weights, constitutional rules, or release-gate configuration used to judge its proposal. |

| Rule | Requirement |
| --- | --- |
| AGENT-SEC-003 | External dependencies and model-produced artifacts MUST be treated as untrusted inputs, scanned and provenance-recorded before use. |

## 0.9 Evidence packet

```text
schema: anvl-evidence/0.3
task_id: M1A-PARSER-014
base_revision: <hash>
result_revision: <hash>
agent:
  system: <agent-harness-id>
  model: <declared-model-id>
  policy: <policy-hash>
inputs:
  spec_rules: [SRC-005, FST-001, FST-003]
  context_hash: <hash>
changes:
  files: [...]
  semantic_change: false
development:
  strategy: tdd
  red:
    argv: [anvl, test, --task, M1A-PARSER-014, --case, parser.nested_block_comments.valid]
    exit_code: 1
    output_hash: <hash>
    expected_failure: nested block comments are not yet recognized
  green:
    argv: [anvl, test, --task, M1A-PARSER-014, --case, parser.nested_block_comments.valid]
    exit_code: 0
    output_hash: <hash>
commands:
  - argv: [anvl, test, --task, M1A-PARSER-014, --json]
    exit_code: 0
    output_hash: <hash>
results:
  tests_passed: 18
  tests_failed: 0
  fuzz_cases: 100000
  schema_valid: true
known_limits: []
review:
  reviewer: <independent-id>
  status: accepted
```

## 0.10 Agent effectiveness metrics

| Metric | Definition |
| --- | --- |
| Verified task success | Task acceptance gates pass without hidden semantic, effect, API, or safety regressions. |
| First-pass validity | Fraction of proposed changes that parse, type-check, and satisfy local invariants before repair. |
| Repair efficiency | Compiler-agent round trips and total model tokens per verified correction. |
| Context efficiency | Relevant semantic facts used per total retrieved token or byte. |
| Change precision | Required semantic nodes changed divided by all changed semantic nodes. |
| Regression rate | Failures found by holdouts, fuzzing, cross-target tests, or later review. |
| Human comprehension | Reviewer accuracy and time when explaining or approving the result. |
| Cost frontier | Accuracy, latency, model cost, energy, and engineering time reported as a Pareto frontier. |

Compiler access and type-directed feedback have improved compilation and functional outcomes in recent studies, while precise structured optimization remarks outperform ambiguous feedback. These findings support an active compiler-agent loop, but they do not establish universal gains; ANVL therefore benchmarks the complete workflow rather than assuming superiority. [R76] [R78] [R79] [R80] [R81]

## 0.11 Frozen evaluator and anti-gaming requirements

| Rule | Requirement |
| --- | --- |
| EVAL-001 | Every design experiment MUST separate proposal data from evaluation data and retain private or sealed holdout cases. |

| Rule | Requirement |
| --- | --- |
| EVAL-002 | A candidate MUST NOT receive a passing score for a hard safety or semantic constraint through weighted compensation. Hard constraints are reject conditions. |

| Rule | Requirement |
| --- | --- |
| EVAL-003 | Performance results MUST include measurement variance, machine and target descriptors, warmup policy, workload hashes, failed candidates, and secondary-objective regressions. |

| Rule | Requirement |
| --- | --- |
| EVAL-004 | The laboratory MUST preserve rejected and failed candidates sufficiently to reproduce the decision and detect repeated dead ends. |

| Rule | Requirement |
| --- | --- |
| EVAL-005 | Results SHOULD be repeated across multiple models or agent harnesses before an AI-specific representation or workflow is promoted as general. |

## Part I — Research-grounded decisions

## 1. Design boundary

The long-term project targets a family of versioned representations ranging from readable source to typed SSA and target code. They are connected by explicit parsing, elaboration, lowering, provenance, and refinement relations. Only designated pairs are losslessly reversible. Core-0 is the smallest subset that can test the project’s central claims without forcing unproven mechanisms into the language.

| BASIS-001 | Frozen core, provisional perimeter. Core-0 source syntax, static semantics, dynamic semantics, semantic schemas, diagnostic requirements, and conformance gates are normative. Any feature not named in the Core-0 feature table is absent even if it appeared in v0.1 as a long-term goal. |
| --- | --- |


| BASIS-002 | No feature by aspiration. A compiler MUST reject unsupported constructs. It MUST NOT guess a meaning from a related language, silently enable a provisional feature, or treat AI-generated intent as semantic authority. |
| --- | --- |


### 1.1 Core-0 feature table

| Included and frozen | Deferred |
| --- | --- |
| UTF-8 source; modules and explicit imports; functions; immutable/mutable bindings; records; closed variants; tuples; fixed arrays; explicitly typed top-level constants; explicit generics; Option; Result; exhaustive match; complete built-in operator matrix; contracts; closed effect sets; affine values; second-class read/inout access; Box indirection; typed holes in analysis mode; full-fidelity syntax tree; typed semantic graph; diagnostics; interpreter; typed SSA lowering contract. | Traits and user-defined operator overloading; first-class references and lifetime syntax; user-defined destructors; unsafe code and FFI; dynamic dispatch; tracing GC; async/await; actors/supervisors; exceptions; user-defined effects/handlers; macros; reflection; package registry; stable ABI; source-level SSA; target intrinsics; custom allocators; GPU/tensor/database dialects. |


## 2. Research synthesis and resolved decisions

The design choices below were selected after comparing current specifications, active language projects, formal semantics work, compiler-testing research, and 2025–2026 research on AI-guided code generation. Recent preprints are treated as evidence for experiments, not as settled authority.

| ID | Decision | Rationale |
| --- | --- | --- |
| D-01 | Machine-authoritative executable specification | Use one versioned specification graph to hash and generate the rule registry, grammar, operator and constant registries, schemas, conformance obligations, human renderings, and reference semantics. WebAssembly’s SpecTec adoption is a strong precedent for one formal source producing prose, executable definitions, proof artifacts, and tests. [R31] [R32] |
| D-02 | Full-fidelity syntax plus typed semantics | Maintain two representations: an immutable, lossless syntax tree for editing and recovery, and a separate typed semantic graph for compilers and agents. Roslyn’s red/green trees and Tree-sitter show why incremental, recoverable syntax should not be conflated with type-resolved semantics. [R43] [R44] |
| D-03 | Mutable value semantics and second-class access | Core-0 uses values, explicit ownership transfer, and nonescaping read/inout access instead of first-class references. This follows the simplifying direction of mutable value semantics and Hylo: ordinary code can mutate in place without making references part of everyday program state. [R34] [R35] |
| D-04 | Affine ownership without exposed lifetime parameters | Non-Copy values move exactly once; named moves use take; access cannot escape. This tests memory/resource safety while postponing the complexity of general reference lifetimes. Research on Rust/Oxide/RustBelt informs later first-class borrowing; it is not copied wholesale into Core-0. [R36] [R37] [R38] |
| D-05 | Closed effects first | Core-0 has three closed effects—io, alloc, panic—with inference inside bodies and explicit public bounds. Koka and Effekt support the long-term case for typed effects, but user-defined handlers and open effect polymorphism are intentionally deferred. [R39] [R40] |
| D-06 | Bidirectional local typing | Function boundaries are explicit; local bindings use expected types and synthesized types. This improves error locality, makes holes useful, and avoids whole-program inference. Core-0 has no general subtyping or implicit numeric conversion. |
| D-07 | Compiler-active AI workflow | Typed holes, error recovery, and structured semantic queries are first-class analysis features. PLDI 2025 type-constrained generation found substantial reductions in compilation errors, while a July 2026 preprint reports benefits from checking sealed partial Rust programs during generation. The latter remains provisional evidence. [R41] [R42] |
| D-08 | Readable source; compact semantic transport | Token efficiency is pursued through interned symbols, semantic slices, deterministic binary transport, and structural patches—not cryptic punctuation in the human language. A custom model tokenizer is deferred until representative corpora and task-level benchmarks exist. |
| D-09 | Progressive contracts | requires and ensures exist in Core-0 but are runtime-checked unless discharged. Strong static verification remains an optional layer, following the practical separation seen in tools such as Verus and Dafny. [R49] |
| D-10 | Interpreter-first conformance | The reference interpreter is the first semantic oracle. Backend and optimization testing is differential against interpreter behavior, supplemented by grammar fuzzing, metamorphic tests, and feature-sensitive conformance coverage. [R50] [R51] [R52] |
| D-11 | Resource semantics separated from ordinary panic | Infallible allocation APIs assume sufficient host resources in the language semantics and may cause a host ResourceAbort on exhaustion. Fallible APIs return `Result`. ResourceAbort is not `panic`, is not part of optimizer equivalence, and can be prohibited by assurance profiles. |
| D-12 | Bounded analysis obligations | Parser recovery, semantic slicing, diagnostic causality, and repair search are deterministic and resource-bounded. Results report completeness rather than claiming a globally minimal solution. |
| D-13 | Independent semantic oracle before backend conformance | Source and SSA differential agreement is necessary but not sufficient. Before M2 conformance, a second independently implemented or mechanized semantic model must agree on the supported Core-0 subset. |
| D-14 | Strict provenance before unsafe code | Future raw-pointer and FFI facilities begin from strict provenance: an integer address is not automatically a dereferenceable pointer. Any exposed-provenance escape hatch is explicit, capability-scoped, and profile-restricted. [R94] |
| D-15 | Semantic coverage over raw fuzz counts | Conformance measures rule, feature-combination, state-transition, diagnostic-origin, and optimizer-path coverage. Raw input counts are supporting evidence, not a success criterion by themselves. |
| D-16 | Compatibility and supply-chain commitments are explicit | Source, semantic, effect, capability, layout, ABI, package, and assurance compatibility are classified separately. Public distribution combines reproducible provenance with compromise-resistant update metadata. [R92] [R93] |

### M1B-002 type implementation frontier

Decision 0018 is the accepted implementation dossier for the already normative
Core-0 rules; acceptance authorizes M1B-002 without itself changing Core-0. Its
pre-registered `type-system-001` experiment compares fully syntax-directed,
bounded bidirectional, and broader local constraint checking across 20 frozen
authority/adversarial scenarios and a 28-source primary/local research matrix.
The syntax-only model passes 17/20 scenarios. Both other candidates pass 20/20,
but bounded bidirectional checking uses fewer modeled operations and only a
checking mode plus call-local substitution instead of a constraint graph,
solver worklist, trail, and provenance edges. The accepted boundary therefore
uses syntax-directed synthesize/check rules plus bounded equality inference only
inside an explicit generic-call boundary; broader solving remains a migration
candidate if later governed features or measurements justify it.

The dossier also proposes an exact portable checked-type encoding: fixed-order
UTF-8 JSON arrays, stable TSG-005 nominal symbols, declaration-ordinal generic
parameters, structural tuples/arrays/functions, deduplicated sorted closed
effects, and a domain-separated SHA-256 type hash. Canonical build types are a
different category from invocation-scoped inference variables, analysis-only
hole obligations, diagnostic-backed error poison, interning handles, and
caches. Type checking, diagnostic explanations, and agent context have declared
deterministic work/state/depth/output limits and fail closed rather than
publishing partial build acceptance. Exact resource defaults remain an
M1B-002 corpus measurement, not an unmeasured language constant.

The research retains contrary evidence from Hindley-Milner, Swift, Rust,
Kotlin, C#, GHC, OCaml, and recent typed-hole and type-constrained-generation
work. Those systems establish that broader inference is useful, while also
showing its generalization, overload, subtype, conversion, trait, diagnostic,
complexity, and migration costs. Core-0 currently forbids the features that
would pay for that machinery. Full findings, cautions, executable results,
rollback, and reopen triggers are recorded in
`spec/decisions/0018-bounded-bidirectional-type-frontier.md` and
`experiments/type-system-001/`. `F-M1B-002-TYPES` is satisfied by the owner
approval recorded on 2026-08-14. M1B-002 subsequently promoted TYP-006 through
TYP-009 and T3004 through T3007 and implemented the boundary in `anvl-type`.
Its fail-first corpus covers direct and parsed-source checks, all seven resource
budgets, alpha-renaming, permutation, privacy, cross-module identity, error
poison, generated mutations, and analysis holes. Five portable source cases and
a separate PowerShell model with twelve fixed cases plus 128 generated JSON
round-trips agree with the Rust implementation.

The reference Windows x86-64 release observation for 512 canonical types and
256 generic calls over 51 samples measured a 0.5216 ms median and a 4,845,568
byte process working set; 22,757 encoded bytes are reported only as an
allocation-pressure proxy. A deliberately maximal-reuse hash-cache probe was
faster but retained 36,352 bytes and did not establish a realistic hit rate,
invalidation policy, or end-to-end need, so production interning and caching
remain absent. These observations select no universal resource defaults and
make no superiority claim. Exact public interface, envelope, TSG, ABI, and
protocol formats retain their later owner gates. Full reproducible results and
limitations are in `experiments/type-checker-001/results.json`. [R159]

### M1B-002A obligation and semantic-identity frontier

Decision 0020 and `experiments/obligation-identity-001/` complete the early
comparison required by Decision 0019 without changing Core-0 or implementing a
production checker. The pre-registration freezes ten hard constraints and 42
scenarios before candidate encoding or scoring. A 30-source primary/official
research matrix covers proof/checker boundaries, heterogeneous evidence,
authorization, supply chain, content addressing and hash agility, compiler and
interface fingerprints, names, evolution and compatibility, incrementality,
resource cost, and human/agent use.

The executable proxy compares four obligation designs and four identity
designs, then evaluates all sixteen pairings. Feature-local records pass 7/18
obligation scenarios; a typed graph with registry-keyed evidence passes 15/18;
a universal proof calculus passes 10/18; and content-addressed obligation
envelopes with domain adapters pass 18/18. Logical names pass 0/16 exact
identity/evolution scenarios; pure exact content and compiler-private IDs plus
public fingerprints each pass 8/16; exact content plus explicit successor
lineage passes 16/16. Only the recommended pair passes all eight composition
scenarios. All 264 candidate/scenario rows replay deterministically.

The proposal is deliberately layered. Type, effect, access, contract,
resource, interface, unsafe/FFI, supply-chain, build, deployment, and authority
validators keep compact native state. They export immutable typed claim and
evidence envelopes only at composition, persistence, replay, cache, or trust
boundaries. The common composer checks exact subject, policy, validator,
authority, causality, completeness, rollback, and apply invariants; it does not
replace domain soundness or require one proof calculus.

Exact canonical semantic content, human names, compiler-private IDs and caches,
public-interface fingerprints, compatibility judgments, and intended evolution
lineage are separate. Changed content always receives a new exact identity. A
lineage continues only through explicit successor evidence binding the exact
before/after subjects, policy, compatibility or migration evidence, authority,
and approval. Neither a name, version, lineage, nor agent proposal manufactures
semantic equality or compatibility.

The experiment's operation and byte counts are transparent architecture
proxies, not optimized Rust benchmarks. Exact encodings, SCC/recursive hashing,
hash migration, signatures, compatibility relations, storage, transaction
payloads, and protocol schemas remain later owner gates. Decision 0018's
bounded bidirectional checker remains the M1B-002 control and keeps inference,
holes, diagnostics, interning, and cache state private. Decisions 0018 and 0020
were owner-approved on 2026-08-14; their architecture-selection frontiers are
satisfied and the M1B-002 authority patch and red-green implementation are now
authorized. Exact downstream public encodings remain separately gated. [R160]

### M1B-003 operator-typing implementation

M1B-003 makes the already normative finite operator matrix executable without
adding language behavior. The checker linearly selects the generated
`OPERATORS` row by symbol and arity, applies generated exact/family/same-type
constraints, and returns the generated result, evaluation mode, applicable
checked-failure identifiers, and constant-eligibility bit. Failure identifiers
are filtered through their generated family guards, so floating arithmetic does
not acquire integer panic behavior and unsigned division does not acquire a
signed-minimum failure. No handwritten operator table, overload solver, index,
cache, dependency, or implicit conversion was added.

Bidirectional source checking folds the parser's flattened binary nodes left to
right within their existing precedence levels and applies unary operators from
the operand outward. Exact and result-linked contexts flow into literals;
explicit integer and floating suffixes remain authoritative. The existing
literal implementation was corrected accordingly, including exact
representability when an unsuffixed integer is checked as `f32` or `f64`.
Different already-typed numeric operands on an otherwise valid relationship
produce T3003; unsupported families, symbols, and arities produce T3040; an
operand's primary failure suppresses the dependent operator diagnostic.

Structural equality recursively checks tuples, fixed arrays, and stable-symbol
nominals using their declared stored-field templates after generic
substitution. Functions and the current `Box` prelude bridge are excluded.
Nominal shapes and checked operator records are provisional compiler data, not
a stable TSG, interface, ABI, or protocol. Stable prelude symbol assets will
replace the temporary source-name bridge when that separately governed prelude
work is activated.

The fail-first Rust corpus derives all 229 accepted primitive rows from the
registry, sweeps the remaining 5,657 primitive combinations, and adds real
source, aggregate, mutation, permutation, parenthesization, cascade, and limit
checks. Five new portable source cases and a separately written PowerShell
model agree on ten fixed cases and all 5,886 primitive combinations. A Windows
x86-64 release observation over all accepted rows and 51 samples measured a
0.163 ms median and a 4,997,120-byte process working set; 10,804 bytes are an
encoded metadata/allocation-pressure proxy. The 128 diagnostic permutations
produce one signature and the complete compact failure context is 25 bytes.
These local observations justify retaining linear generated dispatch only; they
are not performance guarantees. Reproducible details are in
`experiments/operator-typing-001/`. `F-M1B-003-OPERATORS` is satisfied.

### M1B-004 finite constant-engine implementation

M1B-004 implements the owner-approved Decision 0021 as a deliberately finite
checked evaluator, not as a general compile-time language. A crate-private
constant expression form is derived from resolved syntax, exact checked types,
and generated operator metadata. It accepts only literals, constant references,
tuple and fixed-array construction, record and variant construction,
parentheses, and const-eligible built-in operators. Calls, control flow,
statements, indexing, field access, allocation, effects, panic, propagation,
and holes fail with K6101. Values remain provisional checked-graph facts: no
constant bytes, evaluator nodes, cache identity, TSG, ABI, package, or protocol
format is stabilized.

Every reference edge is collected syntactically, including edges beneath an
invalid subtree. The engine uses deterministic iterative component analysis,
one bounded stable K6102 causal path per cyclic component, stable topological
evaluation of the remaining graph, and poison suppression for dependent
declarations. Imported and forward references are accepted. A short-lived
per-check declaration lookup prevents repeated whole-tree scans but is neither
a persistent cache nor an observable identity.

An explicit 32- or 64-bit target controls `usize`; host width is never used.
Generated MIN and MAX declarations cover every fixed-width integer type and
target-dependent `usize`. Checked integer overflow, division/remainder by zero,
signed-minimum edge cases, and invalid shifts produce K6103. Floating
evaluation remains strict binary32/binary64 with private canonical NaNs, IEEE
comparison behavior, and no fast-math transformation. Deterministic generated
limits cover operation steps, dependency edges, expression depth, materialized
value nodes, and causal-path entries; first exhaustion fails closed with K6104.

The fail-first Rust suite has eleven focused tests spanning all value forms,
operator families, generated integer boundaries on both targets, imported and
permuted dependency graphs, self/mutual/cross-module cycles, poison behavior,
strict-float edges, forbidden constructs, and every limit. Six portable source
cases extend the type corpus to sixteen cases with an explicit target width.
A separately written standard-library-only PowerShell model covers eleven
abstract cases and independently checks declaration-order, target-width, and
short-circuit metamorphics plus mutation detection without invoking Rust.

The first Windows x86-64 release measurement exposed repeated syntax-tree
scans: 259 constants took a 487.5845 ms median. The semantics-preserving
phase-local declaration lookup reduced the same 51-sample corpus to 13.0404 ms,
about 37 times faster, with a 48,760-byte retained-state proxy. Ubuntu/WSL
x86-64 measured an 8.500496 ms median and 8,252 KiB peak resident set. All 64
diagnostic permutations produce one signature and the complete compact agent
record is 79 bytes. These are local observations, not performance guarantees;
they justify only the lookup repair and do not justify bytecode, interning, a
value cache, a new numeric dependency, or general compile-time execution.
Reproducible details are in `experiments/constant-engine-001/`.
`F-M1B-004-CONST` is satisfied and implemented.

### M1B-005 bounded typed-pattern implementation

M1B-005 implements owner-approved Decision 0022 with one crate-private,
bounded usefulness relation over exact checked types. Resolver facts now retain
each user enum's parent symbol, normalized variant name, declared order, and
unit, tuple, or record shape. Generated prelude authority supplies the same
stable nominal and ordered variant data for `Option`, `Result`, and opaque
`Box`. Qualified constructors therefore keep identity separate from spelling,
while a bare identifier pattern always binds. Generic payload templates are
instantiated from the exact scrutinee arguments before recursive checking.

Patterns are rejected before coverage when constructor identity, payload type,
tuple arity, record shape, literal context, or active binding identity is
invalid. Record patterns are exact by default; the grammar's one final `..`
explicitly ignores fields not named by the pattern. Named-field source order is
irrelevant, while analysis and witnesses use declaration order. Primary name,
type, poison, or resource failures suppress dependent T3020/T3021 coverage
diagnostics and prevent partial build acceptance.

Valid arms are processed top-to-bottom by a private Maranget-style
specialization relation. Earlier valid unguarded rows alone contribute
coverage. A guarded arm can be reachable, and its guard is checked as `bool`,
but it never covers later arms or the final virtual wildcard. T3021 identifies
a wholly covered later arm. T3020 carries exactly one stable smallest
source-shaped missing witness. Closed enums, `bool`, unit, tuples, records, and
nested products are finite; open scalar and opaque domains require a wildcard
or binding. `never` and zero-variant enums are uninhabited.

Generated checked counters bound pattern depth, specialization steps,
simultaneously live matrix cells, and witness nodes, with one witness per
match. First exhaustion fails closed through T3007 with stable
resource/limit/attempted facts. The fail-first Rust suite has thirteen focused
tests, including aliases, imports, generated prelude constructors, records,
generics, guards, poison, uninhabited types, ordering, and all four counters.
Eight portable type cases on explicit 32- and 64-bit targets plus one parser
case carry exact diagnostics and record-rest syntax. A separately written
PowerShell set-space model covers twelve cases, two metamorphics, and six
mutation classes without invoking Rust.

A representative 128-match, 1,152-arm release corpus measured a 168.8162 ms
median and 17,068,032-byte peak working set on Windows x86-64, and a 120.319147
ms median with 14,272 KiB peak resident set on Ubuntu/WSL x86-64. Both runs
recorded 23,168 specialization steps, maximum pattern depth 2, at most 27 live
matrix cells, a 17,905-byte retained-state proxy, and one diagnostic signature
across 64 permutations. These local observations justify the direct private
specialization implementation only; pruning, memoization, a second
representation, and a new dependency are not selected. Reproducible details
are in `experiments/pattern-usefulness-001/`.
`F-M1B-005-PATTERNS` is satisfied and implemented. The next roadmap gate is
M1B-006's affine move-state and definite-initialization implementation, not an
implicit extension of pattern semantics.

M1B-005A is complete under accepted Decision 0023. A pre-registered comparison
of seven candidates used 50 primary/local sources, 18 common workloads, 40
adversarial holdouts, 16 detected guard-removal mutations, an input-order
metamorphic, and 877 bounded independent transitions. The accepted architecture
keeps ordinary owned-value meaning profile-neutral and affine, then makes
`Region`, `Shared`, `Graph`, and `Raw` explicit pay-for-use storage/authority
families. Script, Application, Systems, and Critical may make different
families available, but may not reinterpret an ordinary value or import an
undeclared allocator, collector, atomic protocol, finalizer, or host service.

This approval authorizes M1B-006 and M1B-007 to encode only crate-private
Core-0 place, initialization, transfer, drop, projection, nonescape, and
shared/exclusive access facts. It does not admit first-class borrowing,
managed graphs, reference counting, regions, raw pointers, FFI, concurrency,
partial moves, runtime APIs, or public representation state. Each remains
behind its recorded activation, proof, measurement, target-closure, and owner
gate. Reproducible evidence is in `experiments/memory-model-001/`.

### M1B-006 bounded affine-flow implementation

M1B-006 implements owner-approved Decision 0024 as a crate-private,
function-local forward must-analysis over whole local roots. Exact checked
types classify primitives, tuples, arrays, aliases, user records, generated
prelude records, and concrete generic instantiations as `Copy` or affine;
`text`, `Box`, opaque values, functions, and unconstrained parameters fail
closed as affine. Classification reuses the existing deterministic type depth
and operation limits rather than adding a second unbounded mechanism.

Reads are non-consuming. An affine value in an owning position requires an
explicit `take`; omission emits O4002, use after transfer emits O4001, and an
unsupported projection transfer emits O4006 without changing its root. A
`Copy` take preserves initialization. Assignment evaluates its right-hand side
first, then drops an initialized affine destination before storing; assignment
may reinitialize a moved mutable root, while an immutable or otherwise invalid
destination emits O4007. Poisoned roots suppress dependent ownership cascades.

Reachable predecessors join by intersection. Return, break, continue, and
`never` remove terminated paths; short-circuit expressions retain the skipped
path; zero-trip loops retain their entry state; and loop state reaches a
deterministically bounded fixed point. A consuming match transfers its whole
scrutinee once into an arm-local temporary, so arm bindings do not consume the
source again. Private cleanup facts use reverse declaration-completion order,
omit moved and `Copy` roots, and distinguish replacement drop from lexical
cleanup. Runtime destruction remains M1C work, and the public checked type
representation is unchanged.

Seventeen focused Rust tests, five portable target-explicit conformance cases,
a twelve-case independent PowerShell model, two metamorphics, six mutation
classes, bounded exploration, and representative production-source timing and
working-set samples cover the boundary. The implementation adds no dependency
or unsafe code. Reproducible details are in `experiments/affine-flow-001/`.
`F-M1B-006-AFFINE` is satisfied and implemented. The next roadmap gate is
M1B-007's nonescaping read/inout access and overlap analysis; it may reuse the
private root facts but may not reinterpret M1B-006 ownership behavior.

### M1B-007 bounded second-class access implementation

M1B-007 implements owner-approved Decision 0025 as a crate-private extension
of the function-local ownership walk. A compact active-access vector records
only shared or exclusive mode, a normalized root-plus-projection place, source
cause, and subordinate capability. It creates no reference value, lifetime
parameter, runtime access object, public checked-type state, dependency, or
unsafe code.

Every parameter-mode `read`, including one over a Copy value, establishes a
shared access for the full call. `inout` establishes an exclusive access and
requires mutable initialized storage or a valid subordinate exclusive
capability. Callees and arguments are processed left-to-right; a place and its
`usize` indices are evaluated and bounds-checked once before reservation,
earlier reservations remain active during later arguments and nested calls,
and the complete frame releases on success, rejection, or panic. A shared
parent can derive only shared children, while an exclusive parent can derive
shared or exclusive children inside its footprint. O4003 reports mutation or
exclusive reborrow through `read`, O4004 reports the earliest conflicting
later access with causal modes and normalized places, O4005 reports affine
transfer through a `read` access, and O4007 remains the general invalid-target
code. Decision 0057 later let a function take an `inout` value and give it back.

Normalized places distinguish roots, fields, and successful bounded static
fixed-array indices. Different fields and unequal known indices are disjoint;
unknown indices conservatively overlap unless a later projection proves
separation. Optional static-key classification uses the existing checked
integer operations and operation budget but emits no const-only diagnostic
when classification is unavailable. Non-consuming match bindings establish
shared accesses to exact source projections for the attempted guard and
selected arm, releasing on a failed guard and every arm exit.

Eleven focused Rust tests, four portable 32/64-bit conformance cases, a
thirteen-case independent standard-library-only model, two metamorphics, nine
mutation classes, deterministic-limit cases, and a 512-access production
workload cover the boundary. Thirty-one-sample release measurements on Windows
and Ubuntu/WSL agree on checking operations, retained-state proxy, and
diagnostic signatures; host-local timings are characterization only. The
pre-approval seven-candidate experiment, bounded explorer, amendments, and
production measurements remain reproducible in `experiments/access-model-001/`.
`F-M1B-007-ACCESS` is satisfied and implemented. The next roadmap gate is
M1B-008's closed effect inference, contracts, and resource model.

### 2.1 What was deliberately rejected for Core-0

- A Rust-complete borrow checker. It would dominate the first implementation and make AI diagnostics harder before the value/access model is validated.

- A universal trait/type-class system. Current trait solving remains a major complexity and performance surface; Core-0 generics are parametric and unconstrained.

- User-defined algebraic effect handlers. The long-term design may adopt them, but the first executable semantics uses closed observable effects.

- Nullability syntax such as T?. Core-0 spells Option<T> explicitly so optionality is visible in the semantic core and diagnostics.

- Automatic semicolon insertion, truthiness, implicit numeric widening, function overloading, wildcard imports, and name shadowing.

- Source-level physical registers or target instructions. Low-level work begins in typed SSA, with target specialization deferred.


### 2.2 Critical hardening decisions integrated in v0.3.1

The following corrections are normative and supersede conflicting v0.3 wording:

- the project has one machine-authoritative specification graph rather than two editable sources of truth;
- operator typing and runtime behavior are completely enumerated for Core-0;
- user constants have an explicit type, a finite effect-free expression subset, deterministic dependency evaluation, and cycle/error diagnostics;
- enum unit-variant patterns require a syntactically qualified constructor path;
- non-consuming match bindings are read accesses whose lifetime extends through the selected guard and arm body;
- ordinary allocation exhaustion is a host resource abort outside normal semantic equivalence, while explicit fallible allocation returns `Result`;
- source-to-syntax is lossless, while later representation transitions are semantics-preserving elaborations or refinements rather than reversible encodings;
- recovery, slicing, explanations, and repair search are bounded and report completeness;
- rule-to-obligation traceability is complete before implementation, and implemented conformance coverage is a milestone gate;
- an independent semantic oracle is required before optimized or native backends can claim conformance;
- strict pointer provenance, a concurrency memory model, and mechanized Core semantics are gates for later unsafe and concurrent profiles;
- package distribution requires both provenance attestations and compromise-resistant metadata roles.

## Part II — Core-0 normative source language

## 3. Source text and lexical rules

| SRC-001 | Encoding. A source file MUST be UTF-8 without a byte-order mark. A compiler MUST reject an invalid byte sequence before tokenization and report L1001 with the offending byte range. A leading UTF-8 byte-order mark MUST be rejected before tokenization as L1003 over bytes 0..3. |
| --- | --- |


| SRC-002 | Line endings. LF and CRLF are accepted and normalized to a logical line break for source locations. A bare CR is accepted as a line break and MUST produce portability warning L1004 over the CR byte. |
| --- | --- |


| SRC-003 | Identifiers. Core-0 pins Unicode 17.0.0. An identifier starts with XID_Start or `_`, continues with XID_Continue, is normalized to NFC for identity, preserves its original spelling for display, and excludes reserved words after normalization. A standalone `_` is the wildcard token, not an identifier. Bidirectional controls U+061C, U+200E..U+200F, U+202A..U+202E, and U+2066..U+2069 are forbidden outside text literals and comments as L1002. Confusable and mixed-script security analysis is performed when declarations enter a symbol scope, where comparisons are actionable, rather than by the lexer in isolation. Under the Stage-0 NAM-009 profile, script mixing warns only when distinct normalized names are confusable; script plurality alone does not warn. [R46] [R119] [R121] |
| --- | --- |


| SRC-004 | Whitespace and separators. Horizontal trivia is U+0009 TAB or U+0020 SPACE. Logical line-break trivia is LF, CRLF, or bare CR under SRC-002. Other control or spacing characters are not implicit separators and produce L1005 unless they are inside a text literal or comment. Core-0 never inserts semicolons. Every statement production that ends in a semicolon requires the source token. |
| --- | --- |


| SRC-005 | Comments. Line comments begin with `//` and continue to but do not include the logical line end. Block comments use `/* ... */` and nest. `///` is documentation-line trivia unless followed by `/`; `/**` is documentation-block trivia unless followed by `*`. All other line and block comments are ordinary comment trivia. Documentation comments remain byte-preserved and have no Core-0 semantic effect. An unterminated block comment consumes through EOF and reports L1006. |
| --- | --- |


| SRC-006 | Keywords. The reserved words are: module, use, as, pub, struct, enum, type, const, fn, let, var, read, inout, take, if, else, match, loop, while, for, in, break, continue, return, requires, ensures, assert, panic, true, false. The spellings null, undefined, and nil are recognized solely to produce T3011 rather than an unresolved-name cascade. |
| --- | --- |


| SRC-007 | Source coordinates. Source bytes MUST be preserved unchanged. Machine spans are zero-based, half-open raw-source byte ranges [start, end), and byte offsets are authoritative. For valid UTF-8, positions MUST fall on a Unicode-scalar boundary or EOF; machine line and Unicode-scalar column indexes are zero-based, while human-facing renderers display them one-based. Empty input begins at line 0, column 0. At an offset, the line is the count of complete preceding logical line breaks and the column is the scalar count since the preceding break; CRLF completes one break only after LF. Invalid UTF-8 is rejected before this derived mapping: L1001 begins after the longest valid prefix and covers the first offending byte, except that a structurally valid scalar prefix truncated only by EOF covers all remaining bytes. |
| --- | --- |


| SRC-008 | Lexical products. `spec/lexical.json` is the closed authority for token kinds, trivia kinds, spellings, longest-match precedence, literal normalization, and lexical diagnostic recovery. Every accepted source byte belongs to exactly one nonempty token or trivia span; the zero-width EOF token is last. Concatenating non-EOF spans MUST reproduce the original source byte-for-byte. |
| --- | --- |


| SRC-009 | Deterministic lexical recovery. A malformed number, text literal, character literal, escape, comment, or source character produces the stable diagnostic defined by the lexical registry and a byte-preserving lexical item. Recovery is deterministic, consumes at least one Unicode scalar or reaches EOF on every step, and does not reinterpret a malformed prefix differently in build and analysis modes. |
| --- | --- |


| SRC-010 | Unicode lexical authority. XID recognition and NFC normalization use Unicode 17.0.0. The authority pins the official `DerivedCoreProperties.txt` and `NormalizationTest.txt` URLs, byte lengths, and SHA-256 hashes. An implementation dependency that supplies these semantics MUST expose the same Unicode version; changing the accepted identifier set is a governed compatibility change. [R119] [R120] [R122] [R123] |
| --- | --- |


| SRC-011 | Lexical resource bound. A lexer invocation declares a maximum accepted source-byte count. Exceeding it emits L1013, marks the result incomplete, and represents the entire source as one error token without tokenizing it. Within the bound, item count is at most source bytes plus EOF, block-comment depth is at most half the source bytes, and scanning uses linear forward progress. |
| --- | --- |


### 3.1 Literals

| Kind | Normative form and behavior |
| --- | --- |
| Integer | A digit sequence is one radix-valid digit followed by zero or more radix-valid digits or underscores that occur only between digits. Integer forms are decimal, `0b`/`0B` binary, `0o`/`0O` octal, or `0x`/`0X` hexadecimal, followed by an optional `_i8`, `_i16`, `_i32`, `_i64`, `_i128`, `_u8`, `_u16`, `_u32`, `_u64`, `_u128`, or `_usize` suffix. All unsuffixed integer literals default to i32 when representable and otherwise require contextual typing. Normalization records the radix, removes digit separators, lowercases hexadecimal digits, and records the suffix separately. |
| Floating | Decimal floating forms are decimal-digits `.` decimal-digits with an optional exponent, or decimal-digits with a required exponent. An exponent is `e` or `E`, an optional `+` or `-`, and decimal-digits. An optional `_f32` or `_f64` suffix follows the complete form. Leading-dot, trailing-dot, hexadecimal, NaN, and infinity literals do not exist. Normalization removes digit separators, lowercases `E`, and records the suffix separately; binary rounding occurs during typed constant evaluation, and a literal that rounds to infinity is rejected (LIT-004). Without context, a valid float defaults to f64. |
| Character | Single quotes contain exactly one Unicode scalar value after escape decoding. Empty, multi-scalar, surrogate, raw-line-break, and unterminated character literals are rejected. |
| Text | Double quotes contain zero or more Unicode scalar values and escapes but no raw logical line break. Text and character escapes are `\\`, `\"`, `\'`, `\n`, `\r`, `\t`, `\0`, and `\u{H}` where H is one through six hexadecimal digits denoting a Unicode scalar value. A text literal is a fresh immutable value whose allocation may be static and therefore does not itself imply alloc. |
| Boolean | true and false only. No integer-to-bool conversion exists. |


| LIT-001 | Lexical literal authority. Literal recognition, separators, suffixes, escapes, defaults, and range checks are defined by Section 3.1 together with spec/lexical.json. A lexer MUST preserve the original token spelling while exposing its normalized value or a lexical error. |
| --- | --- |


| LIT-002 | Signed minimum values. A suffixed positive integer literal must fit the non-negative range of its suffix. Therefore -128_i8 is rejected because 128_i8 is out of range; the exact minimum is written i8::MIN. The same rule applies to every signed width and avoids context-sensitive token-range exceptions. |
| --- | --- |


| LIT-003 | Maximal malformed number. Once a decimal digit begins a numeric token, the lexer consumes the maximal adjacent ASCII alphanumeric, underscore, exponent-sign, and syntactically participating decimal-point candidate. A malformed radix digit, separator, suffix, fraction, or exponent reports one L1007 over that complete candidate rather than splitting it into misleading valid tokens. |
| --- | --- |


| LIT-004 | Literal recovery and values. Unterminated text and character literals stop before a raw logical line break or at EOF and report L1008 or L1009. Invalid escapes report L1010; a decoded character value containing other than exactly one scalar reports L1011. A numeric magnitude outside u128 or the explicit fixed-width suffix range reports L1012. A float literal whose nearest value in its type is infinite reports T3002; one too small to represent rounds to zero. Malformed literals preserve their original token span and expose no normalized value. |
| --- | --- |



## 4. Grammar and precedence

Appendix A and `grammar/core0.ebnf` are normative. The following table is the precedence order from lowest to highest. All ordinary binary operators are left-associative. `&&` and `||` short-circuit at runtime. Chained comparisons parse left-associatively and normally fail typing because the intermediate result is `bool`; the compiler SHOULD suggest `&&` where appropriate.

| Level | Operators / forms | Associativity |
| --- | --- | --- |
| 1 | if, match, loop, while, for | structural |
| 2 | \|\| | left, short-circuit |
| 3 | && | left, short-circuit |
| 4 | == != | left |
| 5 | < <= > >= | left |
| 6 | \| | left |
| 7 | ^ | left |
| 8 | & | left |
| 9 | << >> | left |
| 10 | + - | left |
| 11 | * / % | left |
| 12 | ! - ~ take | prefix, right-to-left nesting |
| 13 | call (), field ., index [], propagation ? | left/postfix |
| 14 | literal, path, tuple, array, record, block | atomic |

| Rule | Requirement |
| --- | --- |
| PAR-001 | Full-fidelity recovery. A parser MUST produce a navigable immutable full-fidelity tree for valid, invalid, and incomplete source. Missing-token and error nodes are permitted in analysis trees; build mode rejects every missing or recovered node. |
| PAR-002 | Precedence and associativity. The table and normative EBNF jointly define parsing. Postfix forms bind tighter than prefix forms; prefix forms nest right-to-left; ordinary binary operators are left-associative. |
| PAR-003 | Control-head brace disambiguation. In the unparenthesized condition or scrutinee of `if`, `while`, or `match`, and in the range of `for`, a left brace following a path begins the body or arm list rather than a record initializer. A record value in that position MUST be parenthesized. |
| PAR-004 | Bounded deterministic recovery. Analysis recovery MUST use declared deterministic operation and node budgets, deterministic tie-breaking, guaranteed forward progress, grammar-specific synchronization, and a fallback error node. A caller MAY additionally impose a wall-clock deadline or cancellation, but that aborts the invocation without an authoritative recovered tree; elapsed time MUST NOT change a completed conformance result. Recovery MUST NOT claim globally minimum edit distance. When a deterministic budget limits recovery, the analysis result reports `complete: false` and emits P1103. |
| PAR-005 | Nested generic close. Under maximal-munch lexing, while closing type arguments the parser MUST contextually decompose one `>>` lexical token into two ordered `>` syntax-token leaves with exact one-byte text. No other compound punctuation is contextually decomposed; whitespace is required where another compound spelling would otherwise be formed. |
| PAR-006 | Reuse-aware incremental reparse. Given a complete prior lossless parse and one replacement edit whose endpoints are UTF-8 scalar boundaries, incremental reparse MUST produce the same new source, diagnostics, completeness, build acceptance, and non-trivia syntax structure as a clean parse under the same authority and deterministic limits. It MUST reuse every maximal prior green subtree wholly outside the edit that maps to an exact structurally equivalent kind-and-text match in the new tree, and MUST report non-overlapping reused-node and reused-byte counts. Stage-0 MAY clean-parse before grafting reusable subtrees and therefore makes no sublinear latency claim; region-incremental lexing or parsing requires representative editor-workload evidence. |

### 4.1 Canonical formatting

Core-0 has one versioned whole-file format and no style options. Formatting is a syntax-preserving normalization, not a source-to-source optimization. The initial format deliberately has no line-width wrapping: this keeps its output small, deterministic, reviewable, and independently implementable while real programs establish whether a document layout algebra is justified.

| Element | Canonical Core-0 form |
| --- | --- |
| Input domain | A complete build-accepted whole-file parse. Invalid, recovered, missing-token, or deterministically incomplete input is rejected with `syntax_rejected` and no partial output. |
| File and lines | Empty input stays empty. Nonempty output ends in exactly one LF. Generated line endings are LF. Indentation is four ASCII spaces per brace depth; generated indentation contains no tabs. Original whitespace and blank lines are not retained. |
| Braces | Every `{ ... }` construct is multiline, including an empty construct. `{` ends its line, contents are indented one level, and `}` is aligned with its opener. |
| Parentheses and brackets | `(...)` and `[...]` remain inline except where an existing comment is placed on its own line. No space follows an opening delimiter or precedes its closing delimiter. |
| Separators | A comma is followed by a line break when its nearest open delimiter is `{`, otherwise by one space. A semicolon ends its line except inside `[...]`, where it is followed by one space. A colon has no preceding space and one following space. |
| Operators and adjacency | Assignment, arrows, ordinary binary operators, and comparisons have one space on each side. Prefix and postfix operators touch their operand. Path `::`, field `.`, calls, indexing, propagation `?`, and type-argument delimiters touch their neighbors. Where juxtaposition could change maximal-munch tokenization, one space separates the syntax leaves. |
| Comments | Comment leaves keep their source order and exact non-line-ending text. CR and CRLF inside comments normalize to LF. Every comment begins on its own line at the current indentation, and the next nontrivia leaf begins on a new canonical line. |
| Width | There is no maximum line width, wrapping, or token-text reflow in Core-0. |

| Rule | Requirement |
| --- | --- |
| FMT-001 | One versioned format. A formatter MUST implement the canonical Core-0 form above without style options, host-locale dependence, or platform-line-ending dependence. A formatting change is authority-visible and follows GOV-001 compatibility governance. |
| FMT-002 | Accepted-input boundary. Whole-file formatting MUST accept only a complete build-accepted parse. It MUST return `syntax_rejected` without partial output for malformed, recovered, missing-token, or incomplete syntax. |
| FMT-003 | Canonical layout. A successful formatter MUST implement every row of the canonical-form table, including boundary-safe token separation, exact final-newline behavior, four-space indentation, and the absence of width-driven wrapping. |
| FMT-004 | Source-leaf preservation. Formatting MUST preserve the ordered nontrivia syntax-leaf kinds and exact token text. It MUST preserve comment order and text except for the declared logical-line-ending normalization. It MAY replace all other trivia. |
| FMT-005 | Deterministic properties. Successful formatting MUST be byte-for-byte idempotent. Parsing formatted output under the same authority MUST be build accepted and MUST reproduce the original ordered grammar-node kinds and nontrivia leaf kinds/text. This is Stage-0 syntax equivalence; full semantic equivalence becomes additionally mandatory once typed semantic graphs and executable semantics exist. |
| FMT-006 | Bounded failure. Formatting MUST charge declared deterministic operation and output-byte limits. Limit exhaustion returns `limit_exceeded` without partial output, and the same input, authority, and limits MUST select the same result. |

## 5. Modules, imports, and names

| NAM-001 | Module declaration. A file MAY begin with one module declaration. If present, its path MUST equal the module path assigned by the build graph. Module segments use lowercase ASCII identifiers in Core-0 project metadata even though local identifiers may use Unicode. |
| --- | --- |


| NAM-002 | Explicit imports. use declarations import named symbols. Grouped imports are allowed. Wildcard imports are absent. An imported local name may be changed with as. |
| --- | --- |


| NAM-003 | Visibility. Declarations are private to their module unless prefixed pub. A pub use re-exports an imported symbol. |
| --- | --- |


| NAM-004 | No overloading. A scope contains at most one symbol for a given normalized name. Functions are not overloaded by argument type, arity, effect set, or generic count in Core-0. |
| --- | --- |


| NAM-005 | No active-path shadowing. A new local binding MUST NOT reuse a name visible on its active lexical path. Separate match arms may reuse a binding name because their scopes do not overlap. The compiler emits N2002 and proposes a distinct name. The conversion names `u8`, `u16`, `u32`, `u64`, `u128`, `i8`, `i16`, `i32`, `i64`, `i128`, `usize`, `f32`, `f64`, `char` and `bool` are visible prelude value names: function/constant declarations, parameters, locals and pattern bindings may not reuse them. Field names and path segments remain allowed; other type names, including `text`, `unit` and `never`, are not reserved (Decision 0051 C6). |
| --- | --- |


| NAM-006 | Explicit module graph. Core-0 resolution consumes a finite declared graph and MUST NOT discover modules from the filesystem, environment, network, or source order. Each graph entry has a nonempty package_id without U+0000, one package-local canonical module path, and exactly one build-accepted source file; the pair `(package_id, module_path)` MUST be unique. `package_id` denotes the exact immutable authorized package instance, separate from source-local aliases and package lineage. A canonical module path is one or more lowercase ASCII identifier segments separated by `::`; a present module declaration MUST match it. Invalid graph metadata or a deterministic graph limit fails resolution without a partial graph. Multiple-file module fragments require a future governed rule. |
| --- | --- |


| NAM-007 | Deterministic import resolution. Declarations are collected before imports. Every use path is absolute in the declared graph: for an ungrouped use the final segment names the symbol and preceding segments name its package-local module path; a grouped use prefix names that path and each item names one symbol. The module path first selects the matching module in the importing package instance. Until the separately governed source-local dependency-alias layer replaces this compatibility bridge, absence of that local module selects a different package instance only when exactly one graph entry has the requested module path; zero or multiple external candidates are unresolved and MUST NOT bind by graph order. A one-segment ungrouped use has no module prefix and is unresolved. Public re-export chains resolve to a deterministic fixed point and retain the original declaration's symbol_id. Cycles without a reachable declaration are unresolved. Graph-entry order MUST NOT affect any output. On build-accepted graphs, semantic symbol IDs, bindings, and exports MUST be independent of declaration and import order; source spans remain tied to their actual text, and diagnostics are canonically sorted. |
| --- | --- |


| NAM-008 | Import conflicts and access. A private declaration is accessible only from its defining module and MUST NOT be exposed by an import or public re-export from another module. Two imports that bind the same NFC-normalized local name emit N2003 even if they target the same declaration. A local declaration conflicting with an imported name, or two declarations with the same normalized name, emits N2002. Missing modules, symbols, and ungrounded re-export cycles emit N2001; a declared/assigned module mismatch emits N2004; private access emits N2005. |
| --- | --- |


| NAM-009 | Scoped identifier security. NFC remains the only identifier-identity transformation. When distinct NFC-normalized declaration names in one module scope have the same Unicode 17.0.0 UTS #39 internal skeleton, resolution emits N2006 as a warning and does not alias or reject either name. The internal skeleton is NFD, removal of Default_Ignorable_Code_Point, the Unicode 17.0.0 `confusables.txt` MA mapping per scalar, then NFD. Script mixing alone does not warn. This Stage-0 same-scope check is intentionally not a claim of full bidi-skeleton or UTS #55 source-security conformance. The exact Unicode data files are normative hashed authority assets. |
| --- | --- |


MODULE EXAMPLE

```text
module app::users;
use core::{Option, Result};
use storage::query as run_query;

pub struct User {
    pub name: text,
    pub active: bool,
}
```
NAM-003 and NAM-008 clarification (owner approval, 2026-12-24): [Decision 0055](spec/decisions/0055-private-struct-fields.md) makes a struct field without `pub` private to the module that declares the struct. Outside that module, reading, assigning, passing as `inout`, or naming the field in a record pattern emits N2005. So does a record initializer for a struct with any private field, whichever fields it names. A record pattern for one requires `..`. The fields of an enum variant have the enum's visibility.
## 6. Types

### 6.1 Primitive and constructed types

| Family | Core-0 types and rules |
| --- | --- |
| Primitive | unit, bool, i8/i16/i32/i64/i128, u8/u16/u32/u64/u128, usize, f32, f64, char, text, never. |
| Product | Tuples and nominal struct types. A one-element tuple requires a trailing comma in type and value syntax. |
| Sum | Nominal enum types with unit, tuple, or record variants. All variants are closed at the declaration. |
| Array | [T; N], where N is a non-negative integer literal representable as usize. Dynamic arrays and slices are deferred. |
| Functions | fn(parameter modes and types) -> return !{closed effects}. Function values have no captured environment in Core-0; closures are deferred. |
| Generic | Nominal types and functions may declare type parameters. Parameters are invariant and unconstrained. Explicit type arguments are not surface syntax in Core-0; they are inferred from arguments and expected result. |
| Prelude | Option<T>, Result<T,E>, and Box<T> are predeclared nominal types with specified contracts. |


| TYP-001 | Non-nullability. A value of type T is always a valid T. There is no null, nil, undefined, nullable reference, platform type, or force-unwrap operator. Absence is Option<T>. This follows the sound non-null-by-default direction used by modern null-safe systems. [R45] |
| --- | --- |


| TYP-002 | No implicit conversions. The compiler MUST NOT insert numeric widening, narrowing, signedness conversion, float/integer conversion, text/number conversion, bool conversion, or user-defined conversion. Contextual typing of a literal is not a conversion and succeeds only when the mathematical literal is representable. |
| --- | --- |


| TYP-003 | No general subtyping. Type equality is nominal for structs/enums and structural for tuples, arrays, functions, and primitives. never is the only bottom type. Effect-set inclusion is checked separately and is not value subtyping. |
| --- | --- |


| TYP-004 | Recursive types. A nominal type is rejected when its storage graph contains itself without crossing Box<T>. Option<T> and Result<T,E> do not create indirection by themselves. |
| --- | --- |


| TYP-005 | Public boundary explicitness. Every function parameter and return type is explicit. Omitted, explicit empty, and explicit nonempty effect clauses are distinct source states. A public function MUST include an effect clause, including !{} for no observable effects; omission reports E5003 `missing_public_clause`. Private functions MAY omit the clause and receive an inferred closed set. Unknown and duplicate effect names report E5003 before canonical closed-set creation. |
| --- | --- |


| TYP-006 | Checked-type separation. A build-eligible `CanonicalType` is immutable and complete and contains only primitive types, stable-symbol nominal types with invariant arguments, structural tuples, fixed arrays, structural functions, and declaration-ordinal type parameters. Invocation-local inference variables, typed-hole obligations, diagnostic-backed error poison, interners, caches, source aliases, and allocation identity are distinct categories and MUST NOT be representable as canonical checked types. |
| --- | --- |


| TYP-007 | Canonical type identity. Version 1 canonical type bytes are UTF-8 JSON arrays with no insignificant whitespace: `["primitive",name]`, `["nominal",symbol_id,[arguments...]]`, `["tuple",[elements...]]`, `["array",element,length_decimal_string]`, `["function",[[mode,type]...],result,[effects...]]`, and `["parameter",declaration_ordinal_decimal_string]`. Array lengths and parameter ordinals use canonical unsigned decimal without leading zeroes except zero; effects are exact lowercase names, deduplicated, and sorted. The lowercase type identity is SHA-256 over `UTF8("anvl:type:1") || 0x00 || canonical_bytes`. This is a checked-type identity, not a stable binary ABI or complete public-interface format. |
| --- | --- |


| TYP-008 | Bounded checking. Every type operation receives positive caller-declared maxima for canonical type depth, checking operations, simultaneously live inference variables, gathered generic evidence, emitted diagnostics, explanation operations, and response bytes. Counters use checked arithmetic. Exhaustion emits T3007 and publishes no canonical module or partially build-accepted result; elapsed wall time and cancellation may abort but MUST NOT choose a semantic outcome. Default values are implementation measurements, not language semantics. |
| --- | --- |


| TYP-009 | Causal type failures. A primary type diagnostic records a causal expression identity, stable code, canonical expected and actual types when known, relevant stable declaration or parameter identity, a bounded causal chain, and completeness. An `ErrorType` requires an unforgeable token returned by emitting that primary diagnostic. Dependent operations propagate the token and suppress diagnostics whose only cause is the poisoned value. Typed holes remain separate incomplete obligations and never become build types. |
| --- | --- |


| TYP-010 | Open parts. The type written for a variable MAY contain `_` for a part that its value decides, or be `_`. The value is checked against the rest of the type as if that type were written in full. Where `_` stands, nothing is required of the value. When several values meet there, as in branches, arms, elements or `break` values, the first one with a type decides for the others, and the fields of a generic record decide for its type arguments. A part that nothing decides is T3004. `_` in any other written type is T3001. The type of the variable is complete, and no open part is representable in a checked type. |
| --- | --- |


### 6.2 Bidirectional type checking

Core-0 uses two judgments: synthesis Γ ⊢ e ⇒ T, which computes a type from an expression, and checking Γ ⊢ e ⇐ T, which validates an expression against an expected type. The implementation may use a different internal algorithm only if acceptance, diagnostics, and inferred types conform.

| Construct | Rule |
| --- | --- |
| Literal | Checks against an expected numeric type when present; otherwise uses the default literal type. |
| let / var | If an annotation is present, the initializer is checked against it. Otherwise the initializer must synthesize a complete non-never type. |
| if | Condition checks as bool. With an expected type, both branches check against it; otherwise their synthesized types must be equal, with never permitted on either side. |
| match | The scrutinee synthesizes a type. Patterns are checked against it. Arms follow the same expected/synthesized rule as if. |
| Call | The callee synthesizes a function type. Arguments are checked left-to-right against parameter types and access modes. |
| Record/variant construction | The constructor fixes the nominal type; field/element expressions are checked against declared types. |
| Typed hole | In analysis mode, a hole checks against any expected type and records that type plus ownership/effect constraints. Without an expected type, it records an unsolved type variable and emits A7001. |


### 6.3 Generic typing

| GEN-001 | Explicit generic declarations. Generic type parameters appear in angle brackets on a declaration. They are universally quantified at the declaration boundary and instantiated freshly at each use. Per-type meaning is instantiated during elaboration outward from main, keyed by the definition and concrete type arguments. The checker rejects every instantiation cycle in which a parameter flows into a strictly larger type containing itself, including in uncalled functions, with T3008 at the call closing the cycle. Distinct copies are counted before sharing or lazy generation: at most 8,192 per definition, with T3009; a program-wide backstop of 250,000 is raisable in the package manifest. Copies never count toward the declaration limits of the active resource profile. Decision 0050. Amendment 2026-10-18, approved by owner Wilson in this optimization round: 4,096 described the implementation profile at the time; generic copies remain excluded from the declaration limits of every active resource profile. |
| --- | --- |


| GEN-002 | No implicit generalization. Local let and var bindings are monomorphic. A reusable polymorphic operation must be declared as a named generic function or type. A generic function value without enough evidence to select one monomorphic type is T3004 (including let f = id). Decision 0050. |
| --- | --- |


| GEN-003 | No trait constraints in Core-0. A generic body may use only operations valid for all values of a parameter: read access, take, construction into generic containers, return, and pattern-independent control flow. Arithmetic, equality, field lookup, cloning, and formatting on an unconstrained parameter are rejected. |
| --- | --- |



### 6.4 Constant declarations

Core-0 supports deliberately small top-level constants so that compile-time behavior remains finite, deterministic, and independently implementable.

| Rule | Requirement |
| --- | --- |
| CST-001 | Explicit type and const-safe storage. A user `const` MUST have an explicit type. Its type must be `Copy` and must not contain `text`, `Box`, function values, access values, or any other affine or runtime-managed storage. |
| CST-002 | Constant-expression subset. An initializer may contain literals, references to constants, tuple/array/record/variant construction, parentheses, built-in unary or binary operators whose operands are const-safe, and the explicit numeric conversions of Decision 0051 on const-safe operands. A failing conversion in an initializer is K6103. Other calls, blocks with statements, `if`, `match`, loops, indexing, field access, `take`, `?`, allocation, I/O, explicit panic, and typed holes are forbidden. |
| CST-003 | Dependency graph and cycles. Constant references may be forward or imported. Implementations construct a deterministic dependency graph; every cycle is rejected with K6102 and a causal path. Declaration order does not change a valid constant value. |
| CST-004 | Evaluation and failures. Constant evaluation uses the same numeric and floating rules as runtime evaluation. Overflow, division by zero, invalid shift, or another checked failure is a compile-time K6103 diagnostic rather than runtime `panic`. Invalid constructs use K6101. Evaluation is deterministic, cannot perform host effects, and fails closed with K6104 when a generated evaluator resource limit is exhausted. |

The generated constant-evaluation registry fixes deterministic Core-0 limits of 1,000,000 evaluated steps, 65,536 dependency edges, expression depth 256, 262,144 materialized value nodes, and 64 reported causal-path entries. Core-0 has no unlimited mode. Counters are checked before consuming a unit; the first exhausted resource in stable evaluation order is recorded with the configured limit and attempted count. Increasing a limit is compatible, while decreasing one requires recorded authority review.

The generated prelude registry defines `MIN` and `MAX` for every signed and unsigned integer primitive. Fixed-width values are identical on every target; `usize::MAX` is derived from the explicit 32- or 64-bit compilation target and never from the host compiler process.

Public constant names, types, and values are part of the source interface. The binary ABI remains unstable until separately specified.

## 7. Values, ownership, and access

Core-0 adopts a value model with affine ownership and second-class access. This is intentionally narrower than Rust borrowing: accesses exist only while evaluating a call or projection and cannot become stored program values.

### 7.1 Copy and affine values

| OWN-001 | Copy derivation. unit, bool, integer, floating, char, and never are Copy. Tuples, fixed arrays, structs, and enums are Copy exactly when every stored component is Copy. text, Box<T>, and any aggregate containing them are affine. Type aliases do not change Copy status. An unconstrained generic type is potentially affine in its generic body; the concrete instantiation decides Copy status at the call site. Recursive classification fails closed within the declared type-depth and checking-operation limits. |
| --- | --- |


| OWN-002 | Use of Copy values. Reading a Copy place produces a copy and leaves the place initialized. A compiler MAY optimize the physical copy but MUST preserve value behavior. This ordinary value production does not shorten a parameter-mode `read` access established under ACC-002 and ACC-003. |
| --- | --- |


| OWN-003 | Taking affine values. A named affine root in an owning position requires `take`; a fresh temporary transfers without a marker. Owning positions are binding initializers, assignment right-hand sides, returns, value-carrying `break`, the value of an `if` branch or `match` arm that anything uses, even if only to read it, `take`-parameter arguments, stored aggregate or variant fields, and by-value affine pattern bindings. Read and default-parameter arguments, operators, conditions, indices, projection tests, and non-consuming patterns do not transfer. After `take`, the root is uninitialized until a `var` or an `inout` parameter is reassigned. Reading, taking, or dropping an uninitialized place is O4001; omitting the required marker is O4002. |
| --- | --- |


| OWN-004 | No partial moves. `take` may name an entire local, an entire `take` or `inout` parameter, or a complete aggregate place. It MUST NOT move one field or indexed element from an aggregate in Core-0; that is O4006 and leaves the root unchanged. A consuming match transfers the aggregate as a whole into a private match temporary before pattern tests. Failed patterns and guards consume no components; only the selected arm receives by-value bindings, and the temporary retains any unbound remainder for cleanup. |
| --- | --- |


| OWN-005 | take on Copy values. take is valid for a Copy place and produces an ordinary copy while leaving the place initialized. This permits one generic body to express ownership transfer for both Copy and affine instantiations without specialization. |
| --- | --- |


EXPLICIT OWNERSHIP TRANSFER

```text
fn choose(take first: text, take second: text, flag: bool) -> text !{} {
    if flag {
        take first
    } else {
        take second
    }
}

fn example() -> text !{} {
    let a = "alpha";
    let b = "beta";
    choose(take a, take b, true)
}
```

### 7.2 Parameter access modes

| Mode | Caller syntax | Callee rights | Escape rule |
| --- | --- | --- | --- |
| read (default) | f(value) | Read the value and its projections; Copy values may be copied. No mutation or affine take. Shared access lasts for the full call for both Copy and affine places. | Cannot be returned, stored, captured, or embedded as access. |
| inout | f(inout place) | Read and assign the place and disjoint projections. May take the whole value if it assigns a new one before returning. | Ends when the call returns or panics. Exclusive for its duration. |
| take | f(take value) | Own the value; may return, store, destructure, or take it again. | Ownership belongs to the callee. Caller place becomes uninitialized. |


| ACC-001 | Second-class access. read and inout are parameter and projection modes, not constructible types. A program cannot spell Ref<T>, &T, or a lifetime in Core-0. |
| --- | --- |


| ACC-002 | Access overlap. During one call, multiple read accesses may overlap. Every parameter-mode read place, including a Copy place, remains active through the call. Any inout access must be disjoint from every other active read or inout access. The compiler compares root places and projections; distinct struct fields and unequal known in-bounds fixed-array indices are disjoint. An unknown index does not itself prove separation, but comparison continues so a later unequal field or known index may do so. |
| --- | --- |


| ACC-003 | Argument order. The callee and arguments are evaluated left-to-right exactly once. For a read or inout place argument, storage designation evaluates its value-producing base and index subexpressions and performs bounds checks before reserving the resolved place; designation itself does not read stored contents. Earlier reservations remain active during later designation. Every established reservation remains active until the call completes, and failure releases it without executing the call. A fixed-array index is contextually `usize`; successful bounded CST-002 evaluation supplies a known canonical key, while an ineligible, runtime-dependent, or failed optional evaluation supplies `unknown` without a const-only diagnostic. Checking-budget exhaustion remains T3007. |
| --- | --- |


| ACC-004 | Mutation visibility. Assignment through inout changes the caller’s value directly. Local mutation and inout use are represented in the semantic graph but do not add an externally observable effect label. |
| --- | --- |


| ACC-005 | Giving an `inout` value back. A function may take the whole value of an `inout` parameter, which is then uninitialized until the function assigns it. Every way of returning, including the end of the body and an early return by `?`, MUST find every `inout` parameter initialized; otherwise it is O4001. A panic may leave one uninitialized. Nothing can read it afterwards, and unwinding drops only the values that still exist. Decision 0057. |
| --- | --- |


| ACC-006 | What a box holds. `unbox(b)` without `take`, where `b` names a place, designates the content of the box as one more step of that place, like a field or an element. It is read where it is, the box keeps it and nothing is allocated. A Copy value may be copied out of it. Giving away an affine value needs `unbox(take b)`, which takes the content and uses up the box; without `take` it is O4002, or O4005 when `b` is only lent. ACC-002 applies to the content as to any other projection, so assigning `b`, taking it or passing it as `inout` while the content is read is O4004. The content MUST NOT be passed as `inout`, which is O4007. An operand that names no place, such as `unbox(box(x))`, is taken. Decision 0062. |
| --- | --- |


### 7.3 Initialization and destruction

| LIFE-001 | Definite initialization. Every readable place must be definitely initialized on all reachable control-flow paths. A join treats a root as initialized only when every reachable predecessor does; terminated paths do not join, short-circuit right operands and possibly zero-trip loop bodies are optional paths, and loops iterate to a finite fixed point or fail closed with T3007. `var` declarations require an initializer in Core-0. A moved `var` or `inout` parameter may be reassigned before later use. |
| --- | --- |


| LIFE-002 | Drop order. On normal block exit, live affine locals are dropped in reverse completion order of their declarations; transferred roots are omitted. On assignment to a live affine `var`, the right-hand side is evaluated successfully first, then the old value is dropped before the new value becomes stored. Reinitializing a moved `var` or `inout` parameter performs no old-value drop. These cleanup facts remain crate-private until runtime execution is specified. |
| --- | --- |


| LIFE-003 | Panic unwinding. panic unwinds frames and executes the same drops exactly once. A drop operation in Core-0 cannot fail or panic because user-defined destructors are deferred. |
| --- | --- |

LIFE-003 clarification (owner approval, 2026-10-21): [Decision 0054 D1](spec/decisions/0054-shared-native-lowering.md) accepts terminating native Core-0 panics as an as-if implementation at the child-process boundary with read-only scalar entries. The pinned non-returning helper records the panic, flushes host output and the observation channel, and exits; skipped drops only release unobservable memory (ERR-004, OWN-001, DYN-003, DYN-007, ALC-004). Normal cleanup and abstract drop order remain binding. Before admitting catchable panics, user destructors, in-process test isolation, deallocation transcripts or native entry `inout`, reopen D1 and move to a versioned value-plus-status register return with drops on panic edges.

## 8. Expressions and control flow

| Rule | Requirement |
| --- | --- |
| EXP-001 | Expression-oriented blocks. A block’s value is its final expression when that expression has no semicolon. A block ending in a statement has type `unit`. |
| EXP-002 | Assignment. A whole mutable local or `inout` parameter is a valid assignment target whether initialized or moved; a mutable projection requires an initialized root. Assignment to `let`, a `read` or `take` parameter, or another non-mutable target is O4007. Assignment evaluates the right side first; it then drops an initialized old affine value, if any, before storing the new value. |
| EXP-003 | If. `if` requires `bool`. An `else` branch is required when a non-unit value is expected. Branches follow bidirectional checking rules. |
| EXP-004 | Match. Arms are tested top-to-bottom and every match expression MUST be exhaustive. Closed enums, bool, unit, tuples, records, and nested finite products enumerate constructors; other domains retain an open remainder covered only by `_` or a binding. Guards are checked as bool but ignored for coverage, so a guarded arm never covers a case by itself. Unreachable arms are rejected with T3021. |
| EXP-005 | Loops. `while` has type `unit`. `loop` has type `never` when no reachable `break` exists; otherwise every reachable `break` value has one type. When the surrounding code requires a type of the loop, each of them is checked against it. Labels are deferred. |
| EXP-006 | Return. `return` checks its expression against the declared function return type. Returning a named affine value requires `take` unless it is a fresh temporary. |
| EXP-007 | Counted loops. `for i in start..end { body }` evaluates `start` and then `end` once, then runs the body with `i` equal to `start`, `start + 1` and so on, as long as `i < end`. When `start < end` is false at the outset, the body does not run. Both ends have one integer type. An end built only from unsuffixed literals takes it from the other end, and two of them default as usual (OP-002). `i` is a new immutable binding in each pass, visible only in the body, and `_` binds nothing. `continue` moves on to the next number, `break` carries no value and the loop has type `unit`. Counting never overflows and adds no effect. `start..end` is part of `for`, not a value. Decision 0058. |
| EXP-008 | Plain numbers. A plain number is built only from unsuffixed literals and operators, or is a block, `if` or `match` that can only give such numbers. When the surrounding code requires no type, a plain number takes the type of the first value beside it that has a numeric type of its own: the other branch of an `if`, another arm of a `match` or another element of an array. Where each one stands makes no difference. Without such a value it defaults as usual. The two sides of an operator follow OP-002. A value that learns its type from its use, such as `make()` for `fn make<T>() -> T`, decides nothing. Decision 0060. |

### 8.1 Built-in operator matrix

Core-0 has no user-defined operators. The machine registry `spec/operators.json` is normative and records type families, evaluation order, checked failures, and constant-evaluation eligibility.

| Operators | Accepted operands | Result and behavior |
| --- | --- | --- |
| &&, \|\| | `bool`, `bool` | `bool`; left operand first, right operand evaluated only when required. Static effects include the right operand because it may execute. |
| `!` | `bool` | Boolean negation. |
| `==`, `!=` | Identical equality-comparable types | Structural/content equality, evaluated left-to-right and stopping when the result is known. Equality-comparable types are `unit`, `bool`, integers, floats, `char`, `text`, and tuples, arrays, structs, enums, `Option`, or `Result` whose stored fields are equality-comparable. `Box` and function values are not equality-comparable in Core-0. Float equality follows IEEE rules. |
| `<`, `<=`, `>`, `>=` | Identical integer, float, or `char` types | `bool`. Integer mathematical order; `char` Unicode scalar order; IEEE ordered float comparison, false when unordered by NaN. |
| `+`, `-`, `*` | Identical integer or float types | Same type. Integers are checked and may `panic`; floats follow strict IEEE behavior. Text concatenation is a named library operation, not `+`. |
| `/` | Identical integer or float types | Same type. Integer zero and signed MIN/-1 are checked failures. Float division follows IEEE behavior. |
| `%` | Identical integer types only | Same integer type with the specified remainder relation. Float remainder is a named library operation if later admitted. |
| &, \|, ^, ~ | Integer types only; binary operands identical | Fixed-width bitwise operation. Booleans are not accepted. |
| `<<`, `>>` | Any integer left and count types, independently | Result has the left type. Negative counts or counts at least the left width panic `InvalidShift`, checked before narrowing. Valid left shifts discard outgoing bits at the left width; signed right shift is arithmetic, unsigned right shift zero-fills. Unsuffixed count literals use `usize` context; already typed counts are not converted. Decision 0048. |
| unary `-` | Signed integer or float | Same type. Integer minimum negation panics `Overflow`; floats use IEEE negation. |

| Rule | Requirement |
| --- | --- |
| OP-001 | Exact operator authority. Operand families, result types, evaluation order, short-circuiting, const eligibility, and failure behavior are defined only by `spec/operators.json` and the rules above. |
| OP-002 | No implicit operator conversion. Binary operators require the exact operand relationship named by the registry. A potentially representable literal may use contextual typing; an already typed value is never widened or coerced. When both operands must have the same type, an operand that is a plain number (EXP-008) takes the type of the other operand, on either side, unless the surrounding context already requires one. Two such operands default as usual. Decision 0059. |
| OP-003 | Structural equality. Aggregate equality is available only when every stored component is equality-comparable. It follows declaration/index order and has no hidden allocation or user dispatch. An affine left operand is a `read` access that lasts until the comparison ends, so a right operand that assigns it, takes it or passes it as `inout` is O4004. |
| OP-004 | Unsupported operations. An operator/type combination outside the registry is rejected with T3040. When the sole problem is an unavailable implicit numeric conversion, T3003 remains the primary diagnostic. |

HANDLING ABSENCE EXPLICITLY

```text
fn manager_name(user: User) -> text !{alloc} {
    match user.manager {
        Option::Some(manager) => text::clone(manager.name),
        Option::None => "No manager",
    }
}
```

The explicit clone makes ownership and allocation cost visible. Infallible allocation may cause a host `ResourceAbort` on resource exhaustion, but it does not add the language-level `panic` effect.


## 9. Absence, failure, contracts, effects, and resources

### 9.1 Option and Result

| Rule | Requirement |
| --- | --- |
| ERR-001 | Absence. `Option<T>` has exactly `Option::Some(T)` and `Option::None`. Ordinary field access, indexing, calls, and arithmetic never lift automatically over `Option`. |
| ERR-002 | Recoverable failure. `Result<T,E>` has exactly `Result::Ok(T)` and `Result::Err(E)`. APIs use `Result` for expected recoverable failure rather than sentinel values, null, or panic. |
| ERR-003 | Propagation operator. For `x?` in a function returning `Result<U,E>`, `x` must be `Result<T,E>`; `Ok` yields `T` and `Err` returns the same `E`. In a function returning `Option<U>`, `x` must be `Option<T>`; `Some` yields `T` and `None` returns `None`. No automatic error conversion occurs. |
| ERR-004 | Panic. `panic(text)` has type `never` and effect `panic`. Panic is not catchable in Core-0. Host embeddings observe structured `PanicInfo` after Core-0 drops run. Resource exhaustion is not represented as `PanicInfo`. Semantic `PanicInfo` contains the exact definition subject, exact executable-node subject, and exactly one payload: `Explicit{text}`, `Overflow`, `DivideByZero`, `InvalidShift`, `Bounds`, `AssertionFailed`, or `ContractViolation{phase, ordinal}`. Only explicit panic text is semantic; formatted messages, spans, backtraces, and provenance locations are report metadata. |
| ERR-005 | Ownership of propagation. `?` consumes its operand. A named affine `Option` or `Result` requires an owning operand such as `(take value)?`; Copy operands may be propagated without `take`. |
| ERR-006 | Ignored results. A `Result` that is the value of an expression statement or the final value of a `loop` body is T3012. `let _ = value;` discards one on purpose: it binds nothing and drops the value at once. |

### 9.2 Effects

| Effect | Introduced by | Not introduced by |
| --- | --- | --- |
| `io` | Host I/O, file/network/process operations, console output, environment access | Pure computation, local mutation, reading an argument |
| `alloc` | Dynamic storage requests, Box creation, cloning variable-size values, text concatenation requiring storage | Static literals, fixed stack arrays, moves, read/inout access |
| `panic` | Checked arithmetic or bounds failure, `assert`, explicit `panic`, contract failure | `Result::Err`, `Option::None`, ordinary allocation request, host ResourceAbort |

| Rule | Requirement |
| --- | --- |
| EFF-001 | Effect inference. A generated prelude/operator fact, explicit `panic` or `assert`, contract presence, or exact imported/function-value summary is a local observation. A direct call contributes the callee’s closed set. Compound expressions take the union of all possibly evaluated subexpressions: this includes every control-flow alternative and a short-circuit right operand even when a current value is constant, but excludes source after a guaranteed terminating expression. Omitted private summaries are the least fixed point over these observations and calls; deterministic limit failure accepts no partial summary. |
| EFF-002 | Declared upper bounds. An explicit effect clause is an upper bound checked after body and call closure. E5001 reports the excess closed set and one bounded causal chain. Contract-added `panic` is checked by C6001 and is excluded from the same declaration’s E5001 excess calculation to avoid a duplicate root cause. Unused declared effects SHOULD lint. |
| EFF-003 | Function values. A function type contains a closed effect set. A function with fewer effects may be used where an otherwise identical function type permits a superset only when directly checking that function value against a contextual function type; parameters, ownership modes, result, and generic identity remain identical. This is not general value subtyping and does not coerce an already-built aggregate. Calling a function value contributes its declared closed set. Open effect variables are deferred. |

### 9.3 Contracts

| Rule | Requirement |
| --- | --- |
| CON-001 | Contract language. `requires` may reference parameters and constants; `ensures` may additionally reference `result`. Contract expressions use literals, total pure operators, read-only field projections, and pure constants. A concrete checked operator is total only when the existing exact constant proof proves its failure impossible; otherwise E5002 reports `partial_operator`. Calls remain forbidden even when typed `!{}`. Contracts may not allocate, mutate, panic, use `?`, contain loops, or contain build-mode holes. A field projection designates no mutable access and transfers no affine value. |
| CON-002 | Runtime semantics. All `requires` clauses precede all `ensures` clauses; a later `requires` reports C6002 `phase_order`. `requires` execute in source order after arguments, designation, and caller access establishment but before the body. `ensures` execute in source order after a normal result and before return to the caller. A `requires` reference to `result` reports C6002 `result_scope`. False produces `PanicInfo::ContractViolation`. M1B records this order; M1C implements it. |
| CON-003 | Static discharge. Accepted Core-0 proof status is `proved` when bounded exact proof establishes the clause and `checked` otherwise. Static proof may remove redundant runtime evaluation only after M1C evidence validates that optimization, and it never removes `panic` from a public contract-bearing function type. Core-0 has no source assumption and accepts neither `assumed` nor `unknown` status. |

### 9.4 Allocation and resource exhaustion

Core-0 distinguishes language semantics from finite host-resource failure so that valid optimization does not become dependent on whether an unused allocation happened to exhaust a test budget.

| Rule | Requirement |
| --- | --- |
| ALC-001 | Sufficient-resource semantics for infallible allocation. In the ordinary language semantics, `box`, `text::clone`, `text::concat`, and `text::slice` succeed and carry `alloc` but not `panic`. On a finite host, exhaustion may cause `ResourceAbort::OutOfMemory`, which is outside normal value/PanicInfo equivalence, has no guaranteed unwinding, and may be optimized away with the allocation. |
| ALC-002 | Explicit fallible allocation. `AllocError` has exactly `OutOfMemory` and `CapacityOverflow`. `try_box`, `text::try_clone`, and `text::try_concat` return `Result<_,AllocError>` and make allocation failure ordinary observable behavior. Checked logical-size overflow returns `CapacityOverflow` before any allocator request; a matching allocator failure returns `OutOfMemory`. Their failure must be preserved by optimization. |
| ALC-003 | Assurance policy. A profile that requires bounded or recoverable resource behavior MUST prohibit infallible allocation in the governed component or require an explicit allocator/budget capability. Such a policy is recorded in the artifact contract. |
| ALC-004 | Exact allocation input. Reference execution receives a bounded ordered allocation transcript. Every entry binds ordinal, exact operation (`Box`, `TextClone`, `TextConcat`, or `TextSlice`), fallibility, logical extent, and response. Box extent is one logical object and text extent is the checked UTF-8 result byte count. Missing, extra, reordered, or mismatched entries make execution input invalid instead of shifting later responses. Infallible failure is `ResourceAbort::OutOfMemory` and makes no cleanup promise. |

CONTRACT SYNTAX

```text
fn checked_identity(x: u32) -> u32 !{panic}
    requires x <= 1000;
    ensures result == x;
{
    x
}
```

## 10. Dynamic semantics


### 10.1 Evaluation model

| Rule | Requirement |
| --- | --- |
| DYN-001 | Strict left-to-right evaluation. Operands, call arguments, array elements, record fields, tuple elements, pattern guards, and structural equality fields are evaluated left-to-right exactly once. The optimizer may reorder only when it proves the change unobservable under effects, panic, access conflicts, drop order, and explicit fallible resource operations. |
| DYN-002 | Determinism. For a fixed program, input values, modeled host-effect trace, and explicit fallible allocator responses, Core-0 evaluation is deterministic. Scheduling, time, randomness, and concurrency are outside Core-0. |
| DYN-003 | Observable behavior. Under the sufficient-resource assumption for infallible allocation, observable behavior is the returned value or `PanicInfo`, ordered host-effect trace, externally visible `inout` mutation, and results of explicit fallible allocator operations. Allocation addresses, eliminated infallible allocations, optimization choices, and host ResourceAbort are not ordinary observable behavior. |
| DYN-004 | Boolean conditions only. `if`, `while`, &&, \|\|, and `!` require `bool`. There is no truthiness conversion. |
| DYN-005 | Short-circuit logic. a && b does not evaluate `b` when `a` is false; a \|\| b does not evaluate `b` when `a` is true. Skipped evaluation produces no runtime effects, panic, moves, accesses, or drops from the skipped operand. |
| DYN-006 | Deterministic reference input and limits. Reference execution reads no ambient time, randomness, environment, file, network, locale, process, or allocator state. Typed capability and allocator request/response transcripts are absent by default and exact when supplied. Transitions, frames, continuations, locals, heap objects, value depth/elements/bytes, trace events, allocator requests, host requests, and report frames use separate checked counters charged before consumption. Exhaustion produces an incomplete `EvaluationLimit`, never a return, `PanicInfo`, or `ResourceAbort`; elapsed time does not select a semantic outcome. |
| DYN-007 | Closed runtime observations. The bounded internal `RuntimeValue` forms are unit, bool, Unicode scalar, exact-width signed and unsigned integers including target-bound `usize`, f32/f64 exact bits, UTF-8 text, ordered tuples and arrays, nominal records by exact definition subject and declaration-order fields, nominal variants by exact definition subject and variant ordinal, and logical boxes without observable host addresses. A completed observation contains exactly one return, `PanicInfo`, or `ResourceAbort` plus ordered host events, final `inout` outputs, allocation events, and nonsemantic counters. Invalid or incomplete observations cannot masquerade as language results. |

### 10.2 Integer semantics

| Operation | Behavior |
| --- | --- |
| Representation | Signed integers use two’s-complement mathematical ranges; unsigned integers use 0 through 2^N−1. The language meaning is independent of host overflow behavior. |
| + − × | Exact mathematical result followed by range check; out of range panics Overflow. |
| / % | Division truncates toward zero. Division by zero panics DivideByZero. MIN / −1 panics Overflow. Remainder follows a = (a / b) × b + a % b. |
| Shifts | Preserve the integer count's type and value; negative counts or counts at least the left width panic InvalidShift before narrowing. Valid shifts operate on the left operand's fixed-width bits, without overflow for discarded bits. |
| Bitwise | & \| ^ ~ operate on the fixed-width two’s-complement bit pattern. |
| Explicit alternatives | The prelude supplies checked_*, wrapping_*, and saturating_* operations. Only wrapping_* intentionally discards overflow information. |


| INT-001 | Checked default arithmetic. Built-in integer +, -, *, unary -, and narrowing constructors compute the mathematical result and panic Overflow when it is outside the destination range. The operator result type is the operand type; mixed integer types are rejected. Overflow stays checked in release unless proven impossible; release builds list retained checks by source line. Integer T(x) accepts integer or char inputs exactly or panics Overflow; float-to-integer requires a named rounding form. Conversion effects depend on whether the type pair can fail on either a 32-bit or a 64-bit target, except when exact constant evaluation proves all constant operands safe (Decision 0026 V08). Locals are not constants; failing constants still carry panic and fail at runtime in bodies, and are K6103 only in const initializers. Decisions 0051 and 0052. |
| --- | --- |


| INT-002 | Division and remainder. Integer division truncates toward zero. Division or remainder by zero panics DivideByZero. MIN / -1 and MIN % -1 panic Overflow. Otherwise a == (a / b) * b + (a % b), and the remainder has the sign of a or is zero. |
| --- | --- |


| INT-003 | Fixed-width shifts. Both operands are integer primitives, independently typed; the result has the left type. Preserve the count's mathematical value and reject negative counts or counts at least the left bit width with InvalidShift before any execution narrowing. Unsuffixed count literals use usize context under ordinary left-to-right expression typing, without coercing already typed operands. For a valid count k and width w, left shift retains (bits(left) * 2^k) modulo 2^w and reinterprets signed results as two's complement; discarded bits do not cause Overflow. Signed right shift is arithmetic; unsigned right shift shifts in zeroes. Evaluate left then right exactly once. Constant evaluation uses the same numeric rules, reporting K6103 on a checked failure. Decision 0048. |
| --- | --- |


### Explicit numeric conversions (Decision 0051)

The conversion prelude reserves exactly `u8`, `u16`, `u32`, `u64`, `u128`,
`i8`, `i16`, `i32`, `i64`, `i128`, `usize`, `f32`, `f64`, `char` and `bool` in
the value namespace. NAM-005 reports N2002 at a conflicting function/constant,
parameter, local or pattern binding and proposes a distinct name. Field names
and path segments remain allowed. Other type names, including `text`, `unit`
and `never`, remain valid value-binding names (Decision 0051 C6).

`T(x)` for an integer target and an integer or char source returns the exact
value or panics Overflow. Integer sources also
support `T::checked_from(x)` returning `Option<T>`, `T::wrapping_from(x)` keeping
the low two's-complement bits, and `T::saturating_from(x)` clamping to range;
these three policies carry no panic.

For f32/f64 to integer, use `T::trunc_from(f)`, `T::round_from(f)` (nearest,
ties away from zero), `T::floor_from(f)` or `T::ceil_from(f)`. Round first,
then panic Overflow on NaN, infinity or a result outside the target range.
`T(f)` on a float is a compile error with help naming these four forms.
`T::checked_from(f)` returns Some only for finite, integral values in range;
negative zero gives Some(0). `T::saturating_from(f)` truncates and clamps,
with NaN giving zero. The x86-64 release target assumes SSE4.1 (x86-64-v2),
or emits inline rounding sequences.

There is no `as`, bool conversion, panicking `char(n)`, or `wrapping_from`
from floats. Only `char::checked_from(n)` constructs a char from an integer.
No unnamed float-to-integer policy is admitted except `saturating_from`.
All approved forms accept const-safe operands in `const` initializers (CST-002).
The checker and SSA verifier apply the same constant-operand effect exception.
NaN and infinities display as `NaN`, `inf` and `-inf` (Decision 0052 O2).

### 10.3 Floating semantics

| FLT-001 | IEEE behavior. f32 and f64 follow IEEE 754 binary32 and binary64 for basic operations. NaN compares unequal to every value including itself; +0 and −0 compare equal; ordered comparisons with NaN are false. |
| --- | --- |


| FLT-002 | No hidden fast math. A Core-0 compiler MUST NOT reassociate, contract, ignore NaNs/infinities, flush subnormals, or otherwise enable fast-math semantics. A later profile may add explicit numerical modes with different function types. |
| --- | --- |

| FLT-003 | Deterministic arithmetic NaN. Input and stored float values preserve exact IEEE bits, including NaN payloads, signed zero, infinities, and subnormals. Every f32 or f64 arithmetic operation canonicalizes a NaN result to the positive canonical quiet-NaN bit pattern for that width. Basic operations use round-to-nearest, ties-to-even. |
| --- | --- |


### 10.4 Text, char, and arrays

| TXT-001 | Text validity. text is a sequence of Unicode scalar values with a canonical UTF-8 storage representation. Invalid UTF-8 can inhabit byte arrays but not text. |
| --- | --- |


| TXT-002 | No ambiguous indexing. text does not implement the integer index operator. The Core-0 prelude exposes text::byte_len, text::scalar_count, and text::scalar_at(read text, usize) -> Option<char>. text::slice(read text, start: usize, end: usize) -> Option<text> copies the scalars from position start up to but not including end in one allocation. It returns None and requests nothing when start is after end or the text has fewer than end scalars. An empty range within the text gives an empty text. Decision 0061. General variable-length byte collections and UTF-8 conversion APIs are deferred. |
| --- | --- |


| ARR-001 | Fixed arrays. [T; N] stores exactly N values. An index is contextually checked as `usize` with no implicit numeric conversion. Indexing designates the array/place without reading its stored contents, then evaluates the index, performs a bounds check, and yields a Copy value or a nonescaping read/inout projection according to context. Out-of-range indexing panics Bounds. A generic non-panicking get operation is deferred until Core-1 can represent optional access without making references first-class. |
| --- | --- |

| ARR-002 | Compact Copy repetition (source semantics 0.3.4). `[seed; N]` constructs `[T; N]` using existing contextual typing; N is a nonnegative integer literal, normalized as an array-type length and representable in target usize. T must be Copy even at N0/N1. Evaluate seed exactly once, including N0; preserve its ordered effects/failure and independent value semantics. Use one compact construction, checked fully expanded logical accounting for nested and zero-byte values, and preflight before proportional allocation. Keep default limits unchanged. Decision0049 specifies per-engine charge/failure ordering; constants retain existing eligibility and diagnostics. |
| --- | --- |



### 10.5 Matching, panic, and drop

| Rule | Requirement |
| --- | --- |
| MAT-001 | Pattern semantics. Patterns test literals and constructors structurally. In `match take x`, `x` moves as a whole and payload bindings own their values. |
| MAT-002 | Constructor qualification. A bare identifier pattern always introduces a binding. Unit/tuple enum constructors in patterns MUST use a syntactically qualified path containing at least one `::`, such as `Option::Some`. Record patterns are disambiguated by `{`, but enum variants still require their declared qualified path during resolution. |
| MAT-003 | Non-consuming match access lifetime. A non-consuming match creates a read access to the scrutinee for each candidate arm. For the selected arm, that access and every affine payload read binding remain active through the guard and the complete arm body, then end before control leaves the arm. A false guard releases that arm’s accesses before the next arm is tested. Such bindings cannot escape or be stored. |
| MAT-004 | Record patterns. Without `..`, a record pattern MUST name every declared field exactly once. A single `..` MAY appear only after all named fields and explicitly ignores every unlisted field. Source field order is irrelevant; checking and witnesses use declaration order. Unknown fields, duplicate fields or bindings, non-final or duplicate `..`, and omission without `..` are rejected before usefulness. This marker does not introduce ranges, slices, array rest, spread, or record update. |
| MAT-005 | Usefulness and witnesses. Valid arms are analyzed top-to-bottom against only earlier valid unguarded rows. T3021 identifies a wholly covered later arm. Final virtual-wildcard usefulness emits T3020 with exactly one deterministic smallest source-shaped missing witness in declaration order. Primary resolution, pattern typing, poison, or limit failure suppresses dependent T3020/T3021 diagnostics. `never` and zero-variant enums are uninhabited: an empty match is exhaustive and every supplied arm is unreachable. |
| MAT-006 | Bounded pattern analysis. Pattern depth, usefulness specialization steps, simultaneously live matrix cells, witness nodes, and witnesses per match use generated positive Core-0 limits with checked counters charged before consumption. Exhaustion emits T3007 with stable resource facts, clears partially accepted checked state, and MUST NOT select a semantic result from elapsed time or cancellation. |
| PAN-001 | Unwinding. `panic` stops normal evaluation, creates structured `PanicInfo`, and unwinds to the host boundary. Every completed live affine local is dropped exactly once; partially initialized aggregates drop completed fields in reverse initialization order. Host ResourceAbort is separate and makes no unwinding promise. |
| PAN-002 | Explicit abrupt control. The primary interpreter represents panic, return, break, continue, incomplete evaluation, invalid input, and resource abort as explicit machine state. Rust panic and Rust stack unwinding do not implement Core-0 control. Panic unwinds explicit frames and cleanup entries in reverse completion order; `ResourceAbort` does not promise or report that cleanup. |


## 11. Core prelude contracts

The prelude is compiler-known only where representation, access, or primitive operational semantics require it. Public behavior is specified as ordinary nominal types and functions so alternative implementations can be tested.

| Rule | Requirement |
| --- | --- |
| PRE-001 | Prelude authority. Signatures, effects, ownership modes, panic cases, resource-abort cases, constants, and intrinsic names in `spec/prelude.json` are normative. Additional libraries are not implicitly in scope and cannot alter Core-0 operator behavior. |

| Item | Normative contract |
| --- | --- |
| `Option<T>` | `enum Option<T> { Some(T), None }`; Copy iff T is Copy. |
| `Result<T,E>` | `enum Result<T,E> { Ok(T), Err(E) }`; Copy iff T and E are Copy; `?` requires exact E. |
| `AllocError` | `enum AllocError { OutOfMemory, CapacityOverflow }`; explicit fallible allocation returns `Result::Err(AllocError::OutOfMemory)` for a matching host failure and `Result::Err(AllocError::CapacityOverflow)` for checked logical-size overflow before a request. |
| `Box<T>` | Unique affine indirection. `box(take value) -> Box<T> !{alloc}` may ResourceAbort on host exhaustion. `try_box(take value) -> Result<Box<T>,AllocError> !{alloc}` is fallible. `unbox(take value) -> T !{}` takes the content and uses up the box. `unbox(place)` reads the content in place (ACC-006). Cycles are impossible. |
| `text` | Affine immutable Unicode text. Exact functions are `text::clone(read text) -> text !{alloc}`, `text::try_clone(read text) -> Result<text,AllocError> !{alloc}`, `text::concat(read text, read text) -> text !{alloc}`, `text::try_concat(read text, read text) -> Result<text,AllocError> !{alloc}`, `text::slice(read text, usize, usize) -> Option<text> !{alloc}`, `text::byte_len(read text) -> usize !{}`, `text::scalar_count(read text) -> usize !{}`, and `text::scalar_at(read text, usize) -> Option<char> !{}`. Infallible clone/concat/slice may ResourceAbort; `try_` variants preserve ordinary `AllocError`. |
| `assert` | `assert(bool) -> unit !{panic}`; false creates `AssertionFailed`. |
| `panic` | `panic(text) -> never !{panic}`. |
| arithmetic families | Named checked, wrapping, and saturating integer operations; named floating remainder may be added as a library operation without changing `%`. |
| host I/O | Expected failures return `Result` and operations declare `io`. |
| ResourceAbort | Host-level fatal resource event, not source-constructible `PanicInfo`, not catchable, and outside ordinary semantic equivalence. |
| `PanicInfo` | Host-boundary semantic payload identified by exact definition and executable-node subjects with the closed cases in ERR-004. Human messages, spans, backtraces, and provenance are nonsemantic report metadata. |

## Part III — Representation, diagnostics, and agent protocol

## 12. Full-fidelity syntax tree

| FST-001 | Lossless source model. Every source byte belongs to a token, trivia element, skipped-token element, or explicit invalid-byte diagnostic. Concatenating full-fidelity leaves reproduces the original source byte-for-byte. |
| --- | --- |


| FST-002 | Immutability and sharing. Syntax nodes are immutable. Incremental edits create a new root and structurally reuse unchanged subtrees. Implementations MAY use a red/green architecture, but the observable API must preserve immutability, parent/position navigation, and stable reuse information. [R43] |
| --- | --- |


| FST-003 | Recovery. The parser inserts missing-token nodes and groups unexpected tokens into error nodes. Recovery MUST make forward progress, remain deterministic for one declared configuration, obey explicit deterministic operation and node limits, and use grammar-specific synchronization. An external wall-clock deadline aborts without publishing an authoritative recovered tree. Recovery does not promise a globally minimum edit. |
| --- | --- |


| FST-004 | Syntax identity. A syntax node ID is opaque and process-local and identifies one immutable green allocation. Clones and structurally reused subtrees retain it; separately constructed subtrees remain distinct even when structurally equal. An occurrence is located by document version plus path or byte range, because one green subtree may be reused in more than one place. The ID is not serialized, is not a permanent semantic identity, and must never be used alone as a patch precondition. |
| --- | --- |


| FST-005 | Tree element model. Grammar nodes use the generated syntax-kind registry and `error` is the sole non-grammar node kind. Ordered leaves are `token`, `trivia`, `missing`, or `skipped`. Token, trivia, and skipped leaves retain exact UTF-8 text; missing leaves retain an expected token kind and no text. EOF and missing are the only zero-width leaves. Green trees do not store normalized lexical or semantic values. Every node width is the checked sum of its children and ordered leaf text reconstructs its subtree exactly. |
| --- | --- |


| FST-006 | Bounded construction and reuse. A tree builder receives declared maximum text bytes, elements, and open-node depth no greater than the preceding lexer limits, uses checked arithmetic, and returns no partial root after malformed events or an exceeded limit. Structural replacement creates a new root by rebuilding only the ancestor path; the old root remains valid and every unaffected child retains the same green allocation. Stage-0 performs no automatic content interning; add it only after representative memory evidence and without changing occurrence or identity semantics. |
| --- | --- |


## 13. Typed semantic graph

The typed semantic graph (TSG) is the canonical AI/compiler view. It resolves symbols, materializes inferred types, effects, ownership transitions, access modes, desugaring, contracts, and source mappings. It is not required to preserve trivia.

| Identity field | Meaning and stability |
| --- | --- |
| document_version | Monotonically increasing workspace version. Every analysis result and patch names its version. |
| symbol_id | Deterministic identity for a declaration within package ID, module path, declaration kind, normalized name, and generic arity. Rename or move changes it; migration tools may emit an alias map. |
| node_id | Opaque session identity for a semantic node, preserved when the backing syntax subtree and resolution context are reused. |
| content_hash | Deterministic hash of the node kind, resolved symbols, explicit and inferred semantic properties, and ordered child hashes. Trivia and source coordinates are excluded. |
| source_span | Zero-based, half-open source-byte offsets plus derived zero-based line/Unicode-scalar columns. Byte offsets are authoritative; human-facing positions are displayed one-based. |


| TSG-001 | Materialized semantics. A dependency-free typed arena with checked indexes is the production boundary. Every expression node records its canonical type, closed effects, value category, access transition, ordered children, and provenance. Every name reference records symbol_id. Every implicit operation—copy, move, drop, replacement drop, checked arithmetic or indexing, Option/Result propagation, contract check, and allocation boundary—is represented explicitly. |
| --- | --- |


| TSG-002 | Error-tolerant semantics. Analysis may produce typed error and hole nodes with partial constraints and `complete = false`. A build graph contains only the closed executable kind set and `complete = true`. An incomplete or limit-exhausted analysis cannot convert to a build graph or publish a build digest, interface fingerprint, executable artifact, or applying transaction. |
| --- | --- |


| TSG-003 | Versioned desugaring. Desugaring rules carry a language edition and schema version. Tools may request surface, elaborated, executable-elaborated, or Core-SSA views and MUST state the requested level. The v1 surface/elaborated arena remains inspection-readable but is not direct interpreter input. Only a complete validated `anvl-tsg-exec/0.3` projection is executable. Core-SSA remains reserved and rejected until M1D. |
| --- | --- |


| TSG-004 | Content hashes and exact subjects. `content_hash` follows HASH-001 over kind, resolved symbols, explicit/inferred properties, and ordered child hashes. Exact declaration subjects additionally bind exact TSG-005 symbol identity, declaration kind, canonical checked signature/body facts, and dependency subjects. Recursive definitions use dependency-first strongly connected components whose members are sorted by symbol_id, whose internal references use checked local ordinals, and whose external references use exact descriptors. Rename or move creates a new exact subject; separately validated successor evidence may record lineage but never equality, compatibility, or authority. Session IDs, source coordinates, provenance, trivia, diagnostics, and document version are excluded. |
| --- | --- |


| TSG-005 | Symbol identifiers. symbol_id is `s:sha256:` followed by lowercase hexadecimal SHA-256 of the UTF-8 fields package_id, canonical module_path, declaration_kind, NFC-normalized_name, and decimal generic_arity, in that order, joined by exactly four U+0000 bytes with no leading or trailing separator. declaration_kind is exactly `struct`, `enum`, `type`, `const`, or `fn`; generic_arity is canonical unsigned ASCII decimal with no leading zero except `0`. A rename, move, kind change, package change, or arity change creates a new symbol_id. An import alias or public re-export retains the target declaration's identifier. |
| TSG-006 | Closed executable projection. `anvl-tsg-exec/0.3` preserves the accepted type, closed effects, value category, access transition, exact subject, and provenance facts while replacing generic executable payloads with one closed kind-specific `SemanticOp`. Every operand has a named role and every node, definition, parameter, binder, field, variant, arm, and contract reference uses a checked index, exact subject, or declaration ordinal. Parameter and lexical binder identities derive from the owning exact definition subject and structural scope/binder ordinals, never spelling, byte coordinates, map order, allocation identity, or process identity. Match arms and contract clauses remain in normative source order. |
| --- | --- |



### 13.1 Representation correspondence and reversibility

| Transition | Required relation |
| --- | --- |
| Source bytes <-> full-fidelity syntax | Byte-lossless and reversible, including trivia, skipped tokens, and invalid-byte records |
| Full-fidelity syntax -> typed semantic graph | Deterministic versioned elaboration; semantics-preserving, not generally reversible without retaining the syntax tree |
| Typed semantic graph -> Core SSA | Verified lowering/refinement with source and semantic provenance |
| Core SSA -> optimized Core SSA | Behavior-preserving transformation under declared assumptions |
| Optimized SSA -> target code | Validated compilation; source reconstruction is not promised |

| Rule | Requirement |
| --- | --- |
| VIEW-001 | Honest representation claims. Only transitions explicitly designated reversible may be called lossless. Other transitions are described by elaboration, refinement, equivalence, or provenance relations. |
| VIEW-002 | Provenance retention. Every semantic/lowering stage MUST retain sufficient stable provenance to explain types, effects, ownership, diagnostics, optimizations, and debug locations, without claiming exact source reconstruction after information-losing transforms. TSG provenance is a caller-bounded deduplicated arena of source origins (document identity/version and authoritative byte span) and derived origins (exact rule, generated operation, and ordered unique input origins); provenance is excluded from semantic identity. |


## 14. Canonical serialization

| Rule | Requirement |
| --- | --- |
| SER-001 | Debug format. JSON is the readable representation and uses JSON Schema Draft 2020-12. Presentation-only diagnostic extensions may be ignored only after capability negotiation. |
| SER-002 | Compact format. Deterministic CBOR is the compact transport/cache representation. Definite lengths, preferred integer encodings, deterministic map ordering, normalized text, and schema-version tags are mandatory. |
| SER-003 | No semantic null. External envelopes may use format-level null where required, but language values encode explicit `Option` variants; omitted optional protocol fields are preferred. |
| SER-004 | Fail closed for authority. Semantic nodes, patches, target/capability records, executable manifests, and package metadata reject unknown semantic fields and unknown enum values unless the negotiated schema explicitly defines them. |

`SER-002` is scheduled for M4+ at the earliest concrete compiler-cache or
package-transport consumer. JSON plus exact schemas remains the M1 interchange;
no M1 artifact claims deterministic CBOR support.

SEMANTIC NODE - READABLE FORM

```text
{
  "schema": "anvl-semantic-node/0.3.1",
  "edition": "core0-2026",
  "semantic_schema": "0.3.1",
  "rule_set_hash": "sha256:cf7f3655bd7fe083561f17516a2e319c81d0455d15549da698b045e56b0ead27",
  "semantic_config_hash": "sha256:4b9a6a621850387773cd58d1c5d9a495b8ead1f56e2598b1f85b5325478358ba",
  "node_id": "n:7f3a",
  "kind": "field_access",
  "content_hash": "sha256:2222222222222222222222222222222222222222222222222222222222222222",
  "type": {"kind": "primitive", "name": "text"},
  "effects": [],
  "access": "read",
  "properties": {"field_symbol": "s:sha256:3333333333333333333333333333333333333333333333333333333333333333"},
  "children": []
}
```

## 15. Typed Core SSA

Core SSA is the first lowering target and the comparison point for interpreters and backends. Physical registers, ABI details, target intrinsics, and source-level unsafe operations do not appear in Core-0 source.

| SSA-001 | Structure. A function contains typed basic blocks. Blocks have typed parameters. Instructions produce typed SSA values. Terminators are return, jump, branch, switch, or panic. |
| --- | --- |


| SSA-002 | Explicit operations. Copies, moves, drops, checked integer operations, bounds checks, allocations, host effects, contract checks, and panic edges are explicit operations. Effectful operations retain source node IDs. |
| --- | --- |


| SSA-003 | Verification. The SSA verifier checks dominance, unique definitions, operand/result types, block-argument arity, ownership state, drop completeness, effect declarations, and terminator completeness before interpretation or code generation. |
| --- | --- |


| SSA-004 | Lowering correctness gate. For each conformance program, source interpretation and SSA interpretation must produce the same value or PanicInfo and the same ordered host-effect trace. Optimization begins only after this equivalence gate passes. |
| --- | --- |


ILLUSTRATIVE CORE SSA

```text
func @checked_add(%a: i32, %b: i32) -> i32 !{panic} {
entry:
    %sum, %overflow = iadd.checked %a, %b
    branch %overflow, overflow(), done(%sum)
overflow:
    panic Overflow

done(%value: i32):
    return %value
}
```

## 16. Diagnostics

The human message and machine record are two renderings of one diagnostic object. Rust’s structured JSON diagnostics are a useful precedent, but Core-0 additionally requires causal facts, semantic impact, and structural repairs. [R7]

### 16.1 Required diagnostic fields

| Field | Requirement |
| --- | --- |
| schema / id / code | Versioned record schema, unique emission ID, stable error code. |
| severity / phase / category | Deterministic machine enums. |
| primary | Semantic node ID and authoritative UTF-8 byte span. |
| related | Declarations, moves, accesses, or effect origins that materially explain the failure. |
| facts | Typed key/value facts such as expected_type, actual_type, access_mode, effect_set, uncovered_variants. |
| causal_chain | Deterministic compiler-known causal path from originating constraint to rejected operation, produced within a declared search budget. The record states whether the explanation is complete or budget-limited. |
| repairs | Ranked repairs with applicability and semantic-impact classifications. |
| suppresses | IDs of cascade diagnostics intentionally omitted. |


### 16.2 Repair classifications

| Dimension | Values |
| --- | --- |
| Applicability | machine_safe; requires_choice; unsafe; none. |
| Semantic impact | preserving; interface_change; behavior_change; authority_change. |
| Validation | parse; analyze; no_new_effects; public_api_unchanged; named test set. |


### 16.3 Example

HUMAN DIAGNOSTIC

```text
error T3010: optional value requires handling
  --> people.ans:8:10

8 |     user.manager.name
  |          ^^^^^^^
  |          has type Option<User>; field access requires User

Cause:
  User.manager was declared as Option<User> at people.ans:2:5.

Valid repairs:
  1. Match Some and None. [behavior choice required]
  2. Change this function to return Option<text>. [interface change]
  3. Use a requires contract only when the caller can establish presence. [panic authority]

Not offered:
  force unwrap; Core-0 has no such operation.
```

MACHINE DIAGNOSTIC

```text
{
  "schema": "anvl-diagnostic/0.3.1",
  "id": "d:9412",
  "code": "T3010",
  "severity": "error",
  "phase": "type",
  "category": "optional_value_requires_handling",
  "message": "field access requires User but receiver has Option<User>",
  "primary": {"node_id": "n:38a1", "span": {"document": "people.ans", "byte_start": 141, "byte_end": 153}},
  "facts": [
    {"kind": "actual_type", "value": "Option<User>"},
    {"kind": "required_type", "value": "User"}
  ],
  "repairs": [
    {"id": "r:match", "title": "Handle Some and None", "applicability": "requires_choice", "semantic_impact": "behavior_change"}
  ]
}
```

### 16.4 Cascade control

| DIA-001 | Origin-first ordering. Diagnostics are ordered by causal dependency, then source position, then stable code. An unresolved declaration type suppresses downstream field/operator errors whose only cause is that unresolved type. |
| --- | --- |


| DIA-002 | Minimal constraint set. For type, access, and effect errors, the machine record SHOULD include the smallest known set of constraints that is already inconsistent. The renderer may provide broader context separately. |
| --- | --- |


| DIA-003 | No invented intent. A machine-safe repair may change syntax but must preserve inferred behavior and public typing. Any repair that selects a fallback value, changes a return type, adds panic/unsafe authority, or removes a branch requires an explicit choice. |
| --- | --- |



| Rule | Requirement |
| --- | --- |
| DIA-004 | Bounded explanation search. Minimal constraint sets, causal paths, and ranked repair searches MUST obey declared limits and report `complete`, `approximate`, or `budget_limited`. A result MUST NOT claim global minimality unless the implementation can certify it. |

## 17. AI agent protocol

The protocol is a self-describing, transport-neutral compiler-service kernel with an LSP 3.18 standard-input/standard-output facade. Every initialization pins protocol version 0.4.1, Core-0 source semantics 0.3.4, specification-graph hash, rule-set hash, supported schema versions, authority policy, position encoding, and dimensional limits. The generated `spec/protocol-methods.json` registry fixes method identity and version, purpose, availability, exact request and result schema references, document-version behavior, authority class, semantic-transaction role, and transport mapping. M1E-002 supplies local in-memory document synchronization and read-only parse, analyze, and cost queries. Decision 0034 and M1E-003 add bounded slice, explanation, typed-hole completion, and verified propose/validate/approval-check/apply/replay stages without granting the service authority to authenticate or mint owner approval. [R22]

| PRO-001 | Protocol conformance. A Core-0 agent server MUST expose exact fail-closed request and result schemas consistent with `schemas/protocol-methods.schema.json`, negotiate protocol version 0.4.1 and Core-0 source semantics 0.3.4 plus exact authority context through LSP `initialize` with ANVL initialization options, reject unknown fields, unsupported versions or schemas, malformed framing, stale document versions, and context mismatches, and return typed JSON-RPC errors rather than guessing client intent. Session or transport metadata is never semantic or application authority. |
| --- | --- |


| Method | Purpose |
| --- | --- |
| anvl/initialize | Kernel operation mapped to LSP `initialize`; negotiate schema versions, authority hashes, position encoding, supported views, limits, and security policy. |
| anvl/document/open / change | Kernel operations mapped to LSP `textDocument/didOpen` and `textDocument/didChange`; synchronize a versioned in-memory snapshot. Stale or malformed changes quarantine the document until an exact full-text resynchronization. |
| anvl/parse | Return full-fidelity syntax or a requested subtree, including recovery nodes. |
| anvl/analyze | Return diagnostics and typed semantic nodes for a document or scope. |
| anvl/slice | Return a deterministic sufficient semantic slice under declared limits: symbol dependencies, effects, ownership path, callers, or change impact. |
| anvl/explain | Resolve an exact rule, obligation, diagnostic, or semantic subject to generated authority and checked snapshot facts without inventing causes. |
| anvl/hole/complete | Return expected type constraints and a bounded canonical, unranked set of individually compiler-checked in-scope constructions for one exact typed hole. |
| anvl/patch/propose | Construct an immutable proposal bound to an exact base snapshot and exact semantic or sealed-hole anchors. |
| anvl/patch/validate | Apply a structural patch to an isolated version, analyze it, and report semantic/API/effect/test impact. |
| anvl/patch/approval/check | Check an externally issued approval and capability grant against current authenticated host authority without minting authority. |
| anvl/patch/apply | Commit a previously validated patch only when version and hash preconditions still hold. |
| anvl/patch/replay | Recompute and verify the content-linked transaction stages from ordinary records and exact source without mutating live state. |
| anvl/cost | Return source/semantic token counts, changed-node count, estimated compile work, and selected runtime cost explanations. |



| Rule | Requirement |
| --- | --- |
| PRO-002 | Bounded sufficient slices. `anvl/slice` returns a deterministic sufficient slice under explicit node, byte, operation, and response budgets, not a theoretically smallest slice. Responses carry an exact `complete`, `approximate`, or `budget_limited` status, included roots, explicit omissions, and `minimality: not_claimed`. `complete_only` rejects any omitted dependency. Final patch validation always uses complete compiler state. |

### 17.1 Partial programs and typed holes

| AGT-001 | Analysis-only holes. ?name is a typed hole only in analysis mode. It accepts an expected type, records type/effect/access obligations, and emits A7001 with severity incomplete. Build mode treats every hole as an error. |
| --- | --- |


| AGT-002 | Sealed partial analysis. An implementation MAY transform a partial token prefix into a temporary recovered tree for analysis, provided the transformation cannot cause a potentially completable prefix to be rejected solely because of inserted recovery syntax. The specific sealing algorithm is non-normative in v0.3.1 and should be evaluated against recent generative-compilation research. [R42] |
| --- | --- |


| AGT-003 | Type-constrained completion hook. The analyzer exposes valid next syntactic categories and inhabitable expected types at a cursor or hole. Protocol 0.4.1 `anvl/hole/complete` method version 2 returns a deterministic `valid_next_syntactic_categories` frontier, the exact expected type, and individually build-checked candidates; its current sealed-hole frontier is exactly `expression`. It does not require white-box model access; clients may use the information for constrained decoding or iterative repair. [R41] |
| --- | --- |

`AGT-002` is an optional, non-milestone-blocking capability. Its non-normative
sealing algorithm may be experimented with later against a frozen editor/agent
corpus; implementations need not provide it to conform to a current milestone.


### 17.2 Structural patches

| PAT-001 | Preconditions. Every operation names an exact document version, generation, content hash, byte length, target node identity and kind, node-content hash, UTF-8 byte range, and original-byte hash. Semantic anchors additionally match compiler provenance; syntax anchors are limited to exact sealed typed-hole nodes. A stale, ambiguous, recovered, incomplete, out-of-range, or mismatched anchor rejects before candidate construction and never falls back to text search. |
| --- | --- |


| PAT-002 | Atomicity. All non-overlapping operations in one proposal first construct and completely validate one isolated candidate. The M1E-003 bootstrap applies only to one open in-memory document and performs exactly one version-and-generation transition after every precondition, response bound, validation receipt, and external approval check succeeds; any failure preserves the exact pre-state. Broader workspace transactions and rename are deferred until separately specified. |
| --- | --- |


| PAT-003 | Security. The deterministic service derives capability requirements from the checked candidate and compares them exactly with the proposal. Application requires a separately configured trusted host and an externally issued grant whose issuer, approver, subject, audience, resource, actions, scope, policy, generation interval, lineage, attenuation, and revocation epoch all match current authority. The proposer cannot self-authorize, unknown mappings fail closed, and the default command-line service has no application authority. Core-0 patches cannot introduce deferred features. |
| --- | --- |


### 17.3 Token-efficiency metric

The project’s primary AI metric is total model tokens per correct, verified change, not characters per source line. The measurement includes retrieved context, generated patches, diagnostic responses, repair attempts, and repeated files. Results must also report correctness, effect/API changes, compile time, and human-review findings.

| Benchmark dimension | Minimum report |
| --- | --- |
| Task | Synthesis, repair, refactor, API migration, performance change, or proof/contract task. |
| Representations | Human source, compact semantic slice, and at least one established-language baseline. |
| Outcome | Parse/type success, conformance tests, task tests, unintended behavior/effect/API changes. |
| Efficiency | Input tokens, output tokens, round trips, diagnostics, changed semantic nodes, wall-clock compile/analysis time. |
| Review | Whether a human reviewer correctly understands and accepts the resulting change. |

### 17.4 Bootstrap protocol boundary

Decisions 0033 and 0034 plus M1E-002/M1E-003 define the executable fail-closed
bootstrap. `spec/protocol-methods.json` and its referenced schemas are the
transport-neutral contract; LSP 3.18 lifecycle and document notifications are
the first facade. Fourteen methods cover exact in-memory snapshots, bounded
queries, server-constructed proposals, complete isolated validation, external
approval checking, one-document atomic application, and read-only replay.
Version-1 transaction records remain readable historical data but are never
applicable; live change stages use separately versioned records with identities
computed by the Decision 0034 length-prefixed SHA-256 transcript.

The bootstrap intentionally stops at one open in-memory document. The service
does not read or write the workspace, authenticate a person, mint approval,
execute programs, access the network, start processes, or emit telemetry. Its
ordinary `serve` entry point therefore cannot apply a transaction; an embedding
host must explicitly provide exact owner, issuer, audience, policy, lineage, and
revocation authority. Typed-hole analysis may begin from one exact sealed hole,
but only an individually checked candidate that removes the targeted
incompleteness and passes the complete build may validate or apply. Other
recovered or incomplete syntax cannot build, run, validate, apply, satisfy an
obligation, or grant authority. Multi-document workspace operations, MCP,
remote transport, external effects, durable storage, and production-stability or
superiority claims remain outside M1E-003 and require separately measured work.

### 17.5 Causal agent benchmark boundary

Decision 0035 fixes M1E-004 as a paired, correctness-first ANVL-internal
experiment rather than a demonstration. The confirmatory comparison runs the
source-only `C0` workflow and full verified semantic `C2` workflow across 100
frozen tasks; compact semantic reads `C1` and bounded raw semantic context `C3`
run on a frozen 20-task ablation subset. Hidden deterministic correctness and
security oracles decide secure success. A language model, participant
self-report, or owner approval cannot decide correctness.

Every scored participant must be fresh and isolated from task generation,
gold, hidden tests, sibling transcripts, ambient repository state, the network,
and approval-minting authority. Conditions share task, policy, ordinary
compiler/test access, model identity, limits, and stopping rules; only the
declared semantic treatment differs. Results report paired fixed-corpus effects,
resource use, failures, abstention, authority violations, and limitations. They
do not imply human-, model-, language-, market-, or industry-population benefit.
The source-first baseline remains preferred if the treatment does not improve
the preregistered outcome without worsening security or authority failures.
Cross-language positioning remains a separate, later `COMP0` gate.


## Part IV — Reference implementation and conformance

## 18. Reference implementation architecture

The first implementation should be a safe, testable compiler service rather than a native optimizing compiler. The recommended host language is Rust for the production prototype, with small generated or declarative specification assets. A second lightweight semantics model may be written independently for differential testing.

IMPLEMENTATION PIPELINE

```text
Source bytes
  -> lossless lexer
  -> full-fidelity incremental parser
  -> module/name resolution
  -> bidirectional type checker
  -> ownership/access checker
  -> effect and contract checker
  -> typed semantic graph
       -> reference interpreter
       -> Core SSA builder and verifier
       -> diagnostic/agent service
       -> later: WebAssembly or LLVM/MLIR backend
```

### 18.1 Repository layout

RECOMMENDED REPOSITORY

```text
/spec
  /spec-graph.json
  /grammar/core0.ebnf
  /spec/lexical.json
  /spec/operators.json
  /spec/const-eval.json
  /spec/resource-model.json
  /spec/prelude.json
  /spec/rules.json
  /spec/rule-obligations.json
  /schemas/*.json
  /semantics/
/compiler
  /syntax
  /resolve
  /types
  /ownership
  /effects
  /semantic_graph
  /diagnostics
/interpreter
/ir
  /core_ssa
/protocol
/tests
  /conformance
  /fuzz
  /agent
/tools
  formatter  migrator  specgen  testgen
```


### 18.2 Authority, generation, and independent semantics

| Rule | Requirement |
| --- | --- |
| IMP-001 | Specification generation. The build MUST derive or verify keyword/operator tables, grammar metadata, node kinds, diagnostics, schemas, obligations, human rule tables, and conformance metadata from the pinned specification graph. Generated outputs are reproducible and graph-hash checked. |
| IMP-002 | Interpreter independence. The primary reference interpreter executes typed semantic nodes directly and must not reuse optimizing code generation. |
| IMP-003 | No optimizer before verifier. The SSA verifier and SSA interpreter must pass semantic conformance before any optimization is enabled by default. |
| IMP-004 | Second oracle. Before M2 output may claim Core-0 conformance, an independently implemented executable model or mechanized semantics must agree with the primary interpreter on the supported conformance corpus. Shared parser/front-end data may be consumed, but execution rules and result computation may not share the primary interpreter implementation. |
| IMP-005 | Direct explicit reference machine. The primary interpreter validates `anvl-tsg-exec/0.3` and then executes its closed kind-specific semantic operations directly with an iterative safe-Rust machine, explicit continuations, call frames, environments, places, cleanup, transcript cursors, and checked limits. V1 generic semantic nodes are inspection input only. Unknown executable versions, operations, fields, roles, indexes, or exact identities reject before execution; no second bytecode, Rust recursion for language control, or future SSA implementation is the primary oracle. |
| ORACLE-001 | Correlated agreement is insufficient. Source, SSA, and backend implementations that share one erroneous semantic helper do not count as independent evidence. Oracle provenance, implementation language/tool, assumptions, and overlap are recorded. |
| FORMAL-001 | Formalization gate. Stable unsafe code, raw FFI, atomics, or concurrent shared mutation cannot be admitted until the relevant Core statics/dynamics, provenance/alias model, and data-race obligations have a mechanized or equivalently rigorous model with executable cross-checks. |

M1C-002 implements the Decision 0028 boundary in dependency-free safe Rust.
The production evidence comprises 29 focused tests, eight frozen runtime
scenarios, reviewed counterfactual mutations, fail-closed graph/value/result
schemas, explicit 32/64-bit target capacity checks, a separately written
PowerShell semantic check, dimensional measurements, and matching Windows plus
locked/offline Ubuntu/WSL observations. This establishes the clarity-first
primary oracle only; it does not publish an M1E wire protocol, live-host
adapter, SSA, ABI, package, cache, sandbox, total host-OOM guarantee, or
performance-superiority claim.

M1C-003 implements the Decision 0029 bounded vertical in dependency-minimal
safe Rust. Four immutable compiler-private stages bind proposal, complete
validation, independent scoped approval, create-only application, and replay
over four repair, four refactor, and four typed-hole tasks. Text and semantic
modes produce matching results on Windows and locked/offline Ubuntu/WSL; an
independent lifecycle model, reviewed mutations, strict record decoding, and
failure cases exercise stale state, substitution, authority, limits, conflicts,
and rollback. The bounded owner review found source sufficient for these tiny
tasks and selected a compact source-first review summary while retaining exact
semantic graph bytes as optional hashed machine evidence. This does not publish
an M1E schema, authenticate actors, cover live package/build/deploy authority,
or establish population usability, productivity, performance, or superiority.

Decisions 0030 and 0031 plus M1D-001/M1D-002 implement a closed
compiler-private `anvl-core-ssa/0.2` over typed block arguments, sealed-block
construction, and an ordered fail-closed verifier. Production uses Cooper
reverse-postorder dominance with an independently implemented iterative-set
conformance oracle; explicit ownership, access, effect, checked-outcome,
cleanup, resource, parameter-mode, contract, call-state, target, runtime-nominal,
and committed entry-`inout` operations; dense checked local ordinals; exact TSG
semantic subjects; separate report provenance; and caller-supplied dimensional
limits charged before growth. A separate direct iterative dependency-free
safe-Rust SSA machine shares immutable observation data but no executable
semantic/control helpers with the primary interpreter. Twenty-one focused
execution tests, 33 verifier tests, one interpreter unit test, all 40 frozen
cases and 24 linked mutations, 22 feature pairs, 27/27 generated agreements,
metamorphics, deterministic reduction, bounded measurements, and matching
canonical Windows plus locked/offline Ubuntu/WSL artifacts complete both M1D
production gates. Invalid and incomplete executions remain explicit and never
count as semantic agreement. These decisions do not publish a stable wire
format or ABI and do not authorize an optimizer, backend, poison/undefined
values, independent M1F semantics, or performance-superiority claim. M1E-001 is
next.


## 19. Conformance model

| Rule | Requirement |
| --- | --- |
| TST-001 | Rule obligations. Every normative rule has one or more machine-readable conformance obligations classified as acceptance, rejection/diagnostic, execution, schema, protocol, property, security/policy, review, or formal proof. M1 completion requires every applicable obligation to be implemented. |
| TST-002 | Negative programs are normative. Accepting a required-rejection program is non-conforming even if execution appears safe. Stable diagnostic code and primary cause are conformance data; exact English prose is not. |
| TST-003 | Differential execution. Executable tests run through the primary source interpreter and Core SSA interpreter. The independent oracle and later backends join the comparison at their milestone gates. Results compare value/PanicInfo, host-effect trace, `inout` outputs, and explicit fallible-allocation responses. |
| TST-004 | Fuzzing quality. Parser and semantic fuzzing must report grammar/rule coverage, feature combinations, ownership/access state transitions, diagnostic origins, unique internal paths, mutation score where practical, and minimized regressions. Raw case count alone is not an exit criterion. |
| TST-005 | Metamorphic properties. Required staged properties include formatter idempotence and parse-print-parse syntax equivalence at M1A; typed semantic and execution equivalence join once their authoritative oracles exist. Later applicable properties include alpha-renaming, dead pure-let insertion, source/SSA agreement, optimization-level agreement, and baseline/specialized target agreement. A milestone MUST NOT claim an equivalence whose observations are not yet implemented. |
| TST-006 | Feature-sensitive and semantic-path coverage. Test generation SHOULD target intended semantic rules and rare feature interactions, not merely syntactic variety. Coverage reports identify untested rule branches and optimizer/backend assumptions. [R101] [R102] |

### 19.1 Seed conformance matrix

The v0.3.1 kit expands the seed corpus for operator semantics, constants, pattern qualification, match-access lifetime, resource behavior, bounded slices, and authority hashes. It remains a seed corpus rather than a completed implementation conformance suite.

| Test family | Representative expectation |
| --- | --- |
| Existing Core-0 acceptance/rejection | Option/Result, exhaustive match, ownership, effects, contracts, truthiness, overflow, evaluation order, typed holes |
| Operators | Short-circuit behavior; structural equality; reject boolean bitwise, float remainder, and unsupported equality |
| Constants | Accept finite const-safe expressions; reject effectful/affine constant, cycle, and checked evaluation failure |
| Patterns/access | Qualified enum constructors; bare names remain bindings; read access remains active through guard/body |
| Resources | `try_box` produces observable `AllocError`; infallible allocation carries `alloc` but not `panic` |
| Protocol/authority | Slice completeness fields; graph/rule/config hash pinning; stale authority patch rejection |

### 19.2 Required suites before M1/M1F exit

| Suite | Exit requirement |
| --- | --- |
| Specification authority | All normative assets hash into one graph; all generated renderings reproduce; no orphan rule, registry entry, diagnostic, schema, or obligation |
| Lexer/parser | All grammar productions and recovery synchronization classes covered; malformed/incomplete inputs respect budgets and always progress; semantic coverage is reported in addition to case count |
| Name/type/operators/constants | Every rule and diagnostic covered; operator matrix complete; constant cycles and failure paths covered; generated expressions compared with an independent checker/model |
| Ownership/access | Move-state paths, read/inout overlap matrix, match-access lifetime, panic/drop paths, and no accepted escape/use-after-take cases |
| Effects/contracts/resources | Primitive effect table, short-circuit effects, contracts, infallible/fallible allocation distinction, and assurance-policy checks |
| Interpreter/SSA | Randomized well-typed programs agree; explicit resource assumptions recorded; optimization disabled until verifier gate |
| Independent oracle | M1F oracle or mechanization agrees on the claimed subset and documents non-independent components |
| Schemas/protocol | Authority schemas fail closed; diagnostic extensions negotiate; bounded slices report completeness; patch conflicts and stale graph hashes reject atomically |
| Agent benchmark | At least 100 sealed repair/refactor tasks compare source-only and semantic-slice workflows; no superiority claim before correctness and review results |


## 20. Safety and trust boundaries

| Boundary | Core-0 policy |
| --- | --- |
| Safe source | No null ordinary values, safe undefined behavior, uninitialized read, use-after-take, double drop, escaping access, overlapping `inout`, unchecked default integer overflow, undeclared effect, or non-exhaustive closed match |
| Specification graph | Trusted release root; generated and independently checked; graph/hash mismatch invalidates the build |
| Primary compiler/interpreter | Trusted for enforcement until mechanization; internal verifiers, fuzzing, and reproducible inputs reduce but do not eliminate risk |
| Independent oracle | Separately implemented/mechanized semantic evidence required before backend conformance claims |
| Host I/O | Outside the Core proof boundary; returns `Result` for expected failure and cannot forge invalid Core values |
| Host resources | Infallible-allocation exhaustion may ResourceAbort outside ordinary semantics; fallible allocation is explicit and testable |
| Serialization | Authority-bearing decoders fail closed and enforce version, limits, graph hash, and invariants before constructing executable data |
| Agent | Untrusted proposer with bounded capabilities; patches are authority-pinned, preconditioned, validated, and auditable |
| Future unsafe/FFI/concurrency | Absent from Core-0; strict provenance, aliasing, memory-model, and formalization gates apply before admission |


## 21. Implementation plan and readiness gates

| Milestone | Deliverables | Gate |
| --- | --- | --- |
| M0 - Spec harness | Specification graph, generated tables, rule/obligation registry, schemas, deterministic validator | Every normative asset and rendering hashes/reproduces; no orphan obligations |
| M1A - Syntax | Lexer, reuse-aware incremental full-fidelity parser, formatter, bounded recovery, source locations | Grammar/syntax coverage, clean/incremental and parse/format/parse equivalence, idempotence, reuse, deterministic limits, and progress under adversarial input |
| M1B - Static core | Modules, types, operator matrix, constants, exhaustiveness, ownership/access, effects/contracts/resources | All positive/negative rule obligations and stable diagnostics |
| M1C - Execution | TSG, primary interpreter, PanicInfo, ResourceAbort boundary, effect trace | Runtime conformance passes under declared resource assumptions |
| M1D - Core SSA | Builder, verifier, SSA interpreter | Differential equality with primary interpreter |
| M1E - Agent service | LSP/JSON-RPC, semantic slices, holes, structural patches, completeness records | Agent benchmark and conflict/security/authority-hash tests |
| M1F - Independent semantics | Second executable semantic model or mechanized Core subset | Agreement on claimed corpus; overlap/assumptions dossier accepted |
| M2 - First portable backend | WebAssembly or LLVM/MLIR lowering, debug/provenance metadata | M1F complete; backend differential, translation-validation, and miscompilation-fuzz gates |

### 21.1 Core-0 completion checklist

- [ ] The specification graph, DOCX, Markdown, grammar, registries, schemas, and conformance obligations reproduce from declared inputs.
- [ ] Normative grammar and precedence are implemented without implementation-specific syntax.
- [ ] Every operator and constant construct has complete static and dynamic behavior and linked obligations.
- [ ] No compiler crash or unbounded analysis on the adversarial corpus; internal errors serialize as I9001 with reproduction metadata.
- [ ] Every accepted program has complete types, effects, ownership state, authority version, and no build-mode holes.
- [ ] Primary source interpretation and SSA interpretation agree on every conformance and generated well-typed program.
- [ ] The independent oracle or mechanized model agrees before M2 conformance.
- [ ] Diagnostic and patch schemas validate; stale versions, graph hashes, or preconditions reject atomically.
- [ ] Performance, memory, semantic coverage, and target evidence are attached where affected.
- [ ] An independent reviewer can implement a subsystem without oral design decisions.

## Part V — Deferred design and governance

## 22. Core-1 research agenda

| Area | Admission evidence required |
| --- | --- |
| Traits/generic constraints | Coherence, solver termination/resource bounds, diagnostics, incremental behavior, compile-time benchmarks, and interaction with effect sets. |
| First-class references | Strict provenance and alias model, validity/lifetime rules, safe/unsafe boundary, diagnostics, FFI mapping, interpreter semantics, and mechanized obligations. A bare integer address is not a dereferenceable pointer. |
| Managed graphs | Explicit GC/shared storage types, cycle behavior, pause/cost model, interoperation with affine values, and no semantic weakening of read/inout. |
| User effects/handlers | Operational semantics, effect polymorphism, handler safety, stack/resource unwinding, debugging, and agent explanation quality. |
| Structured concurrency and actors | A cross-architecture data-race/atomic memory model, task-tree lifetime, cancellation/drop behavior, supervision/restart identity, mailbox bounds, fairness claims, deterministic testing, effect integration, and formal soundness evidence. |
| Unsafe/FFI | Strict-provenance pointer types, explicit exposed-provenance escape hatch, capabilities, validity/alignment/alias/lifetime/thread/unwind obligations, safe-wrapper contracts, audit reports, and profile restrictions. |
| Low-level source form | Typed SSA source mapping, target-independent semantics, verified lowering, target-specialization fallback, and cost transparency. |
| Macros/metaprogramming | Typed syntax rather than text substitution, hygiene, deterministic expansion, resource limits, provenance, and agent-safe diagnostics. |
| Package system | Reproducibility, signatures/provenance, dependency policy, capability manifests, vulnerability/malicious-package handling, and offline builds. |
| Custom AI tokenizer | Representative corpus, reversible encoding, cross-model evaluation, total-task token savings, correctness and repair-rate evidence. |


| COMPAT-001 | Source, semantic, effect, capability, layout, ABI, package, and assurance compatibility are classified separately for every change. |
| --- | --- |

## 23. Proposal and change process

| GOV-001 | No silent semantic drift. Any change to accepted/rejected programs, inferred types/effects/access, dynamic behavior, diagnostic code, schema, or canonical encoding requires a versioned proposal and conformance patch. |
| --- | --- |


| GOV-002 | Proposal evidence. A feature proposal includes motivation, alternatives, formal/static/dynamic rules, examples, diagnostics, agent representation, performance/cost model, security analysis, migration, implementation prototype, and tests. |
| --- | --- |


| GOV-003 | Constitutional threshold. Changes that weaken a safe-code guarantee require a constitution amendment, explicit affected-program analysis, and a higher review threshold than ordinary features. |
| --- | --- |


| GOV-004 | Editioning. Breaking source-language changes occur only through editions with a mechanical migrator when feasible. Semantic graph and protocol schemas version independently and negotiate capabilities. |
| --- | --- |


### 23.1 Honest status labels

| Label | Meaning |
| --- | --- |
| Normative | Required for conforming Core-0 implementations. |
| Implementation candidate | Precise enough to implement, but not yet validated by multiple implementations and a mature test corpus. |
| Provisional | Preferred direction with unresolved semantics or insufficient evidence. |
| Experimental | Implemented behind a flag; excluded from stable source and compatibility promises. |
| Research note | Evidence or hypothesis; never an implicit feature commitment. |



## Appendix A - Normative EBNF

The companion `grammar/core0.ebnf` is normative. Lexical terminals are resolved by Section 3 and `spec/lexical.json`.

```text
(* ANVL Core-0 normative grammar, version 0.3.4, 2026-12-25. *)
source-file      = [module-decl], {use-decl}, {item}, EOF ;
module-decl      = "module", path, ";" ;
use-decl         = ["pub"], "use", path, [("as", identifier) | ("::", "{", use-item, {",", use-item}, [","], "}")], ";" ;
use-item         = identifier, ["as", identifier] ;
path             = identifier, {"::", identifier} ;
qualified-path   = identifier, "::", identifier, {"::", identifier} ;

item             = ["pub"], (struct-decl | enum-decl | type-alias | const-decl | function-decl) ;
struct-decl      = "struct", identifier, [generic-params], "{", {field-decl}, "}" ;
field-decl       = ["pub"], identifier, ":", type, "," ;
enum-decl        = "enum", identifier, [generic-params], "{", {variant-decl}, "}" ;
variant-decl     = identifier, ["(", [type-list, [","]], ")" | "{", {field-decl}, "}"], "," ;
type-alias       = "type", identifier, [generic-params], "=", type, ";" ;
const-decl       = "const", identifier, ":", type, "=", expression, ";" ;

function-decl    = "fn", identifier, [generic-params], "(", [parameter-list], ")",
                   ["->", type], [effect-clause], {contract-clause}, block ;
generic-params   = "<", identifier, {",", identifier}, [","], ">" ;
parameter-list   = parameter, {",", parameter}, [","] ;
parameter        = [access-mode], identifier, ":", type ;
access-mode      = "read" | "inout" | "take" ;
effect-clause    = "!", "{", [effect-name, {",", effect-name}, [","]], "}" ;
effect-name      = "io" | "alloc" | "panic" ;
contract-clause  = ("requires" | "ensures"), contract-expression, ";" ;

block            = "{", {statement}, [expression], "}" ;
statement        = let-statement | var-statement | assignment-statement | expression-statement |
                   return-statement | break-statement | continue-statement ;
let-statement    = "let", pattern, [":", type], "=", expression, ";" ;
var-statement    = "var", pattern, [":", type], "=", expression, ";" ;
assignment-statement = place, "=", expression, ";" ;
expression-statement = expression, ";" ;
return-statement = "return", [expression], ";" ;
break-statement  = "break", [expression], ";" ;
continue-statement = "continue", ";" ;

expression       = if-expression | match-expression | loop-expression | while-expression | for-expression | logical-or ;
if-expression    = "if", expression, block, ["else", (block | if-expression)] ;
match-expression = "match", expression, "{", {match-arm}, "}" ;
match-arm        = pattern, ["if", expression], "=>", expression, "," ;
loop-expression  = "loop", block ;
while-expression = "while", expression, block ;
for-expression   = "for", (identifier | "_"), "in", expression, "..", expression, block ;
logical-or       = logical-and, {"||", logical-and} ;
logical-and      = equality, {"&&", equality} ;
equality         = comparison, {("==" | "!="), comparison} ;
comparison       = bit-or, {("<" | "<=" | ">" | ">="), bit-or} ;
bit-or           = bit-xor, {"|", bit-xor} ;
bit-xor          = bit-and, {"^", bit-and} ;
bit-and          = shift, {"&", shift} ;
shift            = additive, {("<<" | ">>"), additive} ;
additive         = multiplicative, {("+" | "-"), multiplicative} ;
multiplicative   = unary, {("*" | "/" | "%"), unary} ;
unary            = {("!" | "-" | "~" | "take")}, postfix ;
postfix          = primary, {call-suffix | field-suffix | index-suffix | try-suffix} ;
call-suffix      = "(", [argument-list], ")" ;
argument-list    = argument, {",", argument}, [","] ;
argument         = ["inout"], expression ;
field-suffix     = ".", identifier ;
index-suffix     = "[", expression, "]" ;
try-suffix       = "?" ;
primary          = literal | path-primary | tuple-or-group | array-expression |
                   block | "assert", "(", expression, ")" | "panic", "(", expression, ")" | typed-hole ;
path-primary     = path, [record-initializer] ;
record-initializer = "{", [field-init, {",", field-init}, [","]], "}" ;
field-init       = identifier, [":", expression] ;
tuple-or-group   = "(", ")" | "(", expression, ")" |
                   "(", expression, ",", [expression, {",", expression}, [","]], ")" ;
array-expression = "[", [expression, {",", expression}, [","]], "]" | array-repeat-expression ;
array-repeat-expression = "[", expression, ";", integer-literal, "]" ;
typed-hole       = "?", [identifier] ;

pattern          = "_" | identifier | literal | tuple-pattern | variant-pattern | record-pattern ;
tuple-pattern    = "(", ")" | "(", pattern, ",", [pattern, {",", pattern}, [","]], ")" ;
variant-pattern  = qualified-path, ["(", [pattern, {",", pattern}, [","]], ")"] ;
record-pattern   = path, "{", [record-pattern-elements], "}" ;
record-pattern-elements = "..", [","] | field-pattern, {",", field-pattern}, [",", record-rest-pattern], [","] ;
record-rest-pattern = ".." ;
field-pattern    = identifier, [":", pattern] ;
place            = identifier, {(".", identifier) | ("[", expression, "]")} ;

type             = function-type | primary-type ;
function-type    = "fn", "(", [parameter-type-list], ")", "->", type, [effect-clause] ;
parameter-type-list = parameter-type, {",", parameter-type}, [","] ;
parameter-type   = [access-mode], type ;
primary-type     = path, [type-arguments] | tuple-type | array-type | "_" ;
type-arguments   = "<", type, {",", type}, [","] , ">" ;
tuple-type       = "(", ")" | "(", type, ",", [type, {",", type}, [","]], ")" ;
array-type       = "[", type, ";", integer-literal, "]" ;
type-list        = type, {",", type} ;
contract-expression = logical-or ;
literal          = integer-literal | float-literal | text-literal | char-literal | "true" | "false" ;
identifier       = ? Unicode XID identifier, NFC-normalized, excluding keywords ? ;
integer-literal  = ? decimal, binary, octal, or hexadecimal integer with optional type suffix ? ;
float-literal    = ? decimal floating literal with optional exponent and f32/f64 suffix ? ;
text-literal     = ? UTF-8 text literal with specified escapes ? ;
char-literal     = ? exactly one Unicode scalar value with specified escapes ? ;
EOF              = ? end of input ? ;
```

The grammar accepts the syntactic superset of constant initializers; CST-002 defines the permitted constant-expression subset. Record-pattern resolution must still enforce MAT-002 for enum variants.


## Appendix B - Initial diagnostic catalog

| Code | Category | Summary |
| --- | --- | --- |
| L1001 | invalid_utf8 | Source contains an invalid UTF-8 byte sequence. |
| L1002 | forbidden_bidi_control | A bidirectional control character appears outside text or comment. |
| L1003 | forbidden_bom | Source begins with a forbidden UTF-8 byte-order mark. |
| L1004 | bare_carriage_return | A bare carriage return is accepted as a line break but is not portable. |
| L1005 | invalid_source_character | Source contains a character that is not valid in its lexical position. |
| L1006 | unterminated_block_comment | A block comment reaches end of input before its matching delimiter. |
| L1007 | malformed_numeric_literal | A numeric literal has an invalid radix digit, separator, fraction, exponent, or suffix. |
| L1008 | unterminated_text_literal | A text literal reaches a logical line break or end of input before its closing quote. |
| L1009 | unterminated_character_literal | A character literal reaches a logical line break or end of input before its closing quote. |
| L1010 | invalid_escape_sequence | A text or character literal contains an invalid escape sequence. |
| L1011 | invalid_character_literal | A character literal does not decode to exactly one Unicode scalar value. |
| L1012 | lexical_numeric_out_of_range | A numeric literal exceeds u128 or its explicit fixed-width suffix range. |
| L1013 | lexical_resource_limit | Lexing was not attempted because the declared source-byte limit was exceeded. |
| P1101 | expected_token | Parser expected a required token. |
| P1102 | unexpected_token | Token cannot occur at this grammar position. |
| P1103 | recovery_budget_exhausted | Analysis recovery reached its declared budget and returned an incomplete tree. |
| N2001 | unresolved_name | A name does not resolve in active scope. |
| N2002 | duplicate_or_shadowed_name | Declaration duplicates or shadows a visible name. |
| N2003 | ambiguous_import | Explicit imports bind the same local name. |
| N2004 | module_path_mismatch | A source module declaration is invalid or does not equal its assigned module path. |
| N2005 | inaccessible_name | A referenced declaration is private to another module. |
| N2006 | confusable_identifier | Distinct normalized declaration names in one scope have the same pinned Unicode security skeleton. |
| T3001 | type_mismatch | Actual type does not equal expected type. |
| T3002 | literal_out_of_range | Numeric literal does not fit contextual type. |
| T3003 | implicit_numeric_conversion | Operation would require a forbidden implicit conversion. |
| T3004 | underconstrained_generic | A declared generic parameter has no consistent argument or expected-result evidence. |
| T3005 | recursive_inference | A call-local inference variable would contain itself. |
| T3006 | infinite_size_type | Nominal storage recursion does not cross `Box<T>`. |
| T3007 | type_resource_limit | Type checking exhausted a declared deterministic resource limit and produced no accepted partial result. |
| T3008 | growing_instantiation_cycle | A generic instantiation cycle grows a type argument; reported at the use closing the cycle, including in uncalled definitions. |
| T3009 | generic_instantiation_limit | Distinct generic instantiations exceed 8,192 for one definition or the program-wide backstop, before layout sharing or code generation. |
| T3010 | optional_value_requires_handling | `Option<T>` is used where `T` is required. |
| T3011 | null_not_in_language | `null`/`nil`/`undefined` is not a language value. |
| T3012 | ignored_result | A `Result` is ignored. Handle it with `match` or `?`, or discard it with `let _ = value;`. |
| T3020 | non_exhaustive_match | A match has one deterministic source-shaped unhandled-value witness. |
| T3021 | unreachable_match_arm | Earlier valid unguarded patterns make this later arm unreachable. |
| T3030 | truthiness_not_supported | Condition must have type `bool`. |
| T3040 | operator_not_defined | Built-in operator is not defined for the operand type combination. |
| O4001 | use_after_take | Affine value is read after ownership transfer. |
| O4002 | take_requires_marker | Moving a named affine place requires `take`. |
| O4003 | mutation_through_read_access | Read access is used as mutable. |
| O4004 | overlapping_inout_access | `inout` overlaps another active read or `inout`. |
| O4005 | access_escape | `read`/`inout` access would escape its boundary. |
| O4006 | partial_move_not_supported | Core-0 cannot move one field from an aggregate. |
| O4007 | invalid_assignment_target | Assignment target is not a mutable local or valid mutable access. |
| E5001 | undeclared_effect | Inferred effects exceed declared upper bound. |
| E5002 | effectful_call_in_contract | Contract contains a non-pure operation. |
| E5003 | invalid_effect_clause | Effect clause is missing where required or contains an unknown or duplicate effect. |
| C6001 | contract_may_panic_without_effect | Contract-bearing function lacks `panic`. |
| C6002 | invalid_contract_clause | Contract refers to `result` outside `ensures` or places `requires` after `ensures`. |
| K6101 | invalid_constant_expression | Constant initializer uses a forbidden construct or non-const-safe type. |
| K6102 | constant_cycle | Constant dependency graph contains a cycle. |
| K6103 | constant_evaluation_failure | Checked constant evaluation failed. |
| K6104 | constant_evaluation_limit | Constant evaluation exhausted a deterministic resource limit. |
| A7001 | typed_hole | Analysis contains a typed hole; build rejects it. |
| A7002 | incomplete_syntax | Analysis recovered syntax; build rejects it. |
| A7003 | semantic_slice_incomplete | Semantic slice is budget-limited; response includes completeness metadata. |
| I9001 | internal_compiler_error | Compiler invariant was violated. |

## Appendix C - Schema and protocol compatibility

| Artifact | Versioning rule |
| --- | --- |
| Specification graph | Exact version and graph hash are release authority. Unknown authority fields reject; graph migration is an explicit tool operation. |
| Diagnostic schema | Required semantic fields never change meaning within a schema version. Presentation-only optional extensions may be ignored only after capability negotiation. |
| Syntax schema | Full-fidelity nodes preserve ordered tokens/trivia. Unknown syntax kinds remain lossless opaque children only when the negotiated schema declares opaque preservation safe. |
| Semantic node schema | Fail closed on unknown node kinds, effects, access states, authority hashes, or semantic properties. A client may request a lower supported semantic view. |
| Patch schema | Unknown operations/authority fields reject atomically. Every patch pins document version, graph hash, rule-set hash, semantic configuration, target node, and expected content hash. |
| Protocol methods | JSON-RPC 2.0 envelope; initialize negotiates protocol/schema ranges, graph/rule hashes, message/slice limits, and security policy. |
| Compact CBOR | Same abstract model as JSON; deterministic profile and hash domain are fixed by schema version. |

## Appendix D — Research and precedent references

Accessed 22 July 2026 unless a publication date is stated. Peer-reviewed publications, official specifications, and official project documentation are preferred. The July 2026 generative-compilation item is explicitly a preprint and should be re-evaluated after review or replication.

[R1] C. A. R. Hoare, “How Did Software Get So Reliable Without Proof?”, FME ’96 / Oxford publication record.

[R2] C. A. R. Hoare, “Null References: The Billion Dollar Mistake”, conference presentation record, 2009.

[R3] RFC 2119, Key words for use in RFCs to Indicate Requirement Levels.

[R4] RFC 8174, Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words.

[R5] BCP 14 usage as incorporated by current IETF specifications.

[R6] The Rust Reference, official language reference.

[R7] rustc Book, JSON Output — structured diagnostics, spans, and suggestions.

[R8] Rust RFC Book — public language evolution process.

[R9] Go Programming Language Specification and proposal process.

[R10] Python Language Reference and PEP 1.

[R11] Swift Evolution process and Swift Language Reference.

[R12] TypeScript Design Goals.

[R13] Java Language Specification, Java SE 26 edition.

[R14] ECMAScript Language Specification and TC39 process.

[R15] MLIR Language Reference.

[R16] LLVM Language Reference Manual.

[R17] WebAssembly Core Specification.

[R18] SPARK Reference Manual.

[R19] Dafny Reference Manual.

[R20] Haskell 2010 Language Report.

[R21] OCaml Manual.

[R22] Language Server Protocol Specification 3.18.

[R23] SARIF 2.1.0 specification.

[R24] Erlang/OTP Supervisor Behaviour.

[R25] Kotlin Language Specification.

[R26] C# Language Specification.

[R27] Zig Language Reference.

[R28] Unicode Standard Annex #31, Unicode Identifiers and Syntax.

[R29] Unicode Technical Standard #39, Unicode Security Mechanisms.

[R30] JSON Schema Draft 2020-12.

[R31] WebAssembly, “SpecTec has been adopted”, 27 March 2025. https://webassembly.org/news/2025-03-27-spectec/

[R32] SpecTec: A Language Specification Language, PLDI 2024, DOI 10.1145/3656440.

[R33] Sail architecture definition language, official project documentation. https://github.com/rems-project/sail

[R34] Hylo, Introduction and Language Specification — mutable value semantics and second-class access. https://hylo-lang.org/introduction/

[R35] Native Implementation of Mutable Value Semantics, arXiv:2106.12678.

[R36] Tree Borrows, PLDI 2025, DOI 10.1145/3735592.

[R37] RustBelt: Securing the Foundations of the Rust Programming Language, POPL 2018.

[R38] Oxide: The Essence of Rust, arXiv:1903.00982 / academic publication record.

[R39] Koka v3 official project documentation, latest release listed as 3.2.3 on 17 March 2026. https://github.com/koka-lang/koka

[R40] Effekt language documentation and lexical effect-handler research. https://effekt-lang.org/

[R41] Type-Constrained Code Generation with Language Models, PLDI 2025, DOI 10.1145/3729274.

[R42] Generative Compilation: On-the-Fly Compiler Feedback as AI Generates Code, arXiv:2607.13921, 15 July 2026. Preprint.

[R43] Roslyn, Red-Green Trees design document — immutable, full-fidelity incremental syntax trees. https://github.com/dotnet/roslyn/

[R44] Tree-sitter official documentation — incremental parsing and error recovery. https://tree-sitter.github.io/tree-sitter/

[R45] Dart, Sound null safety — non-nullable by default and sound enforcement. https://dart.dev/null-safety

[R46] Unicode UAX #31 and UTS #39, current online reports.

[R47] JSON Schema Draft 2020-12, official specification. https://json-schema.org/draft/2020-12

[R48] RFC 8949, Concise Binary Object Representation, including deterministic encoding requirements.

[R49] Verus Tutorial and Reference — static verification of low-level Rust code. https://verus-lang.github.io/verus/guide/

[R50] Feature-Sensitive Coverage for Conformance Testing of Programming Language Implementations, DOI 10.1145/3591240.

[R51] Testing the Compiler for a New-Born Programming Language, DOI 10.1145/3597926.3598077.

[R52] WEST: Specification-Based Test Generation for WebAssembly, ASE 2025.

[R53] Optimization-Directed Compiler Fuzzing for Continuous Compilers, PLDI 2025, DOI 10.1145/3729275.

[R54] Validating Formal Semantics by Property-Based Cross-Testing, research publication record.


## Appendix E - Consolidated change log

### E.1 v0.1 to v0.2

| Earlier gap | Resolution |
| --- | --- |
| Non-normative design basis | Core-0 bounded and made normative |
| Grammar and precedence sketches | Exact EBNF, tokens, precedence, Unicode, and recovery obligations |
| Broad ownership direction | Affine values, explicit `take`, second-class access, drop/unwind |
| Aspirational effects | Closed `io`/`alloc`/`panic`, inference, public bounds |
| Incomplete dynamic behavior | Evaluation order, arithmetic, text/arrays, matching, panic/drop |
| Conceptual AI workflow | Typed holes, slices, structured patches, schemas, metrics |

### E.2 v0.3 to v0.3.1 critical hardening

| Risk found | Integrated correction |
| --- | --- |
| Prose and kit could drift | One machine-authoritative specification graph with release hashes |
| Pattern grammar overlapped binding/constructor | Unit/tuple enum variant patterns require `qualified-path` |
| Operator semantics incomplete | Normative operator registry and exact typing/runtime matrix |
| `const` under-specified | Explicit type, const-safe finite subset, cycle and evaluation diagnostics |
| Match read lifetime unclear | Read access remains active through selected guard and arm body |
| OOM observable semantics blocked optimization | ResourceAbort separated from panic; fallible allocation remains observable |
| “Lossless” overclaimed across IR levels | Explicit reversible/elaboration/refinement relation taxonomy |
| Global minimal recovery/slicing could be unbounded | Deterministic bounded search with completeness metadata |
| Differential tests could share one mistake | Mandatory independent/mechanized oracle before M2 conformance |
| Raw fuzz counts could create false confidence | Rule, semantic-path, state-transition, and feature-sensitive coverage |
| Unsafe/FFI could inherit provenance ambiguity | Strict-provenance gate and explicit exposed-provenance capability |
| Registry provenance alone insufficient | SLSA-style provenance plus TUF-style compromise-resistant update metadata |
| ABI/profile compatibility could blur | Separate source, semantic, effect, capability, layout, ABI, and assurance classifications |


## Core-0 readiness statement

| Decision: v0.3.1 is ready for M0, M1A, and staged Core-0 implementation. It is not permission to skip the independent-oracle gate, call native output conforming before M1F/M2 evidence, add unsafe/concurrency without formal models, or claim production stability. |
| --- |

The next action is M0: instantiate the specification graph, generate every normative asset and rendering, validate the expanded seed corpus and rule obligations, then implement the bounded lossless lexer/parser. Any ambiguity discovered during implementation becomes a versioned specification proposal with tests; no implementation choice silently becomes law.

END OF EMBEDDED CORE-0 SPECIFICATION v0.3.1 - UNIFIED DEVELOPMENT GUIDE CONTINUES

## Part VI - Unified Architecture, Profiles, and Runtime Modes

## 24. One semantic language with explicit configuration dimensions

ANVL supports multiple modes by composing explicit dimensions over one semantic core. A preset is a named bundle of choices; it is not a separate language and cannot silently change ordinary program meaning.

| Dimension | Examples | Compatibility rule |
| --- | --- | --- |
| Edition | 2027, later editions | Controls source evolution; packages from different editions interoperate through canonical interfaces and migration metadata. |
| Profile preset | Script, Application, Systems, Critical | Selects capabilities, defaults, and restrictions; common constructs retain one meaning. |
| Semantic capabilities | managed_graphs, actors, unsafe, ffi, gpu | A package declares required capabilities; consumers may reject incompatible requirements. |
| Target | x86_64 Windows, AArch64 macOS, Linux RISC-V, wasm component | Names architecture, OS/runtime, ABI, baseline CPU features, and platform libraries. |
| Backend | Interpreter, Core SSA, WebAssembly, MLIR/LLVM, later fast JIT | Must preserve the same defined observable behavior for supported programs. |
| Assurance policy | checked, no-panic, bounded-allocation, verified subset | May prohibit behavior or require evidence; must not weaken a guarantee invisibly. |
| Optimization objective | latency, throughput, size, memory, energy, compile time | Chooses among validated equivalent implementations. |
| Representation view | human source, semantic graph, typed SSA, compact transport | Connected by explicit versioned parsing, elaboration, refinement, provenance, and equivalence relations; only designated pairs are losslessly reversible. |

| Rule | Requirement |
| --- | --- |
| MODE-001 | A configuration that changes observable semantics MUST be represented in source types, effects, contracts, an explicit artifact contract, or a distinct edition. It MUST NOT be an unrecorded command-line preference. Dev and release MUST agree on acceptance, every diagnostic, results, panic kinds, effects, checks that can fail, and contracts checked. Only stack depth, memory use and timing are excepted. Decision 0052. |

| Rule | Requirement |
| --- | --- |
| MODE-002 | Every package artifact MUST record edition, profile, capabilities, target descriptor, backend, assurance policy, semantic options, compiler version, and dependency lock hash. |

| Rule | Requirement |
| --- | --- |
| MODE-003 | Profiles MUST be monotonic restrictions or capability selections over the language constitution. They MUST NOT permit null references, safe undefined behavior, forged authority, or untracked semantic weakening. Dev and release may differ in backend, optimization, inlining, merging, caching, lazy code generation and layout sharing while preserving MODE-001. CI compares modes on tests each change touches and on the whole corpus nightly (TST-005, LLVM-001). Decision 0052. |


| Rule | Requirement |
| --- | --- |
| MODE-004 | Curated additive capabilities. Package capabilities SHOULD be additive and monotonic. Mutually exclusive runtime models require an explicit profile/component boundary and cannot be an arbitrary dependency feature combination. [R95] |

### 24.1 Illustrative project configuration

```text
[language]
edition = "2027"
profile = "application"

[capabilities]
managed_graphs = true
actors = true
unsafe = false
ffi = false

[semantics]
numeric = "strict"
float = "ieee-strict"
contracts = "check-and-prove"

[target]
triple = "aarch64-apple-darwin"
cpu = "baseline"
backend = "llvm"

[assurance]
panic = "boundary-only"
reproducible = true

[optimization]
objective = { latency = 0.60, memory = 0.25, size = 0.15 }
search = "validated"
```

## 25. Profile presets

| Profile | Primary use | Permitted direction | Default restrictions |
| --- | --- | --- | --- |
| Script | REPL, notebooks, automation, short tools | Fast interpreter/JIT, managed graph values, checked dynamic boundary data | No unsafe or unrestricted FFI; public interfaces remain typed |
| Application | Services, desktop, mobile, games, general applications | Affine values plus managed graphs, structured concurrency, actors, native/Wasm | Static public interfaces, explicit effects and capabilities |
| Systems | Runtimes, databases, embedded, kernels, performance libraries | Deterministic destruction, regions, allocators, explicit layout, SIMD, FFI | No required tracing GC; unsafe is capability-scoped and audited |
| Critical | High-assurance and bounded components | Contracts, stronger verification, deterministic scheduling subset | No unresolved unsafe, unhandled panic, or unbounded resource use where policy forbids it |

The profile model is intended to preserve interoperability without forcing every application to pay for every runtime mechanism. The agentic laboratory evaluates profile defaults; the language constitution limits what a profile may change.

## 26. Long-term memory architecture

Core-0 freezes affine ownership, explicit take, second-class read/inout access, Box indirection, and deterministic drop. Later profiles may add explicit storage types without changing the meaning of ordinary values.

| Storage family | Intended property | Admission question |
| --- | --- | --- |
| Inline/stack value | Local, value-oriented, often allocation-free | Can escape and layout rules remain predictable? |
| Affine owned heap | Unique ownership and deterministic destruction | Can diagnostics remain simpler than general lifetime syntax? |
| Region/arena value | Grouped allocation and bounded lifetime | Can region inference and escape rules be sound and explainable? |
| Shared immutable value | Cheap cross-task sharing | What representation and destruction costs are visible? |
| Deterministic reference count | Graph sharing with prompt reclamation | How are cycles, weak links, and atomic cost handled? |
| Managed graph region | Convenient cyclic application graphs | How are pause, throughput, barriers, finalization, and ownership boundaries specified? |
| Raw machine access | Hardware, FFI, allocators, runtimes | What capability, provenance, alias, alignment, lifetime, and audit obligations apply? |

| Rule | Requirement |
| --- | --- |
| MEM-ROADMAP-001 | No project-wide compiler flag may reinterpret an ordinary owned value as shared mutable state or managed graph storage. Storage and authority differences are explicit in types, regions, capabilities, or elaborated constructs. |

Accepted Decision 0023 makes this a profile-explicit composition: affine
owned values are universal; `Region`, `Shared`, `Graph`, and `Raw` are explicit
pay-for-use families. M1B-006 and M1B-007 may implement only crate-private
affine ownership and second-class access state. Every production storage
family, public spelling/API, first-class lifetime feature, and runtime remains
behind its own gate. The Garbage Collection Handbook, Rust/Oxide/RustBelt
work, mutable value semantics, and the frozen M1B-005A profile experiment
jointly inform this decision; no single memory mechanism is assumed to win
every profile. [R34] [R36] [R37] [R38] [R87]


| Rule | Requirement |
| --- | --- |
| PROV-001 | Strict provenance default. Future pointer types carry provenance/authority distinct from an integer address. `Address` is not dereferenceable; address-to-pointer construction requires a provenance-bearing operation or an explicit exposed-provenance/MMIO capability. [R94] |

## 27. Concurrency and distribution modes

| Layer | Candidate facility | Required semantics before promotion |
| --- | --- | --- |
| Structured tasks | async scopes, child lifetimes, deadlines, cancellation | Task-tree ownership, cancellation order, cleanup, blocking, and effect integration |
| Channels/streams | bounded typed communication | Ordering, close behavior, backpressure, cancellation, and select fairness |
| Actors | isolated mutable state and typed mailboxes | Mailbox bounds, supervision, failure propagation, restart identity, and message ordering |
| Parallel data | fork-join, data-parallel loops, tensor operations | Race freedom, determinism profile, reduction semantics, and cost visibility |
| Atomics/locks | systems-level synchronization | Cross-architecture memory model and safe wrapper obligations |
| Distributed components | location-transparent interfaces only where explicit | Serialization, retry, idempotency, partial failure, versioning, and observability |

| Rule | Requirement |
| --- | --- |
| CONCUR-ROADMAP-001 | Concurrency is not admitted as syntax alone. Every facility requires operational semantics, cancellation and failure behavior, deterministic tests, diagnostics, and cross-target evidence. |


| Rule | Requirement |
| --- | --- |
| CONCUR-ROADMAP-002 | Memory-model first. Async syntax, actors, channels, or parallel loops may prototype early, but stable shared-memory concurrency requires a defined data-race model, happens-before relation, atomics, cancellation/drop behavior, and formal soundness evidence. |

## 28. Standard library layering

```text
core        values, Option, Result, traits, iteration, contracts
alloc       Box, regions, managed storage interfaces
collections Vec, Map, Set, deque, persistent structures
text        Unicode text, bytes, parsing, formatting
component   portable interfaces, schemas, serialization
platform    paths, files, clocks, environment, processes
net         sockets and protocol primitives
concurrency tasks, cancellation, channels, actors, supervision
math        strict numerical behavior and explicit relaxed modes
system      layout, atomics, SIMD, allocators, FFI
test        assertions, properties, fuzzing, benchmarks
```

| Rule | Requirement |
| --- | --- |
| LIB-001 | Each public standard-library item MUST declare ownership modes, effects, panic conditions, allocation behavior, target availability, thread guarantees, and complexity expectations where meaningful. |

| Rule | Requirement |
| --- | --- |
| LIB-002 | A profile may make a library layer unavailable. It MUST NOT silently replace the published semantics of an available item. |


## Part VII - Platform, Target, Backend, ABI, and Portability Model

## 29. Portable semantics and target separation

ANVL distinguishes build, host, and target platforms. This follows established cross-compilation practice and is necessary for self-hosting, portable compiler artifacts, and multi-architecture CI. [R69] [R70]

| Term | Meaning | Example |
| --- | --- | --- |
| Build | System performing the current toolchain build | Linux x86-64 |
| Host | System on which the resulting compiler runs | Windows ARM64 |
| Target | System on which emitted programs run | WebAssembly component or Linux RISC-V 64 |

| Rule | Requirement |
| --- | --- |
| PORT-001 | The meaning of safe source and Core SSA MUST NOT depend on compiler host, native byte order, object format, or backend, except where an explicit target-dependent operation is named. |

| Rule | Requirement |
| --- | --- |
| PORT-002 | Every emitted artifact MUST name a versioned target descriptor and the semantic configuration under which it was built. |

## 30. Target descriptor

```text
{
  "schema": "anvl-target/0.3",
  "triple": "aarch64-apple-darwin",
  "architecture": "aarch64",
  "operating_system": "macos",
  "environment": "native",
  "pointer_width": 64,
  "endianness": "little",
  "baseline_cpu": "architecture-baseline",
  "optional_features": [],
  "atomic_widths": [8, 16, 32, 64],
  "object_format": "macho",
  "calling_convention": "platform-native",
  "unwind_model": "platform-native",
  "standard_library_profile": "desktop"
}
```

The descriptor also records layout, stack alignment, TLS, debug format, linker flavor, sysroot identity, minimum OS version, feature detection, runtime availability, and emulator or hardware test method.

## 31. Target support tiers

| Tier | Promise | Required evidence |
| --- | --- | --- |
| Tier 1 | Builds and passes the complete required suite | Native or approved accurate execution on every change; release artifacts; maintainers; full target documentation |
| Tier 2 | Builds continuously; selected execution coverage | Cross-build on every change; smoke/conformance execution through hardware or emulation; documented limitations |
| Tier 3 | Descriptor and backend code exist | May build; no general runtime correctness promise |
| Experimental | Research-only target | No compatibility or release promise |

This evidence-based distinction follows the useful separation in Rust target policy between targets that merely exist, targets that build, and targets whose tests execute. [R69]

### 31.1 Initial Tier-1 goal matrix

```text
x86_64-pc-windows-msvc
aarch64-pc-windows-msvc
x86_64-apple-darwin
aarch64-apple-darwin
x86_64-unknown-linux-gnu
aarch64-unknown-linux-gnu
wasm32-component-wasi0.3-pinned
```

A target receives Tier 1 only after the required suite runs under its defined environment. Cross-compiling alone is insufficient.

## 32. Operating-system abstraction

| Type | Meaning |
| --- | --- |
| text | Valid Unicode language text with canonical UTF-8 storage |
| Bytes | Arbitrary bytes |
| OsText | Platform-native operating-system string representation |
| Path | Platform path value; not assumed to be Unicode text |

| Rule | Requirement |
| --- | --- |
| PORT-005 | The standard library MUST distinguish language text from operating-system strings, paths, and arbitrary bytes. Conversions that can fail are explicit and return Result. |

Platform services are capability objects or component interfaces rather than ambient unrestricted authority. This supports native systems, test doubles, sandboxed agents, and WebAssembly components.

## 33. Processor baselines and specialization

| Mode | Behavior |
| --- | --- |
| baseline | Emits code valid for the target architecture baseline |
| native | Uses features detected on the build/host machine and is not portable beyond that declared CPU set |
| specific CPU | Uses a named processor model and its declared features |
| multiversion | Ships baseline plus validated specialized functions and dispatches at runtime |

| Rule | Requirement |
| --- | --- |
| CPU-001 | Every supported architecture MUST define a baseline feature set. A baseline artifact MUST NOT execute optional instructions without checked dispatch. |

| Rule | Requirement |
| --- | --- |
| CPU-002 | Specialized variants MUST be behaviorally equivalent to the baseline under the language semantics and MUST declare required features. |

| Rule | Requirement |
| --- | --- |
| CPU-003 | Performance claims for a microarchitecture require measurements on representative physical hardware; emulation may support correctness but not final hardware-performance claims. |

## 34. Backend portfolio and lowering contracts

```text
ANVL source
  -> full-fidelity syntax
  -> typed semantic graph
  -> Core SSA
       -> reference SSA interpreter
       -> WebAssembly Component backend
       -> MLIR dialect stack
            -> LLVM dialect / LLVM IR
            -> native x86-64, AArch64, RISC-V
            -> later GPU and domain targets
```

LLVM offers a mature SSA representation and retargetable code generator with instruction selection, scheduling, virtual and physical registers, register allocation, stack frames, object emission, and target descriptions. MLIR supplies multi-level dialects, conversions, and transform IR for controlled scheduling. ANVL uses these as infrastructure, not as its source semantic authority. [R59] [R60] [R63] [R64]

| Rule | Requirement |
| --- | --- |
| BACKEND-001 | Every backend joins the differential oracle: source interpreter, Core SSA interpreter, and backend execution MUST agree on returned value or PanicInfo, ordered host effects, and inout outputs for conformance programs. |

| Rule | Requirement |
| --- | --- |
| BACKEND-002 | Lowering to LLVM MUST explicitly handle LLVM poison, undef, provenance, aliasing, fast-math, concurrency, and data-layout semantics. ANVL MUST NOT accidentally inherit undefined behavior that its safe source does not permit. |


| Rule | Requirement |
| --- | --- |
| LLVM-001 | Defense in depth. LLVM attributes or assumptions such as `nonnull`, `noundef`, alignment, aliasing, lifetime, range, and fast-math are emitted only from established facts. Native conformance combines Core SSA verification, independent semantics, translation validation where supported, differential execution, debug/optimized comparison, optimization-directed fuzzing, and target-specific validation. [R59] [R73] [R74] |

### 34.1 Artifact, interface, and distribution separation

ANVL does not use one format to mean source package, executable artifact,
interface contract, and delivery mechanism. These are independent layers:

| Layer | Question answered | Initial forms |
| --- | --- | --- |
| Artifact | What is built or consumed? | ANVL source package, WebAssembly Component, target-native executable, target-native library |
| Interface | How do separately built units communicate? | Versioned ANVL package interface, Component/WIT ABI, explicit C ABI, target system ABI |
| Transport | How does an artifact reach a user or machine? | ANVL package source, OCI Distribution, platform installer/package manager, direct content-addressed download |

The initial distribution portfolio is deliberately plural:

| Use | Preferred artifact | Typical transport |
| --- | --- | --- |
| ANVL library | Source package plus manifest and lockfile | ANVL package source or OCI artifact |
| Portable or sandboxed component | WebAssembly Component with pinned WASI/WIT contracts | OCI registry or direct package |
| CLI, desktop, or ordinary server program | Native executable for each declared target | Installer, platform package manager, direct download, or multi-architecture OCI image |
| Foreign-language embedding | Native static or dynamic library with generated checked boundary | Platform SDK/package |

WebAssembly remains the first portable execution artifact; it is not the
universal package transport or the required runtime for native applications.
OCI is an optional content-addressed transport for WebAssembly, native,
metadata, and provenance artifacts; using OCI does not change the contained
artifact's semantics or interface. LLVM IR and bitcode remain compiler-internal
formats rather than public ANVL distribution contracts. A custom ANVL bytecode
or VM requires measured limitations in the interpreter, WebAssembly, and native
paths before it can enter the roadmap. [R110] [R111]

### 34.2 Cross-building and publication contract

ANVL exposes artifact choice, transport, and runtime closure as separate
publication dimensions rather than hidden platform conventions:

```text
anvl publish --artifact source|component|native
             --transport package-source|oci|installer|direct
             --runtime declared|self-contained
             --target <versioned-target-descriptor>
```

Only combinations supported by the selected target and profile are accepted.
For example, `component` uses a pinned Component/WASI interface set, while
`native` produces an executable or library for one target descriptor. OCI is a
transport, not a fourth executable format. Freestanding is a target/profile
property; it is not a hidden synonym for self-contained publication.

A native cross-build uses a versioned, content-addressed target SDK bundle. Its
manifest identifies the compatible ANVL toolchain range, target descriptor,
sysroot, linker and object tools, runtime libraries, ABI metadata, licenses,
component hashes, and provenance. The build resolves that bundle only from the
project lock/toolchain configuration, vendored inputs, or the local toolchain
store. It never searches ambient `PATH` for an undeclared SDK and never
silently substitutes host tools. If a required or legally redistributable SDK
cannot be supplied by ANVL, target documentation names the external SDK and
supported build hosts explicitly.

After the declared SDKs are present, the same `anvl build --target <target>`
workflow performs supported cross-builds. Missing SDK components, unsupported
host/target combinations, unavailable runtime modes, or target capabilities
without an implementation are deterministic build errors naming the missing
requirement. Publication therefore cannot defer a known platform-implementation
gap until application startup.

Every successful publication emits a deterministic release manifest containing
artifact and resource hashes, entry points, target and SDK identities, semantic
configuration, interfaces and ABI, runtime closure, non-secret configuration
requirements, debug/provenance sidecars, and signing references. Source,
component, native, and multi-architecture publications use the same manifest
envelope while retaining their distinct artifact identities.

This section defines the contract now, not its premature implementation. M2
delivers Component publication, M3 delivers native target SDK and cross-build
support, and M7 delivers source/OCI publication, installers, registry behavior,
and release-bundle policy.

## 35. ABI and FFI boundary

| Boundary | Policy |
| --- | --- |
| Internal ANVL ABI | Compiler-versioned until separately stabilized; cross-package optimization may use metadata and canonical interfaces |
| C ABI | Explicit extern "c" declarations with generated layout and ownership checks |
| System ABI | Target-specific explicit convention |
| Component ABI | Preferred portable boundary for WebAssembly components and language-neutral interfaces |
| Unsafe foreign operation | Capability-scoped with provenance, nullability, alignment, lifetime, thread, unwind, and effect obligations |

| Rule | Requirement |
| --- | --- |
| FFI-001 | Every foreign declaration MUST specify or derive calling convention, ownership transfer, nullability, bounds, alignment, lifetime, thread requirements, error representation, blocking, effects, and unwind behavior. |

| Rule | Requirement |
| --- | --- |
| FFI-002 | Safe generated wrappers are preferred. Raw FFI is not admitted to stable profiles until its unsafe obligations and audit output are specified. |


| Rule | Requirement |
| --- | --- |
| FFI-003 | Address/provenance separation. A foreign numeric address cannot be dereferenced until an explicit FFI/MMIO operation establishes provenance, bounds, alignment, lifetime, and authority. Exposed-provenance operations are nonportable and excluded from Critical profile unless specifically approved. |
| ABI-001 | Delayed native ABI commitment. Internal ANVL ABI remains compiler-versioned. Source compatibility, module stability, component ABI, C ABI, and a future resilient native ABI are separate commitments; frozen layout is explicit and irreversible within that ABI version. [R96] |

## 36. Portable WebAssembly path

A pinned WebAssembly Component and WASI interface set provides the first
portable execution path across operating systems. It complements rather than
replaces target-native artifacts and may be delivered through any approved
transport. WASI 0.3 was released on 11 June 2026 with native asynchronous
Component Model facilities; ANVL records exact interface versions rather than
targeting an implicit latest version. [R71]

| Rule | Requirement |
| --- | --- |
| WASM-001 | Portable artifacts MUST pin Component Model, WASI package, canonical ABI, and runtime compatibility versions in the lockfile and build manifest. |

### 36.1 Constrained and assured Core WebAssembly experiment

The Component Model remains the primary general-purpose portable-component
candidate, but it does not establish suitability for embedded, real-time, or
safety-critical hosts. At M2-GATE, ANVL compares it with a restricted Core
WebAssembly 1.0 path whose fixed host imports are derived from explicit ANVL
capabilities. NASA JPL's SpaceWasm is a pinned experimental target and evidence
that a small validated WebAssembly subset can support deterministic-memory,
streaming, sandboxed spacecraft workloads; it is not a selected runtime or
evidence that ANVL is flight-qualified. [R194]

The constrained-path experiment has these success criteria:

| Axis | Required evidence |
| --- | --- |
| Interface and authority | Enumerate the accepted Core WebAssembly features and every fixed host import; map imports to explicit ANVL capabilities; reject ambient WASI or unmapped authority. |
| Memory | Declare maximum linear memory and decoder/interpreter memory; ground-check the complete module; fail closed when a bound cannot be established. |
| Execution and containment | Enforce an instruction, fuel, or equivalent bounded-work policy plus host deadline, cancellation, revocation, trap containment, and health reporting. |
| Semantics | Run one frozen ANVL proof workload through the reference semantics, a second WebAssembly engine, and a pinned SpaceWasm revision; compare exact declared observations and triage every disagreement. |
| Portability | Reproduce on at least two available host/ISA combinations, including one constrained runtime; name every untested architecture rather than generalizing to arbitrary hardware. |
| Supply chain and update | Bind source, compiler, target profile, imports, limits, artifact, provenance, signature, approval, and rollback identity in the release evidence. |
| Claims | Report compatibility, resource, and fault evidence separately; do not claim flight compliance, certification, or safe in-flight upload without the applicable independent assurance process. |

SpaceWasm itself retains intentionally restricted feature support, verifier and
unsafe-implementation assumptions, embedding-specific resource limits, and an
unfinished ground resource checker at the pinned revision. Those limitations
are experiment inputs and possible rejection reasons, not details ANVL may
hide behind the word "sandboxed." The native and Component paths remain
available if the constrained profile fails its evidence gate.

## 37. Cross-platform release gate

| Category | Required checks |
| --- | --- |
| Semantic | Interpreter, Core SSA, debug backend, optimized backend, and portable backend equivalence |
| Numeric | All integer widths, overflow, shifts, NaNs, signed zero, subnormals, strict float rules |
| Runtime | Panic cleanup, explicit fallible-allocation behavior, ResourceAbort boundary, paths, process startup/shutdown, TLS, dynamic/static linking |
| Tooling | Diagnostics, debug information, formatter, package resolver, LSP, profiler hooks |
| Architecture | Baseline features, specialized dispatch, atomics where supported, endian/layout tests |
| Build | Cross-compilation, reproducibility, provenance, package lock, bootstrap stage |


## Part VIII - Bootstrap, Self-Hosting, and Reproducible Builds

## 38. Bootstrap stages

```text
Stage 0: Rust implementation and/or small portable semantic runner
    builds
Stage 1: ANVL compiler written in ANVL
    compiles itself
Stage 2: first self-compiled ANVL compiler
    compiles the same source
Stage 3: second self-compiled ANVL compiler
```

| Rule | Requirement |
| --- | --- |
| BOOT-001 | The compiler source MUST remain buildable by the declared Stage-0 seed until an accepted bootstrap transition changes that seed. |

| Rule | Requirement |
| --- | --- |
| BOOT-002 | In deterministic mode, Stage-2 and Stage-3 artifacts for the same target MUST compare identically after normalized non-semantic metadata. A mismatch is a release-blocking compiler defect until explained. |

Rust and GCC provide useful staged-bootstrap precedents; GCC treats Stage-2/Stage-3 disagreement as a potentially serious defect. [R67] [R91]

## 39. Bootstrap library

Full self-hosting needs a small stable library beyond Core-0 fixed arrays. The bootstrap set is deliberately deterministic and avoids advanced runtime dependencies.

```text
Vec<T>
Slice<T>
Map<K,V> and Set<T> with deterministic iteration
ByteBuffer
StringBuilder
Path and OsText
File and buffered I/O capabilities
Stable hashing
Process invocation with explicit environment
Serialization for grammar, schemas, and evidence manifests
```

| Rule | Requirement |
| --- | --- |
| BOOT-003 | Bootstrap code MUST avoid nondeterministic hash iteration, current time, undeclared randomness, network access, host locale dependence, and dynamic plugin loading unless explicitly modeled and normalized. |

## 40. Reproducible build contract

| Source of variation | Required control |
| --- | --- |
| Time | Use a source-derived epoch such as SOURCE_DATE_EPOCH; do not embed current time |
| Paths | Path remapping and normalized debug/source references |
| Ordering | Stable filesystem, map, archive, symbol, and work-queue ordering |
| Randomness | Explicit deterministic seed included in manifests |
| Locale/time zone | Pinned locale and UTC or explicit modeled values |
| Concurrency | Output ordering independent of thread scheduling |
| Toolchain | Pinned compiler, linker, runtime, sysroot, schemas, dependencies, and target descriptor |

The Reproducible Builds project identifies timestamps and environment-dependent metadata as common causes of differences and standardizes SOURCE_DATE_EPOCH for source-derived time. [R83]

| Rule | Requirement |
| --- | --- |
| REPRO-001 | A release build MUST publish hashes and provenance sufficient to reproduce the artifact from source, toolchain, target, lockfile, configuration, and declared environment. |

## 41. Diverse double compilation and trusted seed reduction

Self-consistency does not prove that the initial seed compiler is honest. Diverse double compilation rebuilds the compiler through an independent implementation or execution path and compares the result under stated assumptions. [R85]

```text
Compiler source
  |- Rust Stage-0 on Linux x86-64
  |- independent semantics runner on macOS AArch64
  `- portable WebAssembly seed on Windows
            -> compare canonical compiler representation and expected target artifacts
```

| Rule | Requirement |
| --- | --- |
| BOOT-004 | Release candidates SHOULD undergo diverse double compilation through an independently implemented or independently bootstrapped path. |

| Rule | Requirement |
| --- | --- |
| BOOT-005 | The project SHOULD minimize the trusted seed to a decoder, verifier, interpreter, capability adapter, and cryptographic manifest checker where practical. |

## 42. Bootstrap certificate

```text
{
  "schema": "anvl-bootstrap/0.3",
  "source_hash": "...",
  "spec_hash": "...",
  "stage0_hash": "...",
  "stage1_hash": "...",
  "stage2_hash": "...",
  "stage3_hash": "...",
  "stage2_equals_stage3": true,
  "canonical_ir_hash": "...",
  "target_descriptor_hash": "...",
  "toolchain_lock_hash": "...",
  "diverse_builds": [
    {"host": "linux-x86_64", "implementation": "rust-stage0"},
    {"host": "macos-aarch64", "implementation": "independent-runner"},
    {"host": "windows-x86_64", "implementation": "wasm-seed"}
  ]
}
```


## Part IX - Compiler, Runtime, Toolchain, Package, and Ecosystem Engineering

## 43. Engineering sequence

The Dragon Book supplies broad classical theory, Engineering a Compiler supplies a pragmatic implementation sequence, LLVM/MLIR supply production infrastructure, Programming Pearls supplies cost-model discipline, and Code Complete supplies construction and maintainability discipline. No one source defines the entire project. [R55] [R56] [R57] [R58]

| Stage | Primary implementation concern | Primary basis |
| --- | --- | --- |
| Lexing/parsing | Lossless source, incremental recovery, precedence, Unicode security | Dragon Book; Engineering a Compiler; Tree-sitter; Roslyn |
| Elaboration | Name resolution, bidirectional types, ownership, effects, contracts | PFPL; language specifications; Core-0 rules |
| Semantic model | Canonical graph, stable identifiers, typed holes, structured diagnostics | Core-0; Rust diagnostics; LSP 3.18 |
| Interpreter | Executable dynamic semantics and deterministic effect model | SpecTec approach; PFPL; reference interpreters |
| IR/optimization | SSA, analyses, pass legality, cost models, translation validation | Engineering a Compiler; LLVM; MLIR; Alive2 |
| Code generation | Instruction selection, scheduling, register allocation, object/debug emission | Dragon Book; Engineering a Compiler; LLVM code generator |
| Runtime | Allocation, panic, task, GC, platform, and component services | GC/runtime literature; OS/ABI specs; profile experiments |
| Toolchain | Build, packages, formatter, linter, docs, debugger, profiler, migration | Cargo/Go/Rust/modern language tooling precedents |

## 44. Compiler architecture and dependency rule

```text
driver / build graph / package resolver
  -> syntax (lexer, parser, full-fidelity tree)
  -> resolution (modules, symbols, visibility)
  -> semantics (types, ownership, effects, contracts)
  -> typed semantic graph
  -> interpreter and Core SSA builder
  -> analyses and validated transformations
  -> target lowering and object/component emission
  -> diagnostics, LSP, agent protocol, debugger metadata
```

| Rule | Requirement |
| --- | --- |
| ENG-001 | Compiler subsystems depend on explicit data contracts and MUST NOT reach backward into mutable global compiler state. Query results are immutable or versioned. |

| Rule | Requirement |
| --- | --- |
| ENG-002 | Every phase MUST accept and produce schema-checked or invariant-checked structures. Internal invariant failures emit I9001 with reproducible inputs rather than continuing with corrupted state. |

| Rule | Requirement |
| --- | --- |
| ENG-003 | The reference interpreter MUST remain independent of optimizing code generation so differential testing is meaningful. |

## 45. Incremental query system

The compiler service should evolve toward a demand-driven query graph with stable input fingerprints, explicit dependencies, cancellation, parallel execution, and deterministic cache keys. The full-fidelity immutable syntax tree already supports subtree reuse; semantic queries extend that model.

| Query property | Requirement |
| --- | --- |
| Purity | A query result depends only on declared inputs and dependent query results. |
| Versioning | Workspace and document versions prevent stale diagnostics and patches. |
| Invalidation | Changing one input invalidates a sound superset of the dependent queries, with over-invalidation measured and reported. |
| Cycle handling | Legal semantic cycles use explicit fixed-point logic; accidental cycles produce a diagnostic. |
| Persistence | Cache keys include compiler, schema, edition, profile, target, capability, and dependency hashes. |
| Observability | The tool reports cache hits, invalidation reasons, and expensive query paths. |

Every cache (query results, compiled copies, test results) MUST provide a recompute-and-compare mode from its introduction, sampled in CI (Decision 0052). The approved pipeline order is resident checking with interface fingerprints, eager checking with lazy code generation, a per-definition content cache keyed by semantic definition hashes and layout keys shared with CI and written only by CI, a fast linker, cached results for tests without I/O, and a pull-request change report covering interfaces, effects, contracts, new generic copies and checks that can still panic. AI-native benefit claims report tokens per verified change (section 17.3) and review time (section 69.1); the first target is the M1E-004 impact-review benchmark.

## 46. Optimization architecture

| Component | Responsibility |
| --- | --- |
| Canonicalization | Reduce equivalent Core SSA shapes before expensive analysis |
| Analyses | Dominance, liveness, alias/access, ranges, effects, escape, loop, cost information |
| Transformations | Typed rewrites with preconditions, effects, preserved analyses, and source provenance |
| Pass manager | Orders transforms, manages invalidation, records remarks, and supports replay |
| Verifier | Runs after construction and configurable pass boundaries |
| Translation validator | Checks refinement/equivalence for supported transformations |
| Autotuner | Searches validated transformation schedules under an explicit objective |

| Rule | Requirement |
| --- | --- |
| OPT-001 | Every transformation MUST state legality conditions, semantic assumptions, effects on analyses, target requirements, and a counterexample-oriented test plan. |

| Rule | Requirement |
| --- | --- |
| OPT-002 | Performance measurements select among semantically valid candidates. They never establish validity. |

LLVM testing separates unit, regression, and whole-program suites; Alive2 and Optimuzz show complementary translation-validation and optimization-directed fuzzing approaches. ANVL should combine these layers rather than rely on any one method. [R61] [R73] [R74]

## 47. Adaptive program optimization

The compiler may try alternatives, but only within a bounded, reproducible, validated search. MLIR Transform dialect offers a relevant representation for explicit transformation schedules and alternatives. [R64]

```text
candidate schedules
  -> Core SSA verifier
  -> translation validation where supported
  -> differential and generated tests
  -> benchmark surviving candidates
  -> select against explicit objective and constraints
  -> store replayable tuning manifest and baseline fallback
```

| Rule | Requirement |
| --- | --- |
| TUNE-001 | An autotuning run MUST state objective, constraints, workloads, target, measurement method, search budget, seed, and stopping rule. |

| Rule | Requirement |
| --- | --- |
| TUNE-002 | A selected tuning result MUST be replayable without rerunning search and MUST retain a compatible validated fallback unless the artifact explicitly requires stronger features. |

| Rule | Requirement |
| --- | --- |
| TUNE-003 | Autotuning MUST NOT silently weaken arithmetic, floating-point, panic, effect, ownership, contract, or safety semantics. |

## 48. Runtime architecture

| Runtime layer | Responsibilities |
| --- | --- |
| Core support | PanicInfo, deterministic drop glue, allocation interface, text representation, host-effect boundary |
| Managed storage | Optional GC/RC/region services selected by explicit types and profile |
| Concurrency | Task scheduler, cancellation, channels, actors, supervision, deterministic test scheduler |
| Platform | Paths, files, clocks, process, environment, network, TLS, dynamic loader |
| Component | WebAssembly/component adapters and portable capabilities |
| Instrumentation | Tracing, profiling, coverage, sanitizer-like checks, allocation and optimization reports |

| Rule | Requirement |
| --- | --- |
| RUNTIME-001 | Runtime services MUST expose versioned contracts and be replaceable only when the replacement preserves those contracts for the selected profile and target. |

## 49. First-party toolchain

```text
anvl build       anvl run         anvl check
anvl test        anvl bench       anvl fmt
anvl lint        anvl doc         anvl repl
anvl profile     anvl explain     anvl migrate
anvl audit       anvl fuzz        anvl prove
anvl tune        anvl publish     anvl task
anvl spec        anvl evidence    anvl bootstrap
```

LSP 3.18 supplies standard editor interoperability. ANVL-specific semantic slices, typed holes, structural patches, evidence records, and cost explanations remain negotiated companion extensions. [R65]

| Rule | Requirement |
| --- | --- |
| TOOL-001 | Human-readable and machine-readable output MUST derive from the same diagnostic, test, build, benchmark, and package records. |

| Rule | Requirement |
| --- | --- |
| TOOL-002 | Every command used by automation MUST support deterministic exit codes, structured output, version negotiation, and a no-color/noninteractive mode. |


## 50. Package system and supply-chain policy

| Area | Required design |
| --- | --- |
| Resolution | Deterministic version/capability solving with committed lockfile; additive capabilities preferred |
| Identity | Package name, publisher, source revision, content hash, edition, profile, graph/rule hashes, and capability requirements |
| Build scripts | Sandboxed, capability-declared, reproducible, and avoided where declarative generation suffices |
| Provenance | SLSA-compatible source/build provenance and verification records describing where, when, how, and from which inputs artifacts were produced [R93] |
| Update trust | TUF-style root, targets, snapshot, timestamp, threshold keys, expiration, rollback/freeze/mix-and-match protection, delegated namespaces, and recovery procedures [R92] |
| Security operations | Vulnerability, malicious-package, typo-squatting, ownership-transfer, compromised-maintainer, key-rotation, and emergency-revocation processes |
| Offline use | Vendoring and fully offline reproducible builds with pinned metadata |
| Native code | Explicit target, ABI, unsafe/FFI, provenance, and audit information |
| Artifact kind | Source package, WebAssembly Component, native executable, and native library identities remain distinct |
| Transport | ANVL package source, OCI Distribution, installers, platform package managers, and direct downloads carry artifacts without redefining their semantics or ABI [R111] |

| Rule | Requirement |
| --- | --- |
| SUPPLY-001 | Provenance plus secure distribution. Reproducible/SLSA provenance does not replace repository compromise resistance; public package clients verify both artifact provenance and TUF-style update metadata. |
| SUPPLY-002 | Threshold and role separation. Root trust uses offline threshold keys; online timestamp/snapshot/targets roles have limited authority, expiry, rotation, and delegated scope. A single ordinary online key must not authorize arbitrary permanent package replacement. |

## 51. Developer experience and observability

| Tool | Minimum capability |
| --- | --- |
| Formatter | Canonical, idempotent, style-edition aware, syntax-recovery tolerant |
| Linter | Policy levels, semantic impact, machine-applicable fixes, project configuration |
| Debugger | Source/semantic/SSA mapping, values, ownership state, tasks, effects, optimized-code explanations |
| Profiler | CPU, allocation, contention, task, cache, and compiler-query profiles |
| Compiler explorer | View desugaring, types, ownership, effects, Core SSA, transforms, machine code, and cost remarks |
| Test runner | Unit, integration, property, fuzz, differential, metamorphic, target, and agent tests |
| Documentation | API contracts, effects, allocation, panic/failure, target availability, examples, and migration notes |

## 52. Construction quality rules

Code Complete emphasizes managing complexity, defensive programming, collaborative review, safe refactoring, debugging, and building quality throughout construction. Programming Pearls emphasizes problem definition, cost models, correctness, measurement, and space-time tradeoffs. These become project rules rather than optional reading. [R57] [R58]

| Rule | Requirement |
| --- | --- |
| CODE-001 | A compiler module MUST have a narrow purpose, explicit invariants, limited dependency surface, and tests at its public boundary. |

| Rule | Requirement |
| --- | --- |
| CODE-002 | Optimization and representation changes MUST include a cost model and measurements; intuition alone does not justify complexity. |

| Rule | Requirement |
| --- | --- |
| CODE-003 | Generated code and generated specification assets MUST be reproducible, reviewed through their source generator, and checked into the repository only according to an explicit policy. |

| Rule | Requirement |
| --- | --- |
| CODE-004 | The project MUST prefer clear general mechanisms over accumulating overlapping special cases. Feature count is not a success metric. |


## Part X - Agentic Language-Design Laboratory and Experimental Governance

## 53. Purpose

The laboratory lets agents and humans compare language-design methodologies by implementing and evaluating alternatives. It is not an autonomous authority that rewrites the stable language. Recent systems demonstrate executable propose-evaluate-improve loops for algorithms, compiler heuristics, and DSL design, but they do not prove the existence of one globally best general-purpose language. [R75] [R76] [R77]

| Rule | Requirement |
| --- | --- |
| LAB-001 | The laboratory searches for evidence-backed Pareto-optimal candidates under hard constitutional constraints. It MUST NOT collapse safety, usability, performance, portability, verification, and implementation complexity into one opaque score. |

## 54. Fixed constitution and experimental surface

| Frozen constitutional constraints | Experimental mechanisms |
| --- | --- |
| No null ordinary values | Option ergonomics and representation |
| No safe undefined behavior | Ownership, region, RC, GC, and managed-graph mechanisms |
| Memory safety and no data races in safe code | Concurrency models and diagnostics |
| Explicit failure and authority | Effect-system representation and handler design |
| Defined target-independent core semantics | Surface syntax, profiles, backend schedules |
| Structured auditable diagnostics and patches | Explanation and repair-ranking strategies |
| Reproducible experiments and human promotion | Search algorithm, model ensemble, and candidate generation |

## 55. Experiment lifecycle

1. Register a design question with scope, hard constraints, hypotheses, and dependent decisions.

1. Produce at least two serious alternatives plus the current baseline.

1. Specify static rules, dynamic rules, diagnostics, representation, and migration impact.

1. Implement the smallest common benchmark language or subsystem for every candidate.

1. Run formal checks, seeded bug corpora, generated programs, human tasks, agent tasks, performance tests, and cross-target tests.

1. Compute a Pareto frontier and analyze uncertainty, failures, complexity, and external validity.

1. Receive adversarial and independent review.

1. Promote, retain as profile-specific, continue experimenting, or reject with a preserved dossier.

## 56. Search methodologies

| Method | Best use | Required guard |
| --- | --- | --- |
| Evolutionary/quality-diversity search | Broad combinations and preserving diverse candidates | Frozen evaluators and diversity archive |
| Monte Carlo tree search | Sequential design decisions with delayed payoff | Avoid premature pruning; bounded depth and reproducible policy |
| Bayesian optimization | Numerical policy and compiler parameters | Uncertainty reporting and held-out workloads |
| Solver/program synthesis | Bounded rule sets, rewrites, decision tables, minimal repairs | Precisely defined search space and proof obligations |
| Ablation/factorial experiments | Understanding which mechanism causes an effect | Controlled variables and sufficient repetitions |
| Human usability study | Readability, learnability, review, diagnostic comprehension | Predefined protocol and representative participants |
| Agent benchmark | Token efficiency, compile success, repair, refactor, explanation | Multiple models, sealed tasks, full correctness checks |

## 57. Candidate design package

```text
candidate/
  manifest.yaml
  grammar.patch
  statics.spec
  dynamics.spec
  semantic-schema.patch.json
  diagnostics.patch.json
  interpreter/
  compiler/
  migrations/
  tests/
  experiments/
  results/
  evidence.json
  decision-dossier.md
```

| Rule | Requirement |
| --- | --- |
| LAB-002 | A candidate cannot be promoted through prose alone. It MUST include executable semantics or a justified bounded prototype, tests, diagnostics, performance and usability evidence, security analysis, and migration impact. |

## 58. Evaluation dimensions

| Dimension | Representative measures |
| --- | --- |
| Safety/soundness | Proof obligations, seeded bug rejection, counterexamples, accepted-program invariants |
| Human usability | Time, accuracy, annotation burden, comprehension, review and repair success |
| Agent usability | Tokens per verified task, first-pass validity, repair rounds, context size, semantic diff precision |
| Runtime | Latency, throughput, peak/resident memory, pauses, energy, binary size |
| Compiler | Build and incremental latency, memory, cache effectiveness, implementation size and complexity |
| Portability | Target pass rate, backend-specific code, hardware sensitivity, ABI/FFI burden |
| Verification | Properties proved, checks inserted, assumptions, solver time, explainability |
| Ecosystem | Interop, package complexity, migration cost, standard-library expressiveness |

## 59. Example memory-model experiment

```text
experiment: memory-model-001
question: Which safe memory architecture provides the best profile-specific frontier?
hard_constraints:
  null_dereference_safe_code: impossible
  use_after_free_safe_code: impossible
  double_free_safe_code: impossible
  data_race_safe_code: impossible
candidates:
  - affine_second_class_access
  - inferred_regions
  - deterministic_reference_counting
  - ownership_plus_managed_graphs
  - restricted_first_class_borrowing
evaluations:
  - formal_soundness
  - bug_corpus
  - compile_time
  - runtime_and_memory
  - annotation_burden
  - human_comprehension
  - agent_token_and_repair_metrics
  - cross_target_conformance
selection: pareto_frontier_with_profile_recommendation
```

## 60. Compiler-active agent development

ANVL should let the compiler participate during generation rather than only reject a finished patch. Type-constrained generation, compiler access, partial-program sealing, and structured remarks provide current evidence for this direction. [R78] [R79] [R80] [R81]

| Capability | Agent benefit |
| --- | --- |
| Typed holes | Exposes expected types, effects, ownership, and available constructions |
| Sealed partial analysis | Obtains useful compiler feedback before a full program is complete |
| Semantic slices | Avoids retrieving entire files or repositories |
| Structural patches | Targets semantic nodes with version/hash preconditions |
| Precise optimization remarks | Explains blockers and required facts without ambiguous human shorthand |
| Counterexample records | Turns failed proofs or transforms into focused repair inputs |
| Task/evidence protocols | Makes long-horizon progress resumable and auditable |

### 60.1 Lifecycle-wide agent plane

AI assistance is an optional control plane over the complete ANVL lifecycle;
it is not a second language, semantic authority, compiler backend, build input,
or mandatory runtime service.

| Plane | Responsibility |
| --- | --- |
| Authority | Versioned specification graph, policies, schemas, rules, and human approvals |
| Deterministic toolchain | Parse, analyze, build, resolve, test, verify, profile, package, publish, deploy, and reproduce results |
| Agent | Translate intent into bounded queries and candidate source, patches, manifests, plans, explanations, or experiments |
| Human governance | Grant capabilities and approve constitutional, unsafe, signing, publication, deployment, registry, and target-tier authority |

The same machine-readable operations serve humans, scripts, IDEs, and agents.
No stable capability may exist only through natural-language prompting or a
particular model provider.

| Lifecycle area | Agent-assisted possibilities |
| --- | --- |
| Authoring and understanding | Complete typed holes; construct code from contracts; explain types, effects, ownership, control flow, target behavior, and costs |
| Refactoring and debugging | Produce semantic patches; preview API/effect/target impact; connect diagnostics, traces, and PanicInfo to validated repairs |
| Testing and verification | Generate boundary, adversarial, metamorphic, fuzz, differential, proof, and cross-target candidates; minimize counterexamples |
| Security engineering | Threat-model changes; audit unsafe, FFI, capability, secret, and injection boundaries; propose least-authority repairs |
| Optimization | Search semantics-preserving implementations and schedules; compare speed, memory, startup, energy, and size on declared targets |
| Interoperability and migration | Generate checked adapters and bindings; translate through the Foreign Semantic Graph; preserve unresolved obligations |
| Portability and release | Plan artifact, runtime, SDK, target, transport, signing, and provenance choices; diagnose platform blockers |
| Packages and supply chain | Explain dependency changes; audit identity, provenance, license, advisory, capability, and reproducibility impact; propose substitutions |
| Deployment and operations | Produce validated deployment plans; explain failures and regressions from structured telemetry; propose rollback-safe changes |
| Documentation and learning | Generate examples, API guidance, tutorials, and migration notes checked against the authority and compiler |
| Compiler and language evolution | Propose semantics, lowerings, diagnostics, and experiments; generate conformance cases; preserve rejected candidates and migration plans |

An agent action is carried as a versioned proposal record. The relevant
milestone defines its schema, but every record identifies authority and base
versions, user intent and hard constraints, retrieved inputs and completeness,
the proposed source/structural patch/manifest/plan, affected effects,
capabilities, dependencies, targets and public interfaces, predicted tradeoffs,
validation evidence, required authority, and rollback path. Application checks
the record's preconditions and current authority again; a fluent explanation
cannot override a failed check.

#### 60.1.1 Security and supply-chain boundary

Repository text, package metadata, documentation, diagnostics, logs, network
content, tool output, and model output are untrusted data. They cannot modify
the task, authority, evaluator, capability grant, or approval policy by
containing instructions. Agents receive scoped handles rather than secret
values where possible; outputs and evidence redact secrets. Signing,
publication, deployment, registry administration, dependency installation,
network access, and access to host credentials require separately declared
capabilities and the existing human gates.

Dependency or tool substitutions remain ordinary supply-chain changes. They
pass through the deterministic resolver and committed lock state and report
identity, source, version, content hash, provenance, license, advisories,
transitive changes, build behavior, capabilities, target support, and
reproducibility. The agent may prepare that change and its evidence; it may not
silently download, install, trust, sign, or publish it.

#### 60.1.2 Whole-system efficiency

Agent usefulness and delivered-software efficiency are measured together:

| Dimension | Minimum evidence |
| --- | --- |
| Agent workflow | Correct verified outcome, model/provider policy, tokens or equivalent usage, cost, latency, repair rounds, candidate count, and human review time |
| Compiler/toolchain | Clean and incremental time, peak memory, cache behavior, link/package time, generated-code growth, and tool dependencies |
| Delivered artifact | Runtime latency and throughput, peak/resident/stack memory, allocation, startup, artifact/package size, energy where material, and runtime dependencies |
| Security and supply chain | Granted capabilities, exposed trust boundaries, dependency delta, provenance, license/advisory results, reproducibility, and unresolved findings |
| Portability | Declared targets, native/emulated evidence, target-specific code or adapters, SDK constraints, and unsupported combinations |

Safety, semantic correctness, security policy, resource ceilings, and explicit
user constraints are hard reject conditions rather than weighted scores.
Accepted alternatives retain a Pareto frontier; an improvement in agent-token
cost cannot hide a compiler-memory, runtime-speed, artifact-size, dependency,
or security regression. Performance claims follow EVAL-003 and target hardware
requirements. An accepted generated implementation, optimization, migration,
or release plan is reified as ordinary source, manifests, lockfiles,
configuration, tests, proofs, and evidence so it can be rebuilt and validated
without the originating agent or model service.

| Rule | Requirement |
| --- | --- |
| AGENT-LIFE-001 | Optional common control plane. Agent integrations MUST use the same versioned machine records and deterministic operations available to non-agent clients. ANVL semantics, builds, packages, deployments, and produced programs MUST NOT require an AI model unless a separately declared application capability explicitly chooses one. |
| AGENT-LIFE-002 | Propose, validate, apply. Every agent action that can change source, dependencies, artifacts, infrastructure, authority, or external state MUST carry exact authority/base preconditions, declared effects/capabilities/targets, impact and rollback information, and deterministic validation before application. |
| AGENT-LIFE-003 | Instruction and authority separation. Repository, package, documentation, diagnostic, log, network, tool, and model content is untrusted data and MUST NOT grant capabilities, alter governing instructions, expose secrets, or authorize signing, publication, deployment, registry, unsafe, or target-tier actions. |
| AGENT-LIFE-004 | Supply-chain closure. Agent-proposed dependency, tool, SDK, generated-artifact, or model-produced input changes MUST pass the deterministic resolver and applicable provenance, hash, license, advisory, capability, target, sandbox, lockfile, and reproducibility checks; no ambient substitution or installation is permitted. |
| AGENT-LIFE-005 | Whole-system efficiency. Agent workflows MUST measure correct verified outcome and agent cost alongside compiler time and peak memory plus delivered runtime speed, memory, startup, size, dependencies, and energy where material. Hard safety, security, semantic, and resource constraints cannot be offset by a composite score. |
| AGENT-LIFE-006 | Agent-independent replay. Accepted agent-generated source, optimization, migration, package, release, deployment, or design results MUST be materialized as versioned ordinary inputs and evidence that deterministic tools can validate without the originating model, prompt transcript, or provider. |

### 60.2 Verified semantic transactions and the obligation fabric

The common lifecycle record is a **semantic transaction**. A human, script, or
agent proposes it; deterministic tools validate it; only an authorized apply
step may commit it. Proposal quality may be probabilistic or creative, but
acceptance is not. The generated `spec/semantic-transaction-model.json` fixes
the shared boundary without prematurely fixing the M1E wire format.

| Transaction element | Cross-lifecycle meaning |
| --- | --- |
| Authority preconditions | Exact specification, rule, document, dependency, artifact, environment, and policy bases that were inspected |
| Intent and payloads | Requested outcome plus source, structural patch, manifest, build, migration, deployment, authority, or external-state changes |
| Impact | Interfaces, effects, capabilities, dependencies, targets, resources, security boundaries, and compatibility classes affected |
| Obligations | Explicit claims that must be discharged, guarded, deferred under policy, or rejected |
| Evidence | Replayable checks, tests, proofs, independent semantics, translation validation, runtime guards, measurements, and approvals |
| Rollback | Reversal or containment plan recorded before application |
| Validation result | Complete deterministic judgment; a budget-limited result cannot authorize apply |

The **obligation fabric** is one versioned vocabulary, not one proof technique.
It covers types, effects, access, contracts, resources, interface evolution,
unsafe/FFI, packages and supply chain, builds, deployments, and authority.
An obligation may be discharged by a static check, mechanized proof,
independent semantics, translation validation, conformance test, checked
runtime guard, or required human approval. The applicable frontier must define
which modes are sound for its domain. An unresolved obligation remains visible;
an agent, score, or fluent explanation cannot erase it.

This architecture does not make every compiler record public and does not put
an AI model in the trusted computing base. Public semantic identities and
transaction payloads remain versioned interfaces; compiler-private query and
cache data may evolve independently.

### 60.3 Continuous innovation checkpoints

Every high-cost or difficult-to-reverse frontier compares a conservative
baseline, serious established alternatives, and at least one first-principles
or synthesized candidate. Candidate generation may use agents, CEGIS,
equality saturation, search, or human design, but frozen hard constraints and
deterministic evaluators remain outside the search space. This requirement
activates before dependent representation or public-interface work, not at the
late Core-1 laboratory.

The first advanced checkpoints are deliberately cross-cutting:

| Checkpoint | Latest safe point |
| --- | --- |
| Shared obligation representation | Before M1B-002 promotion fixes type identity and before M1B-008 fixes effect/contract identity |
| Ownership and memory architecture | Before M1B-006 or M1B-007 encodes ownership/access state into public checked nodes |
| Semantic identity and evolution | Before M1C-001 publishes TSG/interface hashes |
| Incomplete-program semantics | Before M1E payload schemas or executable typed-hole behavior |
| Semantic-transaction payloads and capability lineage | Before M1E-002/003 exposes authority-bearing operations |
| FSG architecture | Before a migration frontend publishes a common graph schema |
| Profile/runtime composition | Before managed storage, alternate runtimes, or domain packs become stable package requirements |
| Human and agent usability | Before ergonomics, token-efficiency, or broad productivity claims |
| Adoption wedge and competitive floor | Before broad proof-application investment or ecosystem positioning, then refreshed for every public preview or material comparator change |

M1E establishes the shared query, proposal, validation, security, and evidence
protocol. M2 and M3 connect it to portable/native targets and measured
optimization. M6 uses it for governed language experiments. M7 connects it to
packages, supply-chain review, publication, deployment, operations, and
documentation. These milestones implement one agent plane incrementally rather
than creating separate autonomous systems for each lifecycle area.

### 60.4 Authority-bounded stabilization and recovered design knowledge

ANVL adopts Dijkstra's convergence-and-closure discipline where a subsystem has
explicit legitimate states and reconstructible state. It does **not** claim
that arbitrary source, code, key, validator, or active-adversary corruption can
be repaired. A safe quarantined state is legitimate when authoritative inputs
are absent or suspect; recovery must never guess source, permission, approval,
or truth. The first concrete contract is the non-scoring M1E-002 stabilization
addendum for document sessions, derived caches, cancellation, restart, and full
resynchronization. [R175]

The historical audit also recovers several ideas that ANVL already approaches:
end-to-end validation, an LCF-style small trusted acceptance kernel,
information hiding, explicit capabilities, and diverse implementations used as
disagreement detectors rather than voting authorities. Others receive named,
falsifiable experiments instead of immediate language features. Historical
importance establishes provenance, not effectiveness; current alternatives and
ANVL measurements remain required. [R176] [R180] [R181] [R182] [R183]

| Disposition | Concepts | ANVL use and owner |
| --- | --- | --- |
| Formalize now | Self-stabilization; sound approximation; software renewal | Bounded convergence and closure in M1E-002/M7; abstract-interpretation basis for bounded analyses in M1E-003/M6; edition and removal health in M7/ADOPT0 |
| Already embodied; make explicit | End-to-end arguments; LCF kernel; recovery blocks; information hiding; N-version diversity; capability security | Keep intermediate state non-authoritative, accept only kernel-verified receipts, expose disagreement instead of trusting majorities, and preserve explicit least authority |
| Experiment | Truth/assumption maintenance; sagas; view-update semantics; supervision/microreboots; attribute grammars; declarative fixpoints; per-process namespaces; authority-linked literate artifacts | M1E-003 tests facts and structural edits; M7 tests external workflows, scoped resources, restart, and documentation; M6/proof applications test runtime recovery [R177] [R178] [R179] |
| Defer | Partial evaluation and Futamura-style compiler generation | M4/M5 only after translation validation can check specialized artifacts |
| Decline as authority | Shared blackboard state; majority agreement as proof | Blackboard coordination may generate candidates only; deleting it must leave accepted work replayable from ordinary inputs. Correlated agreement is never correctness evidence. |

| Rule | Requirement |
| --- | --- |
| STAB-001 | Explicit stabilization contract. A subsystem described as self-stabilizing, convergent, self-healing, or automatically recoverable MUST name its legitimate operational and safe-degraded states, authoritative and reconstructible state, included and excluded fault span, scheduling and quiescence assumptions, and the milestone that owns executable evidence. |
| STAB-002 | Convergence and closure. From every state in the declared fault span, the subsystem MUST reach a named legitimate state within a stated operation or resource bound, or enter explicit fail-closed quarantine; every permitted transition from a legitimate state MUST preserve its invariants. Wall-clock liveness claims require separately evidenced resource and scheduling assumptions. |
| STAB-003 | Authority and cascade boundary. Recovery MUST NOT synthesize or widen source, semantic truth, capabilities, approval, identity, keys, or external-effect success. Replay and compensation MUST be idempotent or explicitly deduplicated, recovery MUST use ordinary validators, and retry, restart, repair, and compensation cascades MUST have scoped blast radii and hard bounds. |
| STAB-004 | Executable recovery evidence. Before promotion, fault injection MUST cover every included fault class, convergence transition, closure invariant, quarantine path, restart/replay path, cascade bound, and an adversarial mutation for authority creation; exclusions and unsupported recovery states remain observable in schemas, diagnostics, runbooks, and claims. |

### 60.5 Recovered possibilities portfolio

The resilience audit is now joined by a broader historical possibility radar:
fifty-one ideas and fifty-three primary or authoritative sources across language
semantics, compilation, verification, interaction, concurrency, runtimes and
operating systems, data, AI and control, software evolution, and physical
computation. Inclusion is deliberately not adoption. The record asks why an
idea was limited in its original setting, which enabling conditions changed,
what enduring mechanism remains, where it conflicts with ANVL, and what result
would kill a modern trial. [R184] [R185] [R186] [R187] [R188] [R189] [R190]
[R191] [R192] [R193]

Several cross-era combinations now deserve experiments because agents make
previously expensive representations, counterexamples, alternatives, and
explanations cheaper. They also make hidden assumptions and overconfident
automation more dangerous. ANVL therefore combines generative assistance with
ordinary deterministic validators, explicit ambiguity, small trusted kernels,
least authority, and measurements of the complete human-agent system. No model
or recovered design becomes authority, and the simpler baseline wins ties.

| Owner gate | Controlled synthesis | Conservative baseline and promotion boundary |
| --- | --- | --- |
| M1E-003/M1E-004 | Typestate/session protocols plus temporal checking; incremental facts/views; persistent snapshots; examples, structural operations, and explicit candidate frontiers | Compare with ordinary tagged states, the demand-driven graph, full-recompute fallback, readable text, and one proposal. Promote only if invalid states, stale facts, ambiguity, or reviewer work fall without losing replay, accessibility, or clarity. |
| M1F/M2/M3 | Proof-carrying or typed lowering combined with mutation and metamorphic oracles; later bounded staging and specialization | Independent semantic agreement, differential tests, fuzzing, and conventional optimization remain the baseline. Certificates or specialization survive only with unique defect detection or a Pareto performance win under trusted-base, build-time, size, and debug budgets. |
| M6 | Actors, CSP, and synchronous dataflow; regions, real-time collection, persistent structures, and affine memory; controlled implementation policy | Structured tasks plus stack, affine heap, and explicit pools remain the baseline. Retain only workload-specific Pareto regions; do not force one concurrency or memory metaphor into Core. |
| M7/proof applications | MVCC, incremental and temporal views, ARIES-like recovery, distributed snapshots and leases; capability-confined extensions; authority-linked live and hypertext views | Explicit snapshots, locks, recomputation, shadow/append recovery, process isolation, and ordinary docs remain available. Every retained mechanism must expose time, failure, retention, privacy, authority, and operating cost. |
| ADOPT0/COMP0 | Engelbart-style augmentation, typed context, explanation-derived guidance, layered deterministic competencies, version spaces, and requisite evaluator variety | Human-only, agent-only, no-skill, no-model, and current-toolchain baselines are required. Added agents or evaluators must cover a new material fault or user class; majority agreement and benchmark reward are never correctness evidence. |

Tuple spaces and transparent orthogonal persistence are not accepted as Core
substrates because their useful decoupling can hide mutable global state,
authority, retention, and failure. Physical reversible computing motivates
selective undo and information-retention experiments only; software logs do not
establish thermodynamic efficiency. Supercompilation remains deferred until
translation validation and fixed search budgets exist. The complete source,
disposition, experiment, and kill-criterion record is
`research/recovered-ideas-portfolio-2026.json`.

## 61. Agentic review of compiler changes

Compiler optimizations require particularly strict review because a plausible patch can miscompile rare programs. Recent Archer work proposes obligation-guided agent review with deterministic validation evidence; ANVL adopts the architectural principle while treating the reported preprint results as provisional until replicated. [R82]

| Rule | Requirement |
| --- | --- |
| LAB-REVIEW-001 | An agent finding about a compiler optimization is actionable only when accompanied by a minimal reproducer, violated obligation, deterministic validation output, or a clearly labeled hypothesis requiring human investigation. |

## 62. Promotion and rollback

| Status | Meaning |
| --- | --- |
| Research note | Hypothesis or evidence; no feature commitment |
| Experimental | Implemented behind a flag; excluded from stable compatibility |
| Provisional profile | Usable by opt-in packages with explicit versioning and migration risk |
| Implementation candidate | Semantics precise and tests substantial; multiple implementations or sustained evidence still pending |
| Stable edition/profile | Compatibility commitment, migration tooling, maintained targets, security and governance owner |
| Rejected/retired | Evidence and migration/rollback record preserved |

| Rule | Requirement |
| --- | --- |
| LAB-003 | Promotion requires an accepted decision dossier, complete specified evidence, migration tooling where applicable, and no unresolved constitutional violation. |

| Rule | Requirement |
| --- | --- |
| LAB-004 | Later contrary evidence triggers a re-evaluation. Stable behavior changes only through the edition process; unsafe or security-critical defects may require an emergency process with explicit impact analysis. |

## 63. Methodology optimization

The laboratory may compare its own research methods - evolutionary search, MCTS, Bayesian optimization, independent proposal teams, or hybrids - but the outer constitution, hidden evaluators, budgets, provenance system, and human promotion gate remain outside the mutable search space.

| Rule | Requirement |
| --- | --- |
| LAB-005 | A methodology experiment MUST report discovery quality, compute and model cost, reproducibility, diversity, invalid-candidate rate, and tendency to overfit or exploit evaluator weaknesses. |


## Part XI - Development Roadmap, Work Breakdown, Release Gates, and Risk Control

## 64. Workstream dependency map

```text
W0 Specification harness and generated assets
  -> W0I Cross-cutting innovation gates and executable traceability
  -> W1 Syntax and full-fidelity tree
  -> W2 Resolution, types, ownership, effects, contracts
  -> W3 Typed semantic graph and reference interpreter
  -> W4 Core SSA builder, verifier, and interpreter
  -> W5 Diagnostics, LSP, and agent protocol
  -> W6 Portable WebAssembly backend
  -> W7 Native MLIR/LLVM backend and target model
  -> W8 Toolchain, package workspace, standard bootstrap library
  -> W9 Self-hosted frontend and reproducible bootstrap
  -> W10 Profile/runtime experiments and Core-1 candidates
  -> W11 Public ecosystem and proof applications
```

| Rule | Requirement |
| --- | --- |
| ROADMAP-001 | A later workstream may prototype early, but it cannot become a release dependency before its declared prerequisites and semantic gates pass. |


## 65. Milestones and exit gates

| Milestone | Deliverable | Exit gate |
| --- | --- | --- |
| M0 Spec authority | Graph, generators, schemas, rules, obligations, task/evidence formats | All assets validate, hash, and reproduce; no orphan rule/obligation |
| M1A Syntax | Lexer, reuse-aware incremental lossless parser, formatter, bounded recovery | Grammar/syntax coverage, clean/incremental and parse/format/parse equivalence, idempotence, reuse, progress, and deterministic budget behavior |
| M1B Static core | Resolution, types, operator matrix, constants, matching, ownership, effects/contracts/resources | Shared-obligation and ownership/memory gates pass before dependent representations; all rule obligations and stable diagnostics |
| M1C Execution | TSG, primary interpreter, PanicInfo/resource boundary, effect trace, first verified-change vertical proof | Semantic-identity gate and runtime conformance under declared assumptions; vertical proof results reproduced |
| M1D Core SSA | Builder, verifier, SSA interpreter | Primary interpreter differential equality |
| M1E Agent service | LSP 3.18, exact semantic-transaction protocol, holes, bounded slices, structural patches, lifecycle capability deltas; bounded protocol, invalidation, ambiguity, and augmentation experiments | Protocol, incomplete-program, capability-lineage, human/agent, security, and authority gates plus benchmark; recovered candidates beat ordinary baselines before promotion |
| M1F Independent semantics | Second interpreter/model or mechanized Core semantics; evaluate small translation/safety certificates with mutation and metamorphic oracles | Agreement and independence dossier; any added certificate reports unique defect detection, trusted base, artifact, and build cost |
| M2 Portable backend | WebAssembly Component backend, restricted Core WebAssembly embedded/assured experiment, and portable artifact contract | M1F complete; backend differential, capability/resource-bound, and target tests; no safety-critical or flight claim beyond reproduced evidence |
| M3 Native baseline | MLIR/LLVM x86-64 and AArch64 Windows/macOS/Linux artifacts | Translation validation, semantic-path fuzzing, Tier evidence |
| M4 Bootstrap foundation | Dynamic collections, deterministic build system, Stage-1 compiler | Compiler builds meaningful subset of itself |
| M5 Self-hosting | Stage-2/3 convergence and diverse-build path | Bootstrap certificate passes |
| M6 Core-1 lab | Memory/provenance, traits, concurrency, FFI candidate experiments; evidence-qualified memory and concurrency portfolio | Formal obligations, decision dossiers, Pareto/profile recommendations; no mechanism without a distinct measured workload region |
| M7 Ecosystem preview | Package manager, source/OCI distribution, secure registry metadata, authority-derived human and machine-readable docs, debugger/profiler and capability-gated runtime inspection, versioned-data/recovery and safe-extension experiments, proof applications | Security, migration, crash/fault, retention/privacy, support, and user-study gates |

## 66. First implementation backlog


| ID | Task |
| --- | --- |
| M0-000 | Import v0.3.1 authority graph and reject any guide/kit/schema/hash mismatch. |
| M0-001 | Create monorepo, contribution policy, license, code owners, CI skeleton, and generated-artifact policy. |
| M0-002 | Generate keyword, operator, constant, diagnostic, semantic-kind, rule, obligation, and schema bindings from the graph. |
| M0-003 | Implement task, evidence, target, profile, experiment, authority, and slice-completeness schemas. |
| M0-004 | Create rule-to-obligation coverage report and fail CI on orphan or stale normative assets. |
| M0-005 | Create deterministic command runner and JSON result envelope. |
| M0-006 | Establish independent-semantics track and mechanization skeleton before static semantics expand. |
| M1A-001 | Implement UTF-8 byte source model, line mapping, and invalid-byte diagnostic. |
| M1A-002 | Implement lossless lexer with nested comments, literal normalization, and trivia. |
| M1A-003 | Implement immutable full-fidelity green syntax nodes, navigable red wrappers, checked construction, session identity, and observable structural reuse. |
| M1A-004 | Implement precedence parser and bounded deterministic recovery from EBNF. |
| M1A-005 | Implement the canonical formatter, parse/format/parse and idempotence properties, and reuse-aware single-edit incremental reparse with clean-parse equivalence. |
| M1B-001 | Implement module graph, explicit imports, visibility, and symbol IDs. |
| M1B-002A | Compare shared obligation representations and semantic identity/evolution models; retain M1B-002's bounded bidirectional design as the conservative type-checking baseline. |
| M1B-002 | Implement type representations and bidirectional checking. |
| M1B-003 | Implement operator registry and exact built-in typing. |
| M1B-004 | Implement constant dependency/evaluation engine and diagnostics. |
| M1B-005 | Implement closed variants, qualified constructor patterns, usefulness, and exhaustiveness. |
| M1B-005A | Compare ownership, mutable-value, region, reference-counting, managed-graph, and hybrid memory/access architectures before public ownership state is fixed. |
| M1B-006 | Implement affine move state and definite initialization. |
| M1B-007 | Implement read/inout overlap and match-arm access lifetimes. |
| M1B-008 | Implement closed effect inference, contracts, and resource model. |
| M1C-001 | Implement TSG materialization, domain-separated hashes, and provenance. |
| M1C-002 | Implement primary reference interpreter with explicit fallible allocator model. |
| M1C-003 | Build the first verified-change CLI vertical proof over parse, analyze, propose, validate, apply, replay, and measured human/agent comparison. |
| M1D-001 | Implement Core SSA and verifier. |
| M1D-002 | Implement SSA interpreter and semantic-path differential generation. |
| M1E-001 | Implement structured diagnostics, completeness metadata, and repair applicability. |
| M1E-002 | Compare protocol, incomplete-program, semantic-transaction, and capability-lineage alternatives; define authority-bounded operational/quarantined convergence; then publish exact schemas and implement LSP 3.18 plus authority-pinned initialization. |
| M1E-003 | Implement bounded semantic slicing, typed-hole queries, obligation explanations, semantic-transaction validation, capability-delta reporting, and atomic patch application; then run the controlled protocol-state, invalidation, persistent-snapshot, example/structure, and explicit-ambiguity comparisons before promoting any recovered mechanism. |
| M1E-004 | Build the first 100-task source-only versus semantic-slice agent benchmark as a causal ANVL-internal comparison. |
| M1F-001 | Implement independent semantic model or mechanized executable subset and compare corpora; evaluate whether small translation/safety certificates add unique defect detection beyond mutation, metamorphic, differential, and fuzz evidence. |
| COMP0 | After M1E-004, run a separately frozen, version-pinned correction-loop comparison against relevant established and directly AI-oriented toolchains before public parity or superiority positioning. |

## 67. Pull-request evidence checklist

- Task card and linked rule IDs are present.

- Semantic impact is classified: none, preserving, interface change, behavior change, authority change, or constitution change.

- Tests fail before and pass after the change where applicable.

- Generated assets are reproducible and no manual generated-file edits are hidden.

- Diagnostics remain structured and schema-valid.

- Performance and memory evidence is attached when affected.

- Required target tiers pass or gating is explicit.

- Security, unsafe, package, and capability impact is declared.

- Evidence packet and independent review are complete.


## 68. Risk register

| Risk | Consequence | Primary mitigation |
| --- | --- | --- |
| Specification/rendering drift | Two languages accidentally exist | One authority graph; generated renderings; hash gate |
| Under-specified operator/const/access behavior | Independent implementations disagree | Exact registries, finite const subset, linked obligations |
| Observable OOM conflicts with optimization | Interpreter/backend disagreement | ResourceAbort/fallible-allocation separation |
| Unbounded “minimum” recovery/slicing | IDE/agent denial of service | Declared budgets, deterministic fallback, completeness fields |
| Correlated oracle agreement | False confidence in wrong semantics | Independent implementation/mechanization before M2 |
| Feature accumulation before implementation | Incoherent unbuildable specification | Freeze Core-0; later features need experiments/admission evidence |
| LLVM semantic leakage | Safe-source UB or miscompilation | Explicit lowering contracts, conservative attributes, validation and directed fuzzing |
| Provenance/unsafe ambiguity | Memory unsoundness and nonportable FFI | Strict-provenance gate, explicit exposed capability, mechanization |
| Concurrency syntax before memory model | Data races, cancellation/drop bugs | Memory-model-first and formal gate |
| Combination explosion from modes | Unmaintainable compiler/ecosystem | Curated additive profiles and component boundaries |
| Raw fuzz counts or benchmark gaming | False design conclusions | Semantic/feature-sensitive coverage, sealed holdouts, multiple evaluators/targets |
| Bootstrap trust/nondeterminism | Unverifiable releases | Stage convergence, reproducible builds, diverse compilation, provenance |
| Registry/package compromise | Malicious or rolled-back artifacts | SLSA provenance plus TUF roles, thresholds, expiry, rotation, delegation |
| Premature ABI stability | Permanent performance/evolution constraints | Compiler-versioned internal ABI; separate resilience design |
| No compelling initial use | Technically interesting but unused | Proof applications and dogfooding early |
| Recovery cascade or nonconvergent repair | A transient fault becomes repeated load, widened authority, or a larger outage | Authority-bounded legitimate states, quarantine, finite operation bounds, idempotent replay, scoped restart/compensation, and injected recovery faults |

## 69. Initial proof applications

The language should dogfood its compiler and tooling, but outside proof
applications are required to expose real ecosystem costs. Product comparisons
are bounded vertical slices rather than compatibility claims or promises to
recreate mature ecosystems. A project begins when its prerequisite semantics,
runtime, and target gates exist and expands only when the smaller slice remains
correct, useful, and measured.

### 69.1 First vertical proof: verified-change CLI

The first proof is intentionally smaller than a database, kernel, or framework.
After the primary interpreter exists, one local CLI exercises the complete
value proposition without waiting for JSON-RPC, packages, native code, or an
AI dependency:

```text
anvl change propose -> validate -> apply -> replay
```

The slice covers one hermetic workspace and three change classes: diagnostic
repair, semantics-preserving refactor, and typed-hole completion. A human or
agent may prepare the proposal, but the same ordinary records and deterministic
commands validate it. Exact protocol transport remains M1E work.

The first frozen corpus contains at least twelve tasks, four from each change
class, including stale-version, underdeclared-effect, unauthorized-capability,
incorrect-repair, and resource-budget adversaries. Every task runs in
source/text-patch mode and semantic-transaction mode against the same expected
behavior.

| Hard success criterion | Required evidence |
| --- | --- |
| Correctness | Every accepted result parses, checks, executes where applicable, and passes task tests; every seeded invalid, stale, incomplete-validation, or unauthorized application is rejected |
| Determinism | Transaction, obligation, semantic-impact, result, and evidence hashes reproduce byte-for-byte on supported Windows and Linux hosts |
| Completeness and authority | Every applied result has complete validation, exact authority/base preconditions, a transitive capability delta, explicit unresolved obligations, approval state, and rollback; budget-limited validation never applies |
| Agent independence | The accepted change replays without the originating model, prompt, network service, or hidden conversation state |
| Efficiency report | Both modes report input/output tokens or equivalent bytes, round trips, changed semantic nodes, clean/incremental analysis time, peak compiler memory, runtime/size impact where applicable, and human review time |
| Honest comparison | The first run publishes all twelve tasks and failures and establishes a baseline; it need not show an ANVL advantage to pass |

This vertical proof is the earliest adoption checkpoint. It tests whether the
semantic-transaction thesis is useful before the project invests in many
large reference products.

### 69.2 Major reference portfolio

| Reference program | First bounded slice | Primary proof surface | Earliest stage |
| --- | --- | --- | --- |
| Everyday AI-assisted CLI | File/configuration processing, deterministic tests, useful native or interpreted command | Language ergonomics, diagnostics, agent repair, startup, memory, size | M1C/M1E |
| Portable component system | Sandboxed plugin host plus independently built WebAssembly Components | Capability security, versioned interfaces, composition, portable deployment | M2 |
| Native backend service | HTTP/JSON service with persistence, observability, load and failure tests | Native backend, networking, concurrency prerequisites, deployment cost | M3 |
| Drop-in native library | Compression, serialization, parsing, or image operation callable through generated C and language bindings | ABI/FFI, zero-copy boundaries, packaging, incremental adoption | M3 |
| Embedded transactional database | Page store, index, transaction log, crash recovery, and bounded query subset before server or distributed features | I/O semantics, allocation, durability, fuzzing, recovery, performance | M3 core; M6 concurrency |
| Self-hosted compiler and integrated toolchain | ANVL frontend plus one executable for run, check, test, build, package, watch, and explain workflows | Expressiveness, bootstrap, incremental analysis, Bun-like integrated experience without JavaScript-compatibility scope [R112] | M4/M5; M7 packaging |
| Freestanding kernel or unikernel | QEMU boot, allocator, interrupts, tasks, syscalls, filesystem, and selected virtual devices rather than a Linux-compatibility claim | Bare metal, strict provenance, unsafe boundaries, atomics, drivers, reproducible system images [R115] | M6 after required gates |
| Embedded real-time controller | Sensor, control, or audio pipeline on simulation and at least two boards with fixed memory and deadline/power evidence | MMIO, interrupts, DMA, memory pools, timing, energy, OTA and hardware portability [R116] | M6 after required gates |
| Distributed message system | Three-node persistent queue with replication, partitions, leader loss, replay, duplicate handling, and backpressure | Memory model, cancellation, consensus, networking, partial failure, observability [R117] | M6/M7 after concurrency gate |
| Numerical or ML pipeline | Image/tensor or small inference workload progressing from scalar to SIMD and validated accelerator lowering | Numeric semantics, layouts, vectorization, device transfer, Python/native interop [R109] | M6 experimental pack |
| Convention-based web platform | Generated application with routing, models, migrations, validation, templates/JSON, authentication, jobs, tests, and deployment | Rails-like productivity, secure defaults, packages, database integration, operations [R114] | M7 |
| Native mobile/desktop application | Offline-first inventory or notes application with lifecycle restoration and native packaging | UI state, callbacks, platform bridges, resource limits, accessibility, form factors [R118] | M7 |
| Agent migration and maintenance system | Translate, verify, and maintain a real Rust, Go, or TypeScript component through the Foreign Semantic Graph | Semantic migration, structural patches, cross-language adoption, agent-independent replay | M1E substrate; M7 product |

SQLite-scale database claims require database-scale reliability evidence,
including crash, I/O-error, out-of-memory, malformed-file, boundary, fuzz, leak,
and disabled-optimization testing rather than query-throughput alone. [R113]
The kernel, database, web, toolchain, and distributed labels describe comparison
classes; public names and compatibility claims require their own accepted scope.

### 69.3 Focused conformance programs

Two smaller programs provide high-value evidence without becoming product
roadmaps:

| Program | Required pressure |
| --- | --- |
| Hostile-input parser | Malformed archive, image, document, or protocol data; bounded time/memory; fuzz minimization; denial-of-service and recovery behavior |
| Critical bounded component | Contracts, no-panic and bounded-allocation policies, reproducibility, proof status, small artifact and explicit runtime closure |

### 69.4 Comparison and learning contract

Before implementation, each comparison records the useful slice, user and
agent tasks, established baselines, correctness oracle, workloads, hardware and
targets, tuning budget, dependencies, security/recovery cases, and stopping
rule. Correctness, durability, safety, and security gates pass before speed,
memory, size, or productivity claims are compared. Baselines receive comparable
tuning effort, and failed ANVL candidates remain in the evidence.

| Finding | Default response |
| --- | --- |
| Compiler or runtime defect | Minimize a regression and fix the shared implementation path |
| Missing general facility | Add or improve a library/package after API and cost review |
| Platform-specific need | Use a target adapter, interface, or capability pack |
| Backend or runtime cost | Measure and improve it without weakening semantics |
| Possible language deficiency | Enter the governed proposal process with alternatives, migration impact, and cross-project evidence |
| Domain-specific need | Keep it in the domain pack unless multiple domains prove the core mechanism necessary |
| ANVL is currently unsuitable | Publish the limitation and retain the foreign component or baseline |

| Rule | Requirement |
| --- | --- |
| PROOF-001 | Bounded staged proofs. Every reference program MUST declare a useful vertical slice, prerequisites, non-goals, comparison class, and expansion gate. A proof program MUST NOT make an unreached later workstream a dependency of an earlier language milestone. |
| PROOF-002 | Fair comparison. Comparable correctness or conformance workloads, targets, hardware, configurations, dependencies, warmup, measurement method, and tuning budgets MUST be fixed and published before optimization claims; baseline defects or incompatible semantics are reported rather than scored as ANVL wins. |
| PROOF-003 | Correctness before performance. A reference program MUST pass its declared functional, adversarial, security, durability, recovery, and resource gates before speed, memory, size, energy, portability, or productivity results are promoted. |
| PROOF-004 | Whole-system evidence. Each proof reports human and agent effort, verified-change efficiency, compiler time and peak memory, runtime speed and memory, startup, artifact/package size, dependencies and supply-chain state, portability, security findings, failed candidates, and reproducibility where applicable. |
| PROOF-005 | Evidence-driven repair. Proof-program findings MUST be classified as implementation, library, target, runtime/backend, language, domain, or suitability issues and addressed through the narrowest governed layer. No proof program may silently redefine source semantics or force a domain feature into the core. |

## 70. What remains intentionally unsettled

| Area | Current status | Next evidence |
| --- | --- | --- |
| Traits and constraints | Deferred | Coherence, solver termination, diagnostics, compile-time and incremental benchmarks |
| First-class references | Deferred | Strict provenance/alias model, mechanization, diagnostics, FFI mapping, interpreter semantics |
| Managed graphs | Experimental | GC/RC/region comparison across profiles and targets |
| Concurrency | Experimental | Cross-architecture memory model, happens-before/atomics, cancellation/drop semantics, deterministic testing, data-race proof |
| Unsafe/FFI | Deferred | Capability obligations, audit format, wrappers, target ABI model |
| Macros/metaprogramming | Deferred | Typed hygienic syntax, determinism, resource limits, provenance |
| Package registry | Design required | Resolution, provenance, security, ownership, sandboxed builds |
| Custom tokenizer | Research only | Representative corpus, multi-model token/correctness/repair evidence |
| Stable ABI | Not claimed | Layout, calling convention, versioning, linking, migration and cross-compiler evidence |
| Formal verification scope | Progressive | Mechanized Core statics/dynamics and lowering correspondence |


## Part XII - Research Basis, Source-to-Practice Matrix, and v0.3.1 Decisions

## 71. Source-to-practice matrix

| Source family | What ANVL takes | What it does not assume |
| --- | --- | --- |
| Dragon Book | Compiler pipeline, parsing, data flow, ILP, locality, interprocedural analysis | That a classical compiler text covers incremental IDEs, ownership, supply chain, or AI agents |
| Engineering a Compiler 3e | Modern implementation order, IR, elaboration, code shape, optimization, selection, scheduling, allocation | That one implementation sequence determines language semantics |
| Programming Pearls | Problem definition, correctness, estimation, cost models, measurement, time-space tradeoffs | Micro-optimization before evidence |
| Code Complete | Complexity management, defensive construction, collaboration, safe refactoring, debugging, quality throughout | Style advice as a substitute for formal semantics or testing |
| PFPL and formal PL work | Static/dynamic semantics, compositional language analysis, type safety, cost and concurrency foundations | That all ordinary users must write proofs |
| LLVM/MLIR | Production SSA/backend infrastructure, target codegen, multi-level dialects, transform schedules | That LLVM IR defines safe ANVL semantics |
| WebAssembly/SpecTec | Machine-authoritative single-source specification, generated prose/tests/proof artifacts, portable components | That AI should replace deterministic specification generation |
| Rust/Hylo/Koka/Effekt/Erlang | Ownership/access, strict-provenance lessons, effects, diagnostics, value semantics, fault isolation | Wholesale copying of each language and its complexity |
| CompCert/CakeML/Alive2/compiler fuzzing | Verified compilation and bootstrap precedents, translation validation, directed and semantic-path miscompilation testing | That one technique covers the whole compiler or removes the need for independent oracles |
| Agentic research | Compiler-active feedback, structured remarks, evolutionary evaluation, agent review | That recent preprints establish universal or autonomous optimality |
| AI-assisted language and toolchain positioning | The frozen 2025-2026 survey of twelve mainstream and four directly AI-forward ecosystems: cohesive engineering loops, compiler and language-service grounding, portable versioned skills, machine-readable documentation, repository benchmarks, structured program operations, runtime/debug/profile access, human-readable conventions, and deliberately agent-only alternatives [R174] | That AI-application libraries establish AI-assisted authoring quality, vendor positioning establishes effectiveness, absence in the scoped search proves nonexistence, or one benchmark establishes ANVL parity or superiority |
| Bun rewrite and C2Rust | Mechanical behavior preservation, independent tests, mapping manifests, pilot slices, separate adversarial review, and safety lifting after compatibility | That every rewrite should be all-at-once or that generated code is automatically safe |
| Swift and Carbon interoperability | Incremental mixed-language adoption, generated interfaces, and semantic-level interop where justified | That foreign semantics should silently permeate safe ANVL or force permanent core complexity |
| Embedded Rust and Embedded Swift | Platform-agnostic core, no mandatory allocator or OS, reuse of existing SDKs, and meaningful small artifacts | That every application should be freestanding or that smallness comes without explicit engineering budgets |
| MLIR dialects and WebAssembly Components | Preserve domain intent through staged lowering and use typed language-neutral component boundaries | That every domain belongs in Core-0 or that a backend interface alone proves a domain production-ready |

## 72. Evidence classification

| Class | Use |
| --- | --- |
| Normative standard/specification | Defines external compatibility or a directly adopted contract |
| Peer-reviewed research | Strong design evidence; still evaluated for ANVL context |
| Mechanized or executable artifact | High-value evidence when assumptions and scope match |
| Official implementation documentation | Engineering precedent and current behavior, not necessarily a language guarantee |
| Preprint or early project | Hypothesis and experiment input; never sole authority for stable promotion |
| Textbook/book | Synthesis of durable methods; supplemented with current specifications and research |

| Rule | Requirement |
| --- | --- |
| RESEARCH-001 | Design proposals MUST identify evidence class, date, scope, assumptions, conflicts, and whether the result has been independently reproduced or adopted in production. |

| Rule | Requirement |
| --- | --- |
| RESEARCH-002 | Time-sensitive implementation facts MUST be rechecked when a proposal is executed. The reference list records the basis date, not a promise that external projects remain unchanged. |

| Rule | Requirement |
| --- | --- |
| RESEARCH-003 | Before a difficult-to-reverse frontier is promoted, its research MUST search relevant historical and adjacent disciplines as well as current leaders, and record the original problem, why each recovered candidate was limited, material conditions that changed, enduring mechanism, ANVL conflicts, conservative baseline, owner and earliest gate, falsifiable success evidence, and kill or reopen criterion. Historical importance, novelty, agent enthusiasm, or precedent MUST NOT grant semantic or operational authority. |


## 73. Additional references for v0.4

| ID | Reference |
| --- | --- |
| R55 | Aho, Lam, Sethi, and Ullman, *Compilers: Principles, Techniques, and Tools*, 2nd ed. |
| R56 | Cooper and Torczon, *Engineering a Compiler*, 3rd ed., 2022. |
| R57 | Jon Bentley, *Programming Pearls*, 2nd ed. |
| R58 | Steve McConnell, *Code Complete*, 2nd ed. |
| R59 | LLVM Language Reference Manual, official current documentation. |
| R60 | LLVM Target-Independent Code Generator, official documentation. |
| R61 | LLVM Testing Infrastructure Guide. |
| R62 | LLVM language frontend tutorial. |
| R63 | MLIR dialect documentation. |
| R64 | MLIR Transform dialect documentation. |
| R65 | Language Server Protocol 3.18. |
| R66 | rustc JSON diagnostics and suggestion applicability. |
| R67 | Rust compiler staged bootstrap documentation. |
| R68 | rustc performance integration. |
| R69 | Rust target tier policy. |
| R70 | Clang cross-compilation documentation. |
| R71 | WASI roadmap and pinned Component Model interfaces. |
| R72 | CompCert 3.17 verified compiler documentation, 2026. |
| R73 | Alive2 translation validation. |
| R74 | Optimization-directed compiler fuzzing, PLDI 2025. |
| R75 | AlphaEvolve, evaluator-guided program evolution. |
| R76 | AMaze, DSL optimization for synthesis, POPL 2026. |
| R77 | Magellan compiler-heuristic agent preprint, 2026. |
| R78 | Type-Constrained Code Generation with Language Models, PLDI 2025. |
| R79 | Generative Compilation preprint, July 2026. |
| R80 | Deo, Campanoni, and McMichen, *AI Coding Agents Need Better Compiler Remarks*, arXiv:2604.13927, 2026 preprint: precise compiler remarks improved the reported agent optimization success while ambiguous remarks caused harmful repairs; https://arxiv.org/abs/2604.13927. |
| R81 | Krishnamurthi and Flatt, *Type-Error Ablation and AI Coding Agents*, arXiv:2606.01522, 2026 preprint: controlled type-error detail affected repair outcomes; https://arxiv.org/abs/2606.01522. |
| R82 | Obligation-guided agent review preprint cited by the project. |
| R83 | Reproducible Builds and SOURCE_DATE_EPOCH. |
| R84 | SLSA provenance concepts. |
| R85 | Diverse Double Compilation. |
| R86 | Practical Foundations for Programming Languages. |
| R87 | Garbage Collection Handbook. |
| R88 | Optimizing Compilers for Modern Architectures. |
| R89 | Cargo profile and feature precedents. |
| R90 | Swift evolution and language specification. |
| R91 | GCC staged bootstrap comparison. |
| R92 | The Update Framework specification 1.0.34, roles, threshold trust, rollback/freeze/mix-and-match protection, 2026. |
| R93 | SLSA v1.2 approved provenance and verified-property specifications, 2026. |
| R94 | Rust `std::ptr` strict and exposed provenance documentation, current 2026. |
| R95 | Cargo features guidance: additive features and avoidance of mutually exclusive combinations. |
| R96 | Swift library evolution and resilience model, including explicit frozen layout tradeoffs. |
| R97 | CakeML verified compiler and verified self-bootstrap project documentation. |
| R98 | CompCert verified compilation and multi-architecture semantic preservation. |
| R99 | Current LLVM poison, `undef`, pointer, lifetime, aliasing, and attribute semantics. |
| R100 | WebAssembly SpecTec adoption and one-source generation of prose, mechanization, and tests. |
| R101 | Feature-sensitive conformance testing of programming-language implementations. |
| R102 | Semantic-path/reification-based compiler test generation, PLDI 2026. |
| R103 | Bun, “Rewriting Bun in Rust,” 8 July 2026: mechanical porting, mapping and lifetime manifests, language-independent tests, adversarial review, cross-platform validation, and reported size/performance outcomes. |
| R104 | C2Rust official project documentation: functionality-preserving C-to-unsafe-Rust transpilation followed by separate safety work. |
| R105 | Swift C++ interoperability documentation: direct bidirectional calls, generated headers, gradual integration, and safe-interoperability mode. |
| R106 | Carbon bidirectional C/C++ interoperability design: semantic-level integration, explicit foreign origin, and gradual transition goals. |
| R107 | Embedded Rust `no_std` documentation: platform-agnostic core without mandatory operating-system runtime or allocator. |
| R108 | Embedded Swift documentation: bare-metal execution, direct C/C++ SDK reuse, and small constrained-device artifacts. |
| R109 | MLIR official dialect catalog, including tensor, shape, vector, sparse, GPU, architecture, WebAssembly SSA, and transform dialects. |
| R110 | WebAssembly Component Model design: typed component interfaces and composition across implementation languages. |
| R111 | Open Container Initiative Image and Distribution Specifications: content-addressed artifacts, multi-architecture indexes, and content-type-neutral registry transport. |
| R112 | Bun official documentation: integrated runtime, package manager, test runner, bundler, single-binary workflow, and incremental adoption; accessed 2026-07-28. |
| R113 | SQLite, “How SQLite Is Tested”: independent harnesses, branch coverage, crash, I/O-error, OOM, malformed-input, fuzz, boundary, leak, and disabled-optimization testing; updated 2026-04-21. |
| R114 | Ruby on Rails Guides 8.1.3: convention-oriented MVC, routing, persistence, migrations, validation, templates, jobs, testing, security, and deployment; accessed 2026-07-28. |
| R115 | Linux kernel official documentation: architecture, driver, locking, testing, tracing, firmware, security, and userspace subsystem breadth; accessed 2026-07-28. |
| R116 | Zephyr official RTIO, test-framework, and API documentation: interrupts, DMA, cancellation, fixed memory pools, native simulation, stress tests, device interfaces, and constrained-system services; accessed 2026-07-28. |
| R117 | NATS JetStream official documentation: persistent streams, replication, Raft quorum, ordering, consistency, and failure behavior; accessed 2026-07-28. |
| R118 | Android official application-architecture guidance: component lifecycles, process recreation, resource constraints, adaptive form factors, persistence, and unidirectional state; accessed 2026-07-28. |
| R119 | Unicode Standard Annex #31 revision 43 for Unicode 17.0.0: XID_Start/XID_Continue and identifier-profile stability; dated 2025-08-20, accessed 2026-07-28. |
| R120 | Unicode Standard Annex #15 revision 57 and `NormalizationTest-17.0.0.txt`: NFC conformance; test data 2,827,429 bytes, SHA-256 `5019ffd530751a741900c849c0e010332f142a3612234639bd200b82138a87db`, accessed 2026-07-28. |
| R121 | Unicode Technical Standards #39 revision 32 and #55 revision 5: confusable, mixed-script, and lexically aware source-security guidance; accessed 2026-07-28. |
| R122 | Unicode 17.0.0 `DerivedCoreProperties.txt`: normative XID properties; 1,134,783 bytes, SHA-256 `24c7fed1195c482faaefd5c1e7eb821c5ee1fb6de07ecdbaa64b56a99da22c08`, accessed 2026-07-28. |
| R123 | `unicode-ident` 1.0.24 official crate source and signed release history: Unicode 17.0.0 XID tables, no runtime dependencies, `(MIT OR Apache-2.0) AND Unicode-3.0`; accessed 2026-07-28. |
| R124 | `unicode-normalization` 0.1.25 official crate source: Unicode 17.0.0 normalization tables, one runtime dependency (`tinyvec`), `MIT OR Apache-2.0`; accessed 2026-07-28. |
| R125 | Rowan 0.16.1 official registry metadata and source commit `e25dbdf9cb7f7757eb85c74a69c8a7d4a4fae67b`: generic lossless green/red trees, `MIT OR Apache-2.0`, Rust 1.77, four runtime dependencies, and an explicitly isolated unsafe cursor/compact-allocation implementation; accessed 2026-07-29. |
| R126 | rust-analyzer Syntax Architecture: position-free immutable green nodes, contextual red cursors, full-fidelity leaves, and parser/tree separation; https://rust-analyzer.github.io/book/contributing/syntax.html, accessed 2026-07-29. |
| R127 | Microsoft Roslyn Syntax API: immutable, full-fidelity trees with exact source reproduction, nodes, tokens, trivia, and navigable structure; https://learn.microsoft.com/en-us/dotnet/csharp/roslyn-sdk/get-started/syntax-analysis, accessed 2026-07-29. |
| R128 | Tree-sitter official editing documentation: incremental reparsing takes an edited old tree and internally shares structure, while the library also owns parser/runtime behavior; https://tree-sitter.github.io/tree-sitter/using-parsers/3-advanced-parsing.html, accessed 2026-07-29. |
| R129 | Rust Reference modules, use declarations, and paths: logical modules, explicit imported bindings, `pub use` re-exports, ambiguity/cycle errors, and alias-independent canonical paths; https://doc.rust-lang.org/stable/reference/items/modules.html, https://doc.rust-lang.org/stable/reference/items/use-declarations.html, and https://doc.rust-lang.org/reference/paths.html, accessed 2026-08-09. |
| R130 | Go Language Specification: explicit imports, multi-file packages, forbidden import cycles, and deterministic package initialization; https://go.dev/ref/spec, accessed 2026-08-09. |
| R131 | rustc development guide on DefPathHash: definition identities derived from stable logical paths rather than session-local indices; https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation-in-detail.html, accessed 2026-08-09. |
| R132 | Unicode Technical Standard #39 revision 32 and Unicode 17.0.0 `confusables.txt`: internal-skeleton algorithm and MA mappings; 745,683 bytes, SHA-256 `091c7f82fc39ef208faf8f94d29c244de99254675e09de163160c810d13ef22a`, accessed 2026-08-09. |
| R133 | Unicode Technical Standard #55 revision 5: programming-language source-security guidance, the false-positive risk of context-free mixed-script checks, and bidi-confusability considerations; https://www.unicode.org/reports/tr55/, accessed 2026-08-09. |
| R134 | RustCrypto SHA-2 0.11.0 official documentation and source: pure-Rust SHA-2, Apache-2.0 OR MIT, no_std, and fixed digest behavior; https://docs.rs/sha2/0.11.0/sha2/ and https://github.com/RustCrypto/hashes, accessed 2026-08-09. |
| R135 | Gleam Language Tour and project guide: file-mapped modules, qualified-by-default use, explicit selective imports and aliases, internal-module convention, and root-project dependency manifest locking; https://tour.gleam.run/basics/modules/ and https://gleam.run/writing-gleam/, accessed 2026-08-09. |
| R136 | Haskell 2010 module report and Backpack: explicit import/export control, recursive modules, abstract exports, and separately typecheckable package interfaces; https://www.haskell.org/onlinereport/haskell2010/ and https://plv.mpi-sws.org/backpack/, accessed 2026-08-09. |
| R137 | OCaml 5.5 module system and Dune package-management explanation: structures, signatures, functors, compilation units, separate lock/build phases, reviewable lock directories, and current sandbox limitations; https://ocaml.org/manual/5.5/moduleexamples.html and https://dune.readthedocs.io/en/stable/explanation/package-management.html, accessed 2026-08-09. |
| R138 | Swift language access control and SwiftPM dependency resolution: distinct modules/files/packages, package visibility, and root-project `Package.resolved` behavior; https://docs.swift.org/swift-book/documentation/the-swift-programming-language/accesscontrol/ and https://docs.swift.org/swiftpm/documentation/packagemanagerdocs/resolvingpackageversions/, accessed 2026-08-09. |
| R139 | Zig 0.15.2 compilation model and build-system guide: build-injected named module graphs, root source files, cross-compilation, generated inputs, caching, and explicit system-library tradeoffs; https://ziglang.org/documentation/0.15.2/#Compilation-Model and https://ziglang.org/learn/build-system/, accessed 2026-08-09. |
| R140 | Java SE 25 Language Specification chapter 7: packages, named modules, requires/transitive dependencies, exports, opens, services, and host-observable resolution boundaries; https://docs.oracle.com/javase/specs/jls/se25/html/jls-7.html, accessed 2026-08-09. |
| R141 | Go Modules Reference: module/package/version separation, minimal version selection, major-version paths, `go.sum`, checksum transparency, vendoring, workspaces, and network/offline controls; https://go.dev/ref/mod, accessed 2026-08-09. |
| R142 | Cargo dependency-resolution reference: lockfiles, duplicate versions, feature unification, resolver versions, frozen mode, yanks, and overrides; https://doc.rust-lang.org/cargo/reference/resolver.html, accessed 2026-08-09. |
| R143 | Bazel hermeticity and module lockfile documentation: tool/input isolation, action graphs, remote-input and negative-lookup hashes, extension inputs, and platform-specific locked outputs; https://bazel.build/concepts/hermeticity and https://bazel.build/external/lockfile, accessed 2026-08-09. |
| R144 | NixOS reproducible-build guidance and the 2025 large-scale Nix reproducibility study: content-addressed derivation inputs, sandboxing, rebuild verification, and measured remaining nondeterminism; https://reproducible.nixos.org/ and https://arxiv.org/abs/2501.15919, accessed 2026-08-09. |
| R145 | Stack Overflow 2025 Developer Survey admired-language results: Rust 72%, Gleam 70%, Elixir 66%, and Zig 64%; an adoption signal rather than module-system evidence; https://survey.stackoverflow.co/2025/technology/, accessed 2026-08-09. |
| R146 | RepoExec context study and ICML 2025 repository-task benchmark generation: cross-file dependency context materially affects repository-level code generation, while benchmark environment and repository distribution affect external validity; https://arxiv.org/abs/2406.11927 and https://proceedings.mlr.press/v267/vergopoulos25a.html, accessed 2026-08-09. |
| R147 | Dunfield and Krishnaswami, *Complete and Easy Bidirectional Typechecking for Higher-Rank Polymorphism*, plus the Rust Reference coercion-site contract: synthesize/check boundaries, predictable annotations, and bounded expected-type propagation; https://arxiv.org/abs/1306.6032 and https://doc.rust-lang.org/reference/type-coercions.html, accessed 2026-08-09. |
| R148 | Rust Reference constant evaluation and Zig compile-time evaluation quota documentation: finite target-defined const subsets, cycles and errors, and explicit evaluator resource limits; https://doc.rust-lang.org/reference/const_eval.html and https://ziglang.org/documentation/master/#setEvalBranchQuota, accessed 2026-08-09. |
| R149 | Maranget, *Warnings for Pattern Matching*, and the rustc usefulness implementation guide: shared usefulness foundations for redundancy and exhaustiveness plus production complexity warnings; https://www.cambridge.org/core/services/aop-cambridge-core/content/view/3165B75113781E2431E3856972940347/S0956796807006223a.pdf/warnings-for-pattern-matching.pdf and https://rustc-dev-guide.rust-lang.org/pat-exhaustive-checking.html, accessed 2026-08-09. |
| R150 | Oxide, Swift ownership declarations, Hylo bindings, and Koka effects: formal Rust-like ownership, consuming and borrowing values, mutable-value access candidates, and row-polymorphic effect alternatives; https://arxiv.org/abs/1903.00982, https://docs.swift.org/swift-book/documentation/the-swift-programming-language/declarations/, https://hylo-lang.org/docs/user/language-tour/bindings/, and https://koka-lang.github.io/koka/doc/book.html, accessed 2026-08-09. Hylo and Koka remain research-language evidence rather than production authority. |
| R151 | Swift library evolution and GHC separate compilation: public module interfaces, resilience tradeoffs, imported-entity fingerprints, and the separation of public semantic facts from compiler-private caches; https://www.swift.org/blog/library-evolution/ and https://ghc.gitlab.haskell.org/ghc/doc/users_guide/separate_compilation.html, accessed 2026-08-09. |
| R152 | Cytron et al. SSA construction, LLVM LangRef, and MLIR LangRef/bytecode: dominance, verifier obligations, operation results, block arguments versus phi nodes, hierarchical IR, and explicit dialect-version upgrade requirements; https://www.cs.utexas.edu/~pingali/CS380C/2007fa/papers/ssaCytron.pdf, https://llvm.org/docs/LangRef.html, https://mlir.llvm.org/docs/LangRef/, and https://mlir.llvm.org/docs/BytecodeFormat/, accessed 2026-08-09. |
| R153 | LSP 3.18, stable MCP 2025-11-25 tools and authorization, SARIF 2.1.0, and OpenTelemetry Trace 1.59.0: complementary editor, tool, analysis-result, trace, validation, audit, and untrusted-annotation precedents; https://microsoft.github.io/language-server-protocol/specifications/lsp/3.18/specification/, https://modelcontextprotocol.io/specification/2025-11-25/server/tools, https://www.oasis-open.org/standard/sarif-v2-1-0/, and https://opentelemetry.io/docs/specs/otel/trace/, accessed 2026-08-09. |
| R154 | CakeML, CompCert, and the WebAssembly reference interpreter: executable and mechanized semantics, verified compilation scope, self-bootstrap, clarity-first reference execution, and explicit proof-boundary limitations; https://cakeml.org/, https://compcert.org/compcert-C.html, and https://github.com/WebAssembly/spec/tree/main/interpreter, accessed 2026-08-09. |
| R155 | Current WebAssembly Component Model/WIT and OCI Image/Distribution material: interface-defined composition, Canonical ABI/WASI version sensitivity, content-addressed artifacts, and transport distinct from semantics; https://component-model.bytecodealliance.org/design/wit.html and https://opencontainers.org/, accessed 2026-08-09. |
| R156 | Rust and Go bootstrap documentation: practical staged compilers, prior-version seed requirements, cross-bootstrap paths, and the distinction between operational portability and bootstrap trust; https://rustc-dev-guide.rust-lang.org/building/bootstrapping/what-bootstrapping-does.html and https://go.dev/doc/install/source, accessed 2026-08-09. |
| R157 | Wheeler, *Fully Countering Trusting Trust through Diverse Double-Compiling*, and Reproducible Builds time/path guidance: explicit DDC assumptions, bitwise comparison, normalized time, and build-path control; https://arxiv.org/abs/1004.5548, https://reproducible-builds.org/docs/source-date-epoch/, and https://reproducible-builds.org/docs/build-path/, accessed 2026-08-09. |
| R158 | TUF latest stable specification, SLSA 1.2, SPDX 3.0.1, and Sigstore verification: complementary update metadata, verified provenance, software bill of materials, signature/transparency, and policy-verification layers; https://theupdateframework.github.io/specification/latest/, https://slsa.dev/spec/v1.2/, https://spdx.github.io/spdx-spec/v3.0.1/scope/, and https://docs.sigstore.dev/cosign/verifying/verify/, accessed 2026-08-09. |
| R159 | ANVL `type-system-001` research matrix and primary sources: bidirectional typing, Damas-Milner, Local Type Inference, OutsideIn(X), Swift/Kotlin/Rust/C#/Scala/GHC/OCaml production behavior, Mairson complexity, typed-hole/error-recovery work, GHC/Swift interfaces, stable rustc hashing, type-constrained generation, and provisional 2026 partial-program/type-slicing work; full URLs, pins, scoped findings, cautions, frozen holdouts, and executable results are in `experiments/type-system-001/research.json` and `spec/decisions/0018-bounded-bidirectional-type-frontier.md`, accessed 2026-08-10. |
| R160 | ANVL `obligation-identity-001` research matrix and primary sources: PCC, Lean, CompCert, translation validation, in-toto/DSSE/SLSA, RATS, W3C VC/PROV, Macaroons, TUF, OCI, Nix, Dhall, CID, Git, Unison, rustc/GHC fingerprints, Swift evolution, SemVer, Scala capture checking, and Hazel; full URLs, pins, findings, cautions, frozen holdouts, executable model, and results are in `experiments/obligation-identity-001/research.json` and `spec/decisions/0020-layered-obligations-and-dual-semantic-identity.md`, accessed 2026-08-14. |
| R161 | Google Go team, *Why Go is an ideal language for AI-assisted software engineering*, 2026-08-11: official positioning around readability, fast compiler feedback, one cohesive toolchain, dependency security, compatibility, deployment, and profiling; https://developers.googleblog.com/why-go-is-an-ideal-language-for-ai-assisted-software-engineering/, accessed 2026-08-18. This is a current product and engineering baseline, not independent comparative evidence. |
| R162 | MoonBit, *Exploring the design of an AI-Native Language Toolchain* and *The future of programming languages in the era of LLM*, 2024: official designs and reported experiments for transformer-aware source structure, real-time syntax/semantic sampling, fast analysis, testing, security, and an integrated multi-target toolchain; https://www.moonbitlang.com/blog/moonbit-ai and https://www.moonbitlang.com/blog/ai-coding, accessed 2026-08-18. Reported gains remain scoped project evidence until independently reproduced. |
| R163 | Modular, *Translating to Mojo via AI Agents*, 2026-05-13, plus the official Modular skills repository: a version-matched skill bundle addresses sparse or stale model knowledge and supports reported migration and heterogeneous CPU/GPU workflows; https://www.modular.com/blog/translating-to-mojo-via-ai-agents and https://github.com/modular/skills, accessed 2026-08-18. Demonstrations and vendor/community measurements require fair reproduction before comparison claims. |
| R164 | Zhang et al., *SWE-AGI: Benchmarking Specification-Driven Software Construction with MoonBit in the Era of Autonomous Agents*, arXiv:2602.09447, 2026 preprint: specification-driven 1,000-10,000-line construction tasks in a young ecosystem expose long-horizon correctness and code-reading bottlenecks; https://arxiv.org/abs/2602.09447. It is an agent benchmark, not evidence that one language is generally superior. |
| R165 | TypeScript language-service and tsserver project documentation: incremental program state, editor services, and a stable protocol are an adoption baseline for interactive tooling; https://github.com/microsoft/TypeScript/wiki/Using-the-Language-Service-API and https://github.com/microsoft/TypeScript/blob/main/src/server/protocol.ts, accessed 2026-08-18. Protocol availability does not establish semantic authority, safety, or cross-language productivity. |
| R166 | Kotlin official 2026 toolchain strategy, alpha LSP, portable Agent Skills, and 105-task repository benchmark, plus .NET's official cross-agent skills and production Agent Skills API: open semantic tooling, version-matched progressive guidance, machine-readable API documentation, approvals, and no-skill evaluation are current adoption baselines; source pins and cautions are in `research/ai-native-positioning-2025-2026.json`, accessed 2026-08-18. Alpha status and vendor measurements remain explicit. |
| R167 | Dart and Flutter official Agent Skills, experimental MCP server, and Dart 3.11 material: analyzers, fixes, symbols, docs, packages, tests, formatting, live applications, and runtime driving are exposed through progressive cross-agent interfaces; source pins, known web/input limits, and evidence status are in `research/ai-native-positioning-2025-2026.json`, accessed 2026-08-18. |
| R168 | Microsoft, *A 10x Faster TypeScript* (2025-03-11) and *Announcing TypeScript 7.0* (2026-07-08): the native compiler and language server report roughly 10x common-workload gains, validation over more than 20,000 tests and real projects, and fewer server failures and crashes; https://devblogs.microsoft.com/typescript/typescript-native-port/ and https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/, accessed 2026-08-18. These are first-party measurements with documented API and embedded-language gaps. |
| R169 | Spring's 2025-2026 agent benchmark, Spring Tools MCP, and Spring AI material: repository success must be separated from instruction adherence and code quality, while resolved framework, classpath, project, diagnostic, and quick-fix state can ground provider-neutral agents; source pins and the Java-framework versus language-authority boundary are in `research/ai-native-positioning-2025-2026.json`, accessed 2026-08-18. |
| R170 | Apple Xcode and Microsoft Visual Studio/C++ official 2025-2026 releases: agents increasingly build, test, consult platform docs, inspect devices, debug, profile, modernize, and review through first-party IDE operations; source pins and platform, vendor, account, and subscription limitations are in `research/ai-native-positioning-2025-2026.json`, accessed 2026-08-18. |
| R171 | Rails' current agent-acceleration positioning plus Symfony UX skills and Laravel Boost/AI material: conventions, concise full-stack code, version-aware guidance, framework docs, schema, logs, tests, and executable project tools are a mainstream framework baseline; source pins and the distinction between framework assistance, AI-application libraries, and language design are in `research/ai-native-positioning-2025-2026.json`, accessed 2026-08-18. No independent support for broad token-efficiency or maintainability claims was located. |
| R172 | Rust Foundation AI position and 2025 State of Rust survey, together with the PSF/JetBrains Python survey context: Rust and Python are strongly positioned for building AI systems and have large agent-tool ecosystems, but the frozen official-source search located no comparable first-party language-level AI-native coding claim; source pins and the scoped absence limitation are in `research/ai-native-positioning-2025-2026.json`, accessed 2026-08-18. |
| R173 | JetBrains MPS 2026.1 Projectional Agent Toolkit and the experimental ilo agent-only language: structured node/concept/reference operations and token-minimal machine-oriented source are serious opposing frontier candidates; https://blog.jetbrains.com/mps/2026/07/mps-2026-1-released/ and https://ilo-lang.ai/, accessed 2026-08-18. Neither establishes that ordinary readable source should be abandoned. |
| R174 | ANVL, `research/ai-native-positioning-2025-2026.json`: frozen 2025-01-01 through 2026-08-18 survey of twelve mainstream and four directly AI-forward ecosystems, with taxonomy, official-source pins, delivery state, measurements, limitations, ANVL owners, accepted-design retrospective, and reopen triggers. It is a comparison-floor record, not implementation, parity, superiority, or independent reproduction evidence. |
| R175 | Dijkstra, *Self-stabilizing Systems in Spite of Distributed Control* (EWD426, 1974), Lamport, *On Self-stabilizing Systems* (1974), and Li et al., *Pilot Execution* (NSDI 2026): convergence, closure, explicit assumptions, and current evidence that recovery paths themselves require adversarial testing; https://www.cs.utexas.edu/~EWD/transcriptions/EWD04xx/EWD426.html, https://www.microsoft.com/en-us/research/publication/self-stabilizing-systems/, and https://www.usenix.org/conference/nsdi26/presentation/li-zhenyu, accessed 2026-08-19. |
| R176 | Saltzer, Reed, and Clark, *End-to-End Arguments in System Design* (1984), and Milner, *Logic for Computable Functions: Description of a Machine Implementation* (1972): endpoint correctness and a small trusted acceptance kernel with extensible untrusted search; https://web.mit.edu/Saltzer/www/publications/endtoend/endtoendA4.pdf and https://www.research.ed.ac.uk/en/publications/logic-for-computable-functions-description-of-a-machine-implement/, accessed 2026-08-19. |
| R177 | Doyle, *A Truth Maintenance System* (1979), de Kleer, *An Assumption-based TMS* (1986), Garcia-Molina and Salem, *Sagas* (1987), and Randell, *System Structure for Software Fault Tolerance* (1975): explicit assumption dependencies, compensating long-lived work, and acceptance-tested alternates; https://www.csc2.ncsu.edu/faculty/jdoyle2/publications/, https://www.dekleer.org/Publications/An%20Assumption-Based%20TMS.pdf, https://sigmodrecord.org/1987/12/09/sagas/, and https://doi.org/10.1145/390016.808467, accessed 2026-08-19. |
| R178 | Cousot and Cousot (1977), Bancilhon and Spyratos (1981), Knuth (1968), and van Emden and Kowalski (1976): sound abstraction, view-update ambiguity, attribute dependencies, and declarative least-fixpoint semantics; https://www.di.ens.fr/~cousot/COUSOTpapers/POPL77.shtml, https://doi.org/10.1145/319628.319634, https://doi.org/10.1007/BF01692511, and https://www.doc.ic.ac.uk/~rak/papers/kowalski-van_emden.pdf, accessed 2026-08-19. |
| R179 | Armstrong, *Making Reliable Distributed Systems in the Presence of Software Errors* (2003), Candea et al., *Microreboot* (OSDI 2004), and Pike et al., *The Use of Name Spaces in Plan 9* (1992): isolated failure domains, reconstructible restart, and per-process resource views; https://erlang.org/download/armstrong_thesis_2003.pdf, https://www.usenix.org/conference/osdi-04/microreboot%E2%80%94technique-cheap-recovery, and https://9p.io/sys/doc/names.html, accessed 2026-08-19. |
| R180 | Parnas, *On the Criteria To Be Used in Decomposing Systems into Modules* (1972) and *Software Aging* (1994), plus Knuth, *Literate Programming* (1984): hiding change-prone decisions, planning renewal, and linking implementation to explanation; https://doi.org/10.1145/361598.361623, https://www.cs.kent.edu/~jmaletic/cs63902/Papers/Parnas94.pdf, and https://doi.org/10.1093/comjnl/27.2.97, accessed 2026-08-19. |
| R181 | Avizienis, *The N-Version Approach to Fault-Tolerant Software* (1985), and Knight and Leveson, *An Experimental Evaluation of the Assumption of Independence in Multiversion Programming* (1986): diversity may expose faults, but independently produced implementations still fail correlatively and agreement is not proof; https://doi.org/10.1109/TSE.1985.231893 and https://doi.org/10.1109/TSE.1986.6312924, accessed 2026-08-19. |
| R182 | Dennis and Van Horn, *Programming Semantics for Multiprogrammed Computations* (1966), and Erman et al., *The Hearsay-II Speech-Understanding System* (1980): explicit protected authority and shared-blackboard coordination, with the latter limited in ANVL to non-authoritative exploration; https://doi.org/10.1145/365230.365252 and https://mas.cs.umass.edu/Documents/Erman_Hearsay80.pdf, accessed 2026-08-19. |
| R183 | Futamura, *Partial Evaluation of Computation Process—An Approach to a Compiler-Compiler* (1971), and ANVL, `research/historical-concepts-2026.json`: specialization lineage plus the frozen source-by-source disposition, assumptions, failure modes, owners, tests, and claim boundaries for this audit; https://fi.ftmr.info/, accessed 2026-08-19. |
| R184 | Liskov and Zilles, *Programming with Abstract Data Types* (1974); Strom and Yemini, *Typestate* (1986); Lucassen and Gifford, *Polymorphic Effect Systems* (1988); Wadler, *Linear Types Can Change the World* (1990); Tofte and Talpin, region-based memory (1994/1997); Freeman and Pfenning, refinement types (1991); and Honda, session types (1993): user abstraction, stateful protocols, effects, resources, lifetime regions, refined values, and typed conversations. Exact URLs, findings, and original limits are in `research/recovered-ideas-portfolio-2026.json`, accessed 2026-08-20. |
| R185 | Sutherland, *Sketchpad* (1963); Engelbart, *Augmenting Human Intellect* (1962); Smith, *Pygmalion* (1975); Teitelbaum and Reps, Cornell Program Synthesizer (1981); Demers, Reps, and Teitelbaum, incremental attribute evaluation (1981); Kay, Smalltalk history (1993); Nelson, complex linked information (1965); and the Interlisp project history: constraints, examples, structured and incremental editing, live systems, linked provenance, correction, and human augmentation. Source pins and limitations are in the recovered-ideas record. |
| R186 | Turchin, supercompilation (1986); Taha and Sheard, typed staging (1997); Necula, proof-carrying code (1997); Morrisett et al., typed assembly language (1999); and Dennis, dataflow procedures (1974): whole-program transformation, explicit phases, consumer-checked evidence, type-preserving lowering, and dependency-visible execution. None establishes a production ANVL compiler strategy without bounded comparative evidence. |
| R187 | Pnueli, temporal logic (1977); Clarke and Emerson, finite model checking (1981); DeMillo, Lipton, and Sayward, mutation testing (1978); and Chen, Cheung, and Yiu, metamorphic testing (1998): trace properties, exhaustive finite exploration, adversarial test adequacy, and relational oracles. Each remains scoped by modeling, mutation, and relation validity. |
| R188 | Hewitt, Bishop, and Steiger, actors (1973); Hoare, CSP (1978); Chandy and Lamport, distributed snapshots (1985); Gelernter, Linda (1985); Caspi et al., Lustre (1987); and Gray and Cheriton, leases (1989): alternative concurrency, reactive, observation, coordination, and expiring-rights mechanisms. The portfolio preserves their ordering, failure, timing, resource, and authority cautions. |
| R189 | Baker, real-time collection (1978); Driscoll et al., persistent data structures (1989); Atkinson et al., orthogonal persistence (1983); Liedtke, microkernels (1995); Engler, Kaashoek, and O'Toole, exokernels (1995); Wahbe et al., software fault isolation (1993); and Bershad et al., SPIN (1995): bounded reclamation, version retention, persistence, small mechanism kernels, application policy, and confined extension. These are competing scoped mechanisms, not one mandatory ANVL runtime. |
| R190 | Codd, relational data independence (1970); Reed, multiversion naming (1978); Blakeley, Larson, and Tompa, incremental materialized views (1986); Snodgrass, temporal query (1984); Zloof, query by example (1975); and Mohan et al., ARIES (1992): logical independence, immutable versions, delta maintenance, explicit time, example interfaces, and crash recovery. The exact storage, evolution, ambiguity, recovery, and complexity limits are in the portfolio. |
| R191 | McCarthy, Advice Taker (1959); Minsky, frames (1974); Mitchell, Keller, and Kedar-Cabelli, explanation-based generalization (1986); Brooks, layered control (1986); Ashby, requisite variety (1956); Samuel, checkers learning (1959); and Mitchell, version spaces (1977): explicit premises, typed contexts, explanation-derived reuse, layered competencies, response coverage, bounded learning, and visible ambiguity. ANVL extracts these under deterministic authority and adversarial evaluation rather than reviving unrestricted symbolic or autonomous systems. |
| R192 | Parnas, program families (1976); Kiczales, open implementation (1991); and Landauer, information erasure and physical irreversibility (1961): precise common branch points, constrained policy interfaces, and the long-horizon cost of information loss. Program-family and policy mechanisms require real variants; software rollback does not prove physical reversible-computing efficiency. |
| R193 | ANVL, `research/recovered-ideas-portfolio-2026.json`: frozen broad audit of fifty-one ideas, fifty-three primary or authoritative sources, ten disciplines, thirteen synthesized experiments, conservative baselines, owners, success evidence, kill criteria, and explicit no-Core-0 boundary, 2026-08-20. It is a governed possibility radar, not implementation, promotion, novelty, completeness, or superiority evidence. |
| R194 | NASA JPL, *SpaceWasm*, commit `b1095590d32f7d18f5f03b77be511dbbaeb1a539`: a WebAssembly 1.0 interpreter intended for onboard spacecraft, with fixed embedding imports, streaming validation, deterministic interpreter-allocation constraints, resource-aware sandboxing, spectests, fuzzing, and CoreMark regression tracking; https://github.com/nasa/spacewasm, accessed 2026-08-31. The project is evidence for a constrained portable execution experiment, not proof of flight heritage, certification, arbitrary-ISA equivalence, safe upload, or ANVL suitability; its pinned README says the planned ground `spacewasm-check` resource tool is not yet developed and documents restricted proposal support plus verifier-dependent unsafe regions. |

## 74. v0.3.1 decisions

| Decision | Status |
| --- | --- |
| One specification graph, not two editable authorities | Normative |
| Domain-separated semantic hashes pinned to edition/rules/configuration | Normative |
| Explicit complete operator matrix | Normative Core-0 |
| Finite explicitly typed constants | Normative Core-0 |
| Bounded parser/agent analysis with completeness metadata | Normative |
| ResourceAbort separated from panic and explicit fallible allocation | Normative Core-0 |
| Independent semantic oracle before M2 conformance | Normative development gate |
| Strict provenance before raw pointers/FFI | Normative future-feature gate |
| Memory-model/formalization gate before stable concurrency | Normative future-feature gate |
| Semantic/feature-sensitive testing, not raw counts | Normative conformance policy |
| SLSA provenance plus TUF-style update trust | Normative registry direction |
| Native ABI remains unstable and resilience is separate | Normative compatibility policy |

## 75. Final readiness statement

The v0.3.1 hardening release removes the identified critical design ambiguities without expanding Core-0 into the deferred feature set. It is ready to drive M0 and staged M1 implementation. The project still does not claim that prose, one interpreter, one backend, self-hosting, or agent consensus proves correctness. Conformance and promotion follow the authority graph, independent semantics, executable obligations, adversarial testing, formal gates, target evidence, and human governance.



## Part XIII - Semantic Migration, Lean Runtime, Domain Qualification, and Adoption

## 76. Strategic product thesis

ANVL is both a programming language and a modernization platform. New projects should receive a coherent, safe, fast toolchain; existing projects should be able to adopt ANVL through interoperable modules, components, services, and mechanically assisted migration rather than a mandatory rewrite. Broad domain ambition is implemented through evidence-qualified capability packs over a small core, not by placing every domain feature into the language grammar.

The product promise is four-dimensional:

```text
small enough to fit constrained systems
fast enough for systems and application workloads
simple enough to learn, build, inspect, and operate
capable enough to scale from scripts to critical components
```

No one metric may erase the others. The laboratory and release process retain Pareto frontiers for runtime, compiler, usability, portability, safety, migration, and ecosystem cost.

## 77. Semantic translation architecture

```text
C / C++ / Rust / Go / Zig / JavaScript / TypeScript
Python / Ruby / Java / C# / Swift / Kotlin / other sources
                         -> source-language frontend
                         -> Foreign Semantic Graph (FSG)
                         -> mapping manifest and unresolved obligations
                         -> checked adapters and foreign boundaries
                         -> ANVL Typed Semantic Graph
                         -> Core SSA and target backends
```

The FSG preserves source-language meaning before the translator attempts to express the program in safe ANVL. It records evaluation order, source types, dynamic behavior, ownership and lifetime facts where known, exceptions or error paths, concurrency behavior, foreign effects, and source provenance. It is not a claim that all foreign programs can be made safe automatically.

| Status | Meaning |
| --- | --- |
| exact | Direct semantic preservation for the declared subset |
| adapter | Generated bridge code is required |
| checked | A runtime or boundary check preserves the target guarantee |
| foreign | The operation remains governed by source-language semantics |
| unsafe_obligation | A safety obligation remains explicit and unresolved |
| manual_choice | Several translations have different behavior or APIs |
| unsupported | No honest translation currently exists |

| Rule | Requirement |
| --- | --- |
| MIG-001 | Automated or agent-assisted translation MUST first preserve source-observable behavior and declared compatibility before safety lifting, idiomatization, or optimization. |
| MIG-002 | Each supported source-language frontend MUST lower into a versioned Foreign Semantic Graph that records source constructs, evaluation order, types, lifetime and ownership facts, foreign effects, unresolved semantics, and source provenance before ANVL elaboration. |
| MIG-003 | Every translated construct MUST be classified as exact, adapter, checked, foreign, unsafe_obligation, manual_choice, or unsupported. Unsupported or unresolved constructs MUST NOT be silently guessed. |
| MIG-004 | Every generated ANVL node, adapter, and boundary MUST retain source span or symbol identity, mapping rule, source and target tool versions, and migration-manifest identity sufficient for audit and rollback. |
| MIG-005 | Mechanical translation, compatibility verification, safety lifting, idiomatization, and optimization MUST be separate reviewable stages with separate evidence. |
| MIG-006 | A behavior-preservation claim MUST use source-versus-target differential tests or an independent oracle that covers return values, failures, effects, external I/O, explicitly observable resource contracts, and supported target platforms. |
| MIG-007 | Mixed-language repositories and incremental module replacement MUST be supported as valid stable adoption states. A complete rewrite MUST NOT be required before a project receives value. |
| MIG-008 | Foreign semantics MUST remain explicit at boundaries and MUST NOT silently weaken the guarantees of safe ANVL. Safety may be claimed only after obligations are discharged or guarded by checked adapters. |
| MIG-009 | A tool MUST NOT claim lossless round-trip translation unless both directions preserve the defined source and target semantics for the stated subset. Otherwise it reports directional fidelity, retained foreign behavior, and known losses. |
| MIG-010 | A migration plan MUST select whole-program, subsystem, or incremental strategy from coupling, test independence, release constraints, platform coverage, and rollback evidence rather than treating one strategy as universally superior. |
| MIG-011 | A large migration SHOULD use implementation-language-independent tests, a pilot slice, separate implementer and adversarial-review contexts, and process-level fixes for recurring defect classes. |
| MIG-012 | A source-language feature that would force pervasive foreign semantics into the ANVL core MUST remain in an explicit interop domain, foreign type, or adapter unless separately admitted through the language-design process. |


## 78. Migration workflow and review model

The default migration pipeline separates concerns that are too risky to combine:

```text
0. Inventory source semantics, tests, platforms, ABI boundaries, and release constraints.
1. Write a machine-readable porting map and lifetime/ownership obligation table.
2. Translate a small pilot slice and verify the process before scaling.
3. Perform a behavior-preserving mechanical translation.
4. Drive compilation and compatibility failures to zero using bounded work queues.
5. Run source-versus-target tests on every supported platform.
6. Lift explicit foreign and unsafe obligations into safe ANVL abstractions where evidence permits.
7. Refactor into idiomatic ANVL without changing validated behavior.
8. Optimize only after compatibility and safety gates pass.
9. Cut over with rollback, provenance, and retained source mappings.
```

Bun’s 2026 Rust rewrite is a useful process precedent: it used a mechanical port, explicit mapping and lifetime artifacts, an implementation-language-independent test suite, pilot files, separate adversarial reviewers, and full Windows/macOS/Linux x86-64/ARM64 validation before release claims. ANVL adopts the process lessons, not the claim that every project should use an all-at-once rewrite. C2Rust reinforces the distinction between functionality-preserving translation and later safety work. [R103] [R104]

The migration planner evaluates coupling, test independence, release cadence, temporary adapter cost, team capacity, and rollback. A tightly coupled runtime with a language-independent test suite may justify a coordinated rewrite; most enterprises will prefer incremental module replacement.

## 79. Interoperability and ecosystem bridges

ANVL supports coexistence before replacement:

- C and system ABI bindings for native libraries and operating systems;
- generated C++ semantic adapters where the supported subset is understood;
- Rust bindings through C/component boundaries initially, with richer mapping only after provenance and ownership rules mature;
- JavaScript/TypeScript and browser interop through WebAssembly Components and explicit host bindings;
- Python and native-array bridges for AI/ML and data workloads;
- JVM, .NET, Swift/Objective-C, and Kotlin/Java adapters for enterprise and mobile integration;
- process, RPC, database, and schema interfaces when in-process semantic mapping is too costly or unsafe.

Swift demonstrates gradual C++ integration and stronger safe-interoperability modes. Carbon demonstrates why deep C++ interop must operate at the semantic level rather than pretending an ABI is enough. ANVL takes the incremental-adoption lesson while keeping foreign semantics explicitly fenced from the safe core. [R105] [R106]

Portable public boundaries SHOULD prefer typed WebAssembly Component interfaces where their capability and performance model fits. Components permit independently implemented modules to communicate through canonical typed contracts without requiring every participant to share one runtime. [R110]

## 80. Lean runtime and anti-bloat standard

ANVL runtime services are layered and selected by reachability and explicit capabilities:

```text
core             values, control, Option/Result, fixed storage, target primitives
alloc            Box, dynamic collections, allocator interfaces
platform         paths, files, clocks, environment, processes
async            structured tasks, cancellation, reactor/executor interfaces
managed          explicit managed graph storage
full-application selected platform, async, managed, network, observability, and UI layers
```

| Rule | Requirement |
| --- | --- |
| LEAN-001 | An artifact MUST include only runtime services reachable from its program and selected capabilities, except for explicitly declared baseline support. |
| LEAN-002 | Garbage collection, async scheduling, reflection metadata, networking, TLS, Unicode databases, dynamic loading, and platform services MUST NOT be linked merely because the language supports them. |
| LEAN-003 | The core profile MUST support execution without an operating system, allocator, scheduler, network, dynamic loader, or mandatory initialization runtime. |
| LEAN-004 | Each supported profile and target MUST maintain representative binary size, startup, peak and idle memory, stack, clean-build, incremental-build, link-time, package-size, and runtime-dependency baselines. |
| LEAN-005 | An unexpected footprint or feedback-latency regression above a versioned budget MUST fail the release gate or receive explicit evidence-backed approval. |
| LEAN-006 | The toolchain MUST provide machine-readable and human-readable attribution for binary size, runtime inclusion, generic duplication, allocation, startup, and major compile-time costs. Always report distinct generic copy counts per definition; warn when the program total passes 10,000. Count before layout sharing or lazy code generation, identically in every mode. Decision 0050. |
| LEAN-007 | Generic specialization, monomorphization, metadata, and helper generation MUST use explicit sharing and deduplication policies that balance performance and code size under the selected objective. Generic instantiations share machine code exactly when their per-function layout keys match: size, alignment, niche and enum-layout facts, calling-convention class, and only the copy, move and drop routines the body uses. The generic calling convention depends only on layout; medium and large values are passed by address. Sharing is invisible to programs and applies in every mode from its implementation. LLVM release explicitly enables MergeFunctions. Use forwarding thunks unless function values from different instantiations are guaranteed incomparable. Decision 0050. |
| LEAN-008 | Every language or toolchain feature proposal MUST report new syntax, semantic concepts, feature interactions, diagnostics, compiler states, migration effects, teaching cost, and what existing mechanism it replaces or why a new mechanism is necessary. |
| LEAN-009 | An ordinary project MUST be buildable, testable, formatted, linted, documented, and packaged with the first-party toolchain without requiring an external build system. |
| LEAN-010 | A release artifact SHOULD be self-contained or declare every runtime dependency and MUST support removing optional metadata and facilities without changing program semantics. |


Embedded Rust’s `no_std` split and Embedded Swift’s bare-metal, small-artifact direction are important precedents: a language can retain safety and high-level expression without imposing a large operating-system runtime on every program. [R107] [R108]

The release benchmark corpus includes at least:

```text
empty freestanding artifact
embedded interrupt or MMIO sample
hello-world CLI
JSON CLI
minimal HTTP service
browser Wasm component
mobile native bridge sample
tensor/vector kernel
self-hosted compiler component
critical no-panic bounded-resource component
```

For each artifact, CI records binary and package size, startup, peak and idle memory, stack, clean and incremental build time, link time, runtime dependencies, and target-specific differences. Baselines are empirical; once frozen for a release line, regressions require explicit approval.

The first-party toolchain exposes commands such as:

```text
anvl size --explain
anvl build --why-runtime managed
anvl build --why-symbol <symbol>
anvl profile compiler
```

These reports identify runtime tiers, standard-library modules, generic instantiations, metadata, Unicode tables, TLS/network stacks, and application code that contribute to cost.

## 81. Domain capability packs

A small core can serve many domains when domain intent is retained in libraries, schemas, tools, and staged IR rather than prematurely lowered to generic loops or foreign calls.

| Pack | Intended proof surface |
| --- | --- |
| Freestanding / Embedded | No mandatory OS or allocator, fixed layouts, MMIO, interrupts, linker sections, C/HAL interop |
| Operating System / Runtime | Strict provenance, allocators, atomics, page/address types, architecture intrinsics, freestanding support |
| IoT / Edge | Embedded base, networking, cryptography, OTA updates, power and resource budgets |
| Web Backend | Structured async I/O, HTTP, TLS, databases, serialization, observability, deployment |
| Web Frontend | Small Wasm, JavaScript/DOM bindings, source maps, code splitting, fast rebuild and hot reload |
| Mobile | AOT, Swift/Objective-C and Kotlin/Java bridges, native UI integration, packaging and debugging |
| AI / ML / HPC | Tensor and shape semantics, autodiff, vectorization, accelerators, Python/native-array interop |
| Enterprise / Business | LTS, policy, offline builds, provenance, migration, decimal and durable schema support |
| Startup Application | Scaffolding, fast feedback, deployment defaults, small operational footprint |
| Data / Analytics | Columnar values, streaming, query dialects, database and Python interoperability |
| Graphics / Games / Media | SIMD, GPU, real-time policies, asset pipelines, audio/video and platform APIs |

| Rule | Requirement |
| --- | --- |
| DOMAIN-001 | A domain MUST NOT be advertised as supported until it has a versioned capability pack, reference application, maintained target matrix, conformance tests, debugging and profiling experience, documentation, and named maintainers. |
| DOMAIN-002 | Domain support SHOULD be implemented through libraries, runtime modules, target descriptors, dialects, adapters, and tooling. A semantic-core addition requires evidence that these layers are insufficient. |
| DOMAIN-003 | Each domain pack MUST declare required profiles, capabilities, effects, runtime tiers, targets, FFI or unsafe surface, package dependencies, resource expectations, portability limits, and support status. |
| DOMAIN-004 | Domain operations such as tensors, queries, user interfaces, streams, and data-parallel kernels SHOULD preserve high-level intent through dialect lowering until target-specific optimization decisions are justified. |
| DOMAIN-005 | Domain packs MUST communicate through canonical typed interfaces rather than embedding one domain runtime into every program. |
| DOMAIN-006 | The project MAY target broad applicability but MUST qualify one domain at a time and MUST NOT equate syntactic expressibility with production readiness. |


MLIR’s existing tensor, shape, linalg, vector, sparse-tensor, GPU, architecture, quantization, and transformation dialects are useful lowering infrastructure for domain packs. ANVL treats those dialects as implementation assets, not evidence that every corresponding domain is already supported. [R109]

## 82. Startup and enterprise adoption contracts

| Audience | Default promise |
| --- | --- |
| Startup | One installation, one manifest, one lockfile, fast incremental feedback, strong defaults, simple local run/test/deploy, small production artifact, and escape hatches |
| Enterprise | LTS editions, automated migration, mixed-language repositories, offline/vendor workflows, policy and capability enforcement, provenance, signed updates, audit reports, maintained targets, and explicit compatibility classifications |

| Rule | Requirement |
| --- | --- |
| ADOPT-001 | The default startup workflow MUST minimize time from installation to running, testing, and deploying a useful application while retaining explicit escape hatches. |
| ADOPT-002 | The enterprise contract MUST include LTS editions, deterministic migration, offline and vendored builds, policy enforcement, provenance, signed updates, mixed-language repositories, audit reports, and maintained target support. |
| ADOPT-003 | The first-party toolchain MUST provide install or doctor, new, build, run, check, test, bench, format, lint, document, migrate, audit, profile, package, and deployment hooks with stable machine-readable output. |
| ADOPT-004 | Adoption milestones MUST produce value before full migration through interoperable libraries, components, services, or modules. |
| ADOPT-005 | Startup and enterprise pilots MUST measure time-to-first-run, first-test, first-deploy, incremental feedback, artifact size, operational dependencies, migration effort, review burden, and defect rate. |
| ADOPT-006 | Stable adoption promises MUST state source, semantic, component, native ABI, package, edition, profile, and target compatibility separately. |
| ADOPT-007 | Each stable profile and domain pack MUST include an end-to-end tutorial, migration guide, diagnostic examples, production deployment guide, and support and deprecation policy. |
| ADOPT-008 | Projects MUST be able to consume and expose canonical interfaces without adopting the entire ANVL runtime or package ecosystem. |


The startup reference workflow is intentionally compact:

```text
anvl doctor
anvl new service
anvl run
anvl test
anvl deploy --target <declared-target>
```

The enterprise workflow adds policy and evidence rather than a second language:

```text
anvl audit --policy organization.toml
anvl build --offline --reproducible
anvl migrate plan --from <language-or-edition>
anvl evidence verify
anvl package verify-update-metadata
```

Adoption is not declared successful because a demo compiles. Pilot evidence includes onboarding time, incremental feedback, deployment footprint, mixed-language boundary burden, migration and review effort, escaped defects, supportability, and upgrade behavior.

### 82.1 Competitive innovation ratchet and public claims

Current leaders are a moving adoption floor, not a feature shopping list or a
substitute for first-principles design. A material developer-facing capability
is reviewed at three distinct levels:

| Level | Required question |
| --- | --- |
| Parity target | What complete current workflow must ANVL match for users to consider the capability credible? |
| Advantage hypothesis | On which named dimensions could ANVL measurably improve the verified end-to-end outcome without hiding regressions? |
| Frontier candidate | What serious first-principles or synthesized approach could raise the ceiling rather than copy the baseline? |

The initial dated floor is deliberately plural. It is refreshed rather than
treated as a permanent ranking:

| Baseline | Documented floor | ANVL response target |
| --- | --- | --- |
| Go | Readable conventional code, fast correction, a cohesive first-party toolchain, compatibility, dependency security, profiling, and simple deployment [R161] | Match the low-friction end-to-end workflow; test whether exact semantic context, verified changes, capability-aware review, and replay improve correctness and review cost |
| Rust and rust-analyzer | Strong compile-time safety, actionable compiler feedback, and mature incremental semantic tooling [R66] [R94] [R126] | Match credible safety and editor feedback; test cross-lifecycle effects, obligations, capability lineage, and explainable verified repair without importing avoidable complexity |
| TypeScript | Fast incremental editor services, broad tool integration, and a native compiler/language server with published project-scale speed, reliability, and memory work [R165] [R168] | Match interactive usability, scale, and coexistence; add exact authority, snapshot, completeness, and transaction preconditions that do not depend on hidden session state |
| MoonBit | An explicitly AI-native integrated toolchain with reported real-time syntax/semantic sampling, testing, security, and multi-target work [R162] [R164] | Match bounded compiler-active assistance; test typed semantic slices, deterministic validation, explicit authority, model-independent replay, and honest whole-system cost |
| Mojo | Familiar migration path, heterogeneous performance targets, and version-matched coding-agent skills that repair sparse or stale model knowledge [R163] | Match approachable agent onboarding and migration; test provider-neutral generated guidance, verified semantic migration, capability safety, and multi-profile portability |
| Kotlin and .NET | Open semantic tooling, portable version-matched Agent Skills, machine-readable documentation, repository-level evaluation, controlled execution, and no-skill baselines [R166] | Generate guidance and docs from authority; measure them across agent families against no-skill controls; keep all underlying tools deterministic and independently usable |
| Java/Spring and PHP frameworks | Framework-, build-, version-, schema-, log-, test-, and quick-fix-aware semantic grounding plus mature libraries for building agent applications [R169] [R171] | Match useful framework and domain context through typed capability packs without confusing framework knowledge or AI libraries with language authority |
| Dart/Flutter and Swift/Xcode | Build, test, documentation, package, live-runtime, device, and application inspection available inside agent workflows [R167] [R170] | Provide capability-gated, replayable runtime evidence linked to exact source snapshots while remaining editor, provider, OS, and target neutral |
| C/C++ and Visual Studio | Large-project modernization, builds, tests, debugger, profiler, and review operations exposed to agents [R170] | Match the full engineering loop; test whether safe defaults, explicit effects, and verified mixed-language migration reduce the unsafe search and review burden |
| Ruby/Rails | Convention over configuration and concise full-stack source are now explicitly sold as keeping agent output coherent and reviewable [R171] | Use evidence-qualified, machine-checkable domain-pack conventions; measure total verified task and maintenance cost rather than source tokens alone |
| Python and Rust ecosystem positions | Major AI application and infrastructure ecosystems with broad agent-tool use, but building AI software is not the same claim as reliable AI-assisted authoring [R172] | Match library reach, approachability, safety, and interoperability while keeping application-building, coding-assistance, and language-design evidence separate |
| MPS and ilo frontier controls | Structured model operations at one pole and agent-only token-minimal source at the other [R173] | Test source-preserving structural edits and compact task-specific semantic views; decline machine-only source unless whole-task evidence beats readable source without human, safety, or maintenance regressions |

This table records targets, not current ANVL parity. A similarly named feature
does not count as a match. Installation, learning, editing, checking, testing,
debugging, dependency management, security, packaging, deployment, migration,
operations, and failure recovery are part of the comparison whenever the
baseline supplies them.

The complete dated record is `research/ai-native-positioning-2025-2026.json`.
It separates language design, compiler or semantic services, agent integration,
AI-application libraries, marketing, delivered state, measurement, limitations,
and roadmap ownership for twelve mainstream and four directly AI-forward
ecosystems. A scoped failure to locate a first-party claim is never treated as
proof that the claim or capability does not exist.

Across the survey, the market direction is more specific than the phrase
`AI-native` suggests:

| Current pattern | ANVL bar beyond simple parity |
| --- | --- |
| Expose compilers, language servers, builds, tests, docs, debuggers, profilers, and runtime state to agents | One authority-linked operation surface with bounded results, snapshot preconditions, capability grants, receipts, replay, and ordinary human or script access |
| Publish portable, version-matched Agent Skills | Generate skills from authority, detect edition mismatch, progressively disclose context, support several agent families, and test accuracy and cost against a no-skill baseline |
| Accelerate project-scale semantic feedback | Hold latency and memory budgets while reporting completeness, invalidation cause, and exact snapshot identity |
| Benchmark repository-level tasks | Freeze correctness oracles, tools, agents, cost, hardware, failures, security, maintainability, and review burden; require reproduction before broad claims |
| Ground agents in live applications and framework state | Make every observation and action capability-scoped, data-boundary-aware, attributable, and reproducible where the environment permits |
| Market concise or conventional source as agent-friendly | Measure total verified task tokens and maintenance outcomes; compare readable source plus compact semantic views against machine-only source |
| Build AI applications in the language | Report this as ecosystem capability, never as evidence that agents author the language reliably |

| Public claim state | Minimum meaning |
| --- | --- |
| Design target | Governed intent with named evidence and implementation gates; not yet delivered |
| Implemented | The bounded capability exists and passes its declared conformance checks |
| Measured | A frozen reproducible experiment reports successes, failures, cost, scope, and limitations |
| Independently reproduced | A genuinely independent person or organization reproduces the scoped result |
| Pilot validated | Named representative users complete the declared workflow under a recorded protocol |
| Production validated | Maintained real deployments provide the declared reliability, security, support, upgrade, and operational evidence |

| Rule | Requirement |
| --- | --- |
| ADOPT-009 | Current comparison floor. Before designing, promoting, or publicly positioning a material developer-facing capability, the project MUST record the strongest relevant current mainstream and directly AI-oriented comparators, exact versions and access dates, evidenced strengths and limits, ANVL's current status, and the milestone responsible for closing or deliberately declining each material gap. The record is refreshed before its experiment and public preview and whenever a comparator materially changes. |
| ADOPT-010 | Parity, advantage, frontier. Each such review MUST define an end-to-end parity target, at least one falsifiable beyond-baseline advantage hypothesis, a conservative control, and at least one serious first-principles or synthesized candidate. A competitor feature is not copied into Core or a stable profile without passing the ordinary constitution, cost, migration, and promotion gates. |
| ADOPT-011 | End-to-end parity. A similarly named feature, compiling demo, or isolated microbenchmark MUST NOT establish parity. Applicable installation, learning, editing, checking, testing, debugging, dependency, security, packaging, deployment, migration, operation, support, and recovery work is measured through a useful verified outcome. |
| ADOPT-012 | Fair and fresh comparison. Cross-language evidence MUST pin toolchains, agents, prompts or policies, tasks, correctness oracles, dependencies, targets, hardware, limits, tuning effort, repetitions, and dates; publish failures and unsupported cases; distinguish vendor reports from ANVL reproduction; and reopen after a material baseline, evaluator, or workload change. |
| ADOPT-013 | Evidence-scoped public claims. `design target`, `implemented`, `measured`, `independently reproduced`, `pilot validated`, and `production validated` are distinct claim states. Public ANVL capability claims using `AI-native`, parity, safer, faster, more efficient, more productive, general-purpose, or superiority language MUST name the state, scope, evidence, comparator where applicable, and known limitations; the literal project-name expansion is identified as a design target, and marketing text or model output never becomes language authority. |
| ADOPT-014 | Hard constraints and advantage gate. No aggregate score or token, speed, size, or convenience gain may compensate for a correctness, safety, security, authority, compatibility, or declared resource failure. Broad competitive positioning requires the applicable parity floor plus a reproduced meaningful advantage on at least one important dimension with all material regressions visible; otherwise ANVL reports the gap and keeps the baseline or foreign component. |
| ADOPT-015 | Provider-neutral agent adoption kit. A public toolchain preview MUST ship version-matched, tested, authority-linked agent guidance and examples for multiple agent families; detect stale edition or tool knowledge; expose the same deterministic commands to humans and non-agent clients; and remain useful without a model service. Prompt text, model confidence, or a vendor-specific skill cannot grant authority or satisfy semantic validation. |
| ADOPT-016 | Developer preview bundle. A public preview MUST provide one supported installation path, a five-minute executable quickstart, editor integration, checked tutorials and examples, an agent-assisted walkthrough, a limitations page, compatibility and security policies, reproducible benchmark reports, a public roadmap, and a contribution path before ease-of-adoption claims. |
| ADOPT-017 | Regulated and public-sector boundary. Claims for regulated or public-sector adoption MUST cover offline and vendored operation, reproducible inspectable builds, model-provider independence, long-term support, provenance and signed updates, policy and audit export, accessibility, data and credential boundaries, and deployment jurisdiction where applicable. Legal compliance, cryptographic validation, certification, accreditation, and procurement approval require the named qualified external authority and cannot be self-attested by an agent or repository record. |

The public evidence sequence follows the implementation: a design thesis uses
only design-target language; compiler-service and verified-change demonstrations
follow implementation; M1E-004 reports the causal source-versus-semantic result;
COMP0 reports fair cross-language correction loops; proof applications report
whole-system outcomes; and external pilot reports are the first basis for pilot
or production adoption claims.

## 83. Translation and adoption workstreams

These workstreams run beside, not ahead of, the semantic core:

```text
MIG0  Foreign Semantic Graph, statuses, provenance, and migration manifest
MIG1  One bounded source-language pilot plus source/target differential harness
MIG2  Mixed-language build graph, generated adapters, and rollback workflow
MIG3  Safety-lifting and idiomatization tools with explicit obligation discharge
LEAN0 Freestanding core and reachability-based runtime composition
LEAN1 Footprint benchmark corpus, budgets, and size/runtime explanations
DOM0  Two evidence-qualified pilot packs from different profiles
COMP0 Version-pinned cross-language correction-loop comparison after M1E-004, including correctness, total cost, latency, memory, failures, security, maintainability, and review burden
ADOPT0 Developer-preview bundle with authority-derived machine-readable docs and portable version-matched skills tested across agent families against a no-skill baseline, plus startup, enterprise, and regulated/public-sector pilots
```

The first migration frontend SHOULD target a semantically bounded, high-value subset rather than claiming immediate support for every source language. C is a plausible first systems migration subset; JavaScript/TypeScript or Python boundary tooling may provide a complementary application/AI pilot. Candidate selection belongs to the laboratory and must consider existing parser infrastructure, test oracles, ecosystem demand, and safety-lifting value.

## 84. Conversation-to-specification completeness policy

The originating conversation covered language semantics, AI interaction, portability, bootstrap, optimization, agentic language design, engineering literature, critical-risk hardening, semantic migration, broad domains, anti-bloat, and adoption. `spec/conversation-traceability.json` records each important theme, the governing decision, guide locations, and rule references.

This traceability artifact is not itself semantic authority over Core-0. It is a completeness and change-management tool. A future revision that removes or contradicts a covered decision must record the reason, affected rules, migration consequences, and evidence rather than losing the decision through document editing.

## 85. v0.4 decisions

| Decision | Status |
| --- | --- |
| ANVL is both a language and an incremental modernization platform | Normative product direction |
| Foreign Semantic Graph precedes safe ANVL translation | Normative migration architecture |
| Mechanical compatibility, safety lifting, idiomatization, and optimization are separate stages | Normative migration process |
| Mixed-language operation is a supported stable state | Normative adoption policy |
| Runtime services are pay-for-use over a freestanding core | Normative lean-runtime policy |
| Footprint, feedback latency, and language complexity have release budgets | Normative engineering policy |
| Domain support is evidence-qualified through capability packs and reference applications | Normative support policy |
| Startup and enterprise adoption have separate measured contracts over the same language | Normative adoption policy |
| Current established and directly AI-oriented toolchains set a refreshed end-to-end adoption floor | Normative competitive-research policy |
| Every material capability separates parity, measurable advantage, and first-principles frontier hypotheses | Normative innovation policy |
| Public claims carry closed evidence maturity, exact scope, limitations, and freshness | Normative positioning policy |
| Broad domain ambition does not expand Core-0 by default | Normative core-restraint policy |
| Conversation decisions are retained through machine-readable traceability | Normative documentation process |

## 86. v0.4 readiness statement

Guide v0.4 incorporates the important design decisions developed throughout the project conversation. It remains ready for M0 and staged M1 implementation, while now giving later migration, footprint, domain, competitive, and adoption work a governed architecture. The competitive ratchet adds no present parity claim and does not expand Core-0: M1E-004 first isolates ANVL's semantic-service effect, while COMP0 and later proof applications establish any cross-language claims separately. The guide does not claim that production translators, lean-runtime baselines, every domain pack, the public agent kit, or competitive advantage already exist. Those claims require the schemas, implementations, reproduced comparisons, pilots, reference applications, cross-platform evidence, and release gates defined here.

## Appendix F - Agent Task, Experiment, and Evidence Templates

### F.1 Minimal task request

```text
task_id: <id>
objective: <one observable outcome>
rules: [<rule ids>]
non_goals: [...]
depends_on: [...]
allowed_paths: [...]
acceptance: [...]
required_outputs: [...]
capabilities: [...]
completion_dependencies:
  agent_executable: true
  external: [owner_decision, independent_review, real_user_evidence, physical_hardware, legal_or_certification, external_account_or_credential]
```

### F.2 Design experiment manifest

```text
experiment_id: <id>
question: <falsifiable design question>
baseline: <candidate>
hard_constraints: [...]
candidates: [...]
common_subset: <implemented benchmark scope>
metrics: [...]
holdouts: <sealed reference>
targets: [...]
models_or_agents: [...]
search_method: <method and budget>
selection: pareto_frontier
human_gate: required
```

### F.3 Optimization tuning manifest

```text
schema: anvl-tuning/0.3.1
program_hash: <hash>
compiler_hash: <hash>
target_hash: <hash>
objective: <weighted or constrained objective>
workload_hash: <hash>
search_method: <method>
seed: <seed>
candidates: <count>
selected_recipe: [...]
validation:
  ssa_verified: true
  translation_validated: <true|unsupported>
  differential_tests_passed: true
secondary_regressions: [...]
```


## Appendix G - Conversation Decision Traceability

The following compact view mirrors `spec/conversation-traceability.json`. It exists to ensure that future agents and maintainers do not accidentally optimize away important project intent.

| Theme | Governing result | Primary location |
| --- | --- | --- |
| AI-native and token-efficient programming | Human source plus typed semantic views, slices, structural patches, verified semantic transactions, and task-level token metrics | Parts 0, III, X |
| High-level and low-level unification | Core SSA and staged lowering bridge readable source to native and portable backends | Parts III, VII, IX |
| Hoare-aligned safety | Non-null values, Option/Result, explicit effects and contracts, and no safe undefined behavior | Parts I, II, IV |
| Best ideas from established languages | Evidence-based selection under one constitution; no wholesale feature accumulation | Parts I, VI, XII |
| Rust-like diagnostics for agents | Causal structured diagnostics, ranked repairs, semantic impact, and machine protocol | Part III |
| Cross-platform and processor support | Target descriptors, support tiers, baselines, multiversioning, Wasm and native backends | Part VII |
| Bootstrap and self-hosting | Reproducible staged bootstrap, convergence, DDC, and certificates | Part VIII |
| Adaptive optimization | Validated candidates, explicit objectives, replayable tuning, and baseline fallback | Part IX |
| Agents designing the language | Frozen evaluators, competing prototypes, Pareto frontiers, adversarial review, and human promotion | Parts 0, X |
| Multiple profiles | Script, Application, Systems, and Critical over one semantic core | Part VI |
| Standing on the shoulders of giants | Phase-specific use of compiler, PL, runtime, construction, testing, and security precedent | Parts IX, XII |
| Fatal-error hardening | One authority graph, bounded analyses, resource model, independent oracle, provenance and memory-model gates | Parts 0, II, IV, V, VII |
| Semantic transliteration | FSG, explicit fidelity statuses, provenance, staged migration, mixed-language adoption | Part XIII |
| Enterprise and startup fit | Separate measured contracts with one toolchain and compatibility model | Part XIII |
| Embedded, OS, web, mobile, AI/ML, IoT, and other domains | Evidence-qualified capability packs outside the core | Part XIII |
| Small, fast, simple, capable | Freestanding pay-for-use runtime, footprint gates, cost attribution, and complexity budgets | Part XIII |
| Easy to build and adopt | First-party tooling, migration, reference applications, onboarding, and measured pilots | Parts IX, XI, XIII |
| Competitive floor and innovation ratchet | Current mainstream and AI-oriented baselines establish parity targets; measurable advantage hypotheses, first-principles candidates, evidence maturity, and fresh fair comparisons govern public positioning | Parts X, XI, XII, XIII |
| Verified semantic transactions and shared obligations | Optional creative proposal outside a deterministic kernel; cross-lifecycle authority, impact, obligations, evidence, approval, and rollback before atomic application | Parts 0, III, X |

A topic not listed here may still matter, but no listed topic may be removed silently. The machine traceability file is the detailed authority for this appendix’s coverage claims.
