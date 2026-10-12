# Datalog/Souffle research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/datalog-souffle.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Souffle rolling documentation generated July 2026; dedicated Types page takes precedence over older tutorial limitations. 2026-10-12 check: latest GitHub release Souffle 2.5; Types/Components/Aggregates/Relations/Functors/Subsumption sources re-read on GitHub; no record corrections.

[Source record](../records/datalog-souffle.json)

## Design

Souffle is a static-analysis-oriented Datalog extension, not simply Prolog with a different parser. It trades goal search for relational evaluation, typed schemas and compile-time components [S1](#source-s1), [S2](#source-s2), [S4](#source-s4).

## Implementation

Typed relation representations and generated C++ support large analyses. Symbols/records are managed tables; foreign functors introduce a host-code trust boundary [S6](#source-s6), [S7](#source-s7), [S8](#source-s8).

## Strengths

Declarative reachability/dataflow logic can be concise and independently compared to a work-list oracle. Provenance reconstructs a minimum-height positive derivation when requested [S1](#source-s1), [S5](#source-s5).

## Tradeoffs

Arithmetic extensions remove finite-domain termination guarantees. Materializing relations consumes memory; casts leave correctness to callers. Component overrides can alter analysis meaning without proving refinement [S1](#source-s1), [S2](#source-s2), [S4](#source-s4).

## Worked boundary

An empty minimum yields no result, so replacing it with zero silently changes semantics. A proof tree explains a derived fact; absence explanations require a chosen rule and bindings and do not constitute a universal proof of nonexistence [S3](#source-s3), [S5](#source-s5).

## Alternatives

Compare Souffle with SWI incremental tabling, differential dataflow and a hand-written work-list. The choice depends on full recomputation versus interactive edit workload, not syntax density [S1](#source-s1).

## ANVL implications

B8/F34 and B10: retain declarative-analysis/provenance candidate with finite-domain and fact-version gates. Do not add native functors until their authority and determinism contract is explicit [S5](#source-s5), [S7](#source-s7).

## Experiment

For the existing bounded graph corpus, independently enumerate reachable pairs and validate every returned derivation edge. Add empty aggregates, duplicate facts, negative cycles and changed inputs. Compare peak relation storage and edit-to-answer latency; prior host 4096-graph trial is inherited and not a Souffle run [S1](#source-s1), [S3](#source-s3), [S5](#source-s5).

## AI native considerations

Structured schemas and provenance help agents explain changes, but a generated rule may still encode the wrong policy. Freeze facts/rules and validate witnesses independently; treat host extensions as executable dependencies [S2](#source-s2), [S5](#source-s5), [S7](#source-s7).

## Open questions

Runtime behavior for interactive deletion, current package supply-chain policy and callback thread safety need pinned trials. Broad documentary review is sufficient for candidate placement, not adoption or performance claims.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | partial | Rules, grounded arithmetic and constraints; not imperative bindings. | [S1](#source-s1) |
| [F02](../features/f02.md) | partial | Recursive fixed-point rules and range generation; no ordered break semantics. | [S1](#source-s1), [S3](#source-s3) |
| [F03](../features/f03.md) | partial | Records/ADTs and destructuring; exhaustiveness not a general match obligation. | [S2](#source-s2) |
| [F04](../features/f04.md) | partial | Set-valued relations and recursive records, not general mutable collections. | [S2](#source-s2), [S8](#source-s8) |
| [F05](../features/f05.md) | partial | Symbols/string functors and relation IO; full Unicode/regex contract unreviewed. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | Numeric relation types/arithmetic; arbitrary-precision/vector family unreviewed. | [S2](#source-s2) |
| [F07](../features/f07.md) | absent | Rule/component model has no first-class closures; host functors are separate. | [S4](#source-s4), [S7](#source-s7) |
| [F08](../features/f08.md) | partial | Ranges and relational comprehensions; no general lazy iterator protocol. | [S3](#source-s3) |
| [F09](../features/f09.md) | partial | Range optional step; normal relations have fixed declared attributes. | [S3](#source-s3), [S8](#source-s8) |
| [F10](../features/f10.md) | partial | Components organize analysis definitions, not runtime class objects. | [S4](#source-s4) |
| [F11](../features/f11.md) | absent | Component members are relations/types, not virtual object methods. | [S4](#source-s4) |
| [F12](../features/f12.md) | partial | Component parameters permit reuse; no trait law checking established. | [S4](#source-s4) |
| [F13](../features/f13.md) | partial | Host functors extend execution; components expand before evaluation. | [S4](#source-s4), [S7](#source-s7) |
| [F14](../features/f14.md) | partial | Multiple component inheritance and rule overrides, not OO subtype dispatch. | [S4](#source-s4) |
| [F15](../features/f15.md) | partial | Component type parameters; full higher-kinded inference not established. | [S4](#source-s4) |
| [F16](../features/f16.md) | partial | Subset/union types with restrictions on records and casts. | [S2](#source-s2) |
| [F17](../features/f17.md) | absent | Inspected relation type grammar has no dependent or GADT proof indices. | [S2](#source-s2) |
| [F18](../features/f18.md) | language | Components scope relations/types and instantiations. | [S4](#source-s4) |
| [F19](../features/f19.md) | not_applicable | Relational core does not expose mutable aliases/borrows; host callbacks outside this boundary. | [S7](#source-s7), [S8](#source-s8) |
| [F20](../features/f20.md) | not_applicable | User resource lifetimes are host/IO concerns, not rule-scope destructors. | [S6](#source-s6), [S7](#source-s7) |
| [F21](../features/f21.md) | partial | Runtime-managed relation/record tables; cyclic heap object model is not the language model. | [S2](#source-s2), [S8](#source-s8) |
| [F22](../features/f22.md) | partial | C++ embedding and native functors; no freestanding language guarantee. | [S6](#source-s6), [S7](#source-s7) |
| [F23](../features/f23.md) | partial | Rule absence and compile errors; empty minimum produces no answer, not zero. | [S3](#source-s3) |
| [F24](../features/f24.md) | partial | Typed declarative constraints; arbitrary specification proofs or capability security not established. | [S2](#source-s2), [S7](#source-s7) |
| [F25](../features/f25.md) | not_applicable | Evaluation parallelism is engine-controlled, not user async tasks. | [S1](#source-s1) |
| [F26](../features/f26.md) | partial | Multicore relation engine; callback synchronization requires separate review. | [S1](#source-s1), [S7](#source-s7) |
| [F27](../features/f27.md) | unknown | No inspected distributed restart/incremental deletion guarantee. | unverified |
| [F28](../features/f28.md) | partial | C preprocessing and component expansion. | [S1](#source-s1), [S4](#source-s4) |
| [F29](../features/f29.md) | partial | Host relation introspection and provenance, not unrestricted source reflection. | [S5](#source-s5), [S6](#source-s6) |
| [F30](../features/f30.md) | partial | File/compressed/SQLite relation IO; arbitrary host integrations via callbacks. | [S1](#source-s1), [S7](#source-s7) |
| [F31](../features/f31.md) | partial | Reusable components/includes; package registry/resolution unreviewed. | [S1](#source-s1), [S4](#source-s4) |
| [F32](../features/f32.md) | tooling | Profiler and interactive provenance. | [S1](#source-s1), [S5](#source-s5) |
| [F33](../features/f33.md) | tooling | Interpreter or generated C++ executable/embedding. | [S1](#source-s1), [S6](#source-s6) |
| [F34](../features/f34.md) | partial | Machine-readable proof provenance can explain analysis results; source assumptions must remain visible. | [S5](#source-s5) |

## Source S1

[Tutorial](https://souffle-lang.github.io/tutorial)

Inspected: Relational semantics, arithmetic nontermination, IO, compilation and profiling; older type limitations not carried forward.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Types](https://souffle-lang.github.io/types)

Inspected: Primitive/subset/union types, records/ADTs, record IO and unchecked casts.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Aggregates](https://souffle-lang.github.io/aggregates)

Inspected: Empty min/max, witness scoping, nonnested aggregates and generative ranges.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Components](https://souffle-lang.github.io/components)

Inspected: Compile-time expansion, parameters, inheritance and relation overrides.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[Provenance](https://souffle-lang.github.io/provenance)

Inspected: Minimal-height positive proof trees, lazy reconstruction and guided negative explanations.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S6

[C++ interface](https://souffle-lang.github.io/interface)

Inspected: Embedding generated analyses and relation access.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S7

[User-defined functors](https://souffle-lang.github.io/functors)

Inspected: Host callbacks, stateful/stateless distinction and symbol/record interface.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S8

[Relations](https://souffle-lang.github.io/relations)

Inspected: Typed relations and representation qualifiers.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.
