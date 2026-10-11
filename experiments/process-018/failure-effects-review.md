# B6 failure, effects and staging review

PROCESS-018, 2026-09-29. **Finite B6 research/handoff review complete.**
Finite scope: F20/F23/F24/F28/F29; F27 recovery and B1/B3/B5/B7/B8/B9 interactions.
This is research/handoff, not approval of handlers, exceptions, macros or cleanup syntax.

## Question and existing authority

Can an acquisition-bound cleanup plan preserve first failure, secondary failures
and observable state as reliably as explicit cleanup and a mature scoped construct?
What does this settle about ANVL's existing effects and constant evaluator, and
what must still be decided before introducing richer control or staging?

Retain Decisions [0026](../../spec/decisions/0026-bounded-closed-effects-contracts-resources.md),
[0028](../../spec/decisions/0028-executable-semantic-ops-reference-machine.md)
and [0021](../../spec/decisions/0021-finite-target-aware-constant-engine.md).
Closed alloc/io/panic summaries are not runtime handlers or permission grants.
Language panic unwinds completed affine values; ResourceAbort has no cleanup promise.
Contracts remain bounded total checks; constants use an allowlist, not arbitrary
compiler-time programs. Research cannot enlarge these contracts.

Reuse [managed screening](managed-screening.md),
[systems screening](systems-screening.md),
[dynamic API screening](dynamic-api-screening.md),
[declarative screening](declarative-screening.md) and
[interactive screening](interactive-screening.md).
Their prior runs retain their original provenance; they are not new B6 executions.

## Selected primary sources and contrary evidence

Accessed 2026-09-29, selected sections only; no whole-language review claim.

