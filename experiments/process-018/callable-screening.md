# Callable and abstraction screening: CLU / OCaml / Rust / Gleam

2026-09-29, PROCESS-018 campaign C1. **Selected-mechanism screening, not B3/B4/B6
closure or approval of new ANVL syntax.** Language-specific facts and inspected
source boundaries live in [CLU](../../research/languages/clu.md),
[OCaml](../../research/languages/ocaml.md), [Rust](../../research/languages/rust.md)
and [Gleam](../../research/languages/gleam.md). This record owns their shared
comparison and bounded executable probe, not a second feature list.

## Question and baseline

Can we make collection/API code concise without hiding when callbacks run, what
they retain, which effects occur, or who releases resources? F07/F08/F09/F10/F18/
F19/F23/F24 and P09 route to B3/B4/B6, with B5 for retention and B8 for usability.

[Decision 0025](../../spec/decisions/0025-bounded-second-class-access.md) admits
only short-lived second-class access and fixes callee/argument evaluation
left-to-right, once. It explicitly excludes closure capture. Existing private
fields and module visibility are abstraction foundations; function-type notation
in the grammar is not complete source-callable support. Nothing here extends
those permissions or changes current feature support.

## Comparative findings and worked boundaries

These are our derived comparison questions, not claims of equal implementations.

| Mechanism / relationship | Worked falsifier | Actionable ANVL consequence |
| --- | --- | --- |
| Encapsulation: CLU clusters, OCaml abstract signatures and Gleam opaque constructors share a representation-hiding goal; they are not identical module/type systems | Provide the same valid identifier through two private representations. A client must not construct an invalid value or depend on either layout. An over-abstract interface that also hides a required public element-type equality rejects a valid client. | Reuse visibility/records first. B4 must test both rejected misuse and accepted cross-module clients; add richer abstraction only if the port needs it. |
| Traversal: stack-bound producer callback versus resumable pull cursor versus eager materialization differ in suspension and storage, not just spelling | Compare two ordered streams `[1, 3]` and `[1, 4]` in lockstep without materializing either. Separately stop after the first element and check that later effects did not run. | B3 needs a two-stream case as well as the familiar single-stream transform. A single-stack producer is not a universal iterator replacement; explicit state remains a serious baseline. |
| Callback capability and invocation obligation are different axes | An absent optional value never runs its mapping callback. Dropping that callback may still release captured owned state. An API accepting only a consuming call capability cannot safely promise to invoke the same value twice. | Do not derive exactly-once completion or resource release from callback syntax/type spelling. Specify zero/one/many, synchronous/retained, failure and cleanup per API. |
| Labels and pipelines are syntax/API aids; currying/default erasure and evaluation order are semantic choices | In conceptual `pair(second: mark(2), first: mark(1))`, source-order evaluation gives trace `[2, 1]` while parameter-order lowering gives `[1, 2]`, despite the same bound values. | Preserve Decision 0025 when evaluating any future labelled lowering. Evaluate source expressions once before binding; decide defaults and partial application separately. This notation is a test sketch, not ANVL grammar. |
| Capture ownership is not determined solely by a `move` spelling | A closure owns a string but only reads its length twice. Conversely a closure returning/dropping that string cannot reuse that owned capture afterward. | B3/B5 must distinguish capture mode, call capability, escape and retained bytes. Do not clone data implicitly just to admit a callback. |
| Failure information crosses abstraction boundaries | Provider A returns an explicit parse error; provider B encounters an internal bounds failure. Collapsing both into one undifferentiated failure loses a caller-visible distinction. | Retain existing Result/effect authority. B6 must test public versus internal failure mapping, without importing CLU exception policy or Gleam sugar as an unreviewed shortcut. |

The historical opportunity is reuse of mechanisms, not revival of whole runtimes.
Modern compiler infrastructure and machine-readable diagnostics make bounded
lowering and explanations plausible. Whether an agent-facing view helps users
predict invocation/order is still a P09/B8 hypothesis; more compact text alone
does not settle it. Historical popularity is not a correctness oracle.

## Preregistered local Rust witness probe

