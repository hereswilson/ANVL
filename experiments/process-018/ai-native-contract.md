# AI native product contract and evaluation

PROCESS-018, 2026-10-02. This records the owner's requested product direction and
how to test it during development. It is not a new language specification,
implemented-feature claim, productivity result or independent approval. Accepted
rules and consumer-specific authority still govern changes.

**ANVL should make software easier for humans and AI agents to understand, build,
change, verify and operate, without making correctness, ownership or continued
operation depend on a particular AI provider.** AI-native means designed for
human-agent engineering, not merely built using AI, fitted with a chatbot, or
suited to running inference workloads. Supporting AI applications is a related,
separately evaluated library/tooling concern. Ordinary programs and the core
build/check/run workflow must not acquire an implicit model-service dependency;
applications may explicitly depend on such services.

This contract owns the product promise and evaluation questions. Existing F/P/B
records own capabilities, candidates and comparisons; consumer task plans own
execution and status. Use the [feature audit](../../research/feature-design-evidence-audit-2026.md),
[prospective register](../../research/feature-comparison-and-prospects-2026.md),
[agent engineering comparisons](agent-engineering.md) and
[contribution checkpoints](../../CONTRIBUTING.md). Do not create a second tracker.

## A contract that survives replacement

People own the promises. Keep them short enough to review together with
the definitions they rely on, examples and independently derived answers.
Review changes to that material separately from changes to code or proofs.
Someone should be able to check a replacement without the original author,
agent or model provider.

Describe observable results, permitted effects and who can authorize them.
Include failure and recovery behavior, what existing callers can rely on,
and measurable limits such as peak memory and time to a correct result
on a named workload. Distinguish what people want, what a proof assumes
and establishes, and what the running program actually did.

