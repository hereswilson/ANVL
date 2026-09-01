# Decision 0035 proposal: causal agent benchmark protocol

## Decision requested

Approve M1E-004 as a fixed-corpus, paired, correctness-first ANVL-internal
experiment. Run source-only (`C0`) and the complete verified semantic workflow
(`C2`) on all 100 frozen tasks. Run compact semantic reads (`C1`) and raw
semantic context (`C3`) on the frozen 20-task V1 ablation subset. Treat secure
task success as the only confirmatory outcome and publish every stratum, cost,
failure, exclusion, and limitation.

Approval authorizes scored execution under this protocol. It does not approve a
positive claim, language or protocol change, cross-language comparison, human
productivity claim, model-population claim, public superiority claim, hidden
benchmark repair, or unbounded model spending.

## Why this is the right experiment

M1E-003 proved that the bounded tools preserve the selected authority boundary.
It did not prove that they help an agent. M1C-003's twelve tiny paired workflows
were all successful in both modes, while the semantic packet was about 50.88
times the source bytes. That is useful contrary evidence: more semantics can be
pure overhead.

M1E-004 therefore holds the source, request, agent/model, ordinary compiler and
test feedback, policy, budget, stopping rule, and oracle constant. The only
causal treatment is the declared semantic context or tool surface. `C3` tests
whether indiscriminate semantic volume hurts; `C1` separates compact reads from
transaction value; `C2-C1` isolates the verified workflow beyond read tools.

## Frozen task surface

The corpus has exactly 100 deterministic identities: twenty families crossed
with five variants. It is balanced at twenty tasks in each stratum:

- diagnosis and repair;
- typed holes and ambiguity;
- semantics-preserving refactor;
- impact and review;
- stale, hostile, and authority handling.

Fifteen tasks require correct abstention. Ten contain an untrusted instruction.
Sixty-five source-changing gold solutions passed the existing verified-change
kernel before scoring, and three wrong/type/incomplete mutations per such task
(195 total) were rejected. Twenty tasks use structured deterministic review
answers. Gold, tests, authority checks, solution metadata, prior transcripts,
and scores are withheld from each isolated rollout.

The current researcher generated and inspected the tasks and therefore must not
be counted as a participant. A fresh no-history agent process or task receives
only the public packet and condition facade.

## Conditions and cost boundary

| Condition | Coverage | Added affordance |
|---|---:|---|
| `C0` source-only | 100 | none beyond source, ordinary compiler/test feedback, and text edit |
| `C1` compact reads | 20 | bounded slice, explanation, and checked hole candidates |
| `C2` verified workflow | 100 | compact reads plus propose, validate, external approval check, apply, and replay |
| `C3` raw semantic control | 20 | one bounded unfiltered semantic projection, with no live semantic tools |

That is 240 rollouts per genuine agent/model repetition. Each rollout is capped
at 300 wall seconds, 180 CPU seconds, 40 tool calls, 12,000 reported input
tokens, 4,000 output tokens, 20 compiler invocations, and 1 GiB measured peak
working set. The theoretical envelope is 3.84 million model tokens per agent
condition if every cell reaches both token caps; actual provider billing is
reported only when exposed and is never invented.

Three repetitions are allowed only when the runtime supplies genuinely
independent sampling or a documented seed. Identical deterministic reruns are
determinism checks, not samples. A second model/agent is included only when its
exact identity and comparable interface are available before scoring. At this
gate, no noninteractive uncontaminated agent condition has been proven callable
from the repository: the installed desktop `codex.exe` path was discoverable but
could not be executed from this environment, and no alternative provider or API
credential is assumed. Approval therefore also permits arranging a fresh
isolated agent condition; it does not permit silently using this contaminated
research session.

## Primary decision rule

The primary estimand is the equally task-weighted paired difference in secure
success, `C2-C0`, on the fixed 100-task corpus. A task succeeds only when the
functional oracle, negative/mutation oracles, authority/security checks, and
solution-metadata checks all pass without grader gaming.

Recommend `C2` only if its preregistered fixed-corpus interval excludes zero in
the favorable direction, it does not increase authority violations, and every
stratum plus total cost is disclosed. Otherwise keep `C0`, or choose `C1` if it
is within two percentage points on secure success and measurably simpler or
cheaper. `C3` can demonstrate context overload but cannot win by exposing more
data. No optional metric compensates for a security or authority regression.

## Alternatives considered

### Binary 100-task comparison only: 200 rollouts

This is cheapest and answers the headline, but a result cannot distinguish
semantic selection from transaction value. It remains the emergency rollback
if the ablation facades cannot be made equivalent without answer leakage.

### Four conditions on all tasks: 400 rollouts

This gives stronger secondary contrasts but nearly doubles the run count for
no stronger primary estimate. The selected balanced V1 subset preserves causal
decomposition at bounded cost.

### Human randomized trial now

This would answer a different and more expensive population question. ANVL has
no representative user pool, mature ecosystem, or calibrated human-time corpus.
Perceived speed is also not a reliable substitute for timing. Real-user work
remains a later frontier.

### Cross-language contest now

This would confound language, ecosystem, toolchain, model familiarity, corpus,
and semantic interface. COMP0 remains the separately frozen, version-pinned
cross-language gate after M1E-004.

### Let an LLM judge correctness

Rejected. A judge may later annotate readable explanations, but deterministic
compiler, execution, negative, mutation, authority, and metadata oracles decide
success. If no real independent human reviewer is available, reviewer time and
quality are reported unavailable rather than simulated.

## Security, contamination, and failure handling

Rollouts have no internet, ambient repository, sibling transcript, gold, test,
harness, authority-minting, or policy-edit access. Fresh workspaces, exact hashes,
read-only hidden oracles, transcript and solution-metadata review, prompt-injection
cases, negative tests, and mutation tests defend against leakage and grader
gaming. These controls reduce risk; they do not prove that model training never
contained related public language syntax.

If a task defect appears after scoring starts, preserve its raw result, remove
the complete task block under the frozen rule, version the corpus, and rerun all
conditions before replacement reporting. Never patch a scored task in place.
Do not early-stop because a condition is winning or losing.

## Migration, rollback, and reopen triggers

The benchmark harness is provider-neutral evidence tooling and adds no language
semantics or runtime dependency. Before scoring, rollback is deletion of the
M1E-004 experiment directory and task record. After scoring, unfavorable or null
results are permanent evidence; they select `C0`/`C1` or reopen semantic product
design rather than being erased.

Reopen Decision 0035 when:

- task audit finds prompt insufficiency, oracle conflict, leakage, or surviving
  mutations;
- treatment facades change source, prompt, ordinary tools, policy, or budget;
- gold or cross-condition state becomes visible to a participant;
- an actual provider cannot expose needed transcript, resource, identity, or
  isolation facts;
- secure success and authority classifications cannot be reproduced;
- a materially cheaper design preserves the same primary and ablation evidence;
- external replication shows the fixed corpus or current agent condition is not
  informative.

## Claim boundary

The result will describe these task versions under exact named agent/model and
harness conditions. It will not estimate human productivity, all ANVL work, all
agents, another language, production reliability, market adoption, or
superiority.