Frozen before writing/running fixtures, 2026-09-29. Research-only assertions over
the installed Rust compiler/standard library, **not new ANVL implementation or
an ANVL TDD red/green cycle**. No compiler, library or harness dependency is added.
The existing Rust test runner supplies execution; the fixture must contain literal
expected observations, not an implementation generating its own expected data.

- Tool: Rust **1.96.0**, commit `ac68faa20c58cbccd01ee7208bf3b6e93a7d7f96`,
  host/target `x86_64-pc-windows-msvc`, edition 2024, unoptimized `rustc --test`.
  Existing repository toolchain; no network or install during execution.
- Corpus: one `callable-witnesses.rs` fixture, six runtime witnesses and two
  separately selected compile-rejection controls listed below. Hash the fixture
  before the first run; retain that identity and all outcomes.
- Limits: four compiler invocations (ordinary, one runtime control, two rejected
  programs), at most 30 seconds each; two test invocations, at most 5 seconds each;
  one thread; at most 1 GiB observed working set per process. Stop on a limit,
  unexpected error/code or failed ordinary oracle; do not modify the frozen corpus
  to obtain a pass. A fixture/setup correction needs a recorded amendment.
- The finite corpus has at most three input elements, no input search, threads,
  foreign calls, unsafe code, panic recovery or generated cases. Compile elapsed
  time/memory are only stop monitors, not comparative performance results.
- Artifacts go under an isolated `target/process-018/` probe directory. Keep
  source and a concise transcript in this experiment; no external writes.
- Record runtime pass/fail plus exact observed counterexample/control diagnostics.
  No speedup, allocation-free, whole-language safety or cross-target claim.

| Witness | Independent expected observation | Wrong behavior distinguished |
| --- | --- | --- |
| Absent optional map with owned drop witness | Body count `0`, drop count `1`, result absent | Treating FnOnce as required execution; leaking unused captured owner |
| Present optional map with owned drop witness | Body count `1`, drop count `1`, value `8` from input `7` | Skipped/repeated callback or missing cleanup |
| Owning read-only move closure accepted through an Fn bound | Two calls each yield `3` for the string `abc` | Assuming every move closure is consuming-only |
| Lazy inspection and take | No visits before consumption; result/visits exactly `[1, 2]` from `[1, 2, 3]` | Eager inspection or reading past take limit |
| Fallible iteration | Error `stop`, visits `[1, 2]`, next item still `3` | Continuing effects after first error or consuming remainder |
| Two independent pull streams | Exact pairs `[(1, 10), (2, 20)]` | Nested/cartesian traversal mistaken for lockstep |
| Compile control: twice through only FnOnce | Reject with `E0382` (moved callable) | Confusing permitted consuming invocation with reusable capability |
| Compile control: return closure borrowing local String | Reject with `E0373` (escaping borrow) | Admitting dangling captured reference |

Runtime negative control: change only absent-map oracle to expect **one** body
invocation via a cfg flag. The ordinary six witnesses must pass; that same corpus
with the deliberately false invocation assumption must fail exactly its absent
case. This is a falsified semantic assumption, not a mutation score for ANVL or
an independent implementation of Rust. The two compile controls are negative
programs, not two additional passing runtime tests.

## Future comparison and handoff

Research owner: PROCESS-018; implementation consumers retain B3/B4/B6 and the LOG
plan. No task-per-language or new feature IDs. Before callable/iterator/public API
freeze compare explicit state+functions, explicit scoped callbacks/cursors, and a
synthesized compact view that lowers to the same explicit operations. Treat the
last as an unselected first-principles candidate, not a new compiler requirement.

Use common inputs: empty stream, one/three elements, two unequal equal-length
streams, early stop, callback rejection, failure on item two, owned capture and
attempted escape. Oracles are literal event/drop traces and accepted/rejected
clients. Controls skip/double a callback, eagerly visit item three, reorder
side-effecting arguments, leak a captured owner, or expose a private constructor.
Measure correctness first; then peak retained bytes/allocations, source/repair
effort, compile time/code size and runtime. Stop a candidate on contract mismatch;
do not award shorter syntax a win after weakening ownership/effect behavior.