Try one reachable success, a boundary and an expected failure with a
specific reason. If the rules force both success and failure on one input,
resolve the contradiction with the owner. If rejecting every input passes,
the success promise is too weak. Try an almost-correct implementation too.
Sorting `[2, 1, 2]` into `[1, 2]` satisfies ordering alone. Require
nondecreasing order and preservation of each value's multiplicity.
The [offer query](../../PLAN.md#find-the-first-blocker) shows the same risk
when a requested group appears twice.

## Research basis and limits

Selected passages were reviewed on 2026-10-02 for the preceding recommendation.
This is a dated synthesis, not an exhaustive review or fresh execution. Preserve
the older [AI positioning survey](../../research/ai-native-positioning-2025-2026.json)
as frozen evidence; this contract does not rewrite its dates or findings.

| Source and inspected scope | What it supports and does not establish |
| --- | --- |
| [Google on Go and AI-assisted engineering](https://developers.googleblog.com/why-go-is-an-ideal-language-for-ai-assisted-software-engineering/), 2026-08-11, lifecycle/tooling argument | First-party positioning emphasizes readability, integrated tools and verification/maintenance. It does not establish comparative ANVL productivity or universal superiority of Go. |
| [MoonBit AI toolchain](https://www.moonbitlang.com/blog/moonbit-ai), 2024-02-18, language/compiler/IDE discussion | Prior positioning connects language design with compiler feedback and integrated tooling. Historical plans are not a current implementation audit or demand study. |
| [Stack Overflow Developer Survey 2025](https://survey.stackoverflow.co/2025/ai), trust and frustrations questions | Relevant respondents reported more distrust than trust and frequent almost-correct output. Self-reported, question-specific samples are not causal results or interviews with ANVL's intended users. |
| [DORA 2025 report summary](https://dora.dev/research/2025/dora-report/), published summary rather than full report | AI is described as amplifying the surrounding organizational system. This motivates lifecycle evaluation; it does not prove ANVL's proposed mechanisms work. |
| [METR early-2025 developer study](https://metr.org/blog/2025-07-10-early-2025-ai-experienced-os-dev-study/), method/results/limitations | Sixteen experienced developers completed 246 tasks in familiar repositories; allowed AI use increased measured completion time by 19% in that setting. This counters perceived-speed-only evaluation, not evidence that current models or other users are generally slower. |
| [OpenAI evaluation best practices](https://developers.openai.com/api/docs/guides/evaluation-best-practices), objectives, datasets, comparison and ongoing evaluation | Supports task-specific, held-out/adversarial, human-calibrated evaluation and regression checks. Provider guidance is not an independent ANVL benchmark or a required provider choice. |

The expectations and design below are our synthesis. Product demand, willingness
to adopt/pay, human comprehension and organizational return remain unvalidated.
No vendor's usage, benchmark or marketing claim substitutes for local evidence.

2026-10-05 counterevidence: the [Kaikai screening](../../research/languages/kaikai.md)
records two small historical JSON/plain-text authoring comparisons with no
supporting direction on those slices and material causal limitations. B8/P01
must retain plain-text/current-tooling controls and record actual pre-success
tool use, independent behavioral correctness and total repair cost before
claiming benefit from richer context or schemas. This is not a new ANVL trial,
a general rejection of structured output or permission to weaken build-time
hole rejection. [Vx's placement work](../../research/languages/vx.md) is a separate
AI-compute comparator, not evidence of AI-assisted authoring superiority.

## Stakeholder expectations to validate

Each row is a product hypothesis, not an observed customer requirement. At an
activated consumer, record the actual user, task, prior workflow and observation
in its existing story/evidence. Do not turn all personas into alpha prerequisites.

| Intended user | Expected benefit | Evidence to seek and existing route |
| --- | --- | --- |
| Developers | Quick setup, accurate project understanding, actionable errors and fewer repair cycles | Real build/change/debug completion, help needed and total repair effort; F32/F34, B8, CLI S1/S3/S5. |
| Senior engineers and maintainers | Readable source, predictable behavior, reviewable changes and safe refactoring | Human comprehension, consequential errors caught/missed, review and later maintenance effort; P02/P03/P09, B8. |
| Architects | Explicit interfaces, dependencies, effects and evolution boundaries with useful interop | Representative mixed-system integration and migration, unsupported cases and resource costs; F18/F24/F29/F31, B6/B7/B9. |
| CTOs and engineering managers | Delivery quality and total-cost improvement without provider lock-in | Verified delivery/review/maintenance costs, defect escapes and provider/offline checks; F32-F34, B8/B9 plus external adoption evidence. |
| Founders | Fast useful prototypes that can evolve into maintainable products | Time to a working application, deployment/migration burden and actual user value; existing proof-program sequence, not generated lines. |
| Security and operations teams | Enforced authority, controlled secrets, observable failures and recoverable operations | Denied-effect histories, stale approvals, redaction, isolation and interrupted-operation checks; F24/F27/F33, P02/P06/P08, B6-B9. |
| Library and tool authors | Discoverable APIs, version-correct documentation and stable integration points | Clean-consumer examples, schema/doc drift, compatibility and permission boundaries; F18/F29-F34, P05/P07, B7-B9. |

## Capabilities and experiments

Maximal embodiment means covering the engineering lifecycle coherently, not
maximizing model calls, syntax novelty or mandatory infrastructure. Prefer familiar
readable conventions, libraries and existing tools when they meet the same
contract. A new language cannot assume model familiarity: expose authoritative
version-matched documentation/examples and fast compiler feedback, then measure
whether these compensate for unfamiliar syntax and limited training exposure.

| Promise | Mechanism and existing owner | Discriminating evidence and limit |
| --- | --- | --- |
| Understand the actual program | F32/F34, P01/P03/P09, B8: typed semantic queries, focused context and explicit freshness/completeness | Compare with realistic search plus compiler tools on the same tasks; plant stale/missing context. Type consistency is not fulfilled intent. |
| Make valid, authorized changes | F24/F33, P02/P08, B6-B8: checked preconditions, independent grants and reviewable effects | Ordinary patch plus recheck is the baseline. Test stale/overlapping edits and denial before effects; durable/multi-document changes need their own consumer scope. Receipts do not prove all behavior or external rollback. |
| Keep humans able to own the result | P03/P09, B3/B8: readable source, explicit important behavior and semantic change explanations | Measure human interpretation/review accuracy and total correct-task cost. Fewer characters, model agreement or agent-only trials do not establish human usability. |
| Provide a coherent engineering workflow | F18/F29-F34, P05/P07, B7-B9: versioned APIs/docs, build/test/debug/profile/package and migration tools | Exercise public paths and version-skew failures in real programs. API discovery, content hashes and supply-chain provenance are not proof of safety. Avoid duplicate schemas and orchestration engines. |
| Explore better implementations safely | P04, B10: independently checked candidates followed by runtime/memory/compiler-cost measurement | Compare improving the incumbent with alternatives on held-out workloads; freeze validation before search. Tests alone do not prove general equivalence, and search cost counts. |
| Remain dependable under failure or attack | F24/F27/F33, P06/P08, B6-B9: bounded recovery, scoped authority, validated boundaries and minimized telemetry | Use independently expected state/effect histories under interruption, hostile output and resource pressure. Safe stopping differs from convergence; derived-state repair cannot rewrite authoritative source or grants. |
| Support AI applications without making all programs depend on AI | Existing library/interop and agent-engineering routes, B6-B9 | At a real AI application consumer, compare ordinary typed libraries for validation, streaming, cancellation, budgets and observability. No model primitive or mandatory serving platform is selected. |

Current bounded implementation evidence remains in the
[handbook](../../DESIGN.md) and [B8 review](tooling-query-review.md). The existing
[agent study](../agent-usability-001/results.json) is inconclusive, not evidence of
general or cross-language advantage. This update changes no support labels.

## Adaptation without semantic drift

Keep three change rates separate:

1. Language meaning follows accepted specification, compatibility and decision
   rules. A model replacement must not silently redefine program behavior.
2. Semantic tools, schemas, capabilities and documentation use explicit version
   identity and compatibility checks. Unsupported versions fail visibly; a
   capability advertisement does not grant authority.
3. Models, prompts, retrieval, context packing and orchestration remain replaceable
   tooling choices. Provider-specific optimizations stay behind those boundaries,
   with an ordinary-tool/no-agent path and safe failure when an optional AI service
   is unavailable. Local/offline claims require their own supported-path evidence.

Requalify an affected claim when a material model, prompt, tool, context policy,
schema or dependency change could alter its result. Reuse a pinned regression
core and versioned fresh holdouts; retain historical versions/results. Compare
providers/model sizes when claiming portability, including local models only
where the path is supported. Do not require every model to pass every task or
freeze a model-specific workaround into language semantics.

Reopen a choice when its benefit disappears, costs outweigh gains, human review
degrades, required offline/provider-swap behavior fails, or a safety/authority
contract fails. Retain, improve, replace or remove the optional mechanism through
the existing pressure-test process; a new model does not automatically invalidate
all prior implementation work.

## Evaluation and claim discipline

For an activated AI-native benefit claim, extend the consumer's existing plan:

- Name the stakeholder, useful task, current supported path and F/P/B route.
  Distinguish engineering qualification, productivity, human evidence and demand.
- Freeze independently derived requirements/oracles, safety and authority checks,
  workload scope, budgets, baseline, success criteria and stopping conditions
  before scoring. AI-generated tests and self-grading are not independent evidence.
- Compare one mechanism change at a time with the simplest credible workflow.
  For tooling claims, use the same model with ordinary compiler/search tools as
  a control. Cross-language claims also require established-language baselines,
  equivalent behavior and disclosed familiarity, documentation and tool access.
- Include feature work, bug repair, API migration, performance investigation and
  interrupted/hostile workflows when relevant to the claim. Reuse real application
  tasks and hidden fault controls; do not invent a toy-only productivity score.
- Record secure verified completion first, then total human/agent time, review and
  repair effort, defects, latency, tokens/cost and resource use. Include setup,
  failed attempts, retries and search where relevant; distinguish exact, estimated
  and unavailable usage. Report runtime/memory effects separately from authoring.
- Use repetitions and uncertainty appropriate to the comparison. Pin model/tool
  versions, inputs, budgets and cache policy; report unsupported, blocked and
  inconclusive cells. A safety violation cannot be offset by average speed.
- Retain failures and contrary evidence. Write the narrow supported claim, limits,
  next action and reopen trigger in existing evidence. Public claims must link to
  current applicable results; no broad advantage from one model or one corpus.

Human trials require the existing consent/coordination gate; agent trials,
external services, training and spending retain their existing authorization.
This document launches none. Actual demand and organizational return need real
external observations, not simulated personas or internal agent agreement.

## Reinforcement during delivery

At planning, name the relevant promise and expected benefit, or explain why the
slice is a prerequisite with no direct benefit yet. At the normal batch/quality
checkpoint, link its evidence or explicitly retain the gap; do not promote a
future capability because the documentation is complete. CONTRIBUTING owns this
review duty, while existing automation checks freshness/routes rather than
scientific adequacy or marketing truth.

Keep the existing order: developer alpha, one real Performance Lab feedback
loop, one cross-language FORGE slice, then distinct proof applications at their
consumer gates. On the first usable CLI change/debug workflow, prepare a bounded
baseline comparison using that program and independent expected outcomes. Do not
delay alpha for a new agent platform or all stakeholder studies. Later consumers
reuse the same contract and evidence discipline rather than duplicate features.

Validation for this documentation integration belongs to
[PROCESS-018 evidence](../../evidence/agent/PROCESS-018.json). No behavioral TDD,
runtime experiment, performance gain, whole-corpus review or release is claimed.
