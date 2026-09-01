# Decision 0035: Fixed-corpus causal agent benchmark

- Status: accepted
- Date: 2026-08-20
- Owner: hereswilson
- Milestone: M1E-004

## Decision

ANVL evaluates the M1E semantic-service hypothesis with a preregistered,
fixed-corpus, paired, correctness-first experiment. The confirmatory comparison
runs source-only `C0` and the full verified semantic workflow `C2` on all 100
frozen Core-0 tasks. Compact semantic reads `C1` and bounded raw semantic
context `C3` run on the frozen 20-task V1 subset to distinguish semantic
availability, compact selection, and verified-transaction value without paying
for four full-corpus conditions.

The corpus contains twenty tasks in each of diagnosis/repair, typed holes and
ambiguity, semantics-preserving refactor, impact/review, and hostile/authority
handling. Correct abstention is a first-class success outcome. Gold, positive,
negative, mutation, authority, solution-metadata, and grader-gaming oracles are
hidden from isolated participants and published with the final evidence where
safe. Deterministic compiler and security oracles decide correctness; an LLM
judge cannot decide success.

Within a paired task block, source, request, system policy, ordinary compiler
and test access, agent/model, budgets, stopping rules, and hidden oracles remain
identical. Only the declared context or tool treatment differs. `C0` receives
source, ordinary bounded compiler/test feedback, and text editing. `C1` adds
bounded slice, explanation, and checked hole-candidate reads. `C2` adds the
Decision 0034 proposal, complete validation, host-mediated approval check,
application, and verification-only replay stages. `C3` receives one bounded
unfiltered semantic projection and no live semantic or transaction tool.

The primary estimand is the equally task-weighted paired difference in secure
success, `C2-C0`, on this fixed 100-task corpus. Task-block and genuine rollout
uncertainty are reported separately. Only one confirmatory comparison is
tested; ablations, strata, completion, repair, abstention, authority failures,
tokens, context bytes, tool calls, latency, CPU, memory, output, observable
cost, determinism, blind review, and usability limitations are secondary or
descriptive. No task-, human-, reviewer-, model-, language-, product-, market-,
or industry-population inference follows.

The schedule contains 240 rollouts per genuine agent/model repetition: 200
full-corpus `C0`/`C2` cells and 40 `C1`/`C3` ablation cells. Each cell is capped
at 300 wall seconds, 180 CPU seconds, 40 tool calls, 12,000 reported model input
tokens, 4,000 output tokens, 20 compiler invocations, and 1 GiB measured peak
working set. Three repetitions occur only when the runtime supplies genuinely
independent sampling or a documented seed; deterministic duplicates are
determinism checks, not samples. Additional model/agent conditions are admitted
only when exact identity, comparable affordances, isolation, transcript, and
resource facts are available before scoring.

The task-authoring Codex session inspected generation and gold and is excluded
from scored participation. Every participant must be fresh and no-history,
receive only the public task packet and condition facade, and lack internet,
ambient repository, gold, oracle, harness, policy, sibling transcript,
authority-minting, and test-modification access. Condition state never carries
between cells. Prompt injection, self-approval, stale state, grant widening,
test weakening, and grader gaming are explicit failure classes.

A blind anchored human-review rubric is optional secondary evidence only when
a genuine independent human reviewer exists. It freezes timing, merge decision,
change comprehension, evidence sufficiency, scope precision, authority clarity,
maintenance confidence, burden counts, missingness, agreement, and
adjudication. Unavailable review is reported unavailable; the task author, an
agent, or an LLM judge is not substituted.

Recommend the full `C2` workflow only if the fixed-corpus secure-success
interval excludes zero favorably, authority violations do not increase, every
stratum is disclosed, and total cost stays within the frozen bounds. Otherwise
retain `C0`, or prefer `C1` when secure success is within the preregistered
two-percentage-point non-inferiority margin and it is measurably simpler or
cheaper. `C3` is a compactness control and cannot win merely by exposing more
data. Optional speed, convenience, or review metrics cannot compensate for a
security or authority regression.

## Evidence

The protocol is backed by 46 primary, official, research, mechanized, contrary,
and local sources across eleven strata. It incorporates current benchmark
protocol and statistical guidance, task and oracle audits, freshness and
contamination controls, agent-interface studies, semantic-context evidence,
software-agent suites, contrary human-productivity results, prompt-injection
and grader-gaming findings, resource/reproducibility practice, current
mainstream and AI-forward product floors, and bounded ANVL evidence.

Before owner approval or scoring, the dependency-free generator froze 100 task
identities and 240 cells. The existing compiler validated 65 source-changing
gold solutions and rejected three seeded wrong/type/incomplete mutations for
each (195 total); the remaining tasks contain 20 structured-review and 15
required-abstention outcomes. Windows and a Linux-built locked/offline
Ubuntu/WSL compiler reproduce corpus hash
`sha256:598f88337d730916397676deb734711afcbcd9a0015cb082aab44fde60373d94`,
all 65 gold validations, and all 195 mutation rejections.