This larger comparison is **not preregistered or executed**: approved source
callables/capture and comparable implementations are missing. At B3 activation,
freeze exact ANVL revision, task corpus, supported targets, sample/search/time/
memory budgets and maximum attempts before outcomes. OCaml/Gleam/CLU compiler
installation or cross-language benchmark work needs its own approved scope.
Until then retain ordinary control flow and the accepted access contract.

For B4, first reuse an accepted records/visibility client rather than invent a
new trait system. Before abstract interface freeze add the two-provider valid/
invalid-client test and required type-equality witness. B6 owns first-error and
cleanup observations before any callback desugaring is admitted. Reopen when a
real LOG/library port cannot express these cases clearly, an accepted boundary
fails, or a frozen equal-contract comparison demonstrates a material improvement.

## Results

Executed 2026-09-29 with the frozen fixture, no repair/retry: **6/6 ordinary
runtime witnesses passed; the false exactly-once oracle failed its one intended
case (5 passed/1 failed); both invalid programs were rejected with the expected
E0382/E0373 codes.** Full command arguments, diagnostics and monitor readings are
retained in [the transcript](callable-witnesses-results.txt).

Fixture SHA256: `82f1e269c862f1d4d3c3880476b2b3a2000e2a14deae7e2f07cb88074a1faad7`.
The preregistration before this result append had SHA256
`edcee5cee4a56d394721a0eec0d2fad02934f5d1d9f4c9ecf533239e5dd4c8e9`.
Four compiler invocations and two test executions stayed within elapsed limits.
The process monitor sampled the launched rustup shim, not all descendants; short
test runs had no live sample. Its memory field is **not a verified aggregate peak
or hard memory cap**, and zero is not zero memory. No allocation/retention or
performance qualification follows. A future resource-cost trial needs complete
child accounting before running; this limitation does not alter the observed
semantic outputs or rescue any failed candidate.

Decision-changing result: a real compiler/library counterexample defeats the
assumption that a consuming callback type requires body execution. Cleanup of an
unused owned capture still occurs in this case. The results also keep capture
ownership separate from repeated call capability and lazy/error traversal.
They justify adding those distinct obligations to B3/B5/B6, not selecting Rust's
entire model or introducing ANVL callables without a decision.

Source screening is separate from these compiler witnesses. B3/B4/B6 deep reviews
remain open, including variance, dispatch/layout, retained callbacks,
panic/cancellation and public ABI decisions. CLU/OCaml/Gleam behavior was not run.

## B3 focused review: ordered streaming pipeline — preregistration 2026-09-29

The preceding C1 pass remains historical. B2's [data review](representation-contract-screening.md#b2-review-disposition-and-prioritized-development-handoff)
now supplies the immediate consumer: LOG-003 validates each complete record before
filtering, preserves the first line/failure and emits no successful summary after
an invalid record. This probe compares control/API mechanisms over already
represented record facts; it is **not** a JSON parser, live I/O or ANVL callables.

Freeze four research candidates over the same ordered input contract:

1. **Loop:** ordinary explicit accumulator and source loop, the ANVL baseline.
2. **Pull:** Rust `Iterator::try_fold`, same per-record operation, fallible early exit.
3. **ScopedPush:** synchronous producer calls a stateful fallible consumer; it
   cannot retain the borrowed consumer and must propagate its first error.
   This requirement-derived challenger separates traversal from validation/update
   without a resumable runtime, new syntax or generated framework. It is a scoped
   application of known callback ideas, not a novel control calculus.
4. **Eager:** collect raw records before running the same consumer. Treat this as
   a serious batch-processing alternative, but reject it for this stream contract
   if its read/validation history differs. No timing score for a rejected candidate.

Each record has `valid`, `selected` and `duration:u32`; validation is a supplied
fixture fact, not a decoder claim. The consumer validates, then filters, then
checks count/sum against u64 and a lowered test ceiling, then commits its local
summary. Failure exposes only its first line/category, never a successful partial
summary. The source records each pull (including EOF), validation/update attempt,
and its actual Rust Drop release. These are instrumented local events, not host
I/O or proof of all cleanup paths. Shared validation/arithmetic isolates traversal
costs; candidates are **not independent semantic oracles**.

Independent literal test cases, frozen before implementation:

