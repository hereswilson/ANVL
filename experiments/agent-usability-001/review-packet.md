# M1E-004 owner review packet

## Approval requested

Approve Decision 0035 exactly as proposed in `proposal.md`, then permit the
fail-first implementation and scored execution of the 240-cell-per-agent
M1E-004 benchmark using a fresh, uncontaminated agent condition.

## What approval means

You are approving:

1. a fixed 100-task, five-stratum corpus;
2. `C0` source-only versus `C2` full verified semantic workflow on all tasks;
3. `C1` compact semantic reads and `C3` raw semantic context on the balanced
   20-task V1 subset;
4. secure success as the only confirmatory outcome;
5. the fixed-corpus paired analysis and no-population-claim boundary;
6. fresh isolated rollouts with hidden deterministic oracles, no internet, and
   transcript/solution-metadata review;
7. one genuine agent/model condition if that is all that can be reproduced,
   with repetitions or additional conditions only when genuinely available;
8. the 240-rollout and per-rollout resource ceilings in the proposal;
9. null or unfavorable results being published and allowed to select the
   source-only control;
10. no scored execution before this approval is recorded.

You are not approving a positive result, new language semantics, cross-language
claim, human-productivity claim, general model claim, adoption claim, or model
provider spend beyond the frozen caps.

## Evidence already complete before this gate

- The guide, decisions, frontier, M1E-003 production surface, and M1C-003 pilot
  were audited.
- The research record contains 46 primary, official, research, local, and
  contrary sources across all eleven required strata.
- One hundred task identities and exact dependency-free task generation are
  frozen: twenty tasks in each of five strata.
- The deterministic harness emits 200 primary and 40 ablation cells.
- Sixty-five source-changing gold solutions passed the existing verifier.
- All 195 seeded wrong/type/incomplete source mutations were rejected.
- Twenty structured-review and fifteen required-abstention tasks have explicit
  accepted outcome sets.
- A blind, anchored review rubric freezes review timing, decisions, five
  ordinal dimensions, burden counts, blinding, missingness, agreement, and
  adjudication. It is used only by genuine independent humans; unavailable
  review is never replaced with an LLM or fabricated timing.
- No scored result exists and no Decision 0035 file exists.

After the initial packet freeze, the first locked/offline Ubuntu/WSL oracle
attempt caught an integral-serialization defect: PowerShell had emitted some u8
oracle numbers as JSON floating values such as `19.0`, although Windows cast
them back before validation. Before approval or scoring, freeze revision 2 made
the arithmetic explicitly integral and added a Linux stream/oracle checker.
Windows and a Linux-built locked/offline Ubuntu/WSL compiler now agree on the
revised corpus hash, validate all 65 gold source changes, and reject all 195
seeded mutations. No task meaning, source or gold source bytes, condition,
score, or treatment outcome changed.

## Central tradeoff

The selected design costs 40 more rollouts than a binary benchmark but explains
whether any effect comes from compact semantic reads, verified transactions, or
merely extra context. Running all four conditions on all tasks would cost 160
more rollouts without strengthening the primary `C2-C0` estimate.

The stricter tradeoff is methodological: because the current researcher saw the
generator and gold, this session cannot be a valid participant. Scoring needs a
fresh no-history agent task/process with only public packets. If no such
condition can be established, the correct outcome is a published execution
blocker, not a simulated benchmark.

## Recommended owner disposition

Approve. The protocol is conservative, causal, security-aware, resource-bounded,
and capable of returning “source-only is still best.” It answers the guide's
M1E-004 question without consuming COMP0 or later human-study claims.