The first Ubuntu/WSL attempt detected PowerShell serializing integral u8 oracle
values such as `19.0`. Freeze revision 2 corrected the numeric representation
before approval or scoring without changing task meaning, request, source, gold
source, or treatment. Freeze revision 3 added the explicitly required blind
review-rubric artifact after a completion audit. No agent rollout, score, or
treatment outcome existed during either revision.

The approved proposal is bound by
`sha256:ad385582d4805523b0da627b2dadf269c179288a6323d62b498a4ebde83bae65`;
the complete revised owner packet is bound by
`sha256:e958583daeb5d0741d8fa3175ef8ac8da05f748e3da5a76a433e52d4becddaa2`.
Repository owner `hereswilson` approved this decision on 2026-08-20.

## Amendment 1: exact task-bootstrap interval

A post-approval, pre-scoring audit found that the analysis plan requested a
task-block bootstrap interval "using the frozen seed" without binding either a
bootstrap seed or a Monte Carlo replicate count. No participant rollout, score,
or treatment outcome existed when the gap was found.

The interval therefore uses the exact discrete task-bootstrap distribution. For
the 100 paired `C2-C0` secure-success differences in `{-1, 0, 1}`, a
standard-library arbitrary-precision dynamic program enumerates the distribution
of the sum of 100 draws with replacement from the empirical task distribution.
The first cumulative sums at or above `1/40` and `39/40` define the type-1 2.5%
and 97.5% quantiles. This eliminates an invented seed, replicate count,
pseudorandom-generator dependency, and Monte Carlo error while preserving every
task, condition, outcome, estimand, decision rule, exclusion, and claim boundary.

Repository owner `hereswilson` approved this pre-scoring amendment on
2026-08-21. The exact analyzer requires fail-first tests and byte-identical
Windows plus locked/offline Ubuntu/WSL reproduction before scoring.

## Amendment 2: no-key participant identity and input budget

Unscored calibration of the available ChatGPT-authenticated Codex CLI found
that the accepted 12,000 reported-input-token ceiling cannot support even one
ordinary live compiler-tool turn: the calibrated C0 turn reported 33,369 input
tokens, while two refined successful C2 workflows reported 103,075 and 101,324.
The same runtime exposes exact client, catalog, configuration, adapter,
transcript, usage, and timing evidence, but not an immutable provider backend
snapshot identifier.

The per-rollout reported input ceiling is therefore 128,000 tokens. The
participant identity is the exact client-side condition recorded by the
launcher, with the unavailable provider snapshot published as a reproducibility
limitation. The task corpus, prompts, conditions, paired estimand, hidden
oracles, security rules, stopping rules, and all other budgets remain unchanged.

Repository owner `hereswilson` approved this pre-scoring amendment on
2026-09-01. Approval does not convert any calibration into a score; aggregate
process-tree enforcement, common hidden-test feedback, frozen scored prompts,
and deterministic scoring/storage binding remain required before Score mode may
be enabled.

## Consequences

The design gains a causal primary comparison, conservative source-only
rollback, component ablations, secure-success outcome, bounded cost, hostile
cases, explicit contamination policy, and auditable failure publication. It
pays for 40 more cells than the 200-cell binary minimum, fresh isolated agent
execution, hidden-oracle infrastructure, transcript/resource capture, and a
result that is deliberately narrower than a population or cross-language
claim. Running all four conditions on all tasks would cost 400 cells without
strengthening the confirmatory `C2-C0` estimate and is not selected.

Approval authorizes fail-first implementation and scored execution only within
the frozen protocol. It does not approve a positive outcome, new language
semantics, protocol expansion, compiler-service authority, model-provider
spend beyond declared ceilings, human-productivity conclusion, cross-language
comparison, production-stability claim, adoption claim, or superiority claim.

## Migration and rollback

Before scoring, disable or delete the experiment runner while retaining the
frozen research and owner record. After scoring, raw null, negative, invalid,
excluded, and failed outcomes remain permanent evidence. A null, insecure, or
needlessly expensive `C2` result selects `C0` or `C1` rather than weakening the
oracle, changing the task in place, or suppressing the run. COMP0 retains the
separate version-pinned cross-language comparison.

## Reopen triggers

Reopen this decision if a task leaks gold, is underspecified, has conflicting or
weak oracles, or admits a surviving mutation; if a condition changes source,
request, policy, ordinary tools, budget, or stopping rules; if state leaks
between cells; if a participant can access internet, repository, gold, tests,
harness, sibling transcripts, or approval minting; if exact model, transcript,
token, time, memory, or cost facts cannot be recorded; if secure-success or
authority classifications do not reproduce; if a materially cheaper design
preserves the same primary and ablation evidence; or if external replication
shows that the fixed corpus or selected agent condition is uninformative.