| Case | Required result and observation |
| --- | --- |
| Empty | count/sum 0/0; EOF then one release |
| Selected 7, filtered 3, selected 2 | count/sum 2/9; read/validate each record in order, update only 1 and 3, then EOF/release |
| Filtered valid record then filtered invalid record | record error line 2; both records validated; no update or later read |
| Selected 7 then invalid filtered record | record error line 2, not a successful prefix; first update precedes the error |
| Selected 7, selected 1, invalid record; ceiling 7 | overflow line 2, not record error line 3; no third read |
| Invalid selected record before an overflowing value | record error line 1; no update or second read |
| Three selected zero durations; ceiling 1 | count overflow line 2 despite zero sum; no third read |
| Selected u32 maximum | exact count 1 and sum 4294967295; EOF/release |

Also freeze a Rust library witness using non-exact-size `from_fn` sources: zipping
left `[1,2,3]` with right `[10]` returns only `(1,10)`, but consumes left 2 while
discovering right EOF. An empty left does not advance right. No universal
"zip never consumes an unmatched item" promise. This is an explicit counterexample,
not a proposed ANVL iterator contract or foreign-language comparison.

TDD: stub processing first, three candidate tests must fail literal oracles;
allocator self-check and independent zip witness may pass. Implement minimal
control, then require all ordinary tests. Run Eager separately with the same
literal contract, retaining its first mismatch. Two compiled fault controls:
filter before validation (all three candidates must be caught) and double invoke
the ScopedPush consumer (that candidate must be caught). Require the expected
case/test and behavioral assertion, not any compiler or launch failure.

After correctness, measure only survivors on 0/1/1024/65536 valid records, selecting
every first or fourth record, duration 7. Expected count is ceil(N/stride), sum
is seven times that count; pulls N+1, validations N, update attempts that count,
one source release. Freeze one warmup plus five samples, rotate candidate order
per sample: 120 retained rows. Disable event-vector recording only for measurements;
retain operation counters. Reuse unchanged `admission_alloc.rs` with its direct
allocator self-check. Record instrumented nanoseconds, requested allocation bytes,
peak additional requested live bytes, residual live bytes and operation counters.
Input construction/output printing stay outside measurement. Limit additional
requests/peak to 64 KiB per cell and require zero residual live bytes; this is not
RSS, total-process containment or an ANVL allocation-free guarantee.

Installed Rust 1.96.0, edition 2024, Windows x86_64 MSVC; no dependency/install.
Unoptimized test binary; optimized `-O` executable for surviving comparisons.
Supervised limits: 60s per compilation, 30s each test/control, 120s measurements;
at most one red and one green attempt plus two setup repairs, one eager attempt,
one run per fault, one measurement process. Artifacts only under target/process-018.
Stop a candidate on a contract mismatch; no expectation repair. Record all outcomes,
hashes and limits. Existing six callable witnesses remain reused evidence, not rerun
for counts. No language-wide winner, ABI choice, token-efficiency or agent-benefit
claim can follow from this host experiment.

### Existing ANVL baseline replay — preregistration

Replay only `records_construct_in_source_order_and_project_by_declared_field`
in `source_records_text`: its reversed field-initializer order must produce the
independent literal 21, with complete graph-reference/SSA agreement on logical
W32 and W64. This checks the existing options-record baseline, not named calls,
closures or a new TDD cycle. One offline locked run; 120s build/test limit, no
expectation change or production repair in this review. Source test SHA256:
`007ccfb0b468278f9b0bd5c05d69fc13620b8120e6383791104a27f9088bc236`.

## B3 research synthesis and review disposition — 2026-09-29

**The finite B3 research/handoff review is complete; ANVL callables, generators
and ergonomic syntax are not implemented or selected.** Scope is F07-F09 and
P09's API question with B1/B4/B5/B6/B8 interaction gates. Earlier C1 statements
about open deep reviews retain their date; this section supersedes B3's review
status, not the evidence limitations or the other batches.

### Primary evidence and strongest alternatives

Sources inspected in this pass, alongside the earlier CLU/OCaml/Gleam/Rust
screening and [evaluation](evaluation-abstraction-screening.md) /
[dynamic API](dynamic-api-screening.md) dossiers:

