# TypeScript detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/typescript.md) · [Detail owner](../details/typescript.json)

Reviewed: 2026-10-12 UTC. Scope: Rolling official handbook/design/configuration pages inspected 2026-10-03, with TypeScript 2.0/2.7 introduction documentation for initialization checks. Inherited JavaScript follows the rolling ECMAScript draft displayed 2027; checker options, compiler version, emitted target and runtime support are distinct and unexecuted. F03/F04 checkpoint 003 adds rolling ECMAScript/official TS sections, Immutable.js v5 documentation, and upstream package manifests ts-pattern 5.9.0, yallist 5.0.0, d3-array 3.2.4 and @datastructures-js/priority-queue 6.4.0; source snapshots are not installed release qualification. F05/F06 checkpoint 004 uses fixed ECMAScript 2025 and ECMA-402 2025 editions; Node v24.10.0 TextDecoder docs and moving v24 Buffer docs displayed v24.21.0; provider docs/manifests report decimal.js 10.6.0, fraction.js 5.3.4, complex.js 2.4.3 and d3-array 3.2.4. Historical V8/WebAssembly sources qualify boundaries, not present deployment. Official TS checker/lib/target documentation is separate from shared runtime behavior. No runtime or package installation was executed. 2026-10-12 check: TypeScript 6.0 (2026-03-23) and native Go TypeScript 7.0 (2026-07-08) release posts inspected; ES5 target/downlevelIteration are deprecated in 6.0 and rejected by 7.0; strict is default from 6.0. Inherited ECMAScript draft still displays 2027. No compiler or package executed.

