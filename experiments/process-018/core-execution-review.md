# B1 accepted-core execution review

PROCESS-018, 2026-09-29. Status: finite B1 review complete; source gaps remain.
Scope: accepted source/control contracts, current implementation and boundary
claims; no syntax redesign, production change or new feature approval.

## Question and sources

Can the current source path support the claimed ordered scalar/while/call subset
without confusing checker or executable-graph coverage with source execution?
Reuse the [LOG plan](../log-cli-001/plan.md), [Decision0048](../../spec/decisions/0048-checked-count-fixed-width-shifts.md),
[B2 numeric/budget review](representation-contract-screening.md), [B3 traversal](callable-screening.md),
[B6 failure review](failure-effects-review.md), and [B10 assurance](backend-assurance-review.md).
The selected current lowering implementation constructs ShortCircuit and While
operations; constructing the RHS graph is not evaluating it. Statements outside
the supported assignment/expression subset are rejected, not silently executed.

Primary-source refresh accessed2026-09-29:
[Rust operand order](https://doc.rust-lang.org/reference/expressions.html#evaluation-order-of-operands)
and [conditional Boolean evaluation](https://doc.rust-lang.org/reference/expressions/operator-expr.html#lazy-boolean-operators)
separate order, conditional effects and result. [Go order](https://go.dev/ref/spec#Order_of_evaluation)
orders calls/communications but leaves other relative evaluations unspecified.
These are design precedents, not equivalent complete ANVL contracts or performance
measurements. The accepted left-to-right contract is deliberate. Scheme tail
space, CLU traversal and APL grouping alternatives are already reviewed in the
linked campaign records; no tail guarantee, iterator syntax or reassociation
follows from surface similarity.

## Frozen bounded replay and oracle review

Read before execution: source_while.rs, source_unsigned.rs,
authority_clarifications.rs, log002_batch.rs and target.rs in anvl-elaborate/tests.
Run these five existing integration test binaries with --locked --offline,
--test-threads=1. No full workspace or foreign compiler comparison needed.
One Cargo call, <=180s, then up to one call for each of the two deliberately
ignored authority probes, <=60s each. Output<=131072bytes postcapture per call.
Use existing Run-Bounded process helper; timeout/setup failure is not a defect
witness. Record exact test and compiler/spec input hashes. At most one setup-only
repair; stop on unexpected semantic failure and retain it, no expectation tuning.

Expected normal outcome: all nonignored tests pass; two known ignored probes
stay explicitly unqualified. Run those two separately, expecting real pipeline
rejection of indexed inout and unit-return signatures. A mere nonzero exit is
insufficient: retain the exact unsupported reason and failure location.
No test rename/patch or removal of ignore markers.

Independent literals include loop results1/3/6 as appropriate to the named
fixture (zero iterations preserves9; empty skipped body returns7), checked
Overflow, u64 total8589934606, fixed-width shift0/254/1/4, invalid count retaining21
rather than reversed22, and call preparation retaining12 without entry versus
after-entry retaining12 with entry. Invalid mutation/type/scope/target/admission
must fail in the named layer. Logical W32/W64 tests are not two native machines.

Review oracle limits as well as counts. target_width_flows... alone is engine
agreement, not independent arithmetic evidence; neighboring literal tests supply
that evidence. The short-circuit affine-environment test discards tested's Boolean
value: it witnesses selected RHS panic and surviving label, not all truth-table
results. Record an actionable test-strengthening obligation, not a false complete
operator claim. Normal integration success must not hide ignored feature gaps.

## Alternatives and stop rule

Retain accepted ordered/checked source semantics. Eager Boolean lowering is a
semantic mismatch when an unchosen RHS panics; unchecked/reordered arithmetic
changes observable failure/state. Those are falsified alternatives, not faster
implementations of the same contract. A valid implementation challenger may
specialize loops/short circuits only after preserving full observations and
budget units. B2's retained cost evidence already exposes the budget-model issue;
do not add a benchmark merely to find a different headline.

The synthesized candidate is a reusable source-observation contract per feature
(value, effect prefix, failure, admitted target, resource unit), consumed by
reference/SSA/backend checks. Prefer existing fixtures/receipts over another
framework. Benefits in human/agent effort remain unmeasured. Completion is an
evidence-backed no-reopen disposition plus prioritized missing-path handoff, not
implementation of unit returns, all integers, variants or general control forms.

## Results and accepted-contract disposition

Finite B1 review complete. [Raw commands, bindings and results](core-execution-results.txt)
retain the exact inputs. Normal run: **25 passed, two ignored** across five suites.
Explicit replays: indexed inout rejects with Unsupported("inout_place"); the
omitted-unit case rejects with Unsupported("signature"), before the explicit-unit
case is reached. These are two current unsupported-source failures, not two
passing features or new regressions. No unexpected failure, timeout or retry.
Compiler/spec261-path root remains
f34f3cd2ed1fb4032253c0f70eff9c4515f222fb0b2241a2eb27a1342b06698e.
No production/test file was edited, and no fresh TDD cycle is claimed for replay.

The literals and rejection checks support retaining the accepted subset. The
short-circuit test's unused tested value limits this particular oracle; this
is not proof that no other test covers Boolean results. Strengthen at its changing
source boundary with both values and effect histories. Ordinary source widening,
general loop/break/continue, unit signatures, indexed call places, all integer
widths, source variants/matching and contracts remain separate consumer work.
The inspected grammar/checker/graph paths do not qualify their source lowering.
B9's real u16 rejection and B10's stale native bindings remain negative evidence.

No evidence justifies redoing the accepted order/bitwise/control design. A
non-reopening decision is meaningful: eager RHS execution or reordered side
effects violates the frozen contract; library traversal, optimized graph lowering
and checked source views remain legitimate same-contract alternatives.

| Priority / disposition | Owner, prerequisite and latest safe point | Acceptance probe | Approval and reopen trigger |
| --- | --- | --- | --- |
| Retain accepted core; strengthen source result/effect oracle | B1/LOG-002 and PROCESS-016, current admitted subset before next source promotion | Explicit AND/OR truth table including false results, skipped/selected panic and once-only mutation; fail an eager or wrong-result mutant, retain affine label checks | Tests under existing authority; new behavior requires approval. Reopen on counterexample, not syntax popularity |
| Implement existing source-subset gaps when required, not semantic redesign | B1/PROCESS-016/A1 with LOG-003/004, LR12/LR17 accepted direction and exact current rejections | Indexed argument place failure preserves earlier12 without entry; unit omitted/explicit returns Unit and42; fresh red/green plus complete reference/SSA W32/W64, no ignore counted as pass | Source/admission implementation follows existing task scope; any changed contract needs owner approval. Reopen before claiming these APIs executable |
| Keep wider control/type/variant support explicitly consumer-gated | B1/B2/B3/B4, actual source program and approved grammar/type contract before support or callable/API freeze | Hand-derived branch/match/early-exit outcomes, duplicate/missing pattern, payload ownership, unsupported integer and malformed admission; source-to-output, not graph-only | New forms/semantics need existing gate. Reopen for useful port blocked by the subset; all-integer or variant grammar is not implementation |
| Resolve resource-profile units before full-line/default claims | B1/B2/B5/LOG-003, retained data-budget mismatch and real app input | Separate cumulative/live/physical quantities; just-enough and one-below per engine, no incomplete-equals-agreement, exact first failure and committed prefix | Defaults/shared cost contract require approval. Reopen for workload/profile change, never simply raise fuel to hide failure |
| Requalify every claimed backend consumer on current bindings | B1/B10/PROCESS-017/M3-001/003, B10 stale exporter inputs and current SSA contract | Source/reference/SSA/current native or supported Wasm observations; shift signedness/count/order, overflow, unchosen effects, malformed transport and target controls | Existing backend gates; no new target/ABI here. Reopen on producer/toolchain drift or mismatch; dated results preserved |
| Defer notation/inference changes to correct-task evidence | B1/B8/P09, same accepted semantics and representative user tasks before syntax/productivity claim | Ordinary source versus inspectable view/notation, hidden outcome tests and order questions; total token/time/repair/diagnostic cost, not character count | New syntax and participant work need approval. Reopen on measured friction; reuse B8 study rather than another survey |

This supplies the tenth finite batch review. Final cross-record C5 reconciliation
is separate; no full language, LOG delivery or broad PROCESS-018 completion follows.
