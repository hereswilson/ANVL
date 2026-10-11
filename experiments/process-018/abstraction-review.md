# B4 abstraction review: replaceable grouped-log queries

2026-09-29, PROCESS-018 C3/C4. **Finite research/handoff review complete;
not new ANVL semantics or feature implementation.**
F10-F18 with B3/B5/B6/B8/B9/B10 interactions; existing module/type/access research
and Decisions 0016/0047 remain governing. Reuse
[the C1 abstraction cases](evaluation-abstraction-screening.md) and
[B2's grouping study](array-screening.md#executed-b2-grouping-results).
This dossier is the owning comparison, not another feature queue.

## Current boundary and question

Current source records/direct functions work in bounded cases. Resolver privacy,
imported-generic identity/typechecking and complete nominal admission have tests.
But `public_record_exports_wait_for_complete_interface_shape_metadata` explicitly
rejects public record source export. These layers do not establish a separately
compiled ANVL abstraction or general source trait/generator support.

Question: for a read API over grouped LOG statistics, can two private
representations support the same clients and a later operation without erasing
domain identity, leaking layout or assuming a matching signature proves behavior?
This is a Rust host feasibility/cost probe. It is not JSON, whole LOG, ANVL
separate compilation, a stable foreign ABI or proof of a general expression-problem
solution. The two extension axes are a provider representation and a client
operation expressible through an existing primitive; novel operations needing
private state are deliberately outside that narrower property.

## Primary research selected for this review

- [Wadler's 1998 expression-problem note](https://homepages.inf.ed.ac.uk/wadler/papers/expression/expression.txt),
  question and caveat sections: adding cases and operations while preserving
  type safety and independent compilation is a stronger target than changing a
  closed enum and rebuilding. The proposed historical GJ solution had an
  implementation caveat; its date is not evidence of current language failure.
- [Liskov/Wing 1994](https://www.cs.cmu.edu/~wing/publications/LiskovWing94.pdf),
  introduction, history-property discussion, subtype-definition and discussion
  passages: client-visible histories and invariants matter in addition to method
  shapes. Extra mutators can invalidate a supertype's reasoning. This selected
  reading is not a full proof review or automatic formal guarantee for our probe.
- [OCaml 5.4 module examples](https://ocaml.org/manual/5.4/moduleexamples.html)
  show both private representations and the valid-client failure caused by hiding
  needed element-type equality; `with type` restores that relationship.
  [Generative functors](https://ocaml.org/manual/5.4/generativefunctors.html)
  distinguish fresh type identities from repeated applicative use. No OCaml run.
- Rust rolling [trait rules](https://doc.rust-lang.org/reference/items/traits.html),
  [coherence rules](https://doc.rust-lang.org/reference/items/implementations.html),
  [trait objects](https://doc.rust-lang.org/reference/types/trait-object.html) and
  [variance](https://doc.rust-lang.org/reference/subtyping.html) distinguish
  associated-type relationships, overlapping implementation rejection,
  dynamically dispatched borrowed views and mutable-type invariance. A generic
  method is not automatically usable through a trait object. These are separate
  choices, not one universal OOP switch.
- The Rust compiler's [monomorphization guide](https://rustc-dev-guide.rust-lang.org/backend/monomorph.html)
  explains concrete-instance collection and code generation with build/code-size
  costs. This implementation account is rolling, separate from the local
  Rust1.96 execution pin. No blanket speed/size winner follows from the guide.
- Reuse the dated [Eiffel](../../research/languages/eiffel.md),
  [Julia](../../research/languages/julia.md), [Scala](../../research/languages/scala.md),
  [CLU](../../research/languages/clu.md), [Oberon](../../research/languages/oberon.md)
  and [Self](../../research/languages/self.md) screenings for behavioral
  substitution, two-axis ambiguity, opaque identity and delegation/invalidation.
  They are not newly replayed runtimes or full implementation audits here.

Our hypothesis: a small explicit query contract plus nominal key equality and
visible provider wiring can supply much of this port's abstraction without
inheritance, ambient implicit selection or mandatory allocation. An explicit
function dictionary is the requirement-derived challenger to builtin trait
selection; it is known dictionary passing, not a novelty claim. It must pay its
actual indirection, wiring and evolution costs and may lose to ordinary functions.

## Frozen probe — preregistration

Host: installed Rust1.96.0, edition2024, x86_64-pc-windows-msvc, no dependency or
installation. All artifacts under target/process-018. New experimental library
and client only; original B2 implementation and production source unchanged.

Two separately compiled library providers: sorted vector and BTreeMap, with
private storage and a shared public `ServiceKey` nominal type (owned text, no
normalization). A separate same-shaped `HostKey` is not interchangeable.
Public Stats is an immutable value with count/sum/max accessors; constructors
aggregate (key,duration:u32) input using B2's group/counter/first-error contract.
This shares policy, not an independent arithmetic oracle.

Four client mechanisms over identical lookup:
1. Direct free-function composition with concrete providers.
2. Generic Query trait, explicit Key=ServiceKey relationship.
3. Borrowed dynamic Query trait object; no required box/heap-owned object.
4. Explicit typed function dictionary with borrowed concrete state, no implicit
   instance search. This retains the state type; it is not heterogeneous erasure.

Two operations: totals over a query sequence and a later maximum operation using
only lookup. Queries may repeat or miss; misses contribute zero. Freeze literal
fixtures before implementation:
- z7,a2,z3 with queries z/missing/a/z -> totals count5,sum22 and max7.
- empty -> zero totals/max; zero-capacity nonempty -> groups error at line1.
- a2,a3 at one group -> count2,sum5,max3; a2,b1 -> groups error line2.
- a0,a0 with ceiling1 -> count-overflow line2.
- a3,a3 with ceiling5 -> sum-overflow line2.
- a2,b6 at capacity1/ceiling5 -> groups error line2 before numeric error.
- composed/decomposed accent keys remain distinct, literal counts/sums/max.
Both providers and all four mechanisms must satisfy the same literal queries.
No candidate consensus as oracle; no generated expected output from the provider.

TDD: first constructors/lookups stubbed, four mechanism tests must fail and the
reused allocator control may pass. Implement only afterward; at most one red/green
plus two harness/setup repairs, never expectation repair. Semantic fault:
tree lookup returns absent for existing z. It still implements the signature;
all mechanisms must reject the wrong literal totals for that provider.
A second fault weakens capacity admission by rejecting updates to existing keys
at full capacity; require the intended constructor boundary, not generic failure.

External-client compiler controls, one attempt each, retain intended diagnostic:
private tuple constructor access; same-shaped HostKey passed as ServiceKey;
generic client missing associated-key equality; overlapping two-axis trait impls;
generic-method trait used as a dynamic object; static-only function supplied
where any input lifetime is required. Record exact codes/spans/text; compiler
setup/launch errors do not count as expected rejections. The positive external
client must build/run with each provider and public equality. No raw-pointer ABI.

Freeze later cost cells now: groups1/32/1024; query counts512/65536, all hits,
duration7 per group; four modes x two providers x six workloads x five samples
=240 retained rows, one warmup each, rotate modes/providers. Query/input
construction outside query measurement; black-box inputs/views; record ns and
requested/peak/residual bytes with the unchanged allocator. Require correct
count=query count, sum=7*queries,max7 and release-to-baseline. Limits: additional
requested/peak64KiB and residual0 per query phase (not RSS or construction cost).
Equal counts cannot justify a universal speedup; retain resolution/noise limits.

Separate compilation/code-size observation: one optimized library build, then
four selected-mode clients using the same body and fixtures; no LTO, one codegen
unit, opt-level3. Record command/tool hash, elapsed build time, library bytes,
client file bytes and PE .text virtual size if readable. One build/mode only:
diagnostic footprint observations, not a statistically ranked compiler benchmark,
stable ABI promise or full dependency/monomorphization-growth study.

Supervised limits:60s each rustc invocation,30s runtime/control,120s whole query
measurement,120s each existing Cargo test. No competing performance work.
Stop failed candidates before measurement, preserve negative outcomes. Record
fixture/source hashes before execution and results after; no budget expansion
without a dated reason.

Existing ANVL replay, one locked/offline run per exact test:
- anvl-resolve/resolution::enforces_private_access_and_normalized_binding_conflicts:
  exact N2005/N2003/N2002 and rejected build.
- anvl-type/type_checking::imported_generic_functions_retain_their_resolver_identity:
  valid cross-module generic client and stable imported identity, not execution.
- anvl-elaborate/source_records_text::public_record_exports_wait_for_complete_interface_shape_metadata:
  existing explicit unsupported export boundary, not feature qualification.
These distinguish layers; none substitutes for later ANVL provider execution.

## Further source review and worked boundaries

The [OCaml 5.4 GADT chapter](https://ocaml.org/manual/5.4/gadts-tutorial.html),
recursive evaluator, inference and refutation sections, gives a real expressivity
benefit: constructor-specific type equalities refine branches. It also shows
existential escape without suitable polymorphic annotations and deliberately
bounds pattern splitting to avoid nontermination. This is source evidence,
not an executed OCaml trial. A typed evaluator/pipeline can justify those
obligations later; ordinary grouping lookup does not require them.

[Kotlin's extension guide](https://kotlinlang.org/docs/extensions.html) explains
static extension-receiver selection, member precedence and a distinct dynamic
dispatch receiver for member extensions. Our worked consequence: a receiver's
runtime class alone does not identify the called operation. A new member can
change which call wins after recompilation. Method-like notation is therefore a
resolution/evolution choice, not just punctuation. No Kotlin execution.
The direct Swift documentation endpoint supplied only a JavaScript shell;
the attempted Scala other-new-features explicit-nulls URL was inaccessible.
Neither supplies new evidence here. Existing Kotlin/managed and Scala records
retain their dated null/interop/context limitations; no unsafe narrowing is
inferred from a nullable annotation.

These reinforce four distinctions:

- Two same-shaped domains remain different even when storage costs are equal.
- A public associated-type equality can be essential for valid clients while
  provider fields remain private.
- An accepted interface shape can admit a behaviorally wrong provider.
- Adding a client operation expressible through lookup is easier than adding an
  operation needing hidden state. This probe does not solve unrestricted extension,
  arbitrary multiple dispatch, open inheritance or mutable history preservation.

## Executed outcomes — 2026-09-29

[Library](abstraction-library.rs), [external client](abstraction-client.rs),
[raw results](abstraction-results.txt) and [validation](abstraction-validation.txt).

One stub run: four intended literal failures, allocator control passed. One
implementation: all five tests passed. A constructor panic gained case/provider
context; expected results were unchanged. Each mechanism uses both providers,
four positive fixtures and five constructor-failure fixtures. The implementation
shares checked arithmetic and client reduction logic; it is not four independent
algorithms. Literal answers are the oracle.

Two separately compiled semantic faults were caught by every mechanism:
missing existing z produced (1,2,2), not (5,22,7); rejecting updates at full
capacity failed construction at line3. Both faulty libraries passed interface
typechecking. All six external misuse controls failed for the intended reasons:

| Invalid client | Observed Rust rejection | Boundary, not ANVL qualification |
| --- | --- | --- |
| Direct private ServiceKey construction | E0423 | Public constructor, private representation |
| HostKey supplied to ServiceKey API | E0308 | Same-shaped nominal domains differ |
| Generic client forgets public key equality | E0308 with equality-bound suggestion | Rejecting this client is an interface-knowledge problem, not bad representation |
| Two overlapping argument-axis implementations | E0119 at Left/Right intersection | Coherent rejection, not automatic selection or general multiple dispatch |
| Generic method behind trait object | E0038 | Generic availability and dynamic compatibility differ |
| Static-only input function used for every lifetime | E0308, one type more general | Narrower accepted inputs cannot satisfy that universal callback contract |

All 240 query measurements passed exact totals/max and release/allocation checks.
All additional requested/peak/residual values were zero during the borrowed query
phase; building the owned providers/keys does allocate and was excluded.
Each measurement performs both operations, each walking the query list, rather
than measuring one isolated method call.

| Groups / provider (65536 queries) | Direct median [range], µs | Generic median [range], µs | Dynamic median [range], µs | Dictionary median [range], µs |
| --- | --- | --- | --- | --- |
| 1 / Sorted | 563.3 [549.1,577.3] | 550.2 [537.2,575.4] | 705.8 [685.9,887.6] | 728.3 [703.3,768.8] |
| 1 / Tree | 436.7 [428.7,467.1] | 469.3 [431.1,475.1] | 751.1 [663.9,801.3] | 728.4 [705.1,800.3] |
| 32 / Sorted | 4464.8 [4205.8,5473.2] | 4309.0 [4144.4,4717.2] | 4041.7 [3997.0,4148.1] | 4032.9 [4024.7,4220.0] |
| 32 / Tree | 4293.2 [4050.9,5966.4] | 3851.7 [3637.6,4188.7] | 4277.7 [3719.4,4458.2] | 4079.9 [3766.8,4484.4] |
| 1024 / Sorted | 12481.0 [11875.6,12758.0] | 12455.8 [12248.6,13939.9] | 11997.5 [11513.4,12090.7] | 12004.6 [11419.3,12973.9] |
| 1024 / Tree | 10595.5 [10359.0,10650.8] | 11772.7 [10149.5,12301.9] | 10307.7 [10277.8,11879.8] | 10542.3 [10087.7,10776.8] |

Single process, five retained samples per cell, explicit non-inlined dispatch
wrappers and black-boxed inputs/views. Small/large workloads differ; outliers are
retained (including the 149300ns tiny dictionary sample), not selectively rerun.
Do not infer that dynamic dispatch is intrinsically faster at large cardinality:
optimization/code shape, search, instrumentation and host noise all contribute.
No universal winner or ANVL speed claim follows.

| Selected-mode client | Build ms, single observation | Executable bytes | PE .text virtual bytes |
| --- | --- | --- | --- |
| Direct | 407.3489 | 143872 | 102099 |
| Generic | 408.6146 | 143872 | 102099 |
| Dynamic | 372.1187 | 143360 | 101443 |
| Dictionary | 376.7711 | 143360 | 101475 |

The same optimized rlib (105768 bytes) was reused for four separately compiled
clients, each passing both providers. Equal Direct/Generic sizes are not proof
of identical bytes or universal zero-cost specialization. Runtime and constructor
code dominate this tiny footprint; these observations cannot select a language
ABI or predict code growth at hundreds of instantiations. Library-only build time
was not captured separately: the 2.157968s measurement command includes library/
client compilation and execution. This missing metric is retained, not filled by
an unregistered rebuild. No stable binary ABI, incremental-change benchmark or
independently extensible provider package was tested.

The three existing ANVL boundary tests passed once each: exact resolver privacy
diagnostics, accepted imported generic identity/typechecking, and explicit
unsupported public-record export. **The last pass confirms a capability limit,
not that public interfaces now execute.** No production or accepted semantics
changed. No tool install, expectation repair, failed-candidate performance result,
human/agent trial or external independent review.

Test-strength limit: the existing export test checks an error containing
`Unsupported`, not the exact reason. Inspection of the current elaborator's
public-struct guard returns `Unsupported("public_record_interface")`; the separate
generic/contract guard also confirms source lowering is narrower than typechecking.
The capability conclusion uses this code inspection as well as the replay.
Before qualifying that source slice, B4/B10 should bind its negative test to the
specific intended diagnostic and add a valid public-interface execution; no test
or production behavior is changed by this review.

Final library SHA256:
`d454527bb4c0d0e96a88fda7b5b1fce793bc8cf23af05f4f4448a4586253778f`.
Final client (cost drivers added after green) SHA256:
`a592ac0a984c3a61be2d1022be97d89ec9b8684cd4674d889801da4f5d25f4b2`.
Transcript SHA256: `abd289c718765b2b0b9f0b445d2e7985a0d75d3f1d2e55b2fd0a67e44135de5f`.
Preregistration and red/green source hashes, tool hash, commands and all raw
diagnostics/measurements remain in the transcript.

## B4 disposition and prioritized development handoff

**B4's finite decision-focused research/handoff review is complete.**
This is not acceptance of traits, class inheritance, dynamic dispatch, advanced
types or an ANVL module ABI. The full capability/consumer boundaries are:

| Capability / disposition | Existing owner, prerequisite and approval gate | Acceptance / reopen trigger |
| --- | --- | --- |
| F10/F18: complete public shape/interface admission before an ANVL replaceable library claim; retain private storage and domain identity | B4/B9, actual LOG library consumer and Decisions0016/0047; source/admission slice approval before implementation | Two separately checked/admitted ANVL providers, positive cross-module clients, private misuse and changed-public-shape controls. Reopen on that consumer, not this Rust success. Current unsupported export stays explicit. |
| F12/F15: compare constrained generic API with explicit dictionary/control; no trait policy selected | B4/B10, admitted source generics and a real two-provider consumer before Core-1/M6 abstraction freeze | Preserve public key equality, reject incompatible clients/overlap, account for instantiated code growth and checker limits. Reopen for duplicated algorithms, inference ambiguity or material build/runtime cost. |
| F13: keep runtime dispatch an explicit separate capability, not an implicit allocation policy | B4/B5/B7, heterogeneous provider need, lifetime and host ABI contract before layout commitment | Borrowed versus owned views, invalid escape, release/unwind, calls after provider replacement, actual allocation and target layout; this borrowed Rust probe covers no plugin ABI. New lifetime/runtime policy requires approval. C5 clarification: reopen on an actual heterogeneous provider port or lifecycle/layout defect. |
| F11: defer method/property/extension syntax; retain free functions and qualified provenance | B4/B8/B9, observed API discovery/repair friction before call-resolution freeze | Member/extension conflicts, imported-name growth, written evaluation order, getter effects and rebuilt-client selection. Compare correct-task effort and stable resolution, not source brevity. C5 clarification: new syntax/resolution needs approval; reopen on measured discovery/repair friction or a resolution conflict. |
| F14: composition/delegation baseline; inheritance remains a serious but unselected alternative | B4/B6 at a real hierarchy needing override/substitutability, before object-model authority | Same hierarchy behavior, narrowed preconditions, changed helper meaning, extra mutation/history and diamond/conflicting defaults. Reopen when composition fails that port; matching method types alone cannot pass. |
| F16: retain explicit variants/Option and checked boundary decoding; defer broader structural/union/subtyping selection | B4/B7 with LOG decoder/foreign consumer; no unapproved coercion or null policy | Valid false-like/missing/malformed values, foreign mutation after a check, distinct same-shaped domains and invalid narrowing. Static shape/annotation is not a validator; B2/B7 own actual external data tests. C5 clarification: reopen on a concrete decoder/narrowing defect or unmet foreign representation; new coercion/null/type policy requires approval. |
| F17: defer GADT/dependent/refinement expansion; retain associated-equality insight | B4/B8/B10, typed evaluator/pipeline or protocol defect beyond bounded generics/runtime checks; M6/new semantics and Decision0037 proof gate | Same useful accepted/rejected programs, existential escape, annotations, weak assumptions, exhaustion/timeout and diagnostic repair. Reopen on a defect or measured burden the simpler contract cannot address. |
| Cross-cutting: reuse a behavioral conformance corpus and explicit provider identity in generated API views | B4/B6/B8/P09 and B9 before view/productivity or substitution claims | Include signature-correct wrong providers, stale views, nested/changed selection and independent behavior oracles. A view must reduce total verified repair cost under a frozen trial; no new AI benefit claimed here. C5 clarification: public view/participant work needs approval; reopen on stale-view faults or an actual API-repair consumer. |

The next research batch is B6 failure/effects, with B1's no-regression review
alongside. B5 must qualify owned views/mutation/history; B7 actual foreign layout;
B8 diagnostics/views; B9 independent extension/version substitution; B10 code
growth/assurance. Their remaining evidence is not counted as completed by this
read-only immutable snapshot probe. Existing F/P identifiers and historical
HC-INFORMATION-HIDING / RI-ADT / RI-REFINEMENTS /
RX-BOUNDED-SPECIALIZATION routes remain unchanged.
