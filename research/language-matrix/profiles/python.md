# Python research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/python.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: CPython/Python 3.14 documentation displayed 3.14.8; implementation-specific behavior is separated from the language and optional checker contracts. 2026-10-12 check: Python 3.15.0 was released 2026-10-09 and docs.python.org/3/ now displays 3.15.0 [S11]; claims stay scoped to the 3.14 documentation unless a 3.15 change is noted (built-in frozendict PEP 814, sentinel PEP 661, explicit lazy imports PEP 810, UTF-8 default PEP 686, comprehension unpacking PEP 798, TypedDict extra items PEP 728) [S12]. F04/F05/F18 notes extended; F12 corrected from tooling to library (abc) [S13]; priority detail questions filled; no interpreter executed.

[Source record](../records/python.json)

## Design

Python uses a small set of dynamic object protocols to make containers, iteration, callables and resource scopes composable. Optional typing is an additional analysis layer, not a replacement runtime [S1](#source-s1), [S2](#source-s2), [S3](#source-s3). [S1](#source-s1), [S2](#source-s2), [S3](#source-s3)

## Implementation

The data model explicitly separates CPython reference counting/cycle handling from language guarantees. Free-threaded builds change synchronization and extension assumptions; they are not an automatic proof that application state is race-free. [S1](#source-s1), [S5](#source-s5)

## Strengths

Readable control flow, practical built-ins and reusable context/iterator protocols enable useful programs with modest ceremony. Optional typing can expose API intent incrementally. [S1](#source-s1), [S2](#source-s2), [S3](#source-s3)

## Tradeoffs

Implicit aliasing, dynamic lookup and definition-time defaults hide work/state if readers assume value semantics. Multiple runtimes, builds and type checkers make reproducibility a configuration problem. [S1](#source-s1), [S2](#source-s2), [S5](#source-s5)

## Worked boundary

A mutable default is shared across calls, an immutable tuple can reference a mutable list, and a type annotation accepts no runtime-validation responsibility. Swallowed CancelledError can disrupt TaskGroup behavior [S4](#source-s4). Decimal(float) preserves the binary float's exact value, not the source decimal spelling; arithmetic precision does not retroactively round construction. [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S4](#source-s4), [S10](#source-s10)

## Alternatives

Compare options records plus explicit factories with default arguments; explicit pull/close with generators; nominal checked decoders with annotations-only and generated adapters.

## ANVL implications

B2/B3/B6 transfer useful library protocols without implicit lifetime promises; B4/B7 keep checked external boundaries; B8 measures complete repair tasks and B5 tests compound shared-state operations.

## Experiment

Unrun: repeated default calls, early-stopped stream, cleanup suppression and cancel-during-acquire using independently fixed values/resource histories. Shared state, missing release or invalid accepted input rejects a candidate before token/latency/retention comparisons. Include a wrong-signature object satisfying runtime_checkable and decimal-from-float versus decimal-from-text as independent negative controls.

## AI native considerations

Hypothesis: regular syntax and broad libraries reduce invention, but annotation-only generated adapters are a negative control. Evaluate real change/review outcomes with version-bound docs and no hidden network authority. [S3](#source-s3), [S6](#source-s6)

## Open questions

Pinned extension/free-threaded behavior and target-specific deployment require workload evidence. No durable-supervision framework selected for F27; packaging authority and build inputs are now explicitly scoped, not a sandbox claim.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Dynamic bindings, expression evaluation and functions define ordinary sequential programs. | [S1](#source-s1), [S2](#source-s2) |
| [F02](../features/f02.md) | language | For/while iteration, break/continue and loop-else have defined control-flow behavior; return exits the function. | [S2](#source-s2) |
| [F03](../features/f03.md) | partial | Tuple/class destructuring and match; static exhaustiveness is not a language guarantee. | [S2](#source-s2) |
| [F04](../features/f04.md) | language | Lists, dictionaries, sets and slicing; additional collections in libraries. 3.15 adds a built-in frozendict that keeps insertion order, compares order-insensitively and is hashable only when its contents are. | [S1](#source-s1), [S6](#source-s6), [S12](#source-s12) |
| [F05](../features/f05.md) | partial | str is immutable Unicode code-point text; bytes/bytearray are separate binary sequences. Code points are not grapheme clusters; regex/packing are libraries. From 3.15, text I/O without an explicit encoding defaults to UTF-8. | [S9](#source-s9), [S6](#source-s6), [S12](#source-s12) |
| [F06](../features/f06.md) | partial | Integers have arbitrary precision; float/complex use finite floating arithmetic. Decimal adds explicit precision, rounding and signal/trap policy. | [S9](#source-s9), [S10](#source-s10) |
| [F07](../features/f07.md) | language | Functions are values; closures and callable objects implement higher-order APIs through the call protocol. | [S1](#source-s1), [S2](#source-s2) |
| [F08](../features/f08.md) | language | Generators suspend execution at yield; comprehensions and async iteration support other traversal forms with distinct consumption behavior. | [S1](#source-s1), [S2](#source-s2) |
| [F09](../features/f09.md) | language | Positional-only, keyword-only, default and variadic parameters coexist; default expressions run at definition time rather than each call. | [S2](#source-s2) |
| [F10](../features/f10.md) | language | Classes construct instances and hold attributes; naming conventions and name mangling are not hostile-code security boundaries. | [S1](#source-s1), [S2](#source-s2) |
| [F11](../features/f11.md) | language | Functions bind as methods; descriptor hooks implement property-like access and can execute user code during lookup. | [S1](#source-s1) |
| [F12](../features/f12.md) | library | abc ABCs declare abstract operations enforced at instantiation and allow unchecked virtual-subclass registration; typing.Protocol expresses structural interfaces for static checkers, and runtime_checkable inspects attribute presence, not signatures. (2026-10-12: corrected from tooling.) | [S13](#source-s13), [S3](#source-s3) |
| [F13](../features/f13.md) | language | Attribute lookup selects methods dynamically; heterogeneous collections can contain values following the same call protocol. | [S1](#source-s1) |
| [F14](../features/f14.md) | language | Classes support multiple inheritance and a defined method-resolution order; metaclasses can customize creation. | [S1](#source-s1), [S2](#source-s2) |
| [F15](../features/f15.md) | tooling | Type parameters and TypeVar bounds relate generic arguments for checkers; they do not specialize or validate ordinary runtime values. | [S3](#source-s3) |
| [F16](../features/f16.md) | tooling | Union/Optional and TypedDict describe alternatives and keyed shapes; Required/NotRequired govern expected keys, not runtime decoding. | [S3](#source-s3) |
| [F17](../features/f17.md) | partial | ParamSpec preserves callable parameter relationships and TypeVarTuple expresses variadic type sequences for checkers; not general dependent proof. | [S3](#source-s3) |
| [F18](../features/f18.md) | partial | Module objects/import facilities; environment/package resolution is distinct. 3.15 adds explicit module-scope lazy imports whose failures surface at first use. | [S1](#source-s1), [S6](#source-s6), [S12](#source-s12) |
| [F19](../features/f19.md) | partial | Aliasing/mutability documented; no general static borrow enforcement established. | [S1](#source-s1) |
| [F20](../features/f20.md) | language | With/finally provide explicit scoped cleanup; GC timing is not that contract. | [S1](#source-s1), [S2](#source-s2) |
| [F21](../features/f21.md) | partial | CPython reference counting plus cyclic collection; language permits other collection strategies. | [S1](#source-s1) |
| [F22](../features/f22.md) | partial | Extension/foreign modules exist; general safe layout/freestanding bundle not established. | [S1](#source-s1), [S6](#source-s6) |
| [F23](../features/f23.md) | language | Exceptions and finally/with interaction; cleanup can suppress/replace outcomes. | [S2](#source-s2) |
| [F24](../features/f24.md) | partial | Annotations are not authority/effect enforcement; application validation remains explicit. | [S3](#source-s3) |
| [F25](../features/f25.md) | library | Asyncio structured tasks/cancellation; swallowing cancellation can break composition. | [S4](#source-s4) |
| [F26](../features/f26.md) | partial | Threading and synchronized built-ins depend on build/runtime; compound operations need their own discipline. | [S5](#source-s5) |
| [F27](../features/f27.md) | unknown | Selected sources do not establish this complete capability bundle; retain as an explicit review question, not absence. | unverified |
| [F28](../features/f28.md) | partial | Runtime compilation/evaluation and code objects are available; they are not hygienic compile-time macros. | [S1](#source-s1) |
| [F29](../features/f29.md) | partial | Attribute/code/type introspection supports dynamic adapters; executing descriptors or annotations requires a trust policy. | [S1](#source-s1), [S3](#source-s3) |
| [F30](../features/f30.md) | library | Broad standard-library services with platform/optional-extension constraints. | [S6](#source-s6) |
| [F31](../features/f31.md) | tooling | pyproject specifies build backends; pip supports exact/hash-checked dependency closure. Build isolation separates environments, not installer authority. | [S7](#source-s7), [S8](#source-s8) |
| [F32](../features/f32.md) | partial | Standard testing/debugging/interactive modules; integrated editor/formatter choice remains external. | [S6](#source-s6) |
| [F33](../features/f33.md) | partial | Runtime/extension integration varies by interpreter/build; no general native-AOT promise. | [S1](#source-s1), [S5](#source-s5) |
| [F34](../features/f34.md) | partial | Type-checker/tool feedback is available; annotations alone do not prove safe agent repair. | [S3](#source-s3) |

## Source S1

[Python data model](https://docs.python.org/3.14/reference/datamodel.html)

Inspected: Objects, mutability, numeric/container types, lookup and CPython collection limits.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[Compound statements](https://docs.python.org/3.14/reference/compound_stmts.html)

Inspected: Control flow, functions/default evaluation, classes, with, pattern and async statements.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Typing](https://docs.python.org/3.14/library/typing.html)

Inspected: Protocol structural checks and runtime-checkable attribute-only checks; generic parameters, TypedDict/optional keys, ParamSpec forwarding and TypeVarTuple variadic relations; annotations do not enforce runtime values.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Async tasks](https://docs.python.org/3.14/library/asyncio-task.html)

Inspected: TaskGroup, cancellation, timeout and swallowed-cancellation warning.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Free threading](https://docs.python.org/3.14/howto/free-threading-python.html)

Inspected: Optional free-threaded build, extension compatibility and built-in synchronization limits.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[Standard library](https://docs.python.org/3.14/library/index.html)

Inspected: Collections, codecs, numeric, I/O, test/debug and platform service module catalogue.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[Packaging projects](https://packaging.python.org/en/latest/tutorials/packaging-projects/)

Inspected: pyproject build-system, frontend/backend distinction and isolated build dependencies.

Limits: Selected documentary review, no runtime execution.

## Source S8

[pip secure installs](https://pip.pypa.io/en/stable/topics/secure-installs/)

Inspected: Hash-checking mode and whole-requirement pin/hash closure.

Limits: Selected documentary review, no runtime execution.

## Source S9

[Built-in numeric, text and binary types](https://docs.python.org/3/builtins/stdtypes.html)

Inspected: Unlimited-precision integers, machine float information, immutable Unicode strings and binary-sequence distinctions.

Limits: Python 3.14.8 documentation; selected sections, not all methods or a runtime test.

## Source S10

[Decimal context and conversion](https://docs.python.org/3.14/library/decimal.html)

Inspected: Precision/rounding/signals/traps, exact conversion of binary floats and construction-versus-arithmetic precision.

Limits: Selected documentary review, no runtime execution.

## Source S11

[Python 3.15.0 release](https://www.python.org/downloads/release/python-3150/)

Inspected: Stable release page dated 2026-10-09 with headline features (sentinel, UTF-8 default, lazy imports, frozendict, free-threading packaging and stable ABI work, JIT, TypedDict extra items).

Limits: Fetched 2026-10-12; documentary review only, no interpreter execution. Release summary; details in What is New.

## Source S12

[What is new in Python 3.15](https://docs.python.org/3/whatsnew/3.15.html)

Inspected: Lazy imports (module scope only), comprehension unpacking, UTF-8 default encoding, unary plus in literal patterns, frozendict hashing/equality and dict relationship, sentinel builtin, error-message changes, abi3t stable ABI for free-threaded builds; PEP 728/747/800 named.

Limits: Fetched 2026-10-12; documentary review only, no interpreter execution. Typing PEP details (728, 747, 800) were not described in the fetched excerpt.

## Source S13

[Abstract base classes (3.15 documentation)](https://docs.python.org/3.15/library/abc.html)

Inspected: ABCMeta.register virtual subclasses without method checks, abstract methods with implementations, non-instantiation until abstract members are overridden.

Limits: Fetched 2026-10-12 (page header displayed 3.15.0rc2); documentary review only, no interpreter execution.
