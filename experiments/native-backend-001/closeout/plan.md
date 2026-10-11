# M3-GATE closeout checklist

Started 2026-09-05 after the P04-P08 batch, not a preregistration of already
observed results. Governing authority: ../preregistration.json and
../../../tasks/M3-GATE.json. Existing candidate weights, fixtures, budgets and
failure history stay unchanged. Only the direction and first contract/TDD slice are now authorized by Decision 0044;
no production implementation is completed here.

| Step | Status | Depends on | Deliverable and completion condition |
| --- | --- | --- | --- |
| C1 Evidence reconciliation | complete | completed P01-P08 campaigns | [evidence.json](evidence.json), [validation receipts](validation.json): exact inventory/negative controls, recomputed timing summaries and current-input reconciliation; real red/green tests and strict local artifact audit pass. |
| C2 Candidate/research audit | complete | existing research; C1 for final claims | [research.md](research.md): eight candidates, ten hard constraints and twelve strata mapped to evidence, uncertainty, contrary findings and implementation obligations; material moving sources rechecked. |
| C3 Comparison/challenge | complete | C1, C2 | [comparison-results.json](comparison-results.json), generated from [judgments](comparison.json): original weights, leave-axis-out and plausible intervals; unknown runtime axis remains null, no forced winner. |
| C4 Recommendation | complete; approved | C3 | [proposal](../proposal.md) and review-package [Decision 0044](decision-0044.md): strongest alternatives, contracts, costs, reversibility, triggers and M3-001 through M3-007 slices. The original draft is retained; [accepted authority](../../../spec/decisions/0044-reversible-direct-llvm-native-baseline.md) binds the same proposal. |
| C5 Validation/synchronization | complete | C1-C4 | Preapproval: eleven focused tests and strict artifact audits pass on Windows/Ubuntu; the full repository gate passes. [Package bindings](package.json) bind the deliverables; [validation](validation.json) retains all attempts and final receipts. |
| C6 Owner promotion | complete | C5 | Owner hereswilson explicitly approved Decision 0044 on 2026-09-05. [Owner review](owner-review.json) preserves the proposal and preapproval package bindings. Five additional fail-first cycles, fourteen focused tests on Windows/Ubuntu, strict artifact audits and the full acceptance-promotion gate pass. Final metadata synchronization receives resealing and focused/schema/status/development checks. M3-GATE is complete; next is M3-001. |

## Execution and stop rules

- Reuse the earlier P01-P03 record checkers. Preserve both failed and repaired
  batch receipts. Keep new closeout Python under this directory so the frozen
  batch's root-module input inventory is not changed by its later reviewer.
- Use TDD for admission, scoring and completion-policy behavior; research and
  documentation get validation, not manufactured failing tests.
- Recorded replay never means fresh native execution. Strict local audit must
  reject missing, changed or escaped artifacts. A clean checkout can validate
  captured reports while explicitly reporting that scratch was not replayed.
- Recompute comparison only from admitted evidence and documented judgments.
  Rerun an expensive probe only for an affected input/semantic change or a
  decision-relevant unresolved observation. Retain old attempts; no cherry-pick.
- Investigate a gap if mandatory for this gate or capable of changing the
  recommendation. Do not silently broaden into a ninth candidate, new paid or
  remote campaign, public release, semantic change, SDK install or ABI freeze.
- C1-C5 are agent-executable. C6 is not: present the choice and stop. Approval
  of this execution process is not approval of an unseen architecture.

Progress and evidence links are updated in this file at each closeout boundary.
The final check script enforces deliverable bindings and the owner boundary;
human research judgments remain visible, not represented as proven by a script.