Inherited JavaScript mechanisms are named individually; erased checker features are not runtime validation. Checkpoint 002 reviews all 28 F01/F02 questions, including inherited cells; loop contracts remain investigated unknown. Receipt: experiments/process-018/js-ts-basics-review-002.json. Checkpoint 003 reviews all 40 F03/F04 questions per language, including inherited entries, with scoped library alternatives and explicit unresolved cells. No dependency is selected for ANVL. Receipt: experiments/process-018/js-ts-collections-review-003.json. Checkpoint 004 freshly reviews all 30 F05/F06 questions per language, including inherited cells. Checked arithmetic remains investigated unknown; partial labels retain data-version, scalar, saturation or SIMD limits. This documentary coverage is not runtime/provider qualification or an adoption request. Receipt: experiments/process-018/js-ts-text-numeric-review-004.json. 2026-10-12 check: rechecked all F03/F04/F07/F12/F15/F23/F24 claims plus every absent/unknown claim and version statement; corrected 4 version-sensitive notes (F02.for_each, F05.scalar_iteration, F01.definite_initialization, F33.aot_native) for TypeScript 6.0/7.0; filled 29 previously missing priority questions (23 with support, 6 investigated unknowns) from D77-D92 and existing S sources; no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | let and var are reassignable within checker assignability rules; mutating an object's properties is a separate operation. Emitted execution is JavaScript, not a TypeScript-owned runtime. | [D3](#source-d3), [S5](../profiles/typescript.md#source-s5) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | const rejects rebinding at checking; native ECMAScript const enforces it at runtime. Object properties remain mutable unless separately restricted; readonly is not deep runtime freezing. Downlevel emission must not be treated as adding runtime type enforcement. | [D3](#source-d3), [D4](#source-d4), [S5](../profiles/typescript.md#source-s5), [D15](#source-d15) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | Variables follow JavaScript lexical/function scope; functions retain their definition environments. TypeScript checking and downleveling preserve the intended source relationships, not a dynamic caller-chain scope. | [D3](#source-d3), [D4](#source-d4), [D6](#source-d6), [S5](../profiles/typescript.md#source-s5) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | absent | Ordinary JavaScript identifier lookup uses captured outer environments, not caller locals. Direct eval and non-strict with are separate lexical-environment mechanisms, not ordinary dynamic binding. TypeScript types add no caller-chain lookup; strict emission forbids with. | [D4](#source-d4), [D7](#source-d7), [D8](#source-d8), [D14](#source-d14), [S5](../profiles/typescript.md#source-s5) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | Nested let/const bindings can shadow outer names, including loop indices. Same-scope lexical redeclarations and conflicts with var/parameters are rejected; repeated compatible var declarations reuse a binding. | [D3](#source-d3), [D7](#source-d7) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | partial | With strictNullChecks, locals whose types exclude undefined need assignment on every preceding path; strictPropertyInitialization separately checks class fields. Definite-assignment ! can bypass analysis. Native JS temporal-dead-zone checks remain distinct; unchecked/downlevel execution is not guaranteed initialized. 2026-10-12: strict, which enables these checks, is the default from TypeScript 6.0. | [D3](#source-d3), [D10](#source-d10), [D11](#source-d11), [D15](#source-d15), [S5](../profiles/typescript.md#source-s5), [D78](#source-d78) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | Constant enum expressions form a restricted compile-time subset, and const-enum uses can be inlined, distinct from runtime const bindings. preserveConstEnums changes emitted declarations; ambient const enums have isolatedModules and dependency-version-skew limits. This is not general consteval or deep immutability. | [D13](#source-d13) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | JavaScript if/else, switch and value-producing ?: remain; static narrowing does not replace truthiness or switch fall-through at runtime. | [D7](#source-d7), [D5](#source-d5), [S5](../profiles/typescript.md#source-s5) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | JavaScript &&, \|\|, ?? and optional chains skip unneeded evaluation; operand values need not be Boolean. Type checking/erasure does not make falsy and nullish tests equivalent. | [D5](#source-d5), [S5](../profiles/typescript.md#source-s5) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | Typed function signatures describe ordinary JavaScript calls, parameters and return values. Type erasure adds no runtime argument validation; an ordinary body that falls through returns undefined. | [S9](../profiles/typescript.md#source-s9), [S5](../profiles/typescript.md#source-s5), [D5](#source-d5), [D6](#source-d6) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | JavaScript return exits early; automatic semicolon insertion and finally-overrides-return rules remain after checking and emission. | [D7](#source-d7), [S5](../profiles/typescript.md#source-s5) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Self and mutually recursive functions use JavaScript calls and must satisfy checker signatures/inference. Erasure creates no extra runtime recursion allowance; initialized callable values and host stack limits still matter outside qualified tail calls. | [S9](../profiles/typescript.md#source-s9), [S5](../profiles/typescript.md#source-s5), [D6](#source-d6), [D5](#source-d5) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | language | JavaScript assignments produce values; TypeScript additionally checks writable targets and assignability. Logical assignment can skip the right operand and store. | [D5](#source-d5), [S5](../profiles/typescript.md#source-s5) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | language | JavaScript callee-before-arguments and left-to-right argument evaluation remain. Assignment computes its target reference before its right operand; short-circuit or abrupt completion can skip work. Downlevel transformations require compiler/target qualification, not a new evaluation-order model. | [D5](#source-d5), [S5](../profiles/typescript.md#source-s5), [D15](#source-d15) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | while tests truthiness before each iteration, permitting zero body executions. | [S6](../profiles/typescript.md#source-s6) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | language | do/while executes its body before testing. A matching continue still reaches that test; break or return does not. | [S6](../profiles/typescript.md#source-s6) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | for(init; test; update) supports numeric iteration; the programmer's test chooses inclusive/exclusive endpoints. A matching continue runs the update before the next test. | [S6](../profiles/typescript.md#source-s6) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | for...of is a source form; native targets use JavaScript iteration, while ES5 emission depends on downlevelIteration and runtime Symbol.iterator. Without the protocol, index-based iteration can split surrogate pairs. for...in instead traverses property names. 2026-10-12: TypeScript 6.0 deprecates target ES5 and downlevelIteration and 7.0 rejects them, so the ES5 emission route applies only to pre-7.0 compilers. | [S6](../profiles/typescript.md#source-s6), [D12](#source-d12), [D15](#source-d15), [D78](#source-d78), [D77](#source-d77) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | for(;;) omits the test and repeats until an abrupt exit; it is native grammar, not a new loop keyword or termination guarantee. | [S6](../profiles/typescript.md#source-s6) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | break exits the nearest loop or switch; a label can target an enclosing labelled statement. It cannot cross a function boundary. | [S6](../profiles/typescript.md#source-s6), [D7](#source-d7) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | continue targets iteration, not an arbitrary labelled block. Its next step depends on the loop form: while test, do/while bottom test, or for update then test. | [S6](../profiles/typescript.md#source-s6), [D7](#source-d7) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | language | break outer exits an enclosing labelled loop or block; continue outer requires an enclosing iteration target. Labels cannot cross function boundaries or name arbitrary jump destinations. | [D7](#source-d7), [D6](#source-d6) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | absent | Loops are statements and break accepts only an optional label, not a result expression. Specification completion values (observable through eval) are not a source-level break-with-value construct. | [S6](../profiles/typescript.md#source-s6), [D7](#source-d7) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | partial | The emitted JavaScript must meet ECMAScript's strict tail-position rules and run on a supporting engine; TypeScript erasure is no proper-tail-call implementation. WebKit's historical implementation account does not qualify current browser/Node targets, downlevel transforms or pending cleanup. | [D6](#source-d6), [D9](#source-d9), [S5](../profiles/typescript.md#source-s5), [D15](#source-d15) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | Nested source loops with let can have independent/per-iteration bindings; var can accidentally share an index. Labels govern exits. Target-specific closure lowering is a compiler concern, not evidence of new loop semantics. | [S6](../profiles/typescript.md#source-s6), [D3](#source-d3), [D15](#source-d15) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | absent | The complete iteration grammar has no exhaustion-only else clause. A subsequent statement runs after normal exhaustion or break unless additional state/control flow distinguishes them. | [S6](../profiles/typescript.md#source-s6) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | JavaScript loop grammar and TypeScript's error-detection/design goals do not establish a checked invariant/decreases facility or documented preservation/progress construction. External verifiers and explicit runtime instrumentation remain unqualified, not absent. | [S6](../profiles/typescript.md#source-s6), [S5](../profiles/typescript.md#source-s5) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | absent | Section 14.13 explicitly states that ECMAScript has no goto. Labels only serve structured break/continue; they do not permit jumping into a scope or backward to an arbitrary statement. | [D7](#source-d7) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Structural object/interface types describe named fields of JavaScript objects; optional/readonly checks add no fixed ABI or deep freezing, and writable aliases can still mutate a readonly view. | [D35](#source-d35), [S15](../profiles/typescript.md#source-s15), [S5](../profiles/typescript.md#source-s5) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | Tuple annotations give positional element types and literal-index checks on ordinary JS Arrays. Optional/rest elements can vary extent; readonly prevents writes through that checker view, not runtime alias mutation. | [D35](#source-d35), [D16](#source-d16), [S5](../profiles/typescript.md#source-s5) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | Discriminated object unions associate literal tags with different checked payload fields. This is structural, erased typing over JS objects, not automatic decoding validation or nominal runtime sum constructors. | [D33](#source-d33), [D27](#source-d27), [S5](../profiles/typescript.md#source-s5) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | Numeric/string enum declarations name alternatives; ordinary enums emit runtime objects, while const-enum handling depends on emission. No associated payload is required, and JS interop still needs validation. | [D34](#source-d34), [D13](#source-d13), [S5](../profiles/typescript.md#source-s5) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Typed object/tuple bindings use JavaScript destructuring: property reads or iteration, defaults on undefined, and rest extraction. Types do not suppress getters/iterator effects or make destructuring exhaustive. | [D30](#source-d30), [D16](#source-d16), [D35](#source-d35) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | third_party | Separately installed ts-pattern (upstream manifest 5.9.0) supplies nested object/array matching and selections with typed handlers. Native tag tests/switch narrow unions but are not recursive pattern syntax; TC39's Stage-1 proposal is not adopted syntax. | [D27](#source-d27), [D28](#source-d28), [D29](#source-d29), [D33](#source-d33), [S2](../profiles/typescript.md#source-s2) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | partial | A never assignment in a switch default diagnoses unhandled members of a modeled union. ts-pattern's optional exhaustive() adds library type-level coverage checking, with extra checker work; neither proves arbitrary predicates or untyped inputs valid. | [D33](#source-d33), [D27](#source-d27), [S5](../profiles/typescript.md#source-s5) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | third_party | Separately installed ts-pattern (upstream manifest 5.9.0) supplies P.when predicates and an additional with(pattern, guard, handler) test. User predicates can have effects or throw; this is library behavior, not native pattern-guard syntax. | [D27](#source-d27), [D28](#source-d28) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | Recursive object/alias shapes such as Tree<T> and recursive JSON types are supported; TypeScript 3.7 expanded lazy alias resolution. Immediate circular aliases remain invalid, and erased types do not enforce acyclicity, allocation or traversal limits. | [D36](#source-d36), [D37](#source-d37), [S5](../profiles/typescript.md#source-s5) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | Object spread reconstructs a shallow object with later fields overriding earlier ones; own enumerable values are read, so accessors can run and nested references remain shared. It is not deep cloning or preservation of class prototype methods. | [D16](#source-d16), [D40](#source-d40) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | third_party | Separately installed ts-pattern P.union combines alternatives in one handler; the documented user/org example exposes their common name field, and selected values may have union types. This is not a native requirement that every alternative bind an identical variable set. | [D27](#source-d27), [D28](#source-d28) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | partial | ts-pattern P.when invokes an encapsulated predicate during matching and can use a TS type guard; P.select extracts existing input. This is a restricted abstraction hook, not evidence of a general computed-view pattern that produces new deconstructed bindings. | [D27](#source-d27) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | standard_library | Concrete JavaScript TypedArrays have fixed extent on attached non-resizable buffers; resizable/length-tracking views and detachment need separate treatment. Tuple annotations alone do not fix runtime Array extent. | [D2](#source-d2), [D17](#source-d17), [D18](#source-d18), [D35](#source-d35), [S5](../profiles/typescript.md#source-s5) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | partial | Array<T> describes JavaScript growable indexed objects, not guaranteed contiguous storage or C++-style reference invalidation. ReadonlyArray is only a restricted checker view; target/runtime collection behavior remains JavaScript. | [D17](#source-d17), [D18](#source-d18), [D35](#source-d35), [S5](../profiles/typescript.md#source-s5) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | standard_library | TypedArray.subarray creates an indexed view of the same buffer; writes can alias. TypedArray.slice and Array.slice instead copy elements shallowly. Resize/detachment and custom species constructors qualify the ordinary built-in view contract. | [D17](#source-d17), [D18](#source-d18), [S5](../profiles/typescript.md#source-s5), [D39](#source-d39) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | constructible | The documented arrays-of-arrays construction uses a[i][j] and separately allocated rows. It permits ragged rows and supplies no rank/shape/stride invariant or contiguous tensor representation. | [D20](#source-d20), [S1](../profiles/typescript.md#source-s1), [S5](../profiles/typescript.md#source-s5) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | third_party | Separately installed Immutable.js v5 Stack explicitly uses a singly linked list with O(1) front operations; push/pop aliases also act at the front. Reverse traversal is not efficient, and the API is not an intrusive ownership mechanism. | [D25](#source-d25), [D26](#source-d26) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | third_party | Separately installed yallist (upstream manifest 5.0.0) supplies wrapper nodes with next/prev links and forward/reverse traversal. Nodes track list membership; moving a node transfers membership, and direct link mutation can corrupt invariants. | [D46](#source-d46), [D47](#source-d47), [D48](#source-d48) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | The inspected standard collections, Immutable.js Stack and yallist do not establish user-element-embedded linkage with explicit lifetime obligations. Yallist owns wrapper Node(value) objects; exposed links and node transfer alone do not prove the stronger intrusive contract. | [D19](#source-d19), [D25](#source-d25), [D46](#source-d46), [D48](#source-d48) |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | third_party | Separately installed Immutable.js v5 List preserves versions with structural reuse; indexed get/set are documented O(log32 N), while middle insert/delete are O(N). Retained versions retain data, and storing a mutable JS object does not deep-freeze that object. | [D24](#source-d24), [D26](#source-d26) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | partial | Native Map supplies keyed lookup with average sublinear access, but the standard explicitly allows hash tables or other representations. It does not guarantee hashing, bucket layout or an O(1) worst-case bound. | [S18](../profiles/typescript.md#source-s18), [D19](#source-d19) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | standard_library | Native Map traverses insertion order, not sorted-key order. Updating a present key retains its place; deleting and reinserting appends it. Key comparison is SameValueZero-equivalent, with object identity. | [S18](../profiles/typescript.md#source-s18), [D19](#source-d19) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | Native Set stores unique values in insertion order: NaNs coalesce, signed zeros coalesce, and objects compare by identity. No structural object equality or user-supplied equality comparator is implied. | [S18](../profiles/typescript.md#source-s18), [D19](#source-d19) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | standard_library | Array push/pop and unshift/shift operate at both ends; empty removals return undefined. Front operations move indexed properties in the specified algorithms, so this is not a constant-time ring-buffer guarantee. Immutable.js List is a separate persistent deque alternative. | [D17](#source-d17), [D24](#source-d24) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | third_party | Separately installed @datastructures-js/priority-queue (upstream manifest 6.4.0) wraps Heap: comparator-based enqueue inserts and dequeue/pop remove the root by priority. Iteration destructively removes elements. The ^4.3.7 heap dependency, tie order, invalid/empty cases, rollback and cost bounds were not qualified. | [D49](#source-d49), [D50](#source-d50) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | partial | Tuple literal indices can be rejected statically; noUncheckedIndexedAccess adds undefined to array reads and is not implied by strict. Erasure adds no runtime trap: JS Array reads use properties, writes can grow; invalid TypedArray numeric indices read undefined and do not store. | [D18](#source-d18), [D17](#source-d17), [D35](#source-d35), [D38](#source-d38), [D41](#source-d41), [S5](../profiles/typescript.md#source-s5) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | standard_library | Array value iterators recheck length and read current indexed values; mutation can change subsequent visits. Map/Set iterators skip deleted entries and can visit additions before completion. These are live traversal rules, not fail-fast invalidation, snapshot isolation or stable element addresses. | [D17](#source-d17), [D19](#source-d19), [D12](#source-d12), [D39](#source-d39) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | Array.fill reuses the one argument value in each selected slot, so object references alias; argument computation is not repeated. Array.from's mapper runs per produced element, permitting fresh construction; a zero-length source invokes no mapper. | [D17](#source-d17), [D39](#source-d39) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | Array.sort reorders and returns its receiver after gathering sortable values; comparator failure stops comparison before algorithmic writeback, but callbacks may already mutate. Setter/delete failure during writeback need not roll back. Neither zero allocation nor a portable complexity bound is promised. | [D17](#source-d17), [D23](#source-d23) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | Array.toSorted creates a new shallow Array and reads every index: missing properties yield undefined, but inherited indexed properties/getters are observed. Its own algorithm does not write the receiver; getters/comparators can still have effects. TypedArray.toSorted creates same-element-type storage. Host support and matching TS lib declarations are required. | [D17](#source-d17), [D39](#source-d39), [D15](#source-d15) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | Array sort/toSorted and TypedArray counterparts preserve relative order of comparator-equal values under the consistent-comparator contract. Bad or stateful comparisons invalidate the ordering guarantee; historical engines must not be inferred from current normative text. | [D17](#source-d17), [D23](#source-d23) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | unknown | Inspected standard sort APIs require stable ordering for consistent comparisons. The V8 study describes historical unstable Quicksort, not a current selectable API. No separately versioned unstable-sort provider with time/memory contract was qualified. | [D17](#source-d17), [D23](#source-d23) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | constructible | The documented map-sort-map construction extracts one key per present array element into temporary records, sorts those records, then reconstructs order. This adds storage; extracting keys inside a comparator instead has an implementation-dependent repeat count. | [D21](#source-d21), [D17](#source-d17) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | sort/toSorted accept a comparator; normalized NaN results compare as zero, but consistency/transitivity and no destabilizing mutation are required for defined ordering. Default Array sorting coerces to strings; TypedArray default sorting is numeric. Non-callable callbacks throw. | [D17](#source-d17), [D23](#source-d23) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | indexOf returns the first strict-equality index or -1 and skips absent properties (inherited indexed properties count). includes reads every index using SameValueZero; a truly missing property yields undefined. find/findIndex call predicates in index order and return first value/undefined or index/-1. Callback effects and exceptions remain observable. | [D17](#source-d17) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | partial | External d3-array (upstream manifest 3.2.4) supplies bisector.left/right insertion bounds on sorted [lo, hi), not an exact-membership/not-found result. Interval-halving supports logarithmic comparator-call count for integer indices 0 <= lo <= hi <= 2^31; callback cost and unsorted input are not covered. No primary exact-match construction was qualified, so the binary-search question remains partial. | [D42](#source-d42), [D43](#source-d43), [D44](#source-d44) |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | third_party | d3-array bisector.left inserts before equivalent values, right after them, within a sorted half-open range. A returned index does not imply presence; comparator/accessor ordering must agree with the stored order. This is an external package, not Array's linear search. | [D42](#source-d42), [D43](#source-d43), [D44](#source-d44) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | standard_library | Map.groupBy with a Boolean-returning predicate allocates ordered groups, preserving encounter order inside each group; absent groups have no map entry. This is allocating predicate grouping, not in-place rearrangement, and callback/iterator failures may leave external effects. | [D19](#source-d19), [D32](#source-d32) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | partial | External d3-array quickselect rearranges an inclusive interval in place so kth is the requested order statistic and the selected prefix need not be sorted. Documentation identifies Floyd-Rivest selection through its implementation link, but no explicit complexity or failure-state bound was qualified; the full question remains only partially answered. | [D45](#source-d45), [D43](#source-d43), [D51](#source-d51) |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | constructible | The documented [...new Set(values)] construction removes global duplicates in first-insertion order using SameValueZero; objects remain identity-distinct and signed zero is canonicalized. It allocates a Set and result Array, not adjacent-run or in-place compaction. | [D22](#source-d22), [D19](#source-d19) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | standard_library | Uint8Array stores arbitrary 8-bit unsigned elements over an ArrayBuffer, distinct from UTF-16 String. Reading a byte yields Number; writing converts modulo 256, so a byte container is not an encoding validator. Length/index, detached or resized storage and resource limits remain separate from character decoding. Uint8Array declarations describe the same runtime container; they do not make number a byte-refined type or validate an encoding. | [D57](#source-d57), [D58](#source-d58), [D39](#source-d39) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | language | String is a sequence of 16-bit unsigned code units, with a specified maximum length of 2^53-1 units, not a promise that an engine can allocate that size. Lone surrogates are permitted. A stored string therefore guarantees neither Unicode scalar well-formedness nor normalization; length and ordinary indexing count UTF-16 units. The string annotation supplies no additional well-formedness, normalization or size proof. | [D52](#source-d52), [D39](#source-d39) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | partial | String iteration combines a valid surrogate pair into one iteration result but also emits a lone surrogate unchanged. Thus it traverses code points/code-unit leftovers, not guaranteed Unicode scalar values, and does not segment grapheme clusters. Validation or repair must be an explicit upstream policy. Additionally, downlevel for-of can use UTF-16 index iteration unless downlevelIteration and a working Symbol.iterator route are present; checker acceptance alone does not preserve pair handling. 2026-10-12: that downlevel route is deprecated in 6.0 and removed in 7.0. | [D53](#source-d53), [D52](#source-d52), [D12](#source-d12), [D75](#source-d75), [D78](#source-d78), [D77](#source-d77) |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | partial | Intl.Segmenter with granularity 'grapheme' supplies locale-aware segmentation and returns code-unit indices. ECMA-402 leaves boundary determination and locale data implementation-dependent, recommending Unicode segmentation with possible tailoring. A specific Unicode/ICU data version is not established by this source, so user-perceived character boundaries cannot be frozen from a language edition alone. A suitable lib declaration and host Segmenter implementation are both required; target/lib do not pin segmentation data. | [D60](#source-d60), [D39](#source-d39) |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | standard_library | String.prototype.normalize explicitly selects NFC (default), NFD, NFKC or NFKD; an unsupported form throws RangeError. Ordinary storage, comparison, searching and slicing do not implicitly normalize. The edition refers to Unicode normalization rather than pinning a deployed engine's data; canonical equivalence and compatibility normalization remain different consumer choices. A string type does not encode a normalization form, and lib availability does not install this method. | [D53](#source-d53), [D39](#source-d39) |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | language | An ordinary template literal evaluates substitutions in specified order and concatenates their ToString results with template text. Conversion can invoke user code and throw; interpolation is neither escaping nor a side-effect-free formatting contract. Tagged templates are a distinct call protocol rather than this ordinary concatenation rule. Emission target can change the generated syntax, but annotations do not suppress conversion effects or add escaping. | [D59](#source-d59), [D55](#source-d55), [D39](#source-d39) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | standard_library | Number.toFixed, toPrecision and toExponential provide numeric precision formatting with receiver checks and specified digit-range failures; they format an already-rounded binary64 value. toFixed permits 0..100 fraction digits and switches to Number string conversion at magnitude >=10^21. String.padStart/padEnd provide UTF-16-unit width/fill, not grapheme or display-cell width. These are separate APIs, not one universal type-safe formatter. Checker signatures can reject some argument shapes, but neither number annotations nor declarations provide decimal arithmetic or display-width guarantees. | [D54](#source-d54), [D53](#source-d53), [D39](#source-d39) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | standard_library | RegExp is the ECMAScript matcher with distinct u/v Unicode modes, captures and stateful global/sticky lastIndex; match offsets remain UTF-16 units. RegExpExec can call a user-supplied exec, so callbacks and throws belong to the contract. The specification supplies matching semantics, not a portable time bound. Historical V8 Irregexp documentation demonstrates catastrophic backtracking; its restricted experimental linear engine is not assumed to be today's default. RegExp typing does not validate a pattern, enforce linear complexity or select an engine; Unicode flags still require a compatible target runtime. | [D53](#source-d53), [D71](#source-d71), [D39](#source-d39) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | standard_library | DataView exposes named integer/floating widths, byte offsets and a littleEndian argument (omission is big-endian) over a buffer. Out-of-range index/width produces RangeError; detached or out-of-bounds views can produce TypeError. Offset/value coercion can run before the eventual bounds failure. A fixed-buffer, explicit-width/endian contract avoids conflating these rules with shared/resizable-buffer histories. Signatures do not prove buffer bounds, lifetime or endianness, and fixed-width reads still return number or bigint rather than new source numeric widths. | [D58](#source-d58), [D57](#source-d57), [D55](#source-d55), [D39](#source-d39) |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | standard_library | String.slice uses UTF-16-unit offsets: negative positions are relative to length, positions are clamped, and an end at/before start yields empty text. substring instead clamps negatives to zero and swaps reversed endpoints. Neither rejects a boundary inside a surrogate pair or grapheme. Huge offsets are numerically coerced/clamped rather than checked scalar indices; coercion may execute user code. A string or number annotation does not refine a boundary to a scalar/grapheme boundary or preserve huge integers beyond Number precision. | [D53](#source-d53), [D55](#source-d55), [D39](#source-d39) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | String.indexOf performs literal UTF-16-unit sequence search, returns the first code-unit index or -1, and clamps its starting position; includes returns a boolean. There is no implicit normalization or locale collation, so canonically equivalent spellings need not match. Empty-needle and boundary results follow those literal-string algorithms, not grapheme search. Types do not distinguish code-unit indices from byte/scalar indices, or prove that a result is not -1. | [D53](#source-d53), [D39](#source-d39) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | standard_library | String.split with a plain delimiter removes separators while preserving the specified empty fields; undefined separator gives the whole input, zero limit gives [], and an empty delimiter splits UTF-16 units. limit converts to Uint32, so huge/negative values are not an unlimited-size promise. Symbol.split dispatch can replace the algorithm; regex captures may enter the output. Array.join converts observed elements (null/undefined become empty) with possible getter/conversion effects. Results are a new array/string value; physical allocation and peak memory are unspecified. Checker declarations neither constrain custom split/accessor effects nor bound result expansion or physical allocation. | [D53](#source-d53), [D57](#source-d57), [D55](#source-d55), [D39](#source-d39) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | standard_library | Number(string) uses a non-locale whole-string numeric grammar: whitespace-only becomes zero and malformed input NaN; finite range/precision can be lost. parseInt(radix 2..36) and parseFloat accept a numeric prefix and can ignore trailing junk, so are not strict validators. BigInt string conversion rejects malformed input and preserves accepted integers; Number(BigInt) can round. Number string output normally round-trips the Number value, not the original decimal spelling or signed zero. Precision beyond 2^53-1 and parseInt's permitted large-input approximations need explicit policy. number/bigint separation helps at checked call sites, but string input, any/untyped boundaries and host locale still need runtime policy; annotations do not make prefix parsing strict. | [D56](#source-d56), [D55](#source-d55), [D54](#source-d54), [D52](#source-d52), [D39](#source-d39) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | partial | Intl.Collator accepts locales/options and supplies comparison by sign, not stable numeric magnitudes. ECMA-402 requires its comparison to honor canonical equivalence but leaves locale availability/data and detailed ordering implementation-dependent. This is distinct from byte or UTF-16 ordering. A named locale alone does not pin a Unicode/ICU data version or ensure portable persisted sort order. Intl declarations establish call shapes, not installed locale coverage or a data-version pin. | [D60](#source-d60), [D39](#source-d39) |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | platform_api | Node TextDecoder decodes named encodings subject to its ICU build. UTF-8 decoding normally replaces malformed input; fatal mode requests TypeError where supported, and BOM/stream options affect handling across chunks. TextEncoder produces UTF-8 bytes, not arbitrary target encodings. Node Buffer separately documents UTF-16LE and latin1, with latin1 truncating out-of-range characters. Decoder, encoder, malformed and unmappable policies must therefore be chosen explicitly; these are host APIs, not ECMAScript String guarantees. Relevant Node or Web API declarations and the actual host implementation are separate requirements; target/lib alone do not supply codecs or ICU data. | [D61](#source-d61), [D62](#source-d62), [D39](#source-d39) |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | platform_api | Node Buffer provides hex, base64 and base64url binary-to-text conversions. Base64 decoding accepts the URL-safe alphabet and ignores whitespace; base64url encoding omits padding and its decoder also accepts regular base64. Hex decoding can truncate at a non-hex character or an unmatched final nibble. These documented permissive decoders are not strict canonical-input validators; padding/alphabet validation and decoded-size budgets need a separate consumer contract. Node typing does not turn these permissive decoder policies into checked/canonical input validation. | [D62](#source-d62), [D39](#source-d39) |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | standard_library | Every integer in Number's safe-integer range is exactly represented and distinguishable from neighboring integers. Some integers outside that range, including 2^53, are exactly representable but unsafe because adjacent integers can round to the same Number; this is not an int32 source type. Int8Array/Int16Array/Int32Array and matching DataView operations supply 8/16/32-bit signed storage; BigInt64Array supplies 64-bit two's-complement storage with bigint values. Writes convert/wrap and reads return Number or BigInt. Bitwise Number operations use 32-bit signed conversions; ordinary addition/multiplication do not inherit the container's width. TypeScript number does not split integer and float, and bigint does not encode a width; the same storage APIs do not create checked fixed-width expression types. | [D52](#source-d52), [D57](#source-d57), [D58](#source-d58), [D55](#source-d55), [D75](#source-d75) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | standard_library | Uint8/16/32Array and matching DataView operations provide unsigned widths; BigUint64Array provides unsigned 64-bit storage with bigint values. Number bitwise >>> performs zero-fill 32-bit shift and can return up to 2^32-1. Conversion to fixed-width storage is modular, whereas ordinary Number/BigInt arithmetic is not an unsigned-width arithmetic mode. Uint8ClampedArray has a separate clamping conversion. The checker represents these element reads as number/bigint, not uint8/uint32/uint64 arithmetic types or range proofs. | [D57](#source-d57), [D58](#source-d58), [D52](#source-d52), [D55](#source-d55), [D75](#source-d75) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | unknown | Investigated Number/BigInt operator algorithms, Number.isSafeInteger and fixed-width conversion contracts. Number overflow can yield Infinity or lose integer precision; isSafeInteger is a predicate, not a checked arithmetic result/failure protocol. BigInt is exact subject to resources, with documented domain errors such as division by zero, not fixed-width overflow checks. No general checked-add/multiply provider with a specified overflow failure was qualified in this pass; this is an evidence gap, not an absence claim. Compile-time number/bigint separation is not numeric range/overflow checking; a checked-arithmetic provider or documented guarded construction still needs qualification. | [D52](#source-d52), [D54](#source-d54), [D55](#source-d55), [D57](#source-d57), [D75](#source-d75) |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | standard_library | BigInt.asIntN/asUintN explicitly reduce a BigInt modulo 2^bits with signed/unsigned interpretation. Integer typed-array/DataView writes likewise convert to their width; Math.imul supplies a low-32-bit signed product. Ordinary Number multiplication may already lose precision before a later conversion, so converting that rounded result is not general exact modular multiplication. Exact BigInt arithmetic followed by the documented width conversion keeps those stages distinct. Checker types do not track a modular width or make ordinary arithmetic wrap merely because an operand came from a typed array. | [D54](#source-d54), [D55](#source-d55), [D57](#source-d57), [D58](#source-d58) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | partial | Uint8ClampedArray storage uses ToUint8Clamp: NaN becomes 0, values clamp to [0,255], and in-range fractions round with ties to even. This qualifies a specific unsigned-byte conversion, not a general family of saturating signed/unsigned add/multiply operations. Arithmetic before storage still follows Number precision and exceptional-value rules; other widths and operation-level saturation were not qualified. A Uint8ClampedArray element remains number; its annotation does not propagate saturation to intermediate expressions. | [D57](#source-d57), [D55](#source-d55), [D52](#source-d52) |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | language | BigInt supplies exact arbitrary-width integers rather than a fixed machine width; practical size and time remain resource-limited and are not bounded by this review. Division truncates toward zero, division by zero throws RangeError, and negative exponents are rejected. Mixing Number and BigInt in arithmetic generally throws TypeError; explicit Number conversion can lose precision. BigInt shifts and width conversions have separate contracts. The checker distinguishes bigint from number and rejects ordinary mixed arithmetic/assignment. BigInt support is still required at runtime; the historical TS 3.2 introduction explicitly did not rewrite BigInt operations for older targets. | [D52](#source-d52), [D54](#source-d54), [D55](#source-d55), [D75](#source-d75), [D76](#source-d76), [D15](#source-d15) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | Number is IEEE-754 binary64 with infinities, NaN and signed zero and specified arithmetic rounding/exceptional cases; floating operations are not associative. Float16/32/64 typed storage and Math.f16round/fround provide narrower storage/rounding, then expose Number values again rather than float16/float32 expression types. Library availability for newer APIs and host implementation must be qualified separately. TypeScript number is the same runtime Number, not distinct integer/float16/float32/float64 source types; declarations for a newer rounding/storage API do not supply it. | [D52](#source-d52), [D54](#source-d54), [D57](#source-d57), [D75](#source-d75) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | third_party | MikeMcl decimal.js documents Decimal values and arithmetic with configurable significant-digit precision (default 20) and rounding (default ROUND_HALF_UP), separate from Number. String construction preserves decimal input that an already-rounded Number cannot recover. Configurable exponent limits can underflow to zero or overflow to Infinity; independent cloned constructors avoid sharing one configuration. Docs were read beside an upstream manifest reporting 10.6.0, not a pinned installed release or a resource bound. The provider ships decimal.d.ts; its declarations are not a new TypeScript primitive and compiler/package compatibility was not run. | [D63](#source-d63), [D64](#source-d64) |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | third_party | rawify Fraction.js documents a BigInt numerator/denominator plus sign and exact rational add/subtract/multiply/divide, with malformed-input/divide-by-zero errors and restrictions when an operation cannot return a rational. Number inputs cannot restore previously lost precision; string/integer inputs preserve the intended rational more directly. The observed manifest reports 5.3.4. Numerator/denominator growth remains a resource cost, not a fixed-precision guarantee. Bundled .d.ts/.d.mts declarations describe a provider object; no compiler/runtime qualification or exactness of pre-converted number inputs is inferred. | [D65](#source-d65), [D66](#source-d66) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | third_party | rawify Complex.js supplies real/imaginary components and arithmetic plus powers, roots, logs and trigonometric operations. Its documented components are Number values, so this is binary64 complex arithmetic, not exact/arbitrary-precision complex. The observed upstream manifest reports 2.4.3. Availability of methods was inspected; comprehensive branch-cut, exceptional-input and numerical-error guarantees were not qualified. Bundled complex.d.ts does not turn the provider into a source-language numeric primitive or establish branch-cut/accuracy guarantees. | [D67](#source-d67), [D68](#source-d68) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | partial | The former JavaScript SIMD proposal was withdrawn; it is not a standardized JS vector value type. A documented platform route is WebAssembly SIMD v128 with fixed 128-bit vectors and lane-wise operations, called from JavaScript through scalar arguments and linear memory rather than exposing v128 as a JS value. Historical V8 documentation provides feature detection and fallback-binary guidance. Current engine/CPU coverage, exact module toolchain and speed are unqualified; this is not evidence that every other provider is absent. TypeScript annotations do not add vector execution or v128 JS values; a separate WebAssembly artifact, matching host APIs and feature qualification are required. | [D72](#source-d72), [D73](#source-d73), [D74](#source-d74) |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | language | Number <<, >> and >>> first use 32-bit conversions and reduce the shift count modulo 32: negative/excessive counts are not rejected, >> sign-extends and >>> zero-fills. BigInt uses arbitrary-width two's-complement shift semantics; a negative count reverses direction, right shift sign-extends, and >>> throws TypeError. Huge BigInt left shifts may demand huge resources. These differing contracts must not be unified by an unqualified 'shift' label. The checker separates number and bigint operands but does not prove count ranges or prevent resource-heavy shifts; emitted/runtime semantics remain decisive. | [D52](#source-d52), [D55](#source-d55) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | standard_library | Math supplies sqrt, pow, logarithms and trigonometric functions over Number. sqrt follows a specified rounding rule; many transcendental functions are implementation-approximated, not uniformly correctly rounded. Domain/exception rules are function-specific: negative logarithm input gives NaN, log(0) gives -Infinity, and sin/tan of an infinity give NaN. Trig inputs are radians. Numeric coercion can execute user code; named methods are not a universal precision/error-bound contract. number signatures do not prove domains, finiteness or numerical error; lib/target and host availability still govern newer methods. | [D54](#source-d54), [D55](#source-d55), [D52](#source-d52) |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | third_party | d3-array (observed 3.2.4 manifest) supplies mean, variance/deviation and quantiles. Mean skips null/undefined/NaN and returns undefined with no accepted values; its v3.2.4 source uses ordinary Number sum/count, so cancellation/overflow and accessor effects remain possible. Variance is documented as Welford's unbiased sample estimator and returns undefined with fewer than two numeric values; it is not population variance by default. Quantiles use R-7. No universal accuracy bound, installed dependency lock or TS declaration compatibility was qualified. A declaration package/compiler pairing remains unqualified; neither a return annotation nor an accessor signature guarantees finite/exact statistics or purity. | [D69](#source-d69), [D70](#source-d70), [D43](#source-d43) |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Function types describe JS callables, with parameter/return relationships checked before erasure. | [S1](../profiles/typescript.md#source-s1), [S9](../profiles/typescript.md#source-s9) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Function types describe JS callables, with parameter/return relationships checked before erasure. | [S1](../profiles/typescript.md#source-s1), [S9](../profiles/typescript.md#source-s9) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Emitted functions are JavaScript closures: each function is bundled with references to its definition-time lexical environment when created. Checking adds no different capture rule; captured bindings are referenced, not copied. | [D83](#source-d83), [S5](../profiles/typescript.md#source-s5) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | Closures can update captured let/var bindings; functions created over one environment share its state, while each factory call creates a separate environment. var loop variables are shared by all closures, let/const give per-iteration bindings. JS agents run a closure on one thread; workers exchange messages, not closures. | [D83](#source-d83), [S14](../profiles/typescript.md#source-s14) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | A returned inner function keeps access to outer bindings after its defining call returns; the environment is retained while reachable and reclaimed by the engine collector, with implementation-specific timing and a documented memory cost per closure. | [D83](#source-d83), [S13](../profiles/typescript.md#source-s13) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Function types describe JS callables, with parameter/return relationships checked before erasure. | [S1](../profiles/typescript.md#source-s1), [S9](../profiles/typescript.md#source-s9) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | standard_library | Function.prototype.bind returns a bound function with fixed this and prepended leading arguments; new ignores the bound this and rebinding cannot replace it. Only a leading prefix can be bound; arbitrary argument holes need an explicit wrapper lambda. | [D84](#source-d84) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | Function types in the inspected handbook describe parameters and results only; no invocation-count or consuming callable type was found. This is an investigated gap, not an absence claim. | [S9](../profiles/typescript.md#source-s9), [D80](#source-d80) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | partial | Generators (and async functions) supply one-shot, frame-local suspension: next(value) resumes the paused yield with a value, re-entering a running generator throws TypeError, and a finished generator only reports done. The inspected sources describe no first-class multi-shot or whole-stack continuation capture. | [D86](#source-d86), [S6](../profiles/typescript.md#source-s6) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | absent | Object-shaped arguments are not a distinct named-parameter call syntax. | [S9](../profiles/typescript.md#source-s9) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | language | Defaults/rest/spread use JS call behavior; optional parameters add checker information. | [S9](../profiles/typescript.md#source-s9) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | language | Defaults/rest/spread use JS call behavior; optional parameters add checker information. | [S9](../profiles/typescript.md#source-s9) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | language | Defaults/rest/spread use JS call behavior; optional parameters add checker information. | [S9](../profiles/typescript.md#source-s9) |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | language | Class constructors/methods/accessors extend JS object behavior with checking. | [S8](../profiles/typescript.md#source-s8) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | Class constructors/methods/accessors extend JS object behavior with checking. | [S8](../profiles/typescript.md#source-s8) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | partial | TypeScript private is checker-only; JavaScript #private fields retain runtime enforcement. | [S8](../profiles/typescript.md#source-s8) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Class constructors/methods/accessors extend JS object behavior with checking. | [S8](../profiles/typescript.md#source-s8) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | language | Class constructors/methods/accessors extend JS object behavior with checking. | [S8](../profiles/typescript.md#source-s8) |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Structural interfaces drive assignability with documented unsound compatibility relaxations. | [S3](../profiles/typescript.md#source-s3) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | language | Structural interfaces drive assignability with documented unsound compatibility relaxations. | [S3](../profiles/typescript.md#source-s3) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | partial | Interfaces are type-only: an implements clause only checks the class and does not change its type or methods. Reusable implementations come from base classes, including abstract classes whose concrete methods call abstract members; mixins are a separate pattern. | [D91](#source-d91), [S8](../profiles/typescript.md#source-s8) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | language | Structural compatibility lets a preexisting class or object type satisfy an interface declared later without any declaration. Module/global augmentation can also add members to existing interface declarations as if declared in the original file; the runtime method must be patched separately. Augmentations cannot add top-level declarations or augment default exports, and global patches are unscoped. | [S3](../profiles/typescript.md#source-s3), [D91](#source-d91), [D87](#source-d87) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | absent | Types are erased and design non-goals exclude emitting different code from type-system results, so a constraint cannot select an implementation. Passing an explicit dictionary/strategy object is an ordinary constructible pattern, not constraint-selected evidence. | [S5](../profiles/typescript.md#source-s5), [S4](../profiles/typescript.md#source-s4) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | not_applicable | No implementation is selected from types (F12.type_classes), so there is no instance-uniqueness rule to enforce. Overlapping interfaces are each checked structurally; merged interface declarations reject conflicting non-function member types and order function members as overloads. | [S5](../profiles/typescript.md#source-s5), [S3](../profiles/typescript.md#source-s3), [D87](#source-d87) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | third_party | Separately installed fast-check generates inputs, checks a stated property over many cases and shrinks failures to small counterexamples. This samples chosen laws; it is not a proof. The checker itself checks signatures, and soundness/provable correctness is a design non-goal. | [D88](#source-d88), [S5](../profiles/typescript.md#source-s5) |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | Class receiver dispatch uses JS prototypes; declarations do not create a new runtime dispatch system. | [S8](../profiles/typescript.md#source-s8) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | language | Class receiver dispatch uses JS prototypes; declarations do not create a new runtime dispatch system. | [S8](../profiles/typescript.md#source-s8) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | language | Class receiver dispatch uses JS prototypes; declarations do not create a new runtime dispatch system. | [S8](../profiles/typescript.md#source-s8) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Generics relate arguments and inferred results; parameters erase and do not specialize execution. | [S4](../profiles/typescript.md#source-s4), [S9](../profiles/typescript.md#source-s9), [S5](../profiles/typescript.md#source-s5) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Generics relate arguments and inferred results; parameters erase and do not specialize execution. | [S4](../profiles/typescript.md#source-s4), [S9](../profiles/typescript.md#source-s9), [S5](../profiles/typescript.md#source-s5) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | Generics relate arguments and inferred results; parameters erase and do not specialize execution. | [S4](../profiles/typescript.md#source-s4), [S9](../profiles/typescript.md#source-s9), [S5](../profiles/typescript.md#source-s5) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | partial | Local initializer and return types are inferred, and generic call arguments are inferred at call sites, but an unannotated parameter without contextual typing defaults to any (reported under noImplicitAny); parameter types are not inferred from later uses. No whole-program principal-type generalization is documented. | [S1](../profiles/typescript.md#source-s1), [S9](../profiles/typescript.md#source-s9) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Generics relate arguments and inferred results; parameters erase and do not specialize execution. | [S4](../profiles/typescript.md#source-s4), [S9](../profiles/typescript.md#source-s9), [S5](../profiles/typescript.md#source-s5) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | partial | Literal types (string, number, boolean literals and template-literal types) can be supplied as type arguments, giving compile-time value-indexed types; they are checker-only and do not provide arithmetic-checked or runtime-retained value parameters. | [S1](../profiles/typescript.md#source-s1), [S4](../profiles/typescript.md#source-s4), [S5](../profiles/typescript.md#source-s5) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | language | Generic types are compared structurally. With strictFunctionTypes (on under default strict from 6.0), function-syntax parameters are checked contravariantly, but method-syntax parameters stay bivariant for compatibility with existing hierarchies. TS 4.7 in/out/in out annotations are checked against actual use and can force invariance; they mainly document and speed variance computation. | [D80](#source-d80), [D79](#source-d79), [D78](#source-d78), [S3](../profiles/typescript.md#source-s3) |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | absent | Generic functions erase to one emitted JavaScript function, and design non-goals exclude emitting different code from type results. Conditional types compute type-level results only; overload signatures choose a checker signature, not separate implementations. | [S5](../profiles/typescript.md#source-s5), [S19](../profiles/typescript.md#source-s19), [S9](../profiles/typescript.md#source-s9) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | language | Structural interfaces drive assignability with documented unsound compatibility relaxations. | [S3](../profiles/typescript.md#source-s3) |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | language | Union/null checks and flow refinement depend on configuration; truthiness can discard empty strings. | [S1](../profiles/typescript.md#source-s1), [S2](../profiles/typescript.md#source-s2) |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | language | Union/null checks and flow refinement depend on configuration; truthiness can discard empty strings. | [S1](../profiles/typescript.md#source-s1), [S2](../profiles/typescript.md#source-s2) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | language | Union/null checks and flow refinement depend on configuration; truthiness can discard empty strings. | [S1](../profiles/typescript.md#source-s1), [S2](../profiles/typescript.md#source-s2) |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | language | Conditional/infer and mapped types compute static relationships; distribution and modifier rules are explicit. | [S19](../profiles/typescript.md#source-s19), [S20](../profiles/typescript.md#source-s20) |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | ESM/type-only imports coexist with configured host module resolution. | [S11](../profiles/typescript.md#source-s11) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | unknown | readonly restricts one view while mutable aliases can still change the object; this does not establish a shared-borrow or alias-control contract. | [S15](../profiles/typescript.md#source-s15) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | unknown | readonly restricts one view while mutable aliases can still change the object; this does not establish a shared-borrow or alias-control contract. | [S15](../profiles/typescript.md#source-s15) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | language | using/await using disposes in reverse order; SuppressedError preserves disposal failure relationships. | [S10](../profiles/typescript.md#source-s10) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | language | using/await using disposes in reverse order; SuppressedError preserves disposal failure relationships. | [S10](../profiles/typescript.md#source-s10) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | language | using/await using disposes in reverse order; SuppressedError preserves disposal failure relationships. | [S10](../profiles/typescript.md#source-s10) |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | partial | JS engines reclaim unreachable graphs; V8 implementation details are not TypeScript guarantees. | [S13](../profiles/typescript.md#source-s13) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | partial | JS engines reclaim unreachable graphs; V8 implementation details are not TypeScript guarantees. | [S13](../profiles/typescript.md#source-s13) |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | constructible | Discriminated unions can encode absence and typed success/failure; callers must preserve runtime tag contracts. | [S2](../profiles/typescript.md#source-s2) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | constructible | Discriminated unions can encode absence and typed success/failure; callers must preserve runtime tag contracts. | [S2](../profiles/typescript.md#source-s2) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | JavaScript throw/try semantics remain after type erasure. | [S6](../profiles/typescript.md#source-s6) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | absent | There is no throws clause: catch variables are any or unknown because any value can be thrown, and the team closed and locked the throws-clause/typed-catch suggestion as concluded. Thrown failures are therefore not part of a checked signature. | [D81](#source-d81), [D82](#source-d82) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | partial | Thrown values propagate implicitly through JavaScript abrupt completion without types. Typed union results must be narrowed and returned explicitly; the inspected sources show no dedicated propagation operator. Library combinators (for example Effect) are separate. | [S6](../profiles/typescript.md#source-s6), [S2](../profiles/typescript.md#source-s2), [D90](#source-d90) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | platform_api | Language failures are ordinary catchable thrown values. On Node, process.abort exits immediately with a core file, process.exit terminates synchronously after exit listeners and abandons pending async work, and an uncaught exception by default prints and exits with code 1. Other hosts differ; the type system adds no distinction. | [D89](#source-d89), [S6](../profiles/typescript.md#source-s6) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | absent | ECMAScript throw creates an abrupt completion that unwinds to an enclosing try; catch runs after unwinding and cannot resume or select a continuation at the throw site. Generator throw/next injection is a different, cooperative protocol, not failure-site restarts. | [S6](../profiles/typescript.md#source-s6), [D7](#source-d7), [D86](#source-d86) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | standard_library | Error accepts options.cause (any value) for wrapping and re-throwing; SuppressedError relates disposal and body failures and AggregateError groups several errors. A cause exists only when the wrapper supplies it; lib/target must declare these APIs. | [D85](#source-d85), [S10](../profiles/typescript.md#source-s10) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | partial | Assertion functions (asserts condition / asserts val is T) let a user-written runtime check narrow types after a returning call; the checker trusts the declared signature. This is precondition-style narrowing, not checked postconditions or proof. | [D92](#source-d92) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | constructible | Class invariants can be maintained by #private runtime-private fields plus checks in constructors and methods; TypeScript private and readonly are checker-only views. No declared invariant clause was found in the inspected handbook. | [S8](../profiles/typescript.md#source-s8), [S15](../profiles/typescript.md#source-s15), [D91](#source-d91) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | third_party | Separately installed Effect types a lazy computation as Effect<Success, Error, Requirements>, tracking expected errors and required context, executed by the Effect runtime. Ordinary TypeScript function types are not constrained by it, so it is a library discipline, not a language effect system. | [D90](#source-d90) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | unknown | Inspected TypeScript handbook, design goals and the Effect type page do not establish effect-row polymorphism, resumable effect handlers, enforced purity, information-flow labels or a maintained verifier for TypeScript. Investigated gap, not an absence claim. | unreviewed |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | unknown | Inspected TypeScript handbook, design goals and the Effect type page do not establish effect-row polymorphism, resumable effect handlers, enforced purity, information-flow labels or a maintained verifier for TypeScript. Investigated gap, not an absence claim. | unreviewed |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | partial | Closures and #private fields can hold authority so that only holders of a function/object can perform an operation, but imports and host globals remain ambient. Node permission flags restrict process-wide operations and are explicitly not a malicious-code sandbox. | [D83](#source-d83), [S7](../profiles/typescript.md#source-s7) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | unknown | Inspected TypeScript handbook, design goals and the Effect type page do not establish effect-row polymorphism, resumable effect handlers, enforced purity, information-flow labels or a maintained verifier for TypeScript. Investigated gap, not an absence claim. | unreviewed |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | unknown | Inspected TypeScript handbook, design goals and the Effect type page do not establish effect-row polymorphism, resumable effect handlers, enforced purity, information-flow labels or a maintained verifier for TypeScript. Investigated gap, not an absence claim. | unreviewed |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | unknown | Inspected TypeScript handbook, design goals and the Effect type page do not establish effect-row polymorphism, resumable effect handlers, enforced purity, information-flow labels or a maintained verifier for TypeScript. Investigated gap, not an absence claim. | unreviewed |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | language | await using and async functions use the JS async protocol; no compiler-owned cancellation policy. | [S10](../profiles/typescript.md#source-s10) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | Node workers provide parallel isolates and message/buffer exchange; ordinary object sharing is not implied. | [S14](../profiles/typescript.md#source-s14) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | standard_library | Node workers provide parallel isolates and message/buffer exchange; ordinary object sharing is not implied. | [S14](../profiles/typescript.md#source-s14) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F27

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F27.supervision](../detail-features/f27.md#f27supervision) Supervision trees | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F27.restart_policy](../detail-features/f27.md#f27restart_policy) Bounded restart policies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F27.durable_workflow](../detail-features/f27.md#f27durable_workflow) Durable workflows | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F27.deterministic_replay](../detail-features/f27.md#f27deterministic_replay) Deterministic recovery replay | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F27.idempotency](../detail-features/f27.md#f27idempotency) Idempotent operation support | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F27.state_migration](../detail-features/f27.md#f27state_migration) Live state migration | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F27.self_stabilization](../detail-features/f27.md#f27self_stabilization) Proved self stabilization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F27.reconciliation](../detail-features/f27.md#f27reconciliation) Derived state reconciliation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F28

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | partial | Type declarations erase; they are not retained runtime schemas. | [S5](../profiles/typescript.md#source-s5) |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.database](../detail-features/f30.md#f30database) Database access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.cryptography](../detail-features/f30.md#f30cryptography) Cryptographic primitives | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.configuration](../detail-features/f30.md#f30configuration) Configuration and environment | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.logging](../detail-features/f30.md#f30logging) Logging and tracing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.serialization](../detail-features/f30.md#f30serialization) Structured serialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.buffered_io](../detail-features/f30.md#f30buffered_io) Buffered stream IO | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.paths](../detail-features/f30.md#f30paths) Path manipulation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.directory_walk](../detail-features/f30.md#f30directory_walk) Directory traversal | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.temporary_files](../detail-features/f30.md#f30temporary_files) Temporary files and directories | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.atomic_file_replace](../detail-features/f30.md#f30atomic_file_replace) Atomic file replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.file_watching](../detail-features/f30.md#f30file_watching) File change notifications | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.cli_arguments](../detail-features/f30.md#f30cli_arguments) Command line parsing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.subprocess_pipes](../detail-features/f30.md#f30subprocess_pipes) Subprocess streams and lifecycle | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.tcp](../detail-features/f30.md#f30tcp) TCP connections and listeners | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.udp](../detail-features/f30.md#f30udp) UDP datagrams | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.dns](../detail-features/f30.md#f30dns) Name resolution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.url_processing](../detail-features/f30.md#f30url_processing) URL parsing and encoding | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.tls](../detail-features/f30.md#f30tls) TLS connections | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_client](../detail-features/f30.md#f30http_client) HTTP requests | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_server](../detail-features/f30.md#f30http_server) HTTP serving | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_streaming](../detail-features/f30.md#f30http_streaming) HTTP body streaming | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_pooling](../detail-features/f30.md#f30http_pooling) HTTP connection reuse | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_timeouts](../detail-features/f30.md#f30http_timeouts) HTTP deadlines and cancellation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_redirects](../detail-features/f30.md#f30http_redirects) HTTP redirect policy | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_cookies](../detail-features/f30.md#f30http_cookies) HTTP cookie handling | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.websockets](../detail-features/f30.md#f30websockets) WebSocket messaging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.csv](../detail-features/f30.md#f30csv) CSV processing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.xml](../detail-features/f30.md#f30xml) XML processing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.toml](../detail-features/f30.md#f30toml) TOML processing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.compression](../detail-features/f30.md#f30compression) Compression streams | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.archives](../detail-features/f30.md#f30archives) Archive processing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.database_driver_api](../detail-features/f30.md#f30database_driver_api) Database driver interfaces | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.embedded_database](../detail-features/f30.md#f30embedded_database) Embedded database access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.database_transactions](../detail-features/f30.md#f30database_transactions) Database transaction APIs | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.monotonic_clock](../detail-features/f30.md#f30monotonic_clock) Monotonic elapsed time | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.calendar_timezones](../detail-features/f30.md#f30calendar_timezones) Calendar and time zone conversion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.secure_random](../detail-features/f30.md#f30secure_random) Cryptographic random bytes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.hashing](../detail-features/f30.md#f30hashing) Checksums and cryptographic digests | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.metrics](../detail-features/f30.md#f30metrics) Metrics instrumentation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F31

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | npm ci freezes lock-compatible installation; host flags and build scripts still affect outcomes. | [S12](../profiles/typescript.md#source-s12) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | tooling | npm ci freezes lock-compatible installation; host flags and build scripts still affect outcomes. | [S12](../profiles/typescript.md#source-s12) |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.reproducible_build](../detail-features/f31.md#f31reproducible_build) Reproducible build support | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.offline_build](../detail-features/f31.md#f31offline_build) Offline builds | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.vulnerability_audit](../detail-features/f31.md#f31vulnerability_audit) Dependency vulnerability auditing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.build_sandbox](../detail-features/f31.md#f31build_sandbox) Build sandboxing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F32

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | tooling | Checker/module information powers editor services, not proof of a correct generated edit. | [S1](../profiles/typescript.md#source-s1), [S11](../profiles/typescript.md#source-s11) |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | absent | The TypeScript compiler's documented output is JavaScript, not native machine code; downstream runtimes are separate. 2026-10-12: the 7.0 compiler implementation is itself a native Go port; that does not change its JavaScript output. | [S5](../profiles/typescript.md#source-s5), [D77](#source-d77) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.gpu](../detail-features/f33.md#f33gpu) GPU execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.interpreter](../detail-features/f33.md#f33interpreter) Source or intermediate interpreter | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F34

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F34.semantic_edits](../detail-features/f34.md#f34semantic_edits) Checked semantic edits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.transactional_edits](../detail-features/f34.md#f34transactional_edits) Transactional edits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.stable_identity](../detail-features/f34.md#f34stable_identity) Stable semantic identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.bounded_context](../detail-features/f34.md#f34bounded_context) Bounded semantic context | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.authority_separation](../detail-features/f34.md#f34authority_separation) Agent authority separation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.replayable_evidence](../detail-features/f34.md#f34replayable_evidence) Replayable change evidence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.freshness_checks](../detail-features/f34.md#f34freshness_checks) Stale evidence rejection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.provider_independence](../detail-features/f34.md#f34provider_independence) Provider independent agent interfaces | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.ai_task_evaluation](../detail-features/f34.md#f34ai_task_evaluation) Executed AI task evaluations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.recovery](../detail-features/f34.md#f34recovery) Recoverable agent tool state | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## Source D1

[Mozilla JavaScript function semantics](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Functions)

Inspected: Underlying function declarations, recursion and early-return behavior, combined with TS's preserve-JS-runtime design scope.

Limits: Selected primary documentary sections; no compiler/runtime execution.

## Source D2

[Mozilla typed-array runtime semantics](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/TypedArray)

Inspected: Concrete TypedArray construction and fixed versus length-tracking storage.

Limits: Selected primary documentary sections; no compiler/runtime execution.

## Source D3

[TypeScript variable declarations](https://www.typescriptlang.org/docs/handbook/variable-declarations.html)

Inspected: var scoping/capture quirks; let block scope, temporal dead zone, redeclaration/shadowing and per-iteration capture; const versus referent mutation.

Limits: Rolling handbook inspected 2026-10-03. Historical examples do not pin a current compiler version or establish complete temporal-dead-zone preservation under ES5 emission.

## Source D4

[ECMAScript environments and identifier resolution](https://tc39.es/ecma262/multipage/executable-code-and-execution-contexts.html)

Inspected: Sections 9.1.1.1.2-9.1.1.1.6 mutable/immutable creation, initialization, assignment and read; 9.1.2.1-9.1.2.4 lexical outer links and function environments.

Limits: ECMAScript rolling draft displayed 2027, inspected 2026-10-03; normative text, not qualification of browser or Node implementations.

## Source D5

[ECMAScript expression evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html)

Inspected: Sections 13.3.6 calls, 13.3.8 argument lists, 13.3.9 optional chains, 13.13 logical/nullish operators, 13.14 conditional expression and 13.15 assignments.

Limits: ECMAScript rolling draft displayed 2027, inspected 2026-10-03; normative text, not qualification of browser or Node implementations.

## Source D6

[ECMAScript function definitions and tail calls](https://tc39.es/ecma262/multipage/ecmascript-language-functions-and-classes.html#sec-function-definitions)

Inspected: Sections 15.2.1-15.2.5 function grammar, captured environments and named self-reference; 15.10.1-15.10.3 tail eligibility, cleanup restrictions and required resource reuse. Supplements old parameter/method-only S source scope.

Limits: ECMAScript rolling draft displayed 2027, inspected 2026-10-03; normative text, not qualification of browser or Node implementations.

## Source D7

[ECMAScript lexical declarations and structured statements](https://tc39.es/ecma262/multipage/ecmascript-language-statements-and-declarations.html#sec-declarations-and-the-variable-statement)

Inspected: Sections 14 grammar; 14.2 block early errors/instantiation; 14.3 let/const/var; 14.6 if; 14.8-14.13 continue, break, return, with, switch and labels. Supplements inherited iteration-only S source scope.

Limits: ECMAScript rolling draft displayed 2027, inspected 2026-10-03; normative text, not qualification of browser or Node implementations.

## Source D8

[ECMAScript direct and indirect eval](https://tc39.es/ecma262/multipage/global-object.html#sec-performeval)

Inspected: Sections 19.1.2-19.1.4 non-writable global values and 19.2.1.1 PerformEval: caller versus global environments, strict eval isolation and host string-compilation hook.

Limits: ECMAScript rolling draft displayed 2027, inspected 2026-10-03; normative text, not qualification of browser or Node implementations.

## Source D9

[WebKit proper-tail-call implementation account](https://webkit.org/blog/6240/ecmascript-6-proper-tail-calls-in-webkit/)

Inspected: 2016-05-23 implementation account: strict ordinary/arrow eligibility, required stack reuse versus optional optimization, debugging/stack-trace consequences.

Limits: Historical WebKit implementation evidence only; not a 2026 browser-support survey, Node guarantee, benchmark or executed conformance test.

## Source D10

[TypeScript 2.0 assigned-before-use checking](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-2-0.html#assigned-before-use-checking)

Inspected: Assigned-before-use checking under strictNullChecks for local types excluding undefined; all preceding paths requirement.

Limits: Versioned introduction documentation, checked 2026-10-03; current compiler execution and full analysis soundness not claimed.

## Source D11

[TypeScript 2.7 initialization assertions](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-2-7.html#strict-class-initialization)

Inspected: strictPropertyInitialization; constructor/property initializers; configurable strict mode; definite assignment assertion ! on properties and variables.

Limits: Versioned introduction documentation, checked 2026-10-03; assertions communicate an assumption, not a runtime assignment.

## Source D12

[TypeScript downlevel iteration configuration](https://www.typescriptlang.org/tsconfig/downlevelIteration.html)

Inspected: for/of ES5 index-based emission versus Symbol.iterator helper; surrogate-pair counterexample; missing protocol fallback and emitted try/finally cleanup.

Limits: Rolling official configuration documentation inspected 2026-10-03; compiler version, target, helper and runtime Symbol.iterator must be pinned for execution.

## Source D13

[TypeScript enum constants](https://www.typescriptlang.org/docs/handbook/enums.html)

Inspected: Computed and constant members; closed constant-enum expression set; const-enum inlining; ambient const-enum isolatedModules/version-skew pitfalls and preserveConstEnums alternative.

Limits: Rolling handbook inspected 2026-10-03; restricted enum evaluation is not general compile-time execution or deep object freezing. Emission options and dependency versions matter.

## Source D14

[TypeScript strict-mode emission](https://www.typescriptlang.org/tsconfig/alwaysStrict.html)

Inspected: alwaysStrict parses ECMAScript strict mode and emits use strict.

Limits: Rolling option documentation inspected 2026-10-03; no compiler or emitted output executed.

## Source D15

[TypeScript target configuration](https://www.typescriptlang.org/tsconfig/target.html)

Inspected: target controls downleveling and default lib; ESNext meaning changes with compiler version.

Limits: Rolling option documentation inspected 2026-10-03; target/lib declarations are not proof a host supplies APIs or all ECMAScript semantics.

## Source D16

[ECMAScript array and object data forms](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html)

Inspected: 13.2.4 array initializers; 13.2.5.5-.6 object creation, ordered property definitions and spread; 13.15.5 assignment patterns.

Limits: Rolling ECMAScript 2027 draft inspected 2026-10-03; dynamic objects/arrays, not proposed immutable Record/Tuple values or engine qualification.

## Source D17

[ECMAScript indexed collection contracts](https://tc39.es/ecma262/multipage/indexed-collections.html)

Inspected: 23.1.2.1 Array.from; 23.1.3 fill/filter/find/findIndex/includes/indexOf/pop/push/shift/slice/sort/toSorted/unshift; 23.1.5.1 iterators; 23.2 TypedArray construction, subarray, slice, sort/toSorted and validation.

Limits: Rolling draft inspected 2026-10-03; runtime availability requires a conforming host. Algorithmic observable effects do not promise physical allocation, layout or wall-clock complexity.

## Source D18

[ECMAScript indexed object internals](https://tc39.es/ecma262/multipage/ordinary-and-exotic-objects-behaviours.html)

Inspected: 10.4.2 Array length/property definition; 10.4.5 integer-indexed TypedArray access, validity, buffer bounds, get/set.

Limits: Rolling draft inspected 2026-10-03; distinguishes property lookup, memory bounds, detachment and resize. Not an all-host execution result.

## Source D19

[ECMAScript keyed traversal and grouping](https://tc39.es/ecma262/multipage/keyed-collections.html)

Inspected: 24.1 Map constructor, groupBy, set and live iterators; 24.2 Set add and live iterators; average sublinear access requirement permits hashing or other implementations.

Limits: Rolling draft inspected 2026-10-03; expands inherited key/equality source scope to grouping/mutation, not a portable hashing/layout guarantee.

## Source D20

[Mozilla nested-array construction](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Indexed_collections)

Inspected: Sparse-array behavior and the explicit four-by-four arrays-of-arrays construction with a[i][j].

Limits: Page displayed last modified 2026-09-04, inspected 2026-10-03; construction does not establish rectangular shape, strides or a tensor library.

## Source D21

[Mozilla decorate-sort-undecorate construction](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/sort)

Inspected: Sorting with map: extract keys into temporary records, sort, map back; comparator reuse, in-place identity, copied alternatives and inconsistent comparator examples.

Limits: Rolling page inspected 2026-10-03; documentary construction, no current cross-engine execution or benchmark.

## Source D22

[Mozilla Set duplicate-removal construction](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Set)

Inspected: Remove duplicate elements from an array using spread/new Set; first-occurrence order and SameValueZero identity interpreted with normative Set algorithms.

Limits: Rolling page inspected 2026-10-03; global uniqueness, not adjacent-run compaction or structural object equality.

## Source D23

[V8 stable-sort implementation study](https://v8.dev/blog/array-sort)

Inspected: 2018-09-28 account, June 2019 preprocessing update: V8 7.0/Chrome 70 Timsort choice, V8 7.7 gather/writeback, temporary merge storage, user-code callbacks and fast-path/code-size tradeoffs.

Limits: Historical implementation rationale only; no transfer of its benchmark ratios, current engine algorithm or memory measurements to this packet.

## Source D24

[Immutable.js v5 List](https://immutable-js.com/docs/v5/List/)

Inspected: Persistent List get/set and endpoint operations; version-preserving updates; O(log32 N) indexed get/set, O(N) insert/delete; nested plain JS values and mutation-window caveats.

Limits: v5 documentation inspected 2026-10-03, patch release not pinned. Third-party immutable package, not ECMAScript/TypeScript standard library; no installation or performance measurement.

## Source D25

[Immutable.js v5 Stack](https://immutable-js.com/docs/v5/Stack/)

Inspected: Explicit singly linked representation; O(1) front insertion/removal; push/pop aliases also operate at front; reverse traversal is not efficient.

Limits: v5 documentation inspected 2026-10-03, patch release not pinned. Third-party package; not doubly linked or an intrusive ownership contract.

## Source D26

[Immutable.js distribution and structural reuse](https://immutable-js.com/)

Inspected: JavaScript/TypeScript distribution, npm immutable installation, included types, and unchanged-part reuse for new persistent versions.

Limits: Rolling provider documentation inspected 2026-10-03; marketing speed claims not adopted, supply chain and consumer performance unqualified.

## Source D27

[TS-Pattern library contracts](https://github.com/gvergnaud/ts-pattern)

Inspected: README installation, nested object/array matching, P.select, guard argument/P.when, P.union shared-handler examples, exhaustive/otherwise and type-checking cost caveat.

Limits: Upstream main inspected 2026-10-03 alongside manifest declaring 5.9.0; commit/tag and installed package not pinned. Runtime JS library plus optional TS checking, not TC39 syntax.

## Source D28

[TS-Pattern source manifest](https://raw.githubusercontent.com/gvergnaud/ts-pattern/main/package.json)

Inspected: Manifest version 5.9.0 and ESM/CommonJS JavaScript exports with declaration paths.

Limits: Rolling main inspected 2026-10-03; records repository-declared version, not independently verified registry release or target compatibility.

## Source D29

[TC39 pattern-matching proposal status](https://github.com/tc39/proposal-pattern-matching)

Inspected: README Status reports Stage 1; proposed match expression derives from destructuring but is a distinct proposed construct.

Limits: Inspected 2026-10-03; proposal is counterevidence against treating this syntax as adopted, not evidence that libraries cannot supply matching.

## Source D30

[ECMAScript destructuring bindings](https://tc39.es/ecma262/multipage/ecmascript-language-statements-and-declarations.html#sec-destructuring-binding-patterns)

Inspected: 14.3.3 object/array binding patterns, property/rest initialization, defaults and iterator-based binding; supplements old iteration-only source scope.

Limits: Rolling draft inspected 2026-10-03; binding decomposition is not pattern-dispatch or exhaustive coverage checking.

## Source D31

[ECMAScript cyclic-object serialization boundary](https://tc39.es/ecma262/multipage/structured-data.html#sec-json.stringify)

Inspected: 25.5.2 JSON serialization; SerializeJSONObject/SerializeJSONArray detect a repeated object on the active stack and throw TypeError.

Limits: Rolling draft inspected 2026-10-03; positive evidence for cyclic object graphs, not a source recursive-type declaration, graph serializer or GC implementation claim.

## Source D32

[ECMAScript grouping abstract operations](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-groupby)

Inspected: 7.3.34 AddValueToKeyedGroup and 7.3.35 GroupBy: ordered append, callback invocation, iterator acquisition and abrupt-close path.

Limits: Rolling draft inspected 2026-10-03; Boolean-key grouping interpretation is a scoped partition mechanism, not a supplied in-place partition operation.

## Source D33

[TypeScript tagged unions and coverage checks](https://www.typescriptlang.org/docs/handbook/2/narrowing.html)

Inspected: Discriminated Circle/Square objects, tag tests, type predicates and never-based switch exhaustiveness examples.

Limits: Rolling handbook inspected 2026-10-03; checker contracts erase, do not validate untyped input or prove arbitrary predicates. Extends inherited narrower flow/equality scope.

## Source D34

[TypeScript enum and object-alternative design](https://www.typescriptlang.org/docs/handbook/enums.html)

Inspected: Numeric/string enums, runtime emitted enum objects, const enums and Objects vs Enums named-object example.

Limits: Page displayed update 2026-09-28, inspected 2026-10-03. JS object alternative is not a closed enum type; const-enum emission/version-skew caveats remain.

## Source D35

[TypeScript object, array and tuple definitions (official source)](https://raw.githubusercontent.com/microsoft/TypeScript-Website/v2/packages/documentation/copy/en/handbook-v2/Object%20Types.md)

Inspected: Object properties, readonly aliases, ReadonlyArray, positional tuple types, fixed/optional/rest extent, literal out-of-range checks and readonly tuples.

Limits: Official rendered objects page failed twice; upstream documentation source used 2026-10-03. Rolling branch, no compiler run; readonly is not deep runtime immutability.

## Source D36

[TypeScript 3.7 recursive-alias design](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-3-7.html)

Inspected: (More) Recursive Type Aliases: deferred top-level type arguments permit recursive JSON/array/tuple shapes; direct type Foo = Foo remains rejected.

Limits: Versioned introduction inspected 2026-10-03, not a current checker benchmark, termination proof or runtime representation guarantee.

## Source D37

[TypeScript documented recursive reference construction](https://www.typescriptlang.org/docs/handbook/advanced-types.html)

Inspected: Type Aliases examples: Tree<T> optional left/right references and LinkedList<Type> = Type & { next: LinkedList<Type> }, with property traversal.

Limits: Legacy handbook inspected 2026-10-03; only these concrete examples reused. Other historical statements on recursive conditional types are not current authority; no complete container API implied.

## Source D38

[TypeScript indexed-access option](https://www.typescriptlang.org/tsconfig/noUncheckedIndexedAccess.html)

Inspected: Option adds undefined to undeclared indexed fields.

Limits: Rolling option documentation inspected 2026-10-03; compile-time information, not emitted bounds traps.

## Source D39

[TypeScript library declarations configuration](https://www.typescriptlang.org/tsconfig/lib.html)

Inspected: lib selects declarations, including ES2023 toSorted/findLast and DOM/WebWorker surfaces; ESNext changes over time.

Limits: Rolling option documentation inspected 2026-10-03; declaration availability and target selection do not install runtime APIs/polyfills.

## Source D40

[TypeScript destructuring and object-spread guide](https://www.typescriptlang.org/docs/handbook/variable-declarations.html)

Inspected: Destructuring/defaults and Spread: shallow copying, later-field overwrite, only own enumerable properties, lost prototype methods.

Limits: Rolling page inspected 2026-10-03; stale generic-spread prohibition and upcoming-using text are not adopted as current claims.

## Source D41

[TypeScript 4.1 indexed-access checking design](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-4-1.html)

Inspected: Checked Indexed Accesses: noUncheckedIndexedAccess diagnoses array access even inside length-checked loops; not automatically enabled by strict.

Limits: Versioned introduction inspected 2026-10-03; current configuration execution/soundness not tested.

## Source D42

[D3 binary-search APIs](https://d3js.org/d3-array/bisect)

Inspected: bisector(accessor/comparator), left/right duplicate insertion boundaries and optional [lo, hi) sorted search range.

Limits: D3 site displays 7.9.0 umbrella version; paired d3-array manifest identifies 3.2.4. No install or runtime qualification.

## Source D43

[D3 array package boundary](https://raw.githubusercontent.com/d3/d3-array/main/package.json)

Inspected: Upstream main manifest: d3-array 3.2.4, ESM exports, Node >=12, internmap dependency range 1 - 2.

Limits: Inspected 2026-10-03; moving branch is not a pinned registry artifact or resolved dependency lock. TS declaration-package compatibility unqualified.

## Source D44

[D3 bisector implementation](https://raw.githubusercontent.com/d3/d3-array/main/src/bisector.js)

Inspected: left/right halve [lo, hi) with unsigned midpoint; < versus <= defines before/after-equal positions; accessor and comparator dispatch and comparable-self check.

Limits: Inference: logarithmic comparator calls for valid bounded index ranges; unsigned midpoint and arbitrary callback cost preclude an unrestricted size or wall-time guarantee. No execution.

## Source D45

[D3 sorting and selection contracts](https://d3js.org/d3-array/sort)

Inspected: quickselect in-place kth order statistic, inclusive lo/hi and unsorted selected prefix; sort accessor runs once per element and produces copied output.

Limits: Inspected 2026-10-03; algorithmic selection complexity/failure guarantees not established. Paired d3-array main manifest 3.2.4; no runtime qualification.

## Source D46

[Yallist concrete linked representation](https://github.com/isaacs/yallist)

Inspected: README doubly linked representation, forward/reverse traversal, head/tail and Node next/prev/value/list; moving existing nodes and wrong-list removal error.

Limits: Inspected 2026-10-03; named external package, paired main manifest 5.0.0. README default-export wording not relied on; wrapper nodes do not prove user-embedded intrusive links.

## Source D47

[Yallist package version boundary](https://raw.githubusercontent.com/isaacs/yallist/main/package.json)

Inspected: Upstream main manifest identifies yallist 5.0.0.

Limits: Inspected 2026-10-03; moving source snapshot, not installed or registry-release verification.

## Source D48

[Yallist node and list implementation](https://raw.githubusercontent.com/isaacs/yallist/main/src/index.ts)

Inspected: Yallist<T> and Node<T> next/prev/list/value, bidirectional traversals, removeNode list check, membership transfer and node allocation.

Limits: Inspected 2026-10-03; pointer mutation can break invariants. Generic TS source is not a demonstrated complete consumer build or ownership/lifetime type proof.

## Source D49

[datastructures-js priority-queue implementation](https://raw.githubusercontent.com/datastructures-js/priority-queue/master/src/priorityQueue.js)

Inspected: PriorityQueue constructor requires comparator; enqueue uses Heap.insert, dequeue/pop extractRoot; iterator destructively pops.

Limits: Inspected 2026-10-03; paired manifest 6.4.0 depends on @datastructures-js/heap ^4.3.7. Resolved heap, ties, empty behavior, exception rollback and complexity not qualified.

## Source D50

[datastructures-js priority-queue package boundary](https://raw.githubusercontent.com/datastructures-js/priority-queue/master/package.json)

Inspected: Manifest @datastructures-js/priority-queue 6.4.0, CommonJS main, index.d.ts types and @datastructures-js/heap ^4.3.7.

Limits: Inspected 2026-10-03; main/master snapshots and dependency range are not a registry artifact lock or a tested TS/runtime combination.

## Source D51

[Quickselect author algorithm description](https://github.com/mourner/quickselect)

Inspected: README identifies Floyd-Rivest selection, in-place inclusive interval, kth element and partially ordered example.

Limits: Inspected 2026-10-03 as D3 documentation's implementation link; README contains no explicit complexity bound. Not used to infer a current unstable full-sort API.

## Source D52

[ECMAScript 2025 language values and numeric operations](https://tc39.es/ecma262/2025/multipage/ecmascript-data-types-and-values.html)

Inspected: 6.1 language types; 6.1.4 String; 6.1.6 Number/BigInt arithmetic, shifts, division and string conversion.

Limits: Normative 2025 edition, inspected 2026-10-03; specification mathematical values are not extra source-language numeric types; no engine/resource qualification.

## Source D53

[ECMAScript 2025 text processing](https://tc39.es/ecma262/2025/multipage/text-processing.html)

Inspected: 22.1.3 includes/indexOf, normalize, padStart/padEnd, slice/substring, split and string iterator; 22.2.7.1 RegExpExec and 22.2.7.2 RegExpBuiltinExec.

Limits: Normative 2025 edition; Unicode well-formedness, normalization, scalar traversal and graphemes remain separate; no regex time or allocation bound.

## Source D54

[ECMAScript 2025 numbers and Math](https://tc39.es/ecma262/2025/multipage/numbers-and-dates.html)

Inspected: Number construction, isSafeInteger and safe-integer constants; toFixed/toPrecision/toExponential; BigInt construction/asIntN/asUintN; Math fround/f16round, imul, log/log1p/log2, sqrt, sin/tan, pow, min/max.

Limits: Normative 2025 edition; Math's implementation-approximated functions do not gain universal accuracy guarantees; floating storage/rounding is not an additional arithmetic primitive.

## Source D55

[ECMAScript 2025 numeric abstract conversions](https://tc39.es/ecma262/2025/multipage/abstract-operations.html)

Inspected: 7.1.3 ToNumeric; 7.1.4 ToNumber and StringToNumber grammar; integer conversions through 7.1.15, including ToUint8Clamp, StringToBigInt and ToBigInt64.

Limits: Normative 2025 edition; conversions may invoke user code; internal conversion algorithms are not individually exposed source functions.

## Source D56

[ECMAScript 2025 numeric parsing](https://tc39.es/ecma262/2025/multipage/global-object.html)

Inspected: 19.2.4 parseFloat and 19.2.5 parseInt, including radix, longest-prefix, malformed and precision rules.

Limits: Normative 2025 edition; these parsers are not locale parsers or strict whole-string validators.

## Source D57

[ECMAScript 2025 typed storage and join](https://tc39.es/ecma262/2025/multipage/indexed-collections.html)

Inspected: 23.1.3.18 Array.prototype.join; 23.2 typed-array constructors and Table 73 element types/conversions: signed, unsigned, clamped and floating storage.

Limits: Normative 2025 edition; fixed-width storage conversions do not make ordinary Number/BigInt expressions fixed-width arithmetic; no physical allocation count promised.

## Source D58

[ECMAScript 2025 DataView](https://tc39.es/ecma262/2025/multipage/structured-data.html)

Inspected: 25.3.1.4 view out-of-bounds; 25.3.1.5 GetViewValue and 25.3.1.6 SetViewValue coercion/bounds steps; named-width DataView get/set methods and littleEndian defaults.

Limits: Normative 2025 edition; coercion can precede bounds failure; detached/resized/shared-buffer histories require their own contract beyond a fixed-buffer baseline.

## Source D59

[ECMAScript 2025 template evaluation](https://tc39.es/ecma262/2025/multipage/ecmascript-language-expressions.html)

Inspected: 13.2.8.5 template evaluation and 13.2.8.6 substitution evaluation: expression order and ToString concatenation.

Limits: Normative 2025 edition; ordinary template interpolation is not output escaping, locale formatting or a purity guarantee.

## Source D60

[ECMA-402 2025 collation and segmentation](https://tc39.es/ecma402/2025/)

Inspected: 10.3.3 Collator compare and CompareStrings; available locale/data requirements; 19.1.1 Segmenter constructor, 19.2.3 locale data and 19.8.1 FindBoundary.

Limits: Normative 2025 edition; locale/data and segmentation boundaries are implementation-dependent, with Unicode recommendations; no universal host Unicode/ICU data version pinned.

## Source D61

[Node v24.10.0 TextDecoder/TextEncoder](https://nodejs.org/download/release/v24.10.0/docs/api/util.html)

Inspected: TextDecoder encoding tables for full/small/no ICU builds, fatal/BOM options and streaming decode; TextEncoder UTF-8 Uint8Array output.

Limits: Versioned Node v24.10.0 docs inspected 2026-10-03; host/build capability, not ECMAScript or a TypeScript runtime guarantee; no execution.

## Source D62

[Node v24 buffer encodings](https://nodejs.org/docs/latest-v24.x/api/buffer.html)

Inspected: Buffers and character encodings: UTF-8 replacement, UTF-16LE, latin1 truncation, base64 whitespace/URL alphabet, base64url padding omission and hex truncation examples.

Limits: Page displayed v24.21.0 on 2026-10-03; moving v24 documentation used after versioned v24.10.0 Buffer URL failed retrieval. Not a pinned deployed host or strict validation guarantee.

## Source D63

[decimal.js arithmetic contract](https://mikemcl.github.io/decimal.js/)

Inspected: Decimal constructor and add/div; precision, rounding, minE/maxE and configuration validation; clone independent constructors.

Limits: Rolling maintainer docs inspected 2026-10-03 alongside manifest reporting 10.6.0, not a version-pinned artifact. Resource consumption, installed dependencies and all transcendental accuracy remain unqualified.

## Source D64

[decimal.js provider/version boundary](https://raw.githubusercontent.com/MikeMcl/decimal.js/master/package.json)

Inspected: Upstream manifest: decimal.js 10.6.0, CommonJS/ESM exports and bundled decimal.d.ts.

Limits: Moving master snapshot inspected 2026-10-03; provider is MikeMcl/decimal.js. Manifest establishes packaging/version metadata, not arithmetic behavior or installed/compiler compatibility.

## Source D65

[Fraction.js exact rational operations](https://github.com/rawify/Fraction.js)

Inspected: Maintainer README: BigInt numerator/denominator/sign, string parsing, arithmetic methods, rational-result restrictions and parse/division errors.

Limits: Moving repository README inspected 2026-10-03 alongside manifest reporting 5.3.4; exact stored rational does not recover precision lost before Number input, and large intermediates remain resource-dependent.

## Source D66

[Fraction.js provider/version boundary](https://raw.githubusercontent.com/rawify/Fraction.js/main/package.json)

Inspected: Upstream manifest: fraction.js 5.3.4, module exports and bundled .d.ts/.d.mts declaration entries.

Limits: Moving main snapshot inspected 2026-10-03; provider is rawify/Robert Eisele. No installed package or declaration/compiler qualification.

## Source D67

[Complex.js supplied operations](https://github.com/rawify/Complex.js)

Inspected: Maintainer README: Number real/imaginary components, construction, add/sub/mul/div/pow/sqrt/log and trigonometric operations.

Limits: Moving README inspected 2026-10-03 alongside manifest reporting 2.4.3; binary64 components, not arbitrary-precision complex or a verified branch-cut/error bound.

## Source D68

[Complex.js provider/version boundary](https://raw.githubusercontent.com/rawify/Complex.js/main/package.json)

Inspected: Upstream manifest: complex.js 2.4.3 and bundled complex.d.ts.

Limits: Moving main snapshot inspected 2026-10-03; provider is rawify/Robert Eisele. Packaging metadata does not certify numeric accuracy or compiler/runtime compatibility.

## Source D69

[D3 array statistical contracts](https://d3js.org/d3-array/summarize)

Inspected: mean, median/quantile (R-7), variance (Welford, unbiased sample) and deviation; missing/empty-input and minimum-count rules.

Limits: Rolling official docs inspected 2026-10-03; read alongside d3-array 3.2.4 manifest and version-tagged mean source. No universal error bound or population-variance default inferred.

## Source D70

[d3-array v3.2.4 mean implementation](https://raw.githubusercontent.com/d3/d3-array/v3.2.4/src/mean.js)

Inspected: Complete mean function: Number coercion and ordinary sum/count, null/undefined/NaN filtering, optional accessor arguments and empty undefined result.

Limits: Version-tagged source inspected 2026-10-03; accessor effects/throws and floating cancellation remain possible. variance source retrieval failed; its algorithm claim rests on official documentation, not execution.

## Source D71

[V8 historical RegExp complexity limits](https://v8.dev/blog/non-backtracking-regexp)

Inspected: 2021-01-11 article: Irregexp backtracking counterexample and V8 v8.8 experimental non-backtracking engine flags and excluded constructs.

Limits: Historical implementation evidence, not current default-engine or linear-time qualification; no adversarial expression executed.

## Source D72

[Withdrawn JavaScript SIMD proposal](https://github.com/tc39/ecmascript_simd)

Inspected: Repository status: proposal withdrawn from Stage 3, no active browser pursuit, WebAssembly SIMD focus and limits of the former polyfill.

Limits: Archived historical proposal (2022 archive), inspected 2026-10-03; not an exhaustive proof that all third-party SIMD providers are absent.

## Source D73

[WebAssembly SIMD JavaScript boundary](https://github.com/WebAssembly/simd/blob/main/proposals/simd/W3CTAG-SIMDExplainer.md)

Inspected: Explainer motivation and JS boundary: fixed 128-bit vectors, scalar access through shared linear memory/calls, v128 not exposed as a JS value.

Limits: Historical proposal explanation, inspected 2026-10-03; describes the boundary, not current browser/CPU qualification or measured speed.

## Source D74

[V8 WebAssembly SIMD deployment route](https://v8.dev/features/simd)

Inspected: SIMD feature article, published 2020 and updated 2022-11-06: v128, completed proposal, historical browser support, feature detection, fallback binaries and Emscripten compilation route.

Limits: Historical Chrome 91/Firefox 89 support statements are not current target coverage; JS/TS require a separate WebAssembly artifact and host feature check. No build or performance run.

## Source D75

[TypeScript primitive and BigInt checker boundary](https://www.typescriptlang.org/docs/handbook/2/everyday-types.html)

Inspected: The primitives string, number and boolean; no separate integer/floating type; any disables further checks; later bigint section identifies ES2020 runtime primitive.

Limits: Rolling official handbook inspected 2026-10-03; compiler version and package/declaration resolution not qualified by prose inspection.

## Source D76

[TypeScript 3.2 BigInt introduction](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-3-2.html)

Inspected: BigInt subsection: bigint/number assignment and mixed-arithmetic checks, explicit conversions, typeof narrowing and historical downleveling limitations.

Limits: Historical TS 3.2 introduction; its then-ESNext target restriction is not transplanted into current compiler requirements. No current compiler execution.

## Source D77

[TypeScript 7.0 native port release](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/)

Inspected: 2026-07-08 post: Go native port, 6.0-compatible checking claim and exceptions, hard errors for ES5 target/downlevelIteration/alwaysStrict false, strict and other default changes, no API until 7.1.

Limits: Author-reported compatibility/speed; no compiler execution or parity test.

## Source D78

[TypeScript 6.0 release and deprecations](https://devblogs.microsoft.com/typescript/announcing-typescript-6-0/)

Inspected: 2026-03-23 post: last JS-codebase release; strict default true; target es5, downlevelIteration, node10 resolution and alwaysStrict false deprecated; es2025 target/lib and Temporal declarations.

Limits: Release post, not a pinned compiler qualification.

## Source D79

[TypeScript 4.7 variance annotations](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-4-7.html)

Inspected: Optional Variance Annotations for Type Parameters: out/in/in out markers, checked against use, structural-model rationale and cycle/performance motivation; instantiation expressions.

Limits: Versioned introduction; current checker behaviour not executed.

## Source D80

[TypeScript strictFunctionTypes option](https://www.typescriptlang.org/tsconfig/strictFunctionTypes.html)

Inspected: Function-syntax parameter checking example and explicit method-syntax exception motivated by unsafe existing hierarchies including DOM.

Limits: Rolling option page; default comes from strict (D78), not this page.

## Source D81

[TypeScript useUnknownInCatchVariables option](https://www.typescriptlang.org/tsconfig/useUnknownInCatchVariables.html)

Inspected: Catch variable typed unknown instead of any (support since 4.0) because a thrown value cannot be guaranteed to be an Error.

Limits: Rolling option page; no compiler execution.

## Source D82

[TypeScript throws-clause suggestion #13219](https://github.com/microsoft/TypeScript/issues/13219)

Inspected: Issue "Suggestion: throws clause and typed catch clause": closed and locked by the TypeScript team as concluded, not to be reopened; reconsideration criteria quoted by commenters.

Limits: Project issue tracker decision, not specification text; linked rationale comment was not itself rendered.

## Source D83

[MDN closures guide](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Closures)

Inspected: Closure definition, creation at function creation, makeFunc outliving its caller, shared versus per-call environments, var/let loop capture and memory/performance note. Page modified 2025-11-04.

Limits: Secondary reference describing ECMAScript behaviour; engine closure representation not specified.

## Source D84

[MDN Function.prototype.bind](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Function/bind)

Inspected: Bound function return value, fixed this, prepended leading arguments (Partially applied functions), new ignores bound this, rebinding ignored. Page modified 2026-05-22.

Limits: Secondary reference; only leading arguments can be bound.

## Source D85

[MDN Error cause](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Error/cause)

Inspected: options.cause on Error construction, any-value cause, re-throw wrapping examples, property attributes; specification link InstallErrorCause in ECMAScript 2027 draft. Page modified 2026-01-21.

Limits: Secondary reference; presence depends on the wrapping code supplying a cause.

## Source D86

[MDN Generator.prototype.next](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Generator/next)

Inspected: next(value) supplies the paused yield result, first value discarded, done:true after completion, TypeError if already running.

Limits: Secondary reference; no multi-shot or whole-stack continuation facility is described.

## Source D87

[TypeScript declaration merging](https://www.typescriptlang.org/docs/handbook/declaration-merging.html)

Inspected: Interface merging rules (non-function conflicts, overload ordering), module augmentation with runtime prototype patch example, global augmentation, no new top-level declarations, default exports and class merging disallowed.

Limits: Rolling handbook; augmentations change checker declarations only, runtime patching is separate.

## Source D88

[fast-check introduction](https://fast-check.dev/docs/introduction/)

Inspected: Property-based testing for JavaScript/TypeScript: generated inputs, property checked over hundreds of cases, shrinking to smallest failing input.

Limits: Third-party testing library; version and default run count not shown; checks samples, not proofs.

## Source D89

[Node.js process termination APIs](https://nodejs.org/api/process.html)

Inspected: Node v26.11.1: process.abort immediate exit with core file, process.exit synchronous termination abandoning pending work, default uncaughtException print-and-exit-1 and unsafe-resume warning.

Limits: Host API for Node only; browsers and other hosts differ.

## Source D90

[Effect type (Effect 4 documentation)](https://effect.website/docs/v4/getting-started/the-effect-type)

Inspected: Effect<Success, Error, Requirements> parameters, lazy immutable descriptions executed by the Effect runtime, Requirements as Context data.

Limits: Third-party library documentation; composition/accumulation rules and default services not covered by this page.

## Source D91

[TypeScript classes: implements, abstract and structural class comparison](https://www.typescriptlang.org/docs/handbook/2/classes.html)

Inspected: implements clause cautions, abstract members/classes with concrete printName example, Relationships Between Classes structural comparison.

Limits: Rolling handbook re-read 2026-10-12 for these sections; supplements S8.

## Source D92

[TypeScript 3.7 assertion functions](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-3-7.html)

Inspected: Assertion Functions: asserts condition and asserts val is T signatures, throwing example bodies and narrowing after a returning call.

Limits: Versioned introduction; the checker relies on the declared signature, while the runtime check is ordinary user code.