- [Go's range-functions design account](https://go.dev/blog/range-functions)
  (2024-08-20, Go 1.23) explains push iteration, consumer stop and adapting to pull
  for independent streams. [The iter package](https://pkg.go.dev/iter), served as
  go1.27.1 during this read (not a claim of the latest release), requires stop on
  unfinished pull iteration and excludes simultaneous next/stop calls from
  multiple goroutines. Explicit cleanup remains part of the API.
- [Go's iter implementation](https://go.dev/src/iter/iter.go), selected Pull
  implementation, uses runtime coroutine switching, completion/yield state and
  panic/Goexit propagation. This is rolling source inspection, not a pinned Go
  execution, cost measurement or proof that every push callback needs a coroutine.
  It is implementation evidence against treating push-to-pull adaptation as free.
- [Rust closure reference](https://doc.rust-lang.org/reference/types/closure.html):
  capture ownership and call traits are different; partial capture can affect
  drop timing; async lending adds restrictions beyond synchronous closures.
  [Iterator documentation](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
  exposes fallible short-circuiting and zip consumption boundaries. Rolling
  documentation is separate from the executed Rust 1.96 pin; no async qualification.
- [Gleam's use guide](https://tour.gleam.run/advanced-features/use/) explains its
  callback-last expansion and warns that complex expressions/overuse can reduce
  clarity. This supports an inspectable library-call view as an alternative to
  deeper syntax, not a measured ergonomic win.
- [C# named/optional argument guide](https://learn.microsoft.com/en-us/dotnet/csharp/programming-guide/classes-and-structs/named-and-optional-arguments)
  specifies expression evaluation in written argument order, not parameter order.
  [Python's default-argument tutorial](https://docs.python.org/3/tutorial/controlflow.html#default-argument-values),
  served as 3.14.7, illustrates once-created shared defaults.
  These are semantic contrasts, not C#/Python execution or an ANVL default policy.
- The existing [OCaml 5.4 record](../../research/languages/ocaml.md) supplies
  label/currying/optional-argument interactions and unspecified application order;
  [CLU's historical record](../../research/languages/clu.md) supplies scoped
  traversal and lockstep composition limitations. These dated selected-source
  screenings were reused, not newly replayed foreign compilers/full-paper reviews.

Our inference: one mechanism need not cover every traversal or API shape.
A direct loop is a strong simple baseline; a cursor supports independent demand;
a scoped push consumer avoids retained suspension in this synchronous case.
Escaping generators, asynchronous cleanup and arbitrary two-stream composition
have different obligations. Modern tooling can show expansions/captures/effects,
but it cannot erase those differences or establish intent merely by typechecking.

### Executed results and what they do not establish

[Source](streaming-pipeline.rs), [complete transcript](streaming-pipeline-results.txt)
and [documentation checks](callable-review-validation.txt) preserve this review.
One stub run failed all three candidate contracts (two controls passed); the
single implementation passed all five tests. Each candidate checks eight frozen
literal outcomes, full event order and counters. The zip witness confirms unmatched
left consumption while discovering right EOF, plus the empty-left boundary.

Eager materialization returned the correct ordered-filter total but failed the
frozen read/validation history, so it received no timing score. **This is a logical
source-consumption contract for this experiment, not a universal objection to
batching or a ban on bounded physical I/O buffering.** The filter-first fault
failed all three candidate event oracles; the double-invocation fault failed
ScopedPush's literal count/sum. Both compiled successfully and were rejected for
their intended assertions, not arbitrary nonzero exits. No retries or repairs.

All 120 retained measurement rows passed output/counter/release assertions.
Additional requested/peak/residual bytes were zero within the measured borrowed
pipeline phase. Inputs, traced correctness fixtures and printing are outside it;
this is not zero process memory, escaping-capture retention or an ANVL guarantee.
The CSV prints expected operation counts only after asserting actual telemetry
equality. The shared per-record step intentionally isolates traversal; agreement
between candidates is not an independent semantic oracle.

| Records / selection stride | Loop median [range], ns | Pull median [range], ns | ScopedPush median [range], ns |
| --- | --- | --- | --- |
| 1024 / 1 | 6100 [6000,7000] | 6200 [6000,7600] | 6100 [6100,7200] |
| 1024 / 4 | 6600 [5600,6900] | 6700 [5400,6800] | 6800 [6700,7000] |
| 65536 / 1 | 393600 [383400,405400] | 397000 [385700,405700] | 393600 [383200,400500] |
| 65536 / 4 | 449200 [366700,485200] | 420400 [394000,463200] | 455700 [367600,462100] |

Five samples/cell, one warmup, rotated order, single optimized host process with
operation instrumentation: ranges overlap; **no universal winner or mandatory
new syntax follows**. N=0/1 readings are timer-resolution noise and not ranked.
No cross-language, target, cancellation, cold compilation, dispatch/code-size,
token or human/agent productivity claim was tested.

The separately registered existing ANVL record-initializer test passed once:
literal 21, complete reference/SSA outcomes on logical W32/W64, four engine
executions. Inspection of source lowering still finds direct-declaration call
facts; function-type grammar is not evidence of a general closure implementation.
Decision 0025 still owns callee/argument source order, once-only evaluation and
short-lived access restrictions. Existing six callable witnesses are reused,
not rerun or added to this pass's test count.

Source SHA256: `73fafcf44c9d15cfd82e0b758fa6c6caa57ac5a6d62d6a44c7438d48bd855bb1`.
Transcript SHA256: `257b51ced725a0731f714e209f392ab2614786697e2a168bb592d25a705590bb`.
Pre-result preregistration SHA256:
`391c59a7a2edd2ed8b271d859b9093aa64ea1308ab1ce3e36f636226b2c280dd`.
Full source/input binding and red/green/control commands stay in the transcript.

### Prioritized development handoff

These are existing-batch recommendations, not additional feature tasks or
permission to change semantics. PROCESS-018 owns research upkeep; LOG keeps its
current implementation sequence.

| Priority / disposition | Owner, dependency and approval gate | Acceptance probe and reopen trigger |
| --- | --- | --- |
| 1 Retain direct calls, source loops and explicit options records | B1/B3, current LOG-003/004 consumer; Decision 0025 and current source support | Preserve literal first-error, once-only written order and no successful invalid prefix; existing record test is a baseline. Reopen only for an accepted-contract failure or unmet real API need. No new call-resolution policy. |
| 2 Library-first scoped traversal candidate; defer escaping closure adoption | B3 with B4/B5/B6 before callable/lifetime/ABI freeze; needs an approved callable proposal and actual admitted source implementation | Separately specify capture ownership, call capability, invocation obligation, escape, effects and dispatch/layout. Test zero/one/many calls, consumed capture rejection, invalid borrowed escape and release. Compare explicit state+function to scoped capture before accepting cost/clarity claims. Reopen on an actual callback port or diagnostic/resource failure. |
| 3 Keep pull/push and buffering choices behind an explicit consumption contract | B3/B5/B6 and LOG-005 qualification, after an actual streaming API exists; suspension/cancellation/runtime changes require approval | Two streams of unequal length, early consumer stop, first failure, unfinished stop and exactly defined cleanup traces; include retained state and adaptation cost. This host result cannot qualify panic/cancel/resumption. Reopen on a pipeline needing independent demand or measured retained work. |
| 4 Defer labels/defaults/compact-view selection; reuse explicit record baseline | B3/B8/P09 after callable/call-resolution semantics, before new syntax or productivity claims | Compare positional/options-record, labelled-call and inspectable expansion candidates under once-only source order. Include shared/default factory state, ambiguity and changed public defaults; freeze equivalent tasks and total verified-task costs before a scoped human/agent trial. Reopen on measured API friction, not character count. |

No inheritance, generalized generator, automatic allocation, new exception policy,
unspecified evaluation order or exactly-once callback guarantee is adopted by
analogy. The serious alternatives remain useful under different contracts.
Variance/subtyping and provider identity transfer to B4; owned/retained state and
scheduling to B5; panic/cancel/cleanup-failure precedence to B6; inspectable source
views and independent repair tasks to B8. Those batches must add evidence before
their own review closes. Public ABI, defaults and invocation policy are deferred
implementation decisions with explicit acceptance gates, not hidden assumptions.
