# Quality metrics research and calibration pilot

PROCESS-018, 2026-09-28. Owner requested research, then incorporation of its
recommendations. **Documentation/policy integration only; pilot not run.**
The working rules live in [CONTRIBUTING](../../CONTRIBUTING.md); this dossier owns
the evidence, contrary findings and bounded pilot plan. It does not change
language semantics, numeric gates, task qualification or the delivery sequence.

## Question and conclusion

Would complexity limits of 22/22, Halstead Difficulty < 80, 100% coverage,
CRAP < 25 and zero surviving mutants/dead code/duplication/`any`/`unknown`
improve both ANVL's implementation and future programs written in ANVL?

Our inference: measure the risks, but calibrate enforcement to the contract and
workload. We found no validation of that exact package of thresholds for ANVL,
Rust or agent comprehension. That is a limit of this targeted research pass,
not proof that thresholds can never help. Stronger assurance for designated
critical components remains possible; metrics are not certification.

Strongest case for strict limits: explicit expectations, earlier feedback and
less room for poorly tested complexity to accumulate. Strongest objection:
proxy optimization can reward fragmented functions, superficial tests, suppressed
mutants or shared expected-answer logic without improving the program. Neither
objection justifies abandoning measurement or accepting known correctness defects.

## Source evidence and limits

Reviewed 2026-09-28. Primary research, original metric authors and official
engineering guidance are separated below. This is not a systematic literature
review; some studies were assessed from author/publisher abstracts and accessible
excerpts rather than full text. Human/Java results do not establish Rust/ANVL or
AI-agent effects. These sources support a trial, not a numerical ANVL guarantee.

