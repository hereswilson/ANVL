# Cross-language feature inventory and ANVL coverage

Research baseline: 2026-09-06. Source-support/routing review: 2026-09-25.
The [October 12 review](#2026-10-12-status-update) used a7f55af on the
feat/enums branch. The December 13, 2026 update checks the normalized family
rows against the compiler at 166936e and reconciles selected
[individual claims](language-matrix/detail-profiles/anvl.md#evidence-by-intent).
The dated research below retains its original scope.
Status: breadth inventory and gap analysis, with bounded support updates below.
This inventory records bounded evidence. It grants no new semantics or target
qualification and leaves the accepted milestone sequence in place.

The [comparison and prospective-feature register](feature-comparison-and-prospects-2026.md)
adds side-by-side language tables, dated demand signals, candidate experiments and
duplicate-prevention rules. This inventory remains the home of F01-F34 and ANVL
support evidence; candidates reuse those IDs rather than defining parallel features.

The [feature/design evidence audit](feature-design-evidence-audit-2026.md) maps
every capability and prospective candidate to shared comparison batches, evidence
gaps and latest-safe decision points. Its follow-up plans are not executed trials.

The [per-language records](languages/README.md), catalogued 2026-09-29, retain
selected findings, source provenance, candidate lessons and open evidence for
each comparator. They link back here for ANVL support status rather than copying
it. Imported research is not a fresh review or a completed language assessment.

The [additional-language review queue](languages/README.md#additional-language-review-queue)
adds seven screening targets and five older research consolidations on 2026-10-02.
Those entries were pending at that checkpoint. Their expanded source reviews now
live in the [language matrix](language-matrix/README.md). They do not
retrospectively expand the completed tables
below or change F01-F34 support. Their questions reuse existing comparison batches
and consumer gates.

2026-10-05: partial screenings of [Sun](languages/sun.md), [Vx](languages/vx.md)
and [Kaikai](languages/kaikai.md) add scoped ownership/concurrency, packaging,
placement/compiler-layout and agent-tooling comparisons. This brought the roster to
65; frozen 62-subject campaign counts remain historical. The [shared watch](languages/watch.md)
tracks relevant changes. These additions change no ANVL feature support or
implementation prerequisites.

2026-12-14: the completed source reviews add checks for bundle identity and
stale edits (Sun, Vx: F31–F34), text indexing and skipped reads (Kaikai:
F05/F19/F20), and search semantics and target selection ([Blood](languages/blood.md):
F05/F31/F33). The [Blood claims](language-matrix/detail-profiles/blood.md)
describe published examples and packaging, not verified compiler enforcement.

The [December reviews](languages/README.md#december-reviews) add MoonBit
(F04/F20/F24/F32), Poly (F24/F27/F34), Dada (F01/F19/F33) and Austral
(F19/F20/F24) to the live source map. The [comparison handoff](feature-design-evidence-audit-2026.md#december-review-handoff)
routes their failure cases to existing consumers. No ANVL feature was
promoted, and the historical comparison tables keep their original scope.

## Purpose and what already existed

The completed [campaign handoff](feature-comparison-and-prospects-2026.md#completed-campaign-handoff--2026-09-29)
prioritizes development across all ten reviews without changing support labels.
[B1's current-source replay](../experiments/process-018/core-execution-review.md)
passes25 tests and reproduces two known unsupported paths at that checkpoint.
The subsequent [developer-alpha source implementation](../experiments/log-cli-001/alpha-checkpoint.json)
supports omitted/explicit unit function results with ordered updates and panic
handling, plus bounded ANVL UTF-8 validation on reference/SSA, both logical widths
and Windows/Ubuntu. Indexed inout remains unsupported. This does not establish
general unit parameters/aggregates, a processing library or full-line budgets.

ANVL should address a broad range of real programming jobs. Evaluate capabilities,
not just keyword counts: being able to encode something in theory is not evidence
that it is practical, safe, efficient or pleasant to use. Conversely, identical
syntax is not required to provide a comparable capability.

We already had substantial feature work, but it was fragmented across the
[guide](../anvl_unified_development_guide_v0_4.md),
[grammar](../spec/grammar/core0.ebnf), accepted decisions and the topic research
linked in the [design handbook](../DESIGN.md). Those cover records, variants,
generics, patterns, ownership/access, effects, contracts and more. They do not
constitute a comprehensive cross-language feature-coverage evaluation.

This inventory covers the original 18 requested languages, Go and Erlang, and
29 additional comparator entries below, including the dated campaign additions
(Ada/SPARK and Pharo/Smalltalk are grouped
families, not claims of identical languages). It identifies representative features
from primary references. It is not an exhaustive audit of every extension,
standard-library API, framework or supported compiler version. No comparative
programs were executed for the original survey. The later
[callable screening](../experiments/process-018/callable-screening.md) records a
bounded Rust witness probe, not a multi-language benchmark. The finite campaign
now completes ten decision-focused reviews, not every possible deep comparison;
inclusion below is not a recommendation to copy a mechanism.
The [interactive-system screening](../experiments/process-018/interactive-screening.md)
adds five source records and replays six existing ANVL authority tests; it does
not implement the other languages' live-development or control mechanisms.
The [declarative/reactive screening](../experiments/process-018/declarative-screening.md)
adds three records and six passing existing analysis tests; it is not execution
of Prolog, Souffle or Lustre, or a rule-engine/reactive feature implementation.
The [array/numerical screening](../experiments/process-018/array-screening.md)
adds Futhark/Chapel/Fortran with bounded host-model falsifiers. No foreign runtime,
new ANVL array feature or cross-language performance result is implied.
The [representation/contract screening](../experiments/process-018/representation-contract-screening.md)
adds COBOL/Forth/Eiffel with worked counterexamples and named consumer tests;
it is source/derivation evidence, not foreign execution or adopted syntax.
The [systems-language screening](../experiments/process-018/systems-screening.md)
deepens C/C++/Zig and records four C++ cleanup cases at O0/O2 plus fault/fatal/quota
controls. Existing C/GCC native evidence is reused at its dated scope; no new C or
Zig trial, broad staging adoption or cross-language cost result is claimed.

The [managed-language screening](../experiments/process-018/managed-screening.md)
deepens Go/Java/C#/Kotlin/Swift with seven worked boundary cases. Cleanup failure,
cancel-versus-completion, nullable validation, re-entry and deployment obligations
feed existing comparisons; no new foreign execution or ANVL feature claim.

The [concise-API screening](../experiments/process-018/dynamic-api-screening.md)
deepens Python/JavaScript/TypeScript/Ruby/PHP/Perl. Four actual Node observations
and a rejected descriptor-copy substitution supplement source-derived API,
validation and representation cases. No other interpreter, ANVL feature or
cross-language performance claim; the detailed records retain source/version limits.

The [evaluation/abstraction screening](../experiments/process-018/evaluation-abstraction-screening.md)
deepens Haskell/Scala/Julia/APL/Koka/Idris 2. Worked demand, shape, dispatch,
fusion, resumption and assurance boundaries feed existing consumers. This pass
adds primary-source/derivation evidence, not compiler runs or new ANVL support.

## Source map: capabilities to investigate

The [C2 reconciliation](feature-design-evidence-audit-2026.md#campaign-reconciliation-and-interaction-map--2026-09-29)
maps every capability/prospect/dimension and twelve interaction classes. The
[B2 grouping comparison](../experiments/process-018/array-screening.md#executed-b2-grouping-results)
measures three Rust host representations under the same bounded LOG observation
contract. Results favor different time/memory choices by workload; they do not
implement ANVL collections or change the support labels below.
The completed [B2 research review](../experiments/process-018/representation-contract-screening.md#b2-review-disposition-and-prioritized-development-handoff)
retains explicit UTF-8/integer policies and records a failed default-budget
comparison plus passing diagnostic checks. LOG-003/005 inherit qualification work;
none of the feature-support labels are promoted by research completion.

The completed [B3 research review](../experiments/process-018/callable-screening.md#b3-research-synthesis-and-review-disposition--2026-09-29)
compares loop/pull/scoped-push control with literal outcomes and event histories;
an eager candidate is excluded by the frozen logical-consumption contract.
Measured survivors show no universal winner. Current ANVL record-source order
was replayed, but callables, generators, labels and defaults remain unimplemented
or unselected as recorded below. B4/B5/B6/B8 own the remaining interaction gates.
The [2026-10-03 exact-question audit](../experiments/process-018/anvl-callables-audit-005.json)
checks 25 F07-F09 questions against current grammar, lowering and local witnesses.
It records bounded stream/helper evidence without promoting generic callable or
sequence support, and does not rerun the dated B3 experiments.

[B4's research review](../experiments/process-018/abstraction-review.md#b4-disposition-and-prioritized-development-handoff)
now adds four API forms over two private Rust providers, invalid-client controls,
signature-correct behavioral faults and bounded timing/footprint observations.
The existing ANVL public-record export test still confirms an unsupported boundary.
No trait, object model, dynamic dispatch or advanced-type support label changes.

The [2026-10-03 abstraction audit](../experiments/process-018/anvl-abstraction-audit-006.json)
checks all 33 F10-F14 questions. Existing record initialization, Copy-value
independence and composition witnesses correct narrower underclaims; this adds
no implementation or fresh execution. Private-item checks do not qualify private
fields across a usable public interface. Internal opaque shapes, direct-call
facts and versioned host profiles are not source existential packages, methods
or a stable plugin ABI. B4's consumer and approval gates remain unchanged.

The [34-question type/module audit](../experiments/process-018/anvl-types-modules-audit-007.json)
separates executable monomorphic local inference from checker-only generic calls.
Core-0 already excludes implicit generalization and trait constraints; the audit
records those existing restrictions without selecting future replacements.
Structural tuple/array/function compatibility is specified, but broader record
subtyping, source proof terms, exactly-once linearity and termination proofs are
not established. Grounded reexport cycles concern name resolution, not cyclic
runtime initialization. B4/B9 still need usable source reuse and public clients;
the audit adds no execution qualification or semantic approval.

The [32-question resource/memory audit](../experiments/process-018/anvl-resources-memory-audit-008.json)
distinguishes existing nonescaping read/inout and built-in affine drops from
user destructors, generic resource managers and first-class references. Built-in
drops cannot fail; panic unwinding does not promise cleanup on ResourceAbort or
external cancellation. Region/Shared/Graph/Raw remain gated, and private native
layout or freestanding experiments do not establish general source support.
Per-question evidence and next probes remain in the matrix owner; no new runtime
execution or memory/FFI policy was approved by this audit.

The [42-question failure/concurrency audit](../experiments/process-018/anvl-failure-concurrency-audit-009.json)
separates checker/runtime contracts from the source elaborator's current rejection
of contract-bearing functions. Closed effects are not open handlers or effect
polymorphism. Service grant checks, consumed IDs and client-assisted reconciliation
are bounded tooling mechanisms, not general source capabilities, durable exactly-once
workflows or automatic stabilization. Existing Lean results concern a narrow abstract
model, not arbitrary ANVL source verification. Source concurrency remains deferred;
this audit adds neither runtime qualification nor semantic authority.

The [62-question compile-time and library audit](../experiments/process-018/anvl-compile-library-audit-010.json)
keeps finite constants, compiler budgets and analysis-only typed holes separate from
general macros, staging or reflection. LOG's bounded JSON routines and typed stream
replay are real source mechanisms, but not general standard-library APIs or admitted
live IO. Every other audited library question has its own evidence gap and acceptance
check. Rust bootstrap files, clocks, crypto, command parsing and measurements do not
establish equivalent ANVL APIs. No runtime qualification was renewed by this audit.

The [delivery, tooling and AI audit](../experiments/process-018/anvl-delivery-ai-audit-011.json)
reviews the final 39 questions and materializes 26 previously reviewed gaps: all
365 questions now have explicit individual dispositions, not 365 implemented
features. The compiler-service facade is not a complete IDE; syntax-node reuse
still follows whole-document parsing, and semantic queries compile afresh. Core-Wasm
JIT and logical-target emission are not production native cross-compilation or
Component-runtime execution. Exact identities and provider-neutral protocols have
bounded implementation/test witnesses, not general agent-productivity evidence.
Package tooling, reusable libraries and source workflow gaps retain consumer gates.

[B6's research review](../experiments/process-018/failure-effects-review.md#b6-synthesis-and-prioritized-development-handoff)
adds three cleanup approaches, independent literal histories and current checker/
IR replays. It retains Result/closed effects/finite constants; general cleanup,
handlers, macros and reflection remain unselected or unsupported as below.
B5/B7/B8/B9/B10 inherit the named acceptance probes and approval boundaries.

[B5's versioned-cache slice](../experiments/process-018/memory-concurrency-review.md)
now supplies bounded host-thread histories, fault detection and scoped cost/retention
measurements. Rust prototypes do not implement ANVL concurrency or shared storage.
The cold caller-resource failure is retained; initialized-caller results account
for its fixed overhead separately. The completed finite B5 review additionally
records ownership/queue/cancellation/cycle/protocol witnesses and eight current
checker/source replays. Source-feature qualification and production memory-family
implementation remain open; research closure changes no feature-support label.

[B7's host-boundary review](../experiments/process-018/host-boundary-review.md)
adds a bounded three-form owned decoder comparison and eight current ANVL host
replays. These are research/selected-regression evidence, not general FFI, source
reflection, new Component resource support or current OS-containment qualification.
The nine-row handoff owns actual-source adapters, generation, views, native targets,
callbacks, host libraries and agent contract-view comparisons.

[B8's tooling review](../experiments/process-018/tooling-query-review.md) executes
the required finite-query comparison against independent closure and current ANVL
source summaries. It retains the worklist baseline and records the high cost of
per-query full-snapshot evidence. Typed-hole/transaction/recovery observations and
the inconclusive agent study remain scoped evidence; no persistent query cache,
new effect semantics, live runtime or demonstrated productivity gain is added.

[B9's package/identity review](../experiments/process-018/package-identity-review.md)
adds an eight-source identity witness and current module/authority replays.
An interface-only cache gives a stale answer; exact subject plus target succeeds
within the fixture. F18/F31 support labels stay unchanged: no package manager,
public nominal ABI, persistent cache, foreign translator or bootstrap is delivered.

[B10's assurance review](../experiments/process-018/backend-assurance-review.md)
adds classified failures and concrete runtime observations, not broader proof or
backend support. Five stale native live-layout inputs block a current evidence
replay and need requalification. F24/F33/F34 support labels remain unchanged.

The [assurance screening](../experiments/process-018/assurance-screening.md)
completes the 50-record breadth pass with Ada/SPARK/Dafny/Bend2/Lean. Seven
existing Lean statements are audited against their actual scope; model/row and
one current Rust corpus replay passed. This does not change ANVL feature support,
prove production correspondence or close the batch reviews.

The [live-tooling screening](../experiments/process-018/live-tooling-screening.md)
deepens Racket/Pharo-Smalltalk/Hazel/Unison. Three current ANVL service tests
passed with exact source bindings and negative/positive boundaries; that does
not demonstrate AI productivity, foreign execution or live runtime updates.
Six worked interactions and five handoff routes feed existing batches.

The [actor/host screening](../experiments/process-018/actor-host-screening.md)
deepens Erlang/Elixir/Pony/Roc. Six worked failure histories and four shared
handoff routes distinguish message handling, durable effects, scheduling,
cleanup and host trust. No runtime run or new ANVL support is claimed.

References were consulted on the research date. Versioned references are selected
baselines, not claims to be the newest releases. Rolling, master and working-draft
documentation must be pinned to a supported compiler before experiments. In
particular, draft features must not be counted as widely deployed capabilities.

| Language and primary reference | Representative inventory inputs | Important boundary |
| --- | --- | --- |
| Rust: [Reference](https://doc.rust-lang.org/reference/), [ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html), [loops](https://doc.rust-lang.org/reference/expressions/loop-expr.html); rolling | Ownership/borrowing, enums and matching, traits, generics, closures, iterator loops, macros, async expressions. | Syntax, trait libraries and async executor support are separate questions. |
| C#: [language overview](https://learn.microsoft.com/en-us/dotnet/csharp/tour-of-csharp/overview), [reference](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/); rolling, [scoped follow-through](languages/csharp.md) | Classes/interfaces, structs, generics, delegates/lambdas, patterns, properties/events, query syntax and async programming. | .NET services are not all language features; nullable analysis, failure precedence and AOT closure need separate qualification. |
| Python: [selected 3.14 references](languages/python.md); reviewed 2026-09-29 | Callable/default and context-manager protocols; annotations and explicit validation. | Source-derived boundaries, not an interpreter or memory qualification. |
| JavaScript: [selected abstract operations and Node witness](languages/javascript.md); reviewed 2026-09-29 | Iterator cleanup and observable copy effects/aliases; inherited dynamic/host API questions. | Four installed-Node observations; not full ECMAScript 2027 or browser/server qualification. |
| TypeScript: [selected docs and design rationale](languages/typescript.md); reviewed 2026-09-29 | Structural/flow assistance, configurable checking and generated-adapter questions. | Pin flags/compiler; source evidence is not runtime validation or an executed checker comparison. |
| Java: [Java SE 25 language specification](https://docs.oracle.com/javase/specs/jls/se25/html/index.html), [scoped follow-through](languages/java.md) | Classes/interfaces, generics, records, sealed types, lambdas, patterns, exceptions, modules and concurrency semantics. | SE 11/25 cleanup and JDK 25 preview task APIs have different evidence status; no current JVM/GC or preview execution claimed. |
| C: [C23 committee draft N3096](https://www.open-std.org/jtc1/sc22/wg14/www/docs/n3096.pdf), [scoped follow-through](languages/c.md) | Pointers, structs/unions, function pointers, preprocessing, storage/layout control and atomics; selected arithmetic/representation/ownership boundaries. | A draft is not compiler qualification; padding, overflow destination writes and allocator failure need explicit adapters. Retain the private native-control scope. |
| C++: [working draft](https://eel.is/c++draft/), [scoped follow-through](languages/cpp.md) | Classes/inheritance, templates/concepts, deterministic destruction, lambdas, constant evaluation, coroutines and modules. | Four local C++20 cleanup witnesses do not qualify the broader object model. Fatal paths, constraint identity and compile-time resources remain distinct contracts. |
| PHP: [selected manual sections](languages/php.md); reviewed 2026-09-29 | Explicit composition conflicts, caller strictness and cleanup failure context. | Rolling multi-version manual; no interpreter/framework/deployment trial. |
| Swift: official book sources for [protocols](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Protocols.md) and [concurrency](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Concurrency.md); rolling main, [scoped follow-through](languages/swift.md) | Protocol requirements and extensions across value/reference types; asynchronous functions, tasks and actors. | SE-0306 and selected book sources distinguish isolation, re-entry, cancellation and cycles; later compiler modes/interop remain unqualified. |
| Kotlin: [basic syntax](https://kotlinlang.org/docs/basic-syntax.html), [classes](https://kotlinlang.org/docs/classes.html), [coroutines](https://kotlinlang.org/docs/coroutines-overview.html); rolling, [scoped follow-through](languages/kotlin.md) | Null safety, smart casts, expression-oriented control flow, classes/properties, lambdas and suspension. | Foreign nullability and cancellation/transfer remain explicit; coroutine library contracts are not implied by a suspend signature. |
| Ruby: [selected Ruby 3.4 references](languages/ruby.md); reviewed 2026-09-29 | Callable arity/control and lexical refinement boundaries. | Released-reference baseline, not an interpreter run or Rails assessment. |
| Perl: [context and packing references](languages/perl.md); reviewed 2026-09-29 | Context-sensitive consumption and compact binary field descriptions. | Independent bytes and exact truncation behavior needed; no interpreter or new class-system claim. |
| OCaml: [5.4 manual](https://ocaml.org/manual/5.4/index.html) | Inference, algebraic variants, modules, objects, labeled arguments, polymorphic variants, GADTs and parallel-programming semantics. | Module abstraction and object abstraction solve overlapping but distinct problems; runtime facilities need separate testing. |
| Zig: [0.15.2 language reference](https://ziglang.org/documentation/0.15.2/), [scoped follow-through](languages/zig.md) | Compile-time evaluation, explicit layout/pointers/slices, error unions, deferred cleanup, tests and allocation control. | Versioned research baseline, no Zig execution: lifetime duties, safety mode, staging/build authority and target flags remain explicit. Upstream issue evidence is not a reproduced/current-release failure. |
| Scala: [selected Scala 3 docs/SIP-35](languages/scala.md); reviewed 2026-09-29 | Opaque identity/representation and contextual resolution; inherited derivation questions. | Historical proposal differs from current semantics; no measured zero-overhead or experimental-feature qualification. |
| Haskell: [2010 semantics/GHC 9.12.2 guide](languages/haskell.md); reviewed 2026-09-29 | Demand-driven composition, required interface behavior and retention diagnostics. | No full modern-extension review, execution or profile; live heap is not process memory. |
| Elixir: [screening](languages/elixir.md), selected Supervisor/GenServer docs displayed 1.20.4; earlier introduction/protocol scope retained | Explicit service restart/shutdown policies alongside inherited pattern/protocol mechanisms. | Runtime/library scope; cleanup and timeout-version limits are recorded. No supervision or dispatch qualification. |
| Go, additional comparator: [language specification](https://go.dev/ref/spec); rolling, [scoped follow-through](languages/go.md) | Structs/interfaces, generics, multiple results, deferred calls, goroutines, channels and selection. | Dated pipeline, memory-model and GC sources inform lifecycle/budget comparisons; no universal collector, hard GC limit or usability benefit inferred. |
| Erlang, additional comparator: [screening](languages/erlang.md), OTP 29.1.1 process/server reference | Process isolation, qualified signal/mailbox order and response handles. | Delivery, response suppression, external-effect completion and self-stabilization are distinct; no runtime trial. |

### Focused additions: assurance, effects, live development and density

These 29 entries extend the source map, not the accepted ANVL feature set. The
companion comparison gives their shared capability IDs, reuse homes and trials.
The original 12 were accessed 2026-09-06; the other seventeen have scoped reviews dated 2026-09-29.
Papers describe their dated designs, while
rolling documentation requires a compiler/version pin before implementation tests.

| Comparator and primary reference | Distinct contribution | Boundary to preserve |
| --- | --- | --- |
| Ada/SPARK: [selected 28.0w review](languages/ada-spark.md); 2026-09-29 | Staged assurance and explicit proved/unproved boundaries. | Validity, aliasing and caller assumptions remain; selected docs, no SPARK execution or product certification. |
| Dafny: [selected reference/optimization review](languages/dafny.md); 2026-09-29 rolling docs, inherited 2014 report | Auditable assumptions, modular specifications and verification-cost stability. | Audit findings are distinct from exit success; proof scope and solver variability remain, no compiler qualification. |
| Koka: [book and historical Perceus sections](languages/koka.md); reviewed 2026-09-29 | Handler composition/resumption and functional reuse candidates. | Research/TODO/model limits explicit; no OS authority, current collector or handler qualification. |
| Pony: [screening](languages/pony.md), selected rolling transfer/scheduling/backpressure/trust tutorial | Capability-checked transfer/sharing with explicit scheduler and native trust limits. | Protocol progress, hard resource bounds and foreign containment require distinct evidence; no runtime trial. |
| Roc: [screening](languages/roc.md), selected rolling-main platform design | Application/host separation with explicit requirements and platform identity. | Nightly/alpha4 examples and incomplete scheduling are qualified; host trust is not a sandbox proof. |
| Julia: [method and 1.11.1 cost references](languages/julia.md); reviewed 2026-09-29 | Multi-axis dispatch, visibility and selective specialization/fusion. | No reproduced timings; cold/warm, code growth, allocations and repeated work remain separate metrics. |
| Racket: [screening](languages/racket.md), selected rolling macro/phase/sandbox docs | Hygienic generation and explicit phase bindings; language-oriented tooling. | Source mappings, build authority, descendant work and safe diagnostic handling need distinct evidence; no execution. |
| Idris 2: [selected official tutorial/prelude](languages/idris2.md); reviewed 2026-09-29, 2021 reference inherited | Quantities, erased evidence, dependent protocols and assumption accounting. | Rolling checker warnings and escape hatches need a pinned trust audit; no proof result or inference replacement. |
| Pharo/Smalltalk: [screening](languages/pharo-smalltalk.md), selected Pharo 9 book sections and rolling project scope | Live inspection/change with explicit image/source synchronization. | Retained initialization closures and cold replay are separate obligations; historical documentation, no current VM qualification. |
| APL: [Iverson and Dyalog 20.0 references](languages/apl.md); reviewed 2026-09-29 | Compositional array notation, shape policy and explicit context questions. | Selected dialect; no interpreter run, token/readability benefit or historical adoption claim. |
| Hazel: [screening](languages/hazel.md), selected 2024 contextualization and 2025 material-obligation papers | Compiler-derived context and explicit unfinished syntax. | Small-study/baseline and source-count limits retained; ANVL build-hole rejection remains; no productivity claim. |
| Unison: [screening](languages/unison.md), selected rolling identity/type/upgrade docs | Names separate from content; distinct domain types and staged upgrades. | Identity does not remove behavioral migration, trust or permission checks; no runtime trial. |
| Bend 2: [guide/bridge record](languages/bend2.md), [review and trials](../experiments/process-018/bend-lean.md); rolling main | Protected requirements and implementation-linked evidence candidates alongside resource-aware APIs. | Not Bend 1/HVM; weak requirements and unproved translation limit claims. No Bend execution or adoption. |
| Gleam: [tour](https://tour.gleam.run/), [decoder library](https://hexdocs.pm/gleam_stdlib/gleam/dynamic/decode.html), [record and trials](languages/gleam.md); rolling documentation | Checked decoders, callback/pipeline ergonomics, labelled calls, binary data, typed OTP APIs and generated consumer declarations. | Targeted documentation only, not an implementation audit. OTP depends on BEAM, externals trust declarations, and binary support differs by target. No ANVL integration trial has run. |
| CLU: [designer's history](https://publications.csail.mit.edu/lcs/pubs/pdf/MIT-LCS-TR-561.pdf), [scoped record](languages/clu.md); 1992 retrospective | Representation abstraction, incremental iteration and explicit failure/interface choices; RI-ADT lineage. | Selected sections, no compiler replay; composition and delivery limits are recorded. Reuse the existing B3/B4/B6 comparisons, not another implementation queue. |
| Common Lisp: [condition-system reference](https://www.lispworks.com/documentation/HyperSpec/Body/09_a.htm), [record](languages/common-lisp.md); hosted ANSI reference | Separate failure signaling, recovery choice and cleanup policy. | Selected semantic pages; no runtime trial. Recovery choices are not external authority or arbitrary-effect rollback. |
| Scheme: [R7RS-small](https://standards.scheme.org/official/r7rs.pdf), [record](languages/scheme.md); retrieved 2021 cover | Explicit tail-space contract, hygienic expansion and control re-entry. | Selected sections, not all dialects; preserve ANVL evaluation order and distinguish hygiene from sandboxing. |
| Interlisp: [project history](https://interlisp.org/history/timeline/), [record](languages/interlisp.md); historical and current project notes | Integrated repair assistance and explicit change histories. | No image/user trial; distinguish source transactions from arbitrary undo, and historical constraints from causal adoption claims. |
| Self: [2024.1 reference](https://handbook.selflanguage.org/2024.1/langref.html), [record and implementation studies](languages/self.md) | Uniform abstraction, source observations and dependency-aware optimized live change. | Dated implementation studies are not modern ANVL speedups or approval of a JIT; dispatch and debug costs remain workload-specific. |
| Oberon: [Oberon-07 report](https://people.inf.ethz.ch/wirth/Oberon/Oberon07.Report.pdf), [record](languages/oberon.md); 2013/2016 revisions | Explicit modules, type extension and narrow low-level boundaries. | Not Oberon-0/2; no compiler trial. Visible unsafe imports do not establish isolation; measure whole-application complexity. |
| Prolog: [SWI tabling manual](https://www.swi-prolog.org/pldoc/man?section=tabling), [record](languages/prolog.md); rolling | Demand-driven tabled queries, conditional answers and invalidation. | Selected SWI semantics, not all Prolog. Search can remain unbounded; warning is not a hard cap and unknown is not false. |
| Datalog/Souffle: [tutorial](https://souffle-lang.github.io/tutorial), [record](languages/datalog-souffle.md); rolling | Explicit recursive relations and bounded/expandable derivations. | Separate finite fragments from arithmetic extensions; negation, update and explanation policies require a contract. No foreign execution. |
| Lustre: [V4 tutorial](https://www-verimag.imag.fr/DIST-TOOLS/SYNCHRONE/lustre-v4/distrib/lustre_tutorial.pdf), [record and V6/Vélus sources](languages/lustre.md) | Initialized synchronous streams, clocks and cross-layer compilation assurance. | Distinguish logical traces, physical timing and theorem coverage of the actual entry point. Selected sources, not full proof or board qualification. |
| Futhark: [0.27.0 reference](https://futhark.readthedocs.io/en/stable/language-reference.html), [record](languages/futhark.md) | Functional arrays, consuming operations, explicit parallel work and contextual host values. | Separate value semantics from cost and completion contracts; no implicit reassociation, universal GPU win or unchecked host isolation. |
| Chapel: [data parallelism](https://chapel-lang.org/docs/language/spec/data-parallelism.html), [record](languages/chapel.md); served 2.10/2.9 pages | Logical domains, tasks and placement are distinct axes. | Overlap, repeated writes and communication costs remain explicit; mixed documentation versions need a pinned executable trial. |
| Fortran: [2023 draft](https://j3-fortran.org/doc/year/23/23-007r1.pdf), [record](languages/fortran.md) | Precise array evaluation, locality and descriptor interoperability. | A draft or compiler flag does not qualify actual support; numeric options, aliasing and lifetime obligations survive abstraction. |
| COBOL: [GnuCOBOL guide](https://gnucobol.sourceforge.io/HTML/gnucobpg.html), [record](languages/cobol.md); guide identifies July 2020, 3.1 RC-1 | Explicit decimal policy, record representation and dialect-aware migration. | No blanket exactness/byte compatibility; selected older implementation documentation, vendor access limits and no execution. |
| Forth: [standard usage](https://forth-standard.org/standard/usage), [record](languages/forth.md); online standard and rolling Gforth tutorial | Explicit composition, staging and environment contracts. | Stack counts/comments do not enforce types or authority; recovery is not rollback. No footprint or density advantage measured. |
| Eiffel: [official contract tutorial](https://www.eiffel.org/doc/eiffelstudio/I2E-_Design_by_Contract_and_Assertions), [record](languages/eiffel.md); rolling documentation | Behavioral API views and provider-substitution obligations. | Monitoring configuration, inherited meaning and type validity are separate evidence; no whole-object-model adoption or compiler qualification. |

2026-09-29 screening follow-through: Rust's [record](languages/rust.md) separates
capture ownership from invocation obligations and links pinned 1.96.0 witnesses;
[OCaml's record](languages/ocaml.md) adds 5.4 interface-equality and call-order
counterexamples; [Gleam's record](languages/gleam.md) distinguishes callback sugar
from lifetime/effect guarantees. These change comparison requirements, **not** any
F-row support classification.

## ANVL evidence and status vocabulary

- **B — bounded executable evidence:** a named source workload works on its tested
  path. This does not generalize to every type, combination or backend.
- **L — specified/layered:** present in the accepted core or individual compiler
  layers, but broad source-to-execution coverage is not established here.
- **D — deferred direction:** explicitly outside the current core or deferred by
  existing design records. This is not permanent rejection.
- **U — unassessed:** this survey does not establish an accepted, complete ANVL
  solution. It is not proof that no relevant code exists anywhere in the repository.

Mixed entries separate an existing foundation from a missing broader capability.
Do not turn these labels into a readiness percentage.

Evidence keys used below:

- **G:** [normative graph](../spec/spec-graph.json),
  [grammar](../spec/grammar/core0.ebnf) and the historical
  [guide](../anvl_unified_development_guide_v0_4.md), read with accepted patches.
- **E:** [current source elaborator](../crates/anvl-elaborate/src/lib.rs),
  [while witnesses](../crates/anvl-elaborate/tests/source_while.rs),
  [array witnesses](../crates/anvl-elaborate/tests/source_arrays.rs), and
  [record/text witnesses](../crates/anvl-elaborate/tests/source_records_text.rs).
  Bounded while, fixed Copy-array and non-generic record/text paths now execute
  through reference/SSA. This corrects the original survey's stale exclusions;
  it does not establish general loop/match/generic/callable support or backend
  parity. Grammar and hand-built IR acceptance are not source execution evidence.
  At a7f55af on the feat/enums branch (since merged to main), E also includes
  [control](../crates/anvl-elaborate/tests/source_control.rs),
  [signed](../crates/anvl-elaborate/tests/source_signed.rs),
  [field/bitwise](../crates/anvl-elaborate/tests/source_fields.rs),
  [tuple/char](../crates/anvl-elaborate/tests/source_tuples.rs),
  [enum/Option/Result](../crates/anvl-elaborate/tests/source_variants.rs),
  [propagation](../crates/anvl-elaborate/tests/source_propagation.rs) and
  [text query](../crates/anvl-elaborate/tests/source_text_queries.rs) witnesses.
  Generic functions/records, guards, let destructuring, affine aggregates,
  floats and backend parity were outside that snapshot.
  The [basics audit](../experiments/process-018/anvl-basics-audit-002.json) and
  [text and numeric audit](../experiments/process-018/anvl-text-numeric-audit-004.json)
  also describe earlier revisions. The family rows below include later source
  examples and tests inspected at 3849dec. Each link identifies the scope of
  the evidence. A test's presence does not certify a fresh run on this host.
- **V:** [telemetry source workload](../examples/telemetry-validation/README.md),
  [delivery results](../experiments/delivery-vertical-001/results.json) and
  [host execution tests](../crates/anvl-host/tests/delivery_vertical.rs).
- **T:** [type-checker evidence](../experiments/type-checker-001/results.json),
  [module evidence](../experiments/module-system-001/results.json) and
  [pattern research](../experiments/pattern-usefulness-001/research.json).
- **M:** [memory alternatives](../experiments/memory-model-001/results.json),
  [affine flow](../experiments/affine-flow-001/README.md) and
  [access model](../experiments/access-model-001/README.md).
- **R:** [effects/contracts/resources](../experiments/effect-contract-resource-001/results.json).
- **H:** [handbook dimensions and open questions](../DESIGN.md), including backend,
  tooling, recovery, interoperability and release boundaries.

## Normalized feature coverage

The [generated language matrix](language-matrix/MATRIX.md) compares the research
subjects with ANVL and joins this table to the audit's gaps/routes. Edit ANVL
support here, not in the generated view. Comparator findings and desired candidate
directions do not promote implementation, approve mechanisms or erase evidence gaps.

The [individual feature inventory](language-matrix/SUBFEATURES.md) now decomposes
these families into precise questions for every comparator and ANVL. Its
[ANVL detail owner](language-matrix/anvl-details.json) extends this inventory with
per-subfeature intent, implementation/test/authority references and remaining
work; it does not replace the family summaries below. A family's bounded or
deferred label must not be blindly copied to its children. Research gaps remain
explicit rather than being inferred as absence, adoption or completed implementation.

The [library coverage and boundary guide](language-matrix/README.md#language-and-library-boundaries)
extends these same owners with collection algorithms, text/numeric utilities and
host/service APIs. Sorting/searching live under F04, sequence transformations under
F08, and finer file/network/data questions under F30. Standard-library, platform
and ecosystem availability remain distinct; adding a comparison question does not
change ANVL's support or select a library/provider.

The comparator column names useful starting points, not exclusive owners of a
feature and not a claim that the mechanisms are semantically equivalent. Source
references for those languages are in the source map above. Proposed probes are
future work, not completed tests.

| ID | Programmer capability; useful comparators | ANVL status and evidence | Smallest useful coverage probe |
| --- | --- | --- | --- |
| F01 | Bindings, arithmetic, conditions, direct functions; all surveyed families | B for signed and unsigned arithmetic, bitwise operators, early return, recursion, [lazy else-if chains](../crates/anvl-elaborate/tests/source_patterns.rs), [float operations](../crates/anvl-elaborate/tests/source_numbers.rs) and [functions with contracts](../crates/anvl-elaborate/tests/source_contracts.rs) on the tested interpreter paths. L for other operator and type combinations (G, E, V). | Combine overflow and contract failures in successive conditions and check which one runs first. |
| F02 | Repetition, early exit, iteration; Rust, C, Python, Go | B for source while, nesting, mutation and zero iterations on reference/SSA; at a7f55af (feat/enums, merged) also loop, break, continue and loop break values. D for labelled exits; U for general iterator/for forms (G, E). | Extend the bounded scan with every claimed early-exit form and ownership/failure interactions. |
| F03 | Records, variants, tuples, destructuring and exhaustive matching; Rust, OCaml, Haskell, Scala | B for tuples, records, enum/Option/Result construction and exhaustive matching, including [generic record patterns](../crates/anvl-elaborate/tests/source_patterns.rs), [guards over owned payloads](../crates/anvl-elaborate/tests/source_guards.rs), [public records and enums](../crates/anvl-elaborate/tests/source_public_nominals.rs) and a [recursive boxed tree](../examples/basics/programs/10_binary_tree.anvl). L for destructuring in `let` bindings (G, T, E). | Compare nested record and tuple bindings in a match and a let, including an attempted second move. |
| F04 | Fixed arrays, slices, growable sequences, maps and sets; C, Zig, Python, JavaScript | B for fixed Copy arrays with indexed reads and writes (E). The provisional `--std` library supplies a growable [Vec](../library/vec.anvl) and ordered [Map](../library/map.anvl) used by the [word counter](../examples/word_frequency.anvl). [CLI tests](../crates/anvl-elaborate/tests/programs.rs) cover ordering and Unicode. Lookups require a copy function. U for a general slice or set API. | Check allocation limits and retained storage after repeated insertion, replacement and removal of owned values. |
| F05 | Text, bytes, Unicode, formatting, regex and binary packing; Perl, Python, PHP | B for decoded text, moves, equality, concatenation, Unicode character patterns and byte/scalar queries (E). The provisional [StringBuilder](../library/string_builder.anvl) appends text, characters, booleans and selected integers with [UTF-8 and boundary tests](../crates/anvl-elaborate/tests/programs.rs). U for a general processing library including regex and binary packing. | Round-trip binary input through a UTF-8 log parser and distinguish malformed encodings from size limits. |
| F06 | Numeric range/precision, decimal/big integers, vectors; C, C++, JavaScript, Python | B for checked signed and unsigned arithmetic through 128-bit examples, truncating integer division, bounded shifts, [f32/f64 literals and arithmetic](../crates/anvl-elaborate/tests/source_numbers.rs) and [explicit numeric conversions](../crates/anvl-elaborate/tests/source_conversions.rs). [Negative probes](../examples/basics/conversions/expected.json) cover implicit widening and `as` casts. U for decimal, arbitrary precision and vector libraries. | Money arithmetic and wide-integer round-trip with explicit rounding/overflow. |
| F07 | First-class functions, closures/captures, higher-order APIs; Rust, JavaScript, Ruby, Haskell | B for [named function values](../crates/anvl-elaborate/tests/source_functions.rs) passed, stored, returned and called indirectly with checked parameter modes and effects. The [map library](../library/map.anvl) takes comparison and copy callbacks. U for closures that capture local state. | Capturing callback used by a collection operation; escaping/lifetime negatives. |
| F08 | Generators, lazy sequences and comprehensions; Python, JavaScript, Haskell | B for bounded [LOG stream replay](../crates/anvl-elaborate/tests/log_stream_execution.rs) and named [collection callbacks](../library/map.anvl). U for general lazy sequences, generators, iterator cleanup and fusion (G, E, H). | Streaming transform of input larger than available memory with early termination. |
| F09 | Named/default/variadic arguments and ergonomic API calls; Python, Kotlin, Ruby | U for these conveniences; core direct calls are not equivalent coverage (G, E). | Configurable API with defaults; compare source size, ambiguity and diagnostics. |
| F10 | Encapsulation, construction and composition; C#, Java, Swift, Ruby | B for record construction, field assignment, Copy-value independence and record/array composition (E). [Public interface tests](../crates/anvl-elaborate/tests/source_public_nominals.rs) cover public records and enums with Copy and affine fields, including field order and variant payloads. U for an opaque cross-module API or complete object model (G, T). | Stateful component with private invariants and a public operation API. |
| F11 | Methods, properties and extensions; C#, Swift, Kotlin, Scala | U beyond record-field syntax and free functions (G). | Extensible domain API; compare free functions, methods and extension resolution. |
| F12 | Interfaces, traits, protocols and constrained polymorphism; Rust, C#, Swift, Go, Haskell | B for [explicit generic definitions](../examples/basics/programs/11_generic_helpers.anvl) without trait bounds. D for traits (G, T, H). | Two storage implementations consumed by one generic client. |
| F13 | Runtime polymorphism, plugins and heterogeneous collections; Java, C++, TypeScript, Elixir | D for dynamic dispatch; U for a complete plugin/object protocol (G, H). | Runtime-selected provider with an explicit allocation and failure contract. |
| F14 | Class inheritance, overriding, mixins and delegation; C++, C#, Ruby, PHP | U: no class/inheritance production in the current grammar (G). | Port a small hierarchy; compare inheritance, delegation and composition fairly. |
| F15 | Generic reuse, inference and specialization; Rust, Java, OCaml, Zig | B for local inference, generic enums including Option/Result, [generic records and functions](../examples/basics/programs/11_generic_helpers.anvl), and [monomorphic copies](../crates/anvl-elaborate/tests/source_functions.rs) for inferred argument types, recursive calls and function values. Specialization has per-definition limits. Core-0 excludes implicit generalization and trait constraints (G, T, E). | Combine generic recursion with an owned record and verify diagnostics at the specialization limit. |
| F16 | Structural/union typing, narrowing and nullable values; TypeScript, Kotlin, Scala | B for matching Option values with Copy payloads and [owned text](../examples/basics/generics/17_affine_unwrap_or_text.anvl), including the absent case. L for nominal identity and structural tuple, array and function contracts. U for broader structural-record typing, subtyping and narrowing (G, T, E). | Validate an external JSON-shaped value and narrow safely without unchecked casts. |
| F17 | Advanced type relations, associated types, GADTs and type-level computation; Rust, OCaml, Scala, Haskell | U beyond the bounded core type system; traits remain D (G, T, H). | Typed expression evaluator or typed pipeline; measure proof burden and checker cost. |
| F18 | Modules, visibility, namespaces and abstraction boundaries; OCaml, Java, Rust, Perl | B for [public types](../crates/anvl-elaborate/tests/source_public_nominals.rs) and [constants](../crates/anvl-elaborate/tests/source_constants.rs) within a module. L for [import resolution, aliases, private access and re-exports](../crates/anvl-resolve/tests/resolution.rs). The [provisional library](../README.md#try-the-collections-library) shares the application module. U for general multi-module application delivery. | Multi-module API with private implementation, aliases and dependency errors. |
| F19 | Ownership, borrowing and alias control; Rust, C++, Swift | B for [explicit text moves, rejected reuse and selected-arm transfers](../crates/anvl-elaborate/tests/source_records_text.rs), plus [read and inout calls](../crates/anvl-elaborate/tests/inout.rs) with alias rejection and copyback of completed mutations on panic. L for the broader access model (M). | Combine a nested inout call with an affine move and a failing later argument, then check the surviving values. |
| F20 | Deterministic resource cleanup; C++, Zig, Python, Go | B for dropping unused owned fields (E) and [cleanup on a failed precondition](../crates/anvl-elaborate/tests/source_contracts.rs). L for the wider unwind contract. D for custom destructors and U for general user-facing cleanup (G, M, H). | Acquire two resources; verify release on success/failure; separately qualify cancellation and abort boundaries. |
| F21 | Shared/cyclic data and automatic memory management; Java, C#, OCaml, Swift | D for broader memory families; existing directions are not production support (M, H). | Cyclic object graph with bounded retention and reclamation measurements. |
| F22 | Low-level layout, pointers, FFI, atomics and freestanding use; C, C++, Zig | D for general unsafe/FFI; experimental backend bridges do not supply a general source facility (G, H). | Call a small C ABI and round-trip a layout; isolate unsafe authority and target assumptions. |
| F23 | Recoverable failure, absence, exceptions and propagation; Rust, Java, Python, Zig | B for [Option/Result propagation](../crates/anvl-elaborate/tests/source_propagation.rs) with Copy payloads, including a live text parameter and exact error type checks. [Owned Option payloads](../examples/basics/generics/17_affine_unwrap_or_text.anvl) execute through matching. L for general affine `?` propagation and the distinct panic/ResourceAbort contracts. D for exceptions (G, R, E). | Failing multi-step operation with typed recovery; preserve distinct resource aborts. |
| F24 | Contracts, effects and explicit authority | B for [assertions, requires and ensures](../crates/anvl-elaborate/tests/source_contracts.rs) on normal and failing paths. [Effect checks](../crates/anvl-type/tests/effect_contract_resource.rs) cover declarations and calls. [Host tests](../crates/anvl-host/tests/contract.rs) separately require an exact external grant for the tested Wasm capability. D for broader effect systems (G, R). | Trace one permitted effect across checking and host execution, then revoke its grant and verify the observable outcome. |
| F25 | Async tasks, structured concurrency and cancellation; C#, Swift, Kotlin | D for async/concurrency; compiler service cancellation is not source-language async (G, H). | Concurrent requests with timeout, cancellation and no leaked children/resources. |
| F26 | Channels, actors, isolation and synchronization; Go, Elixir, Erlang | D for actors/concurrency (G, H). | Bounded producer/consumer with backpressure, race and deadlock controls. |
| F27 | Supervision, restart, distributed recovery and upgrade | D for supervisors; U for general application-level recovery (G, H). | Inject worker failure and stale state; prove stated recovery bounds and authority preservation. |
| F28 | Compile-time computation, macros and derivation; Zig, C++, Rust, Scala | B for [checked constant evaluation](../crates/anvl-elaborate/tests/source_constants.rs) with forward references, aggregate values, target widths, rejection reasons and lowering limits. D for general macros and reflection (G, H). | Derive a serializer; measure expansion limits, diagnostics and reproducibility. |
| F29 | Reflection, annotations and dynamic adaptation; C#, Java, PHP | D for reflection; U for a complete metadata/derivation API (G, H). | Schema-driven serialization without unchecked type assumptions or ambient capabilities. |
| F30 | Files, processes, networking, databases, time and cryptography | B for [CLI file input and loopback HTTP](../crates/anvl-elaborate/tests/programs.rs). The host supplies UTF-8 text from one regular file up to 64 KiB or one POST body up to 4 KiB. [Stats](../examples/stats/main.anvl) and [word count](../examples/word_count.anvl) receive no file or socket handles. U for general-purpose I/O, databases, time and cryptography. | Check exact size boundaries, malformed UTF-8 and worker isolation across consecutive requests. |
| F31 | Packages, dependency resolution, publishing and compatibility | D for a package registry/stable ABI; repository supply-chain controls are not an ANVL package manager (G, H). | Hermetic two-package application with a reproducible dependency update and rollback. |
| F32 | Formatting, diagnostics, debugging, tests, REPL and editor workflows | B for [service diagnostics and checked repair candidates](../crates/anvl-service/tests/protocol_service.rs). L for the broader tooling design and U for a complete everyday developer experience (H). | Build, diagnose, repair and debug a failing source program from a clean environment. |
| F33 | Native, portable, embedded and host-language integration | B for portable telemetry (V), [standalone programs](../crates/anvl-elaborate/tests/standalone.rs) on Linux and Windows x64, [hosted LLVM](../crates/anvl-elaborate/tests/llvm_host.rs) for checked integers through 128 bits, floats and collections on the same hosts, [emulated Linux Arm64 workers](../crates/anvl-elaborate/tests/arm64/guest.py), [Mac objects](../crates/anvl-elaborate/tests/hosted_llvm/darwin.py) on both architectures, and one [LLVM scalar example](../crates/anvl-elaborate/tests/llvm.rs) on [two emulated boards](../crates/anvl-elaborate/tests/freestanding/boards.py). The [experimental browser adapter](../examples/text-browser/run.mjs) uses a restricted text-input Wasm interface. U for production native delivery and parity across targets (H). | Same source workload on each claimed target, with startup, size and memory measurements. |
| F34 | AI-readable structure, safe edits, reproducible repair and recovery | B for [checked change proposals, stale approvals and recovery](../crates/anvl-service/tests/protocol_service.rs) in the compiler service. U for broader gains in agent correctness or efficiency (H). | Frozen edit tasks, independently scored correctness, exact token usage when available and stale-edit negatives. |

The [October 1 Effect ecosystem follow-through](languages/typescript.md#effect-ecosystem-follow-through--2026-10-01)
adds a prospective comparison under F12/F18/F20/F23/F24/F30/F32/F34: checked
service wiring, typed-error composition and cohesive library conventions.
Explicit parameters, static/generated wiring and typed environments remain
candidates; no DI runtime, broader effect semantics or support-label promotion
is adopted. The linked plan includes provider identity/lifetime, authority and
agent-cost controls and its existing batch activation gates.

Its [reliability/testability extension](languages/typescript.md#reliability-and-testability-follow-through)
also refines F08/F16/F20/F23-F26/F28-F30/F32/F34 and P07 with virtual-time tests,
shared-schema tools, retry policies, structured tasks, backpressure, tracing and
validated/redacted configuration. These remain planned comparisons under the
existing rows; Effect's library facilities do not promote ANVL's support labels.

The [Convex ecosystem follow-through](languages/typescript.md#convex-ecosystem-follow-through--2026-10-01)
refines F16/F18/F23/F24/F27-F32/F34 with managed-operation boundaries, reactive
queries, transactions/durable jobs, isolated stateful components, shared schemas
and development tooling. Reuse P02/P03/P06/P07 only within their actual scope;
bounded compiler transactions/recovery do not establish database durability.
These are library/runtime/application comparisons with existing gates, not
new TypeScript language features or ANVL support-label promotions.

The [application ecosystem deep dive](../experiments/process-018/ecosystem-comparison.md)
adds ten concrete comparators to these existing capabilities, grouped into eight
unrun comparisons. It sharpens failure/lifetime composition, durable job identity
and retention, transaction replay, sync acknowledgement versus authoritative
observation, actor interleaving, source-derived application plans, incremental
views and reproducible build graphs. Sources, costs, independent controls and
F/P/B consumer gates live in the shared record. No support label changes; these
are mostly selectable library/runtime/tooling candidates, not new core syntax.

The later [hybrid application-testing review](../experiments/process-018/ecosystem-comparison.md#hybrid-application-testing)
adds TesterArmy e2e under F32/F34 and B8, with existing F24/B7 authority and B9
replay boundaries. Scripted, live-hybrid and replayed-hybrid comparisons are
unrun; fixed independent checks and required interaction paths cannot be changed
by the agent. This is a tooling candidate, not another language feature or
support-label promotion.

## OOP is several decisions, not one checkbox

ANVL currently has records and functions, not a Java/C#-style class system. That
does not answer whether its eventual abstraction model will be adequate. Separate:

1. Keeping state and invariants behind an API (F10).
2. Convenient operations associated with values (F11).
3. Reusing algorithms across implementations (F12/F15).
4. Selecting implementations at runtime (F13).
5. Reusing implementation through inheritance, delegation or composition (F14).

Evaluate real ports before claiming that one mechanism replaces another. A trait
system does not automatically supply runtime dispatch, subclass compatibility,
object identity, reflection or framework interoperability. Likewise, adding
classes would not by itself solve those problems. No choice is approved here.

## How to turn breadth into implemented capability

### Active priority: application-driven core coverage

The most immediate gap is between accepted constructs and useful executable
source programs. Extend the existing bounded F01-F05 source witnesses, then close
remaining F15, F18 and F23 consumer gaps. Inspect each witness across parsing, checking,
elaboration, reference execution, SSA and each backend actually claimed for it.
Unsupported stages must remain explicit rather than bypassed with hand-built IR.
Use the [application plan](../experiments/log-cli-001/plan.md) for the active order
and frozen alpha acceptance rows. The applications drive prerequisite work now;
they do not wait for every capability in this inventory. This does not replace
the accepted internal M3 sequence or authorize extra alpha features.

### Before interface freeze: evaluate architecture-shaping abstractions

Before freezing interfaces that would constrain them, investigate callable/capture
semantics, OOP/polymorphism, resource cleanup, memory families and interoperability
(F07, F10-F14, F19-F22). Compare at least two credible mechanisms and a simple
existing-core baseline where one genuinely expresses the task. Keep unsupported
or inconvenient cases in the results; do not curate them away.

### Longer-term consumers: prove useful applications, not just isolated syntax

Use the existing proof-product ambitions as consumers of this inventory:

| Workload | Coverage it pressures |
| --- | --- |
| Text/binary CLI and developer tool | Iteration, collections, Unicode, regex, errors, files, packaging and diagnostics. |
| Web/application server | Ergonomic APIs, serialization, abstraction, networking, concurrency, cancellation and observability. |
| Storage engine/database | Layout, allocation, persistence, indexing, transactions, synchronization and crash recovery. |
| Runtime/tool runner | Modules, host interop, process control, caching, sandboxing and startup cost. |
| Freestanding/kernel experiment | Explicit allocation, layout, hardware access, atomics and absence of mandatory hosted services. |
| Numerical/data pipeline | Precision, vectors, collection pipelines, parallelism and predictable memory use. |
| Long-running concurrent service | Isolation, backpressure, supervision, bounded recovery and upgrade compatibility. |

These are evaluation targets, not promises of competitive production replacements.
A Linux distribution additionally needs packaging and integration beyond language
features. Profiles may offer different runtime services, but any shared semantics
and portability limits must be explicit and tested.

### Evidence and decision rule for each feature batch

Use the design pressure-test and feature-quality checkpoints in
[CONTRIBUTING](../CONTRIBUTING.md); record the review in the existing task or
experiment. This inventory owns capability coverage, not another process checklist.
Feature-specific review must name the F-IDs, real programmer task, accepted rules,
missing source-to-execution paths and whether the solution belongs in source
semantics, libraries, runtime profiles, tooling or interoperability. Keep residual
compromises and unsupported paths explicit.

Measure the dimensions relevant to that task: correctness, security, supply-chain
exposure, compatibility, diagnostics, human/AI task success and token cost,
compilation, runtime, startup, peak memory and output size. Explain inapplicable
dimensions rather than inventing measurements or a universal score. New syntax,
semantics or authority still require the existing owner/decision process.

Baseline parity is a floor to investigate, not a ceiling on invention. Include a
new alternative when there is a concrete hypothesis for improving a measured
limitation; compare it with the strongest practical baseline, not a straw man.
Do not add interacting mechanisms merely to match feature counts, and do not reject
useful capabilities merely because the smallest current core cannot express them.

## Limits and follow-up

This first pass establishes a place to track breadth, identifies concrete gaps,
and anchors each requested language to primary references. It does not establish
full parity, optimal feature selection or an exhaustive absence audit of ANVL.
The Swift, Perl and Erlang samples are particularly selective; modern GHC
extensions, detailed standard-library inventories and framework compatibility
need deeper passes when their batches begin. The larger-language references also
require chapter-level evaluation before individual designs are adopted.

Keep this map current when a feature batch changes support, when a claimed source
path gains/loses coverage, or when comparator versions are updated. Retain dated
experiment results; update status with new evidence rather than rewriting history.

## 2026-10-12 status update

Scope: the research above was written at cc2e1dfe. This update inspects the tree at
a7f55af on the feat/enums branch, which has since been merged to main; the 34 commits
in between were read with their code and tests. No tests or programs were run in
this pass; corpus pass counts come from commit messages. Intents are unchanged.
Per-question detail lives in the [ANVL detail owner](language-matrix/anvl-details.json)
(new evidence A98-A117).

Status changes (current, all with implementation and test evidence):

- F01: early return (b45f680c, `source_control.rs`) becomes B. Recursion also
  becomes B as a correction: self-recursive source calls already have crate
  witnesses and basics probe 02 (fib) passes. Mutual recursion appears only in
  `examples/basics/programs/09_calculator.anvl`, reported passing at a7f55af.
- F02: loop, break, continue and loop break values become B (b45f680c, fe1c79a6).
  The row now names labelled exits D and iterator/for forms U, replacing the
  old "L for other grammar forms".
- F03: tuples (bb24c42c), variants/enums (d2d9e3ae) and exhaustiveness become B.
  Exhaustiveness rests on the checker's T3020/T3021 usefulness analysis plus
  source execution of explicit-constructor final arms, with a source-text
  T3020 conformance case. The earlier SSA final-catch-all limit no longer
  applies. Guards, let destructuring, record patterns and affine or public enums
  remain L; record-payload variants cannot be constructed in source (T3001).
- F05: scalar iteration becomes B through the prelude's `text::scalar_count` and
  `text::scalar_at` (a7f55afe). This is indexed access, not an iterator, and
  each `scalar_at` call walks from the first scalar.
- F06: signed integers become B (c8c84bdc); u16 is added to the unsigned witness.
  Floats stay L: their types pass the signature filter, but float literals are
  not lowered.
- F15: generic types become B for Copy generic enum instantiations (d2d9e3ae).
  Generic functions stay L, although the checker now infers from later
  arguments (e0d74ad9). Generic records are still rejected.
- F16/F23: nullability, Option, Result and `?` propagation become B for Copy
  payloads (d2d9e3ae, 459a609e).

Notes refreshed without a status change: record field assignment (fee21023,
F03.record_update, F10.value_semantics, F19.inout), bitwise operators (fee21023,
F06.unsigned_integer, tested on u32 with i8/i128 spot checks), copy-on-write arrays and
ElementChargeV2 (51b92336, F04), tuple results (F09.multiple_returns, still no
documented convention), char literals (7560e62c, F05.unicode_text) and the
interpreter scope (F33). F32.test_runner now notes that the basics runner is a
repository scoreboard, not an in-language test framework. Further notes without a
status change: Copy tuples crossing function boundaries (F16.structural_typing,
still L because function types do not execute), read text parameters
(F19.shared_borrow, still L), readable CLI errors (F32.structured_diagnostics),
the Wasmtime pin (F33.jit) and the CLI display (F05.formatting). Stale source
descriptions were corrected by appending dated sentences: A2, A6, A8, A35, A89
(Wasmtime now =48.0.5, a01af772) and A93 (flagless CLI, readable errors,
provisional display).

Commits with no support-label effect: readable CLI errors and the basics corpus
(476bef0a, b39265c5), the nested-record CLI stack repair (81b4e64f), qualified
variant lookup (7056dd8c, a prerequisite of the enum slice), the toolchain
upgrade (a01af772), process changes (944f69ba, 307f9c06), CLI capacity and
limits (9efbb471, a036611c), native read compatibility (d4880d4b) and the
compile-speed series (59cc08ee through 0f302a5b, c515fec6). The provisional CLI
display (b33d8707, e8f0417e) is a tooling format, not a source formatting API.

Recommended for owner review, not applied: intent for F01.recursion and
F05.scalar_iteration (both still "unselected" although implemented, and the
latter backed by exact prelude functions). All new B labels should be
requalified now that feat/enums is merged to main.
