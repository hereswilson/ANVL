# Poly: a checked state machine can still do the wrong thing

Documentary review complete for [cognitive-fab/poly v1.8.0](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/release-notes-v1.8.md)
at 9931dc7, reviewed 2026-12-14 UTC. This is the state-machine language,
not Poly/ML. [Source review](../language-matrix/profiles/poly.md) ·
[Individual claims](../language-matrix/detail-profiles/poly.md) ·
[Watch](watch.md). No external code run or ANVL support change.

## Most useful result for ANVL

The project's [M3 study](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/m3/report.md) used one model, ten tasks,
four approaches and five runs each. Both Poly approaches passed admission
in every run. Five still failed independent scenarios, all on two tasks.
Plain TypeScript had no primary failures and used roughly **one third**
as many tokens per delivery. The primary comparison had a floor: no
reduction was possible against zero. Token totals include cache traffic;
these are not source lengths or bills. The report describes runner changes
during the study and disagreements between its oracles.

A narrower [strict-default change](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/v1/sr/s400-on-b8a8cfb.patch)
made previously admitted programs reject inputs outside their checked
domain. [Rescoring saved programs](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/v1/sr/sr2-report.txt)
changed failing boundary cases to passes without changing the clean
verdict. [Fresh trials on just those two tasks](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/v1/sr/sr3-report.txt)
reported zero affected runs out of twenty, previously five. Neither
exercise repeats the original four-arm comparison. These are project
reports, not an independently reproduced result or a ranking.

**B8 next edit trial (F32/F34, P01/P03):** keep the
[existing change checks](../../crates/anvl-change/tests/verified_change.rs)
and compare an ordinary patch plus fresh check with a proposed correction
anchored to a syntax node and its prior digest. First reformat, then change
the predicate at that location. Reject the stale fix without a write. On
the [telemetry validator](../../examples/telemetry-validation/validator.anvl),
hand-label the endpoint and both adjacent values for the intended contract.
Deliberately change inclusive to exclusive: a valid program with the wrong
output must fail the task. Count correct deliveries, failed retries, review
time, wall time, tokens and peak memory under identical budgets. Keep the
simpler route unless total cost improves at equal correctness and authority.
Do not turn a finite *test sample* into a new restriction on valid inputs.

## Two checks to borrow, not a new ANVL runtime

- **B10, bounded analysis (F24).** [Poly's reference check](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-ref/src/tv.ts)
  compares verdict, reason, post-state and ordered intents against lowered
  behavior. A reachable failure, a search cut short and a property whose
  premise never fires need different reports. At the next applicable
  reference/SSA comparison, seed a reordered pair of observable effects,
  an unreachable guard and a depleted bound. The first must yield a
  mismatch; the other two must not establish success. Compare against
  independently expected traces. Stop if existing checks already detect all
  three distinctions or the added search exceeds the consumer's budget.
  [Upstream observations](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/examples/language-findings.md) include
  a heap exhaustion and a **different**, retracted heap attribution due to
  machine contention. Do not infer memory gains from a shared-host timing.
- **B5/B7, only when a retryable effect exists (F24/F27).** A local
  [ledger transaction](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-runtime/src/ledger-store.ts)
  does not include a remote endpoint. With a deterministic stand-in, record
  an external write, drop the acknowledgement and interrupt before local
  completion. Compare no retry, retry with the same key while honored,
  and retry after expiry. Count endpoint writes independently of replay.
  An expired attempt must remain unresolved rather than be repeated blindly.
  Make the endpoint ignore the key and verify that the duplicate is visible.
  [PS23](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/04-semantics.md) distinguishes a new intent from a retry;
  [the worker](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-runtime/src/worker.ts) measures elapsed
  time from the first allow. Recheck the exact window edge and a delayed
  start. Do not assume a provider honors a key or widen ANVL host access.

Reopen affected rows on changes to the action-domain default, checker
bounds, effect clock, provider contract, approval roles or study design.
Keep historical results attached to their original runs. A newer release
or changing test count alone does not upgrade a claim.
