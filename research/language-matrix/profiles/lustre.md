# Lustre research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/lustre.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Lustre V4 tutorial (2002/revised 2007), V6 reference v6.112.1 (2025 cover), and Vélus selected verified subset; not interchangeable implementations. 2026-10-12 check: V6 manual cover still v6.112.1 (01-10-25); dialect scopes unchanged (Scade not reviewed); no record corrections.

[Source record](../records/lustre.json)

## Design

Model reactive systems as clocked stream equations, separating logical tick behavior from physical scheduling [S1](#source-s1), [S2](#source-s2).

## Implementation

Vélus lowers through explicitly modeled intermediate languages to Clight and CompCert; proofs preserve input/output traces under each pass's assumptions [S3](#source-s3), [S5](#source-s5).

## Strengths

Explicit initialization, clocks and state history provide independent transition oracles; static structure supports analyzable resource use [S1](#source-s1), [S5](#source-s5).

## Tradeoffs

Logical synchrony assumes the environment can meet deadlines. Dynamic topology, arbitrary services and general heap structures belong elsewhere; verified lowering still has a bounded trusted interface [S2](#source-s2), [S3](#source-s3), [S5](#source-s5).

## Worked boundary

Worked case: an absent subclock event is not false data; initialization applies at the first active tick of that stream. A proof of the step function does not certify an unverified simulation wrapper, hardware deadline or sensor specification [S1](#source-s1), [S4](#source-s4), [S5](#source-s5).

## Alternatives

Compare explicit state transitions, event reducers and clocked dataflow. A small internal reactive profile may capture the benefit without turning ANVL into a synchronous-only language [S6](#source-s6).

## ANVL implications

F24/F26/F27/F33 route B5/B6/B7/B10; reuse recovery/transition and historical-dataflow owners. Do not advertise reset as distributed self-stabilization [S6](#source-s6).

## Experiment

Proposed B5/B10: first tick, delayed activation, reset priority, missing events and causality cycles; compare independent traces with generated code. Include a faulty wrapper to test proof-boundary reporting [S6](#source-s6).

## AI native considerations

B8/P02 can expose state/clock summaries and reject stale transition assumptions. Formal translation evidence helps constrain an agent, but cannot choose the correct application specification [S3](#source-s3), [S5](#source-s5).

## Open questions

No proof checker or compiler ran in this pass. Exact target timing, industrial-tool coverage, package ecosystem and AI outcomes remain outside this bounded documentary review [S4](#source-s4), [S5](#source-s5).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Equations, arithmetic and conditional expressions. | [S1](#source-s1), [S2](#source-s2) |
| [F02](../features/f02.md) | partial | Stream recurrence/array iteration, not imperative early exits. | [S1](#source-s1), [S2](#source-s2) |
| [F03](../features/f03.md) | partial | Tuples/records/enumerations; ADT breadth differs. | [S2](#source-s2) |
| [F04](../features/f04.md) | partial | Static arrays, not dynamic map/heap collections. | [S2](#source-s2) |
| [F05](../features/f05.md) | unknown | General Unicode/text ecosystem not established. | unverified |
| [F06](../features/f06.md) | partial | Boolean/integer/real types; machine precision implementation-dependent. | [S1](#source-s1), [S2](#source-s2) |
| [F07](../features/f07.md) | partial | Static higher-order node parameters/iterators. | [S2](#source-s2) |
| [F08](../features/f08.md) | partial | Streams/iterators, not demand-driven generators. | [S2](#source-s2) |
| [F09](../features/f09.md) | partial | Node inputs/static parameters; optional calls unreviewed. | [S2](#source-s2) |
| [F10](../features/f10.md) | partial | Nodes and packages encapsulate state. | [S2](#source-s2) |
| [F11](../features/f11.md) | absent | No object-method/property model in reference grammar. | [S2](#source-s2) |
| [F12](../features/f12.md) | partial | Parameterized models, not class interfaces. | [S2](#source-s2) |
| [F13](../features/f13.md) | absent | Static node topology, not runtime plugin dispatch. | [S2](#source-s2) |
| [F14](../features/f14.md) | absent | No class hierarchy in reference grammar. | [S2](#source-s2) |
| [F15](../features/f15.md) | partial | Parameterized models/static size specialization. | [S2](#source-s2) |
| [F16](../features/f16.md) | partial | Clocked absence, not nullable pointer semantics. | [S1](#source-s1), [S2](#source-s2) |
| [F17](../features/f17.md) | partial | Clock/type checking and static sizes; dependent types unestablished. | [S2](#source-s2) |
| [F18](../features/f18.md) | language | Packages/models and imports. | [S2](#source-s2) |
| [F19](../features/f19.md) | not_applicable | Stream equations do not expose mutable pointer aliases. | [S1](#source-s1) |
| [F20](../features/f20.md) | not_applicable | Static node state; host resource cleanup separate. | [S3](#source-s3) |
| [F21](../features/f21.md) | not_applicable | No general cyclic heap in selected synchronous model. | [S5](#source-s5) |
| [F22](../features/f22.md) | partial | Generated host code; low-level operations external. | [S3](#source-s3), [S5](#source-s5) |
| [F23](../features/f23.md) | partial | Assertions/invalid-program rejection, not general exceptions. | [S1](#source-s1), [S2](#source-s2) |
| [F24](../features/f24.md) | partial | Clock/causality constraints and external verification. | [S2](#source-s2), [S5](#source-s5) |
| [F25](../features/f25.md) | not_applicable | Synchronous ticks, not asynchronous task/cancel model. | [S1](#source-s1) |
| [F26](../features/f26.md) | partial | Logical concurrency, not OS threads/actors. | [S1](#source-s1) |
| [F27](../features/f27.md) | partial | Node reset/history, not durable distributed recovery. | [S4](#source-s4) |
| [F28](../features/f28.md) | partial | Static instantiation/iteration; macros unestablished. | [S2](#source-s2) |
| [F29](../features/f29.md) | absent | Runtime reflection absent from reference grammar. | [S2](#source-s2) |
| [F30](../features/f30.md) | not_applicable | Application I/O supplied by environment/host wrapper. | [S3](#source-s3), [S4](#source-s4) |
| [F31](../features/f31.md) | partial | Language packages; ecosystem resolution unreviewed. | [S2](#source-s2) |
| [F32](../features/f32.md) | tooling | Compiler, simulator and proof-oriented pipeline. | [S3](#source-s3), [S4](#source-s4) |
| [F33](../features/f33.md) | partial | Imperative/Clight/native lowering for supported subset. | [S3](#source-s3), [S5](#source-s5) |
| [F34](../features/f34.md) | unknown | Checked agent repair workflow not established. | unverified |

## Source S1

[Lustre V4 tutorial](https://www-verimag.imag.fr/DIST-TOOLS/SYNCHRONE/lustre-v4/distrib/lustre_tutorial.pdf)

Inspected: Synchronous streams, pre/initialization, clocks, nodes and static structures.

Limits: Historical V4; not all V6 or industrial variants.

## Source S2

[Lustre V6 reference](https://www-verimag.imag.fr/DIST-TOOLS/SYNCHRONE/lustre-v6/doc/lv6-ref-man.pdf)

Inspected: Data types, expressions, clocks, iterators, packages and parameterized models.

Limits: V6 reference not Vélus feature-completeness evidence.

## Source S3

[Vélus compiler structure](https://velus.inria.fr/compiler.html)

Inspected: Intermediate languages, trace-preserving transformations and Clight/CompCert boundary.

Limits: Proofs apply to specified models/passes.

## Source S4

[Vélus repository](https://github.com/INRIA/velus)

Inspected: Supported pipeline, build context and simulation/verified wrapper distinctions.

Limits: No local build or proof checking.

## Source S5

[Verified Lustre compiler paper](https://www.di.ens.fr/~pouzet/bib/pldi2017.pdf)

Inspected: 2017 stream semantics, normalization/scheduling, imperative translation and proof boundary.

Limits: Historical selected subset, not proof of every current language/tool.

## Source S6

[Inherited Lustre review](../../languages/lustre.md)

Inspected: 2026-09-29 clock/reset and transition-system comparisons.

Limits: Local host witnesses were not a Lustre execution.
