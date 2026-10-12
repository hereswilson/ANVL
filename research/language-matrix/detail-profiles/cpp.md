# C++ detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/cpp.md) · [Detail owner](../details/cpp.json)

Reviewed: 2026-10-12 UTC. Scope: F01-F04 reviewed against C++23 working draft N4950 (2023-05-10), not final ISO/IEC 14882:2024; later rolling/C++26 additions excluded. External Boost/immer/Mach7 and concrete libstdc++ evidence are separately version-scoped, not installed toolchain qualification. Other families retain their earlier scope. 2026-10-12 check: C++26 technical work completed March 2026 (S20); C++26 additions are noted in affected claims from S20-S22 without changing the C++23-scoped support levels.

Checkpoint 005 reviewed all 28 F01/F02 questions; checkpoint 006 freshly reviews all 40 F03/F04 questions, including inherited cells, with explicit partial and investigated-unknown limits. Other families are unchanged. Documentary evidence is neither new execution nor ANVL adoption; author proposal awaits independent review. 2026-10-12 check: reviewed all priority-family (F03/F04/F07/F12/F15/F23/F24) claims and the absent claims elsewhere for C++26 staleness; no support level changed (C++23 scope holds); added C++26 status to 9 notes (F01.definite_initialization, F03.destructuring, F03.pattern_matching, F04.bounds_checking, F04.dynamic_array, F07.higher_order, F07.partial_application, F24.contracts, F28.derivation) from S20-S22. Provider pages and eel.is clauses were not re-fetched (WebFetch rate limiting); the 2 priority unknowns (F23.checked_exceptions, F24.purity) stay open; no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | C++23 N4950 7.6.19: an ordinary modifiable local can be assigned a replacement value. Reassigning an int* local changes the pointer, independently of mutating its pointee. A reference local is different: assignment through it affects its referent and does not reseat the reference. | [D6](#source-d6) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | C++23 N4950 9.2.9.2/9.4.4: const objects cannot be assigned through a const access path and references cannot be reseated. Neither implies deep immutability: int *const p still permits *p mutation, references may refer to mutable objects, and mutable members are exceptions. Casting away const then modifying an actually const object is undefined. | [D6](#source-d6) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | C++23 N4950 6.4/6.5.3 resolves ordinary unqualified names from their source program point through lexical parent scopes (with namespace/class lookup rules). Argument-dependent lookup adds associated scopes for calls, not active caller-local environments. | [D6](#source-d6) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | absent | Portable C++23 ordinary name lookup is specified by source scope and declaration visibility in N4950 6.5, not a search through active caller locals. thread_local storage, virtual dispatch and explicit context objects are different mechanisms; this scoped absence does not exclude application-written dynamic-environment interpreters. | [D6](#source-d6) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | C++23 N4950 6.4.3/8.8 permits inner-block declarations to hide outer names. It does not allow conflicting redeclarations in the same scope or redeclaring an enclosing condition/parameter variable in the prohibited immediate body scope; another nested block is distinct. | [D6](#source-d6) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | tooling | GCC 15.2 -Wuninitialized/-Wmaybe-uninitialized diagnose selected reads, including branch paths and member-initializer misuse; optimization/version and false-positive/missed-case limits apply. C++23 itself allows an uninitialized automatic int and an evaluated indeterminate int value is undefined, not a guaranteed diagnostic or trap (N4950 6.7.4). Limited unsigned-character/std::byte propagation exceptions do not make ordinary uninitialized reads safe. Later draft erroneous-value rules are outside this scope. C++26 replaces undefined behaviour for uninitialized automatic reads with erroneous behaviour (P2795R5, [[indeterminate]] opt-out P3684R1), implemented in GCC 16.1. | [D6](#source-d6), [D10](#source-d10), [S20](../profiles/cpp.md#source-s20), [S21](../profiles/cpp.md#source-s21), [S22](../profiles/cpp.md#source-s22) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | C++23 N4950 9.2.6 requires a constexpr object to be const, literal-typed and constant-initialized, with constant destruction. An ordinary const object may instead be initialized at runtime, so non-reassignment alone is not constant evaluation. Constant-expression restrictions remain a distinct compile-time contract. | [D6](#source-d6) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | C++23 N4950 8.5/7.6.16 supplies if/else and switch statements plus the ?: expression with one selected arm; switch can fall through. if constexpr leaves the unchosen branch uninstantiated when its condition is no longer value-dependent during template instantiation. if consteval selects by evaluation context, not a runtime Boolean alone. | [D4](#source-d4), [D6](#source-d6) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | C++23 N4950 7.6.14-16: built-in && and \|\| skip an unnecessary right operand and sequence a needed one after the left; ?: evaluates one arm. Overloaded &&/\|\| are function calls whose arguments are evaluated, so they do not inherit operand skipping merely from operator spelling. | [D6](#source-d6) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | C++23 N4950 7.6.1.3: a named function call initializes parameters from arguments and yields the return result (including references where declared). Overload selection, compatible function types, conversions and object lifetimes still matter; direct-call availability is not a safe-FFI guarantee. | [D3](#source-d3), [D6](#source-d6) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | C++23 N4950 8.7.4 permits return before the end of an ordinary function. Result initialization precedes temporary and local destruction; returning a reference does not extend a destroyed local's lifetime. Coroutines instead use co_return under their separate promise/final-suspend contract. | [D5](#source-d5), [D6](#source-d6) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | C++23 N4950 7.6.1.3 explicitly permits recursive calls except to main; visible compatible declarations permit mutual recursion. This grants neither bounded stack use nor unlimited recursion. Recursively re-entering initialization of the same block-static variable is undefined (8.8), a separate failure from ordinary recursive calls. | [D6](#source-d6) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | language | C++23 N4950 7.6.19 built-in assignment produces an lvalue referring to its left operand, allowing chained assignments and further value use. The right operand is sequenced before the left. A user-defined operator= is a function with its own declared result, not necessarily this built-in result contract. | [D6](#source-d6) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | partial | C++23 N4950 7.6.1.3 sequences the call designator before arguments; distinct parameter initializations are indeterminately sequenced, not left-to-right. For initialized int i without overflow and f(int,int), f(i++, i++) has unspecified argument ordering without C's unsequenced-conflict UB. Assignment evaluates right before left; built-in logical/conditional/comma operators add sequencing. Other operands can remain unsequenced: i++ + i++ is still undefined (6.9.1). These are separate guarantees, not one universal order. | [D6](#source-d6) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | C++23 N4950 8.6.2 checks the Boolean-converted condition before each body, permitting zero iterations. A variable declared in the condition is constructed for each check and destroyed for that iteration, including a final failed check; a jump into the body is a distinct path. | [D2](#source-d2), [D6](#source-d6) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | language | C++23 N4950 8.6.3 executes the body before testing its Boolean-converted expression. Normal entry runs the body once; early return/break/goto can leave without that test. | [D2](#source-d2), [D6](#source-d6) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | C++23 N4950 8.6.4 supplies init, pre-test and update expressions. for (int i=0; i<n; ++i) denotes [0,n) for representable n/increments; the programmer chooses < versus <= and the update. Numeric endpoint or overflow safety is not inferred from using for. | [D2](#source-d2), [D6](#source-d6) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | C++23 N4950 8.6.5 range-for uses an array extent, member begin/end, or argument-dependent begin/end; comparison to the end sentinel precedes dereference and increment. The declaration chooses copies versus references. C++23 extends some range-initializer temporary lifetimes, but the draft's f2(T) returning a reference to its by-value parameter still dangles; general iterator validity is not guaranteed. | [D2](#source-d2), [D6](#source-d6) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | C++23 N4950 8.6.4 makes for (;;) equivalent to a true condition, providing unconditional repetition until transfer. Unlike C's constant-condition exemption, 6.9.2.3 still permits assuming eventual thread termination, IO, volatile access, synchronization or atomic operation. A forever-empty for (;;) is therefore not a portable do-nothing execution guarantee in this C++23 scope; later trivial-infinite-loop revisions are excluded. | [D6](#source-d6) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | C++23 N4950 8.7.2 exits the smallest enclosing loop or switch; a nested switch's break does not exit its outer loop. Leaving scope destroys its constructed automatic objects under 8.7/8.8, unlike process termination, which has separate cleanup limits. | [S2](../profiles/cpp.md#source-s2), [D6](#source-d6) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | C++23 N4950 8.7.3 targets the smallest enclosing loop, destroying exited body locals. Classic for executes its update before retesting; range-for increments its iterator before retesting; while/do proceed to their condition checks. A nested switch is not a continue target. | [S2](../profiles/cpp.md#source-s2), [D6](#source-d6) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | constructible | The inspected Core Guidelines ES.76 example uses goto finished from the inner loop to a label immediately after the outer loop. N4950 8.7.6/8.8 permits this same-function outward transfer with destruction of exited locals. It is an explicit exit-label construction, not a labeled-break operand or a jump into another function. | [D6](#source-d6), [D11](#source-d11) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | absent | Portable C++23 N4950 8.6-8.7 makes loops statements and break operandless: no result travels through break. An assigned local, a returning helper or immediately invoked lambda can package a result, but its value belongs to that construction, not the loop's exit syntax. | [D6](#source-d6) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | tooling | Clang 20.1.0 [[clang::musttail]] guarantees a tail edge without unbounded stack growth even at disabled optimization, subject to matching argument counts, similar types/calling conventions, non-variadic calls and trivially destructible in-scope objects. Locals/parameters end before the call; passing their references onward is undefined. A virtual thunk may add a non-tail edge. Ordinary C++23 return-calls are not covered by this compiler-extension guarantee. | [D6](#source-d6), [D7](#source-d7) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | C++23 N4950 8.1/8.6/8.7 permits nested loop statements with separate block scopes and induction declarations. break/continue select the smallest eligible enclosure; selecting an outer exit uses the explicit labeled-goto construction. Scope-exit destruction is part of the transfer contract. | [D2](#source-d2), [D6](#source-d6) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | absent | The complete C++23 N4950 8.6/8.7 iteration and break forms have no exhaustion-only else. A result/flag/sentinel test or helper can separate outcomes in application code, but ordinary post-loop code is reached both after exhaustion and after break. | [D6](#source-d6) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | tooling | CBMC's external source-to-GOTO workflow supports invariant/assigns/decreases loop contracts and explicit --apply-loop-contracts instrumentation for inductive preservation/termination reasoning. The inspected frontend manual names C++98/03/11 modes, not general C++23 support; worked contract examples are C-style and solver/model/annotation adequacy remains a condition. This is not ISO loop-contract syntax, runtime enforcement or a verified production C++23 program. | [D8](#source-d8), [D9](#source-d9) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | language | C++23 N4950 8.7.6 jumps to a label in the current function. 8.8 destroys exited active locals and forbids a jump that enters the scope of newly active variables unless all have vacuous initialization; the draft's jump past X a = 1 is ill-formed. Backward jumps can destroy then reinitialize. This is stricter than C's ordinary-initializer bypass rule. | [D6](#source-d6) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | C++23 N4950 [class.mem] defines named non-static member subobjects in struct/class values. Access control, inheritance and layout categories matter: a product type is not automatically standard-layout, trivially copyable or a portable serialized representation. | [D13](#source-d13) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | standard_library | N4950 [tuple] supplies std::tuple<Types...> and positional get<I>, with heterogeneous element types and element-dependent construction/copying. References can be elements, so tuple copying need not create independent referents. This is a standard-library product, not a special tuple literal syntax. | [D13](#source-d13) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | standard_library | N4950 [variant] supplies std::variant<Ts...>, holding one indexed typed alternative or the documented valueless-by-exception state. get/visit have checked access behavior; payload destruction and replacement follow the active alternative's operations. This differs from an untagged core union and is not automatically a never-failing sum type. | [D13](#source-d13) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | N4950 [dcl.enum] permits enum and scoped enum class/enum struct with named integral constants and optional underlying type. They carry no alternative payload. A fixed underlying type can have values without enumerator names, so listing names is not proof of a closed runtime value domain. | [D13](#source-d13) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | N4950 [dcl.struct.bind] binds fixed arrays, tuple-like values via tuple_size/tuple_element/get, or qualifying accessible data members. auto [x,y] can decompose a copy, while auto& binds the original. Arity must match; C++26 packs/condition extensions are not attributed to this C++23 draft. Those C++26 additions are P1061R10 (structured binding packs) and P0963R3 (structured binding as a condition). | [D13](#source-d13), [S21](../profiles/cpp.md#source-s21) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | third_party | Mach7's owner README and Open Pattern Matching for C++ paper document nested constructor patterns and multi-subject dispatch, including lambda-term examples and user-specified bindings. This external header library is not C++23 core syntax; historical toolchain evidence is not current compiler qualification. Pattern matching is not among the C++26 features in cppreference's C++26 table inspected 2026-10-12, so C++26 still has no core pattern-matching syntax. | [D16](#source-d16), [D17](#source-d17), [S21](../profiles/cpp.md#source-s21) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | partial | N4950 [variant.visit] mandates a valid visitor invocation for every alternative-index combination, diagnosing an invalid instantiation. This checks callable coverage, not semantic coverage of guards/nested value patterns: a generic fallback may accept every type. A valueless argument throws bad_variant_access rather than invoking a missing arm. | [D13](#source-d13) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | third_party | Mach7's paper defines P \|= E: after P binds variables, E decides whether its case is accepted. This is an expression-template library guard, not C++23 guard syntax or an exhaustiveness proof. Side effects and failed-pattern binding state require provider-level discipline, not presumed transactional rollback. | [D16](#source-d16) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | N4950 [class.mem] and incomplete-type rules permit self/family pointers or references while excluding an infinitely sized direct self member. Recursive owning structures can combine these with library owners, but raw indirection alone supplies neither reclamation nor cycle safety. | [D13](#source-d13) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | N4950 [class.copy.ctor]/[class.copy.assign] and member assignment allow copying a copyable class value and changing selected writable members. This is not a built-in with expression: deleted/inaccessible copy operations, const members, user code and exceptions can prevent it; copied pointers do not clone their referents. | [D13](#source-d13) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | partial | Mach7's paper documents pattern disjunction and composable typed variable patterns, so alternatives can be combined in its external pattern algebra. The inspected material does not establish a language-style identical-binding-set check or rollback of bindings from failed branches. That compatibility detail remains unqualified; no C++23 built-in or-pattern is claimed. | [D16](#source-d16), [D17](#source-d17) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | third_party | Mach7's paper sections 3.2/3.4 lets bindings use public accessors or external unary functions, and defines cartesian/polar complex-number views through separate layouts. Matching can therefore use a computed abstraction without private-field exposure. These views work in matching contexts, not as general constructors; this is historical library evidence, not ISO C++23 syntax. | [D16](#source-d16) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | standard_library | N4950 [array] supplies std::array<T,N>, contiguous fixed-size storage with indexed elements; N is a template argument and zero extent is supported. It owns its elements, unlike span; storage placement follows the enclosing object's lifetime, not an automatic heap/stack guarantee. | [D13](#source-d13) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | N4950 [vector] supplies contiguous resizable std::vector<T> (except the specialized vector<bool> representation). Append is amortized constant time; growth beyond capacity reallocates and invalidates all element references/iterators. The growth factor is unspecified. Allocation/construction can throw, with operation- and element-type-dependent no-effects guarantees. C++26 adds std::inplace_vector (P0843R14) and std::hive (P0447R28); their contracts were not inspected. | [D13](#source-d13), [S21](../profiles/cpp.md#source-s21) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | standard_library | N4950 [views.span]/[span.sub] provides std::span and subspan, views into another object's contiguous storage with constant-time operations and no element copying. Bounds are preconditions, and the view does not extend owner lifetime or survive invalidating reallocation. C++23 span has no at member. | [D13](#source-d13) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | standard_library | C++23 N4950 [mdspan] supplies a multidimensional view with rank, static/dynamic extents, layout mapping and accessor policies, plus multi-index operator[]. The default accessor ultimately performs pointer indexing; shape is not an allocation or lifetime proof. Raw nested arrays remain a separate language representation. | [D13](#source-d13) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | standard_library | std::forward_list supplies forward traversal and insert/erase-after, without a size member or random access (N4950 [forwardlist]). The inspected libstdc++ implementation documentation explicitly describes singly linked nodes, so this claim is not inferred from the name. Node allocation/element ownership differs from intrusive linkage. | [D13](#source-d13), [D19](#source-d19) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | standard_library | N4950 [list] supplies bidirectional iterators and constant-time insertion/erasure at a known position, not random access. GCC 15.2 libstdc++ explicitly documents a doubly linked circular-node representation with separately allocated list nodes. This concrete implementation evidence is not an ABI/layout promise for every standard-library vendor. | [D13](#source-d13), [D18](#source-d18) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | third_party | Boost.Intrusive's inspected usage guide places base/member hooks inside user objects and stores those objects without copying or owning their lifetime. With its default safe_link (non-auto-unlink) hooks, unlink before destroying an object: a still-linked destructor triggers the configured assertion, not automatic removal, and surviving links can dangle. Destroying the container does not destroy payloads. Separate simultaneous memberships require appropriate distinct hooks. This lifetime warning is scoped to the default mode, not auto_unlink. Rolling latest documentation, not a qualified installed Boost version. | [D14](#source-d14) |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | third_party | immer's vector documentation uses structural sharing and demonstrates push_back/set returning a new value while old versions retain their elements. Updates may allocate; its 'effectively O(1)' terminology is explicitly not a mathematical or amortized constant-time claim. The inspected site labels itself 0.0.0, so no released-version/toolchain qualification is inferred. | [D15](#source-d15) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | N4950 [unord.req] supplies bucket/hash-based unordered_map with average-case fast lookup and worst-case linear operations. Equivalent keys must hash equally and both equality/hash must remain consistent while stored. Rehashing invalidates iterators, not element pointers/references; it supplies no sorted iteration or adversarial constant-time guarantee. | [D13](#source-d13) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | standard_library | N4950 [associative.reqmts]/[map] guarantees iteration in comparator order and unique comparator-equivalent keys, with logarithmic search. Equivalence is !comp(a,b) && !comp(b,a), not necessarily operator==. The comparator must be a strict weak ordering; insertion order is not the ordering contract. | [D13](#source-d13) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | N4950 provides set with comparator-equivalence uniqueness and unordered_set with key-equality uniqueness plus agreeing hashes. Neither allows multiple equivalent keys (multiset variants do). Equality/order choice is part of the API contract; object identity and insertion order are not implicit. | [D13](#source-d13) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | standard_library | N4950 [deque] supplies push/pop at both ends with constant-time single-element end operations and indexed access. Its storage need not be contiguous. End insertion invalidates iterators but not existing element references; erasure rules distinguish end from middle, so vector invalidation rules cannot be reused blindly. | [D13](#source-d13) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | standard_library | N4950 [priority.queue] defines an adaptor using heap operations over a suitable sequence, with top and pop following Compare (default less gives a maximal element). pop removes but does not return the value, and empty top/pop violate preconditions. Equal-priority FIFO stability is not promised. | [D13](#source-d13) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | standard_library | N4950 container requirements provide at for vector/array/deque, throwing out_of_range for an invalid index. Their operator[] instead has an in-range precondition; violating it is undefined behavior in this C++23 scope. span::operator[] is likewise unchecked by contract, and later hardened-library/C++26 rules are not imported. C++26 adds a hardened standard library (P3471R4) giving initial cross-platform library security guarantees; cppreference lists only partial GCC/MSVC support. | [D13](#source-d13), [S20](../profiles/cpp.md#source-s20), [S21](../profiles/cpp.md#source-s21) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | standard_library | N4950 [vector.modifiers]: reallocation invalidates all pointers/references/iterators including end; without reallocation, insertion invalidates positions at/after insertion, and erase invalidates at/after erasure. Ordinary C++23 has no mandatory static borrow enforcement or stale-iterator exception. list and unordered containers have different operation-specific contracts. | [D13](#source-d13) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | N4950 vector(n,value) constructs n copies of one supplied value. fill assigns a single supplied value N times; generate instead calls gen() and assigns its result exactly N times. Copying reference-bearing elements need not duplicate referents, and failures of element operations remain observable; copying once and reevaluating per element are distinct contracts. | [D13](#source-d13) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | N4950 [sort] reorders an existing random-access range with O(N log N) comparisons/projections. It does not promise zero auxiliary allocation or restoration after a comparator/move/swap throws. Sequential overloads are the scope here; execution-policy exception behavior is a separate contract, not silently identical. | [D13](#source-d13) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | N4950 [partial.sort.copy] writes sorted copies into a caller-supplied random-access output range, taking the smallest min(input length, output length) values. Distinct output with sufficient capacity gives a full sorted result without changing input through the algorithm. The caller supplies/allocates output storage; auxiliary-memory bounds and rollback of partially written output are not promised. | [D13](#source-d13) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | N4950 [stable.sort] preserves relative order of equivalent elements. Sequential comparison cost is N log N when enough extra memory is available, otherwise at most N log-squared N; projections are twice the comparison count. This tradeoff permits auxiliary memory and does not imply transactional mutation on thrown user operations. | [D13](#source-d13) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | standard_library | N4950 [sort] does not require stability and may reorder equivalent elements. Its contract bounds comparisons/projections by O(N log N), not auxiliary storage; no portable O(1)-space claim follows from an implementation's introsort choice. Use stable_sort when equal-key relative order is required. | [D13](#source-d13) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | standard_library | N4950 ranges::sort accepts a projection applied before comparison, including member/accessor projections. The specified O(N log N) projections permit repeated extraction; there is no once-per-element key cache promise. Expensive or effectful extraction is therefore not interchangeable with a decorate-sort-undecorate design. | [D13](#source-d13) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | N4950 [alg.sorting] requires comp to induce strict weak ordering, including transitive equivalence. Invalid comparators violate the contract, with no diagnostic/result guarantee. Inference: native floating < over NaN plus distinct finite values breaks equivalence transitivity; a deliberate NaN ordering/filter is needed. ranges concepts cannot prove that runtime semantic law. | [D13](#source-d13) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | N4950 [alg.find] find/find_if return the first matching iterator, or the range end when absent, with at most N equality/predicate applications (and projections for ranges forms). They do not require sorted input and do not mutate elements as part of searching; callback side effects are a separate responsibility. | [D13](#source-d13) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | standard_library | N4950 [alg.binary.search] requires ranges partitioned consistently with the comparator/key and gives logarithmically many comparisons. binary_search returns presence only; lower_bound/equal_range identify duplicate positions. Iterator movement can be linear for non-random-access iterators, so logarithmic comparisons are not universal logarithmic elapsed work. | [D13](#source-d13) |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | standard_library | N4950 lower_bound returns the first not-less position and upper_bound the first greater position, including end; neither alone asserts equality/presence. equal_range delimits the complete comparator-equivalent block. Their partition/order preconditions and logarithmic comparison limits apply even when no matching value exists. | [D13](#source-d13) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | standard_library | N4950 partition rearranges one range into predicate-true/false groups without a stability promise, with N predicate applications for sequential overloads. stable_partition preserves both groups' order and trades extra memory for O(N) rather than up to N log N swaps. partition_copy writes the two groups into separate caller-provided nonoverlapping outputs; it does not create those containers. | [D13](#source-d13) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | standard_library | N4950 nth_element places the selected rank as if fully sorted and partitions around it without sorting either side; sequential complexity is linear on average, not worst-case linear. partial_sort sorts the smallest k prefix with about N log k comparisons and leaves the remainder unordered. Empty/rank endpoints must satisfy the documented range preconditions. | [D13](#source-d13) |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | standard_library | N4950 unique compacts consecutive equivalent runs, retaining the first element of each and returning a new logical end; it does not erase container storage. Its predicate must be an equivalence relation. Nonadjacent duplicates remain; sorting first or a set changes the survivor/order problem and is not the same operation. | [D13](#source-d13) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | standard_library | std::byte is a distinct unsigned-char-based byte type usable in counted containers, separate from character string specializations. basic_string can itself hold arbitrary code units including embedded zero, with size independent of its final terminator. Neither representation by itself validates a text encoding. | [D35](#source-d35), [D36](#source-d36) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | partial | C++23 string/u8string/u16string/u32string store char/char8_t/char16_t/char32_t units. basic_string accepts arbitrary such units: UTF-oriented types/literals do not make all later runtime strings well formed or normalized. Scalar/grapheme validation and segmentation require separate operations; wchar_t is not a universal Unicode scalar type. | [D36](#source-d36), [D37](#source-d37), [D6](#source-d6) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | third_party | ICU's stable U8_NEXT iterates UTF-8 code points with byte offsets and a caller-supplied length; malformed sequences yield a negative sentinel, not a scalar. U8_NEXT_OR_FFFD substitutes U+FFFD instead. The caller must keep the initial offset within the buffer; neither operation is grapheme iteration. | [D20](#source-d20) |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | third_party | ICU character BreakIterator (C ubrk_open or C++ createCharacterInstance) supplies UAX 29 grapheme segmentation, with possible tailoring. ICU 78 names Unicode 17 and CLDR 48; pin that data family and locale for reproducible boundaries. This is an external segmentation operation, not one storage element per perceived character. | [D21](#source-d21), [D22](#source-d22) |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | third_party | ICU Normalizer2 APIs explicitly provide NFC, NFD, NFKC and NFKD normalization/quick checks. Storing UTF-8 or UTF-16 alone does not normalize it. The inspected guide is rolling; use a pinned ICU data release and a separate normalization pass when canonical equality is required. | [D23](#source-d23), [D22](#source-d22) |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | partial | C++23 std::format inserts separately supplied expression results into replacement fields; fields use automatic or numeric argument indices, not arbitrary C++ source expressions evaluated from string contents. It provides type-directed library formatting, not built-in expression interpolation. | [D38](#source-d38), [D39](#source-d39), [D62](#source-d62) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | standard_library | C++23 std::format/format_to provide typed replacement fields, width and precision, plus explicit locale overloads. Compile-time format-string checking and runtime vformat are distinct paths; invalid runtime formats throw format_error, formatter/iterator exceptions propagate, and allocation can throw. Minimum field width is not an output-size budget. | [D38](#source-d38), [D39](#source-d39), [D40](#source-d40) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | standard_library | C++23 <regex> defaults to modified ECMAScript, with POSIX grammar alternatives. regex_error codes cover syntax, compilation space, matching stack and implementation preset complexity limits. The standard supplies no common numeric resource budget or universal linear-time algorithm; grammar selection and vendor engine qualification remain necessary. | [D41](#source-d41), [D42](#source-d42), [D6](#source-d6) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | third_party | GMP 6.3 mpz_import/export explicitly select word count, word size/order, byte endianness and unused nail bits. They serialize unsigned magnitude, not sign or arbitrary struct layout. Export uses caller-capacity storage or allocator-owned output when null; zero exports no words. Caller bounds and GMP's fatal allocation policy still apply. | [D27](#source-d27), [D28](#source-d28), [D29](#source-d29) |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | standard_library | C++23 basic_string_view::substr uses code-unit indices: pos>size throws out_of_range and count is clamped to the remainder. It borrows storage without extending lifetime or allocating owned text. Valid range checks do not prevent slicing through a UTF-8 sequence or UTF-16 surrogate pair. | [D43](#source-d43), [D36](#source-d36) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | basic_string_view::find compares char_traits units and returns the first code-unit position, or npos. An empty needle matches at a valid requested position. No normalization is performed; the standard gives a worst-case product bound, not a universal linear-search guarantee or scalar/grapheme offsets. | [D44](#source-d44) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | standard_library | C++23 views::split yields delimiter-separated subranges: adjacent/trailing delimiters preserve empty fields, empty input yields no fields, and an empty delimiter splits individual elements. views::join_with inserts delimiter elements between subranges. These views avoid materializing result strings; ownership/lifetime follows the base, and later string materialization can allocate. | [D45](#source-d45), [D46](#source-d46), [D6](#source-d6) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | standard_library | C++23 from_chars/to_chars use caller ranges and locale-independent C-style syntax; integers require base 2..36. Parse no-match/range errors leave value unchanged and return errc; check ptr for trailing input. Output exhaustion reports value_too_large. Unspecified-precision floating to_chars round-trips through corresponding from_chars on the same implementation, not every formatter/provider. | [D47](#source-d47), [D48](#source-d48), [D6](#source-d6) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | third_party | ICU ucol_open/Collator::createInstance selects a named locale, with strength/options and locale fallback; this is not byte ordering. ICU 78 supplies Unicode 17/CLDR 48 data. Reproducibility requires pinning provider/data/options and checking the resolved locale, not merely recording the requested locale name. | [D24](#source-d24), [D22](#source-d22) |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | third_party | ICU named converters expose incremental buffers/flush state and UErrorCode. STOP reports malformed/unmappable input; SUBSTITUTE, SKIP and ESCAPE are different policies. Default substitution is not strict validation (some default-ignorables may be skipped); callers must choose callbacks and handle buffer exhaustion and truncated final sequences. | [D25](#source-d25) |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | third_party | libsodium supplies hex and base64 helpers with explicit lengths/capacity. Base64 selects ORIGINAL or URLSAFE, each padded or NO_PADDING. Decoders return 0/-1; ignore sets can permit separators, and an end pointer can permit partial parsing. Require complete consumption (or null end pointer) for full validation; encode sizing includes terminal NUL. | [D26](#source-d26) |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | C++23 signed char/short/int/long/long long have minimum widths 8/16/16/32/64 and two's-complement representation; these are not universal exact sizes. Optional exact-width typedefs do not make every platform expose all named widths. Signed arithmetic overflow is undefined despite the representation guarantee. | [D49](#source-d49), [D6](#source-d6), [D61](#source-d61) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | language | Each standard signed type has a corresponding same-width unsigned type, range 0..2^N-1, with modulo arithmetic and bitwise operations. Exact-width <cstdint> aliases are conditional on a suitable no-padding type; character width and ABI still need qualification. | [D49](#source-d49), [D6](#source-d6), [D61](#source-d61) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | tooling | GCC 15.2 __builtin_add_overflow/sub_overflow/mul_overflow compute an infinite-precision result, store its converted destination value, and return whether information was lost. Behavior is defined even for overflow. This checked operation is a compiler extension, not C++23's ordinary signed arithmetic or a portable C++23 standard-library facility. | [D50](#source-d50) |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | language | C++23 unsigned arithmetic is modulo 2^N for its operation type; integer promotions may make narrow unsigned operands signed int before calculation. Two's-complement signed representation does not legalize ordinary signed overflow. Conversions and shift rules must be distinguished from addition/multiplication overflow. | [D49](#source-d49), [D6](#source-d6) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | tooling | Clang 20.1.0 __builtin_elementwise_add_sat/sub_sat clamp integer scalar/vector results to the representable endpoint. This is a compiler extension (documented as work in progress), not the C23/C++23 core contract; bool/enumeration operands are excluded. No target-independent hardware instruction or performance guarantee is inferred. | [D33](#source-d33) |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | third_party | GMP 6.3 mpz_class wraps mpz_t with operators and storage-growing precision; expression intermediates can allocate. Retained storage and fatal allocation policy remain GMP's: throwing from a custom allocator is not a documented recovery path. This is an external C++ library, not an unbounded built-in integer. | [D30](#source-d30), [D31](#source-d31), [D28](#source-d28), [D29](#source-d29) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | C++23 float/double/long double formats and operation accuracy are implementation-defined. numeric_limits exposes radix/precision, infinity/NaN support and IEC 60559 adherence. Optional <stdfloat> types identify binary16/32/64/128 and bfloat16 formats when supported; no universal availability or fast-math exceptional-value equivalence is implied. | [D51](#source-d51), [D52](#source-d52), [D6](#source-d6) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | third_party | libmpdec++ 4.0.1 supplies decimal values with explicit or initialized thread-local contexts controlling precision, exponent bounds, rounding and traps. Its C++ exception hierarchy includes decimal conditions and MallocError. Correct-rounding limits follow libmpdec (not all pow/invroot results); this provider is distinct from native binary floating point. | [D53](#source-d53), [D54](#source-d54), [D55](#source-d55) |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | third_party | GMP 6.3 mpq_class wraps exact mpq_t numerator/denominator arithmetic. Canonical form has coprime components and positive nonzero denominator; raw C-component assignment may need explicit canonicalization. Exactness is storage-bounded, and wrapper use does not make GMP allocation failure recoverable. | [D32](#source-d32), [D31](#source-d31), [D28](#source-d28), [D29](#source-d29) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | standard_library | C++23 std::complex supplies float/double/long double complex values with arithmetic, real/imaginary access, conjugation and complex transcendental functions. It is standard-library arithmetic, not exact rational components; floating precision and function-specific branch/domain behavior remain relevant. No later constexpr/tuple extensions are claimed. | [D56](#source-d56), [D6](#source-d6) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | tooling | GCC 15.2 vector_size exposes typed lanes with a power-of-two multiple-of-element byte size and arithmetic/bitwise operations. Unsupported targets may synthesize narrower modes, so hardware SIMD is not guaranteed. Vector integer operands lack ordinary promotions; out-of-range subscripting and excessive per-lane shifts are undefined. | [D34](#source-d34) |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | language | C++23 applies promotions; negative counts or counts >= promoted-left width are undefined. Left shift produces the congruent value modulo 2^N. Signed right shift divides by 2^count rounding toward negative infinity (sign extension), unlike C23's implementation-defined negative case; ordinary signed arithmetic overflow remains separate. | [D6](#source-d6) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | standard_library | C++23 <cmath> supplies roots, powers, logarithms and trigonometric overloads with inherited C-library behavior. For a GNU libc-backed implementation, documented domain/errno/floating-exception rules apply, but general transcendental accuracy is a few-ULP goal with known exceptions/bugs, not universal correct rounding. Other vendors require their own accuracy/exception qualification. | [D57](#source-d57), [D58](#source-d58), [D59](#source-d59), [D6](#source-d6) |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | partial | Boost.Math's rolling univariate-statistics documentation supplies mean (Higham 1.6a), population variance and separate sample_variance (Higham 1.6b); variance requires at least two elements. These algorithm descriptions are not a universal ULP bound. Empty-mean behavior and a pinned release were not established after manual/source routes failed; exclude empty input until qualified. | [D60](#source-d60) |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | C++23 function pointers and lambda closure objects are storable, passable and returnable callable values. A closure's copy/move availability depends on its captures; function objects are not all interchangeable without a wrapper or template. | [S3](../profiles/cpp.md#source-s3), [D6](#source-d6) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | C++23 lambda expressions create unnamed closure-class objects with typed call operators; generic lambdas generate call-operator templates. No separate named function declaration is required. | [S3](../profiles/cpp.md#source-s3), [D6](#source-d6) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | C++23 captures may copy values, borrow references or initialize captured members (including move ownership). Capture retains the selected state, not every lexical binding; a reference capture remains dependent on the actual referent's lifetime. | [D63](#source-d63), [D6](#source-d6) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | C++23 mutable lambdas can modify their captured copies; reference captures can modify the original referent when its type permits. Closure copies normally have distinct value state but copied pointers/references can alias; capture provides no synchronization or permission for data races. | [S3](../profiles/cpp.md#source-s3), [D63](#source-d63), [D6](#source-d6) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | A returned C++23 closure retains its by-value/member environment, with ownership determined by those members; reference captures and this pointers can dangle after the referent dies. Escape itself does not mandate heap allocation or extend borrowed lifetimes. | [D63](#source-d63), [D6](#source-d6) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | C++23 templates and generic lambdas accept typed callable objects and may return closures, as N4950's nested-lambda example shows. Call expressions are checked for the instantiated callable/arguments; this mechanism does not require type-erasure allocation or runtime dynamic type checking. C++26 adds std::function_ref (P0792R14) and std::copyable_function (P2548R6) callable wrappers; their contracts were not inspected. | [S3](../profiles/cpp.md#source-s3), [D6](#source-d6), [S21](../profiles/cpp.md#source-s21) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | standard_library | C++20 bind_front and C++23 bind_back return call wrappers storing decayed callable and bound arguments, then prepend/append them on invocation. Construction can throw from stored-state construction; borrowed reference_wrapper/pointer state still needs valid referents. Later template<auto f> overloads are outside this scope. The excluded overloads are C++26 P2714R1 (bind_front/bind_back/not_fn with NTTP callables). | [D64](#source-d64), [D6](#source-d6), [S21](../profiles/cpp.md#source-s21) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | third_party | Chromium base::OnceCallback is move-only and its rvalue Run consumes the callback, leaving it null; this restricts reuse, not guarantees any invocation. Calling an invalid callback is not a second legal call. By contrast C++23 move_only_function's move-only property alone does not consume its target on invocation. | [D65](#source-d65), [D66](#source-d66) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | third_party | Boost.Context callcc provides stackful continuations through one-shot move-only handles: resume invalidates that handle and returns the next resumable handle, not a clonable multi-shot continuation. Destroying a suspended context unwinds its stack; forced_unwind must not be swallowed. Escaping context-function exceptions terminate; ABI/backend and stack costs need qualification. | [D67](#source-d67) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | standard_library | C++23 iterator/sentinel concepts provide reusable dereference, increment and exhaustion comparison; range-for uses begin/end and !=. Single-pass input iteration does not promise independent repeatable copies; equality/dereference are only valid within their documented domains and backing storage lifetime. | [D68](#source-d68), [D69](#source-d69), [D6](#source-d6) |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | standard_library | C++23 std::generator uses coroutine suspension at co_yield for incremental synchronous values. begin resumes initial suspension and must not be called twice; frame allocation can fail. Its promise deletes arbitrary await_transform, so generator is not an async-generator guarantee. | [D70](#source-d70), [D6](#source-d6) |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | standard_library | C++23 transform/filter views defer element work to traversal rather than materialize transformed collections. The view retains its wrapper/base state, but borrowed underlying objects must remain alive; deferred callbacks can fail when traversed, not necessarily at view construction. | [D71](#source-d71), [D72](#source-d72), [D73](#source-d73) |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | third_party | range-v3 documents a library range-comprehension form using for_each/yield_from with lazy views; filtering composes through remove_if/filter-style views and transformation. Conversion with to<vector> materializes an allocated result. This is a separately scoped library form, not C++23 core comprehension syntax or guaranteed allocation elimination. | [D75](#source-d75) |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | partial | cppcoro async_generator documents awaitable begin and increment, allowing producer co_await before co_yield; unhandled producer exceptions propagate to awaited increment. Destruction requests cancellation, but may await the producer's next yield/completion and must not race an outstanding next. This Coroutines-TS-era provider is not a qualified C++23 implementation; its for co_await syntax is nonportable. | [D76](#source-d76) |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | standard_library | C++23 std::generator's owner destruction destroys its coroutine frame (and active nested generators), releasing frame locals. Early break alone does not destroy an independently retained generator; range-for has no generic close hook. Scope-exit unwinding releases owned locals, while borrowed resources still follow their own ownership contracts. | [D70](#source-d70), [D69](#source-d69), [S4](../profiles/cpp.md#source-s4), [D6](#source-d6) |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | partial | range-v3 explicitly documents lazy view composition without intermediate result containers. That establishes library-level nonmaterialization, not mandatory elimination of all adapter objects, dispatch or allocations inside callbacks, nor a C++ compiler optimization guarantee; final to<container> deliberately materializes. | [D75](#source-d75) |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | standard_library | C++23 transform_view lazily applies its callable on dereference and increment advances the source; traversal follows the source order, but repeated dereference may recompute. No result collection is allocated by this view operation itself; base/callable storage, callback allocation and exceptions remain separate. Materializing algorithms have different costs. | [D71](#source-d71) |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | standard_library | C++23 filter_view lazily finds matching elements in underlying traversal order: begin finds the first and increment searches onward. Forward-range begin caches its first match, so repeated begin need not rerun all tests. Predicates must satisfy the library contract; scanning may not terminate on an infinite rejecting source, and thrown predicate failures occur during traversal. | [D72](#source-d72), [D73](#source-d73) |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | standard_library | C++23 ranges::fold_left/right specify left-to-right or right-to-left sequential accumulation with explicit init; empty input returns its converted init. The first/last-element variants instead return an empty optional on empty input. These folds are not parallel reduce and do not authorize arbitrary reassociation; callback/state construction costs and exceptions remain. | [D74](#source-d74), [D6](#source-d6) |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | third_party | Boost.Parameter keyword objects let callers associate arguments with parameter names and reorder them, with declared type/required/optional constraints. This is library-generated dispatch supporting positional calls too, not core C++23 named-argument syntax; wrapper instantiation and binding lifetimes belong to the provider contract. | [D78](#source-d78) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | language | C++23 visible declarations can supply defaults for omitted trailing arguments. Names are bound at declaration, but the default expression is evaluated whenever a call omits that argument, in call context. Defaults are not part of the function type and need not be available through a function pointer. | [D77](#source-d77) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | language | C++23 function parameter packs accept variable numbers/types through template deduction and checked instantiation, with pack expansion supplying calls. C-style ellipsis remains a distinct weaker interface with default promotions and caller/callee type obligations; neither permits unchecked interchange of arbitrary incompatible call signatures. | [D6](#source-d6), [D3](#source-d3) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | standard_library | C++23 std::apply expands a tuple-like object's compile-time indexed elements into one callable invocation, forwarding value categories and using conditional noexcept. It does not spread an arbitrary runtime-length sequence; tuple references must stay valid and exceptions from the invocation are not swallowed. | [D79](#source-d79), [D6](#source-d6) |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | Inspected C++23 call/default rules and Boost.Parameter's named/positional, required/optional contracts; required does not establish a named-only restriction. Targeted keyword-only searches did not produce a checked C++ declaration contract. B3 needs a concrete provider/type-checking construction before relying on rejection of positional calls; this is not an absence claim. | [D77](#source-d77), [D78](#source-d78), [D3](#source-d3) |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | constructible | Core Guidelines F.21 documents returning a struct/tuple-like object for multiple results, optionally unpacked with structured bindings. This is one returned object and a convention, not distinct multiple return slots; member copy/move, lifetime and allocation costs remain those of the selected result type. | [D80](#source-d80), [D5](#source-d5) |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | language | C++23 class/struct definitions combine data members, member functions and nested declarations. Each object contains its non-static member subobjects; declaration fixes the member set. Virtual behavior is optional rather than an automatic property of every class. | [D81](#source-d81), [D6](#source-d6) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | C++23 constructors initialize virtual bases, direct bases and members in prescribed order before the body. On a non-delegating construction exception, completed subobjects unwind in reverse order; the incomplete object's destructor is not the cleanup hook. Successful delegated construction has different whole-object destruction on a later throw. | [D82](#source-d82), [S4](../profiles/cpp.md#source-s4) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | Private members are accessible to the class and friends, protected members also to permitted derived contexts, and public members to clients. Access is checked after overload selection. This controls source use, not representation secrecy or binary layout stability. | [D83](#source-d83) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | language | A forward-declared class can appear behind pointers/references while clients lack its definition. They cannot define an object of the incomplete type. Factories and destruction APIs can hide representation; a private but fully defined class alone does not hide its layout. | [D86](#source-d86) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | language | Implicit non-union copy construction/assignment works memberwise on bases and members. Independent object storage need not mean independent pointees; user-defined copy operations can share, allocate, throw or be deleted. Passing by value uses initialization, whereas references preserve aliases. | [D85](#source-d85), [D105](#source-d105) |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | language | Built-in pointer comparison can distinguish separately stored live objects independently of overloaded value equality. Same-address subobjects and one-past comparisons have special rules; identity is not a universal unique numeric-address key. | [D84](#source-d84) |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | language | Non-static data members embed complete component objects without inheritance; pointer/reference members permit indirection. Member construction/destruction follows the enclosing object's prescribed order. Directly embedding an incomplete or abstract class is prohibited. | [D81](#source-d81), [D82](#source-d82) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Non-static member functions use class-member call syntax on an object of that class or a derived class. Implicit receiver cv/ref qualifiers affect overload resolution; a receiver method need not be virtual. | [D87](#source-d87) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | tooling | MSVC __declspec(property(get,put)) maps field-like reads/writes to accessor calls; compound operations may invoke both. Indexed forms also exist. This is the documented MSVC 170 extension, not ISO C++23 computed-property syntax. | [D88](#source-d88) |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | partial | C++23 permits out-of-class definitions of already-declared members, but explicitly fixes all members in the class definition. External free functions/adapters supply behavior, not newly injected receiver members. Hana adaptation is an alternative, not a language extension-method guarantee. | [D81](#source-d81), [D94](#source-d94), [D6](#source-d6) |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | language | Ordinary operator functions require a class/enum operand and participate in overload resolution; precedence, grouping and operand count cannot be redefined. Allocation/deallocation operators and co_await instead have their separately specified rules. User operators need not preserve built-in algebraic identities. Assignment/index results can expose references or custom proxies. | [D90](#source-d90), [D91](#source-d91) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | language | Candidate viability and conversion ranking, followed by specified tie-breaks including template/constraint ordering, must produce one best viable function; otherwise the call is ill-formed. This selection uses static call information, not all arguments' runtime types. | [D91](#source-d91) |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | standard_library | Free std::visit dispatches on the runtime active alternatives of multiple variants. The closed combination set must be callable with valid result requirements; valueless input throws bad_variant_access. More than one variant has no prescribed complexity bound. This is not open multimethod dispatch over arbitrary class hierarchies. | [D104](#source-d104) |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | language | C++23 operator[] defines custom subscript behavior, selected by overload resolution, including multiple arguments. Returning a writable reference or assignment proxy supports writes; the author controls bounds checking, side effects and failure, not an automatic language-wide indexing policy. | [D89](#source-d89), [D6](#source-d6) |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Abstract base classes declare pure virtual operations separately from derived implementations. Objects cannot instantiate an abstract class while required pure final overriders remain. This is nominal runtime interface conformance, distinct from compile-time concepts. | [D92](#source-d92) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | partial | Concept requires-expressions can accept matching operations/types without a declared implements relation; requirements are unevaluated validity checks. This is compile-time structural constraint satisfaction, not automatic conversion to an unrelated virtual base interface or proof of semantic laws. | [D93](#source-d93), [S6](../profiles/cpp.md#source-s6) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | language | An abstract base may also provide ordinary implemented virtual/nonvirtual members that derived classes inherit. A pure virtual function may have an out-of-class definition invoked by qualification, but remains pure for instantiation rules; a body alone does not satisfy the required override. | [D92](#source-d92), [D96](#source-d96) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | third_party | Boost.Hana external adapters (for example std::tuple) supply tag-dispatched implementations without editing the adapted type. Competing specializations obey template selection/definition rules, not a global orphan-instance discipline. Adoption needs one coordinated adapter definition set. | [D94](#source-d94), [D91](#source-d91), [D110](#source-d110) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | third_party | Hana models use tags, implementation templates and predicate-guarded hana::when specializations. Specific implementations outrank the guarded fallback. This is documented compile-time dictionary-like selection/emulation, not native implicit runtime dictionary passing, and its laws are not checked by the model predicate. | [D94](#source-d94) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | language | Overloads must have a unique best viable candidate; template constraints participate in ordering. Atomic constraint identity is source-based, not logical equivalence, and changing satisfaction at different points can make the program ill-formed without diagnostic. These restrictions do not promise a global unique model across all adapters. | [D91](#source-d91), [S6](../profiles/cpp.md#source-s6), [D6](#source-d6) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | third_party | Boost.Contract checks explicitly encoded pre/postconditions and invariants, including configured public-override subcontracting. Checks can be disabled; default failure handlers terminate and old-value capture can allocate/copy. Direct public-field access bypasses invariant checks. This resolves the prior unknown for encoded runtime laws, not automatic proof of all concept/interface laws. | [D95](#source-d95), [S6](../profiles/cpp.md#source-s6) |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | Calls through a virtual base interface select the final overrider of the live runtime object; explicit qualification suppresses virtual dispatch. More than one final overrider for a base subobject is ill-formed. No portable vtable layout or uniform time/allocation contract follows. | [D96](#source-d96) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | standard_library | C++23 move_only_function stores different concrete callable targets behind a fixed signature with move-only ownership. It may allocate; empty invocation violates its target-present precondition rather than throwing bad_function_call by contract. Erasure covers the callable interface, not arbitrary operations on the hidden type. | [D66](#source-d66), [D106](#source-d106) |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | third_party | GModule can open modules and resolve symbols on supported platforms after startup, with error and close APIs. A C++ plugin can expose the LV2-required C-linkage entry. Loading alone neither validates the callback ABI nor ensures module lifetime, security isolation or compatibility. | [D107](#source-d107), [D109](#source-d109) |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | third_party | LV2 Core 18.6 requires C-linkage descriptor entry points and versioned URI compatibility rules: stable same-URI updates preserve compatibility, breaking changes use a new URI, and experimental versions are excluded. This qualifies that plugin protocol on a compatible target C ABI, not native C++ class layouts, exceptions or arbitrary compiler binaries. | [D108](#source-d108), [D109](#source-d109) |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | language | dynamic_cast checks public/unambiguous runtime relationships for a live polymorphic source, including down/crosscasts. Failure returns null for pointer targets or throws bad_cast for reference targets. Dangling/forged sources violate prerequisites; this is not arbitrary memory validation. | [D97](#source-d97) |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | tooling | Visual Studio 2022 Hot Reload supports selected debug-code edits with /ZI and incremental linking. Object-layout edits are unsupported; stale callers/large added locals may keep original code executing until a later safe application. Existing values are not generally migrated, and static-library edits have documented non-update limits. | [D102](#source-d102), [D103](#source-d103) |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | language | A derived class may name one implementation base, inheriting members subject to lookup/access and constructor rules. Its object contains a base subobject; private base members are not thereby directly accessible. Construction follows base-before-member order. | [D98](#source-d98), [D83](#source-d83), [D82](#source-d82) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | language | Multiple bases can contribute implementation and state. Nonvirtual repeated bases form distinct subobjects; virtual bases are shared. Qualification selects ambiguous base paths, while a virtual base function requires a unique final overrider, sometimes forcing an explicit derived override. | [D98](#source-d98), [D96](#source-d96) |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | language | Matching virtual functions override even without repeating virtual; override diagnoses a non-override and final prohibits replacement. Parameter/ref qualification must fit override rules; returns are identical or permitted covariant class pointers/references. These type checks do not enforce behavioral substitutability. | [D96](#source-d96) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | third_party | Boost.Operators demonstrates CRTP base-template composition that supplies derived operators from required primitive operations. This concrete mixin pattern uses C++ inheritance/templates; operator-consistency laws remain author obligations and generated behavior is not a general conflict-free composition guarantee. | [D99](#source-d99) |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | standard_library | reference_wrapper::operator() invokes the referenced callable and forwards arguments through INVOKE. It is a documented non-owning delegation mechanism: the target must outlive calls, and it does not automatically forward every member of an arbitrary interface. | [D101](#source-d101) |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | partial | A final class cannot be a base, so C++23 can seal individual leaves. This rule does not itself enumerate a nonempty permitted-subclass family or establish exhaustiveness over an open base hierarchy. | [D100](#source-d100), [D6](#source-d6) |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | C++23 class templates parameterize representation and operations over types; class-template arguments determine the specialization. Genericity alone promises neither shared machine code nor uniform ABI across specializations. | [D113](#source-d113), [D114](#source-d114) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | A C++23 function template defines a family over type parameters, instantiated as needed. Overloading a non-template function with the same signature does not make it an explicit specialization. | [D111](#source-d111), [D112](#source-d112) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | C++23 auto/decltype(auto), template deduction and deduction guides can omit specified type annotations. Deduction follows each context's reference/cv rules; distinct non-discarded return types can be ill-formed. Writing auto is not a guarantee of preserving a reference that an explicit annotation would retain. | [D115](#source-d115), [D116](#source-d116), [D6](#source-d6) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | partial | Template argument deduction and placeholder return deduction propagate types through uses and definitions. They are directed rules, not unrestricted principal-type generalization: undeduced placeholders cannot be used, and some template contexts are non-deduced and need explicit arguments. | [D115](#source-d115), [D116](#source-d116) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | C++23 concepts/requires clauses constrain template arguments through required types, expressions and relations; failed immediate requirements can make a candidate unsatisfied. Atomic-constraint identity affects subsumption. Satisfying syntactic requirements is not proof of behavioral laws. | [D93](#source-d93), [S6](../profiles/cpp.md#source-s6) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | language | C++23 non-type template parameters accept qualifying constant arguments, including structural types under the specified rules. Ordinary runtime values do not become arbitrary template arguments. The fixed N4950 check excludes later rolling-draft template-parameter extensions. | [D119](#source-d119), [D120](#source-d120), [D6](#source-d6) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | partial | Template specialization identity depends on its arguments; inheritance between element types does not generally lift to container subtyping. Particular libraries define constrained conversions: unique_ptr<U,E> can move-convert when pointer/deleter conditions hold. That is conversion, not a blanket covariance rule. | [D114](#source-d114), [D121](#source-d121) |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | language | C++23 supports explicit specialization, class/variable partial specialization and implicit instantiation when definitions are needed. Matching and ordering select the applicable definition; ambiguity is ill-formed. This is a semantic selection contract, not a guaranteed optimization or separate machine-code copy. | [D117](#source-d117), [D118](#source-d118), [D112](#source-d112) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | language | Distinct class declarations introduce distinct named class types even with equal fields. Layout compatibility is a separate relation, not identity or automatic assignment compatibility; aliases can still denote the same underlying type. | [D100](#source-d100), [D124](#source-d124), [D114](#source-d114) |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | partial | Requires-expressions check available operations/nested types without requiring a nominated interface base. This is structural acceptance of a template argument, not identity or implicit assignment compatibility of arbitrary same-shaped class declarations. | [D93](#source-d93), [D100](#source-d100) |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | standard_library | C++23 variant<Ts...> supplies an indexed alternative type without a separately authored tag declaration. It manages the active alternative, but type-changing assignment/emplacement can leave it valueless after an exception; that state must not be confused with a normal alternative. | [D126](#source-d126) |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | partial | Conjunctions of C++23 constraints require both operands to be satisfied and can restrict a type parameter by multiple concepts. This combines requirements on T; it does not manufacture a first-class anonymous intersection value type. | [D123](#source-d123), [D93](#source-d93) |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | standard_library | C++23 optional<T> represents disengagement separately and exposes has_value/bool. value() throws bad_optional_access when empty; dereference/arrow require engagement instead of performing the same mandatory check. This does not make raw pointers universally non-null or statically eliminate every empty access. | [D125](#source-d125), [D6](#source-d6) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | partial | A guarded dynamic_cast can introduce a usable derived pointer on its non-null branch; failure yields null (or bad_cast for references). The original variable's static type is unchanged. This explicit checked-cast construction requires the documented polymorphic/lifetime/access conditions. | [D97](#source-d97) |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | unknown | Inspected std::any's checked recovery and dynamic_cast's runtime downcast. Both are explicit local mechanisms, not a demonstrated gradual static/dynamic region system with a sound boundary theorem. Keep conversions explicit; next require a named provider's boundary and unchecked-escape specification. | [D122](#source-d122), [D97](#source-d97) |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | unknown | Requires-expressions can accept extra members while preserving concrete T, but the inspected rules do not establish open row variables or row extension/subtraction. Alternative Boost.Hana Struct routes failed to load. Keep concrete types explicit; next inspect a qualified provider's remainder-preserving row operations. | [D93](#source-d93), [D113](#source-d113) |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | language | An implementation can expose a nested type alias/member, projected as typename T::type and required by a concept. Substitution verifies the member is a type; these are compile-time projections, not runtime-vtable-associated types. | [D127](#source-d127), [D93](#source-d93) |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | unknown | Inspected partial specialization and variant alternatives, then searched for primary C++ GADT encodings. No qualified constructor-result/equality-refining elimination contract emerged; specialization alone is insufficient evidence. Keep indexed validation explicit; next inspect a maintained encoding and its elimination proof without unchecked casts. | [D117](#source-d117), [D126](#source-d126) |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | partial | C++23 template-template parameters can abstract over class or alias templates subject to parameter matching. This provides higher-kinded-style type-constructor application, not arbitrary kind inference; function templates and later variable/concept-template parameter extensions are outside this claim. | [D129](#source-d129), [D6](#source-d6) |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | language | A C++23 generic lambda is a value whose call operator is a template; it can be passed to another generic callable or captured inside a returned value, retaining multiple type instantiations. This construction does not imply arbitrary impredicative function types or erasure preserving all instantiations. | [D133](#source-d133) |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | unknown | C++23 non-type template arguments require constants; Clang 20.1's language-support and unsupported-extension sections were checked as an alternative route. Neither established general types indexed by ordinary mutable values. Keep runtime validation explicit; next require a dependent-C++ extension's substitution, mutation and equality rules. | [D120](#source-d120), [D128](#source-d128) |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | third_party | Boost.SafeNumerics safe_signed_range/safe_unsigned_range encode value intervals with checked arithmetic and configurable promotion/error policies. Throw/trap policies constrain failure; ignore/custom-returning policies can propagate invalid results. This is a provider's numeric refinement, not arbitrary logical predicates in the core type system. | [D134](#source-d134), [D135](#source-d135) |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | language | C++23 alias/class templates and specialization compute types; standard traits such as conditional<B,T,F>::type select a type from a constant condition. Substitution can fail and recursive computation has implementation resource limits; this is not guaranteed terminating type evaluation. | [D117](#source-d117), [D137](#source-d137), [D131](#source-d131) |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | unique_ptr move construction transfers ownership but does not require a client to use a value exactly once. Clang 20.1 consumed annotations check declared states experimentally; the inspected contract does not establish alias-safe mandatory single use. Next require an exact-once rule covering omission and duplication, not only moves. | [D121](#source-d121), [D130](#source-d130) |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | Inspected requires/constant evaluation and CBMC's external SAT/SMT-backed checking. Expression validity and external verification do not establish proof terms checked inside a documented C++ proof kernel. Preserve external-proof assumptions; next require a provider's term calculus and trusted-boundary specification. | [D93](#source-d93), [D131](#source-d131), [D132](#source-d132) |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | Constant evaluation rejects expressions exceeding implementation limits; CBMC checks unwound program obligations. Neither inspected route establishes general C++23 termination/totality checking. Do not equate successful constexpr evaluation with totality; next qualify a C++ ranking-function tool, its assumptions and inconclusive outcomes. | [D131](#source-d131), [D132](#source-d132) |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | Inspected Clang consumed-state annotations and historical Session C, then searched for a primary C++ session provider. No qualified C++ protocol/duality and channel-linearity contract emerged; C and Rust results do not transfer automatically. Keep runtime protocol checks; next inspect a versioned C++ endpoint checker. | [D130](#source-d130), [D136](#source-d136) |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | C++23 named modules comprise interface and implementation units; import makes the designated interface available. Modules are not namespaces, nor a standardized portable binary artifact. GCC 15.2 documents incomplete implementation coverage, so the language mechanism is not a blanket provider qualification. | [D139](#source-d139), [D138](#source-d138), [D142](#source-d142) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Export controls which module declarations importers can name through lookup; non-exported declarations and private fragments support implementation separation. Reachable underlying types can still be exposed indirectly. This is not secrecy, and GCC 15.2 documents visibility/private-fragment implementation gaps. | [D141](#source-d141), [D142](#source-d142) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | Named/nested C++23 namespaces support qualified lookup and can be reopened. Inline namespaces deliberately affect lookup visibility; a named module does not replace namespace qualification. | [D140](#source-d140), [D139](#source-d139) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | language | Module interface and implementation units can be compiled against exported declarations. GCC 15.2 produces a CMI and requires dependencies built before importers; CMI/build costs and missing features are provider concerns, not a standard ABI guarantee or a promise to instantiate templates without reachable definitions. | [D139](#source-d139), [D142](#source-d142), [D112](#source-d112) |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | Named module declarations/imports and policy-parameterized class templates were inspected. Templates construct types, but no module-parameter/interface-instantiation semantics was qualified. Keep module dependency wiring explicit; next inspect a provider with generative/applicative module identity and signature matching. | [D139](#source-d139), [D113](#source-d113) |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | absent | C++23 named-module interface dependency cycles are prohibited: a translation unit cannot have an interface dependency on itself. Mutual calls or forward declarations are different. This scoped absence does not assert that all runtime initialization dependencies are acyclic or automatically safe. | [D138](#source-d138) |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | language | A C++23 interface unit can export declarations while implementation units provide definitions; headers remain another declaration/body split. Definitions needed for template instantiation or deduced return types may need reachability, so a signature is not universally independent of implementation details. | [D139](#source-d139), [D141](#source-d141), [D115](#source-d115), [D112](#source-d112) |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | partial | unique_ptr deletes copying and encodes one owning handle, but repeated moves are legal and do not consume the variable's type-level usability. Clang 20.1 experimental consumed/callable_when annotations can diagnose invalid resource-state calls in annotated classes; neither mechanism proves arbitrary alias-sensitive affine use. | [D143](#source-d143), [D130](#source-d130) |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | standard_library | Moving a unique_ptr transfers its owning pointer and leaves the source empty, but the source remains a valid reusable object. Existing raw aliases are not invalidated or checked; general user-defined move operations need their own postconditions and are not universal consuming bindings. | [D143](#source-d143) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | standard_library | shared_mutex shared ownership permits concurrent cooperating readers while excluding an exclusive owner until shared locks release. The lock discipline is dynamic and does not attach reference lifetimes or immutability to arbitrary data aliases; try-lock can fail without proving another owner exists. | [D145](#source-d145) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | standard_library | shared_mutex exclusive ownership excludes cooperating shared and exclusive lock owners. This provides dynamic exclusion when data access obeys the lock protocol, not a static prohibition on raw aliases or conflicting reference accesses outside it; acquisition can block or report specified errors. | [D145](#source-d145) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | partial | Clang 20.1 lifetimebound annotations propagate parameter/receiver lifetime dependencies into diagnostics for certain dangling-reference cases. They are warnings for annotated patterns, not complete C++23 lifetime enforcement; raw references can still outlive referents and independent aliases are not universally checked. | [D130](#source-d130) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | standard_library | C++23 pmr::monotonic_buffer_resource allocates from an initial/upstream buffer and makes individual deallocation ineffective. release/destruction releases upstream blocks together, but does not run contained objects' destructors. Escaping pointers and upstream allocation failure remain caller/resource obligations. | [D144](#source-d144) |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | language | Implicit copy constructors copy bases and members; unavailable member/base operations can delete the copy constructor, and user-defined copying can replace the behavior. Pointer-member copying is not deep ownership copying, and copy construction can throw rather than providing an unconditional value duplication guarantee. | [D105](#source-d105) |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | language | A non-const lvalue reference parameter binds caller-owned storage and assignments update the referent directly. There is no implicit copyback phase or exclusive-borrow guarantee; referent lifetime and synchronization remain separate obligations. | [D146](#source-d146) |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | language | C++23 cv-qualified access paths and type-accessibility rules constrain writes and permitted alias access types; violating object/type rules can be undefined. Multiple same-type aliases and references may still coexist, and a const reference can designate an object mutable through another access path. | [D147](#source-d147), [D148](#source-d148) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | language | C++23 runs destructors at defined lifetime exits, including reverse-order cleanup of completed automatic objects/subobjects during exception unwinding. A failed most-derived construction does not run that object's destructor. Termination need not unwind everything, and longjmp bypassing non-trivial automatic destruction has undefined behavior. | [D149](#source-d149), [S4](../profiles/cpp.md#source-s4), [S5](../profiles/cpp.md#source-s5), [D157](#source-d157), [D6](#source-d6) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | third_party | Boost.ScopeExit registers a captured action for normal or exceptional scope exit, with multiple actions in reverse order. Its body must not throw. This is a library scope guard, not a C++23 defer keyword or a guarantee across termination and invalid longjmp transfers. | [D159](#source-d159), [D157](#source-d157) |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | third_party | Boost.ScopeExit provides a library construction that executes a non-throwing body across ordinary and exceptional scope exit. It is not a catch/finally clause and does not restore arbitrary external effects or guarantee execution when the process terminates or a longjmp violates destruction requirements. | [D159](#source-d159), [D157](#source-d157) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | standard_library | unique_ptr pairs an acquired pointer with a deleter invoked on destruction when nonempty, including ordinary stack unwinding. Ownership must actually reach the guard; raw acquisition gaps and throwing deleters are not made safe. The guard controls release, not permission to perform resource operations. | [D143](#source-d143), [S4](../profiles/cpp.md#source-s4) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | language | A second escaping exception from destruction during stack unwinding calls terminate; noexcept violations also terminate, not aggregate both errors. Separately, unique_ptr requires a non-throwing deleter invocation and a throwing deleter has undefined behavior. Recoverable cleanup errors need an explicit non-escaping reporting policy. | [S5](../profiles/cpp.md#source-s5), [D143](#source-d143) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | third_party | Boost.Asio ssl::stream::async_shutdown completes SSL shutdown asynchronously with an error_code and supports use_awaitable. Terminal/partial cancellation depends on the underlying stream; terminal cancellation may leave only close/destruction safe. This is an operation-specific protocol, not a suspending C++ destructor or automatic closure of every transport/resource. | [D160](#source-d160), [D161](#source-d161), [D149](#source-d149) |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | standard_library | A joinable jthread destructor requests cooperative stop then joins. Cleanup follows ordinary worker return/unwinding if the worker responds; ignored stop requests can leave destruction blocked. The contract does not forcibly cancel arbitrary frames or provide a universal cleanup-masking guarantee. | [D150](#source-d150), [D151](#source-d151) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | third_party | BDWGC provides conservative tracing for C++ allocations integrated through its API/allocator interfaces. Ordinary new/malloc storage is not automatically scanned as managed storage; a default-library container holding the only managed pointers can require explicit integration. Collector roots, ports and false retention remain provider concerns. | [D163](#source-d163), [D164](#source-d164), [D165](#source-d165) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | standard_library | shared_ptr copies share ownership; destruction of the last owner destroys the resource according to its deleter. Control-block reference management is separate from pointee synchronization, and strong cycles keep ownership counts nonzero unless the application breaks them. | [D152](#source-d152) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | third_party | BDWGC tracing can reclaim ordinary unreachable strong cycles in its managed allocation graph; conservative false roots may retain them, and default finalizer ordering has self-cycle limitations. In contrast, a shared_ptr strong cycle retains owners until an edge is explicitly broken or made weak. | [D164](#source-d164), [D166](#source-d166), [D152](#source-d152) |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | standard_library | weak_ptr observes a shared-ownership control block without keeping the object alive. lock atomically obtains a shared_ptr if possible or returns empty; checking expiration alone does not protect a later access. Once promoted, the resulting strong owner supplies the lifetime protection. | [D153](#source-d153) |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | third_party | BDWGC 8.2.8 provides ordered/unordered finalizer registration with possible resurrection and collection-dependent callback timing. Queued callbacks are unregistered; callbacks may never run before process exit. These finalizers are distinct from deterministic C++ destruction and cannot guarantee timely release of external resources. | [D166](#source-d166), [D167](#source-d167) |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | third_party | BDWGC supplies explicit collection, incremental mode and a heap-size limit; 8.2.8 time-limit comments explicitly reject a hard pause bound. Support varies by configuration/platform, and a collector heap limit is not a process-wide memory, destructor-completion or real-time guarantee. | [D166](#source-d166), [D165](#source-d165) |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | third_party | BDWGC's documented non-moving design stabilizes managed addresses without a per-object pin state. Roots and GC_reachable_here separately ensure liveness during use. The explicit non-moving evidence is historical architecture documentation; it does not qualify every current port or establish a portable pin API for other collectors. | [D168](#source-d168), [D166](#source-d166) |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | language | C++23 raw pointers support direct address manipulation, conversions and bounded pointer arithmetic without borrow/lifetime checking. Invalid dereference remains undefined and object lifetime, alignment and type-accessibility obligations still apply; a cast does not make an otherwise invalid access safe. | [D156](#source-d156), [D147](#source-d147), [D6](#source-d6) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | language | C++23 alignas specifies supported alignment without weakening natural requirements; interoperable object layout additionally needs the relevant type and target ABI. GCC pack pragmas supply target-specific member packing. These mechanisms do not make arbitrary classes C-compatible or promise binary stability across compiler/library versions. | [D155](#source-d155), [D171](#source-d171) |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | language | C++23 extern "C" supplies a required language-linkage boundary, while concrete calling convention, representations and foreign-language compatibility are implementation matters. libffi can call selected supported ABIs with explicit descriptors/storage; pointee lifetimes and ownership remain caller obligations, not a stable versioned plugin ABI. | [D154](#source-d154), [D172](#source-d172) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | third_party | libffi closures expose retained executable callbacks on supported targets. Their call interface/type descriptors and referenced userdata must remain valid, and freeing requires no current or possible future invocation, including the callback's own frame. The bridge does not supply an exception-translation or ownership policy for foreign callers. | [D172](#source-d172) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | tooling | GCC 15.2 extended asm exposes target assembly with explicit operands, constraints, clobbers and goto labels. Incorrect descriptions can miscompile surrounding code; a memory clobber constrains compiler reordering but is not a CPU fence or portable assembly contract. | [D169](#source-d169) |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | standard_library | C++23 atomic/atomic_ref and atomic_flag supply loads/stores, exchange, compare-exchange, applicable fetch operations, waits/notifications and fences. Fixed N4950 includes relaxed, consume, acquire, release, acq_rel and seq_cst; operation-specific constraints apply. Lock-free properties depend on type/implementation except specified guarantees, not on volatile. | [D6](#source-d6), [D158](#source-d158) |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | language | C++23 volatile supports observable accesses with implementation-defined access details. GCC explicitly warns that it does not order ordinary non-volatile memory; it is neither atomic synchronization nor a device protocol by itself, and volatile bit-fields require special care. | [D148](#source-d148), [D170](#source-d170) |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | language | Fixed C++23 N4950 defines a freestanding implementation with a required minimum library subset, not the full hosted environment. Startup/runtime and additional facilities are implementation choices; bare-metal suitability does not imply every hosted thread, I/O or allocation facility is available. | [D6](#source-d6) |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | tooling | Clang 20.1 unsafe-buffer diagnostics and unsafe_buffer_usage annotations/pragma regions identify and delimit audited bounds-unsafe operations. Safe use also needs bounds-preserving interfaces and hardened containers throughout dependencies; this is not complete lifetime safety or an authority/security sandbox. | [D162](#source-d162) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | standard_library | C++23 optional<T> distinguishes engaged and disengaged state. has_value/bool permits testing; value() throws bad_optional_access when empty, while unchecked dereference requires engagement. It does not force callers to branch exhaustively and contains no typed explanation for absence. | [D125](#source-d125) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | standard_library | C++23 expected<T,E> stores either a value or a typed unexpected error; callers inspect engagement and access the appropriate alternative. value() can throw bad_expected_access carrying E, while unchecked observers require the right alternative. expected does not automatically catch exceptions from payload construction or user operations. | [D193](#source-d193), [D206](#source-d206) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | C++23 throw/try/catch transfers control to a matching handler and destroys constructed automatic objects during unwinding in reverse construction order. Unmatched exceptions or an exception escaping a noexcept boundary terminate; unwinding before termination is not universally guaranteed. This is different from returning an expected failure. | [S4](../profiles/cpp.md#source-s4), [S5](../profiles/cpp.md#source-s5) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | unknown | C++23 noexcept classifies whether an exception may escape, not which exception families callers must catch. expected<T,E> instead types returned failures. Neither this language route nor the inspected libhandler API established a checked propagated throws-family contract. B6 needs a named checker/library with indirect-call and FFI rules before inferring one; historical dynamic exception specifications are not that contract. | [D191](#source-d191), [D193](#source-d193), [D173](#source-d173) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | standard_library | C++23 expected<T,E>::and_then invokes the next operation only on success and otherwise forwards the error into the resulting expected with the same E. or_else/transform_error handle other compositions. These are explicit library operations with copy/move constraints, not a language-wide early-return operator or automatic exception conversion. | [D194](#source-d194), [D193](#source-d193) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | language | C++23 distinguishes catchable exception propagation from terminate conditions, including a noexcept escape or an exception escaping object destruction during stack unwinding. A joinable std::thread destructor also terminates. These terminal paths are not a universal recoverable panic mechanism; stack cleanup before termination has specific limits. | [S5](../profiles/cpp.md#source-s5), [D6](#source-d6) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | partial | libhandler's experimental C++ route can interpret an operation yielded at a recovery point and resume the captured continuation with a supplied value. This is not ordinary catch (which unwinds) or a packaged named-restart system. C++ destructor/unwind configuration and scoped/general continuation ownership must be respected; support is explicitly under development. | [D173](#source-d173), [D174](#source-d174), [S4](../profiles/cpp.md#source-s4) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | standard_library | C++23 nested_exception captures the currently handled exception_ptr, and throw_with_nested conditionally wraps an eligible class exception. rethrow_if_nested can traverse the cause. Causality is opt-in; final/non-class/already-derived cases do not receive the same wrapper, and rethrow_nested with no captured exception terminates. | [D192](#source-d192) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | third_party | Boost.Contract supplies preconditions, postconditions and exceptional guarantees checked around function entry/exit. Failure handlers normally terminate but are configurable. User predicates and old-value capture have runtime/resource costs; this is library instrumentation, not C++23 contract syntax or a proof that all callers satisfy preconditions. C++26 (technical work completed March 2026) adds language preconditions/postconditions on function declarations (P2900R14), implemented in GCC 16.1; this C++23-scoped classification does not include them. | [D95](#source-d95), [S20](../profiles/cpp.md#source-s20), [S21](../profiles/cpp.md#source-s21), [S22](../profiles/cpp.md#source-s22) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | third_party | Boost.Contract checks class/static invariants at instrumented public operations, construction and destruction, with configurable entry/exit failure handlers. Direct mutable data-member access does not trigger checks. Declaring invariant() const is not proof of purity or of an invariant holding at every intermediate instruction. | [D95](#source-d95) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | language | C++23 noexcept is part of a function type and constrains whether an exception may leave it; overrides cannot weaken a non-throwing base contract. Enforcement of an escaping exception is termination, not a proof that the body cannot throw internally. It does not restrict mutation, I/O or ambient authority. | [D191](#source-d191), [S5](../profiles/cpp.md#source-s5) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | partial | A C++23 template can preserve the binary throwing effect with noexcept(noexcept(f(args...))); exception specifications also constrain function types and virtual overrides. This abstracts one effect dimension, not a caller's arbitrary I/O/state/effect row. A violated non-throwing boundary terminates rather than dynamically extending the effect set. | [D191](#source-d191), [S5](../profiles/cpp.md#source-s5), [D207](#source-d207) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | partial | libhandler has an experimental C++ implementation of dynamically handled operations with forwarding, scoped/tail and general multi-shot/escaping resumptions. Its README qualifies C++ support and unwind configuration; NORESUMEX can skip destruction. This does not establish a native C++23 effect system or safe arbitrary cross-library stack capture. | [D173](#source-d173), [D174](#source-d174) |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | platform_api | On FreeBSD 14.3 the C-compatible cap_rights_limit API constrains operations through a descriptor value and can only reduce its rights. It is a kernel-checked platform mechanism, not C++23 access control. Other descriptors/ambient authority remain unless separately confined; missing kernel support and invalid rights fail explicitly. | [D175](#source-d175) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | unknown | GCC 15.2 pure/const specify optimizer assumptions, while CBMC assigns clauses constrain modeled writes and can be assumed during replacement. Neither inspected route establishes whole-observable-effect purity for an admitted C++23 subset, including external I/O. B6 must next select a supported checker/model and audit its trusted external specifications before relying on enforced purity. | [D177](#source-d177), [D176](#source-d176), [D9](#source-d9) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | partial | Clang 20.1 DataFlowSanitizer tracks user-applied labels and exposes checks/callbacks that a client can use for a sensitive-data policy. It does not change behavior without client checks; uninstrumented functions, ABI wrappers and force_zero_labels affect coverage. This dynamic mechanism is not a static noninterference theorem for arbitrary C++. | [D190](#source-d190) |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | tooling | CBMC mechanically checks assertions over its modeled C/C++ executions, with explicit unwinding, memory-model and architecture choices; contracts can provide inductive abstractions. The inspected frontend advertises C++98/03/11 modes, not arbitrary C++23 acceptance. Assumed contracts, external-library models, frontend and SAT/SMT machinery are trusted boundaries. | [D9](#source-d9), [D8](#source-d8) |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | language | C++23 co_await uses await_ready/await_suspend/await_resume to suspend without leaving coroutine scopes and later resume. An awaiter determines scheduling and may complete synchronously; the language supplies no universal executor. Allocation and promise/awaiter exception handling are part of the chosen coroutine type's contract. | [D195](#source-d195), [D196](#source-d196) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | standard_library | C++23 future<T> represents shared later result state; get waits, consumes its unique future result and rethrows a stored exception. async can use a new thread or defer according to policy; allocation/thread creation can fail. A future is not by itself an awaitable coroutine, cancellation token or durable result. | [D197](#source-d197), [D198](#source-d198) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | partial | C++23 jthread gives a concrete scope-owned thread: when still joinable its destructor requests stop and joins. This supplies scoped joining for that object, not a general parent/child task tree; moving/detaching changes ownership, and uncooperative children can block scope exit indefinitely. | [D150](#source-d150), [D6](#source-d6) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | standard_library | C++23 stop_source/stop_token communicate a cooperative stop request; jthread passes a token when supported and requests stop before joining at destruction. Work must observe the request or use an interruptible operation. Cancellation does not forcibly stop arbitrary computation, undo effects or guarantee a bounded join. | [D151](#source-d151), [D150](#source-d150) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | standard_library | C++23 future::wait_for/wait_until returns ready, timeout or deferred; a timed wait does not execute a deferred function or cancel its producer. A later wait/get or destruction of an async-associated future may still block. These APIs bound waiting behavior subject to timing rules, not end-to-end work or cleanup duration. | [D197](#source-d197), [D198](#source-d198) |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | third_party | Boost.Fiber fiber_specific_ptr supplies separate context data per fiber, with cleanup on fiber exit in unspecified order. Keeping each fiber's own object avoids a shared mutable context slot; deliberately shared pointees still need synchronization. This does not automatically propagate context into arbitrary std::coroutine tasks or newly created children. | [D200](#source-d200) |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | language | C++23 coroutine state retains parameters/locals across suspension, with caller/resumer transfer and coroutine_handle-based resumption/destruction. This is stackless: arbitrary nested ordinary call stacks are not captured. State may allocate; destroying a non-suspended coroutine is undefined, and referenced objects must outlive their actual uses. | [D195](#source-d195), [D196](#source-d196), [D208](#source-d208) |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | third_party | Boost.Fiber buffered_channel blocks push when its bounded buffer is full; try_push instead returns full. The documented capacity parameter must be a power of two at least two, with capacity-1 usable elements. Closure/timeouts and payload copy/move exceptions are distinct from successful consumption. | [D199](#source-d199) |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | C++23 thread/jthread starts execution sharing process memory; creation and successful joining establish specified synchronization. thread creation can throw system_error, and an uncaught entry exception or destruction of a joinable thread terminates. The fixed N4950 wording is used; later rolling thread-attribute additions are excluded. | [D6](#source-d6), [S5](../profiles/cpp.md#source-s5) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | third_party | Boost.Fiber buffered_channel<T> is a bounded MPMC channel usable across fibers on the same or different threads. Push/pop suspend as needed; close and timed operations report distinct statuses, while payload copy/move can throw. Sending a pointer does not confer ownership or isolate the pointed-to object. | [D199](#source-d199) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | third_party | CAF 1.2.0 documentation defines state-owning actors with a many-writer/single-reader mailbox, typed or dynamic message interfaces and cooperative event-based scheduling. State-based actors update state through handlers; blocking actors have different scheduling. Library confinement is not a C++ raw-pointer sandbox, and shared external objects still need discipline. | [D201](#source-d201) |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | partial | Clang 20.1 GUARDED_BY/REQUIRES annotations statically check possession of named lock capabilities for annotated accesses, assuming a correct runtime lock implementation. They are warnings, with unchecked constructors/destructors and explicit suppression. CAF additionally organizes private actor state, but neither mechanism prevents arbitrary unguarded C++ aliases. | [D189](#source-d189), [D201](#source-d201) |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | C++23 supplies mutex/recursive/timed variants, lock ownership wrappers and condition_variable waits that atomically unlock, wait and relock. Spurious wakeups require a predicate; acquisition can fail, and failure to restore a condition wait's lock postcondition terminates. Synchronization and object lifetimes remain caller obligations. | [D202](#source-d202), [D203](#source-d203) |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | unknown | Clang 20.1 thread-safety annotations warn statically about missing capabilities, but omit constructors/destructors, rely on declared callees/lock implementations and have alias/suppression limits. ThreadSanitizer detects only instrumented executions. These routes did not establish a precise race-free C++23 safe subset; next bind an exclusion theorem/checker subset before B4/B6 scores race prevention. | [D189](#source-d189), [D188](#source-d188) |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | tooling | GCC/libitm provides __transaction_atomic as a C++ extension, with composable nested memory transactions, rollback on conflict and restart of the outer transaction. Nontransactional conflicting accesses remain races; serial/irrevocable paths and progress limits apply. It is outside C++23 and does not make external side effects or persistence transactional. | [D178](#source-d178), [D179](#source-d179) |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | standard_library | C++23 execution-policy algorithm overloads permit parallel element processing; par may also run sequentially, and par_unseq adds vectorization restrictions. Callers must avoid races/deadlocks. Standard-policy element exceptions can terminate, while temporary parallelization allocation failure throws bad_alloc; no backend parallelism or performance guarantee follows from the API. | [D204](#source-d204), [D205](#source-d205), [S5](../profiles/cpp.md#source-s5) |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | third_party | librdkafka exposes C/C++ Kafka clients with explicit acknowledgment, retry, delivery callback and permanent/fatal failure semantics. Network failure and timeout require handling uncertain delivery. Producer idempotence and transactions have specific broker/configuration boundaries, not a guarantee that arbitrary remote application effects execute exactly once. | [D180](#source-d180) |

## F27

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F27.supervision](../detail-features/f27.md#f27supervision) Supervision trees | platform_api | systemd v258 supplies process-level recovery relationships: Upholds restarts inactive/failed dependents subject to rate limits; PartOf propagates stop/restart one way; OnFailure starts configured recovery units. These are explicit host policies, not automatic C++ actor-tree strategies, and direct restart mode can skip failure notifications. | [D186](#source-d186), [D185](#source-d185) |
| [F27.restart_policy](../detail-features/f27.md#f27restart_policy) Bounded restart policies | platform_api | systemd v258 manages C++ service processes using Restart/RestartSec, StartLimitIntervalSec/Burst and configured rate-limit actions. Explicit stops are not ordinary automatic-restart triggers. TimeoutStopSec governs stop escalation to forced termination unless adjusted by documented modes/extensions; killing a process does not prove application cleanup or state repair. | [D185](#source-d185), [D186](#source-d186) |
| [F27.durable_workflow](../detail-features/f27.md#f27durable_workflow) Durable workflows | unknown | Kafka transactions and SQLite persistent structures were inspected, but neither supplies a C++ workflow resumption/history contract. AWS Standard workflows persist execution state; C++ SDK search exposed SFN types, but the detailed binding routes were unavailable and no version-qualified worker/recovery integration was established. RX/LOG next needs that binding plus crash-between-effect-and-checkpoint semantics; ordinary futures are not durable. | [D180](#source-d180), [D183](#source-d183), [D187](#source-d187), [D197](#source-d197) |
| [F27.deterministic_replay](../detail-features/f27.md#f27deterministic_replay) Deterministic recovery replay | tooling | rr records/replays a Linux process group, including relevant nondeterministic inputs, under its CPU/syscall and outside-shared-memory restrictions; execution is effectively single-core. rr pack preserves needed recorded executable files. Replaying a captured binary is not deterministic replay against arbitrary new C++ code or a durable workflow protocol. | [D181](#source-d181), [D182](#source-d182) |
| [F27.idempotency](../detail-features/f27.md#f27idempotency) Idempotent operation support | third_party | librdkafka enable.idempotence activates producer IDs/epochs and per-partition sequence numbers to suppress duplicate log writes on producer retries; incompatible configuration is rejected. This is enforced protocol identity, not advice. It excludes exactly-once consumer effects and arbitrary application retries/new producer identities; transactional configuration is a separate boundary. | [D180](#source-d180) |
| [F27.state_migration](../detail-features/f27.md#f27state_migration) Live state migration | third_party | SQLite documents a transactional 12-step schema/data migration: build a new table, transform/copy rows with INSERT SELECT, reconstruct indexes/triggers/views, validate foreign keys, then commit. Version-specific rename behavior and writable-schema hazards matter. This transforms persistent C++ application data, not live C++ objects, pointers or active frames. | [D184](#source-d184) |
| [F27.self_stabilization](../detail-features/f27.md#f27self_stabilization) Proved self stabilization | unknown | systemd restart/rate-limit policies and SQLite FTS5 rebuild are concrete recovery mechanisms, but neither establishes closure and convergence from a specified set of corrupted application states. No self-stabilizing C++ protocol theorem was qualified. RX must first state fault set, fairness, legitimate states and repair authority, then inspect a matching algorithm proof rather than counting retries. | [D185](#source-d185), [D186](#source-d186), [D183](#source-d183) |
| [F27.reconciliation](../detail-features/f27.md#f27reconciliation) Derived state reconciliation | third_party | SQLite FTS5 integrity-check with rank=1 compares an external-content index to its content table and reports SQLITE_CORRUPT_VTAB on discrepancies. The rebuild command reconstructs the index from authoritative content; contentless indexes cannot use it. This named repair requires trustworthy source rows, invocation and resources, not automatic convergence. | [D183](#source-d183) |

## F28

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | language | C++23 constexpr/consteval and required constant-expression contexts permit constrained compile-time evaluation. Evaluating non-constexpr calls, disallowed lifetime/side-effect operations or core-language undefined behavior prevents a core constant expression; implementation evaluation limits also apply. Ordinary constexpr calls need not execute at compilation. | [D6](#source-d6), [D131](#source-d131) |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | language | C++23 #define substitutes preprocessing tokens through object/function-like macros, argument replacement, stringizing/pasting and rescanning. It does not preserve lexical binding distinctions or guarantee one evaluation of duplicated arguments. | [D238](#source-d238) |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | unknown | GNU macro examples explicitly exhibit introduced-name capture. The inspected ZL paper supplies a historical hygienic extended C-like compiler, not a qualified current C++23 toolchain; WG21 P3294R0 is only a later proposal. Current compatible hygiene support remains unestablished; check a maintained implementation's binding/capture tests before relying on it. | [D211](#source-d211), [D212](#source-d212), [D213](#source-d213) |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | tooling | Clang 20.1.0 plugins run AST-consuming FrontendActions during compilation and can install pragma/attribute handlers. This establishes programmable syntax inspection through native compiler extensions; it is not an ISO procedural-macro interface, stable plugin ABI, or hygienic expansion guarantee. | [D210](#source-d210) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | language | C++23 defaulted comparison operators derive comparison from the class's base/member subobjects in specified order. Required comparisons must be usable or the generated operation can be deleted. This is a concrete built-in derivation family, not general arbitrary-interface derivation from every type. C++26 static reflection (P2996R13) with expansion statements (P1306R5) lets libraries enumerate members at compile time, but no reflection-based derivation contract was inspected. | [D6](#source-d6), [D237](#source-d237), [S21](../profiles/cpp.md#source-s21), [S22](../profiles/cpp.md#source-s22) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | third_party | libgccjit's documented square-function construction builds typed parameters, expressions and blocks, compiles them, then invokes the generated function. Errors prevent successful compilation and the result must outlive use of its code. This C API supplies typed IR staging, not source quotations or proof that generated native code is safe; the inspected 17.0.0 manual is experimental. | [D214](#source-d214), [D215](#source-d215) |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | tooling | Clang 20.1.0 enforces constexpr invocation depth, full-expression evaluation steps and template-instantiation depth; Nix can separately time-limit the builder. These are configurable implementation/tool limits, not an ISO cost model or a complete plugin-memory quota. | [D128](#source-d128), [D209](#source-d209) |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | partial | Nix 2.28.8 can isolate a compiler and its native plugins inside a Linux build sandbox: declared filesystem closure and process/network namespaces. Child processes inside it remain possible; fixed-output fetchers retain network access. This is host tooling, not per-plugin language capabilities. | [D209](#source-d209), [D210](#source-d210) |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | language | C++23 #if/#ifdef/#elif/#else select preprocessing groups from macro/build configuration before ordinary compilation. Feature/header tests are preprocessing mechanisms; discarded groups differ from runtime conditionals. Newer rolling-draft directives are not assumed. | [D6](#source-d6), [D236](#source-d236) |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | third_party | C++23 type_info exposes type identity, not arbitrary field enumeration. Protobuf's full C++ generated-message runtime additionally supplies descriptors for field names/types and reflective access. This establishes opt-in schema-based member reflection; lite runtime and arbitrary unregistered C++ objects are outside that contract. | [S16](../profiles/cpp.md#source-s16), [D242](#source-d242) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | language | C++23 [[attribute]] syntax attaches structured tokens/arguments to permitted constructs, including standard diagnostic metadata and implementation-specific attributes. Unsupported attributes can be ignored; these annotations are not automatically a runtime reflection database or later-standard reflection annotations. | [D6](#source-d6), [D239](#source-d239) |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | tooling | Clang-Repl 20.1.0 ParseAndExecute compiles runtime strings through Clang/LLVM JIT and can call functions in the embedding program. Its native execution shares host authority; the inspected interface is not an untrusted-code sandbox. Parsing/execution errors are reported, not a transactional rollback of earlier side effects. | [D240](#source-d240) |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | third_party | Qt QObject permits dynamic properties to be added/removed and accessed by runtime names through QVariant/property/setProperty; an invalid QVariant removes a dynamic property. This external property map does not alter C++ class layout or make arbitrary native members dynamically named. | [D241](#source-d241) |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | third_party | Protobuf generates C++ messages and serialization behavior from explicit .proto schemas; full runtime descriptors expose fields and types, whereas lite runtime omits general reflection. Schema/runtime/generator compatibility is a provider contract, not serialization of C++ object representation or every private member. | [D242](#source-d242) |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | standard_library | C++23 std::stacktrace captures an approximate current-thread invocation sequence with entry descriptions/source locations where available. Capture can allocate and return empty on initialization failure. It does not guarantee every optimized/inlined/tail-called frame or expose local values; skip/depth controls do not restore eliminated frames. | [D6](#source-d6), [D243](#source-d243), [D244](#source-d244) |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | unknown | clangd offers contextual completion/signature help, and Clang RecoveryExpr retains malformed subtrees and some known types. Neither inspected route establishes a missing-expression hole with expected-type/context semantics; RecoveryExpr explicitly has no C++ semantic meaning. Do not equate error recovery with holes. Reopen on a concrete C++23 hole-provider example and its feedback contract. | [D216](#source-d216), [D217](#source-d217) |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | C++23 file streams provide open/read/write/close and std::filesystem provides paths, directory iteration and operations such as rename with throwing/error_code forms. Host permissions and filesystem behavior still determine authority and failures; the standard library is not a filesystem capability sandbox. Stream flushing is separate from crash durability. | [D247](#source-d247), [D248](#source-d248), [D249](#source-d249) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | third_party | libuv 1.x uv_spawn starts an OS child with explicit arguments, environment, working directory and stdio options; uv_process_kill sends a signal. Spawn can fail, quoting and uid/gid support differ on Windows, and handle closure/exit reaping remain explicit. This is an optional C API, not an ISO subprocess or whole-process-tree ownership contract. | [D250](#source-d250), [D251](#source-d251) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | third_party | Optional libuv 1.x supplies TCP streams/listeners and UDP handles using IPv4/IPv6 socket addresses. Operations report negative errors and asynchronous completion; OS networking permissions and reachability still apply. Handles and requests are not automatically lifetime-safe: close callbacks and retained buffer/request storage must complete before reclamation. | [D252](#source-d252), [D253](#source-d253), [D251](#source-d251) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | third_party | libcurl supplies an optional HTTP client through easy or application-driven multi handles; compiled protocol/TLS/resolver backends determine availability. It is not an HTTP server. GNU libmicrohttpd supplies the separate server callback mechanism examined here, with narrower historical-documentation qualification. | [D254](#source-d254), [D255](#source-d255), [D256](#source-d256) |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | third_party | nlohmann JSON's default model uses signed/unsigned 64-bit integers and double; integers outside those ranges may lose precision as double, while unrepresentable finite numbers cause out_of_range. parse rejects malformed syntax by exception or returns discarded when configured; comments/trailing commas are opt-in. The rolling API treats NUL as EOF unless strict NUL handling is configured. dump emits JSON and by default throws on invalid UTF-8; replacement/ignore are explicit policies. | [D257](#source-d257), [D258](#source-d258), [D259](#source-d259) |
| [F30.database](../detail-features/f30.md#f30database) Database access | third_party | Optional SQLite supplies a concrete embedded engine and C/C++ binding; ODBC 3.x supplies a DBMS-neutral API routed by a Driver Manager to separately installed drivers. Neither is guaranteed by an ISO language implementation. An ODBC interface does not imply a particular driver, engine, SQL dialect or isolation capability is present. | [D260](#source-d260), [D261](#source-d261) |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | standard_library | C++23 chrono separates system_clock/sys_time wall time, steady_clock elapsed time and calendar/time-zone facilities. sys_time measures from 1970-01-01 excluding leap seconds; steady_clock does not decrease or undergo clock adjustment. Named-zone conversion uses separately loaded time-zone data, not an invariant mapping hardwired by the language version. | [D262](#source-d262), [D263](#source-d263), [D264](#source-d264) |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | standard_library | C++23 random engines such as mt19937 are deterministic state machines suitable for reproducible simulation, with distributions layered separately. random_device is intended for nondeterministic values but may employ a random engine when implementation limitations prevent them and can throw on initialization/generation failure. It is not an unconditional cryptographic provider guarantee; OpenSSL RAND_bytes is the separately qualified secret-byte path here. | [D265](#source-d265), [D266](#source-d266) |
| [F30.cryptography](../detail-features/f30.md#f30cryptography) Cryptographic primitives | third_party | OpenSSL 3.5 libcrypto provides EVP encryption, signatures, digests, MACs and KDFs through loaded providers/property queries. The published maintenance policy lists 3.5 LTS through 2030-04-08. Availability does not qualify an algorithm, key lifecycle, FIPS module, target binary or application as secure; legacy/default/FIPS provider selection and every failure result require deliberate deployment policy. | [D267](#source-d267), [D268](#source-d268) |
| [F30.configuration](../detail-features/f30.md#f30configuration) Configuration and environment | third_party | GLib GKeyFile loads INI-like external key/value groups and offers typed getters. get_integer reports absent keys and invalid/out-of-range values through GError; its zero return alone is not validation. Application-required keys, ranges and cross-field constraints must be checked explicitly; loaded configuration does not become a statically valid program record merely by parsing. | [D269](#source-d269), [D270](#source-d270) |
| [F30.logging](../detail-features/f30.md#f30logging) Logging and tracing | third_party | GLib g_log_structured sends key/value fields and priority/domain/message to an application-selected writer; structured_array accommodates length-delimited binary fields. ERROR-level logging is fatal and aborts. A writer returning UNHANDLED does not automatically invoke fallback writers. This is optional structured logging, not an automatic distributed trace context, durability or redaction guarantee. | [D271](#source-d271) |
| [F30.serialization](../detail-features/f30.md#f30serialization) Structured serialization | third_party | Protobuf's C++ generator supplies Message classes with ParseFromString/SerializeToString boolean results. Failed parsing leaves a valid object with unspecified contents. Binary schema evolution depends on field-number/type compatibility and reserving removed numbers; JSON/text pathways have different compatibility constraints. This optional generated-code/runtime protocol is not C++ object layout, ABI stability or permission to mix arbitrary runtime versions. | [D242](#source-d242), [D272](#source-d272) |
| [F30.buffered_io](../detail-features/f30.md#f30buffered_io) Buffered stream IO | standard_library | C++23 istream::read reports extracted bytes through gcount and sets eofbit/failbit on shortage; ostream::write sets badbit on output failure rather than returning a byte count. Exception masks can turn state failures into exceptions. flush calls pubsync and is not durable storage. basic_filebuf::close flushes/unshifts and closes even on failure, returning null or rethrowing after closure; inspect explicit close, not only destruction. | [D273](#source-d273), [D274](#source-d274), [D247](#source-d247) |
| [F30.paths](../detail-features/f30.md#f30paths) Path manipulation | standard_library | C++23 filesystem::path represents native/generic pathname formats with target-sensitive joining and component decomposition. lexically_normal operates on path syntax; it does not resolve symlinks or establish confinement to a directory. A normalized string cannot substitute for filesystem authority and race-resistant traversal checks. | [D275](#source-d275) |
| [F30.directory_walk](../detail-features/f30.md#f30directory_walk) Directory traversal | standard_library | C++23 directory iteration order and visibility of concurrent directory changes are unspecified. recursive_directory_iterator does not follow directory symlinks by default; follow_directory_symlink opts in and skip_permission_denied can skip denied subtrees. Other errors follow the throwing/error_code interface. With cycles the end iterator may be unreachable; there is no implicit visited-set or snapshot promise. | [D249](#source-d249), [D276](#source-d276) |
| [F30.temporary_files](../detail-features/f30.md#f30temporary_files) Temporary files and directories | platform_api | The inspected POSIX/Linux mkstemp path creates a unique O_EXCL file and returns its descriptor with owner-only 0600 permissions subject to umask, or -1/errno. It is usable as an optional platform C API from C++, not a std::filesystem RAII cleanup guarantee. The application must own descriptor closure and pathname unlinking, including failure/exception paths; historical glibc permission behavior differed. | [D277](#source-d277) |
| [F30.atomic_file_replace](../detail-features/f30.md#f30atomic_file_replace) Atomic file replacement | standard_library | C++23 filesystem::rename specifies as-if POSIX rename behavior, including replacing a supported existing target and renaming a symlink itself; platform errors still apply. Linux documents atomic target replacement but EXDEV across mounted filesystems. Neither that name atomicity nor the C++ call promises crash durability: synchronize file data and the containing directory under a target-qualified protocol. | [D248](#source-d248), [D278](#source-d278), [D279](#source-d279) |
| [F30.file_watching](../detail-features/f30.md#f30file_watching) File change notifications | platform_api | Linux inotify reports file/directory events, not a portable lossless change log. Identical unread events coalesce; queue overflow loses events and signals IN_Q_OVERFLOW. Watches are nonrecursive and new-directory races require scanning; remote network-filesystem and mmap modifications have documented blind spots. Consumers must reconcile/rescan cached state, recreate watches when necessary and close the descriptor to release them. | [D280](#source-d280) |
| [F30.cli_arguments](../detail-features/f30.md#f30cli_arguments) Command line parsing | third_party | CLI11's rolling C++11-or-newer API supports add_option/add_flag, non-dash positional names, add_subcommand, validators and generated help. CLI11_PARSE catches ParseError and returns app.exit's status; manual callers must preserve equivalent handling. Help may short-circuit before option values are usable. This is an optional library, not automatic semantic validation of every parsed application setting. | [D281](#source-d281) |
| [F30.subprocess_pipes](../detail-features/f30.md#f30subprocess_pipes) Subprocess streams and lifecycle | third_party | libuv uv_spawn stdio entries map child stdin/stdout/stderr to created pipes or inherited descriptors. Read callbacks own received buffers; write queues retain buffers until completion and expose queued-byte counts, not an automatic application memory bound. Drain stdout/stderr while feeding stdin. Closing pipe/process handles is separate from signaling or waiting for the child; neither implies process-tree cancellation. | [D250](#source-d250), [D282](#source-d282), [D251](#source-d251) |
| [F30.tcp](../detail-features/f30.md#f30tcp) TCP connections and listeners | third_party | libuv uv_tcp_bind plus uv_listen/uv_accept supplies servers; uv_tcp_connect supplies clients. Successful bind does not guarantee listen/connect success. Reads can be partial or zero without EOF, and uv_try_write can write only part; queued write buffers must remain valid until completion callbacks. Keepalive is not an application request deadline. uv_shutdown drains pending writes; uv_close requires callback completion before freeing handle storage. | [D252](#source-d252), [D282](#source-d282), [D251](#source-d251) |
| [F30.udp](../detail-features/f30.md#f30udp) UDP datagrams | third_party | libuv UDP sends/receives datagrams with sockaddr addresses. An undersized receive buffer sets UV_UDP_PARTIAL and discards the remainder; zero bytes with non-null addr denotes an empty datagram, while zero/null means no data. Sender address storage lasts only through the callback. The application owns receive buffers and must budget send queues; UDP supplies no delivery/retry guarantee. | [D253](#source-d253), [D251](#source-d251) |
| [F30.dns](../detail-features/f30.md#f30dns) Name resolution | third_party | libuv getaddrinfo/getnameinfo delegates to the system resolver; hints constrain address families and results are an addrinfo list for application address selection. Resolver/cache policy is not a portable libuv TTL or ordering guarantee. Free results with uv_freeaddrinfo. uv_cancel can cancel a queued resolver request but fails once executing; retain request memory through its eventual callback. | [D283](#source-d283), [D284](#source-d284) |
| [F30.url_processing](../detail-features/f30.md#f30url_processing) URL parsing and encoding | third_party | libcurl CURLU parses URLs and exposes scheme, host, port, path and query; URLENCODE/URLDECODE are explicit flags, and APPENDQUERY joins query text while optionally encoding it. Returned strings need curl_free and the handle needs cleanup. Syntactic acceptance and relative resolution do not authorize the destination; redirect, scheme, resolved-address and credential policy require separate checks. | [D285](#source-d285), [D286](#source-d286) |
| [F30.tls](../detail-features/f30.md#f30tls) TLS connections | third_party | libcurl HTTPS uses its selected TLS backend. Certificate-chain and hostname verification are enabled by default; trust sources differ (Schannel native Windows store, optional Apple SecTrust, or configured CA files/other backend stores). SSLVERSION sets the range; its default minimum became TLS 1.2 in 8.16, subject to stricter backend policy. Build roots, backend, version and verification overrides must be qualified. | [D287](#source-d287), [D288](#source-d288) |
| [F30.http_client](../detail-features/f30.md#f30http_client) HTTP requests | third_party | libcurl easy_perform or multi transfers issue HTTP requests; CURLINFO_RESPONSE_CODE returns the received status (zero before any response), HEADERFUNCTION receives complete non-NUL header lines and WRITEFUNCTION receives body chunks. Intermediate/authentication response headers also appear. HTTP/1, HTTP/2 and HTTP/3 availability is a build/backend question; a completed transfer is not necessarily successful. | [D254](#source-d254), [D255](#source-d255), [D289](#source-d289), [D290](#source-d290), [D291](#source-d291) |
| [F30.http_server](../detail-features/f30.md#f30http_server) HTTP serving | partial | The indexed GNU libmicrohttpd reference documents MHD_start_daemon and an application callback handling URI/method and constructing status/responses. CONNECTION_MEMORY_LIMIT defaults to 32 KiB per connection; CONNECTION_LIMIT and inactivity TIMEOUT are configurable (timeout defaults to zero). NOTIFY_COMPLETED permits request cleanup, not notifications for never-presented requests. Full-page/PDF retrieval failed; current production/security release qualification remains unverified. | [D256](#source-d256) |
| [F30.http_streaming](../detail-features/f30.md#f30http_streaming) HTTP body streaming | third_party | libcurl READFUNCTION supplies upload chunks and WRITEFUNCTION consumes received chunks; callback pause/abort codes control progress. A premature upload EOF can leave the peer waiting. Pause is not a byte cap: the manual's 10 MB multiplexed-buffer example assumes the default flow-control window; larger windows (64 MB example) and automatic decompression can retain more data. Remove active multi handles before easy cleanup; multi cleanup does not replace per-easy cleanup. | [D292](#source-d292), [D291](#source-d291), [D293](#source-d293), [D255](#source-d255) |
| [F30.http_pooling](../detail-features/f30.md#f30http_pooling) HTTP connection reuse | third_party | libcurl reuses easy-handle connections or a multi handle's pool across its concurrent transfers. Completion drains through callbacks; abandoning an incomplete body by removing its handle can force connection closure rather than reuse. MAXAGE_CONN defaults to rejecting reuse after 118 idle seconds, not a scheduled eviction deadline. The application drives multi progress and must bound concurrent handles/retained bodies. | [D254](#source-d254), [D255](#source-d255), [D294](#source-d294), [D295](#source-d295), [D296](#source-d296) |
| [F30.http_timeouts](../detail-features/f30.md#f30http_timeouts) HTTP deadlines and cancellation | third_party | libcurl CONNECTTIMEOUT bounds DNS/connect/handshake and defaults to 300 seconds; TIMEOUT bounds the total transfer, including headers/body and multi queue time, but defaults to zero (unlimited). These are not independent header/body deadlines. Low-speed limits are an alternative but paused transfers are exempt. Multi removal halts that transfer; synchronous resolver backends can still block progress and cancellation is not server-side rollback. | [D297](#source-d297), [D298](#source-d298), [D293](#source-d293), [D255](#source-d255), [D294](#source-d294) |
| [F30.http_redirects](../detail-features/f30.md#f30http_redirects) HTTP redirect policy | third_party | libcurl FOLLOWLOCATION is off by default. Its configured modes (expanded in 8.13) control custom-method handling; POST may become GET for 301/302/303 unless overridden. Redirect protocols and hop counts can be restricted. Authorization/explicit Cookie forwarding is host-limited by default, but other custom headers can leak; UNRESTRICTED_AUTH relaxes protection. Protocol acceptance is not a destination allowlist or DNS-rebinding defense. | [D286](#source-d286) |
| [F30.http_cookies](../detail-features/f30.md#f30http_cookies) HTTP cookie handling | third_party | libcurl's opt-in cookie engine applies domain/path matching; COOKIEFILE loads a jar, COOKIEJAR writes at cleanup. Missing input files can be ignored; jar write failure is only diagnosable through verbose/debug output, not a cleanup error result. Super-cookie rejection requires PSL support; secure localhost is a special case. Persistence permissions and browser-like privacy/consent policy remain application/deployment concerns. | [D299](#source-d299), [D300](#source-d300), [D301](#source-d301) |
| [F30.websockets](../detail-features/f30.md#f30websockets) WebSocket messaging | third_party | libcurl supplies a ws/wss client via HTTP/1 upgrade, callback or connect-only APIs; frames may arrive in pieces and messages may span frames. Applications must bound reassembly. ws_send reports partial consumption and must be retried; callback-context sending can block. Control frames are limited to 125 bytes; close-frame handling/connection cleanup is distinct from abandoning a handle. No server or extension support is inferred. | [D302](#source-d302), [D303](#source-d303), [D255](#source-d255) |
| [F30.csv](../detail-features/f30.md#f30csv) CSV processing | third_party | libcsv's C API incrementally calls field/row callbacks and emits quoted fields with csv_write/csv_fwrite; delimiter/quote and whitespace/terminator policies are configurable. Default parsing is permissive. CSV_STRICT plus CSV_STRICT_FINI is needed to reject an unfinished quoted field at EOF. Check processed byte counts/errors and call fini/free; column counts and field/row memory budgets remain application policy. | [D304](#source-d304) |
| [F30.xml](../detail-features/f30.md#f30xml) XML processing | third_party | libxml2 offers tree and push/SAX parsing. NOENT enables entity substitution and external loads; NO_XXE (2.13+) disables external DTD/entity loading. DTD validation is unsafe for untrusted input; NONET alone is insufficient, especially after built-in network clients were removed in 2.15. The parser amplification factor defaults to 5, not an absolute input/memory/time quota; custom loaders remain authority-bearing. | [D305](#source-d305) |
| [F30.toml](../detail-features/f30.md#f30toml) TOML processing | third_party | toml++ supplies C++17 parsing and formatting for TOML 1.0, with unreleased-feature support opt-in in the inspected rolling README. A typed node/table/array/value model includes int64 and strings; callers check the expected type instead of assuming a schema. Exception support is configurable, so build mode determines error handling. The stream formatter is an emitter, not a promise to preserve original source formatting. | [D306](#source-d306) |
| [F30.compression](../detail-features/f30.md#f30compression) Compression streams | third_party | zlib 1.3.1 deflate/inflate streams support zlib, raw DEFLATE and gzip wrappers through Init2 options. Caller-provided avail_in/avail_out bounds each call, not total decompressed output or CPU; the application must enforce cumulative budgets. Handle DATA/MEM/STREAM errors, finish streams and call End to free state. inflate stops at one gzip member; concatenated members require explicit reset/continued processing. | [D307](#source-d307) |
| [F30.archives](../detail-features/f30.md#f30archives) Archive processing | third_party | libarchive's C API reads entries, writes streaming archives and can extract through archive_write_disk. SECURE_NOABSOLUTEPATHS, SECURE_NODOTDOT and SECURE_SYMLINKS are opt-in; default extraction can overwrite existing objects and does not enable those guards. SAFE_WRITES stages individual files but is not a whole-archive transaction. Count entries/output bytes and restrict filesystem authority separately; secure flags do not establish a decompression/time sandbox. | [D308](#source-d308), [D309](#source-d309) |
| [F30.database_driver_api](../detail-features/f30.md#f30database_driver_api) Database driver interfaces | third_party | ODBC 3.x exposes driver-neutral connection/query workflows; SQLBindParameter, SQLExecDirect or SQLPrepare/SQLExecute reach a DBMS-specific driver through a Driver Manager. Drivers implement their engine's capabilities rather than acquiring missing features from ODBC. Driver installation, connection credentials, result/diagnostic handling and provider-specific transaction/cancellation semantics remain separate qualifications. | [D261](#source-d261), [D310](#source-d310) |
| [F30.embedded_database](../detail-features/f30.md#f30embedded_database) Embedded database access | third_party | SQLite 3 is an optional in-process engine with open/prepare/bind/step/finalize/close C/C++ APIs. Query sqlite3_libversion/sourceid rather than infer the loaded engine from headers. It admits multiple readers but one writer; journal/thread/build choices matter. Unfinalized statements can make close return BUSY and leave the connection open; close_v2 defers deallocation until children finish. | [D260](#source-d260), [D311](#source-d311), [D312](#source-d312), [D313](#source-d313) |
| [F30.database_transactions](../detail-features/f30.md#f30database_transactions) Database transaction APIs | third_party | SQLite BEGIN/COMMIT/ROLLBACK has deferred/immediate/exclusive modes; COMMIT can return BUSY while leaving the transaction active. Separate connections are serializable except shared-cache plus read_uncommitted; WAL readers see snapshots. interrupt acts at the earliest opportunity and may lose a race with completion; interrupted INSERT/UPDATE/DELETE inside an explicit transaction rolls that transaction back. Journal OFF invalidates normal rollback assumptions. | [D313](#source-d313), [D314](#source-d314), [D315](#source-d315) |
| [F30.monotonic_clock](../detail-features/f30.md#f30monotonic_clock) Monotonic elapsed time | standard_library | C++23 steady_clock time points cannot decrease as physical time advances, advance at a steady rate and are not adjusted. This is the elapsed-time choice rather than system_clock. The inspected contract does not establish a portable epoch shared across processes or how a particular implementation accounts for system suspension; target qualification remains necessary for those uses. | [D263](#source-d263) |
| [F30.calendar_timezones](../detail-features/f30.md#f30calendar_timezones) Calendar and time zone conversion | standard_library | C++23 chrono time_zone converts local and system time using the loaded IANA-style tzdb. local_info distinguishes unique, nonexistent and ambiguous local times: plain to_sys throws for gaps/folds, while choose::earliest/latest selects a fold mapping and the choice overload maps a gap to its transition boundary. Record tzdb.version; loading/reloading can fail and the language release does not pin deployed zone rules. | [D264](#source-d264) |
| [F30.secure_random](../detail-features/f30.md#f30secure_random) Cryptographic random bytes | third_party | OpenSSL 3.5 RAND_bytes/RAND_priv_bytes provide CSPRNG bytes, with context/provider selection in the _ex forms and separate private DRBG by default. Supported major targets seed from OS entropy; absent/failed entropy puts the generator in an error state. Check 1 for success, -1 for unsupported method, or 0 for failure; never substitute simulation PRNG output silently. | [D266](#source-d266) |
| [F30.hashing](../detail-features/f30.md#f30hashing) Checksums and cryptographic digests | third_party | zlib 1.3.1 supplies CRC32/Adler32 running checksums; OpenSSL 3.5 EVP fetch/Init/Update/Final supplies cryptographic digests such as SHA-256. Fetch may return NULL and digest operations report failure; updating/finalizing after failed initialization is invalid. A checksum detects accidental corruption, and an unkeyed digest does not authenticate a sender or implement password hashing; MAC/KDF APIs are separate. | [D307](#source-d307), [D316](#source-d316), [D267](#source-d267) |
| [F30.metrics](../detail-features/f30.md#f30metrics) Metrics instrumentation | third_party | prometheus-cpp's C++17 library supplies registry-backed counter, gauge and histogram families with label sets. Its example increments a counter to aggregate events; each unique label set is another resource-consuming series, not an automatically bounded dimension. Pull export uses Exposer/CivetWeb, optional push uses libcurl and compression uses zlib. Export transport and backend rate/aggregation policy are separate from recording values; applications retain registry ownership and control cardinality. | [D317](#source-d317), [D318](#source-d318) |

## F31

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | Conan 2.33 resolves a dependency graph from recipes, profiles, settings and options, then installs matching binaries or builds according to policy. It supports C/C++ packages; this is an external provider, not an ISO-mandated universal resolver. Unavailable packages or incompatible settings can fail installation. | [D219](#source-d219) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | tooling | Conan 2.33 lockfiles record selected dependency versions and recipe revisions. Strict resolution rejects missing requirements; conditional configurations need their own captured coverage or a merged lock. Partial locks intentionally relax this. This replays recipe resolution, not all binary revisions, compiler inputs or bit-identical outputs. | [D218](#source-d218) |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | tooling | CMake 4.4.4 add_subdirectory processes related source directories in a shared configured build, with selectable binary directories. This is explicit target/build organization, not automatic dependency version unification, lockfile resolution or a language-level package workspace. | [D224](#source-d224) |
| [F31.reproducible_build](../detail-features/f31.md#f31reproducible_build) Reproducible build support | tooling | Reproducible Builds guidance requires fixed source, build instructions and toolchain/environment, then byte-identical artifact comparison. Control timestamps, archive order/ownership/permissions and other embedded environment data; SOURCE_DATE_EPOCH only helps cooperating tools. Conan locks or compiler-cache hits alone do not establish reproducibility. | [D220](#source-d220), [D221](#source-d221), [D222](#source-d222) |
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | tooling | Nix 2.28.8 requires trusted signatures for non-content-addressed imported store paths by default; content-addressed objects use their content identity. Trusted-store overrides and key configuration affect this boundary. Integrity establishes trusted bytes, not harmless compiler plugins or dependency behavior. | [D209](#source-d209) |
| [F31.offline_build](../detail-features/f31.md#f31offline_build) Offline builds | partial | Conan --no-remote resolves only from the cache; missing inputs fail, but arbitrary recipes may still access the network. A Nix ordinary Linux sandbox denies build-process networking once inputs are present; fixed-output fetchers are an exception. Fully offline operation therefore needs both cached inputs and an externally enforced network policy. | [D219](#source-d219), [D209](#source-d209) |
| [F31.vulnerability_audit](../detail-features/f31.md#f31vulnerability_audit) Dependency vulnerability auditing | tooling | Conan 2.33's experimental audit scan checks known advisory matches for the configured dependency graph, including transitive dependencies and selected build/host contexts. Audit list does not traverse transitive dependencies. Provider coverage, names/versions and severity policy bound the result; a clean report is not proof of no vulnerability. | [D223](#source-d223) |
| [F31.build_sandbox](../detail-features/f31.md#f31build_sandbox) Build sandboxing | tooling | Nix's enabled Linux build sandbox exposes declared store dependencies and configured paths, with private namespaces. Disable fallback when sandbox creation must fail closed. Fixed-output network access and administrator-configured extra paths are explicit exceptions; ordinary builds outside Nix gain no such protection. | [D209](#source-d209) |

## F32

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | tooling | clang-format 20.1.0 formats C/C++ using predefined styles or .clang-format configuration, including selected ranges or files. Pin the formatter version and configuration for repeatable formatting; ISO C++ supplies no single canonical layout. | [D227](#source-d227) |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | tooling | clang-tidy 20.1.0 diagnoses configured style, interface-misuse and static-analysis issues beyond type errors; a compile database or explicit options gives parsing context. Checks may be disabled or suppressed and cannot establish absence of undefined behavior or general correctness. | [D245](#source-d245) |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | tooling | CMake/CTest 4.4.4 registers named executable tests via add_test with testing enabled, lists the resulting test set using --show-only=json-v1, and executes/selects tests with result reporting. Registration or framework adapters provide discovery; CTest does not discover arbitrary source functions by itself. | [D234](#source-d234), [D235](#source-d235) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | tooling | RapidCheck generates C++ test inputs and shrinks failing cases according to its generators/shrinkers, with framework adapters and stateful command testing. A shrunk case is minimal only relative to the shrink strategy; neither a finite successful run nor C++11 compatibility examples prove all behaviors or current toolchain support. | [D246](#source-d246) |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | tooling | LLVM 20.1.0 libFuzzer uses execution coverage to mutate a corpus and exercise an LLVMFuzzerTestOneInput harness; sanitizer instrumentation can expose failures. Inputs, state reset, termination/resource limits and reproducibility remain harness responsibilities. Found counterexamples are evidence; unexplored paths remain unproved. | [D228](#source-d228) |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | tooling | GDB supports breakpoints/watchpoints and execution control, with source/variable inspection when target debug information permits. Optimized code can reorder execution or eliminate variables and frames; source-level fidelity is not guaranteed. This is an external debugger, not a language introspection privilege. | [D225](#source-d225), [D226](#source-d226) |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | tooling | Valgrind Massif measures heap usage with allocation-site trees for malloc/new and optional stack profiling. Its snapshots and modeled allocator overhead are instrumented resource measurements, not native wall-clock benchmarks or exact internal allocator accounting. Platform/tool support and workload selection remain prerequisites. | [D231](#source-d231) |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | tooling | clangd supplies C/C++ Language Server Protocol completion, navigation, hover and diagnostics. Accurate compile commands and index state matter; some template diagnostics and macro/disabled-code rename cases are limited. This is a supported editor service, not a promise that every client exposes every capability. | [D230](#source-d230), [D216](#source-d216) |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | partial | GCC 15.2.0 emits SARIF 2.1.0 diagnostics; the schema defines rule identifiers and line/column units and boundaries. Consumers must read columnKind and compiler version, not parse localized prose. Legacy GCC JSON is deprecated; a unique stable identifier for every error across compiler releases was not established. | [D232](#source-d232), [D233](#source-d233) |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | tooling | ccache 4.11.3 reuses compilation outputs using hashes of tracked compiler/options, source and include/preprocessor inputs; invalidation is bounded to those inputs. Direct mode cannot detect a newly appearing header that was previously unused, and depend mode with -MMD ignores system-header changes. It is translation-unit result caching, not guaranteed subexpression recompilation. Sloppiness options can omit additional dependencies and yield stale results; no speedup is asserted. | [D229](#source-d229) |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | tooling | Clang-Repl 20.1.0 provides incremental C++ read/evaluate/print using Clang and LLVM JIT, with value printing and library integration. It is a tool-specific interactive extension/workflow, not a required ISO shell, isolated execution boundary or benchmarked performance claim. | [D240](#source-d240) |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | tooling | Clang 20.1.0 lowers implemented C++ features through LLVM IR to target machine-code objects and linked native images. This is compiler/target support, not a guarantee that every C++23 program works everywhere. The inspected GCC-compatible POSIX-like toolchain also requires a linker and appropriate C++ ABI/standard-library runtimes. | [D319](#source-d319) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | tooling | Clang-Repl 20.1.0 incrementally compiles C++ through Clang into LLVM IR, then uses LLVM JIT machinery to execute native code. Despite its interpreter label, this execution route is JIT compilation. Available dialect features, libraries and targets follow this implementation, not an ISO C++ runtime guarantee. | [D240](#source-d240) |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | tooling | Clang 20.1.0 can emit LLVM bitcode; lli 20.1.0 executes it via JIT or interpreter. This is a defined implementation IR/runtime boundary, not a language-standard VM or portable sandbox. lli runs host-architecture input; changing a target triple does not make it an emulator. | [D319](#source-d319), [D321](#source-d321) |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | tooling | Emscripten's inspected 6.0.12-git development documentation maps emcc/em++ builds to Wasm with JavaScript host glue or standalone WASI output. Standalone modules require _start or _initialize before other calls. Target libraries must be rebuilt; browser/Node/WASI host services and configuration constrain deployment. Native dependencies are not automatically portable. | [D322](#source-d322) |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | tooling | Clang 20.1.0 selects a target using -target plus CPU/FPU/ABI options, with target headers, libraries, binutils and sysroot supplied separately. Host compilation can therefore produce another target's artifacts. A successful build does not qualify execution, ABI compatibility, device services or performance on that target. | [D320](#source-d320) |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | tooling | GCC 15.2 -static can link runtime dependencies into a native executable on supporting targets. -static-libstdc++ freezes only that library, not every dependency; C++ exception/support routines remain necessary. -static-pie can avoid a dynamic linker where supported, but does not remove target OS, startup or ABI requirements. | [D323](#source-d323) |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | tooling | Clang-Repl 20.1.0 explicitly exposes clangInterpreter as an embeddable library that incrementally consumes and executes C++ code in an existing application. LLVM/JIT and compatible runtime libraries are host dependencies. This is in-process compiler service availability, not a stable C embedding ABI or isolation from evaluated code. | [D240](#source-d240) |
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | platform_api | A C-facing DLL interface can use extern "C" linkage with Microsoft import/export declarations and the documented Windows x64 calling convention. Compatible C parameter/return representations make that boundary callable without exposing arbitrary C++ classes. C linkage alone does not stabilize C++ layouts, exceptions, allocator ownership or cross-platform binary compatibility. | [D324](#source-d324), [D325](#source-d325) |
| [F33.gpu](../detail-features/f33.md#f33gpu) GPU execution | tooling | Clang 20.1.0 supports OpenMP target offloading to NVIDIA/AMD GPUs with the relevant compiler/runtime target support. CUDA-device restrictions include unsupported cancellation, trivial-type-only user reductions and sequential inner parallel regions. Data-sharing mode changes programmer obligations. This is a supported offload subset, not migration of arbitrary host code or a speed guarantee. | [D326](#source-d326) |
| [F33.interpreter](../detail-features/f33.md#f33interpreter) Source or intermediate interpreter | tooling | LLVM 20.1.0 lli -force-interpreter=true evaluates LLVM bitcode without JIT native compilation, providing an IR interpretation route for Clang-generated input. Source-to-IR translation is still needed. It is host-architecture execution, not arbitrary target emulation; external libraries and target-dependent operations remain constraints. | [D321](#source-d321) |

## F34

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F34.semantic_edits](../detail-features/f34.md#f34semantic_edits) Checked semantic edits | partial | clangd supplies semantic rename and diagnostics; the beta MCP Language Server exposes rename_symbol and diagnostics separately for C/C++. Some editors preview rename edits, but the inspected integration does not enforce validation before acceptance. Macro/template/index limitations prevent treating these tools as an automatically sound project-wide edit transaction. | [D216](#source-d216), [D337](#source-d337) |
| [F34.transactional_edits](../detail-features/f34.md#f34transactional_edits) Transactional edits | partial | LSP 3.17 combines version-addressed TextDocumentEdit with negotiated WorkspaceEdit failure handling. A transactional client promises all-or-none application; textOnlyTransactional excludes resource operations, abort retains earlier operations, and undo is best effort. These are concrete protocol contracts, but no inspected C/C++ client configuration establishes atomic expected-state application end to end. | [D327](#source-d327), [D328](#source-d328) |
| [F34.stable_identity](../detail-features/f34.md#f34stable_identity) Stable semantic identity | partial | clangd symbolInfo separates display name/container from a clang USR and opaque symbol ID. libclang USRs identify entities across translation units rather than merely matching display names. The inspected API does not establish identity continuity through arbitrary rename, move, signature or compiler-version changes; such cross-edit stability needs qualification. | [D329](#source-d329), [D330](#source-d330) |
| [F34.bounded_context](../detail-features/f34.md#f34bounded_context) Bounded semantic context | partial | The tang-hi clangd MCP bridge accepts reference/context limits; inspected analyzer loops stop at the requested result count. Returned lists have no explicit completeness/truncation envelope in these paths, and upstream LSP queries occur before truncation. Thus bounded returned references are not complete context, a byte/token bound, or bounded query work. | [D331](#source-d331), [D332](#source-d332), [D333](#source-d333) |
| [F34.authority_separation](../detail-features/f34.md#f34authority_separation) Agent authority separation | tooling | VS Code's inspected agent host documentation separates tool proposals from configured approval: Manual permissions consult tool/URL/terminal rules, and individual tools can require confirmation. This can govern C/C++ MCP workflows. Allow-all/Autopilot bypass prompts; approval is distinct from sandboxing, and terminal command matching is explicitly not a security boundary. | [D334](#source-d334), [D332](#source-d332) |
| [F34.replayable_evidence](../detail-features/f34.md#f34replayable_evidence) Replayable change evidence | tooling | Multi-SWE-bench provides a concrete C/C++ patch-evaluation workflow: patch JSONL plus dataset/environment configuration feed a containerized harness that emits final_report.json and logs. A proposed patch can carry these rerun inputs and results. Retain exact dataset/image/configuration revisions; reports are test evidence, not proofs, and fuzzy patch overrides change the evaluated procedure. | [D336](#source-d336) |
| [F34.freshness_checks](../detail-features/f34.md#f34freshness_checks) Stale evidence rejection | partial | LSP 3.17 TextDocumentEdit supplies a document version for clients to check before applying edits; clangd can force diagnostics for a specified document revision. These provide local freshness mechanisms, not a demonstrated whole-workspace acceptance gate. Neither inspected contract binds evidence to all headers, generated files, compiler flags or external dependencies. | [D328](#source-d328), [D329](#source-d329) |
| [F34.provider_independence](../detail-features/f34.md#f34provider_independence) Provider independent agent interfaces | tooling | The experimental schuay clangd MCP bridge explicitly connects Claude or Gemini through MCP to the same LSP-backed C/C++ tools. Its agent-facing tool contract is therefore not intrinsically one model vendor's API. Pin the bridge and clangd configuration; model-neutral transport does not imply equal model quality, complete indexing or stable experimental APIs. | [D338](#source-d338) |
| [F34.ai_task_evaluation](../detail-features/f34.md#f34ai_task_evaluation) Executed AI task evaluations | tooling | Multi-SWE-bench's inspected 2025 study measures C++ issue-repair correctness and cost under specified agents/models. MagentLess/Claude-3.5-Sonnet reports 3.88% resolved and $0.3280 average cost for C++ in Tables 4 and 8. Test oracles and repository selection limit interpretation; this is not current pricing, local reproduction or a causal comparison of language design. | [D335](#source-d335) |
| [F34.recovery](../detail-features/f34.md#f34recovery) Recoverable agent tool state | unknown | No tested bounded recovery contract was established for the inspected C/C++ derived tooling state. clangd documents background-index crashes that can recur after restart; the MCP bridge's canned-response tests do not qualify corrupted-index recovery. A separate fixed-release serialization/background-index test-source route was unavailable. Inspect fault-injection recovery-to-clean-state evidence before relying on recovery; this is not ecosystem-wide absence. | [D339](#source-d339), [D338](#source-d338) |

## Source D3

[C++ working draft: function call](https://eel.is/c++draft/expr.call)

Inspected: Direct function calls and parameter initialization; only established C++20/23 behavior used.

Limits: Targeted documentary review; no new execution.

## Source D4

[C++ working draft: selection statements](https://eel.is/c++draft/stmt.select)

Inspected: if/else and switch; no later draft-only facility claimed.

Limits: Targeted documentary review; no new execution.

## Source D5

[C++ working draft: return statement](https://eel.is/c++draft/stmt.return)

Inspected: Returning control and results from a function; no later draft-only facility claimed.

Limits: Targeted documentary review; no new execution.

## Source D1

[Sequence containers](https://eel.is/c++draft/sequences)

Inspected: array/vector/deque/list/forward_list representations and iterator categories; exclude later constexpr additions.

Limits: Targeted documentary review; no new execution.

## Source D2

[Iteration statements](https://eel.is/c++draft/stmt.iter)

Inspected: while/do/for/range-for, nested scopes and condition lifetimes; no newer progress-rule claim.

Limits: Targeted documentary review; no new execution.

## Source D6

[C++23 working draft N4950: bindings and control flow](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2023/n4950.pdf)

Inspected: 2023-05-10 fixed draft: 6.4.3 block scope, 6.5.3 unqualified lookup, 6.7.4 indeterminate values, 6.9.1 execution and 6.9.2.3 progress; 7.6.1.3 calls, 7.6.14-16 logical/conditional, 7.6.19 assignment; 8.1-8.8 statements/jumps/initialization; 9.2.6 constexpr, 9.2.9.2 cv-qualifiers, 9.4.4 references.

Limits: Public working draft, not final ISO text or compiler conformance. No later erroneous-value or trivial-infinite-loop revisions imported. Selected clauses, not an entire-standard review.

## Source D7

[Clang 20.1.0 attribute reference: musttail](https://releases.llvm.org/20.1.0/tools/clang/docs/AttributeReference.html#musttail)

Inspected: musttail guarantee even without optimization; similar signatures, calling conventions, trivial destruction, ended local lifetimes and the virtual-thunk caveat.

Limits: Compiler extension, not a C++23 tail-call guarantee. No target/compiler execution.

## Source D8

[CBMC loop contracts](https://diffblue.github.io/cbmc/contracts-loops.html)

Inspected: 2026-10-03 rolling documentation: --apply-loop-contracts, invariant/assigns/decreases obligations, binary-search proof and nested-loop havoc counterexample.

Limits: External proof tooling; worked examples are C-style. C++ frontend scope is qualified separately by D9; not a proof of arbitrary C++23 or a pinned installed release.

## Source D9

[CBMC manual: C/C++ frontend and verification boundary](https://diffblue.github.io/cbmc/man/cbmc.html)

Inspected: 2026-10-03 rolling manual: source/GOTO workflow, bounded checking and C++ frontend options --cpp98/--cpp03/--cpp11 (default cpp98).

Limits: These named modes are not evidence of general C++23 acceptance; no installed version or execution qualified.

## Source D10

[GCC 15.2 warning options: uninitialized paths](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Warning-Options.html)

Inspected: -Wuninitialized, -Wmaybe-uninitialized and -Werror; branch-path and C++ member-initializer examples, optimization dependence and omitted/eliminated-use limits.

Limits: Optional diagnostics, not mandatory C++ definite assignment or complete detection; no compiler execution.

## Source D11

[C++ Core Guidelines ES.76: nested-loop exit construction](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#es76-avoid-goto)

Inspected: 2026-06-14 living edition: ES.76 forward goto finished after nested for loops and ES.77 break/continue distinctions.

Limits: Primary design guidance and worked construction, not normative semantics; legality and cleanup rules separately checked in N4950.

## Source D12

[ISO C++ publication identity](https://www.iso.org/standard/83626.html)

Inspected: ISO/IEC 14882:2024 publication identity checked on 2026-10-03.

Limits: Bibliographic metadata only; fixed N4950 supplies the inspected semantics, not purchased final text.

## Source D13

[C++23 fixed working draft N4950: products, collections and algorithms](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2023/n4950.pdf)

Inspected: Fresh selected [dcl.struct.bind], [dcl.enum], [class.mem]/copy, [tuple], [variant]/visit, container/associative/unordered requirements, array/deque/forward_list/list/vector, span/mdspan, priority_queue and algorithm find/fill/generate/unique/sort/stable_sort/partial_sort_copy/nth_element/binary-search/partition clauses.

Limits: 2023-05-10 working draft, not purchased ISO/IEC 14882:2024 or later rolling/C++26 semantics. Only selected relevant clauses; sequential algorithm cost/failure claims unless expressly noted. No compiler execution.

## Source D14

[Boost.Intrusive usage and lifetime guide](https://www.boost.org/doc/libs/latest/doc/html/intrusive/usage.html)

Inspected: Base/member hook constructions, user-owned objects, multiple hooks, destruction order and dangling-lifetime counterexamples.

Limits: Rolling latest guide inspected 2026-10-03 after pinned 1.89 usage route failed; not a pinned installed Boost release or cross-ABI qualification.

## Source D15

[immer persistent vector containers](https://sinusoid.es/immer/containers.html)

Inspected: vector structural sharing, old-version-preserving push_back/set/update examples, may-allocate statements, invalid set index and 'effective' versus amortized complexity.

Limits: Site labels itself immer 0.0.0; inspected 2026-10-03, not a qualified release/compiler. External dependency; no measured costs or memory-policy audit.

## Source D16

[Solodkyy, Dos Reis and Stroustrup: Open Pattern Matching for C++](https://www.stroustrup.com/OpenPatternMatching.pdf)

Inspected: GPCE 2013 paper, sections 2, 3.1-3.5: constructor/variable/guard/disjunction patterns, explicit bindings through members/accessors, cartesian/polar computed views and Match dispatch.

Limits: Historical C++11 library design/implementation evidence, not C++23 core syntax or a current toolchain benchmark. Exact identical-binding-set/failed-branch rollback contract not established.

## Source D17

[Mach7 owner repository](https://github.com/solodon4/Mach7)

Inspected: README nested lambda-term patterns, bindings and tagged-union examples; advertised header-only design and old compiler/CI matrix.

Limits: Rolling master inspected 2026-10-03; historical compiler matrix includes failures and does not qualify current C++23 compilers. Two raw guard/combinator file routes failed; primary paper supplied bounded mechanism evidence.

## Source D18

[GCC 15.2 libstdc++ list representation](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/libstdc%2B%2B/api/a07093.html)

Inspected: Detailed Description: doubly linked circular nodes, bidirectional traversal and allocated List_node<T> ownership.

Limits: Implementation documentation, not normative ABI for all vendors; no runtime execution.

## Source D19

[libstdc++ forward_list representation](https://gcc.gnu.org/onlinedocs/libstdc%2B%2B/latest-doxygen/a04750.html)

Inspected: Detailed Description: singly linked nodes, forward/non-random-access traversal and insert/delete behavior.

Limits: Rolling latest Doxygen inspected 2026-10-03, not a pinned installed compiler. Standard-library API; implementation used only to establish concrete linked representation.

## Source D20

[ICU UTF-8 safe iteration](https://unicode-org.github.io/icu-docs/apidoc/released/icu4c/utf8_8h.html)

Inspected: U8_NEXT and U8_NEXT_OR_FFFD: byte offsets, length precondition, illegal-sequence negative sentinel versus replacement.

Limits: Generated API labelled ICU 78.3; inspected stable macros, not draft macro additions.

## Source D21

[ICU boundary analysis](https://unicode-org.github.io/icu/userguide/boundaryanalysis/)

Inspected: Character/grapheme boundaries and UAX 29; C ubrk_open and C++ createCharacterInstance; locale tailoring.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. Unicode/data identity separately from ICU 78 release.

## Source D22

[ICU 78 release and Unicode data versions](https://blog.unicode.org/2025/10/icu-78-released.html)

Inspected: ICU 78 release announcement: Unicode 17 and CLDR 48.

Limits: Release-family identity; rolling user guides/API pages inspected separately; not an installed ICU audit.

## Source D23

[ICU explicit normalization](https://unicode-org.github.io/icu/userguide/transforms/normalization/)

Inspected: Normalizer2 normalization/quick-check and NFC/NFD/NFKC/NFKD forms; C/C++ API availability since ICU 4.4.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification.

## Source D24

[ICU named-locale collation APIs](https://unicode-org.github.io/icu/userguide/collation/api.html)

Inspected: Collator::createInstance/ucol_open, locale/language-tag selection, strengths and locale fallback.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. Named data version taken from ICU 78 release, not inferred from OS locale.

## Source D25

[ICU character-set converter policies](https://unicode-org.github.io/icu/userguide/conversion/converters.html)

Inspected: Named converter creation, stateful buffer/flush handling, UErrorCode and STOP/SUBSTITUTE/SKIP/ESCAPE callbacks; default substitution and default-ignorable exception.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification.

## Source D26

[libsodium binary/text helpers](https://libsodium.gitbook.io/doc/helpers)

Inspected: Hexadecimal encoding/decoding and base64 variants; size formulas, ORIGINAL/URLSAFE padding variants, ignore/end pointers and 0/-1 decoding results.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. Helpers only; no cryptographic or constant-time qualification transferred to unrelated operations.

## Source D27

[GMP integer import/export layout](https://gmplib.org/manual/Integer-Import-and-Export)

Inspected: mpz_import/mpz_export word count/order/size/endian/nails; unsigned magnitude; caller-provided versus allocated output; zero-count behavior.

Limits: GNU MP 6.3.0; integer magnitude format, not a general structure serializer; buffer capacity remains caller responsibility.

## Source D28

[GMP allocation failure contract](https://gmplib.org/manual/Custom-Allocation)

Inspected: Custom allocation functions cannot return NULL; out-of-memory must terminate, longjmp/C++ exception recovery has undefined results.

Limits: GNU MP 6.3.0 manual; first URL fetch timed out, linked .html route resolved to readable same section.

## Source D29

[GMP C++ wrappers](https://gmplib.org/manual/C_002b_002b-Interface-General)

Inspected: gmpxx.h, mpz_class/mpq_class, linkage and get_mpz_t/get_mpq_t C interface access; expression intermediates.

Limits: GNU MP 6.3.0; wrapper availability does not change underlying fatal allocation policy.

## Source D30

[GMP arbitrary-precision integer interface](https://gmplib.org/manual/Integer-Functions)

Inspected: mpz_t integer functions, initialization/lifetime and arithmetic API groups.

Limits: GNU MP 6.3.0 manual; library mechanism, no installation or measured cost.

## Source D31

[GMP storage management](https://gmplib.org/manual/Memory-Management)

Inspected: mpz_t/mpq_t automatic storage growth, non-shrinking retained allocation and explicit clear/reallocation.

Limits: GNU MP 6.3.0 manual; resource policy read with Custom Allocation.

## Source D32

[GMP exact rational interface](https://gmplib.org/manual/Rational-Number-Functions)

Inspected: mpq_t canonical form and arithmetic; assignment versus arithmetic canonicalization responsibilities.

Limits: GNU MP 6.3.0 manual; callers must respect nonzero denominator/canonical form.

## Source D33

[Clang elementwise saturation builtins](https://releases.llvm.org/20.1.0/tools/clang/docs/LanguageExtensions.html)

Inspected: Elementwise builtins section: integer scalar/vector add_sat/sub_sat, representable endpoint clamping, excluded bool/enumeration types.

Limits: Clang 20.1.0 extensions; documentation calls this area work in progress. No ISO or machine-instruction portability promise.

## Source D34

[GCC vector extensions](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Vector-Extensions.html)

Inspected: vector_size lane layout, arithmetic/bitwise operations, no integer promotions, target synthesis, bounds and excessive vector shifts.

Limits: GCC 15.2 extension for C/C++; target may synthesize narrower modes, no guaranteed hardware SIMD or measured speed.

## Source D35

[WG21 byte type synopsis](https://eel.is/c++draft/cstddef.syn)

Inspected: std::byte underlying unsigned char and separate bitwise operations; no text encoding.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D36

[WG21 arbitrary character-unit strings](https://eel.is/c++draft/basic.string.general)

Inspected: Arbitrary char-like sequence, contiguous storage, size and terminal zero; not a UTF validation invariant.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D37

[WG21 string specializations](https://eel.is/c++draft/string.syn)

Inspected: string/u8string/u16string/u32string/wstring aliases and their char types; only established aliases inspected.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D38

[WG21 formatting functions](https://eel.is/c++draft/format.functions)

Inspected: format/vformat and format_to interfaces, argument/format-string separation and optional locale.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D39

[WG21 standard format specifications](https://eel.is/c++draft/format.string.std)

Inspected: Replacement-field width/precision/type grammar; numeric argument references, not arbitrary source expression evaluation.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23. No later Unicode width-data or constexpr expansion inferred.

## Source D40

[WG21 format error reporting](https://eel.is/c++draft/format.err.report)

Inspected: format_error for invalid runtime format, formatter/iterator exceptions propagated, allocation exception policy.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D41

[WG21 regex grammars](https://eel.is/c++draft/re.synopt)

Inspected: ECMAScript default and POSIX grammar flags/collation selection.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D42

[WG21 regex error conditions](https://eel.is/c++draft/re.err)

Inspected: error_space/error_complexity/error_stack conditions; implementation preset complexity level.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23. Not a portable numeric match budget or linear-time algorithm.

## Source D43

[WG21 string_view operations](https://eel.is/c++draft/string.view.ops)

Inspected: substr(pos,n): count clamping and out_of_range for pos>size; borrowed view construction.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23. Later subview operation not adopted.

## Source D44

[WG21 string_view literal search](https://eel.is/c++draft/string.view.find)

Inspected: traits::eq based find/npos, index predicates and worst-case product bound.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D45

[WG21 split view](https://eel.is/c++draft/range.split)

Inspected: Delimiter subranges, find-next, iterator increment/trailing_empty and sentinel comparison.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D46

[WG21 join-with view](https://eel.is/c++draft/range.join.with.overview)

Inspected: Delimiter insertion between subranges; C++23 N4950 26.7.15.1 cross-check.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D47

[WG21 primitive numeric conversion](https://eel.is/c++draft/charconv)

Inspected: to_chars radix, caller buffer failure, floating shortest round-trip guarantee restricted to same implementation.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D48

[WG21 numeric parsing contracts](https://eel.is/c++draft/charconv.from.chars)

Inspected: from_chars no-match/out-of-range leaves value unchanged, ptr endpoint, radix 2..36 and C-locale grammar.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23. No post-C++23 result boolean member claim.

## Source D49

[WG21 fundamental representations](https://eel.is/c++draft/basic.fundamental)

Inspected: Signed minimum widths, corresponding unsigned types, two's complement and unsigned modulo; N4950 6.8.2 cross-check.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D50

[GCC checked integer builtins](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Integer-Overflow-Builtins.html)

Inspected: Generic add/sub/mul overflow builtins: infinite-precision intermediate, converted stored result, boolean overflow and defined behavior.

Limits: GCC 15.2 compiler extension, not a C++23 standard-library claim.

## Source D51

[WG21 floating numeric limits](https://eel.is/c++draft/numeric.limits.members)

Inspected: radix/digits, infinity and quiet/signaling NaN availability, is_iec559 conditions.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D52

[WG21 optional extended floating formats](https://eel.is/c++draft/basic.extended.fp)

Inspected: binary16/32/64/128 and bfloat16 conditional types; N4950 6.8.3 cross-check.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D53

[libmpdec decimal context](https://www.bytereef.org/mpdecimal/doc/libmpdec/context.html)

Inspected: Precision/exponent range, rounding modes, status/traps, SIGFPE default trap handler, MPD_Malloc_error and correct-rounding limits.

Limits: mpdecimal 4.0.1 documentation; provider library, not universal native C/C++ decimal type.

## Source D54

[libmpdec++ context](https://www.bytereef.org/mpdecimal/doc/libmpdec%2B%2B/context.html)

Inspected: Explicit contexts, implicit thread-local context, precision/rounding/status/traps and initialization caveats.

Limits: mpdecimal 4.0.1 documentation; requires correctly initialized provider context.

## Source D55

[libmpdec++ decimal exceptions](https://www.bytereef.org/mpdecimal/doc/libmpdec%2B%2B/exceptions.html)

Inspected: DecimalException hierarchy including Overflow, Inexact, DivisionByZero, ConversionSyntax and MallocError.

Limits: mpdecimal 4.0.1; exceptions are C++ provider policy, not C libmpdec's default signal handler.

## Source D56

[WG21 complex arithmetic interface](https://eel.is/c++draft/complex.syn)

Inspected: complex arithmetic operators, real/imag/conjugate and transcendental functions; no later tuple protocol/constexpr guarantee claimed.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D57

[WG21 mathematical library relationship](https://eel.is/c++draft/cmath.syn)

Inspected: C math semantics with C++ overloads; traditional roots/powers/logarithms/trigonometric families only.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; use only stated C++23 mechanisms, with N4950 fixed-draft cross-check. Later additions/constexpr extensions not attributed to C++23.

## Source D58

[GNU libc mathematical error policy](https://sourceware.org/glibc/manual/latest/html_node/Math-Error-Reporting.html)

Inspected: Domain, overflow/underflow, errno and floating exceptions, exceptional values and real versus complex square root.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. GNU libc behavior, not every conforming C/C++ library.

## Source D59

[GNU libc mathematical accuracy limits](https://sourceware.org/glibc/manual/latest/html_node/Errors-in-Math-Functions.html)

Inspected: Correct rounding exceptions versus few-ULP goals for other functions; known bugs and IBM long-double qualification.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. Accuracy goals explicitly not universal proven error bounds.

## Source D60

[Boost.Math univariate statistics](https://www.boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/univariate_statistics.html)

Inspected: Mean Higham 1.6a and variance Higham 1.6b descriptions; forward iteration, variance needs >=2, population variance versus sample_variance.

Limits: Primary provider documentation inspected 2026-10-03; rolling page, not an installed or pinned binary qualification. Pinned 1.89 manual and raw implementation routes failed; empty-mean contract and installed release remain unqualified.

## Source D61

[WG21 exact-width integer aliases](https://eel.is/c++draft/cstdint.syn)

Inspected: Optional int8/16/32/64_t and unsigned aliases; no-padding qualification. Later mandatory intptr_t wording not transferred to C++23.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; established C++23 subset only, not later standard additions.

## Source D62

[WG21 replacement-field grammar](https://eel.is/c++draft/format.string)

Inspected: General format-string grammar: automatic or numeric argument indices and type-selected format specifications; no named arguments claimed.

Limits: Rolling WG21 draft rendering inspected 2026-10-03; established C++23 subset only, not later standard additions.

## Source D63

[WG21 lambda capture](https://eel.is/c++draft/expr.prim.lambda.capture)

Inspected: Copy/reference/init capture and referent lifetime; no claim about later draft capture-order changes.

Limits: Rolling WG21 draft rendered at eel.is, inspected 2026-10-03; only C++23 mechanisms retained, with N4950 as fixed-version boundary.

## Source D64

[WG21 bind_front and bind_back](https://eel.is/c++draft/func.bind.partial)

Inspected: Stored decayed callable/arguments and front/back forwarding; fixed N4950 22.10.14 also inspected.

Limits: C++20 bind_front and C++23 bind_back; later template<auto f> additions excluded.

## Source D65

[Chromium OnceCallback and RepeatingCallback](https://github.com/chromium/chromium/blob/main/docs/callback.md)

Inspected: Callback types, move-only OnceCallback, rvalue Run consumption/null state, binding lifetime and SplitOnceCallback counterexample.

Limits: Rolling Chromium main documentation; external base library, not ISO or standalone dependency qualification.

## Source D66

[WG21 move_only_function invocation](https://eel.is/c++draft/func.wrap.move)

Inspected: Move-only wrapper and invocation contract; no consumed-target postcondition.

Limits: C++23 wrapper is not evidence of at-most-once invocation; rolling draft and fixed N4950 synopsis cross-check.

## Source D67

[Boost.Context callcc and continuation](https://www.boost.org/doc/libs/latest/libs/context/doc/html/context/cc.html)

Inspected: One-shot move-only handles and resume replacement; stack lifetime, forced_unwind, exception/catch limitations.

Limits: Rolling latest primary documentation; no pinned Boost release/backend/ABI or stack-resource qualification.

## Source D68

[WG21 sentinel_for traversal](https://eel.is/c++draft/iterator.concept.sentinel)

Inspected: Dereference/increment, equality/exhaustion domain and single-pass limitations.

Limits: Rolling WG21 draft rendered at eel.is, inspected 2026-10-03; only C++23 mechanisms retained, with N4950 as fixed-version boundary.

## Source D69

[WG21 range-for expansion](https://eel.is/c++draft/stmt.ranged)

Inspected: Range object, begin/end, !=, increment and dereference expansion; scope exit distinct from producer close.

Limits: Rolling WG21 draft rendered at eel.is, inspected 2026-10-03; only C++23 mechanisms retained, with N4950 as fixed-version boundary.

## Source D70

[WG21 generator](https://eel.is/c++draft/coro.generator)

Inspected: Yield suspension, one-pass begin, destructor/frame destruction, promise await_transform and allocation; fixed N4950 26.8.3-5 cross-check.

Limits: C++23 std::generator is synchronous; later rolling overloads excluded. No installed standard-library support claim.

## Source D71

[WG21 transform_view iterator](https://eel.is/c++draft/range.transform.iterator)

Inspected: operator* invokes transform on current element, increment advances underlying iterator; repeated dereference may reevaluate.

Limits: Rolling WG21 draft rendered at eel.is, inspected 2026-10-03; only C++23 mechanisms retained, with N4950 as fixed-version boundary.

## Source D72

[WG21 filter_view iterator](https://eel.is/c++draft/range.filter.iterator)

Inspected: Increment uses find_if to locate next matching element; parent and source lifetime requirements.

Limits: Rolling WG21 draft rendered at eel.is, inspected 2026-10-03; only C++23 mechanisms retained, with N4950 as fixed-version boundary.

## Source D73

[WG21 filter_view](https://eel.is/c++draft/range.filter.view)

Inspected: begin/find_if and cached first match for forward ranges; no result container.

Limits: Only non-const C++23 interface used; later const-iterator additions excluded.

## Source D74

[WG21 folds](https://eel.is/c++draft/alg.fold)

Inspected: Left/right direction, explicit initial value, empty and optional-first variants; fixed N4950 27.6.18 inspected.

Limits: Rolling WG21 draft rendered at eel.is, inspected 2026-10-03; only C++23 mechanisms retained, with N4950 as fixed-version boundary.

## Source D75

[range-v3 views and comprehension examples](https://ericniebler.github.io/range-v3/index.html)

Inspected: Lazy remove_if/transform pipeline; range comprehension using for_each/yield_from/repeat_n, and to<vector> materialization.

Limits: Rolling primary documentation, C++14/17/20 library scope; stability/backwards-compatibility caveats retained. No machine-code fusion guarantee.

## Source D76

[cppcoro async_generator](https://github.com/lewissbaker/cppcoro)

Inspected: README async_generator begin/increment awaiting, exception propagation, destructor cancellation and outstanding-next restriction.

Limits: Coroutines-TS-era provider documentation; for co_await is not portable C++23 syntax. Modern compiler/library compatibility unqualified.

## Source D77

[WG21 default arguments](https://eel.is/c++draft/dcl.fct.default)

Inspected: Trailing omission, declaration-scope lookup and evaluation on each omitted call; defaults not part of function type.

Limits: Rolling WG21 draft rendered at eel.is, inspected 2026-10-03; only C++23 mechanisms retained, with N4950 as fixed-version boundary.

## Source D78

[Boost.Parameter named arguments](https://www.boost.org/doc/libs/latest/libs/parameter/doc/html/index.html)

Inspected: Keyword objects, named and positional calling, required/optional parameters and type requirements.

Limits: Rolling latest primary tutorial; historical constructor discussion not relied upon. Required does not itself mean keyword-only.

## Source D79

[WG21 apply tuple to callable](https://eel.is/c++draft/tuple.apply)

Inspected: Forwarded get<I> expansion and conditional noexcept; fixed N4950 22.4.6 inspected.

Limits: C++23 tuple-like fixed arity, not arbitrary runtime-length vector expansion; later result aliases excluded.

## Source D80

[C++ Core Guidelines F.21](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#f21-to-return-multiple-out-values-prefer-returning-a-struct-or-tuple)

Inspected: F.21 documented tuple-like multiple-result convention, named struct preference and structured binding examples.

Limits: Rolling design guideline, not normative distinct multiple-return semantics.

## Source D81

[C++ class member boundary](https://eel.is/c++draft/class.mem.general)

Inspected: Full member set is fixed by the class definition; non-static member subobjects and completeness.

Limits: Rolling WG21 HTML, only C++23 mechanisms used; fixed N4950 [class.mem.general] cross-check. Reflection/contracts additions excluded.

## Source D82

[C++ base/member construction order](https://eel.is/c++draft/class.base.init)

Inspected: Virtual bases, direct bases, members then body; default member initializers and delegated construction.

Limits: Rolling view; C++23 order only. Later erroneous-value/contracts text not imported.

## Source D83

[C++ access control](https://eel.is/c++draft/class.access)

Inspected: Public/protected/private member and base access; class/struct defaults and access after overload selection.

Limits: Rolling view of established C++23 clauses; no representation secrecy or capability guarantee.

## Source D84

[C++ pointer equality](https://eel.is/c++draft/expr.eq)

Inspected: Built-in pointer comparison, same address and different-complete-object one-past exception.

Limits: Rolling view; scoped C++23 identity observation, not a universal unique-address key.

## Source D85

[C++ implicit copy assignment](https://eel.is/c++draft/class.copy.assign)

Inspected: Memberwise implicit non-union assignment, scalar/array/base rules and unspecified repeated virtual-base assignment.

Limits: Rolling view; user-defined copy behavior and pointed-to aliasing remain separate.

## Source D86

[C++ incomplete types](https://eel.is/c++draft/basic.types.general)

Inspected: Declared-but-undefined class, incomplete object restrictions and pointer example.

Limits: Rolling view; only C++23 incomplete-type mechanism, not newer reflection types.

## Source D87

[C++ receiver methods](https://eel.is/c++draft/class.mfct.non.static)

Inspected: Member-access invocation on class/derived object and cv/ref-qualified implicit receiver overloads.

Limits: Rolling view, C++23 scope.

## Source D88

[MSVC computed-property extension](https://learn.microsoft.com/en-us/cpp/cpp/property-cpp?view=msvc-170)

Inspected: __declspec(property(get,put)) lowers member-looking reads/writes; compound operations and indexed properties.

Limits: MSVC 170 documentation view, not ISO C++23.

## Source D89

[C++ overloaded indexing](https://eel.is/c++draft/over.sub)

Inspected: operator[] selection and assignment example; arbitrary parameter count.

Limits: Rolling view cross-checked against fixed N4950 [over.sub], including C++23 multi-argument subscript.

## Source D90

[C++ overloaded operators](https://eel.is/c++draft/over.oper.general)

Inspected: Class/enum operand requirement, fixed precedence/grouping/arity, operators need not preserve built-in identities.

Limits: Rolling view; C++23 operator-function mechanism only.

## Source D91

[C++ overload selection](https://eel.is/c++draft/over.match.best.general)

Inspected: Conversion ranking/tie-breaks; exactly one best viable function required, otherwise ill-formed.

Limits: Rolling view; no runtime argument-type dispatch implied.

## Source D92

[C++ abstract interfaces](https://eel.is/c++draft/class.abstract)

Inspected: Pure virtual interfaces, abstract instances prohibited, definitions and qualified calls.

Limits: Rolling view; C++23 nominal class abstraction.

## Source D93

[C++ structural requirements](https://eel.is/c++draft/expr.prim.req)

Inspected: Simple/type/compound requirements, unevaluated expressions and immediate-context false on substitution failure.

Limits: Rolling view; only C++23 requires-expression semantics, not reflection/splicing or later extensions.

## Source D94

[Boost.Hana tag-model adaptation](https://www.boost.org/doc/libs/latest/libs/hana/doc/html/index.html)

Inspected: Tags/tag dispatch, predicate-guarded hana::when specialization priority, concept emulation and unchecked laws; external std::tuple adapters.

Limits: Manual identifies Hana 1.7.1 behind rolling latest URL and contains historical pre-language-concepts prose; no installed Boost qualification.

## Source D95

[Boost.Contract encoded behavioral obligations](https://www.boost.org/doc/libs/latest/libs/contract/doc/html/boost_contract/tutorial.html)

Inspected: Pre/postconditions, old-value cost, invariants, configurable failure handlers, disabled checks, public virtual override/base_types subcontracting.

Limits: Rolling latest manual; only encoded runtime contracts, not automatic proof of all abstraction laws or C++26 language contracts.

## Source D96

[C++ virtual overriding](https://eel.is/c++draft/class.virtual)

Inspected: Final overrider, override/final rejection, signature and covariant-return rules, qualification suppresses virtual dispatch.

Limits: Rolling view; C++23 rules only; no vtable layout or universal dispatch cost guaranteed.

## Source D97

[C++ checked dynamic cast](https://eel.is/c++draft/expr.dynamic.cast)

Inspected: Live polymorphic object precondition, public/unambiguous cross/downcast test, null-pointer and bad_cast failure.

Limits: Rolling view of C++23 cast; cannot validate dangling or forged pointers.

## Source D98

[C++ multiple bases](https://eel.is/c++draft/class.mi)

Inspected: Multiple base classes, separate nonvirtual versus shared virtual subobjects, explicit qualification.

Limits: Rolling view cross-checked with N4950 [class.mi]; costs/layout implementation-dependent.

## Source D99

[Boost.Operators mixin example](https://www.boost.org/doc/libs/latest/libs/utility/doc/html/utility/utilities/operators.html)

Inspected: Point example composing CRTP operator templates; required primitive operations and consistency expectations.

Limits: Rolling latest documentation, not installed release; generated operators do not prove algebraic laws.

## Source D100

[C++ final class restriction](https://eel.is/c++draft/class.pre)

Inspected: Derivation from final class is ill-formed.

Limits: Rolling view cross-checked with N4950 [class.pre]; leaf closure, not a permits-list mechanism.

## Source D101

[C++ reference-wrapper invocation](https://eel.is/c++draft/refwrap.invoke)

Inspected: operator() forwards arguments through INVOKE(get(),...).

Limits: Rolling view; C++23 forwarding core only, not later noexcept signature additions; non-owning referent lifetime remains caller responsibility.

## Source D102

[MSVC Hot Reload limitations](https://learn.microsoft.com/en-us/visualstudio/debugger/supported-code-changes-cpp?view=vs-2022)

Inspected: /ZI and incremental linking; unsupported layout edits, optimized-code and static-library limits.

Limits: Visual Studio 2022 documentation view; toolchain/debugger feature, not ISO runtime replacement.

## Source D103

[MSVC Hot Reload active frames](https://learn.microsoft.com/en-us/visualstudio/debugger/edit-and-continue-visual-cpp?view=vs-2022)

Inspected: Stale-code cases for callers on stack and large new locals; original code executes until edits can be applied.

Limits: Visual Studio 2022 rolling documentation; no arbitrary live-value migration guarantee.

## Source D104

[C++ multi-variant visitation](https://eel.is/c++draft/variant.visit)

Inspected: Free std::visit invokes the active-alternative combination; all combinations well-formed, bad_variant_access and no multi-variant complexity bound.

Limits: Rolling view; C++23 free function only, excludes later variant member visit.

## Source D105

[C++ implicit copying](https://eel.is/c++draft/class.copy.ctor)

Inspected: Implicit copy/move constructor and memberwise initialized bases/members; deletion conditions.

Limits: Rolling view; C++23 rules only.

## Source D106

[C++ move-only erased callable invocation](https://eel.is/c++draft/func.wrap.move.inv)

Inspected: Target-present invocation precondition, qualified INVOKE and propagated target exceptions.

Limits: Rolling view; C++23 move_only_function.

## Source D107

[GModule runtime loader](https://docs.gtk.org/gmodule/modules.html)

Inspected: Loading and symbol lookup example, error handling and close; dlopen/Windows DLL platforms and global-constructor deadlock warning.

Limits: Rolling GModule 2.90.0; loading does not establish a stable plugin ABI.

## Source D108

[LV2 Core versioning](https://lv2plug.in/ns/lv2core)

Inspected: Core 18.6; minorVersion/microVersion, stable URI compatibility, mandatory/optional ports and experimental-version exception.

Limits: Specific plugin protocol, not universal OS/compiler ABI, security isolation or arbitrary C/C++ object-layout stability.

## Source D109

[LV2 Core C binary interface](https://lv2plug.in/c/html/group__lv2core.html)

Inspected: LV2_Descriptor callbacks/handle, instantiate/cleanup, features and C-linkage lv2_descriptor or lv2_lib_descriptor entry.

Limits: Rolling generated core header documentation used with core 18.6 specification; same target C ABI still required.

## Source D110

[C++ one-definition restrictions](https://eel.is/c++draft/basic.def.odr)

Inspected: Definition uniqueness in one translation unit; cross-translation-unit exceptions require consistent definitions.

Limits: Rolling view; established C++23 definition discipline only, not a global instance-coherence checker.

## Source D111

[WG21 temp.fct.general](https://eel.is/c++draft/temp.fct.general)

Inspected: Function-template families and distinction from ordinary overloads.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D112

[WG21 temp.inst](https://eel.is/c++draft/temp.inst)

Inspected: Definition-needed implicit instantiation and member instantiation boundaries.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D113

[WG21 temp.class.general](https://eel.is/c++draft/temp.class.general)

Inspected: Class templates parameterize related type layouts and operations; Array<T> example.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D114

[WG21 temp.type](https://eel.is/c++draft/temp.type)

Inspected: Template-id identity and alias/type equivalence.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D115

[WG21 dcl.spec.auto](https://eel.is/c++draft/dcl.spec.auto)

Inspected: Placeholder inference, non-discarded return agreement, use-before-deduction and exported deduced-return requirements.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D116

[WG21 temp.deduct](https://eel.is/c++draft/temp.deduct)

Inspected: Template argument deduction and non-deduced contexts.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D117

[WG21 temp.spec.partial](https://eel.is/c++draft/temp.spec.partial)

Inspected: Partial specialization matching, ordering and ambiguity.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D118

[WG21 temp.expl.spec](https://eel.is/c++draft/temp.expl.spec)

Inspected: Explicit specialization and reachability rules.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D119

[WG21 temp.param](https://eel.is/c++draft/temp.param)

Inspected: Structural type parameters; fixed N4950 13.2 cross-check excludes later variable/concept-template parameters.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D120

[WG21 temp.arg.nontype](https://eel.is/c++draft/temp.arg.nontype)

Inspected: Constant argument requirements; fixed N4950 13.4.3 cross-check.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D121

[WG21 unique.ptr.single.ctor](https://eel.is/c++draft/unique.ptr.single.ctor)

Inspected: Move/converting constructors, nullable moved-from state, pointer and deleter conversion conditions.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D122

[WG21 any.nonmembers](https://eel.is/c++draft/any.nonmembers)

Inspected: any_cast checked recovery: bad_any_cast versus null pointer result.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D123

[WG21 temp.constr.op](https://eel.is/c++draft/temp.constr.op)

Inspected: Constraint conjunction/disjunction satisfaction and ordering.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D124

[WG21 dcl.type.elab](https://eel.is/c++draft/dcl.type.elab)

Inspected: Class-name introduction and lookup rather than shape-based identity.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D125

[WG21 optional.observe](https://eel.is/c++draft/optional.observe)

Inspected: has_value/bool, value exception, dereference/arrow engagement requirements; C++26 hardened wording excluded.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D126

[WG21 variant.variant](https://eel.is/c++draft/variant.variant)

Inspected: Alternative status/index, emplacement and type-changing assignment exception/valueless contracts.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D127

[WG21 temp.res.general](https://eel.is/c++draft/temp.res.general)

Inspected: Dependent typename T::X projection and type versus data-member examples.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D128

[Clang language and extension scope](https://releases.llvm.org/20.1.0/tools/clang/docs/UsersManual.html)

Inspected: C/C++ language features and intentionally unsupported GCC extensions, including variable-length structures.

Limits: Clang 20.1.0; explored alternative route, not evidence for general dependent typing.

## Source D129

[WG21 temp.arg.template](https://eel.is/c++draft/temp.arg.template)

Inspected: Class/alias template-template parameters and matching; fixed N4950 13.4.4 cross-check excludes later additions.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D130

[Clang consumed-state checker](https://releases.llvm.org/20.1.0/tools/clang/docs/AttributeReference.html)

Inspected: Consumed Annotation Checking: consumable, callable_when, param_typestate, return_typestate, set_typestate and test_typestate.

Limits: Clang 20.1.0 experimental provider checking; no inferred exact-once, alias or session-duality theorem.

## Source D131

[WG21 expr.const](https://eel.is/c++draft/expr.const)

Inspected: Constant-expression checks and implementation-defined evaluation limits; reflection/erroneous-value additions excluded.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D132

[CBMC verification boundary](https://www.cprover.org/cbmc/)

Inspected: C/C++ bounded checking, loop unwinding, assertions, SAT/SMT decision procedures and version-6 behavior notes.

Limits: Rolling official overview lists 6.8.0 downloads; no installed version or arbitrary C++23 feature support asserted; no proof-term kernel or totality claim inferred.

## Source D133

[WG21 expr.prim.lambda.closure](https://eel.is/c++draft/expr.prim.lambda.closure)

Inspected: Templated call operators; generic lambda passed as printer and captured in returned callable examples.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D134

[Boost.SafeNumerics interval types](https://www.boost.org/doc/libs/latest/libs/safe_numerics/doc/html/safe_range.html)

Inspected: safe_signed_range/safe_unsigned_range MIN/MAX and policy parameters, supported arithmetic and example invalid assignment.

Limits: Rolling latest documentation; fixed 1.89.0 route failed. No pinned library build; guarantees qualified by error policy.

## Source D135

[Boost.SafeNumerics error policies](https://www.boost.org/doc/libs/latest/libs/safe_numerics/doc/html/exception_policies.html)

Inspected: Arithmetic/undefined/implementation-defined/uninitialized error categories; ignore, throw, trap and custom actions.

Limits: Rolling latest documentation; fixed 1.89.0 route failed. Ignore/custom-returning actions prevent an unconditional refinement-safety conclusion.

## Source D136

[Session C is not a C++ qualification](https://www.doc.ic.ac.uk/~wl/papers/12/heart12nn.pdf)

Inspected: 2012 section 2.4 C endpoint API and Scribble checker as an alternative protocol route.

Limits: Historical C work, retained only to bound the unresolved C++ provider search; no automatic transfer to C++.

## Source D137

[WG21 meta.trans.other](https://eel.is/c++draft/meta.trans.other)

Inspected: conditional and enable_if type selection.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D138

[WG21 module.import](https://eel.is/c++draft/module.import)

Inspected: Import reachability and prohibition of self interface dependency/cyclic interfaces.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D139

[WG21 module.unit](https://eel.is/c++draft/module.unit)

Inspected: Named modules, interface/implementation units, partitions and four-translation-unit example.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D140

[WG21 namespace.def](https://eel.is/c++draft/namespace.def)

Inspected: Named/nested/reopened namespaces and inline-namespace lookup qualification.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D141

[WG21 module.interface](https://eel.is/c++draft/module.interface)

Inspected: Exported declarations, restrictions, indirectly reachable types, no fresh scope.

Limits: Primary rolling clause view inspected 2026-10-03; claim restricted to C++23 mechanisms, with fixed N4950 checks where noted; no compiler run.

## Source D142

[GCC 15.2 modules implementation limits](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/C_002b_002b-Modules.html)

Inspected: Incomplete private-fragment/partition visibility/referencing support; CMI output and build-before-import dependency graph.

Limits: GCC 15.2 documentation, not implementation execution or cross-vendor stable binary ABI.

## Source D143

[C++ unique_ptr ownership operations](https://eel.is/c++draft/unique.ptr.single)

Inspected: Deleted copies, moving leaves source empty, release/get/reset, destructor/deleter preconditions.

Limits: Rolling draft clauses restricted here to C++23 mechanisms; no later constexpr or additional revision claims.

## Source D144

[C++ monotonic memory resources](https://eel.is/c++draft/mem.res.monotonic.buffer)

Inspected: Initial/upstream buffers, no-effect individual deallocation, release and destruction of resource storage.

Limits: C++23 standard-library mechanism; rolling draft view, upstream allocation and object destruction remain separate.

## Source D145

[C++ shared mutex requirements](https://eel.is/c++draft/thread.sharedmutex.requirements)

Inspected: Shared readers exclude exclusive ownership; blocking, try-lock failure and ownership requirements.

Limits: C++23 runtime protocol; no static attachment of data aliases to locks.

## Source D146

[C++ reference initialization](https://eel.is/c++draft/dcl.init.ref)

Inspected: Non-const lvalue-reference binding, reference assignment modifies referent, parameter initialization.

Limits: C++23-established reference rules; rolling draft view, no borrow checker or implicit copyback.

## Source D147

[C++ type-accessible object access](https://eel.is/c++draft/basic.lval)

Inspected: Permitted similar/signed/unsigned/character or byte access types and undefined behavior for invalid type access.

Limits: C++23-established aliasing rules; not a prohibition on multiple same-type aliases.

## Source D148

[C++ cv-qualified access](https://eel.is/c++draft/dcl.type.cv)

Inspected: Const access path versus actual const object, undefined modification and implementation-defined volatile access.

Limits: Rolling clause text used only for established C++23 cv mechanisms.

## Source D149

[C++ destructors](https://eel.is/c++draft/class.dtor)

Inspected: Automatic/temporary/delete destruction, reverse subobject order and prohibition on coroutine destructors.

Limits: C++23 mechanisms, not cleanup on every termination or nonlocal transfer.

## Source D150

[C++ jthread destruction](https://eel.is/c++draft/thread.jthread.cons)

Inspected: Joinable destructor requests stop then joins.

Limits: C++23 cooperative stop/join protocol; no forced unwind, bounded termination or asynchronous destructor suspension.

## Source D151

[C++ stop-token introduction](https://eel.is/c++draft/thread.stoptoken.intro)

Inspected: Polling or callback response to stop request and shared stop-state lifetime.

Limits: Rolling text; use only C++23 stop_source/stop_token/stop_callback, excluding later inplace types and generic stoppable concepts.

## Source D152

[C++ shared ownership pointers](https://eel.is/c++draft/util.smartptr.shared)

Inspected: Shared ownership, destruction of last owner and control-block/resource distinction.

Limits: C++23 std::shared_ptr; no automatic collection of strong cycles or synchronization of pointee contents.

## Source D153

[C++ weak ownership pointers](https://eel.is/c++draft/util.smartptr.weak)

Inspected: Non-owning weak references and atomic lock promotion to shared_ptr or empty result.

Limits: C++23 mechanism, excluding later constexpr/owner-hashing additions in rolling text.

## Source D154

[C++ language linkage](https://eel.is/c++draft/dcl.link)

Inspected: C/C++ language linkage, function types and implementation-dependent foreign linkage details.

Limits: C++23 source-level boundary; ABI layout and binary version compatibility require a provider contract.

## Source D155

[C++ alignment specifiers](https://eel.is/c++draft/dcl.align)

Inspected: Supported alignment, alignas restrictions and prohibition on weakening natural alignment.

Limits: C++23 mechanism; does not specify universal packed struct or object ABI.

## Source D156

[C++ raw pointer values](https://eel.is/c++draft/basic.compound)

Inspected: Pointer kinds, object/past-end/invalid values and invalid-pointer dereference limitations.

Limits: C++23-established raw-pointer mechanism only; later reflection/object-association additions excluded.

## Source D157

[C++ nonlocal-transfer limitations](https://eel.is/c++draft/support.runtime)

Inspected: longjmp undefined if corresponding throw/catch would invoke a non-trivial automatic destructor; suspension-context restriction.

Limits: Cross-checked fixed N4950 [support.runtime]; no promise of RAII cleanup across longjmp.

## Source D158

[C++ atomic operations](https://eel.is/c++draft/atomics.types.operations)

Inspected: Atomic load/store/exchange/compare-exchange, order constraints and lock-free queries.

Limits: C++23 operations; memory-order enumeration taken from fixed N4950, not the changed rolling draft.

## Source D159

[Boost.ScopeExit tutorial](https://www.boost.org/doc/libs/latest/libs/scope_exit/doc/html/scope_exit/tutorial.html)

Inspected: Registered scope-exit body, captures, reverse ordering, normal/exceptional exits and must-not-throw contract.

Limits: Rolling latest library documentation; not a C++ finally/defer keyword or universal terminal-exit cleanup.

## Source D160

[Boost.Asio SSL asynchronous shutdown](https://www.boost.org/doc/libs/latest/doc/html/boost_asio/reference/ssl__stream/async_shutdown.html)

Inspected: Completion token/use_awaitable, deferred completion handler with error_code and supported cancellation types.

Limits: Rolling latest provider API; SSL protocol shutdown, not an assertion that every transport or application resource is closed.

## Source D161

[Boost.Asio per-operation cancellation](https://www.boost.org/doc/libs/latest/doc/html/boost_asio/overview/core/cancellation.html)

Inspected: Terminal/partial/total guarantees, unsupported cancellation strength and one handler per cancellation slot.

Limits: Rolling provider contract, operation/underlying-stream dependent; not arbitrary C++ asynchronous thread cancellation.

## Source D162

[Clang 20.1 safe-buffer diagnostics](https://releases.llvm.org/20.1.0/tools/clang/docs/SafeBuffers.html)

Inspected: Wunsafe-buffer-usage, unsafe_buffer_usage annotations/pragma regions and hardened container/bounds-continuity model.

Limits: Opt-in bounds diagnostics and audit boundaries, not complete lifetime checking or authority isolation.

## Source D163

[BDWGC overview](https://www.hboehm.info/gc/)

Inspected: C malloc/C++ new replacement, supported ports and stable 8.2.8 versus development distribution.

Limits: Provider documentation; allocation integration is required, not an ISO C/C++ managed runtime.

## Source D164

[BDWGC algorithm description](https://www.hboehm.info/gc/gcdescr.html)

Inspected: Default stop-the-world conservative mark/sweep, root marking, transitive tracing and reclaiming unmarked storage.

Limits: Architecture documentation, not a latency or complete-reclamation guarantee.

## Source D165

[BDWGC interface overview](https://www.hboehm.info/gc/gcinterface.html)

Inspected: GC_MALLOC variants, incremental/forced collection, finalization caveats and C++ gc_allocator/root integration.

Limits: Rolling provider documentation; ordinary malloc/new containers are not automatically traced; port/compiler restrictions apply.

## Source D166

[BDWGC 8.2.8 public header](https://raw.githubusercontent.com/ivmai/bdwgc/v8.2.8/include/gc.h)

Inspected: GC_set_max_heap_size, incremental time-limit qualification, finalizer variants/order/self-cycles/resurrection, disappearing links, GC_invoke_finalizers and GC_reachable_here.

Limits: Fixed v8.2.8 source comments; no execution, root discovery or host configuration qualification.

## Source D167

[BDWGC finalization FAQ](https://www.hboehm.info/gc/faq.html)

Inspected: Finalization requires collection and may never run before process exit; library restrictions and resource-cleanup implications.

Limits: Rolling FAQ, not guaranteed prompt destruction.

## Source D168

[Boehm ISMM 2004 collector tutorial](https://hboehm.info/gc/04tutorial.pdf)

Inspected: PDF pages 6-8 and 14: non-moving conservative design, retention and delayed finalization; page 12 C++ integration.

Limits: Historical architecture statement, not a new release verification. Text inspected; screenshot fetch failed (502), and no visual-layout claim is made.

## Source D169

[GCC 15.2 extended asm](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Extended-Asm.html)

Inspected: Operands, target constraints, clobbers, asm goto and memory clobber versus CPU speculation barriers.

Limits: Compiler/target extension for C/C++; not portable assembly or a hardware fence guarantee.

## Source D170

[GCC 15.2 volatile accesses](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Volatiles.html)

Inspected: Observable volatile access rules, lack of ordering for non-volatile accesses, memory-barrier and bit-field cautions.

Limits: Provider interpretation of volatile; not atomicity or inter-thread synchronization.

## Source D171

[GCC 15.2 structure layout pragmas](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Structure-Layout-Pragmas.html)

Inspected: pack maximum member alignment, push/pop, supported values, target-dependent layout and interaction with packed attributes.

Limits: Compiler/ABI extension; no cross-toolchain binary-stability promise.

## Source D172

[libffi call and closure API](https://raw.githubusercontent.com/libffi/libffi/master/doc/libffi.texi)

Inspected: Basics ffi_prep_cif/ffi_call ABI, type/storage/lifetime obligations; closure executable allocation, retained cif/types, userdata and quiescence before free.

Limits: Rolling upstream manual inspected 2026-10-03; target support and ABI contract, not a pinned installed release or stable plugin ABI.

## Source D173

[libhandler effect-handler API](https://raw.githubusercontent.com/koka-lang/libhandler/master/inc/libhandler.h)

Inspected: lh_handle/yield, operation modes, lh_resume lifetimes, scoped/tail/general resumptions, local-state acquire/release and fatal error codes.

Limits: Unpinned upstream master header; stack-copying provider assumptions and C++ support limits apply.

## Source D174

[libhandler provider scope](https://github.com/koka-lang/libhandler)

Inspected: C99 portability approach, stack/setjmp dependencies, current API instability and under-development C++ support/destructor unwinding configuration.

Limits: Rolling research library, not a C23 or C++23 feature or release qualification.

## Source D175

[FreeBSD 14.3 cap_rights_limit](https://man.freebsd.org/cgi/man.cgi?query=cap_rights_limit&sektion=2&manpath=FreeBSD+14.3-RELEASE)

Inspected: Descriptor rights reduction, CAP_READ example with separate cap_enter, EBADF/EINVAL/ENOSYS/ENOTCAPABLE.

Limits: FreeBSD 14.3-RELEASE platform libc/kernel contract, not portable ISO C/C++.

## Source D176

[CBMC function contracts](https://diffblue.github.io/cbmc/contracts-functions.html)

Inspected: Requires/ensures/assigns/frees, enforce versus replace, havoc and write-frame semantics including restored writes.

Limits: Rolling tool documentation; models and assumptions remain trusted; C++ frontend separately limited.

## Source D177

[GCC 15.2 pure/const attributes](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Common-Function-Attributes.html)

Inspected: pure/const optimization contracts and GNU counterparts of C23 unsequenced/reproducible; permitted memory reads/output parameters.

Limits: Compiler declarations are not evidence that all function bodies are purity-verified.

## Source D178

[GNU libitm language constructs](https://gcc.gnu.org/onlinedocs/libitm/C_002fC_002b_002b-Language-Constructs-for-TM.html)

Inspected: __transaction_atomic in C/C++, atomic isolation and C11/C++11 data-race-free preconditions.

Limits: Rolling GCC extension implementing draft transactional specification v1.1; outside C23/C++23.

## Source D179

[GNU libitm internals](https://gcc.gnu.org/onlinedocs/libitm/Internals.html)

Inspected: Rollback/commit methods, flat/closed nesting, conflict restart, irrevocable serial mode and unenforced starvation freedom.

Limits: Provider implementation contract; no rollback of arbitrary external side effects or durable transactions.

## Source D180

[librdkafka delivery and idempotence](https://raw.githubusercontent.com/confluentinc/librdkafka/master/INTRODUCTION.md)

Inspected: Delivery callbacks/retries and in-flight timeout possibly-persisted status; per-partition sequence IDs, idempotence configuration failures, consumer exclusion and transaction boundaries.

Limits: Rolling C/C++ client documentation; broker/client configuration matters, no application-wide exactly-once promise.

## Source D181

[rr record/replay scope](https://rr-project.org/)

Inspected: Deterministic process-group replay and CPU/OS, single-core and outside-shared-memory limitations.

Limits: Rolling Linux debugger tooling; no replay under arbitrary edited application versions.

## Source D182

[rr trace portability](https://github.com/rr-debugger/rr/wiki/Trace-portability)

Inspected: rr pack includes required executable files; target instruction/CPU support remains required.

Limits: Wiki edited 2018; preserves recorded binaries, not source-version migration.

## Source D183

[SQLite FTS5 reconciliation](https://www.sqlite.org/fts5.html)

Inspected: Sections 6.7 integrity-check rank=1 compares external content, SQLITE_CORRUPT_VTAB; 6.12 rebuild from content and no contentless rebuild.

Limits: Rolling SQLite 3 documentation; specific derived-index repair, not general self-stabilization.

## Source D184

[SQLite persistent schema transformation](https://www.sqlite.org/lang_altertable.html)

Inspected: Section 8 documented 12-step transactional table rebuild/INSERT SELECT, foreign-key validation and 3.25/3.26 rename compatibility.

Limits: Rolling SQLite 3 guide; persistent SQL data migration, not live C/C++ stack/object migration.

## Source D185

[systemd v258 service recovery policy](https://raw.githubusercontent.com/systemd/systemd/v258/man/systemd.service.xml)

Inspected: Restart/RestartSec, explicit stop exceptions, rate-limit references, TimeoutStopSec and forced shutdown; direct mode skips OnFailure.

Limits: Fixed v258 Linux process supervisor, not a portable language runtime or durable workflow engine.

## Source D186

[systemd v258 unit relationships](https://raw.githubusercontent.com/systemd/systemd/v258/man/systemd.unit.xml)

Inspected: PartOf one-way stop/restart, Upholds continuous restart with rate limits, OnFailure handler example, StartLimitIntervalSec/Burst/Action.

Limits: Fixed v258 configuration; restart relationships do not establish fault-state convergence.

## Source D187

[AWS durable workflow boundary](https://docs.aws.amazon.com/step-functions/latest/dg/choosing-workflow-type.html)

Inspected: Standard workflow persisted state/history versus Express execution and retry/idempotency distinctions.

Limits: Rolling service documentation; inspected C/C++ SDK routes did not establish a bound integration, so not promoted to language capability.

## Source D188

[Clang 20.1 ThreadSanitizer](https://releases.llvm.org/20.1.0/tools/clang/docs/ThreadSanitizer.html)

Inspected: Runtime instrumentation, report suppression/coverage gaps and explicit bug-detector security limits.

Limits: Execution-dependent diagnostics, not static race exclusion.

## Source D189

[Clang 20.1 thread-safety analysis](https://releases.llvm.org/20.1.0/tools/clang/docs/ThreadSafetyAnalysis.html)

Inspected: Guarded members and capability requirements; trusted lock implementation, warning-only behavior, unchecked constructors/destructors, aliases and suppression.

Limits: C++ extension; not an established whole-language race-free subset.

## Source D190

[Clang 20.1 DataFlowSanitizer](https://releases.llvm.org/20.1.0/tools/clang/docs/DataFlowSanitizer.html)

Inspected: Label propagation/inspection, custom ABI wrappers, force_zero_labels, conditional callback and instrumentation limits.

Limits: Dynamic information-flow framework; client policy and coverage required, not automatic noninterference.

## Source D191

[WG21 exception specifications](https://eel.is/c++draft/except.spec)

Inspected: Binary noexcept predicate, function type and override compatibility, potentially-throwing expressions.

Limits: Rolling clause; only C++23-established noexcept, not later contracts/reflection.

## Source D192

[WG21 nested exceptions](https://eel.is/c++draft/except.nested)

Inspected: Captured exception_ptr, conditional throw_with_nested wrapping and empty rethrow_nested termination.

Limits: C++11-established standard library; rolling clause read, not automatic causal capture.

## Source D193

[WG21 expected](https://eel.is/c++draft/expected)

Inspected: C++23 expected<T,E> value/error storage and checked bad_expected_access observer.

Limits: Rolling clause; later additions excluded.

## Source D194

[WG21 expected monadic operations](https://eel.is/c++draft/expected.object.monadic)

Inspected: and_then invokes on value or forwards E; or_else and transform_error; copy/move constraints.

Limits: C++23-established library, no language early-return operator.

## Source D195

[WG21 await expressions](https://eel.is/c++draft/expr.await)

Inspected: await_ready/await_suspend/await_resume, suspension without scope exit, caller/resumer control and exceptions.

Limits: C++20/23 mechanism only; later contract-assertion restrictions excluded.

## Source D196

[WG21 coroutine definition](https://eel.is/c++draft/dcl.fct.def.coroutine)

Inspected: Promise transformation, state allocation/failure, parameter copies and suspended-frame destruction.

Limits: C++23-established stackless protocol; not a scheduler or preserved arbitrary call stack.

## Source D197

[WG21 future](https://eel.is/c++draft/futures.unique.future)

Inspected: get consumes shared result/rethrows stored exception; timed wait ready/timeout/deferred states.

Limits: C++23 scope; deadline ends wait, not underlying operation.

## Source D198

[WG21 async](https://eel.is/c++draft/futures.async)

Inspected: Async/deferred policies, stored exceptions, shared-state completion and resource failures/blocking destruction.

Limits: C++23 scope; default policy may defer, no forced parallelism.

## Source D199

[Boost.Fiber buffered_channel](https://www.boost.org/doc/libs/latest/libs/fiber/doc/html/fiber/synchronization/channels/buffered_channel.html)

Inspected: Bounded MPMC queue, capacity-1 usable slots, blocking push, full/closed/timeout states and payload exceptions.

Limits: Rolling latest provider; capacities must satisfy documented power-of-two precondition.

## Source D200

[Boost.Fiber local storage](https://www.boost.org/doc/libs/latest/libs/fiber/doc/html/fiber/fls.html)

Inspected: Per-fiber instances, fiber_specific_ptr and cleanup at fiber exit in unspecified order.

Limits: Provider-specific context, no automatic std::coroutine or child-context propagation.

## Source D201

[CAF actors](https://actor-framework.readthedocs.io/en/stable/core/Actors.html)

Inspected: State-owning actors, many-writer/single-reader mailbox, cooperative scheduling, typed handles and cleanup/state examples.

Limits: Stable URL currently labels CAF 1.2.0; C++ library protocol, not raw-memory sandbox.

## Source D202

[WG21 mutex requirements](https://eel.is/c++draft/thread.mutex.requirements)

Inspected: Exclusive mutex ownership, blocking/try-lock, recursive variants and invalid destruction.

Limits: C++23-established facilities; synchronization works only for cooperating accesses.

## Source D203

[WG21 condition_variable](https://eel.is/c++draft/thread.condition.condvar)

Inspected: Atomic unlock/wait/relock, spurious wakeups, timed waits and terminate on failed lock postcondition.

Limits: C++23 scope; no fairness or end-to-end execution deadline inferred.

## Source D204

[WG21 parallel algorithm execution](https://eel.is/c++draft/algorithms.parallel.exec)

Inspected: par/par_unseq execution permissions, races/deadlocks, sequential fallback and forward progress.

Limits: C++23 facilities; no universal concurrent execution or speedup promise.

## Source D205

[WG21 parallel algorithm exceptions](https://eel.is/c++draft/algorithms.parallel.exceptions)

Inspected: Allocation failure and execution-policy-dependent uncaught element exceptions.

Limits: C++23 scope; standard-policy terminate rule paired with except.terminate.

## Source D206

[WG21 expected observers](https://eel.is/c++draft/expected.object.obs)

Inspected: Engagement test, value throws bad_expected_access carrying E, unchecked value/error observer requirements.

Limits: C++23 established observers only; later has_error, error_or and hardened-contract wording excluded.

## Source D207

[WG21 noexcept operator](https://eel.is/c++draft/expr.unary.noexcept)

Inspected: Unevaluated operand and constant bool determined by potentially-throwing expression.

Limits: C++23-established binary exception effect, not arbitrary effect rows.

## Source D208

[WG21 coroutine handle resumption and destruction](https://eel.is/c++draft/coroutine.handle.resumption)

Inspected: resume/destroy require a suspended coroutine, final-suspend restriction on resume, cross-agent and concurrent-resumption limits.

Limits: C++23-established coroutine-handle contract; no scheduler, thread-identity or implicit synchronization guarantee.

## Source D209

[Nix builder and store trust configuration](https://nix.dev/manual/nix/2.28/command-ref/conf-file)

Inspected: sandbox, sandbox-fallback, sandbox-paths, timeout, require-sigs and trusted-public-keys.

Limits: 2.28.8 manual; Linux namespaces; fixed-output network exception and administrator trust apply.

## Source D210

[Clang compiler plugins](https://releases.llvm.org/20.1.0/tools/clang/docs/ClangPlugins.html)

Inspected: FrontendAction/AST traversal during compilation; dynamically loaded plugins, pragma and attribute handlers.

Limits: Fixed Clang 20.1.0; native compiler extension, not ISO macro semantics or sandbox.

## Source D211

[GNU statement-expression macro capture counterexample](https://gcc.gnu.org/onlinedocs/gcc/Statement-Exprs.html)

Inspected: maxint local-name shadowing example and single-evaluation versus hygiene distinction.

Limits: Rolling GCC manual; GNU extension, not a current hygienic macro system.

## Source D212

[ZL hygienic macro research](https://www.schemeworkshop.org/2011/papers/Atkinson2011.pdf)

Inspected: Introduction and section 7 implementation scope: C/C++-compatible research language with an extended C-like core.

Limits: 2011 Atkinson/Flatt paper; no inspected C23/C++23-compatible release. Historical alternative only.

## Source D213

[WG21 token-injection proposal](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2024/p3294r0.html)

Inspected: Sections 4-5 explain hygiene motivation and proposed token injection.

Limits: 2024 proposal, not C++23 or an inspected current qualified implementation.

## Source D214

[libgccjit typed code construction](https://gcc.gnu.org/onlinedocs/jit/intro/tutorial02.html)

Inspected: Concrete square-function construction with typed parameters, expressions, blocks, compilation and invocation.

Limits: Rolling manual identifies 17.0.0 experimental; C API usable by C/C++, not source quotation or memory-safety proof.

## Source D215

[libgccjit compilation and ownership](https://gcc.gnu.org/onlinedocs/jit/topics/compilation.html)

Inspected: Context compilation, failed-context errors, result ownership and machine-code access.

Limits: 17.0.0 experimental documentation; client must respect result lifetime and function-pointer ABI.

## Source D216

[clangd editor features](https://clangd.llvm.org/features)

Inspected: Diagnostics, contextual completion, signature help, references, hover and rename limitations.

Limits: Rolling docs; correct compile configuration and editor integration matter; no typed-hole runtime.

## Source D217

[Clang RecoveryExpr boundaries](https://clang.llvm.org/doxygen/classclang_1_1RecoveryExpr.html)

Inspected: Detailed Description: malformed-expression subtrees, known return-type preservation, no C++ semantic meaning.

Limits: Rolling implementation reference; not an inspected source-level typed-hole protocol.

## Source D218

[Conan lockfile tutorial](https://docs.conan.io/2/tutorial/versioning/lockfiles.html)

Inspected: Recipe-version/revision snapshot, conditional architecture dependencies, strict versus partial locks.

Limits: 2.33.0 view; sample packages intentionally build nothing; no bit-identical binary guarantee.

## Source D219

[Conan dependency installation](https://docs.conan.io/2/reference/commands/install.html)

Inspected: install dependency graph, build/host profiles, --no-remote and strict lockfile options.

Limits: Rolling Conan 2 documentation identifies 2.33.0; not ISO tooling or a network sandbox.

## Source D220

[Reproducible Builds definition](https://reproducible-builds.org/docs/definition/)

Inspected: Identical source, build environment and instructions; environment/tool versions and bit-identical output criterion.

Limits: Rolling project guidance; requirements, not a C/C++ output guarantee.

## Source D221

[Reproducible Builds timestamps](https://reproducible-builds.org/docs/timestamps/)

Inspected: Timestamp nondeterminism and SOURCE_DATE_EPOCH strategy.

Limits: Rolling guidance; only cooperating tools honor the variable.

## Source D222

[Reproducible Builds archive metadata](https://reproducible-builds.org/docs/archives/)

Inspected: Archive order, timestamps, owner/group and permission metadata.

Limits: Rolling project guidance; must qualify the actual archiver and flags.

## Source D223

[Conan advisory audit](https://docs.conan.io/2/reference/commands/audit.html)

Inspected: scan transitive dependencies, list direct references, providers, contexts and severity threshold.

Limits: 2.33.0; experimental since 2.14; known advisories and provider coverage only.

## Source D224

[CMake related build directories](https://cmake.org/cmake/help/latest/command/add_subdirectory.html)

Inspected: Immediate processing of child CMakeLists and separate source/binary directories.

Limits: Rolling CMake page reports 4.4.4; build organization, not dependency resolution.

## Source D225

[GDB optimized-code debugging](https://www.sourceware.org/gdb/current/onlinedocs/gdb.html/Optimized-Code.html)

Inspected: Debug information and optimized-out variables, reordered execution, inline/tail-call boundaries.

Limits: Rolling GDB manual; target support and debug information required.

## Source D226

[GDB execution control](https://www.sourceware.org/gdb/current/onlinedocs/gdb.html/Stopping.html)

Inspected: Breakpoints, watchpoints, catchpoints and stop/resume workflow.

Limits: Rolling GDB manual; debugger is external authority, not ISO execution semantics.

## Source D227

[clang-format](https://releases.llvm.org/20.1.0/tools/clang/docs/ClangFormat.html)

Inspected: C/C++ formatter invocation, .clang-format style configuration and output/check modes.

Limits: Fixed 20.1.0; configurable formatting, not one ISO canonical style.

## Source D228

[LLVM libFuzzer](https://releases.llvm.org/20.1.0/docs/LibFuzzer.html)

Inspected: Coverage-guided input mutation, C callback harness, sanitizer integration and deterministic/resettable target requirements.

Limits: Fixed 20.1.0 documentation; execution feedback is not exhaustive verification; no run.

## Source D229

[ccache compilation reuse](https://ccache.dev/manual/4.11.3.html)

Inspected: Common hashes, direct/preprocessor/depend modes, source/include invalidation and sloppiness caveats.

Limits: Fixed 4.11.3 manual; unsafe relaxations and unsupported inputs can defeat correctness; no timing claim.

## Source D230

[clangd language-server entry](https://clangd.llvm.org/)

Inspected: Language Server Protocol and C/C++ editor integration.

Limits: Rolling primary page; no installed client/version qualification.

## Source D231

[Valgrind Massif resource profiling](https://valgrind.org/docs/manual/ms-manual.html)

Inspected: Heap snapshots/allocation trees, malloc/new interception, optional stacks and modeled allocator overhead.

Limits: Rolling manual; instrumented profile is not native wall-clock performance or exact allocator internals.

## Source D232

[GCC structured diagnostic output](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Diagnostic-Message-Formatting-Options.html)

Inspected: SARIF 2.1.0 sinks; legacy JSON deprecation; experimental output keys.

Limits: Fixed GCC 15.2.0; no inspected promise of unchanged diagnostic identifiers across compiler versions.

## Source D233

[OASIS SARIF 2.1.0](https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html)

Inspected: Sections 3.14.27 columnKind, 3.27.5 ruleId, 3.30.5-8 line/column boundaries.

Limits: Stable interchange schema, not proof that every GCC error has a stable unique rule ID.

## Source D234

[CMake test registration](https://cmake.org/cmake/help/latest/command/add_test.html)

Inspected: enable_testing, named executable commands, target substitution, failure and cross-compilation rules.

Limits: Rolling CMake 4.4.4 view; explicit registration, not universal source-annotation discovery.

## Source D235

[CTest discovery and execution](https://cmake.org/cmake/help/latest/manual/ctest.1.html)

Inspected: Test selection/execution, --show-only=json-v1 discovery and JUnit results.

Limits: Rolling 4.4.4; execution not performed in this research.

## Source D236

[C++ conditional inclusion](https://eel.is/c++draft/cpp.cond)

Inspected: Preprocessing condition selection and defined/feature tests.

Limits: Rolling clause; C++23-established directives only, excluding later embed/reflection additions.

## Source D237

[C++ defaulted comparison derivation](https://eel.is/c++draft/class.compare.default)

Inspected: Defaulted member/friend comparison and expanded subobject order; fixed N4950 [class.compare.default] cross-check.

Limits: Rolling clause; only C++23 rules, not later language additions.

## Source D238

[C++ token replacement](https://eel.is/c++draft/cpp.replace)

Inspected: Object/function-like macro replacement, arguments, token stringizing/pasting and rescanning.

Limits: Rolling clause; C++23 token preprocessing only.

## Source D239

[C++ attributes](https://eel.is/c++draft/dcl.attr.grammar)

Inspected: Structured attribute tokens/arguments, declaration appertainment and unsupported attribute rules.

Limits: Rolling clause; C++23 syntax checked against fixed N4950; no reflection annotations assumed.

## Source D240

[Clang-Repl](https://releases.llvm.org/20.1.0/tools/clang/docs/ClangRepl.html)

Inspected: Interactive C++ incremental compilation/JIT, value printing and ParseAndExecute interaction with compiled functions.

Limits: Fixed 20.1.0; native execution with host integration, not an untrusted-code sandbox.

## Source D241

[Qt runtime properties](https://doc.qt.io/qt-6/qobject.html)

Inspected: Dynamic property creation/removal, runtime string lookup, QVariant and property enumeration.

Limits: Rolling Qt 6.12.0; QObject property system, not runtime changes to C++ class layout.

## Source D242

[Protobuf C++ generated schema](https://protobuf.dev/reference/cpp/cpp-generated/)

Inspected: Generated messages, descriptors/field types/reflection, full versus lite runtime.

Limits: Rolling generator guide; explicit .proto schema, not arbitrary C++ object serialization.

## Source D243

[C++ stacktrace capture](https://eel.is/c++draft/stacktrace.basic)

Inspected: current-thread capture, allocator use, skip/max-depth and empty result on capture initialization failure.

Limits: Rolling clause; fixed N4950 19.6 checked; later hardened-precondition wording not adopted.

## Source D244

[C++ stacktrace entries](https://eel.is/c++draft/stacktrace.entry)

Inspected: Entry description, source file/line information and implementation-dependent availability.

Limits: Rolling clause; C++23 established metadata, no local-variable/frame mutation interface.

## Source D245

[clang-tidy](https://releases.llvm.org/20.1.0/tools/clang/tools/extra/docs/clang-tidy/index.html)

Inspected: Extensible static checks, compile database, check selection and suppression.

Limits: Fixed 20.1.0; checks are not a correctness proof.

## Source D246

[RapidCheck property testing](https://github.com/emil-e/rapidcheck)

Inspected: README generated properties, counterexample shrinking, generator support and C++11 requirement.

Limits: Rolling upstream README with historical compiler examples; no current compiler qualification.

## Source D247

[C++23 file-buffer close](https://timsong-cpp.github.io/cppwp/n4950/filebuf.members)

Inspected: Flush/unshift/close even after failure, null return and delayed rethrow.

Limits: Fixed C++23 working draft N4950 HTML mirror, not later rolling draft or implementation qualification.

## Source D248

[C++23 filesystem operations](https://timsong-cpp.github.io/cppwp/n4950/fs.op.funcs)

Inspected: Filesystem operation declarations and rename: as-if POSIX behavior, existing targets, symbolic links and error overloads.

Limits: Fixed C++23 working draft N4950 HTML mirror, not later rolling draft or implementation qualification.

## Source D249

[C++23 recursive directory iteration](https://timsong-cpp.github.io/cppwp/n4950/fs.class.rec.dir.itr)

Inspected: Symlink follow opt-in, permission skip options, error handling and cycle end-unreachability.

Limits: Fixed C++23 working draft N4950 HTML mirror, not later rolling draft or implementation qualification.

## Source D250

[libuv subprocesses](https://docs.libuv.org/en/v1.x/process.html)

Inspected: uv_process_options_t, stdio mapping, spawn failures, close/exit, signals and best-effort descriptor inheritance.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D251

[libuv handle closing](https://docs.libuv.org/en/v1.x/handle.html)

Inspected: uv_close asynchronous callbacks, descriptor closure and pending-request cancellation.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D252

[libuv TCP](https://docs.libuv.org/en/v1.x/tcp.html)

Inspected: bind/connect/listen via stream, sockaddr, keepalive versus deadline and close_reset.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D253

[libuv UDP](https://docs.libuv.org/en/v1.x/udp.html)

Inspected: UV_UDP_PARTIAL, recv callback zero/empty datagram distinction, sender address lifetime and send queues.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D254

[libcurl API overview](https://curl.se/libcurl/c/libcurl.html)

Inspected: C API easy/multi/share/URL scope, linking/build dependencies and handle use.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D255

[libcurl multi transfers](https://curl.se/libcurl/c/libcurl-multi.html)

Inspected: Application-driven concurrent transfers, completion messages, remove/easy cleanup/multi cleanup, blocking resolver exception.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D256

[GNU libmicrohttpd server reference](https://www.gnu.org/software/libmicrohttpd/manual/libmicrohttpd.html)

Inspected: Indexed primary sections: MHD_start_daemon/default URI callback, response status, CONNECTION_MEMORY_LIMIT/CONNECTION_LIMIT/TIMEOUT and NOTIFY_COMPLETED.

Limits: Historical reference-manual view (0.9.71 header); only indexed primary section extracts accessible. Full HTML, split HTML and PDF fetches timed out. No current production/security release qualification.

## Source D257

[nlohmann JSON numeric mapping](https://json.nlohmann.me/features/types/number_handling/)

Inspected: Default int64/uint64/double storage, integer fallback, floating overflow and precision.

Limits: Rolling documentation includes unreleased 3.13.0 changes; not an installed or released-version qualification.

## Source D258

[nlohmann JSON malformed input](https://json.nlohmann.me/api/basic_json/parse/)

Inspected: parse_error, discarded mode, comment/trailing-comma defaults, Unicode errors and NUL-end-of-input default.

Limits: Rolling documentation; new configuration macros and signatures not assumed present in older releases.

## Source D259

[nlohmann JSON serialization](https://json.nlohmann.me/api/basic_json/dump/)

Inspected: dump parameters, strict/replace/ignore UTF-8 policy, type_error.316, exception guarantee and linear complexity.

Limits: Rolling upstream documentation, inspected 2026-10-03; not a bound installed release.

## Source D260

[SQLite C/C++ binding](https://www.sqlite.org/cintro.html)

Inspected: Connection/prepared-statement workflow open/prepare/bind/step/column/finalize/close; introduction scope.

Limits: Rolling SQLite 3 documentation; actual engine version, build/threading options and journal mode remain deployment inputs.

## Source D261

[ODBC interface/driver boundary](https://learn.microsoft.com/en-us/sql/odbc/reference/what-is-odbc?view=sql-server-ver17)

Inspected: ODBC 3.x API, Driver Manager and DBMS-specific implementations; interface does not add engine capabilities.

Limits: Official ODBC documentation, SQL Server v17 documentation view, not a specific installed driver.

## Source D262

[C++23 wall time](https://timsong-cpp.github.io/cppwp/n4950/time.clock.system)

Inspected: system_clock/sys_time epoch excluding leap seconds, calendar mapping and precision conversion.

Limits: Fixed C++23 working draft N4950 HTML mirror, not later rolling draft or implementation qualification.

## Source D263

[C++23 steady elapsed clock](https://timsong-cpp.github.io/cppwp/n4950/time.clock.steady)

Inspected: Nondecreasing time points, steady rate and no adjustment.

Limits: Fixed C++23 working draft N4950 HTML mirror, not later rolling draft or implementation qualification.

## Source D264

[C++23 time-zone database](https://timsong-cpp.github.io/cppwp/n4950/time.zone)

Inspected: tzdb.version/locate/reload; local_info, throwing ambiguous/gap conversion and choose policy.

Limits: Fixed C++23 working draft N4950 HTML mirror, not later rolling draft or implementation qualification.

## Source D265

[C++23 random generation](https://timsong-cpp.github.io/cppwp/n4950/rand)

Inspected: Engines/distributions and random_device nondeterministic intent, permitted engine fallback and failure.

Limits: Fixed C++23 working draft N4950 HTML mirror, not later rolling draft or implementation qualification.

## Source D266

[OpenSSL cryptographic random bytes](https://docs.openssl.org/3.5/man3/RAND_bytes/)

Inspected: RAND_bytes/ex/private provider selection, OS entropy/error state, return 1/-1/0.

Limits: OpenSSL 3.5 documentation; entropy/provider configuration must be qualified.

## Source D267

[OpenSSL libcrypto providers](https://docs.openssl.org/3.5/man7/ossl-guide-libcrypto-introduction/)

Inspected: EVP algorithm fetching, loaded contexts/properties, encryption/digest/MAC/KDF distinction.

Limits: OpenSSL 3.5 guide; API availability is not FIPS validation of a deployment.

## Source D268

[OpenSSL maintenance policy](https://openssl-library.org/policies/releasestrat/index.html)

Inspected: 3.5 LTS support through 2030-04-08; version policy.

Limits: Policy last modified 2026-05-07; no particular module/certificate/security assessment.

## Source D269

[GLib external key files](https://docs.gtk.org/glib/struct.KeyFile.html)

Inspected: INI-like groups/keys, load/save and typed getters.

Limits: Rolling GLib 2.89.x/2.90.0 generated pages, not a pinned release; external C API usable from C/C++.

## Source D270

[GLib checked configuration conversion](https://docs.gtk.org/glib/method.KeyFile.get_integer.html)

Inspected: Missing key, invalid/out-of-range integer errors; zero result requires inspecting GError.

Limits: Rolling GLib 2.89.x/2.90.0 generated pages, not a pinned release; external C API usable from C/C++.

## Source D271

[GLib structured logging](https://docs.gtk.org/glib/func.log_structured.html)

Inspected: Key-value fields and writer callback; fatal ERROR abort; unhandled writer has no implicit fallback.

Limits: Rolling GLib 2.89.x/2.90.0 generated pages, not a pinned release; external C API usable from C/C++.

## Source D272

[Protobuf binary schema evolution](https://protobuf.dev/programming-guides/proto3/)

Inspected: Updating Message Type: field-number preservation, added fields, conditional numeric compatibility, JSON/text differences.

Limits: Proto3 binary-wire rules; not blanket source/ABI/runtime-version compatibility.

## Source D273

[C++23 unformatted input](https://timsong-cpp.github.io/cppwp/n4950/istream.unformatted)

Inspected: read/gcount, EOF/fail bits and exception masks.

Limits: Fixed C++23 working draft N4950 HTML mirror, not later rolling draft or implementation qualification.

## Source D274

[C++23 unformatted output](https://timsong-cpp.github.io/cppwp/n4950/ostream.unformatted)

Inspected: write stopping on failure, badbit, flush/pubsync and exception policy.

Limits: Fixed C++23 working draft N4950 HTML mirror, not later rolling draft or implementation qualification.

## Source D275

[C++23 path values](https://timsong-cpp.github.io/cppwp/n4950/fs.class.path)

Inspected: Native/generic path representation, append/decomposition and lexical normalization versus filesystem resolution.

Limits: Fixed C++23 working draft N4950 HTML mirror, not later rolling draft or implementation qualification.

## Source D276

[C++23 directory order](https://timsong-cpp.github.io/cppwp/n4950/fs.class.directory.iterator)

Inspected: Unspecified enumeration order and visibility of concurrent additions/removals.

Limits: Fixed C++23 working draft N4950 HTML mirror, not later rolling draft or implementation qualification.

## Source D277

[Linux secure temporary creation](https://man7.org/linux/man-pages/man3/mkstemp.3.html)

Inspected: XXXXXX mutable template, O_EXCL, 0600, returned descriptor and EEXIST/error cases.

Limits: Linux man-pages 6.19; platform API, not all ISO temporary-file permission guarantees.

## Source D278

[Linux rename atomicity](https://man7.org/linux/man-pages/man2/rename.2.html)

Inspected: Atomic existing-destination replacement, symlinks, error preservation and EXDEV across mounts.

Limits: Linux man-pages 6.19; POSIX-flavored platform contract, not C rename universally.

## Source D279

[Linux durability boundary](https://man7.org/linux/man-pages/man2/fsync.2.html)

Inspected: File data/metadata synchronization, separate directory fsync and reported I/O errors.

Limits: Linux man-pages 6.19; filesystem/device qualification remains.

## Source D280

[Linux inotify limitations](https://man7.org/linux/man-pages/man7/inotify.7.html)

Inspected: Event masks, coalescing, IN_Q_OVERFLOW, nonrecursive watches, lost events and rebuilding cached state.

Limits: Linux man-pages 6.19; Linux API only, not portable file-watcher semantics.

## Source D281

[CLI11 parser construction](https://raw.githubusercontent.com/CLIUtils/CLI11/main/README.md)

Inspected: Usage/error catch, flags/options/positional spelling, add_subcommand and callbacks.

Limits: Rolling upstream main README, C++11+; unreleased features distinguished, no pinned dependency.

## Source D282

[libuv streams](https://docs.libuv.org/en/v1.x/stream.html)

Inspected: read callbacks, EOF/zero, buffer ownership, queued writes/try_write, shutdown and write_queue_size.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D283

[libuv system name resolution](https://docs.libuv.org/en/v1.x/dns.html)

Inspected: getaddrinfo hints/results, callback/synchronous modes, error and freeaddrinfo.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D284

[libuv cancellation](https://docs.libuv.org/en/v1.x/request.html)

Inspected: uv_cancel supported request types, executing-request failure, callbacks and retained memory.

Limits: Rolling libuv 1.x API, including separately marked later 1.x additions; not a particular deployed build or OS qualification.

## Source D285

[libcurl URL components](https://curl.se/libcurl/c/libcurl-url.html)

Inspected: CURLU ownership, parse/set/get, relative URLs, opt-in encoding/decoding and appended queries.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D286

[libcurl redirects](https://curl.se/libcurl/c/CURLOPT_FOLLOWLOCATION.html)

Inspected: Default disabled; modes added 8.13, POST 301/302/303 behavior, protocol limits and credential/custom-header boundaries.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D287

[curl certificate verification](https://curl.se/docs/sslcerts.html)

Inspected: Default certificate/hostname checks; Schannel/native roots, Apple SecTrust and file-store/backend qualifications.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D288

[libcurl TLS version policy](https://curl.se/libcurl/c/CURLOPT_SSLVERSION.html)

Inspected: Minimum/maximum options, TLS 1.2 default minimum since 8.16 and backend/version qualifications.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D289

[libcurl response status](https://curl.se/libcurl/c/CURLINFO_RESPONSE_CODE.html)

Inspected: Last response code, zero before a response, separate proxy CONNECT status.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D290

[libcurl response headers](https://curl.se/libcurl/c/CURLOPT_HEADERFUNCTION.html)

Inspected: Whole non-NUL lines, all intermediate responses, short-return abort and response-boundary parsing.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D291

[libcurl body callback](https://curl.se/libcurl/c/CURLOPT_WRITEFUNCTION.html)

Inspected: Non-NUL chunks, callback byte count, short-return error/abort, pause and default fwrite.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D292

[libcurl upload streaming](https://curl.se/libcurl/c/CURLOPT_READFUNCTION.html)

Inspected: Caller buffer/count, EOF, premature EOF, abort/pause, default fread and redirect rewind.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D293

[libcurl pause/backpressure](https://curl.se/libcurl/c/curl_easy_pause.html)

Inspected: Read/write pause, cached-data replay, same-thread use and paused low-speed exemption; default-window 10 MB multiplexing example versus larger windows and uncompressed-chunk caching.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D294

[libcurl active-transfer removal](https://curl.se/libcurl/c/curl_multi_remove_handle.html)

Inspected: Halts this transfer outside callbacks; incomplete transfer can force connection closure, other transfers unaffected.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D295

[libcurl idle reuse age](https://curl.se/libcurl/c/CURLOPT_MAXAGE_CONN.html)

Inspected: Connection reuse rejection after idle age; default 118 seconds, not active eviction timer.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D296

[libcurl connection reuse](https://everything.curl.dev/transfers/conn/reuse.html)

Inspected: Easy versus multi pool ownership, completion/reuse, hostname-first lookup, idle limits and reasons reuse is rejected.

Limits: Rolling libcurl maintainer book, inspected 2026-10-03; protocol/backend/build remain deployment-specific.

## Source D297

[libcurl connect timeout](https://curl.se/libcurl/c/CURLOPT_CONNECTTIMEOUT.html)

Inspected: DNS and handshake phase, default 300 seconds, total timeout interaction.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D298

[libcurl total timeout](https://curl.se/libcurl/c/CURLOPT_TIMEOUT.html)

Inspected: Total transfer including connect/queue, default zero, low-speed alternatives and resolver signal caveat.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D299

[libcurl cookie input](https://curl.se/libcurl/c/CURLOPT_COOKIEFILE.html)

Inspected: Cookie engine activation, empty jar, import formats, domain omission and missing-file behavior.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D300

[libcurl cookie persistence](https://curl.se/libcurl/c/CURLOPT_COOKIEJAR.html)

Inspected: Cleanup-time file writing, inability to report write failure, permissions and directory authority.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D301

[curl cookie policy](https://curl.se/docs/http-cookies.html)

Inspected: Domain/path matching, secure localhost and optional PSL super-cookie rejection.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D302

[libcurl WebSocket client](https://curl.se/libcurl/c/libcurl-ws.html)

Inspected: HTTP/1 upgrade, frames/chunks/fragmentation, control frames, no extensions, ping/pong and callback/connect-only models.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D303

[libcurl WebSocket sending](https://curl.se/libcurl/c/curl_ws_send.html)

Inspected: Partial sent count, fragmented/partial frames and callback-context blocking.

Limits: Rolling libcurl manual, with explicit introduction/default-change versions where material; optional protocol/TLS/resolver builds, not a deployed 8.x binary.

## Source D304

[libcsv parser/writer manual](https://raw.githubusercontent.com/rgamble/libcsv/master/csv.3)

Inspected: csv_parse/fini/free, default permissive versus STRICT+STRICT_FINI, callbacks, delimiter/quote and write functions.

Limits: Upstream rolling manual dated 20 August 2021, not a pinned current binary.

## Source D305

[libxml2 parsing and entity controls](https://gnome.pages.gitlab.gnome.org/libxml2/html/parser_8h.html)

Inspected: Tree/push/SAX interfaces, NOENT/NO_XXE, DTDVALID, NONET 2.15 change and max amplification default 5.

Limits: Rolling API; NO_XXE since 2.13, custom loader since 2.14, network-client removal 2.15. No absolute memory/time bound.

## Source D306

[toml++ TOML parsing and formatting](https://raw.githubusercontent.com/marzer/tomlplusplus/master/README.md)

Inspected: TOML 1.0.0 plus opt-in unreleased features, C++17, parse_file/value access and stream serialization, exception/no-exception configurations.

Limits: Rolling unpinned upstream README, not uniform latest TOML support across providers.

## Source D307

[zlib streaming and checksums](https://zlib.net/manual.html)

Inspected: 1.3.1 inflate/deflate Init2 wrappers, avail_in/out, terminal/error returns, End cleanup, gzip members and CRC32/Adler32.

Limits: Published 1.3.1 manual; no installed binary or benchmark.

## Source D308

[libarchive extraction policy](https://raw.githubusercontent.com/libarchive/libarchive/master/libarchive/archive_write_disk.3)

Inspected: archive_write_disk overwrite defaults, secure absolute/dotdot/symlink flags and SAFE_WRITES per-file staging.

Limits: Rolling upstream manual; extraction guard options are not a complete sandbox or automatic output/time quota.

## Source D309

[libarchive read/write/extract lifecycle](https://github.com/libarchive/libarchive/wiki/Examples)

Inspected: List contents, basic write, complete extractor and error handling: read_next_header/data, write_header/data, close/free and WARN/FAILED/FATAL.

Limits: Rolling maintainer examples, last edited 2025-12-22 in inspected view; simplified examples are not a secure extraction policy.

## Source D310

[ODBC query workflow](https://learn.microsoft.com/en-us/sql/odbc/reference/develop-app/step-3-build-and-execute-an-sql-statement?view=sql-server-ver17)

Inspected: SQLBindParameter, SQLExecDirect and SQLPrepare/SQLExecute.

Limits: Official ODBC documentation, SQL Server v17 view; provider conformance, diagnostics and deployment separate.

## Source D311

[SQLite runtime engine version](https://www.sqlite.org/c3ref/libversion.html)

Inspected: Library version/source ID versus header macros and matching qualification.

Limits: Rolling SQLite 3 documentation; actual engine version, build/threading options and journal mode remain deployment inputs.

## Source D312

[SQLite connection teardown](https://www.sqlite.org/c3ref/close.html)

Inspected: close BUSY retains connection; close_v2 zombie until children released; open-transaction rollback at destruction.

Limits: Rolling SQLite 3 documentation; actual engine version, build/threading options and journal mode remain deployment inputs.

## Source D313

[SQLite transaction modes/errors](https://www.sqlite.org/lang_transaction.html)

Inspected: BEGIN/COMMIT/ROLLBACK, deferred/immediate/exclusive, one writer, BUSY retry and journal-OFF limitation.

Limits: Rolling SQLite 3 documentation; actual engine version, build/threading options and journal mode remain deployment inputs.

## Source D314

[SQLite isolation](https://www.sqlite.org/isolation.html)

Inspected: Separate connections, shared-cache/read_uncommitted exception and WAL snapshots.

Limits: Rolling SQLite 3 documentation; actual engine version, build/threading options and journal mode remain deployment inputs.

## Source D315

[SQLite interruption scope](https://www.sqlite.org/c3ref/interrupt.html)

Inspected: Earliest opportunity, nearly finished operation may complete, connection lifetime and explicit-transaction DML rollback.

Limits: Rolling SQLite 3 documentation; actual engine version, build/threading options and journal mode remain deployment inputs.

## Source D316

[OpenSSL incremental digests](https://docs.openssl.org/3.5/man3/EVP_DigestInit/)

Inspected: EVP_MD_fetch, Init/Update/Final/free, failure returns and invalid follow-up after failed initialization.

Limits: OpenSSL 3.5 documentation; algorithm selection is not keyed authentication/password hashing.

## Source D317

[Prometheus C++ registry/exporter](https://github.com/jupp0r/prometheus-cpp)

Inspected: Counter families and labelsets, application-owned registry lifetime, Exposer scraping, C++17 and optional push/compression dependencies.

Limits: Rolling upstream README; not a pinned binary or automatic cardinality budget.

## Source D318

[Prometheus aggregation/cardinality guidance](https://prometheus.io/docs/practices/instrumentation/)

Inspected: Counters versus gauges, reset/rate semantics, each labelset costs a time series and application label budgeting.

Limits: Backend instrumentation guidance, not automatic enforcement by client libraries.

## Source D319

[Clang 20.1.0 toolchain](https://releases.llvm.org/20.1.0/tools/clang/docs/Toolchain.html)

Inspected: Introduction, tools pipeline and runtime-library boundaries.

Limits: Fixed 20.1.0; GCC-compatible driver on POSIX-like targets, not every target or language feature.

## Source D320

[Clang 20.1.0 cross compilation](https://releases.llvm.org/20.1.0/tools/clang/docs/CrossCompilation.html)

Inspected: Target triple, CPU/FPU/ABI options, sysroot and target dependencies.

Limits: Fixed 20.1.0; compilation is not target execution qualification.

## Source D321

[LLVM 20.1.0 lli](https://releases.llvm.org/20.1.0/docs/CommandGuide/lli.html)

Inspected: Description, force-interpreter, architecture override and library loading.

Limits: Fixed 20.1.0; host architecture only, not an emulator or sandbox.

## Source D322

[Emscripten building projects](https://emscripten.org/docs/compiling/Building-Projects.html)

Inspected: emcc/em++, output suffixes, standalone WASI initialization, libraries and ports.

Limits: Rolling 6.0.12-git development documentation inspected 2026-10-03; not an installed release qualification.

## Source D323

[GCC 15.2 link options](https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Link-Options.html)

Inspected: static/static-pie, static-libstdc++, nostdlib and compiler support routines.

Limits: Target-dependent availability; linking options do not eliminate OS/ABI obligations.

## Source D324

[Microsoft x64 calling convention](https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention?view=msvc-170)

Inspected: Calling convention defaults, parameter passing, returns and stack rules.

Limits: MSVC-170 documentation view inspected 2026-10-03; Windows x64 ABI, not ISO portability.

## Source D325

[Microsoft C interface DLL exports](https://learn.microsoft.com/en-us/cpp/build/exporting-c-functions-for-use-in-c-or-cpp-language-executables?view=msvc-170)

Inspected: C/C++ header linkage example and DLL import/export guidance.

Limits: MSVC-170 documentation view; a C interface does not standardize arbitrary C++ object layouts.

## Source D326

[Clang 20.1.0 OpenMP support](https://releases.llvm.org/20.1.0/tools/clang/docs/OpenMPSupport.html)

Inspected: GPU offloading, data-sharing modes, CUDA-device restrictions and implementation-status tables.

Limits: Fixed 20.1.0; supported OpenMP regions, not arbitrary host-program migration.

## Source D327

[LSP 3.17 WorkspaceEdit](https://raw.githubusercontent.com/microsoft/language-server-protocol/gh-pages/_specifications/lsp/3.17/types/workspaceEdit.md)

Inspected: documentChanges capabilities and abort/transactional/textOnlyTransactional/undo failure modes.

Limits: Versioned protocol text on rolling specification repository; capability contract, not a demonstrated client's implementation.

## Source D328

[LSP 3.17 TextDocumentEdit](https://raw.githubusercontent.com/microsoft/language-server-protocol/gh-pages/_specifications/lsp/3.17/types/textDocumentEdit.md)

Inspected: Optional version identifier, before/after document version and nonoverlapping edits.

Limits: Versioned protocol text; does not bind a whole build dependency graph.

## Source D329

[clangd protocol extensions](https://clangd.llvm.org/extensions)

Inspected: Force diagnostics generation and symbolInfo name/containerName/usr/id fields.

Limits: Rolling documentation inspected 2026-10-03; extensions may evolve or disappear.

## Source D330

[libclang cross-reference API](https://clang.llvm.org/doxygen/group__CINDEX__CURSOR__XREF.html)

Inspected: clang_getCursorUSR, spelling and display-name distinction; cross-translation-unit entity matching.

Limits: Rolling API documentation; arbitrary rename/move/compiler-version identity continuity not established.

## Source D331

[tang-hi clangd MCP tool declarations](https://raw.githubusercontent.com/tang-hi/clangd-mcp/main/server.py)

Inspected: Reference/context limits, workspace symbol limits and returned list/dictionary shapes.

Limits: Unpinned main inspected 2026-10-03; no execution or end-to-end C workspace qualification.

## Source D332

[tang-hi clangd MCP README](https://raw.githubusercontent.com/tang-hi/clangd-mcp/main/README.md)

Inspected: C/C++ bridge scope, prerequisites, HTTP MCP setup and tool inventory.

Limits: Actively developed unpinned main; README example prerequisite is a C++ workspace.

## Source D333

[tang-hi context analyzer](https://raw.githubusercontent.com/tang-hi/clangd-mcp/main/src/core/context_analyzer.py)

Inspected: find_references and search_symbols cap loops and return shapes, lines 280-337 and 458-481.

Limits: Unpinned main; downstream list bounds are not upstream query/time/memory bounds or completeness certificates.

## Source D334

[VS Code agent approvals](https://code.visualstudio.com/docs/agents/run/approvals)

Inspected: Manual/default permissions, per-tool approval, terminal rules and bypass/sandbox limitations.

Limits: Rolling documentation inspected 2026-10-03; configuration-dependent policy, not language security.

## Source D335

[Multi-SWE-bench study](https://arxiv.org/html/2504.02605v1)

Inspected: Sections 3.1.3-3.1.4, 5 and 6; Tables 4, 7 and 8 C/C++ columns.

Limits: Inspected v1 HTML (2025 paper); reported benchmark results, not locally reproduced or causal language comparisons.

## Source D336

[Multi-SWE-bench evaluation README](https://raw.githubusercontent.com/multi-swe-bench/multi-swe-bench/main/README.md)

Inspected: Evaluation patch/dataset inputs, container construction, configuration, final report and logs.

Limits: Rolling main inspected 2026-10-03; optional fuzzy patch override must be separately recorded.

## Source D337

[MCP Language Server README](https://raw.githubusercontent.com/isaacphi/mcp-language-server/main/README.md)

Inspected: C/C++ clangd configuration, rename/diagnostics tools, beta status and snapshot-test language list.

Limits: Unpinned main; documentation exposes separate tools, not mandatory validation-before-acceptance.

## Source D338

[schuay clangd MCP README](https://github.com/schuay/clangd-mcp)

Inspected: Claude/Gemini MCP-to-LSP architecture, tool mapping, requirements and canned-response test scope.

Limits: Experimental unpinned main; model-neutral protocol does not imply equal agent results.

## Source D339

[clangd crash troubleshooting](https://clangd.llvm.org/troubleshooting)

Inspected: Request, parse and background-index crash behavior; restart may repeat the crash.

Limits: Rolling operational guidance; no inspected bounded corruption-recovery qualification.
