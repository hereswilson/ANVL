# Agent engineering research and development routing

PROCESS-018, 2026-10-02. Selected primary-source review of the owner's eighteen
agent-infrastructure suggestions. The useful direction is bounded, inspectable,
permission-preserving execution, not eighteen mandatory subsystems in ANVL.
This is research and experiment planning: no new runtime, model trial, dependency,
public contract, production rollout or performance result is delivered here.

Use the existing [application sequence](ecosystem-validation-path.md),
[feature and delivery owners](../../research/feature-design-evidence-audit-2026.md#executable-trace-routes)
and [contribution checkpoints](../../CONTRIBUTING.md). This dossier owns the
comparison below; it does not create another feature inventory or status tracker.

## Sources and evidence limits

Sources were opened on 2026-10-02. Dates below distinguish publications from
rolling documentation. Selected mechanisms and limitations were inspected, not
entire products, implementations or all cited literature. Paper abstracts are
marked accordingly. Vendor examples and benchmark figures are not ANVL results.
Pin actual versions, settings and data before an activated experiment; this
review selects no provider, SDK, database, model or training platform.

| Source and inspected scope | Supported finding | Our inference for ANVL tooling |
| --- | --- | --- |
| [Temporal idempotency](https://temporal.io/blog/idempotency-and-durable-execution), retries and external activities | Retried activities can run more than once; external effects need explicit duplicate handling. | Reuse the existing job-table/outbox versus replay comparison; a durable log alone is not exactly-once remote execution. |
| [Anthropic context engineering](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents), September 2025, retrieval and long-horizon context | Just-in-time retrieval, notes and compaction are options; aggressive compaction can lose important information. | Compare against ordinary tools and small explicit notes. Preserve source identity, trust class and unresolved work outside lossy summaries. |
| [Anthropic effective agents](https://www.anthropic.com/engineering/building-effective-agents), routing | Routing fits separable task classes when classification is accurate. | Evaluate misroutes and escalation; no universal cheap-route percentage follows. |
| [MemGPT](https://arxiv.org/abs/2310.08560), 2023 abstract | Hierarchical context management was evaluated for document analysis and multi-session chat. | Memory tiers are a candidate, not evidence that every task needs three tiers or that compressed memories are true. |
| [MCP TypeScript SDK](https://ts.sdk.modelcontextprotocol.io/server), tool schemas and token audience checking | An existing SDK provides protocol and authentication mechanisms; correct configuration matters. | Prefer supported infrastructure for a new adapter, with application-level authorization. Do not rewrite ANVL's existing bounded service merely to match a different stack. |
| [OpenAI agent safety](https://developers.openai.com/api/docs/guides/agent-builder-safety), untrusted data and guardrail limits | Structured interfaces and isolation reduce but do not eliminate prompt-injection risk. | Filters supplement an independently enforced permission boundary; another agent is not a trusted instruction source. |
| [OpenAI agent evaluations](https://developers.openai.com/api/docs/guides/agent-evals), trace criteria and repeatable datasets | Traces can be graded for tool choice, handoffs, policy and end-to-end behavior. | Prefer contract/state/effect assertions over one golden sequence except where a specific path is required. |
| [OpenAI prompt caching](https://developers.openai.com/api/docs/guides/prompt-caching), rendered-prefix matching and compaction | Reuse depends on matching eligible prefixes and provider/model behavior; compaction can reduce reuse. | Measure total cost and correctness, not cache-hit rate alone; a generic proxy does not automatically control inference KV state. |
| [Google SRE canarying](https://sre.google/workbook/canarying-releases/), 2018, population and evaluation | A canary is a limited deployment evaluated against a control; duration, population and metrics affect useful evidence. | Offline checks precede authorized rollout; no universal 5% exposure rule or trajectory-only verdict. |
| [HTTP RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html#name-404-not-found), section 15.5.5 | A 404 can indicate absence or unwillingness to disclose existence. | A 404 is not permission to switch identity or browser route. |
| [DPO paper](https://arxiv.org/abs/2305.18290), 2023 / revised 2024 abstract; [OpenAI DPO data guide](https://developers.openai.com/api/docs/guides/direct-preference-optimization) | DPO learns from relative preferences; training examples use a prompt and preferred/rejected responses. | A thumbs-down is a triage signal, not an adequate training pair or proof that the model caused the failure. |
| [LoRA](https://arxiv.org/abs/2106.09685), 2021 abstract | Low-rank adaptation trains a restricted parameterization while freezing pretrained weights. | Adaptation mechanism and preference objective are separate choices; neither justifies automatic nightly training. |
| [Presidio](https://github.com/data-privacy-stack/presidio), README limitation, reached through the former Microsoft repository | Automated detection is not guaranteed to find all sensitive information. | Reversible UUID substitution is not guaranteed anonymization. Protect mappings, destinations, surrounding context and retention. |
| [Speculative decoding](https://proceedings.mlr.press/v202/leviathan23a.html), ICML 2023 abstract | The algorithm uses cheap proposals and target-model verification to preserve the target distribution under its assumptions. | Requires compatible serving integration; ordinary draft-and-review API calls do not establish equivalence or a latency win. |
| [OpenTelemetry GenAI spans](https://github.com/open-telemetry/semantic-conventions-genai/blob/main/docs/gen-ai/gen-ai-spans.md), content capture and tool spans | Content may be sensitive and expensive; capture is opt-in rather than indiscriminate default logging. | Prefer bounded redacted metadata, explicit access/retention and reported-versus-estimated usage. Pin evolving conventions at adoption. |

The original 95%, milliseconds, 80%, 60%, 5% and $0.50 claims provide no
transferable workload evidence. They are neither goals nor approved limits here.
Retrieval/memory/router quality, privacy, rollback and distributed spending need
consumer-specific measurements and threat models. This is not exhaustive research
or a security certification; refresh provider behavior when a choice activates.

## Disposition of the eighteen suggestions

Numbers refer only to the supplied list, not new feature IDs. **Carry forward**
means use the principle at the next affected consumer, not build it now.
**Conditional** means demonstrate need and compare the simpler baseline first.
**Correct** means retain the useful concern but reject the mechanism as stated.

| Item | Disposition and practical correction | Existing owner and activation |
| --- | --- | --- |
| 1 Durable workflows | Conditional: explicit state/checkpoints first; compare ordinary transactional jobs with Temporal/Restate-style replay. Check version changes and ambiguous effects. | B6/B8/B9; first crash-resumable results-service or FORGE operation. |
| 2 Context assembly | Carry forward: budget relevant retrieval, tools and output headroom; retain version/provenance and distinguish data from instructions. No fixed allocation ratios. | B8, F32/F34/P09; next authorized context/usability comparison. |
| 3 Fast router | Conditional: simple rules or one model are the baseline. Measure misclassification, abstention, escalation and total correct-task cost. | B8; first workload with distinct, measurable task classes. |
| 4 Raw MCP database server | Correct: reuse a maintained SDK where suitable; expose narrow typed operations, not ambient database authority. Enforce tenant/row/action/query/result bounds at the server. | B7/B8, F24/F29/F32/F33; before a new external adapter is enabled. |
| 5 Golden trajectories | Correct: check required ordering, forbidden actions, final state and committed effects. Accept different legal sequences unless the tested contract requires a fixed route. | B8, F32/F34; existing hybrid-testing consumer gate. |
| 6 Sanitization proxy | Correct: treat inter-agent output as untrusted; schema checking and filtering do not confer authority or prove injection absence. | B7/B8, F33/P02/P08; any new agent handoff or action boundary. |
| 7 Cost kill-switch | Carry forward: configurable whole-task budgets include retries, branches and outstanding reservations. Stop new work safely; estimated spend alone is not a guaranteed bill ceiling. | B6/B8, F24/F34; next metered agent consumer. |
| 8 Three-tier memory | Conditional: explicit notes plus retrieval first; test provenance, contradictions, staleness, deletion and poisoning before tiering/automatic compression. | B8/B9, F32/P06/P09; demonstrated cross-session information need. |
| 9 KV prefix sharing | Conditional: use provider/runtime facilities; distinguish prefix computation reuse from cached answers and ANVL semantic-analysis caches. Respect isolation and retention. | B8/B10; measured inference bottleneck with serving control. |
| 10 Model canary | Conditional: offline held-out evaluation, then scoped authorized rollout with control and rollback. Read-only shadowing must not duplicate live effects or leak new data. | B8/B9; before changing a deployed agent consumer's model. |
| 11 Browser fallback | Correct: diagnose the API failure; separately authorize browser identity, destination and actions. Reconcile uncertain effects before retry; preserve required-path failures. | B7/B8; existing hybrid-testing or adapter consumer. |
| 12 Automatic DPO and LoRA | Correct/defer: classify failures, curate authorized preference data and compare prompt/tool/retrieval fixes first. Require held-out tests and rollback before model training. | B8/B9; repeatable model-caused gap after simpler alternatives fail. |
| 13 PII masking | Conditional: data minimization first; scoped replacement mappings and destination checks. Never let generated text choose unrestricted unmasking. | B7/B8/B9; before handling sensitive inputs or telemetry. |
| 14 Speculative decoding | Conditional/defer: serving research, not language syntax. Compare compatible draft/target execution against ordinary target inference including network and memory costs. | B8/B10; actual serving control and measured bottleneck. |
| 15 Degradation chain | Conditional: fewer tiers first; preserve schemas, permission and quality requirements at every fallback. Safe refusal/human review is valid; stale cached answers are not fresh verification. | B6/B8; availability requirement for an agent consumer. |
| 16 Human approvals | Carry forward: authenticate and bind approval to exact action/target/state, expiration and consumption; revalidate at execution. Slack is an optional UI, not the authority source. | B7/B8, P02; existing change/recovery contract and any wider adapter. |
| 17 Tracing | Carry forward: bounded operation/attempt/result metadata; redact secrets, restrict retention/access, distinguish reported/estimated/unknown usage. | B8/B9, F32/F34; consumer observability before benefit claims. |
| 18 Adversarial fuzzing | Carry forward: malformed/hostile outputs, truncation, stale grants, duplicates and context pressure against fixed independent expectations. A safe stop differs from recovery. | B7/B8/B10; next changed protocol, recovery or agent boundary. |

## Responsibilities and composition

ANVL supplies language/runtime foundations: types, explicit errors/effects,
resource behavior, semantic interfaces and host boundaries within their accepted
scope. Libraries and tools can assemble workflows, context, memory and policies.
Inference caching, routing and training belong to the selected serving/tooling
implementation. None becomes a Core feature merely because it helps agents.

Our design inference from the earlier brain/hands/files idea is: agent logic proposes;
tool executors enforce actions; storage retains inputs and records. Separate
interfaces can permit independent lifecycle and scaling without requiring three
deployed services. Compare a single bounded process first. Splitting services
adds authentication, distributed state and failure costs; it is not automatically
cheaper or more secure. Memory maintenance must not inherit execution credentials
or rewrite approval/effect history. No vendor storage product is selected here.

Preserve three different records: a proposed plan, authenticated authorization,
and observed execution evidence. Model output, a summary, a content hash, a
matching schema or an old receipt cannot substitute for the other records.
Use the existing [security composition review](security-composition.md) and
[operation-plan hypothesis](ecosystem-comparison.md#synthesis-and-development-order),
not a new universal interpreted plan format.

Cross-feature checks matter: compaction can drop constraints or invalidate prefix
reuse; routing can change tool/schema behavior; memory and answer caches can
survive revocation; retries can multiply spend and effects; tracing can disclose
the very secrets masking removed. A valid JSON string can still contain hostile
instructions. Runtime action checks remain necessary even after schema validation.

## Shared experiments before adoption

These five comparison families are **unrun** refinements of B6-B10, not five
new implementation tasks. Reuse the existing scripted/live/replay study and
durable-job experiment rather than rerunning them under new names. Activate only
the row needed by a real consumer; the current developer alpha stays first.

| Consumer gate and strongest baseline | Challenger and independent checks | Measures and rejection conditions |
| --- | --- | --- |
| B8 next authorized usability/context trial: ordinary tools, targeted retrieval and explicit notes with a fixed model | Budgeted assembly, then optional memory or routing one at a time. Freeze answers/task requirements independently. Seed missing critical facts, conflicting notes, stale versions, poisoned retrieved text, truncation and hard misroutes. Positive allowed tasks must still complete. | Correct verified completions, false acceptance/refusal, fact loss, total tokens/cost/time, p95 latency when sample size supports it, retained memory and setup/maintenance effort. Reject safety regressions and report uncertainty; no 95% routing target. |
| B7/B8 next action/recovery consumer: existing checked protocol and explicit job state | Reuse durable-job and hybrid trials; add inter-agent untrusted output, expired/consumed approval, tenant switch, API 404, crash after external commit and reply loss. Independent action spies and an authoritative fixture ledger check exact effects, not agent reports. | Denied-effect leakage, duplicate effects, false success, legitimate completion, bounded recovery work and retained history. Faults that bypass authorization or deduplication must fail intended assertions; do not retry ambiguous effects blindly. |
| B6/B8/B9 first metered/private-data consumer: one model, bounded calls, redacted metadata | Add shared spend reservation, safe-stop and scoped masking only as needed. Synthetic secrets, forged placeholders, nested parallel calls, delayed usage, cancellation and telemetry failure test external policy and accounting. Freeze budget units and in-flight assumptions. | Leakage, wrongly restored data, unknown/estimated accounting, overshoot under declared assumptions, abandoned operations and trace overhead/storage. Preserve committed-effect state; no hard dollar guarantee without enforceable per-call bounds. |
| B8/B10 demonstrated serving bottleneck: uncached target inference and safe failure | Independently test provider prefix cache, then compatible speculation/fallback. Include cold starts, changed model/tool prefixes, wrong-tenant or stale answer-cache entries, outage, quality loss and network latency. Check task behavior, not similar-looking text. | End-to-end verified-task cost/latency, hit/acceptance rates, memory and invalid reuse. No fixed speedup or aggregation hiding errors; absent serving APIs make speculation unsupported, not simulated success. |
| B8/B9 model change or recurring model-caused gap: unchanged model plus prompt/tool/retrieval fixes | Frozen holdouts and curated feedback before any training; distinguish DPO objective from LoRA parameterization. Inject grader false passes and training/holdout contamination. Only then consider authorized canary with control/rollback; shadow effects stay disabled. | Behavioral and safety regressions, false grader judgments, total training/serving/maintenance cost and rollback correctness. No automatic preference manufacture, production exposure or nightly training from a negative rating. |

Follow CONTRIBUTING: freeze contract, candidates, scope, versions, seeds/workloads,
independent oracle, fault controls, budgets and materiality before tuning. Use
TDD for implementation behavior, then actual consumer integration and measurement.
Keep per-attempt outcomes and total workload denominators, failures and unsupported
cells. Replay is a diagnostic aid, not fresh model-performance evidence.
Data access, spending, new dependencies, cross-project writes, deployment and
semantic changes retain their existing authorization requirements.

## Coherence and handoff

The [handbook](../../DESIGN.md) maps ideas to their single owning records.
The [feature audit](../../research/feature-design-evidence-audit-2026.md#agent-engineering-follow-through)
routes this dossier through existing F/P/B owners; the
[ecosystem path](ecosystem-validation-path.md#agent-tooling-consumer-gates) owns
activation order. CONTRIBUTING owns recurring review, not this dated dossier.
The [validation record](agent-engineering-validation.json) records structural
coverage, source limits, semantic navigation corrections and remaining gaps.

This follow-through does not reopen accepted semantics, change feature-support
labels, finish PROCESS-018 or qualify stale native/application evidence. All new
comparisons remain planned. A catalogue row, source citation, connected path or
passing documentation check is not evidence that an idea is implemented or works.
