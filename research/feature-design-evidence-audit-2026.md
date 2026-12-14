# Planned feature and design evidence audit

PROCESS-018, 2026-09-25. Non-authoritative coverage audit and follow-up routing.
No candidate implementation, new semantics, approval, optimality claim or fresh
whole-repository qualification follows from this document.

## Result and scope

The project has a substantial research/experiment process, but not every planned
capability has a frozen, executed comparison. The important gaps are **composition
soundness, executable concurrency, callable/abstraction/cleanup choices, practical
libraries, and consumer-specific cost evidence**. Reuse existing decisions and
experiments; do not start 34 separate studies or add a second feature database.

Reviewed the 34 capability rows and nine prospective rows in the
[inventory](language-feature-inventory-2026.md) and
[comparison register](feature-comparison-and-prospects-2026.md), the 14 dimensions
of [DESIGN.md](../DESIGN.md), all 34 frontier records in the
[design ledger](../experiments/design-coverage-001/ledger.json), and the planning
fields of the 19 HC concepts, 51 RI ideas and 13 synthesized RX experiments.
The [AI survey](ai-native-positioning-2025-2026.json) contributes 11 findings,
not 11 additional language features: its F01-F11 IDs are survey-local and must
not be confused with the capability inventory's F01-F34.

This is record-level breadth and selected evidence inspection, not a new deep
literature review of every language, a test rerun of every result, or proof of
complete language coverage. Existing source matrices retain their original dates;
the focused concurrency refresh is linked below. Models, source witnesses and
production measurements remain different evidence classes.

## Shared design-review process