| Source / evidence type | Finding and limitation carried forward |
| --- | --- |
| [Microsoft: Mining Metrics to Predict Component Failures](https://www.microsoft.com/en-us/research/publication/mining-metrics-to-predict-component-failures/) (2005 report; empirical study) | Complexity related to failures in five systems, but no universally best predictor set. Calibrate locally rather than importing 22 as a proven cutoff. |
| [Landman et al.](https://research.tue.nl/en/publications/empirical-analysis-of-the-relationship-between-cc-and-sloc-in-a-l/) (2016; empirical study) | Large Java-method/C-function corpora showed only moderate linear CC/SLOC correlation. Do not dismiss cyclomatic complexity as necessarily identical to line count; this does not validate a defect threshold. |
| [Muñoz Barón et al.](https://arxiv.org/abs/2007.12520) (2020; meta-analysis), [Lavazza et al.](https://www.sciencedirect.com/science/article/abs/pii/S0164121222002370) (2023; empirical study) | The former found correlations with comprehension time/subjective difficulty, with mixed results for correctness; the latter found little additional predictive value over traditional measures. Cognitive complexity has signal, not universal superiority. |
| [Sonar threshold explanation](https://community.sonarsource.com/t/s3776-reason-for-the-current-default-value-of-15/127103) (2024; author guidance), [Clippy lint](https://rust-lang.github.io/rust-clippy/stable/index.html#cognitive_complexity) (tool guidance) | Sonar's 15/25 defaults were practically calibrated. Clippy warns about its own heuristic; that warning is not an empirical disproof of Sonar's distinct metric. Pin definitions before comparison. |
| [Hao et al., Complementarity in software code complexity metrics](https://www.sciencedirect.com/science/article/abs/pii/S0164121225003486) (2026; publisher abstract/excerpts) | In 35 participants/four Java programs, Halstead Difficulty/Effort correlated more strongly with EEG-measured load than the tested control-flow measures. Promising complementary information; small sample, not validation of 80 or agent comprehension. |
| [Inozemtseva and Holmes](https://cs.uwaterloo.ca/~rtholmes/papers/icse_2014_inozemtseva.pdf) (2014; empirical study), [Google coverage guidance](https://testing.googleblog.com/2020/08/code-coverage-best-practices.html) (2020; industrial guidance) | Across 31,000 suites/five Java systems, coverage related only weakly to moderately to mutation effectiveness after controlling suite size. Coverage identifies missing execution; assertions, inputs and contracts still matter. Do not infer coverage is useless. |
| [NASA SWE-219](https://swehb.nasa.gov/spaces/SWEHBVD/pages/105709626/SWE-219%2B-%2BCode%2BCoverage%2Bfor%2BSafety%2BCritical%2BSoftware) (engineering requirement/guidance) | Identified safety-critical components require 100% MC/DC with reviewed deviations. Strong case for precisely scoped strict coverage, not a universal application rule or evidence of ANVL certification. |
| [Just et al.](https://homes.cs.washington.edu/~mernst/pubs/mutation-effectiveness-fse2014-abstract.html) (2014; empirical study), [Ahmed et al.](https://www.swe.informatik.uni-goettingen.de/publications/new-perspective-competent-programmer-hypothesis-through-reproduction-real-faults) (2024; author abstract) | The 357-real-fault/five-application study supports mutation detection beyond coverage alone. Later work exposes missing operators for reproducing real faults. Reproducing a fault and detecting it are distinct questions; neither implies all faults are represented. |
| [Google: Practical Mutation Testing at Scale](https://research.google/pubs/practical-mutation-testing-at-scale-a-view-from-google/) (2021; industrial study), [Stryker equivalent mutants](https://stryker-mutator.io/docs/mutation-testing-elements/equivalent-mutants/) (tool guidance) | Changed-code selection and filtering improve practical actionability; equivalent mutants cannot be distinguished by behavioral tests. Report selection/exclusions, not a context-free zero-survivor score. |
| [Savoia: original CRAP proposal](https://www.artima.com/weblogs/viewpost.jsp?thread=210575) (2007; metric author) | Change/maintenance-risk heuristic, not a general quality certificate. For coverage fraction c, CRAP = CC^2 * (1-c)^3 + CC; at c=1 it equals CC. Original coverage uses basis paths; tools substituting lines/branches are not identical measurements. |
| [Juergens et al.](https://arxiv.org/abs/1701.05472) (2009 paper, 2017 posting), [Kapser and Godfrey](https://plg2.cs.uwaterloo.ca/~migod/papers/2006/wcre06-clonePatterns.pdf) (2006; case studies) | Inconsistent clone changes can introduce faults, but intentional duplication can protect isolation, experimentation and clarity. Review purpose before deduplication; independent oracles are a local application of this caution. |
| [NASA SWE-190](https://swehb.nasa.gov/spaces/SWEHBVD/pages/102695525/SWE-190%2B-%2BVerify%2BCode%2BCoverage) (engineering guidance) | Investigate uncovered code and distinguish unnecessary code from intentionally inactive configurations. Lack of test execution alone is not a dead-code proof. |
| [TypeScript unknown](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-3-0.html#new-unknown-top-type) (language documentation) | `unknown` restricts operations until narrowing/assertion, unlike `any`. Prefer checked validation, not unchecked assertions; this analogy neither adds such types to ANVL nor relaxes admission rules. |
| [Meta ACH](https://engineering.fb.com/2025/09/30/security/llms-are-the-key-to-mutation-testing-and-better-compliance/) (2025; first-party deployment report) | Domain-directed LLM mutants/tests are feasible in its privacy/Kotlin setting. Retain oracle review; generated tests or equivalence judgments are not proof, and transfer to our compiler is unmeasured. |

## Pending pilot: one bounded comparison, not another quality framework

**Owner:** PROCESS-018 implementer/integrator; reuse PROCESS-017 oracle/fault
controls and existing B8/P02 tooling work. **Checkpoint:** before the first
mandatory metric threshold or public ANVL quality-profile/agent-benefit claim.
Revisit at the next explicitly selected process-quality batch; this does not
preempt the accepted LOG application work or reopen completed authority decisions.

Before execution, freeze one function or bounded region from each of four classes:
parser/flat dispatcher, type-checking logic, untrusted-input/admission boundary,
and runtime hot path. Record exact paths/revision and include known audit defects
where practical. Compare the current lint/test-map baseline with the metric-assisted
review on the same code. Select installed/reusable tooling first; no new dependency
is authorized by this plan. Unsupported metrics stay unavailable, not zero.

The initial budget is one four-region analysis/review pass and at most one
candidate simplification per region. Freeze wall-time/resource limits and any
mutation subset before starting; stop on those bounds and report incomplete cells.
Do not turn a noisy pilot into a whole-repository refactoring campaign. Historical
regressions and existing deliberate faults are the first sensitivity controls;
any additional domain-directed mutations must be bounded and separately labelled.

Record in this dossier's successor results (not a new tracking system):

- Analyzer/version, formula, aggregation unit, revision/configuration and complete
  numerator/denominator/exclusion data. Preserve per-region values and failures.
- Findings independently judged actionable, contextual exceptions/false positives,
  risks missed despite low scores, and overlap between metrics. Distinguish human
  observations, internal agent judgments and measured execution evidence.
- Actual review/validation cost; for accepted changes, unchanged contract-derived
  outputs, diagnostics, effects/order and relevant runtime/allocation/compiler
  budgets. Apply TDD if behavior is repaired; do not manufacture a red cycle for
  this documentation-only integration.
- Mutation inventory and dispositions, oracle provenance, exact intended failure,
  restoration checks and unsupported cases. Report all valid mutants, including
  uncovered ones; do not hide them by reporting only a covered-subset score.

**Promotion/stop rule:** keep a metric advisory or decline it if it adds no useful
finding, mostly creates noise, or induces worse structure/resource use. Propose
enforcement only for a named scope with actionable evidence, operating cost,
exception process and explicit owner approval. Four regions can establish pilot
feasibility, not a statistically validated universal threshold; broader calibration
needs a stated evidence gap and separately bounded follow-up. A remaining critical
behavioral failure stays open regardless of score improvements.

## Future ANVL consumer and AI experiment

F24/F32/F34, B8/P02 own configurable lint/CI profiles and machine-readable findings
with source location, measurement scope, rationale, exclusions and evidence links.
These are **planned**, not commands, protocol methods or source-validity rules.
Do not conflate incomplete-editor types with accepted executable type escapes.
Use existing compiler/service/change machinery only when its supported contracts
fit; a new public surface still requires its normal design and compatibility gate.

At that consumer checkpoint, compare ordinary static checks/review with
metric-assisted suggestions and, if justified, domain-directed fault generation
(wrong evaluation order, missing bounds/grant checks, malformed admission).
Use held-out known faults and independent contract answers as well as the mutants
used to generate tests; a test tailored to kill its own supplied mutant is not
evidence of general defect detection. Pin model/context/tasks, authority limits
and execution cost; retain rejected suggestions and regressions. No autonomous
source repair, owner approval, deployment, equivalence claim or productivity gain
is granted by the research. Human usability remains a separate evaluation.

## Integration evidence

This checkpoint changes documentation and task routing only. The retained
[validation transcript](quality-metrics-validation.txt) records passing schema,
development-method, repository-status and handbook tests (21 stale/invalid-state
controls). The stale snapshot after these edits is expected; review and record it
with the existing handbook command, then rerun the freshness check. No coverage collection, complexity
measurement, new mutation campaign or compiler/resource qualification ran here.
Existing pending receipts and previously reported aggregate blockers remain open.