- [Java SE11 JLS14.20.3](https://docs.oracle.com/javase/specs/jls/se11/html/jls-14.html#jls-14.20.3):
  acquisition order, reverse cleanup and compiler translation through
  addSuppressed. This makes completed acquisition the cleanup boundary.
- [Java11 Throwable](https://docs.oracle.com/en/java/javase/11/docs/api/java.base/java/lang/Throwable.html):
  suppression can be disabled; self-suppression raises IllegalArgumentException.
  Thus "always preserves every failure" needs qualifications even for this mature
  mechanism. We will execute these contrary witnesses with the installed JDK11.
- [OCaml5.4 effects](https://ocaml.org/manual/5.4/effects.html), control inversion,
  fibers, unhandled effects and linear continuations: useful producer/consumer
  inversion with runtime-managed stack segments. Dynamic at-most-once resumption
  does not enforce at-least-once; abandoned continuations can retain fibers and
  resources. Unhandled effects are runtime exceptions, not statically ruled out.
  These are documented implementation choices, not our OCaml measurements.
- [Koka rolling book](https://koka-lang.github.io/koka/doc/book.html),
  sections 3.4.10-12: polymorphic handlers support zero/one/multiple resumptions.
  Finalization of a non-resuming action does not alone prevent repeated cleanup
  under multiple resumption; raw control explicitly transfers that responsibility.
  No Koka runtime qualification or version-wide safety claim.
- [Rust procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html),
  security/hygiene: compiler-process resource access and unhygienic expansion
  distinguish execution authority from name capture. Hygiene is not a sandbox.
- [Rust constant evaluation](https://doc.rust-lang.org/reference/const_eval.html),
  allowed const expressions/const functions: loops and const calls can improve
  expressiveness; evaluation uses target rather than host widths. This does not
  justify removing ANVL's finite limits or admitting compiler plugins.
- Historical routes remain [Common Lisp](../../research/languages/common-lisp.md),
  [Scheme](../../research/languages/scheme.md), [CLU](../../research/languages/clu.md)
  and [Eiffel](../../research/languages/eiffel.md): recovery policy, dynamic
  re-entry, abstraction and behavioral contracts are distinct capabilities.
  Their scoped C1 sources are reused, not newly executed.

## Frozen cleanup probe

Installed Temurin 11.0.32.1+1, javac 11.0.32.1; Windows x64.
No installation, external I/O, dependency, production edit or benchmark framework.
One Java source, synthetic two-resource fixture, three candidate mechanisms:

1. Explicit manual acquisition/cleanup with a bounded completion record.
2. Java try-with-resources and its native suppressed-exception behavior.
3. Fixed two-entry acquisition ledger, reverse cleanup, bounded completion record.
   This requirement-derived challenger combines known ideas, not a novel runtime.

Shared contract: acquire A then B. Failed acquisition creates no resource.
Body records a local write of 7 before optional failure. Each acquired resource
gets one close attempt in reverse order, even if another close fails. Close
failure occurs before release, leaving that resource open. First failure remains
primary; subsequent cleanup failures are secondary in observed order. At most
two secondary slots. The counter models persistent effects but is not real I/O.
Manual/ledger paths catch the fixture's Problem, not Java fatal Error.

Literal expectations, written before implementations; no candidate generates
the oracle. AA=acquire:A, AB=acquire:B, X=body, CB=close:B, CA=close:A.

| Case | Injected failures | Trace | Primary | Secondary | Open | Write |
| --- | --- | --- | --- | --- | --- | --- |
| normal | none | AA,AB,X,CB,CA | none | none | 0 | 7 |
| acquire-a | acquire:A | AA | acquire:A | none | 0 | 0 |
| acquire-b | acquire:B | AA,AB,CA | acquire:B | none | 0 | 0 |
| body | body | AA,AB,X,CB,CA | body | none | 0 | 7 |
| close-b | close:B | AA,AB,X,CB,CA | close:B | none | 1 | 7 |
| body-both-close | body,close:B,close:A | AA,AB,X,CB,CA | body | close:B,close:A | 2 | 7 |
| acquire-b-close-a | acquire:B,close:A | AA,AB,CA | acquire:B | close:A | 1 | 0 |
| both-close | close:B,close:A | AA,AB,X,CB,CA | close:B | close:A | 2 | 7 |
| body-close-a | body,close:A | AA,AB,X,CB,CA | body | close:A | 1 | 7 |

Nine cases times three candidates = 27 rows. Additional native-only boundaries:
same exception object from body and close produces IllegalArgumentException;
suppression-disabled body exception retains no suppressed close error. Both must
still attempt close. They are outside the distinct, suppression-enabled contract
above; no claim the other candidates are equivalent for arbitrary Throwable.

TDD: all three candidate stubs must fail a literal oracle before implementation.
Then 27 rows and two boundaries pass. Faults: ledger omits B cleanup (normal case
must fail); manual overwrites primary on cleanup failure (body-both-close must
fail). Unrelated candidate paths must still pass. Compile error or unrelated
failure is not a killed fault. No more than two diagnosis/repair rounds before
recording unresolved failure; keep the original oracle.

Compile --release 11 into target/process-018/failure-effects; compiler timeout 60s,
each Java invocation 10s; heap 64MiB, metaspace 64MiB, stack 512KiB. Capture output
then reject over 32KiB (post-capture bound, not a streaming memory guarantee).
No timing ranking: tiny injected exceptions and logical resource counts cannot
qualify OS cleanup reliability, allocation cost, cancellation, OOM, RSS, runtime
handler efficiency or ANVL speed. Report exact traces, attempts, retained failures
and remaining open resources instead.

## Frozen ANVL boundary replays

Run these existing tests once, serially, cargo --offline --locked; per invocation
deadline 60s. They are regression replays, not fresh TDD or source feature promotion.

- anvl-type/effect_contract_resource:
  function_calls_are_forbidden_in_contracts_even_when_pure;
  contextual_function_effect_inclusion_only_widens.
- anvl-type/constant_evaluation:
  rejects_forbidden_or_non_copy_constants_and_suppresses_dependents;
  target_width_and_each_deterministic_limit_are_explicit.
- anvl-runtime/reference_interpreter:
  panic_unwinds_affine_bindings_in_reverse_completion_order;
  panic_drops_only_completed_affine_aggregate_fields_in_reverse_order;
  allocation_failures_preserve_the_semantic_boundary.
- anvl-runtime/core0_machine:
  contracts_execute_even_when_statically_discharged.

Eight tests. Checker tests consume source but do not execute that source.
Runtime tests construct executable IR; the allocation test establishes a
recoverable TryBox failure, not ResourceAbort cleanup. The discharged-contract
test deliberately supplies a false condition marked discharged to require the
reference machine's independent runtime check. Existing recursive-effect and
analysis-budget replays are reused from C1, not rerun to inflate coverage.

## Review exit and handoff plan

Close only when the above evidence is reconciled with alternative mechanisms,
current implementation limits and existing batch ownership. Keep unexecuted
handler, cancellation, macro sandbox and source-resource claims explicit.
Every disposition must include dependency, acceptance probe, approval boundary
and reopen trigger. The complete campaign and later feature work remain open.

## Executed results and evidence limits

Executed 2026-09-29. [Fixture](CleanupProbe.java) and
[commands/output](failure-effects-results.txt) retain the TDD, both fault runs
and eight ANVL replays. Preregistration SHA256
`b3262ece3295ba7bcf4f3a00460d24c05f487b0fefddd3961f3fd798cca4c35f`;
stub source `5a17b1015a395624dee6242cd5d74351ffa9ddd3716129a4ae171b4e9c41ee33`;
green source `b5a48ea05078abc7522767a4a58bde8686d525aa67af7c06377242d148d42a80`;
transcript `c07afc978de8a64b6059e29fe421d289bbd364906deefba7d02af901eb713ffe`.
The initial header omitted F28/F29's routing; corrected after execution without
changing cases, code, budgets, selection or oracles.

All 27 stub rows failed their literal expected trace/result. One implementation
then passed 27/27, plus the two native boundaries. Omitting B cleanup caused six
ledger failures including normal completion; replacing the primary failure caused
four manual failures including body-both-close. Other 18 candidate rows passed
in each fault run. Both native boundaries continued to pass. No setup failure,
repair, retry, timeout or output-cap failure occurred. This is two caught faults,
not a zero-surviving-mutant claim.

All three mechanisms are sufficient for the matched finite contract. In the
body-plus-two-close-errors case, exactly two close attempts leave two synthetic
resources open, write 7 unchanged, body primary and two secondary errors.
The acquisition-B failure attempts only A cleanup. These literal histories
distinguish acquisition, cleanup attempt, release and rollback. No timing winner,
memory-efficiency ranking or actual OS-resource guarantee follows.

Manual code duplicates acquisition/cleanup coupling; the ledger centralizes the
reverse loop but still requires registration after successful acquisition. Native
scoping removes that registration step here, but its exception-object protocol
has the two measured limits. This motivates a bounded explicit completion record
as a library/API candidate, not automatic adoption of Java exceptions. The
challenger's two slots are sufficient only for this two-resource contract.
A real dynamic resource list needs an overflow policy and failure-safe storage;
this witness does not establish behavior when diagnostic allocation itself fails.

The eight exact ANVL tests passed without edits:

| Existing boundary | What the replay supports | What it does not support |
| --- | --- | --- |
| Effects/contracts checker, two tests | Pure calls in contracts rejected with E5002/call; otherwise-identical function effects widen but do not narrow, E5001 on misuse | Runtime handlers, general subtyping or execution of these source contracts |
| Constant checker, two tests | Three forbidden forms rejected without accepted constants; W32/W64 widths and four configured limit failures distinguished | All possible constant forms, causal-path truncation, macro hygiene or compiler-plugin sandbox |
| Reference IR machine, three tests | Reverse binding/temporary drop lists and recoverable TryBox allocation failure | General source destructors, failed external release, cancellation or ResourceAbort cleanup |
| Discharged contract, one IR test | A false condition marked discharged still produces the exact contract panic | A sound proof producer or production optimization that may remove checks |

The partial-aggregate test asserts the exact temporary-drop list but not the final
Outcome. This narrower assertion is retained, not advertised as complete panic
validation. Strengthen it when B5/B10 changes cleanup/lowering, along with positive
and negative source-level lifetime cases; do not add a duplicate test just to
increase counts.

Current implementation inspection confirms
[three-bit effects and reverse-edge propagation](../../crates/anvl-type/src/effects.rs),
[saturating check-before-consume constant limits](../../crates/anvl-type/src/const_eval.rs)
and [separate panic/resource-abort paths](../../crates/anvl-runtime/src/lib.rs).
The selected 261-path compiler/spec binding remains
`f34f3cd2ed1fb4032253c0f70eff9c4515f222fb0b2241a2eb27a1342b06698e`.
The runtime dispatch calls unwind_panic for Panic, not for ResourceAbort.
The [source lowerer](../../crates/anvl-elaborate/src/lib.rs) still rejects
generic_or_contract definitions; IR/checker evidence does not remove that gate.

## B6 synthesis and prioritized development handoff

Subsequent checkpoint: the required current-consumer finite-query comparison in
the handoff below [executed in B8](tooling-query-review.md). Its research result
retains the worklist and records costly demanded evidence; this does not reopen
the accepted effect semantics or imply persistent incremental analysis.

**Finite B6 research/handoff review complete; no accepted semantics reopened.**
The simpler existing Result/closed-effect/finite-constant baseline remains
appropriate for its approved scope. Richer mechanisms solve different problems,
not necessarily the current one more cheaply. The historical
[effect candidate record](../effect-contract-resource-001/candidates.json) and
[model results](../effect-contract-resource-001/results.json) compare worklists,
SCC/constraint/row alternatives and contract/resource policies. These are dated
models, not fresh compiler benchmarks. Current implementation/replays plus the
new scoped-cleanup witness supply the bounded present-day check.

Open effect rows could preserve callback precision without fixed enumeration;
handlers can express control inversion, scoped services or search. Their strongest
case is reusable libraries whose actual effect depends on the callback. Their
cost is additional inference, capture/ownership, abandonment and resumption rules.
Our source review supplies counterexamples, not evidence that ANVL needs those
mechanisms now. Closed summaries deliberately cannot express an arbitrary
effect-polymorphic API; measure that deficiency on the B3/B5 consumer before
accepting a semantic expansion.

Three staging routes likewise serve different needs: ordinary explicit/library
adapters are easiest to inspect; typed generated adapters can remove repetitive
schema code while remaining checkable; runtime reflection or executable macros
offer dynamic/extensible behavior with additional metadata, build authority and
reproducibility obligations. Prefer the first sufficient route. No generated
adapter, macro sandbox or runtime reflection trial ran here; their earliest real
consumer is B7's schema boundary or B9's build action, not this cleanup fixture.

The following are development recommendations, not additional feature IDs or
authority to implement every row. Priority is local to this handoff.

| Priority / disposition | Owner, dependency and latest safe point | Acceptance probe | Approval boundary / reopen trigger |
| --- | --- | --- | --- |
| Now: retain Result, closed effects and total contracts (F23/F24) | B1/B6; Decisions0026/0028, existing checker/runtime; before changing effect identity | Preserve exact caller/callee and requires/ensures ordering, pure-call rejection and runtime contract checks; actual source execution when lowerer admits it | No new semantics now. Reopen on a real callback/API port requiring unacceptable duplication or lost precision |
| Next resource consumer: compare library completion record/scoped cleanup (F20/F23) | B5/B6/B7; admitted resource API and external-release contract; before public cleanup ABI | Port the nine histories to real admitted source, add ownership transfer, release failure, secondary-cap overflow and failed diagnostic allocation; verify actual remaining resources | Public precedence, catching, destructors or ResourceAbort guarantees require approval. Reopen on lost primary/secondary context or leaked released-ownership responsibility |
| Defer handler adoption; keep one-shot and multi-shot alternatives (F23/F24) | B3/B5/B6; real suspended callback/task/search consumer and lifetime contract; before continuation layout/API freeze | Zero/one/repeated resume, abandoned continuation, repeated external write, failed close, callback/FFI boundary; compare explicit state/callback baseline under same completion contract and measure retention/latency | Effect rows/handlers are new semantics. Reopen when baseline cannot express required behavior or measured composition cost justifies it |
| Retain finite constant subset; compare expansions only on unmet use (F28) | B1/B6/B10; Decision0021 and target semantics | Literal width/overflow/cycle/poison and all resource limits, including causal truncation; any const-call/loop extension must exhaust predictably without publishing partial accepted results | New allowed forms or decreased default limits need authority review. Reopen on a concrete static table/schema generator the library/build route cannot serve well |
| Prefer explicit or typed generated adapters before macros/reflection (F28/F29) | B6/B7/B9; actual schema/build consumer, source identity and explicit build grants; before generated-code/build-action interface freeze | Same schema round-trip and independent bytes; hygienic capture trap, duplicate effect, source-map error, denied file/network access, nondeterministic output and expansion exhaustion | Executable macro authority, reflection ABI or dependencies need approval. Reopen on measured repetition, open-world integration or diagnostic cost |
| Execute the finite-query comparison in B8, not a duplicate B6 engine (F24/P01/P03) | B8 with B6/B9/B10; current effect/dependency consumer exists, no concurrency prerequisite; before C3 B8 closure | Recompute/worklist vs finite rules vs demanded checked derivations on the C1 frozen-outline graph families; last/alternate-support deletion, stale rules, false absence and bounded explanations; preregister concrete limits before execution | No persistent query/public format adopted here. B6 retains current implementation; B8 owned the then-unexecuted current-consumer experiment. C5 follow-through: B8 has now executed it; retain the worklist and reopen only on a concrete query/maintenance bottleneck or changed contract |
| Keep recovery proposals data-only until checked/authorized (F27/P03) | B6/B8/B9; existing transaction/receipt authority, Common Lisp restart lessons; before automatic retry/recovery extension | Show retry does not undo an earlier write, missing authority never becomes a grant, stale proposal cannot commit; compare ordinary Result/manual retry | Resume/restart/retry semantics need approval. Reopen on an observed recovery need, not a claim that named restarts ensure safety |
| Qualify source/resource and backend correspondence (F20/F23/F24) | B1/B5/B10; executable source resource/contract lowering and accepted outcome profile | Strengthen aggregate-drop outcome witness at the changing production boundary; same completed-resource/error/effect traces on reference/SSA/native and bounded cancellation where supported | Research completion does not promote source support or target certification. Reopen on mismatched traces, incomplete budget comparison or foreign unwind |

This resolves the C1 request to make an execute/defer decision for the *current*
analysis consumer: execute in B8's imminent tooling/invalidation batch using one
owner and one corpus. It is not closed by old models or today's eight replays.
B5 is next in the campaign, with B1 alongside; B7/B8/B9/B10 and final reconciliation
remain. No foreign Koka/OCaml/Lisp/Scheme run, user productivity result, formal
safety claim, cancellation guarantee or new source feature is implied.