2026-10-05 carry-forward: [Sun's consumer map](languages/sun.md) adds a partial
documentary comparator, not new experiment families. B3/B5/B6 consume scoped
borrows, capture escape and blocking join/guard cleanup; B9/B7/B10 consume typed
bundles, exact identity and target/compiler/native-archive substitutions; B2/B7
consume matrix views and explicit accelerator transfer/reuse; B8 and the existing
application path consume version-bound friction and inspectable tooling. Its
table supplies controls, metrics and stop/reopen conditions. Existing F/P rows,
authority and frozen evidence remain unchanged; no winner or support promotion.

The same dated carry-forward adds [Vx](languages/vx.md) for flat compiler layout,
placement and the distinction between hardware capability, emitted mechanism
and measured cost (B2/B5/B6/B7/B8/B10). [Kaikai](languages/kaikai.md) contributes
task/effect/counting composition and local-first compiler context plus small,
historical negative/null AI-tooling comparisons (B3/B5/B6/B8/B9/B10, P01).
Their dossiers own unrun discriminators, metrics and stop/reopen triggers.
The [language watch](languages/watch.md) reports upstream changes without
reopening accepted authority or promoting ANVL support.

2026-12-14: [Blood](languages/blood.md) supplies counterexamples for the next
guarded scan (B2/B10), resource and service boundary (B4–B7) and stale edit
comparison (B8, P03/P06). These are unrun checks, not new implementation gates.

The **Design pressure-test checkpoint** in [CONTRIBUTING](../CONTRIBUTING.md)
owns the process; this audit owns coverage/gap routing, not a duplicate checklist.
Use that process in each existing task/experiment before a difficult-to-reverse
choice is frozen. It requires strongest pro/con cases, contrary evidence,
decision-changing tests, appropriate evidence and a timed disposition. Decisions
0017/0019 retain proportionality and first-principles candidates. Missing evidence
means plan/incomplete; record coverage cannot certify scientific adequacy.

Applied follow-through: the
[concurrency plan](../experiments/memory-model-001/concurrency-comparison-plan.md)
now contains a candidate-by-candidate challenger review, separates fact/inference/
unrun hypothesis, and identifies concrete contract gaps. No candidate is selected.
The document map in DESIGN assigns one home per record and separates current
guidance from README milestone history without moving bound evidence paths.

### December review handoff

Source review complete for the [eight December snapshots](languages/README.md#december-reviews).
These comparisons reuse existing cases. The proposed variants are **not**
executed results or additional delivery gates.

| Trigger | Reuse | Distinguishing check and stopping rule |
| --- | --- | --- |
| B8/F32/F34, next agent-assisted edit | [MoonBit](languages/moonbit.md), [Poly](languages/poly.md), [Sun](languages/sun.md), [Vx](languages/vx.md), [verified change](../crates/anvl-change/tests/verified_change.rs) | Compare search with revision-bound references and explicit omissions. Change a second file after planning; leave a namesake alone. Interrupt checking a known error. Neither a stale result nor an empty list can substitute for a completed check. Reject missed boundaries or changed oracles regardless of tokens saved. |
| B9/B10, next package or interface cache | [Sun](languages/sun.md), [Vx](languages/vx.md) | Preserve timestamps but change bytes, then change only the target or runtime. Separately move an unchanged library and tighten a constraint that breaks a client. Require clean-build decisions and unchanged authority; measure reuse time and storage. Fall back on incomplete summaries. |
| B2/B10, next text or search optimization | [Kaikai](languages/kaikai.md), [Blood](languages/blood.md), [text cases](../crates/anvl-elaborate/tests/source_text_queries.rs) | Distinguish scalar and byte positions in mixed text. Test 31/32/33 candidate starts, a false candidate and a hit at the last legal start. Compare literal answers and the general path under the same CLI rules and CPU target before measuring bytes visited, latency and peak memory. |
| B2/B10, collection or proof optimization | [MoonBit](languages/moonbit.md), [unsigned boundaries](../crates/anvl-elaborate/tests/source_unsigned.rs), [Lean](languages/lean.md) | Require checked counter overflow even with a mathematical proof. Check duplicates, missing keys and temporary bytes separately. Keep the checked path on inconclusive proof or no measured benefit. |
| B1/B5/B9/B10, next backend change | [Dada](languages/dada.md), [Kaikai](languages/kaikai.md), [short circuit cases](../crates/anvl-wasm/tests/delivery_vertical.rs) | Reuse the two Boolean groupings and skipped trap on the actual target. When a sole owner is read only on the right, expect zero skipped reads and one eventual release. Force eager evaluation and a missed release separately. Reject both, or skipped execution presented as success. |
| B5/B6/B7, next recoverable transfer | [Austral](languages/austral.md), [MoonBit](languages/moonbit.md), [grant controls](../crates/anvl-host/tests/contract.rs) | Refuse before acceptance, then cancel after acquisition. Compare returning the original value with delaying transfer. Require one owner, one eventual release and no effect without a valid grant. |
| B7/F27, if an external action becomes retryable | [Poly](languages/poly.md) | Lose the acknowledgement. Use endpoint observations, not replay alone; check expiry and an ignored retry key. Do not blindly retry an unresolved operation. |

## Shared comparison batches (routing labels, not new tasks)

The [language-learning campaign](../experiments/process-018/language-campaign.md)
now owns the bounded screening/deep-review continuation. It preserves these batch
IDs and requires F/P/design-dimension and twelve interaction-class dispositions
before research closeout. Existing rows are inherited inputs, not newly completed
deep reviews. Language-specific findings stay in the catalogue; shared evidence
and gaps are reconciled here as the campaign executes.

2026-09-29 C1 execution: [callable/abstraction screening](../experiments/process-018/callable-screening.md)
and the comparison register's [incremental handoff](feature-comparison-and-prospects-2026.md#campaign-follow-through-first-development-obligations)
add scoped source evidence and six Rust runtime witnesses with three negative
controls. These are not ANVL callable support, full B3/B4/B6 deep reviews or a
performance comparison. The campaign interaction obligations now include:

- Captures/ownership/escape/allocation: distinguish owned capture from invocation
  capability; two rejected-program witnesses, but retained bytes and general
  lifetime rules remain B3/B5 work before callable ABI freeze.
- Iteration/early exit/cleanup: add two-stream lockstep and unused owned callbacks
  alongside first-error traces; Rust witnesses do not settle ANVL cancellation or
  non-local exits. B3/B5/B6 remain the consumers.
- Abstraction/layout/evolution: reject representation leaks **and** preserve public
  type equalities needed by valid clients; OCaml manual counterexample is source
  evidence, not an executed ANVL module-evolution test. B4/B9 before interface freeze.
- Failure/effects and density/diagnostics: preserve current source-order effects
  and distinguish callback sugar from execution obligations; B6/B8/P09 need the
  future equal-contract implementation and repair trial. No AI benefit measured.

2026-09-29 second C1 pass: [recovery/live-system screening](../experiments/process-018/interactive-screening.md)
adds Common Lisp/Scheme/Interlisp/Self/Oberon and six passing current-service
regression tests. Language execution, productivity and new runtime mechanisms
remain untested. Extend the same interaction obligations:

- Failure/control/cleanup: re-entry after release, partially completed acquisition,
  cleanup failure precedence and repeated external effects; B3/B5/B6 before ABI/API freeze.
- Incomplete/live tooling and identity/revocation: distinguish suggestions from
  permission, stale source from stale native code, and undo from replay; B8/B9.
  Existing grant/effect/epoch negatives pass, not a full live-system qualification.
- Optimization/source observations: explicit tail-space versus historical-frame
  policy, changed inlined provider and unseen receiver fallback; B8/B10 before
  optimized-debugger/live-state commitments, retaining ordinary rebuild/direct LLVM.
- Generation/host/module authority: hygiene and explicit low-level imports do not
  provide isolation; B6/B7/B9 compare initialization/build effects and denied access.
- Abstraction/evolution: two-provider port plus application/adapter cost, not just
  compiler size; B4/B7/B9 reuse the existing representation-boundary comparison.

2026-09-29 third C1 pass: [declarative/reactive screening](../experiments/process-018/declarative-screening.md)
adds Prolog/Datalog-Souffle/Lustre, with six existing resolver/effect tests passing.
No rule engine, incremental deletion, reactive trace or target-timing trial ran.

- Effects/analysis/authority: complete, undefined, rejected and exhausted outcomes
  must not collapse into false or permission. B6/B8 compare the same finite query
  and output contract; a current analysis consumer exists for the deep review.
- Identity/invalidation/explanations: alternate-support versus last-support deletion,
  stale rule/input versions, minimal-proof ties and truncated/absence explanations;
  B8/B9/P01/P03 before an incremental or explanation interface commitment.
- Concurrency/host observations: initialization, reset priority, absent versus false
  and subclock state histories; B5/B7 separates simulated traces from physical
  deadline evidence. The existing two-board obligation is not waived.
- Proofs/production correspondence: name the exact entry point, driver and passes
  under the theorem, not only the compiler/tool name. B10's existing comparison
  inherits the Vélus wrapper counterexample without expanding Decision 0037.

2026-09-29 fourth C1 pass: [array/numerical screening](../experiments/process-018/array-screening.md)
adds Futhark/Chapel/Fortran and five local host-model falsifiers, with one injected
overlap fault rejected. No candidate runtime or native parallel program ran.

- Ownership/callables/arrays: consumption, aliasing and snapshot assignment are
  different contracts; B2/B3/B5 include capture reuse and overlapping destinations.
- Optimization/numerics/effects: both binary64 and checked integers can change
  behavior under regrouping; B1/B2/B6/B10 preserve the approved strict baseline.
- Layout/host/lifetimes: wrong strides, wrong context and incomplete asynchronous
  work survive a matching shape/type label; B7 keeps completion/release explicit.
- Scheduling/locality/resources: B5/B7/B10 distinguishes serializable work from
  required concurrency and charges setup, transfer, communication and nested tasks.
  One-machine simulation does not qualify distributed performance.
- Diagnostics/provenance: B8 reports actual fallback/copy reasons; B10 preserves
  alias/locality information through lowering and tests removing redundant passes.
  Mixed/stale compiler documentation requires a pinned trial, not assumed support.

2026-09-29 fifth C1 pass: [representation/contract screening](../experiments/process-018/representation-contract-screening.md)
adds COBOL/Forth/Eiffel. The 49-language plus Lean catalogue census is complete;
18/50 scoped C1 screenings are complete. No new runtime trial ran in this pass.

- Numerics/layout/evolution: B2/B7/B9 freezes scale, rounding, failure order and
  byte profiles; a logical round-trip is not binary compatibility. Prefer adapters
  and libraries before new syntax; reject malformed or version-mismatched bytes.
- Composition/staging/authority: B3/B6/B7 separates stack shape from type/lifetime/
  effect validity and runtime effects from compile-time permissions.
- Failure/cleanup/retry: B5/B6 records exact post-failure state and repeated effects;
  restored control does not establish rollback or idempotence.
- Abstraction/contracts/tooling: B4/B6/B8/B9 tests helper-query meaning, valid-client
  preservation, narrowed types, inherited constraints and stale generated views.
  B10 binds check configuration and proof/optimizer assumptions separately.

2026-09-29 sixth C1 pass: [systems-language screening](../experiments/process-018/systems-screening.md)
deepens C/C++/Zig, reaching 21/50. Four actual C++ cleanup cases passed at O0/O2;
the omitted-cleanup fault, fatal cleanup and low/high constexpr-limit observations
are bound to unchanged source. Launcher/matcher failures are retained separately.

- Representation/numerics/foreign writes: B2/B6/B7/B10 distinguishes member values
  from padding and checked overflow detection from destination commit policy.
- Ownership/cleanup/failure: B3/B5/B6/B7 tests completed subresources, transfer,
  terminal paths and state surviving failure; RAII is not rollback or borrow proof.
- Staging/build/authority: B6/B9/B10 keeps evaluation budgets distinct from executed
  build-script limits, and binds safety/target/compiler options before comparison.
- Abstraction/identity/diagnostics: B4/B8/B10 preserves valid clients and expected
  constraint resolution while measuring specialization and checking costs.

2026-09-29 seventh C1 pass: [managed/task-lifecycle screening](../experiments/process-018/managed-screening.md)
deepens Go/Java/C#/Kotlin/Swift, reaching 26/50. No foreign execution or new
behavioral test is claimed for this pass.

- Typed data/foreign initialization: B2/B7/B8 distinguishes optional annotations
  and flow facts from a validated decoder's acceptance boundary.
- Cleanup/failure/transfer: B3/B5/B6 preserves primary and secondary outcomes,
  acquisition ownership and release attempts; similar syntax can hide conflicts.
- Shared state/termination: B4/B5/B6/B7 uses re-entry, unresponsive-child and
  cancel-versus-join histories under the existing concurrency plan.
- Resources/deployment: B5/B7/B9/B10 distinguishes soft runtime targets, real
  retained work and complete deployment/runtime closure before comparing cost.

2026-09-29 eighth C1 pass: [concise-API screening](../experiments/process-018/dynamic-api-screening.md)
deepens Python/JavaScript/TypeScript/Ruby/PHP/Perl, reaching 32/50. Four Node
observations passed and the descriptor-copy fault failed the intended unchanged
oracle. Five other languages have source/worked evidence, not execution.

- Calls/captures/control: B3/B6/B8 freezes default evaluation, sharing and escape;
  density cannot be evaluated by deleting lifetime/cleanup obligations.
- Decoding/flow/foreign data: B2/B7/B8 preserves valid false-like inputs and rejects
  forbidden values independently of annotations and checker configuration.
- Copy/cleanup/effects: B2/B3/B4/B5/B6/B10 compares actual traces and final state;
  superficially similar language mechanisms can conflict semantically.
- Lookup/evolution and bytes/retention: B4/B8/B9 adds lexical-wrapper/conflict
  cases; B2/B3/B7/B10 separates compact syntax from bounded consumption/layout.

2026-09-29 ninth C1 pass: [evaluation/abstraction screening](../experiments/process-018/evaluation-abstraction-screening.md)
deepens Haskell/Scala/Julia/APL/Koka/Idris 2, reaching 38/50. Nine worked cases
are source-derived/proposed tests, not foreign execution or ANVL qualification.

- Demand/retention/effects: B2/B3/B5/B6/B10 compares observable work and cleanup
  before cost; dense arrays, lazy pipelines and fused kernels have different risks.
- Identity/dispatch/evolution: B4/B8/B9/B10 distinguishes representation savings,
  provider selection, intersection ambiguity and visibility of new definitions.
- Resumption/ownership/authority: B3/B5/B6 tests duplicated irreversible effects
  and lifetime escape; retained continuations and cyclic graphs need real evidence.
- Usage/proof trust/AI context: B4/B5/B8/B10 preserves theorem premises, trusted
  primitives and production mapping; inferred/erased/total is not one guarantee.

The 2026-09-29 tenth C1 [actor/host pass](../experiments/process-018/actor-host-screening.md)
reaches 42/50 with Erlang/Elixir/Pony/Roc. Six worked histories and four
handoff routes add no runtime qualification:

- Failure/authority/identity: B5/B6/B7/B8 requires external-effect and receipt
  histories; timeout, reply suppression and process restart are different events.
- Access/scheduling/resources: B5/B10 separates alias safety from overload,
  control progress, quiescence and hard byte limits.
- Host/package/compatibility: B7/B9/B10 tests denied permissions and legitimate
  replacement separately from exact identity and trusted native behavior.

The eleventh C1 [live-tooling pass](../experiments/process-018/live-tooling-screening.md)
reaches 46/50 with Racket/Pharo-Smalltalk/Hazel/Unison. Three current-service
tests passed at the registered input root; they qualify selected hole/transcript
boundaries, not productivity or foreign/live-runtime behavior.

- Staging/diagnostics/authority: B3/B6/B7/B8/B9/B10 checks capture, phase,
  duplicated work, descendant limits and safe inspection of untrusted outputs.
- Live/incomplete state and edits: B1/B8/B9/B10 distinguishes unresolved intent,
  type consistency, complete builds, retained closures and cold replay.
- Identity/evolution/context: B4/B8/B9/B10 separates name/content/domain identity,
  behavioral migration and authority; matched context trials need hidden behavior
  oracles and realistic competing retrieval, not weak-baseline victories.

The final C1 [assurance pass](../experiments/process-018/assurance-screening.md)
reaches 50/50 with Ada/SPARK/Dafny/Bend2/Lean. It audits all seven existing Lean
statements and the actual crosscheck/mutation paths. Narrow model replay and one
current source/SSA corpus test passed; whole-compiler correspondence did not
thereby become proved. B6/B7 retain caller validation, B8 separates correct tasks
from weak-law success, and B10 owns explicit premises, production observations
and failure-reason controls. Five handoff rows retain prerequisites and gates.

The subsequent C2 map below completes feature/dimension/interaction routing;
all ten finite reviews and the current prioritized handoff are now complete. These screening
lists supplement the existing batch gates, not a new queue.

2026-09-29 catalogue follow-through: [per-language records](languages/README.md)
retain source provenance and candidate-specific gaps; the comparison register's
[integration view](feature-comparison-and-prospects-2026.md#integration-candidate-view)
groups them under these existing batches. Gleam adds targeted documentation
findings, not executed trials. The new pages neither repeat this batch schedule
nor establish that each language has been fully researched.

2026-09-29 follow-through: the [Bend 2 / Lean dossier](../experiments/process-018/bend-lean.md)
adds a comparator to existing batches, not new feature IDs. The subsequent
[seven-statement review](../experiments/process-018/assurance-screening.md) is
recorded; B10 now qualifies selected concrete observations and failure reasons,
while wider operational correspondence remains unqualified. The cleanup list-model theorem does not establish Rust cleanup events.
The proposed numeric trial on the shift boundary of Decision 0048 (accepted
2026-09-26) needs an amended 0037 scope before execution. B2-B9 inherit the
applicable resource, staging, tooling, package and host-adapter trials at their existing activation points. All are unrun; current
qualification, runtime dependencies and the accepted backend remain unchanged.

Every row inherits the checklist above. The latest-safe point is a stop before
implementation locks the choice, not a claim that a future milestone authorizes it.
Trials below are **planned**, unless a linked completed batch/result is named.
All ten finite research reviews are complete; remaining production/consumer trials
are explicitly unexecuted, not ten future reviews to repeat.

| Batch / existing home | Competing approaches and discriminating trial | Decision point and remaining research |
| --- | --- | --- |
| B1 Core execution: [finite review](../experiments/process-018/core-execution-review.md), [LOG plan](../experiments/log-cli-001/plan.md) | Preserve accepted loops/operators/variants; compare only implementation alternatives when a real gap or cost appears. Hand-calculated source cases plus independent/reference/SSA outcomes, overflow, short-circuit, early exit and malformed admission. | Each source slice before closure; do not substitute grammar/IR tests for source support. No need to redo accepted syntax research. |
| B2 Data/libraries: LOG plan, [memory results](../experiments/memory-model-001/results.json), inventory source map | Fixed buffers vs growable containers vs streaming; library vs new primitive for text/numeric operations. Same log/binary transform and frequency map; malformed Unicode, rounding, overflow, aliasing, bounds and allocation failure; independent byte/numeric answers. | Before publishing container/text/numeric APIs or claiming the consuming app. Pin detailed library/encoding/number contracts; current scalar and literal tests do not qualify regex, decimal or maps. |
| B3 Callables/iteration/API ergonomics: [type research](../experiments/type-system-001/research.json), [access research](../experiments/access-model-001/research.json), P09 | Explicit state+function baseline vs captured callable; eager loops vs lazy iteration; explicit options record vs named/default arguments. Same streaming callback with early exit, escaping capture and cleanup; distinguish capability from syntax convenience. | Before callable/capture ABI, iterator or call-resolution freeze. Detailed capture, variance, lifetime, overload/default and failure rules need source review and a frozen comparison. |
| B4 Abstraction/types: type/access research, F12/F15 comparison in the register | Free functions+composition vs traits/protocols vs runtime dispatch/delegation; inheritance or advanced type relations only when the same port needs them. Two providers and a two-axis extension; rejected misuse, ambiguity, separate compilation, monomorphization/code size and diagnostics. | Before public abstraction/type identity or layout commitments; M6 for admitted Core-1 semantics. Current inference models do not settle OOP, traits, GADTs or whole-language soundness. |
| B5 Memory/cleanup/concurrency: [comparison plan](../experiments/memory-model-001/concurrency-comparison-plan.md), [memory research](../experiments/memory-model-001/research.json) | Locked sharing vs immutable snapshots vs owned messaging; affine/region/RC/graph mechanisms only in their supported cells. Queue/cache/aggregation plus scoped resource acquisition, cancellation and cycles; independent histories and resource accounting. | Before shared/cleanup API or runtime layout freeze; FORMAL-001 before stable shared mutation. New executable/weak-memory/composition evidence needed, not another abstract score alone. |
| B6 Failures/effects/staging: [effect research](../experiments/effect-contract-resource-001/research.json), [constant research](../experiments/constant-engine-001/research.json) | Existing Result/closed effects/bounded constants baseline vs richer propagation, effect polymorphism or handlers, and generated adapters vs reflection/macros. Same fallible pipeline; first-error/effect order, hidden-effect and expansion-limit controls; literal traces. | Before changing failure meaning, effect identity or compile-time authority. Research capture/resumption, hygiene, termination and supply-chain implications for the specific proposal; no automatic new solver. |
| B7 Foreign/host boundaries: [Component contract](../experiments/component-contract-001/research.json), [host results](../experiments/restricted-host-001/implementation-results.json), native research | Out-of-process/component adapter baseline vs narrow native FFI; static schema adapters vs reflection. Same payload/layout/callback; malformed lengths, lifetime escape, revoked authority and allocation errors. Independent wire bytes/compiler layout queries. | Before stable FFI/ABI, unsafe or host API admission. Research cross-target calling conventions, provenance/unwind and threat model; freestanding/atomics require their own supported-target evidence. |
| B8 Tooling/recovery/AI: [workflow](../experiments/agent-workflow-closure-001/pilot-results.json), [recovery](../experiments/recovery-closure-001/results.json), P01-P03/P06/P09 | Text+ordinary compiler/rebuild baseline vs bounded semantic context, transactions, incremental recovery and optional structured views. Frozen edit/corruption tasks, invalidation and stale-authority faults; exact accepted behavior, reviewer accuracy, total verified-task tokens and latency. | Before expanding durable/multi-document/live authority or claiming productivity. Preserve the prior inconclusive study; refresh versioned tools and compare no-agent/no-extra-context controls before new claims. |
| B9 Build/packages/migration: [finite review](../experiments/process-018/package-identity-review.md), [ledger](../experiments/design-coverage-001/ledger.json), P05/P07 | Eight-source identity comparison plus current module/context/grant replays; source-specific adapters versus common migration IR and explicit locks versus richer solving retain independent artifact/behavior checks. | Finite research/handoff complete; eight owner/probe/gate/reopen dispositions. Real package solver, offline clean artifact builds, bootstrap and foreign migration campaigns remain at M4/M5/M7/MIG0 prerequisites. |
| B10 Backends/assurance: [finite review](../experiments/process-018/backend-assurance-review.md), [native closeout](../experiments/native-backend-001/closeout/research.md) | Retain direct LLVM/C-GCC control and scoped proofs. Classified eight Lean faults/two setup failures and six current concrete graph observations; weak Boolean projection misses incorrect values. | Finite research/handoff complete. Current native admission fails on five stale live-layout inputs; requalify before promotion. M3-001/003/007, target/runtime/debug/ABI and RELEASE gates remain; no general soundness or runtime-speed winner. |

### Effect ecosystem follow-through

Added 2026-10-01: the [Effect/typed-service research and unrun comparison](languages/typescript.md#effect-ecosystem-follow-through--2026-10-01)
extends B4 (F12/F18 service identity/wiring) and B6 (F23/F24 failure/effect
composition), with B5/F20 lifetimes, B2/B7/F30 coherent libraries and boundaries,
B8/F32/F34 agent repair measurement and B10 target/cost checks. It compares
explicit parameters, static/generated wiring and typed environments using one
contract, independent traces and negative controls. Requirement satisfaction is
not authority; typed wiring is not lifetime or foreign-input validation.

The [reliability/testability extension](languages/typescript.md#reliability-and-testability-follow-through)
adds seven source-backed, unrun comparisons: virtual clocks; shared schemas
(P07); retry/timeout policies; structured tasks; streaming/backpressure; tracing;
and validated/redacted configuration. Existing B2/B5/B6/B7/B8 owners activate
them at the row-specific consumer/API gates, not only at DI adoption. Each row
names independent failure controls; cross-policy tests distinguish per-attempt
versus total deadlines, repeated writes, cleanup and secret disclosure. Keep
host witnesses, source support and agent-benefit evidence separate.

PROCESS-018 owns this research handoff. For service wiring, activate a scoped
comparison at the first admitted multi-provider consumer, before its public service API freezes;
new semantics still need approval. This is **unrun follow-through**, not evidence
from the completed September 29 B1-B10 campaign or a new alpha prerequisite.
The following existing routes locate the relevant delivery/authority/test owners;
they do not mark service composition implemented.

### Convex ecosystem follow-through

Added 2026-10-01: the [Convex platform dossier](languages/typescript.md#convex-ecosystem-follow-through--2026-10-01)
routes seven unrun comparisons through existing owners: B6/B7 operation and replay
boundaries; B2/B8/B9 reactive query/caching; B5/B7/B9 transactions; B7/B8/B9 durable
jobs; B4/B7/B9 stateful components; B2/B6/B7/P07 boundary schemas; B8/B9 agent
inspection and FORGE guidance. Each row names its consumer/API gate and independent
controls. P02 compiler transactions and P06 derived-state recovery remain narrower
than durable database operations. PROCESS-018 owns research, not their implementation.

The [existing ecosystem path](../experiments/process-018/ecosystem-validation-path.md#convex-informed-results-service-candidate)
holds the bounded future results-service candidate. Keep the earlier B5 result,
alpha priority, authority and support labels; no default OCC, reactive runtime,
deployment, cross-project permission or new feature queue follows. This research
is outside the completed September 29 campaign and adds no executed results.

### Application ecosystem comparison

Added 2026-10-01: the [shared deep dive](../experiments/process-018/ecosystem-comparison.md)
records ten systems across eight comparison families, with primary evidence,
contrary cases, independent fixtures/fault controls, cost measures and explicit
consumer/API triggers. Its mapping reuses F/P/B owners: B4-B7 composition;
B6-B9 durable operations/transactions; B2/B7-B9 sync; B5-B7/B9 actors;
B6-B9 application models; B2/B8/B9 incremental views; B7-B10 build/evidence graphs.
No new support labels, feature IDs or implementation tasks follow from the review.

Concrete additions include replay-compatible upgrades and deduplication retention,
pending/acknowledged/observed state distinctions, actor invariants across awaits,
local/cloud behavioral differences, input/output reconstruction memory and cache
identity versus genuine benchmark samples. B8 owns the unproven agent hypothesis;
new semantic and authority choices retain their gates. PROCESS-018 owns research;
the following existing delivery routes locate foundations, not implemented
platform support. Current alpha closure and all six stale watchpoints remain
unchanged. No product execution or comparative measurement ran in this slice.

### Hybrid application testing follow-through

Added 2026-10-01: the [TesterArmy e2e review](../experiments/process-018/ecosystem-comparison.md#hybrid-application-testing)
extends F32/F34 and B8, with B7/F24 action boundaries and B9 replay identity.
The unrun comparison uses scripted, live-hybrid and replayed-hybrid execution
against fixed independent state checks and required paths. It includes harmless
UI drift, false success/duplicate writes, hidden broken controls, stale or partial
replay, hostile content and denied effects; measure misses, false alarms and total
cost before claiming benefit. [Contribution policy](../CONTRIBUTING.md#agent-assisted-application-testing)
keeps agent adaptation separate from success criteria and current authority.
Activate only at the [real application consumer gate](../experiments/process-018/ecosystem-validation-path.md#hybrid-testing-consumer-gate).
PROCESS-018 owns documentation, not a new framework implementation or agent trial.
No feature support, alpha order or current qualification gap changes.

### Security composition follow-through

Added 2026-10-02: [research and consumer checks](../experiments/process-018/security-composition.md)
connect weird machines, secure compilation, proof assumptions and metadata-driven
computation to B1/B6/B7/B10 (F24/F29/F30/F33, P04/P07), B8 (F32/F34,
P02/P06/P08) and B9 (F31/F33/P05). These refine the existing routes below;
no new feature IDs, support labels or parallel implementation queue are added.
PROCESS-018 owns this validation-first integration; LOG-004/005's immediate
consumer is the authorized live-I/O path. Later lowering, FFI, recovery and
package consumers activate their own unrun comparisons before the named promise.
Independent traces, hostile sequences, deliberate guard/order faults and explicit
model/implementation assumptions supplement existing tests, not replace them.
Recorded replay evidence is not live dispatch, general secure compilation or
current OS containment. Dated watchpoints remain unchanged and need their
existing qualification before reuse. A small model-checking/proof pilot requires
a concrete gap and the existing tooling/authority gate; it is not a new alpha
prerequisite. Self-stabilization cannot recreate authority or erase effect history.

### Agent engineering follow-through

Added 2026-10-02: the [source review and eighteen dispositions](../experiments/process-018/agent-engineering.md)
route context/memory/routing, durable operation state, tool/approval boundaries,
tracing, adversarial evaluation and optional serving/training through existing
F24/F29/F31-F34 and P02/P06/P08/P09, primarily B8 with B6/B7/B9/B10 consumers.
The dossier separates supported mechanisms from ANVL inferences, corrects unsafe
defaults and rejects unsupported universal prices, percentages and speedups.

Five unrun families reuse durable-job/hybrid comparisons and add context quality,
spend/privacy, serving costs and model-change evidence. Each has a real consumer
trigger, simplest baseline, independent oracle/faults, measures and stop criteria.
The [ecosystem path](../experiments/process-018/ecosystem-validation-path.md#agent-tooling-consumer-gates)
owns activation; [CONTRIBUTING](../CONTRIBUTING.md#agent-tooling-review) owns recurring
review. PROCESS-018 owns this documentation, not a new agent platform or all future
delivery tasks. No new feature IDs, support promotion or alpha dependency.

The coherence pass connects prior art -> existing capability/comparison ->
consumer/authority -> execution evidence -> generated views. It preserves the
HC/RI/RX and frontier owners, fourteen design dimensions and declined/deferred
dispositions. The validation record reports exact structural coverage separately
from manual cross-layer review and remaining qualification gaps. It is not a fresh
line-by-line or source-validity audit of every historical document.

## Executable trace routes

Added 2026-10-01: these are navigational joins for the existing B1-B10 routes,
not new work items or broader support claims. Each witness covers only the named
foundation; the capability rows and original result retain their exclusions.
Completed historical tasks identify delivered foundations, not ownership of all
future extensions. PROCESS-018 maintains research; actual delivery remains with
the linked active task or future gate. No future gate is implemented by this table.

| Batch | Delivery owner and boundary | Authority | Implementation witness | Test witness | Evidence and limits |
| --- | --- | --- | --- | --- | --- |
| B1 | [LOG-002](../tasks/LOG-002.json), [LOG-003](../tasks/LOG-003.json): bounded source execution | [Core execution](../spec/decisions/0028-executable-semantic-ops-reference-machine.md), [shifts](../spec/decisions/0048-checked-count-fixed-width-shifts.md) | [Elaborator](../crates/anvl-elaborate/src/lib.rs) | [Source while](../crates/anvl-elaborate/tests/source_while.rs), [shift cases](../crates/anvl-type/tests/shift_policy.rs) | [Core replay](../experiments/process-018/core-execution-review.md), [LOG results](../experiments/log-cli-001/results.json); broader source combinations remain open. |
| B2 | [LOG-003](../tasks/LOG-003.json), [LOG-005](../tasks/LOG-005.json): data-heavy application qualification | [Streaming/bootstrap](../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md) | [ANVL kernel](../examples/log-analysis/kernel.anvl), [runtime](../crates/anvl-runtime/src/lib.rs) | [Arrays](../crates/anvl-elaborate/tests/source_arrays.rs), [JSON costs](../crates/anvl-elaborate/tests/json_costs.rs) | [Data review](../experiments/process-018/representation-contract-screening.md), [metadata measurements](../experiments/log-cli-001/metadata-reuse-results.md); not general collection/Unicode libraries. |
| B3 | [M1B-005](../tasks/M1B-005.json) delivered bounded access; [PROCESS-018](../tasks/PROCESS-018.json) holds research. Callable/iterator API needs its future approval/task. | [Second-class access](../spec/decisions/0025-bounded-second-class-access.md) | [Access checker](../crates/anvl-type/src/ownership.rs) | [Access tests](../crates/anvl-type/tests/access_checking.rs) | [Callable comparison](../experiments/process-018/callable-screening.md); foundational access and host probes, not ANVL closures/generators. |
| B4 | [M1B-003](../tasks/M1B-003.json) delivered bounded typing; [PROCESS-018](../tasks/PROCESS-018.json) holds research. [M6 gate](../anvl_unified_development_guide_v0_4.md) precedes wider types. | [Layered modules/types](../spec/decisions/0016-layered-module-package-frontier.md) | [Type checker](../crates/anvl-type/src/lib.rs) | [Typing tests](../crates/anvl-type/tests/type_checking.rs) | [Abstraction review](../experiments/process-018/abstraction-review.md); no full OOP/trait/GADT or separate-build claim. |
| B5 | [M1B-005](../tasks/M1B-005.json) delivered access foundations; [PROCESS-018](../tasks/PROCESS-018.json) holds memory/concurrency research. [M6/FORMAL gates](../anvl_unified_development_guide_v0_4.md) remain. | [Memory architecture](../spec/decisions/0023-profile-explicit-memory-architecture.md), [access](../spec/decisions/0025-bounded-second-class-access.md) | [Ownership](../crates/anvl-type/src/ownership.rs) | [Affine tests](../crates/anvl-type/tests/affine_flow.rs) | [Memory/concurrency comparison](../experiments/process-018/memory-concurrency-review.md); not a source scheduler or qualified shared-mutation runtime. |
| B6 | [LOG-004](../tasks/LOG-004.json): current I/O effects; [PROCESS-018](../tasks/PROCESS-018.json): governed shift and research follow-through | [Authority graph](../spec/spec-graph.json), [streaming](../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md) | [Effects](../crates/anvl-type/src/effects.rs), [constants](../crates/anvl-type/src/const_eval.rs) | [Effect contracts](../crates/anvl-type/tests/effect_contract_resource.rs), [trusted calls](../crates/anvl-type/tests/trusted_log_stream.rs) | [Failure/effect review](../experiments/process-018/failure-effects-review.md), [trusted compiler](../experiments/log-cli-001/decoder-evidence/trusted-compiler-successor.json); no handlers/resumption or live-dispatch qualification. |
| B7 | [LOG-004](../tasks/LOG-004.json), [LOG-005](../tasks/LOG-005.json): bounded streaming. Wider native ABI remains [M3 roadmap](../experiments/native-backend-001/proposal.md). | [Streaming contract](../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md), [native baseline](../spec/decisions/0044-reversible-direct-llvm-native-baseline.md) | [Host stream](../crates/anvl-host/src/log_stream.rs), [trusted resolver](../crates/anvl-resolve/src/lib.rs) | [Host stream tests](../crates/anvl-host/tests/log_stream.rs), [resolver tests](../crates/anvl-resolve/tests/trusted_log_stream.rs) | [Host-boundary review](../experiments/process-018/host-boundary-review.md), [trusted compiler](../experiments/log-cli-001/decoder-evidence/trusted-compiler-successor.json); host adapter, source binding and OS containment are distinct qualifications. |
| B8 | [DELIVERY-003](../tasks/DELIVERY-003.json), [DELIVERY-004](../tasks/DELIVERY-004.json) delivered bounded service/recovery; [PROCESS-018](../tasks/PROCESS-018.json) holds research | [Service](../spec/decisions/0033-self-describing-compiler-service.md), [transactions](../spec/decisions/0034-bounded-semantic-transactions.md) | [Compiler service](../crates/anvl-service/src/lib.rs) | [Protocol tests](../crates/anvl-service/tests/protocol_service.rs) | [Query review](../experiments/process-018/tooling-query-review.md), [recovery results](../experiments/recovery-closure-001/results.json); no universal self-stabilization or proven agent productivity. |
| B9 | [M1B-001](../tasks/M1B-001.json) delivered modules; [PROCESS-018](../tasks/PROCESS-018.json) holds research. [M4/M5/M7](../anvl_unified_development_guide_v0_4.md) own future build/bootstrap/package work. | [Layered package frontier](../spec/decisions/0016-layered-module-package-frontier.md) | [Resolver](../crates/anvl-resolve/src/lib.rs), [semantic identity](../crates/anvl-semantic/src/lib.rs) | [Resolution](../crates/anvl-resolve/tests/resolution.rs), [identity tests](../crates/anvl-semantic/tests/semantic_graph.rs) | [Package/identity review](../experiments/process-018/package-identity-review.md); not a package solver, migration engine or self-hosted compiler. |
| B10 | [PROCESS-016](../tasks/PROCESS-016.json), [PROCESS-017](../tasks/PROCESS-017.json): current-input qualification; [RELEASE-001](../tasks/RELEASE-001.json): release review | [Independent semantics](../spec/decisions/0036-independent-executable-core-semantics.md), [native baseline](../spec/decisions/0044-reversible-direct-llvm-native-baseline.md) | [SSA interpreter](../crates/anvl-ssa/src/interpreter.rs), [independent model](../semantics/independent/m1f_model.py) | [Independent checks](../crates/anvl-ssa/tests/independent_semantics.rs), [P03 current check](../experiments/native-backend-001/test-p03-current.py) | [Assurance review](../experiments/process-018/backend-assurance-review.md), [P03 record](../experiments/native-backend-001/p03-current-results.json); stale live inputs need requalification before reuse, not hash replacement. |

2026-10-12 check (a7f55af, branch feat/enums, unmerged): the witnesses above still
exist and still cover only their named foundations; delivery owners are unchanged.
Later source witnesses on the same routes: [control](../crates/anvl-elaborate/tests/source_control.rs),
[signed](../crates/anvl-elaborate/tests/source_signed.rs) and [tuples](../crates/anvl-elaborate/tests/source_tuples.rs)
(B1); [array access](../crates/anvl-elaborate/tests/array_access.rs) and
[text queries](../crates/anvl-elaborate/tests/source_text_queries.rs) (B2);
[variants](../crates/anvl-elaborate/tests/source_variants.rs) and
[generic inference](../crates/anvl-type/tests/type_checking.rs) (B4);
[propagation](../crates/anvl-elaborate/tests/source_propagation.rs) (B6); and
[CLI errors/limits](../crates/anvl-elaborate/tests/cli.rs) and
[display](../crates/anvl-elaborate/tests/cli_display.rs) (B8). They are
reference/SSA interpreter evidence, not native or whole-application qualification.

## Evidence freshness watchpoints

This selects existing input inventories relevant to current delivery and its next
qualification gates. `inputs` and `live_input_hashes` select existing JSON maps;
`$` selects a root map. Source paths in these maps are repository-relative;
the producers' `binary`, `runner` and `binary:` host-specific identities are listed as unverified,
not followed as paths or counted as current matches. Adding a
consumer adds its actual inventory here, not copied hashes or a new receipt.
Both host records stay separate even where inputs coincide. Other historical
records remain under their own experiment validators; absence here is not approval.

The [generated trace report](../experiments/process-018/traceability.json) lists
each changed/missing input and responsible task. A mismatch means the old result
cannot qualify today's inputs, not that its original experiment was invalid.
Matching hashes prove only input agreement. Do not update frozen hashes merely
to make the report green; execute the owning qualification and link its successor.
The quality/closure checkers still govern claimed qualification/completion.

| Record | Hash map | Owner | Required before |
| --- | --- | --- | --- |
| [Trusted checker Windows inputs](../experiments/log-cli-001/compilation-limits-evidence/trusted-type-restored-windows.inputs.json) | $ | [LOG-004](../tasks/LOG-004.json) | Reusing the scoped resolver/checker result for current bindings; not live I/O |
| [Trusted checker Ubuntu inputs](../experiments/log-cli-001/compilation-limits-evidence/trusted-type-restored-ubuntu.inputs.json) | $ | [LOG-004](../tasks/LOG-004.json) | Same scoped result on Ubuntu; not broad current-tree qualification |
| [Metadata Windows inputs](../experiments/log-cli-001/metadata-reuse-evidence/receipt-windows.json) | inputs | [LOG-003](../tasks/LOG-003.json) | Reusing September 30 cost/performance observations on changed code |
| [Metadata Ubuntu inputs](../experiments/log-cli-001/metadata-reuse-evidence/receipt-ubuntu.json) | inputs | [LOG-003](../tasks/LOG-003.json) | Same measurement qualification on Ubuntu |
| [SSA Windows inputs](../experiments/process-016/ssa-requalification-20260930/receipt-windows.json) | inputs | [PROCESS-016](../tasks/PROCESS-016.json) | Current SSA/A1 qualification; not a replay of the entire historical campaign |
| [SSA Ubuntu inputs](../experiments/process-016/ssa-requalification-20260930/receipt-ubuntu.json) | inputs | [PROCESS-016](../tasks/PROCESS-016.json) | Same SSA/A1 qualification on Ubuntu |
| [P03 live inputs](../experiments/native-backend-001/p03-live-results.json) | live_input_hashes | [PROCESS-017](../tasks/PROCESS-017.json) | Current native comparison and promotion. The previous replay remains archived. |
| [Native layout origin](../experiments/native-backend-001/layout-live-inputs.json) | origin | [PROCESS-017](../tasks/PROCESS-017.json) | Live-layout requalification and dependent native claims |

## Campaign reconciliation and interaction map — 2026-09-29

Campaign review status: **10/10 (B1 through B10)** meet the finite research/handoff
checklist. [The data review](../experiments/process-018/representation-contract-screening.md#b2-review-disposition-and-prioritized-development-handoff)
records the B2 findings below.
Three grouping candidates were measured; text/numeric policies have explicit
no-reopen findings; a current budget-equivalence comparison failed and was retained.
Diagnostic correctness passed separately. The four prioritized actions preserve
owners, prerequisites, approval gates and acceptance. B1/B5/B10 inherit the budget
unit distinction. [B3's review](../experiments/process-018/callable-screening.md#b3-research-synthesis-and-review-disposition--2026-09-29)
adds primary/implementation evidence, literal streaming histories, two caught
faults, 120 survivor samples and a current ANVL order replay. No universal traversal
winner or new callable semantics follows. B4/B5/B6/B8 inherit explicit capture,
variance/layout, escape, cleanup and ergonomics gates.
[B4's abstraction review](../experiments/process-018/abstraction-review.md#b4-disposition-and-prioritized-development-handoff)
adds two private providers/four client forms, six intended compiler rejections,
two caught behavioral faults, 240 samples and four client footprint observations.
Eight handoff rows cover F10-F18 and interactions; the current ANVL public-export
limit remains explicit, not qualified by Rust success. The three batch reviews
that remained at that intermediate checkpoint are completed in the reconciliation
below; whole-application qualification remains open. The table above remains the consumer
scope, not a feature-completion score or authority to implement all alternatives.

[B6's failure/effects/staging review](../experiments/process-018/failure-effects-review.md#b6-synthesis-and-prioritized-development-handoff)
retains accepted effects/contracts/constants after source/code inspection and
eight scoped replays; 27 host cleanup cases, two native boundaries and two caught
faults separate cleanup attempts, release, rollback and secondary diagnostics.
Its eight handoff rows own the remaining resource/handler/staging/recovery gates.
No source support is promoted. The current-analysis finite-query comparison was
required before B8 closure and is now executed in the linked B8 review below.

[B5's completed finite review](../experiments/process-018/memory-concurrency-review.md#b5-synthesis-and-prioritized-development-handoff--2026-09-29)
combines the cache comparison with 13 native transfer/failure/composition checks,
two caught behavioral faults, four invalid clients and eight ANVL boundary replays.
Retain the failed cold retention check separately from the 180-row initialized-
caller comparison. Eight handoffs cover F19-F21/F25-F27/P08 and the remaining
source/runtime/weak-memory/formal gates. No feature-support label changes.

[B7's finite review](../experiments/process-018/host-boundary-review.md#results-and-b7-synthesis--2026-09-29)
adds handwritten/per-message/reused-plan decoder comparisons, literal byte oracles,
ten checks, two caught faults, 45 measured cells and eight current host replays.
Reused plans avoid repeated schema work without a consistent fixed-decoder win.
Nine handoffs keep layout, lifetime, generation, authority and containment separate.
Current worker tests are not current OS-containment qualification.

[B8's finite tooling review](../experiments/process-018/tooling-query-review.md#b8-evidence-reconciliation-and-review-disposition)
executes the required worklist/rules/demanded-evidence comparison: 4096 finite
graphs, twelve final checks, two caught faults, 22 ANVL source checks plus two
rejections, 180 matrix and 15 edit measurements. Keep the current bounded worklist;
the demanded certificate prototype is too costly as a whole-compiler default.
Nine handoffs preserve the inconclusive agent study, impact-review gap, typed-hole
ambiguity and transaction/recovery gates.

[B9's finite package/identity review](../experiments/process-018/package-identity-review.md)
adds eight actual source snapshots/four policies, five checks, two caught faults
and six current module/context/authority replays. Interface-only reuse is falsified;
whole-action context and current permission remain independent obligations. Eight
handoffs preserve full package/solver/migration/bootstrap development gates.
[B10's finite assurance review](../experiments/process-018/backend-assurance-review.md)
adds attributed proof-failure checks and concrete current observations, with
negative controls and retained repairs. Eight handoffs keep new proof scopes and
native implementation gated; five stale live-layout inputs require requalification.
[B1's core review](../experiments/process-018/core-execution-review.md) adds 25
passing current-source replays and two reproduced source-subset failures, with
six gated dispositions. C3 is 10/10. The [C5 handoff](feature-comparison-and-prospects-2026.md#completed-campaign-handoff--2026-09-29)
groups 72 detailed finding rows into existing development owners and priorities.

C2 maps the completed 50-record screening to the **existing** 34 capabilities,
nine prospects, fourteen dimensions and twelve interaction classes. The tables
below retain their support/gap statements and owning B routes; the added column
explains where mechanisms overlap, complement one another or conflict. Research
mapping is complete, not implementation or C3 deep-review acceptance.

"Equivalent" means a shared abstract goal under a matched contract, never
identical language semantics. "Complement" means distinct obligations or useful
alternatives; it does not mandate both. "Conflict" names observable behavior or
trust that cannot be silently combined. Keep the simpler accepted implementation
until the actual consumer and comparative evidence justify another mechanism.

PROCESS-018 owns research reconciliation. Execution stays with each batch's linked
home/owner: LOG-003/004/005 for the log workload, PROCESS-016/LOG-002 for prerequisite
source/admission work, PROCESS-017 for current native evidence, and the named
future M4/M5/M6/M7/MIG0 or FORMAL/RELEASE gate where no implementation task exists.
A future gate is not permission to invent a task or bypass approval. B3/B4 proposals
must return to the owner before source/callable/type interfaces change.

The dispositions below cover the full risk checklist. **Later consumer obligation**
means the interaction is analyzed with a concrete falsifier but not operationally
qualified; it is not a passed experiment. **Reviewed, bounded evidence** names a
tested subset and preserves its excluded extensions. None is not-applicable.

| Interaction class | Disposition and evidence | Owning consumer, acceptance probe and latest-safe gate |
| --- | --- | --- |
| Captures/closures x ownership/escape x allocation | Later consumer obligation. [Rust witnesses](../experiments/process-018/callable-screening.md) separate zero calls from capture drop, reusable move-capture from consuming call, and reject escaped borrows. This is not ANVL closure support. | B3/B5, before callable/closure ABI: explicit state+function versus captured callable and bounded borrowed-callback challenger; reject invalid escape and duplicated consumption; measure retained bytes and allocations at return/cancel. RI-LINEAR-RESOURCES. |
| Iteration/laziness x early termination x cleanup/resource retention | Later consumer obligation. [Demand](../experiments/process-018/evaluation-abstraction-screening.md) and [callable probes](../experiments/process-018/callable-screening.md) distinguish materialization, pull and producer callbacks. | B3/B5, before iterator API: two-stream lockstep and first-error/early-stop literal traces, including retained suspended state and unused owned callback; require cleanup/resource measurements, not final values alone. |
| Generics/dispatch x layout x separate compilation and API evolution | Reviewed, bounded evidence. [B4 host comparison](../experiments/process-018/abstraction-review.md) executes two private providers/four client forms, lost-equality/domain/overlap controls and query/footprint measurements. ANVL public export remains unsupported; independent package extension and version replacement are not established. | B4/B9/B10, before public layout/type identity: actual ANVL providers and two independent extensions; preserve valid clients and reject representation escape; qualify code growth, separate builds and version skew. RI-ADT, RX-BOUNDED-SPECIALIZATION. |
| Error propagation/handlers x cancellation/panic x observable effects | Reviewed, bounded evidence. [B6 cleanup/effect review](../experiments/process-018/failure-effects-review.md) compares three mechanisms on 27 literal histories. [B5 boundaries](../experiments/process-018/memory-concurrency-review.md) execute acquired-resource cancellation and commit/lost-ack witnesses; prior writes remain. Source cancellation/resumption and real external cleanup remain unqualified. | B5/B6, before propagation/handler API: port the same contract to actual source resources; add cancel/commit races, abandoned/repeated resumption and secondary-record exhaustion. HC-SAGAS, RI-EFFECT-POLYMORPHISM. |
| Sharing/actors x reclamation x backpressure and acknowledgement semantics | Reviewed, bounded evidence. [B5 cache/transfer/composition review](../experiments/process-018/memory-concurrency-review.md) records completed histories, cold/warm allocation boundaries, full/closed queue, lost acknowledgement, cooperative/uncooperative cancellation and strong/weak-cycle observations. No source scheduler, durable effect or whole-runtime claim. | B5, concurrency plan before shared API/layout; FORMAL-001 before stable shared mutation: failed owner/restart, repeated sessions, queue byte ceilings, pending histories, mixed families and weak-memory/target correspondence. RI-ACTORS/RI-CSP, RX-CONCURRENCY-PORTFOLIO. |
| Decoder/foreign data x representation identity x size/authority boundaries | Reviewed, bounded evidence. [B7 adapters and host replay](../experiments/process-018/host-boundary-review.md) compare three owned decoders with literal bytes, malformed values, input reuse and two caught faults; current grants/revocation reject independently of shape. Native views, generated source and current OS containment are not qualified. | B2/B7/B9, LOG-003/004 and before FFI/schema freeze: port to actual source/adapter, then wrong-stride/alignment/context, overflow/allocation failure, retained callback/lifetime and generated-code controls; reject before unauthorized access/retention. P07, HC-END-TO-END. |
| Macro/staging/generated code x hygiene x reproducibility and build authority | Later consumer obligation. [Racket phases/sandbox](../experiments/process-018/live-tooling-screening.md), [Forth composition](../experiments/process-018/representation-contract-screening.md), [Zig/C++](../experiments/process-018/systems-screening.md) expose capture, phase and resource differences. | B6/B9, before macro/build-action authority: library/manual adapter versus generated source versus bounded typed staging; phase/capture/expansion-limit and denied host-access faults; cold rebuild must preserve outputs and grants. RI-TYPED-STAGING, HC-PARTIAL-EVALUATION. |
| Content identity/cache x dependency upgrade x revocation and provenance | Reviewed, bounded evidence. [B9 source witness and replays](../experiments/process-018/package-identity-review.md) expose same-interface changed behavior and independently check package ambiguity, exact contexts and revoked grants. No integrated package update/cache is implemented. | B9/B7, M4/M5/M7/MIG0 before cache/package/migration freeze: actual two-package upgrade/rollback, revoked grant and stale dependency; cold artifact/behavior and current authorization checks, not hash agreement alone. RI-LEASED-AUTHORITY, RX-REVERSIBLE-RECEIPTS. |
| Optimization/native lowering x overflow/layout/effects x source observations | Reviewed, bounded evidence: [array falsifiers](../experiments/process-018/array-screening.md), [indexed-read measurements](../experiments/log-cli-001/index-read-results.md), [current source/SSA corpus replay](../experiments/process-018/assurance-screening.md). No current native/full-program qualification follows. | B1/B2/B10, LOG-003 and M3-001/003/007: physical-copy improvement must retain logical charges and pre-index snapshots; strict reduction/overflow/layout/effect oracles, pass ablation and current target inputs before performance claims. RI-CERTIFIED-LOWERING. |
| Incomplete/live tooling x stale edits x approval and deterministic replay | Reviewed, bounded evidence: [six service-authority tests](../experiments/process-018/interactive-screening.md) and [three hole/transcript tests](../experiments/process-018/live-tooling-screening.md). Runtime image replacement and durable multi-document edits remain later obligations. | B8/B9 before expanding authority: reconstruct edits, preserve ambiguity, reject stale/partial candidates and missing approvals; compare cold rebuild/ordinary compiler; no automatic external-effect replay. HC-SELF-STABILIZATION, RI-LIVE-ENVIRONMENT. |
| Proofs/generated evidence x statement strength x production correspondence | Reviewed, bounded evidence: [seven-statement audit and replay](../experiments/process-018/assurance-screening.md). Valid policy/model proofs are not operational compiler proofs; generic nonzero mutation exit is insufficient. | B10/B6/B7, before next assurance promotion: weak law, changed definition, stale observation, corrupted translation and setup-failure controls; current operation mapping and classified failures. Decision 0037 amendment for new numeric obligations; RELEASE-001 remains. HC-LCF-KERNEL, RI-MUTATION-ADEQUACY. |
| Source density/inference x diagnostics x total human/agent repair cost | Later consumer obligation. [API/default/context](../experiments/process-018/dynamic-api-screening.md), [demand/notation](../experiments/process-018/evaluation-abstraction-screening.md), [Hazel methods](languages/hazel.md) show why character count and type consistency are insufficient. | B3/B4/B8, before notation/inference freeze or productivity claim: same hidden behavioral requirements, realistic context baseline, ambiguity/order predictions and total verified-task cost. Human/isolated-agent trials retain separate consent and evidence limits. P01/P09, RX-HUMAN-AGENT-AUGMENT. |

2026-10-12 check (a7f55af, feat/enums, unmerged): dispositions unchanged. Error
propagation: Copy `Option`/`Result` `?` now runs in source and keeps completed
`inout` writes on early return ([propagation](../crates/anvl-elaborate/tests/source_propagation.rs));
handlers, cancellation, resumption, affine payloads and external cleanup remain
unqualified. Optimization/lowering: the interpreters now use flat copy-on-write
arrays; the CLI defaults to the new ElementChargeV2 accounting while the Legacy
and BorrowedIndexV1 counters stay available unchanged, and computed-index
snapshots and RHS/index order are retained ([array access](../crates/anvl-elaborate/tests/array_access.rs)).
This is interpreter evidence; no native or full-program qualification follows.
Generics/dispatch: public record and enum interfaces are still rejected by source
execution and generic functions still do not execute ([elaborator](../crates/anvl-elaborate/src/lib.rs)).

Historical identifiers above refer to the existing
[HC catalogue](historical-concepts-2026.json) and
[RI/RX portfolio](recovered-ideas-portfolio-2026.json), not new entries or
retroactive claims that old studies measured ANVL. Original defer/decline
dispositions stay intact. B1-B10 reviews must consume these concrete obligations;
none closes merely because a cell has a source link.

## Capability-by-capability disposition

**E** = linked bounded executable evidence; **M** = architecture/checker/model
comparison; **P** = proposal/probe only for the broader capability. A row can have
more than one: an existing subset does not qualify its planned extensions.
Research homes and primary-source maps are in the shared batches/register above.

| Capability | Inspected evidence and unresolved comparison | Route | C1 synthesis: overlap or conflict / evidence |
| --- | --- | --- | --- |
| F01 | E: scalar/operator source cases; at cc2e1dfe wider operators still needed claimed-path boundary cases. At a7f55af (feat/enums, unmerged) signed i8–i128 have source boundary, overflow, MIN-negation, truncating division/remainder and divide-by-zero oracles ([signed](../crates/anvl-elaborate/tests/source_signed.rs)), u16 has maximum/overflow cases ([unsigned](../crates/anvl-elaborate/tests/source_unsigned.rs)) and bitwise operators run ([bitwise](../crates/anvl-elaborate/tests/source_fields.rs)). Float literals are still rejected by source execution ([CLI](../crates/anvl-elaborate/tests/cli.rs)) and numeric conversion has no API yet. | B1 | Conflict: ordered checked scalar evaluation is not a reassociable reduction; retain the [array/numeric falsifiers](../experiments/process-018/array-screening.md). |
| F02 | E: bounded source while/nesting/mutation; at cc2e1dfe for/iterator/lazy and every early-exit form were not established by that evidence. At a7f55af (feat/enums, unmerged) `loop`, unit and valued `break`, `continue` and early `return` also run on reference/SSA, including nested exits and completed `inout` updates before return ([control](../crates/anvl-elaborate/tests/source_control.rs)). `for` loops and loop labels have no [grammar](../spec/grammar/core0.ebnf) production; iterator/lazy forms remain open. | B1, B3 | Complement: explicit loops and pull cursors can traverse the same data; demand/early-exit effects differ from eager traversal ([callables](../experiments/process-018/callable-screening.md)). |
| F03 | E: non-generic record source cases and bounded variant/admission layers; at cc2e1dfe full generic/match/affine combinations remained open. At a7f55af (feat/enums, unmerged) Copy tuples, Copy enum/Option/Result constructors (including generic enum instantiations) and checked `match` over tuple/variant/literal/char patterns run on reference/SSA ([tuples](../crates/anvl-elaborate/tests/source_tuples.rs), [variants](../crates/anvl-elaborate/tests/source_variants.rs)). Match guards, let-pattern destructuring, affine tuples/enums, public enum interfaces and recursive boxed data remain outside source execution ([elaborator](../crates/anvl-elaborate/src/lib.rs)). | B1, B4 | Complement: representation hiding and data variants solve different problems; preserve accepted nominal identity before richer types ([abstraction](../experiments/process-018/callable-screening.md)). |
| F04 | E: fixed Copy arrays and read/write allocation experiments; at a7f55af (feat/enums, unmerged) the interpreters keep arrays flat with copy-on-write storage and the CLI defaults to ElementChargeV2 accounting ([array access](../crates/anvl-elaborate/tests/array_access.rs)), a cost change with unchanged value semantics, not a new API. P: growable collections/maps/sets APIs. | B2 | Equivalent abstract collection goals, different capacity/alias/cost contracts: snapshot, consuming and checked-reuse paths ([arrays](../experiments/process-018/array-screening.md)); no map primitive selected. |
| F05 | E: text literal/move/equality and byte-kernel cases; at a7f55af (feat/enums, unmerged) also Unicode `char` literals/patterns ([chars](../crates/anvl-elaborate/tests/source_tuples.rs)) and the prelude queries `text::byte_len`, `scalar_count` and `scalar_at` with byte-versus-scalar oracles ([text queries](../crates/anvl-elaborate/tests/source_text_queries.rs)). P: practical Unicode/text/regex/binary library; `take text` parameters and allocating `text::concat` still fail their probes ([39](../examples/basics/39_text_param.anvl), [41](../examples/basics/41_text_concat.anvl)). | B2 | Conflict: bytes, scalars, normalization and framing are not interchangeable ([representation](../experiments/process-018/representation-contract-screening.md), [dynamic APIs](../experiments/process-018/dynamic-api-screening.md)); retain LOG's explicit UTF-8 contract. |
| F06 | E/M: scalar target widths/operators; at a7f55af (feat/enums, unmerged) also source-executed signed i8–i128 with checked overflow and truncating division ([signed](../crates/anvl-elaborate/tests/source_signed.rs)). P: decimal/big integer/vector capabilities and rounding API; float literals are still rejected by source execution and numeric conversion has no API (provisional [probe 44](../examples/basics/44_numeric_conversion.anvl)). | B2 | Conflict: rounding/range order and strict reductions change answers; scaled integers/library decimals are candidates, not mandatory primitives ([numeric cases](../experiments/process-018/representation-contract-screening.md)). |
| F07 | M: type/access foundations; P: source first-class callables, capture and escape contract. Unchanged at a7f55af: function-typed parameters are still outside source execution ([probe 38](../examples/basics/38_fn_value.anvl)). | B3 | Complement: capture ownership, invocation capability and invocation count are separate axes ([executed Rust witnesses](../experiments/process-018/callable-screening.md)). |
| F08 | P: lazy/generator/comprehension alternatives; bounded streaming host design does not implement them. | B3 | Conflict: eager, lazy and suspended iteration expose different work and retention; two-stream composition matters ([callables](../experiments/process-018/callable-screening.md), [demand](../experiments/process-018/evaluation-abstraction-screening.md)). |
| F09 | P: named/default/variadic convenience; density measurements do not select call semantics. | B3 | Equivalent convenience only if once-only source order survives; default timing/partial application need separate choices ([dynamic APIs](../experiments/process-018/dynamic-api-screening.md)). |
| F10 | E/M: records/visibility foundation; at a7f55af (feat/enums, unmerged) checked record field assignment also runs ([fields](../crates/anvl-elaborate/tests/source_fields.rs)), while public record and enum interfaces are still rejected by source execution ([elaborator](../crates/anvl-elaborate/src/lib.rs)). P: construction/invariant and object-style API comparison. | B4 | Equivalent encapsulation goal across clusters/modules/opaque records, but public type equalities must remain usable ([abstraction](../experiments/process-018/callable-screening.md), HC-INFORMATION-HIDING). |
| F11 | P: method/property/extension resolution compared with free functions. | B4 | Complement: methods/extensions can improve discovery without replacing free-function semantics; ambiguity and lexical scope remain ([API review](../experiments/process-018/dynamic-api-screening.md)). |
| F12 | M: generic checker; P: interfaces/traits/protocols/coherence. | B4 | Complement: interfaces/protocols and generic abstraction need coherence plus valid-client tests; not interchangeable spelling ([dispatch](../experiments/process-018/evaluation-abstraction-screening.md)). |
| F13 | P: runtime polymorphism/provider ABI and heterogeneous storage. | B4, B7 | Complement: runtime provider selection and static specialization cover different storage/evolution needs ([managed](../experiments/process-018/managed-screening.md), [dispatch](../experiments/process-018/evaluation-abstraction-screening.md)). |
| F14 | P: inheritance/delegation/composition port, not an assumption that traits replace classes. | B4 | Conflict: inherited behavioral promises cannot be narrowed by a provider; composition is a baseline, not proof of OOP equivalence ([substitution](../experiments/process-018/representation-contract-screening.md)). |
| F15 | M/E: bounded inference/checker; general source specialization and code-size cost remain open. At a7f55af (feat/enums, unmerged) the checker also infers generic arguments from later call arguments ([typing](../crates/anvl-type/tests/type_checking.rs)) and Copy generic enum instantiations run ([variants](../crates/anvl-elaborate/tests/source_variants.rs)); generic functions are still rejected by source execution ([probe 27](../examples/basics/27_generic_fn.anvl)) pending the owner's generics-compilation decision ([AGENTS](../AGENTS.md)). | B4, B10 | Complement: specialization/staging may trade runtime work for compile time/code size; no blanket zero-cost claim ([systems](../experiments/process-018/systems-screening.md), RX-BOUNDED-SPECIALIZATION). |
| F16 | M/E: nominal/Option foundations; at a7f55af (feat/enums, unmerged) `Option` with Copy payloads also runs on reference/SSA, including `?` ([propagation](../crates/anvl-elaborate/tests/source_propagation.rs)). P: external-data validation and broader structural/subtyping alternatives. | B4, B7 | Conflict: a static annotation/optional type does not validate foreign data; schema adapters complement nominal types ([managed boundaries](../experiments/process-018/managed-screening.md)). |
| F17 | P: associated/GADT/dependent/refinement expressiveness; require a task beyond bounded generics/contracts. | B4 | Complement: refinements, quantities and proofs can discharge different obligations; explicit tests/contracts remain controls ([evaluation/assurance](../experiments/process-018/evaluation-abstraction-screening.md), RI-REFINEMENTS). |
| F18 | E/M: hermetic modules and identity; broader separate-build/evolution not implied. At a7f55af source execution still runs one module and admits imports only for the trusted log stream ([elaborator](../crates/anvl-elaborate/src/lib.rs)). | B9 | Conflict: content, name, domain-type and compatible-version identities differ ([live tooling](../experiments/process-018/live-tooling-screening.md)); retain accepted exact identity. |
| F19 | E/M: affine/read/inout experiments and source fixes; retained borrows and composition remain gated. At a7f55af (feat/enums, unmerged) text queries read an affine `text` argument without consuming it, evaluate text before index exactly once, and report a later-argument panic as that panic ([text queries](../crates/anvl-elaborate/tests/source_text_queries.rs), [control](../crates/anvl-elaborate/tests/source_control.rs)); source function parameters still admit only Copy types and `read` text, so affine tuples/enums and `take` parameters stay outside source execution ([elaborator](../crates/anvl-elaborate/src/lib.rs)). | B5 | Conflict: affine/unique/borrow capabilities do not prove execution, prompt reclamation or progress ([callables](../experiments/process-018/callable-screening.md), [actors](../experiments/process-018/actor-host-screening.md)). |
| F20 | M/E: internal drop/failure boundaries; P: general cleanup API, cancellation and user-defined destruction. | B5, B6 | Conflict: exception, abort, cancellation and ordinary return need separate cleanup traces ([systems](../experiments/process-018/systems-screening.md), [managed](../experiments/process-018/managed-screening.md)). |
| F21 | M: seven memory candidates; P: real shared/cyclic storage and reclamation costs. | B5 | Complement: region/RC/graph/owned models suit different sharing shapes; core-theory claims exclude some mutable states ([evaluation](../experiments/process-018/evaluation-abstraction-screening.md), RX-MEMORY-PORTFOLIO). |
| F22 | E: bounded native layout/host probes; P: general pointer/FFI/atomics/freestanding contracts. | B7, B5 | Conflict: ABI-compatible pointers/native calls do not establish lifetime, permission or containment ([systems](../experiments/process-018/systems-screening.md), [actor/host](../experiments/process-018/actor-host-screening.md)). |
| F23 | M/E: failure/effect machinery; wider source propagation/recovery must preserve abort distinctions. At a7f55af (feat/enums, unmerged) Copy `Option`/`Result` construction, matching and `?` propagation run on reference/SSA; an early return keeps completed `inout` updates and the exact `Result` error value ([propagation](../crates/anvl-elaborate/tests/source_propagation.rs)). Affine payloads and recovery beyond early return remain open; panic and ResourceAbort stay separate contracts. | B6, B1 | Conflict: control recovery is not rollback or repeated-effect safety ([representation](../experiments/process-018/representation-contract-screening.md), [recovery](../experiments/process-018/interactive-screening.md)). |
| F24 | M/E: bounded closed effects/contracts; P: richer handlers/contracts and composed authority. At a7f55af source execution still rejects contract clauses and every effect except `panic` (`io` only for the trusted log stream), so the `requires` and `alloc` probes do not run ([elaborator](../crates/anvl-elaborate/src/lib.rs), [probe 28](../examples/basics/28_contract_requires.anvl)). | B6, B7 | Complement: effects, contracts and proofs cover different obligations; resumed resources and caller assumptions compose explicitly ([evaluation](../experiments/process-018/evaluation-abstraction-screening.md), [assurance](../experiments/process-018/assurance-screening.md)). |
| F25 | P: source async/tasks/cancellation; service cancellation is not source-language evidence. | B5 | Conflict: suspension/re-entry, task ownership and cancellation are not implied by async spelling ([managed lifecycle](../experiments/process-018/managed-screening.md)). |
| F26 | M: isolation precursor; P: real actors/channels/shared-object comparison. | B5 | Conflict: race-safe sharing/messages do not imply bounded queues, fair progress or durable exactly-once effects ([actor histories](../experiments/process-018/actor-host-screening.md), RI-CSP/RI-ACTORS). |
| F27 | E: derived tooling-state recovery only; P: application supervision, distribution and upgrades. | B8, B5 | Conflict: derived-state convergence, supervision and durable application recovery are different guarantees ([interactive](../experiments/process-018/interactive-screening.md), [actors](../experiments/process-018/actor-host-screening.md), HC-SELF-STABILIZATION). |
| F28 | M/E: bounded constants; P: macros/derivation/staging and hygiene. At a7f55af source execution still admits only `fn`/`struct`/`enum` items, so `const` declarations do not run ([elaborator](../crates/anvl-elaborate/src/lib.rs), [probe 29](../examples/basics/29_const_decl.anvl)). | B6 | Complement: constants, generated adapters and hygienic macros have different phase/authority needs ([B6 retention/consumer gates](../experiments/process-018/failure-effects-review.md), [live-tooling staging](../experiments/process-018/live-tooling-screening.md), RI-TYPED-STAGING). |
| F29 | P: metadata/reflection/dynamic adaptation; compare generated adapters before broad reflection. | B6, B7 | Complement: bounded generated views may cover a consumer without open runtime reflection ([representation/views](../experiments/process-018/representation-contract-screening.md)); stale metadata is not authority. |
| F30 | E: restricted host subset; P: general files/network/database/time/crypto suite. Reuse established libraries before proposing primitives. | B2, B7 | Complement: reusable host libraries and explicit adapters supply capabilities; algorithms stay ANVL-owned where approved ([actor/host](../experiments/process-018/actor-host-screening.md), Decision 0046). |
| F31 | M: package identity/architecture; P: supported solver, registry, publishing and compatibility workflow. | B9 | Conflict: integrity, provenance, authorization, revocation and compatibility are distinct ([identity/upgrade](../experiments/process-018/live-tooling-screening.md)); no registry created by this research. |
| F32 | E: formatter/diagnostics/service; at a7f55af (feat/enums, unmerged) the CLI also reports source errors with file, line/column, code and message, prints aggregate results in an owner-approved provisional format and runs with finite, configurable default limits ([CLI](../crates/anvl-elaborate/tests/cli.rs), [display](../crates/anvl-elaborate/tests/cli_display.rs)). P: complete debugger/REPL/editor and clean everyday workflow. | B8, B10 | Complement: live inspection/context and cold rebuild are competing workflows, not interchangeable trust states ([live tooling](../experiments/process-018/live-tooling-screening.md)). |
| F33 | E: bounded portable delivery and native experiments; P: production native/embedded/host integration matrix. | B10, B7 | Complement: native/AOT, portable bytecode and embedded ABI routes solve different deployment requirements ([systems](../experiments/process-018/systems-screening.md), [managed](../experiments/process-018/managed-screening.md)); retain direct LLVM. |
| F34 | E: fixed-corpus and bounded repair/recovery trials; P: general cross-language, multi-model and human benefit. | B8 | Complement: contextual help, checked edits and proof assistance require measured correct-task benefit; none substitutes for requirements ([live tooling](../experiments/process-018/live-tooling-screening.md), [assurance](../experiments/process-018/assurance-screening.md)). |

## Prospective candidates: no parallel implementations

The [existing register](feature-comparison-and-prospects-2026.md) already supplies
baselines, trials and risks. These routes add timing/composition checks; none is
marked a delivered complete capability by this audit.

| Candidate | Reuse / activation and evidence gap | C1 synthesis / evidence |
| --- | --- | --- |
| P01 | B8 + B3: typed holes/context before a new completion trial; matched stale-context and token-budget controls. Existing type results are not completion effectiveness. | Complement: typed obligations constrain candidate repairs but do not establish intent; [Hazel/tooling review](../experiments/process-018/live-tooling-screening.md). |
| P02 | B8: existing transaction engine before expansion; test real apply/recovery boundaries, not just valid receipt hashes. | Conflict: valid receipts are not successful durable effects; [service authority witnesses](../experiments/process-018/interactive-screening.md). |
| P03 | B8 + B9: finite current-consumer comparison executed; actual impact-review accuracy remains required before explanation-benefit claims. | Complement: [B8 checked derivations](../experiments/process-018/tooling-query-review.md) reject missing/stale/false evidence; per-query full-snapshot checking is costly. Graph correctness is not reviewer accuracy, and no persistent cache is implemented. |
| P04 | B10: actual bottleneck plus independent validation before search; compare conventional optimization, freeze search cost and holdouts. | Complement: search proposes transformations, independent semantics judges them; weak law and omitted behavior are false victories ([assurance](../experiments/process-018/assurance-screening.md)). |
| P05 | B9 + B7: concrete version change before migration IR; preserve unsupported semantics and external effects. | Conflict: renamed content or coexisting versions do not imply migrated behavior; [identity review](../experiments/process-018/live-tooling-screening.md), RI-REVERSIBLE-INFORMATION. |
| P06 | B8: only a new fault model reopens existing recovery evidence; full rebuild baseline and no invented authority. | Conflict: reconstructing derived facts cannot repair corrupted authority or replay external effects ([interactive](../experiments/process-018/interactive-screening.md), HC-SELF-STABILIZATION). |
| P07 | B7 + B6: real versioned schema before reflection/derivation; malformed bytes and drift must fail independently of generated code. | Complement: generated decoders complement runtime checks, not raw overlays; [representation](../experiments/process-018/representation-contract-screening.md) and [managed](../experiments/process-018/managed-screening.md) boundaries. |
| P08 | B5: bounded host runtime-state/consuming-handle comparison executed; source protocol APIs, cancellation, retry and version skew remain consumer-gated before type/API freeze. | Complement: [B5 witnesses](../experiments/process-018/memory-concurrency-review.md) distinguish local sequence prevention from remote state/receipts; backpressure and cancellation still need histories. Reuse these controls when comparing richer session APIs. RI-TYPESTATE/RI-SESSION-PROTOCOLS. |
| P09 | B3 + B8: equivalent source/edit tasks before notation changes; compare total verified-task tokens and human interpretation, not characters. | Conflict: fewer characters can add implicit work, ambiguous inference or repair effort ([dynamic APIs](../experiments/process-018/dynamic-api-screening.md), [evaluation](../experiments/process-018/evaluation-abstraction-screening.md)). |

## Cross-cutting design and older-idea coverage

All 34 existing ledger frontiers remain their governing homes. Do not rewrite
historical accepted decisions or frozen scorer bindings to make this audit green.
The 14 handbook dimensions route as follows; this is coverage, not certification.

| Dimension | Existing evidence / missing work and route | C1 evidence and composition question |
| --- | --- | --- |
| 1 Source/density/inference | Type candidate comparison exists; composition and human/token evidence remain B3/B4/B8. | [Callable](../experiments/process-018/callable-screening.md) and [live-tooling](../experiments/process-018/live-tooling-screening.md) evidence; total correct-task cost, not text length. |
| 2 Names/operators/constants/patterns | Bounded comparisons and tests exist; source consumers, broader features and package interactions remain B1/B6/B9. | [Dynamic APIs](../experiments/process-018/dynamic-api-screening.md) and [representation](../experiments/process-018/representation-contract-screening.md); preserve order and admitted identities. |
| 3 Ownership/memory | Strong bounded models/access evidence; real storage/concurrency and cross-family safety remain B5. | [Systems](../experiments/process-018/systems-screening.md), [arrays](../experiments/process-018/array-screening.md), [actors](../experiments/process-018/actor-host-screening.md); aliasing, cycles, retention and completion. |
| 4 Failures/effects/resources | Bounded comparisons exist; cancellation, handlers and whole-application resource attribution remain B5/B6. | [Managed lifecycle](../experiments/process-018/managed-screening.md) and [evaluation](../experiments/process-018/evaluation-abstraction-screening.md); first-error and resumption/cancellation traces. |
| 5 Semantic representation/interfaces | Graph/SSA/source experiments exist; stable interface/cache/migration changes need correspondence and corruption controls in B9/B10. | [Abstraction](../experiments/process-018/callable-screening.md) and [identity](../experiments/process-018/live-tooling-screening.md); layout, exact identity and behavioral evolution remain distinct. |
| 6 Diagnostics/AI/changes | Bounded engine and participant evidence exist; durable/multi-document authority and natural-use benefit remain B8. | [Interactive](../experiments/process-018/interactive-screening.md), [declarative](../experiments/process-018/declarative-screening.md), [live tooling](../experiments/process-018/live-tooling-screening.md); stale/missing information and authority. |
| 7 Portability/native/ABI | Actual bounded routes exist; production native, SDK, target execution and debug usability remain B7/B10. | [Systems](../experiments/process-018/systems-screening.md), [arrays](../experiments/process-018/array-screening.md), [actor/host](../experiments/process-018/actor-host-screening.md); descriptors, ownership and host trust. |
| 8 Assurance | Independent oracle and narrow mechanization exist; composition and compiler-wide proof are absent. B5/B10, with RELEASE-001 independent review retained. | [Seven-statement audit](../experiments/process-018/assurance-screening.md) and [Lustre entry-path review](languages/lustre.md); meaning, premises, current implementation mapping. |
| 9 Security/supply chain | Restricted host/locked dependency evidence exists; new runtime threats, revocation and release provenance must be tested in B7/B9. Research pins are not current vulnerability clearance. | [Live-tooling staging/identity](../experiments/process-018/live-tooling-screening.md) and [actor/host](../experiments/process-018/actor-host-screening.md); source integrity is not permission or native containment. |
| 10 Speed/memory/compiler cost | Useful slice measurements exist; whole-application latency/retention and unsupported native cost axes remain B2/B5/B10. No universal performance score. At a7f55af (feat/enums, unmerged) [basics benchmarks](../examples/basics/bench/README.md) add six kernels in ANVL, C, Rust, Zig, Go and Python plus a compile-time program; ANVL timings are interpreter-only. | [Array](../experiments/process-018/array-screening.md), [systems](../experiments/process-018/systems-screening.md), [evaluation](../experiments/process-018/evaluation-abstraction-screening.md); account for copy, growth, specialization and retained work. |
| 11 Build/bootstrap/distribution | Architecture is researched; actual Stage-1/2/3, diverse compilation and publication campaigns remain B9, not language self-hosting today. | [Oberon](languages/oberon.md), [identity](../experiments/process-018/live-tooling-screening.md) and [Decision 0046](../spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md); replaceable bootstrap, no self-hosting claim. |
| 12 Packages/migration/domains/apps | Portfolio and early vertical exist; domain-specific semantics, substantial apps and package/migration campaigns remain B2/B7/B9. | [Representation](../experiments/process-018/representation-contract-screening.md), [arrays](../experiments/process-018/array-screening.md), [LOG](../experiments/log-cli-001/plan.md); same real workloads before new mechanisms. |
| 13 Human/AI/adoption | Fixed-corpus and small pilots exist; independent humans, established-language baselines and deployment evidence remain B8. No-agent/provider-swap controls required. | [Hazel methods/limits](languages/hazel.md), [API evidence](../experiments/process-018/dynamic-api-screening.md), [assurance](../experiments/process-018/assurance-screening.md); no industry adoption inferred. |
| 14 Research/innovation/process | Risk tiers, faults and qualification exist; this audit closes routing/stale-status gaps, not missing experiments. Apply the shared admission checklist at activation. | [Campaign](../experiments/process-018/language-campaign.md) and this reconciled map; finite C1-C5 research/handoff is complete, not universal historical coverage. |

[Historical concepts](historical-concepts-2026.json): all 19 records have an owner,
assumptions/failure discussion, source references and an evidence test. Some tests
are property checks, not competing-design trials. Their `adopt_now`/`embodied`
labels are intentions or foundations, not blanket implementation certificates.
When activated, compare with the conservative implementation in B1-B10 and record
an exact latest-safe point. In particular, self-stabilization evidence covers
derived tooling state, not arbitrary program state or corrupted authoritative code.

[Recovered ideas](recovered-ideas-portfolio-2026.json): all 51 have source IDs,
owners and falsifiable trials; the 13 RX bundles explicitly state a baseline,
earliest gate, success, kill and evidence requirements. Reuse these bundles:

- B8: human-agent augmentation, incremental semantic truth, layered agent control;
  live environments, structural views and provenance remain optional trials.
- B5: typed temporal protocols, concurrency portfolio and memory portfolio.
- B10: certified compiler evidence, evaluator variety and bounded specialization.
- B7/B9: safe extensibility, versioned data runtime, reversible receipts and
  program-family profiles. Distributed snapshots/leases, persistence, temporal
  data and recovery belong to their real consumers, not automatically to Core.

The older-idea catalog was inspected for traceability, not rerun or re-proven.
Entries outside an RX bundle still use their named owner/trial and B1-B10's
activation rule. `decline_as_core`, `decline` and `defer` remain intact; this audit
does not revive tuple spaces, orthogonal persistence or blackboard authority.

The AI survey's 11 local findings route through B8 (deterministic tools, context,
workflow and evaluation) and B9 (versioned guidance, lifecycle, provider/security
boundaries). Published ecosystem claims remain dated input, not measured ANVL
advantages. Broader human/market/certification questions need real external evidence.

The [AI-native product contract](../experiments/process-018/ai-native-contract.md)
adds stakeholder hypotheses and whole-workflow benefit/evolution criteria without
changing those frozen findings. B8 owns F32/F34/P01-P03/P09 comparisons and human
review questions; B6/B7/B9 retain failure, authority, interop, package and migration
boundaries; B10 retains P04 runtime/memory checks. Reuse P05-P08 at their existing
consumers. At planning and qualification, link the intended benefit, baseline,
independent acceptance checks, current evidence/gap and reopen trigger in the
actual consumer's records. Model/provider portability and no-agent usability need
supported-path checks; adoption requires external evidence. No new batch, trial,
feature support, alpha prerequisite or productivity claim follows from this update.

## Reader-path coherence follow-through — 2026-09-25

The owner requested a further polish and consistency review. The main reading
path and active plans were compared with task status, quality receipts, accepted
Decisions 0036/0046/0047 and the recorded LOG-003 qualification outcome.

- Corrected two live-status contradictions: the prerequisite plan still presented
  its September 12 closure as current, and the application task table called
  LOG-002 complete and LOG-003 planned. They now distinguish the historical A1
  result, reopened receipts and active LOG-003 work.
- Moved the quickstart before milestone history, clarified its prerequisites and
  limited example scope, and separated CI configuration from evidence of live CI.
  The documented quickstart was exercised locally; no clean-machine, Ubuntu or
  full-application qualification is inferred from that smoke check.
- Shortened the handbook's duplicate implementation chronology and explained
  accepted/implemented/measured/qualified/planned, gates, receipts and oracles.
  The feature documents now link the shared review process and active application
  schedule instead of suggesting that all prospective features precede real apps.
- Kept approved decisions, frozen application contracts, the twelve A0 rows and
  historical evidence intact. Contribution upkeep now explicitly checks semantic
  consistency of status and next-step prose, not just link/snapshot freshness.

This is a scoped reader-path review, not a line-by-line audit of every historical
dossier or normative rule, visual-render QA, fresh literature review, independent
review or a claim of zero remaining contradictions. The known native P03
calls/inout input-staleness blocker remains open; no runtime fix or full aggregate
rerun is part of this polish. Retained checks are in the PROCESS-018 evidence below.

## Initial line-by-line audit checkpoint — 2026-09-25

The owner requested a broader line-by-line pass after the scoped polish above.
The [coverage record](../experiments/process-018/line-review.json) inventories
145 Markdown files and records baseline hashes, exact reading ranges, findings
and remaining work. At this checkpoint, 35 files have been read to EOF: all 11
reader-path documents and 24 decisions (0001–0017, 0036, 0039 and 0043–0047).
The guide is partially read; 109 files are unread in this campaign. Earlier
selected inspections and an all-file structural scan do not count as full reading.

Reading complete is not verification complete. Current wording was compared with
selected code, task and authority witnesses; historical counts, external sources
and experimental claims still need their linked dossiers checked. This pass does
not freshly certify every claim in those 35 files, the compiler, or the literature.

Editorial corrections made in this pass:

- Distinguished pre-execution admission failure from post-execution output
  validation failure, including the shared budget and no automatic retry.
- Distinguished the original 0.3.1 authority bootstrap from today's 0.3.2 core.
- Clarified that each allocation-gate invocation tests its own host, and that
  Dependabot schedules update checks rather than automatically applying updates.
- Added the telemetry example's offline-cache prerequisite and separated an
  ANVL program's allocation effects from compiler/interpreter memory use.
- Corrected the application gap map: Decision 0046 already approves its streaming
  contract; implementation and qualification remain. Dated misleading old
  "Current"/"Active" headings in the prerequisite plan without rewriting outcomes.

The existing six CLI tests pass locally on Windows, including the fixture in
which insufficient shared fuel rejects output after execution without printing a
result. This is a regression rerun, not a new behavioral TDD cycle or Ubuntu/full
aggregate qualification. The command and retained output are in the coverage record.

Two manually confirmed table defects remain in authority-bound inputs:

1. Decision 0011, lines 70–71: six header cells but seven delimiter cells.
2. The unified guide, TYP-007 at lines 1020–1021: unescaped hash-concatenation pipes
   inside an inline-code table cell. The hash expression itself must not change.

The [GitHub Flavored Markdown table rules](https://github.github.com/gfm/#tables-extension-)
require matching header/delimiter widths and escaping content pipes, including in
inline spans. These are presentation defects, not new semantic decisions. A narrow
governed repair must inspect extraction and regenerate/requalify affected authority
bindings; this editorial pass does not silently change approved source assets.

One task-metadata question also remains: LOG-004 still lists `owner_decision` as
an external dependency despite Decision 0046's implementation approval. Before
activation, reconcile whether that field represents a separate remaining choice
or stale preparation metadata. Do not clear it or infer broader approval here.

Next reading batch at that checkpoint: the remaining 23 decisions, then the guide and linked topic
dossiers. Finish the inventory and claim follow-ups before calling the whole
documentation set audited. PROCESS-018 stays in progress, and the existing native
P03 input-freshness/integration blocker remains separate from this reading work.

## Decision-reading follow-through — 2026-09-25

Read the remaining 23 decisions in full, plus the dependency-upgrade README.
Coverage is now **59/145 files read to EOF**, one partial guide and 85 unread.
All 47 decisions have been read; that does not verify every cited source,
experimental count or implementation obligation. The coverage record preserves
the initial inventory and exact guide ranges, not a claim of a completed audit.

### Resolved by explicit supersession, not new decisions

| Earlier wording | Controlling later record | Reading consequence |
| --- | --- | --- |
| Decision 0020 says a rename changes discovery metadata, not exact content. | [0027](../spec/decisions/0027-layered-typed-semantic-graph-identities.md), Exact identity and recursion | Declaration rename/move changes the exact subject. Local binder alpha-renaming is a different case; do not generalize its tests to declaration identity. |
| Decision 0027 freezes v1 definition/component transcripts. | [0047](../spec/decisions/0047-complete-nominal-identity-and-admission.md) and its adopted nominal proposal | Current build definitions require shape-complete v2 identity and checked admission. Historical v1 bytes remain historical, not current nominal identity. |
| Decision 0033 keeps incomplete programs out of patch validation/application. | [0034](../spec/decisions/0034-bounded-semantic-transactions.md), narrow sealed-hole transition | An exact incomplete base may be repaired only when complete candidate validation discharges the targeted obligations. Incomplete candidates still cannot execute or apply. |
| Decision 0035 initially caps reported input at 12,000 tokens. | [0035 Amendment 2](../spec/decisions/0035-causal-agent-benchmark.md) | The accepted no-key trial ceiling is 128,000; calibration is unscored, provider snapshot identity unavailable, and other budgets unchanged. This is not a general agent budget. |
| Decision 0037 refers to M1F's independent-person review requirement. | [0036 Amendment 2](../spec/decisions/0036-independent-executable-core-semantics.md), approved 2026-09-02 | Genuine independent review remains required at RELEASE-001 before public release; owner/agent review is not a substitute or certification. |

### New finding: failure phase is ambiguous in authority prose

**LR12, open:** Decision 0025's call rule 7 includes failure/panic *inside the
call* but ends by saying the failed call does not execute. The same phase
ambiguity appears in ACC-003 in the guide (line 1140), generated rules and
obligations. Read literally, this conflicts with ACC-004, PAN-001 and
[Decision 0031](../spec/decisions/0031-explicit-executable-core-ssa.md), which
preserve already-committed `inout` updates when a callee panics.

The recommended clarification is phase-specific: failure during argument/place
preparation prevents callee entry; panic after entry preserves completed effects
and committed updates while performing the applicable unwind/release behavior.
Earlier argument effects do not disappear. Keep ResourceAbort and incomplete
execution's separate contracts; do not add a universal cleanup or rollback promise.
This is proposed reconciliation with existing authority, not a new semantic choice
or an approved patch. A governed repair must update the source rule and decision
wording together, regenerate bindings and requalify affected consumers.

Fresh Windows rerun: all 12 existing `inout` tests pass, including nested mutation
before panic, exact panic origin, RHS failure and update ordering. Their helper
compiles source and compares reference/SSA observations at both logical widths,
but uses legacy raw execution entry points. This is bounded behavior evidence,
not qualification of the entire admitted-input/output boundary, a new TDD cycle,
an Ubuntu replay, or proof of all access failure paths. Retained output:
[decision-reading-inout.txt](../experiments/process-018/decision-reading-inout.txt).
No runtime behavior was changed or demonstrated defective by this wording finding.

**LR13, corrected:** the dependency-upgrade README called its September 4 result
"current" and M3-GATE the next task without a clear historical frame. Added that
frame and dated the handbook link; preserved all historical results, version pins,
remote-run reports and proposed sequence. No live GitHub/advisory check is claimed.

The earlier table repairs and LOG-004 metadata question remain open. Next read
the remaining guide and topic dossiers, then cross-check their consequential
claims and resolve the recorded authority questions before declaring coherence.
The known P03 input-freshness blocker and pending quality receipts are unchanged.

## Follow-through and stopping point

Migration case-study follow-through (2026-09-25): the
[sourced comparison and action map](../experiments/process-018/migration-lessons.md)
connects the supplied articles and counterexamples to B5/B6 lifecycle and memory,
B7 embedding, B8 tooling/AI, B9 bootstrap/dependencies and B10 target qualification.
CONTRIBUTING owns the reusable migration review; the concurrency and LOG plans
apply it at their next named consumer checkpoints. These are planned trials and
review requirements, not delivered features or a replacement feature inventory.
The new dossier was read separately and postdates the 145-file line-review
baseline; reconcile additions when resuming that campaign, rather than treating
the historical count as a complete inventory of today's Markdown files.
The owner's clarification also adds an industry language-selection requirement
matrix to the [feature comparison](feature-comparison-and-prospects-2026.md).
This is the capability-facing follow-through: F-ID placement, current gap and a
real-program acceptance workload for each selection criterion. B2/B4/B5/B7-B10
owners must reconcile applicable rows at activation; process compliance alone
cannot close them. No new feature IDs or implementation claims are introduced.

1. **Done in this documentation slice:** actionable concurrency comparison plan;
   normalized routing for all 34 capabilities, nine prospects and 14 dimensions;
   portfolio/ledger record inspection; corrected stale basic-source inventory
   entries; linked design pressure-test checklist in the contribution workflow.
2. **Next implementation priority unchanged:** finish the accepted application
   slices and requalify affected receipts. Current P03 input staleness is tracked
   by PROCESS-017; documentation does not repair or waive it.
3. **Before the next relevant interface freezes:** activate B3/B4/B5/B7 as its
   real consumer requires, resolve chapter-level research and freeze trials.
   Stage-0 Rust prototypes may inform future ANVL facilities but are not delivery.
4. **When a result changes:** update its existing task/evidence, the affected
   inventory row and this routing report, then review DESIGN. Do not infer fresh
   support from a historical model or launch every research batch at once.

No new semantic approval is requested by this planning slice. Concrete syntax,
type, memory, concurrency, ABI or authority proposals return through the existing
owner decision process. Documentation validation and any integration blockers are
recorded in [PROCESS-018 evidence](../evidence/agent/PROCESS-018.json).

## 2026-10-12 check

Documentary recheck of this audit against the code at a7f55af (branch feat/enums,
unmerged; the audit was written at cc2e1dfe). Source, tests and spec were read;
nothing was executed. Scores below are the commit messages' reports, not reruns.

- **ANVL gap rows updated in place, history kept:** F01, F02, F03, F05, F06,
  F15, F16, F23 and F32 are narrowed by later commits (signed/u16 and bitwise
  source cases; `loop`/`break`/`continue`/`return`; Copy tuples, enums,
  `Option`/`Result` and `?`; `char` and Unicode text queries; generic inference
  from later arguments; readable CLI errors, aggregate display and configurable
  limits). F04 gains a cost-only note (flat copy-on-write arrays). F07, F10, F18,
  F19, F24 and F28 keep their gaps, now with current evidence: function-typed and
  `take` parameters, public interfaces, imports, contract clauses, non-`panic`
  effects and `const` items are still rejected by source execution
  ([elaborator](../crates/anvl-elaborate/src/lib.rs)). No gap is fully closed;
  routes and comparison columns are unchanged. Reported scoreboard at a7f55af:
  33 of 45 settled basics probes and 9 of 11 [programs](../examples/basics/programs/README.md).
- **New dated notes:** after the trace-route table (new witnesses), after the
  interaction map (propagation, arrays, public interfaces) and in dimension 10
  (cross-language benchmarks, interpreter-only).
- **Freshness recomputed:** SHA-256 of the current files differs for five of the
  nine `origin` inputs in the [native layout record](../experiments/native-backend-001/layout-live-inputs.json)
  (`src/lib.rs` of anvl-ssa, anvl-runtime, anvl-semantic and anvl-type, plus the
  production corpus) and for 46 of 96 [P03](../experiments/native-backend-001/p03-current-results.json)
  live inputs. The "five stale live-layout inputs" and P03-staleness statements
  still hold. Hash comparison only; nothing was requalified.
- **Still accurate at a7f55af:** the Decision 0011 table (lines 70–71) and guide
  TYP-007 (lines 1020–1021) defects; ACC-003 at guide line 1140 (LR12); the
  `owner_decision` entry in [LOG-004](../tasks/LOG-004.json); the task statuses
  named above. Decisions 0048 (accepted 2026-09-26) and 0049 (2026-10-01)
  postdate the 47-decision reading count, which stays a dated figure. Pins have
  moved since the 2026-09-29 "runtime dependencies ... remain unchanged" sentence,
  which refers to that follow-through only: Rust is now [1.99.0](../rust-toolchain.toml)
  and Wasmtime [=48.0.5](../crates/anvl-host/Cargo.toml) (commit a01af772).
- **Corrections:** spacing typos ("and15", "adds25", "is10/10", "groups72",
  "on27"); the Decision 0048 sentence now says the proposed trial covers its
  shift boundary and that 0048 itself is accepted.
- **Consistency:** counts checked against their sources (34 ledger frontiers,
  19 HC, 51 RI, 13 RX, 11 AI-survey findings, 14 DESIGN dimensions, twelve
  interaction classes, the C1 sequence 18 to 50, the 24/23/59/85/109 reading
  counts, and spot-checked B1/B3/B4/B5/B8 review counts). F-rows still have
  exactly four cells.
- **Links:** all relative links (362 after this edit) resolve, including
  Markdown anchors; none needed fixing.
- **External claims:** the GitHub Flavored Markdown table rules (spec 0.29-gfm)
  and Dependabot's scheduled, pull-request-based version updates were rechecked
  against GitHub's documentation. Language-specific facts live in the linked
  dossiers and were not rechecked here.
- **Process note:** [AGENTS](../AGENTS.md) (commit 944f69ba) now sets the working
  order (front-end/interpreter limits; tuples, enums, `Option`/`Result` and `?`;
  conversions, generics, I/O and growable collections; then the native backend)
  and moves the heavy aggregate gates to assure mode. Item 2 of the stopping
  point above is the 2026-09-25 position.
