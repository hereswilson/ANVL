# Prolog research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/prolog.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: SWI-Prolog rolling 10.1.16 manual; optional XPCE library documented separately from ISO/core Prolog (XPCE guide includes 2005 baseline and later maintained pages). 2026-10-12 check: swipl-devel master VERSION reads 10.1.18 (development series); the swi-prolog.org manual could not be re-read (permission prompt unanswered); ISO/IEC 13211-1:1995 confirmed 2024 with Cor 1-3; no record corrections.

[Source record](../records/prolog.json)

## Design

Prolog separates relational goals from search strategy; SWI tabling changes repeated/recursive goal evaluation into memoized suspension and resumption [S1](#source-s1). Modules and foreign calls are implementation facilities, not assumptions about every Prolog dialect [S5](#source-s5), [S7](#source-s7). Optional XPCE adds dynamic objects and delegation as a library; it is not evidence that ordinary ISO Prolog provides static OO typing [S17](#source-s17), [S18](#source-s18).

## Implementation

Incremental tables track dependencies, invalidate after updates and re-evaluate on demand. Unchanged answer sets stop unnecessary propagation, but invalidation remains table-granular [S2](#source-s2). Threads have private stacks and shared global data [S6](#source-s6). Stack GC is distinct from atom and clause reclamation; erased clauses remain available to active logical views. Rational trees work for many term operations but cannot simply be asserted or arithmetically evaluated [S12](#source-s12), [S13](#source-s13).

## Strengths

Declarative relations suit dependency/reachability queries. Tabling avoids repeated work and some recursion loops while retaining goal-directed evaluation; cleanup handles nonlocal backtracking exits [S1](#source-s1), [S4](#source-s4). Expansion source locations and XPCE runtime-derived class interfaces provide useful tool integration points [S14](#source-s14), [S17](#source-s17), [S18](#source-s18).

## Tradeoffs

Unbounded terms/answer sets still diverge or exhaust memory. Ordinary cached tables become stale when facts change. Mutable global effects and C code need separate safety controls [S1](#source-s1), [S3](#source-s3), [S5](#source-s5). Load-time expansion can execute directives; global hooks compose poorly and complicate source tools [S14](#source-s14). Sandbox safety declarations cannot prove foreign code and side-effect-free reads can still disclose private facts [S15](#source-s15), [S16](#source-s16), [S19](#source-s19).

## Worked boundary

After deriving reachability a-to-c from a-to-b and b-to-c, retract b-to-c. A nonincremental cached answer may persist; an incremental declaration must recompute. A truncated search must return unknown rather than conclude no path [S2](#source-s2), [S3](#source-s3). Second falsifier: whitelist an RDF reader with no writes, then request a confidential graph. Side-effect safety is insufficient; the API must restrict readable graphs. Compiler expansions need their own trusted boundary [S16](#source-s16), [S19](#source-s19).

## Alternatives

Compare demand-driven tabling with Souffle bottom-up relations and a straightforward work-list algorithm. Favor the simplest model with independently checked update semantics for compiler facts [S1](#source-s1), [S2](#source-s2). Compare explicit transformations with ambient expansion hooks; compare plain relational modules with XPCE only when GUI/object identity is required [S14](#source-s14), [S18](#source-s18).

## ANVL implications

B8/F27-F34: prototype explicit complete/unknown/invalidated analysis states, not general Prolog integration. B5/F20: include cut/abandonment-style exits in resource lifetime tests [S3](#source-s3), [S4](#source-s4). B6/F28 tracks transformation provenance and load-time authority; B8/F24/F34 tests data confidentiality separately from mutation safety. Do not import XPCE/Prolog as a required ANVL runtime [S14](#source-s14), [S16](#source-s16).

## Experiment

Freeze finite graphs, insertions/deletions and a trusted fresh BFS oracle. Compare cached/incremental/work-list results after every edit, force resource exhaustion, and count recomputation and memory. Prior finite ANVL/host trials remain inherited, not a fresh SWI benchmark [S2](#source-s2), [S3](#source-s3). Add a read-only confidential-fact fixture and interacting expansion hooks; expected denial and original source spans are fixed independently of implementation. Fresh execution remains false [S14](#source-s14), [S16](#source-s16).

## AI native considerations

Never let generated logic turn timeout/undefined into false. Preserve query assumptions, fact versions and source provenance; importing a native pack grants code execution and requires normal supply-chain review [S3](#source-s3), [S8](#source-s8). Untrusted generated terms must not acquire privileges through trusted expansion hooks or broad read-only declarations [S16](#source-s16), [S19](#source-s19).

## Open questions

Documentary scope covers SWI search/tabling, control/cleanup, memory/cycles, modules, FFI/threads, staging/sandbox, packs and a concrete optional OO library. Other Prolog dialects, static type extensions (F17), all package APIs and production sandbox escape/performance testing remain outside this bounded review; no claim of universal dialect or execution coverage.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | partial | Predicates, unification and arithmetic; not imperative assignment semantics. | [S1](#source-s1), [S9](#source-s9) |
| [F02](../features/f02.md) | language | Recursion, backtracking and repeat/cut control. | [S4](#source-s4) |
| [F03](../features/f03.md) | partial | Compound terms and list patterns; no audited static exhaustiveness. | [S1](#source-s1), [S11](#source-s11) |
| [F04](../features/f04.md) | partial | Lists and answer tables; full map/array API not reviewed. | [S1](#source-s1), [S11](#source-s11) |
| [F05](../features/f05.md) | partial | Character encodings/text representations; regex/binary libraries unreviewed. | [S10](#source-s10) |
| [F06](../features/f06.md) | partial | Integer/rational/floating arithmetic; decimal/vector APIs unreviewed. | [S9](#source-s9) |
| [F07](../features/f07.md) | partial | Meta-predicates and dynamically called goals; closure-library syntax unreviewed. | [S7](#source-s7) |
| [F08](../features/f08.md) | language | Backtracking enumerates answers and can suspend tabled goals. | [S1](#source-s1), [S4](#source-s4) |
| [F09](../features/f09.md) | partial | Core predicate arity; optional XPCE adds named typed method arguments and slot defaults, not universal Prolog named calls. | [S5](#source-s5), [S18](#source-s18) |
| [F10](../features/f10.md) | partial | Predicate modules plus optional XPCE classes/instance slots with declared access; no universal object encapsulation across all Prologs. | [S7](#source-s7), [S18](#source-s18) |
| [F11](../features/f11.md) | library | Optional XPCE defines get/send methods, accessors and dynamic method lookup. | [S17](#source-s17), [S18](#source-s18) |
| [F12](../features/f12.md) | partial | XPCE inherited method interfaces and typed slots; not static trait/generic constraints in core Prolog. | [S18](#source-s18) |
| [F13](../features/f13.md) | partial | Dynamic predicates/modules, native plugins and optional XPCE runtime dispatch; lifecycle remains implementation-specific. | [S7](#source-s7), [S8](#source-s8), [S17](#source-s17) |
| [F14](../features/f14.md) | library | XPCE superclass inheritance, class templates and delegated variables; not ISO Prolog syntax. | [S18](#source-s18) |
| [F15](../features/f15.md) | partial | Term-general predicates operate across inputs; not static parametric type inference. | [S1](#source-s1) |
| [F16](../features/f16.md) | partial | Runtime term distinctions; structural static narrowing not established. | [S5](#source-s5), [S11](#source-s11) |
| [F17](../features/f17.md) | unknown | No inspected static type-level relationship mechanism. | unverified |
| [F18](../features/f18.md) | language | Module predicate/operator interfaces and meta-predicate context. | [S7](#source-s7) |
| [F19](../features/f19.md) | partial | Thread-local stacks isolate terms; shared global data still needs coordination. | [S6](#source-s6) |
| [F20](../features/f20.md) | language | setup_call_cleanup handles success, failure, cuts and exceptions. | [S4](#source-s4) |
| [F21](../features/f21.md) | language | SWI manages term stacks and cyclic terms; atoms/clauses have distinct collection rules and cycle support is predicate-specific. | [S12](#source-s12), [S13](#source-s13) |
| [F22](../features/f22.md) | partial | C FFI supports nondeterministic queries; foreign code obeys runtime handle rules. | [S5](#source-s5) |
| [F23](../features/f23.md) | language | Logical failure differs from thrown exceptions. | [S4](#source-s4) |
| [F24](../features/f24.md) | partial | Library sandbox whitelists analyzable calls; trusted declarations, foreign functions and confidentiality still need review. | [S15](#source-s15), [S16](#source-s16), [S19](#source-s19) |
| [F25](../features/f25.md) | partial | Native worker threads/interrupts; structured-task guarantees unreviewed. | [S6](#source-s6), [S4](#source-s4) |
| [F26](../features/f26.md) | partial | Message queues and synchronization; shared globals are not automatically race-free. | [S6](#source-s6) |
| [F27](../features/f27.md) | partial | Incremental answer consistency is local recovery, not distributed supervision. | [S2](#source-s2) |
| [F28](../features/f28.md) | language | term_expansion transforms load-time code/directives with source-location support; hook interactions are documented hazards. | [S14](#source-s14) |
| [F29](../features/f29.md) | language | Module/meta-predicate reflection and optional XPCE metaclasses can dynamically alter behavior. | [S7](#source-s7), [S18](#source-s18) |
| [F30](../features/f30.md) | partial | Files and foreign host integration; full network/database/crypto packages unreviewed. | [S4](#source-s4), [S5](#source-s5) |
| [F31](../features/f31.md) | tooling | Packs provide libraries, native plugins and apps. | [S8](#source-s8) |
| [F32](../features/f32.md) | partial | Interactive queries and debug tripwires; test/editor stack not deeply reviewed. | [S3](#source-s3), [S7](#source-s7) |
| [F33](../features/f33.md) | partial | Embeddable native logical engine; browser target not qualified in this pass. | [S5](#source-s5) |
| [F34](../features/f34.md) | partial | Explicit unknown answers and dependency provenance can constrain agent decisions; not an automatic trust boundary. | [S2](#source-s2), [S3](#source-s3) |

## Source S1

[Tabled execution](https://www.swi-prolog.org/pldoc/man?section=tabling)

Inspected: SLD versus SLG, memoized answers, recursion and memory/update tradeoffs.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Incremental tabling](https://www.swi-prolog.org/pldoc/man?section=tabling-incremental)

Inspected: Dependency graph invalidation, on-demand bottom-up re-evaluation and unchanged-answer cutoff.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Tabling restraints](https://www.swi-prolog.org/pldoc/man?section=tabling-restraints)

Inspected: Tripwires versus hard errors, bounded rationality and undefined answers.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Resource cleanup](https://www.swi-prolog.org/pldoc/man?predicate=setup_call_cleanup/3)

Inspected: Exactly-once cleanup after goal completion/cut/failure/exception and protected acquisition.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Foreign interface](https://www.swi-prolog.org/pldoc/man?section=foreign)

Inspected: C embedding, nondeterministic predicates and nested queries.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S6

[Threads](https://www.swi-prolog.org/pldoc/man?section=threads)

Inspected: Native threads, private stacks/shared global data and message/synchronization facilities.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S7

[Modules](https://www.swi-prolog.org/pldoc/man?section=modules)

Inspected: Public predicate/operator interfaces, meta-predicates and dialect compatibility.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S8

[Packs](https://www.swi-prolog.org/pldoc/man?section=packs)

Inspected: Pack structure, native plugins, applications and search-path resolution.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S9

[Arithmetic](https://www.swi-prolog.org/pldoc/man?section=arith)

Inspected: Numeric evaluation and integer/rational/float facilities.

Limits: No numeric performance trial.

## Source S10

[Character representation](https://www.swi-prolog.org/pldoc/man?section=chars)

Inspected: Text representation/encoding overview.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S11

[Lists](https://www.swi-prolog.org/pldoc/man?section=ext-lists)

Inspected: SWI list representation and incompatibilities with treating lists as ordinary compounds.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S12

[Rational trees](https://www.swi-prolog.org/pldoc/man?section=cyclic)

Inspected: Cycle-safe predicate list; assert and arithmetic rejection of cyclic terms.

Limits: Primary documentation read; no Prolog/XPCE execution.

## Source S13

[Garbage collection](https://www.swi-prolog.org/pldoc/man?section=gc)

Inspected: Global/trail stacks, atom/blob/clause collection; erased generations and active-thread clause references.

Limits: Primary documentation read; no Prolog/XPCE execution.

## Source S14

[Term expansion](https://www.swi-prolog.org/pldoc/man?predicate=term_expansion%2F2)

Inspected: Replacement terms/directives, module-user-system pipeline, source locations and explicitly documented global-hook/composition problems.

Limits: Primary documentation read; no Prolog/XPCE execution.

## Source S15

[Pengine application authority](https://www.swi-prolog.org/pengines/AppLogic.html)

Inspected: Whitelisted calls, untrackable meta-call rejection, foreign-code trust and manually reviewed safe declarations.

Limits: Primary documentation read; no Prolog/XPCE execution.

## Source S16

[Sandbox RDF confidentiality boundary](https://www.swi-prolog.org/pldoc/doc/_SWI_/library/ext/semweb/semweb/rdf_sandbox.pl?public_only=false)

Inspected: Side-effect-free RDF reads can still leak hidden data; scoped graph wrappers and load-order declaration binding.

Limits: Primary documentation read; no Prolog/XPCE execution.

## Source S17

[XPCE user classes](https://www.swi-prolog.org/packages/xpce/UserGuide/udc.html)

Inspected: User-defined classes share native classes' storage and dynamic message-resolution mechanism.

Limits: Primary documentation read; no Prolog/XPCE execution.

## Source S18

[XPCE class declaration semantics](https://www.swi-prolog.org/packages/xpce/UserGuide/sec-7.1.html)

Inspected: Superclass/metaclass, instance-slot access, named typed methods, delegation and class templates.

Limits: Primary documentation read; no Prolog/XPCE execution.

## Source S19

[Sandbox expansion boundary](https://www.swi-prolog.org/pldoc/doc_for?object=prolog%3Asandbox_allowed_expansion%2F1)

Inspected: Compiler callback safety hook; externally defined expansion rules assumed trustworthy.

Limits: Primary documentation read; no Prolog/XPCE execution.
