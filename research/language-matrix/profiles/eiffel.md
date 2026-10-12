# Eiffel research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/eiffel.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: EiffelStudio 25.12-tagged rolling tutorials; contract semantics distinguished from optional runtime checking; 2026-10-12 check: EiffelStudio 25.12 still the latest stable release; ECMA-367 2nd edition (2006) still current; no record corrections.

[Source record](../records/eiffel.json)

## Design

Eiffel organizes reuse around class contracts, genericity and inheritance. Queries should preserve observational meaning, while commands change state; contracts remain stable when representation changes [S1](#source-s1), [S3](#source-s3). Attached types are backed by initialization and flow rules, not merely nullability annotations. Migration settings deliberately weaken enforcement [S9](#source-s9), [S10](#source-s10).

## Implementation

EiffelStudio trades incremental turnaround against optimization using melt/freeze/finalize modes and C output [S6](#source-s6). This separates developer-loop latency from release performance rather than selecting a single compilation mode for both. SCOOP's later implementation logs per-client queues instead of waiting to acquire region locks; synchronous calls remain waiting points [S14](#source-s14). CECIL uses GC-updated indirections, and allocation from C does not run the Eiffel creation procedure [S16](#source-s16).

## Strengths

Contract views expose obligations independently of bodies. Deferred classes and generic constraints make common behavior explicit; agents provide first-class routine adapters without abandoning the object model [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S7](#source-s7).

## Tradeoffs

Contract evaluation can be disabled, and queries used inside assertions must behave appropriately. Multiple inheritance introduces resolution choices. SCOOP abstracts synchronization but safety and progress remain different obligations [S1](#source-s1), [S2](#source-s2), [S5](#source-s5). Lock passing means apparent asynchronous commands can block; aliases affect this reasoning [S15](#source-s15). Full void safety depends on configuration [S10](#source-s10). IRON package-name selection depends on repository order, and native setup executes code [S17](#source-s17).

## Worked boundary

A transmission may succeed remotely and then signal a local failure. Rescue/retry preserves its local attempt counter but cannot undo the remote action; retrying requires idempotency or reconciliation. Inheritance's OR-precondition rule also demands testing every accepted caller state [S4](#source-s4), [S1](#source-s1). Additional falsifier: retain a raw Eiffel address across a callback that allocates; the address may become stale unless protected and reacquired. A C-created object also needs its creation routine before relying on class invariants [S16](#source-s16).

## Alternatives

Compare contract-bearing interfaces plus composition against inheritance; compare typed Result recovery against rescue/retry, and actor ownership against SCOOP before considering a concurrency mechanism [S2](#source-s2), [S4](#source-s4), [S5](#source-s5).

## ANVL implications

B4/F12-F14 and B6/F23-F24: keep behavioral-subtyping tests and explicit recovery postconditions. B8/F32: measure incremental versus clean builds; do not copy all Eiffel surface syntax [S1](#source-s1), [S6](#source-s6). B5/F19-F26 needs separate safety/order/progress tests; B7/F22 requires root-lifetime and construction-boundary probes; B9/F31 must record repository identity and setup authority [S14](#source-s14), [S16](#source-s16), [S17](#source-s17).

## Experiment

Freeze a bounded storage-service contract. Inject failures before/after external commit and subclass implementations with weakened/strengthened conditions. Independent transaction IDs and state logs judge duplicate effects and invariant preservation. Measure diagnostics, edit-build latency and repair attempts across composition and inheritance candidates [S1](#source-s1), [S4](#source-s4). Extend with alias-dependent synchronous calls and C callbacks retaining roots across collection; independent event logs and a root-count oracle discriminate mechanisms. These are proposed trials, not measurements [S15](#source-s15), [S16](#source-s16).

## AI native considerations

Expose contract summaries to agents while retaining independent input validation and frozen assertions. An agent passing a disabled assertion run is not evidence of correctness [S1](#source-s1). Machine-readable assurance must include enabled checking mode, not just the presence of annotations; package resolution and native hooks remain authority boundaries [S10](#source-s10), [S17](#source-s17).

## Open questions

Bounded documentary review covers class/type/contracts, incremental compilation, GC boundary, detailed SCOOP, CECIL and packaging. Current GC pause distributions, scheduler fairness/cancellation, complete library APIs and package signing remain future implementation/qualification questions; no compiler or performance run was made [S11](#source-s11), [S14](#source-s14), [S16](#source-s16), [S17](#source-s17).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Typed commands/queries, assignment and conditions. | [S1](#source-s1), [S4](#source-s4) |
| [F02](../features/f02.md) | partial | Iteration via collection agents; full control syntax not reviewed. | [S7](#source-s7) |
| [F03](../features/f03.md) | partial | Classes and tuples; sum/exhaustive-match family unreviewed. | [S8](#source-s8) |
| [F04](../features/f04.md) | partial | Generic lists and arrays; full collection library not audited. | [S3](#source-s3), [S8](#source-s8) |
| [F05](../features/f05.md) | partial | STRING_8 and .NET string conversion; Unicode/regex rules unreviewed. | [S8](#source-s8) |
| [F06](../features/f06.md) | partial | INTEGER/REAL and numeric operations; precision family unreviewed. | [S1](#source-s1), [S4](#source-s4) |
| [F07](../features/f07.md) | language | Agents wrap routines with open/closed operands. | [S7](#source-s7) |
| [F08](../features/f08.md) | partial | Library iteration callbacks; lazy generator protocol unreviewed. | [S7](#source-s7) |
| [F09](../features/f09.md) | partial | Tuple argument bundles and partial agents; named/default calls unreviewed. | [S7](#source-s7), [S8](#source-s8) |
| [F10](../features/f10.md) | language | Classes with creation and exported contracts. | [S1](#source-s1), [S2](#source-s2) |
| [F11](../features/f11.md) | language | Queries/commands and dynamic feature binding. | [S1](#source-s1), [S2](#source-s2) |
| [F12](../features/f12.md) | language | Deferred classes and constrained generics. | [S2](#source-s2), [S3](#source-s3) |
| [F13](../features/f13.md) | language | Polymorphic attachment and dynamic binding. | [S2](#source-s2) |
| [F14](../features/f14.md) | language | Multiple inheritance, renaming, redefinition and selection. | [S2](#source-s2) |
| [F15](../features/f15.md) | language | Generic classes with conformance constraints. | [S3](#source-s3) |
| [F16](../features/f16.md) | partial | Attached/detachable types, flow attachment and object tests; Complete mode is required for full void-safety checks. | [S9](#source-s9), [S10](#source-s10) |
| [F17](../features/f17.md) | partial | Anchored like Current types; dependent/GADT facilities unreviewed. | [S2](#source-s2) |
| [F18](../features/f18.md) | partial | Classes/clusters and export control; package namespace details unreviewed. | [S2](#source-s2), [S6](#source-s6) |
| [F19](../features/f19.md) | partial | SCOOP controlled references restrict concurrent region access; not affine ownership or a general borrow checker. | [S12](#source-s12), [S14](#source-s14) |
| [F20](../features/f20.md) | partial | Rescue can clean up before failure/retry; no automatic rollback. | [S4](#source-s4) |
| [F21](../features/f21.md) | language | Automatic moving GC manages shared object graphs; historical tracing/compaction design is not a current pause-time guarantee. | [S11](#source-s11), [S16](#source-s16) |
| [F22](../features/f22.md) | partial | CECIL rooting/indirection and explicit release support C interop; raw pointers remain unsafe and layout/atomics/freestanding are not all covered. | [S16](#source-s16) |
| [F23](../features/f23.md) | language | Exception propagation and rescue/retry. | [S4](#source-s4) |
| [F24](../features/f24.md) | language | Pre/postconditions and class invariants; checking configuration matters. | [S1](#source-s1) |
| [F25](../features/f25.md) | partial | Separate commands can be asynchronous; queries and lock-passing can block. No universal structured cancellation claim. | [S13](#source-s13), [S15](#source-s15) |
| [F26](../features/f26.md) | partial | Region queues preserve pairwise order and controlled exclusive access; global order and progress are separate obligations. | [S12](#source-s12), [S14](#source-s14) |
| [F27](../features/f27.md) | partial | Local routine retry only; distributed supervision not established. | [S4](#source-s4) |
| [F28](../features/f28.md) | partial | Whole-system compilation/optimization; user macro facilities unreviewed. | [S6](#source-s6) |
| [F29](../features/f29.md) | partial | Agents and CECIL runtime type/attribute lookup; not a general safe metaprogramming guarantee. | [S7](#source-s7), [S16](#source-s16) |
| [F30](../features/f30.md) | partial | GUI callbacks and external integration; complete system libraries unreviewed. | [S7](#source-s7), [S8](#source-s8) |
| [F31](../features/f31.md) | tooling | IRON installation/publication and ECF library URIs; repository ordering and executable setup need explicit provenance. | [S17](#source-s17) |
| [F32](../features/f32.md) | tooling | Incremental compiler and contract-oriented views. | [S6](#source-s6), [S1](#source-s1) |
| [F33](../features/f33.md) | tooling | Native C output and host-language integration. | [S6](#source-s6), [S8](#source-s8) |
| [F34](../features/f34.md) | partial | Contracts offer machine-checkable boundaries but do not establish AI-generated code intent. | [S1](#source-s1) |

## Source S1

[Design by Contract and Assertions](https://www.eiffel.org/doc/solutions/Design_by_Contract_and_Assertions)

Inspected: Contract views, invariant observation points, runtime settings, inherited preconditions OR/postconditions AND.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S2

[Inheritance](https://www.eiffel.org/doc/solutions/Inheritance)

Inspected: Deferred/effective classes, rename/redefine/select, conformance and dynamic binding.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S3

[Genericity](https://www.eiffel.org/doc/solutions/Genericity)

Inspected: Generic LIST and constrained COMPARABLE arguments.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S4

[Exceptions](https://www.eiffel.org/doc/eiffel/I2E-_Exceptions)

Inspected: Rescue, retry, propagation and retained failure-counter example.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S5

[SCOOP](https://www.eiffel.org/doc/solutions/Concurrent_programming_with_SCOOP)

Inspected: Safety/progress distinction, separate objects and changed concurrent contract semantics.

Limits: Overview supplemented by S12-S15; no scheduler execution.

## Source S6

[Compilation design](https://www.eiffel.org/doc/eiffelstudio/How_EiffelStudio_Compiles)

Inspected: Automatic dependency discovery, melting/freezing/finalization and C portability.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S7

[Agents](https://www.eiffel.org/doc/eiffel/ET-_Agents)

Inspected: Routine objects, open/closed arguments, callbacks and iteration.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S8

[Other mechanisms](https://www.eiffel.org/doc/eiffel/ET-_Other_Mechanisms)

Inspected: Class/external calls, conversion constraints, tuples and .NET string conversions.

Limits: Primary documentation reviewed; no compiler execution or performance qualification.

## Source S9

[Void-safety rules](https://www.eiffel.org/doc/eiffel/Void-safety-_Background%2C_definition%2C_and_tools)

Inspected: Attached/detachable conformance, CAPs, object-test locals, Result initialization and stable attributes.

Limits: Direct page redirected; substantive indexed primary-page sections read. No compiler conformance run.

## Source S10

[Void-safe project configuration](https://www.eiffel.org/doc/eiffel/Creating_a_new_void-safe_project)

Inspected: No/Conformance/Initialization/Transitional/Complete settings; inherited checking and attached array initialization.

Limits: Primary documentation read; documentary evidence only, no execution.

## Source S11

[ISE GC design, historical](https://archive.eiffel.com/doc/manuals/technology/internal/gc/page.html)

Inspected: Sections 1-7: moving objects, generation scavenging, mark/sweep, compaction, C roots and MEMORY controls.

Limits: 1991-1997 informal implementation account, explicitly noncontractual; not current latency measurements.

## Source S12

[SCOOP regions/processors](https://www.eiffel.org/doc/solutions/Regions_and_Processors)

Inspected: Object-region ownership and sequential processor/message model.

Limits: Primary documentation read; documentary evidence only, no execution.

## Source S13

[SCOOP separate calls](https://www.eiffel.org/doc/solutions/Separate_Calls)

Inspected: Registration versus application; commands versus synchronous queries and wait-by-necessity.

Limits: Primary documentation read; documentary evidence only, no execution.

## Source S14

[SCOOP exclusive access](https://www.eiffel.org/doc/solutions/Exclusive_Access)

Inspected: Per-region order, controlled targets, atomic multiple-region access and queue implementation since 15.01.

Limits: Primary documentation read; documentary evidence only, no execution.

## Source S15

[SCOOP asynchronous-call exceptions](https://www.eiffel.org/doc/solutions/Asynchronous_Calls)

Inspected: Same-region/passive/lock-passing/callback cases become synchronous; aliasing can obscure blocking.

Limits: Primary documentation read; documentary evidence only, no execution.

## Source S16

[CECIL interface overview](https://www.eiffel.org/doc/solutions/CECIL_interface_overview)

Inspected: EIF_OBJECT versus raw references; protect/adopt/access/wean; eif_create omits creation procedure; attribute and callback access.

Limits: 25.12-tagged page contains historical compatibility text; call-in contract reviewed, not every current native ABI.

## Source S17

[IRON packages](https://www.eiffel.org/doc/solutions/IRON-_Eiffel_package_repository)

Inspected: ECF URI mapping, install/share, first-repository name resolution, package.iron and native post-install compilation.

Limits: Documentation contains older version examples; no repository availability or signing audit.
