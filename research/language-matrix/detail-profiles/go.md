# Go detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/go.md) · [Detail owner](../details/go.json)

Reviewed: 2026-10-12 UTC. Scope: F01-F04: go1.27 specification (May 26, 2026 heading), official package pages displaying go1.27.1, independently scoped historical implementation accounts and named external providers; reviewed 2026-10-03 UTC, no new execution. Outside-packet claims retain their previous source scope. F05-F06 checkpoint 004 uses the same go1.27/go1.27.1 baseline; separately versioned providers and GOEXPERIMENT=simd are explicitly scoped in sources. 2026-10-12 check: spec heading still go1.27 (May 26, 2026); go1.27.2 (2026-10-08) is the current release and the errors page displays go1.27.2. Package claims labelled go1.27.1 were not all re-read; no API change between go1.27.1 and go1.27.2 was assumed or found in the claims checked.

Checkpoint003 revisits all 68 exact F01-F04 questions: 66 classified and 2 investigated unknowns, with language, library, tooling and documented construction boundaries. This is not a compiler audit, whole-language completion or ANVL adoption; 53 outside-packet child claims are preserved. Checkpoint 004 freshly reviews all 30 F05-F06 questions (including 3 inherited cells): 30 classified, 0 unknown; separate-agent acceptance pending. Receipt: experiments/process-018/rust-go-text-numeric-review-004.json. Other families are not revalidated by checkpoint 004. 2026-10-12 check: reviewed all 79 F03/F04/F07/F12/F15/F23/F24 claims and the 14 absent claims elsewhere against the go1.27 specification, Go 1.26/1.27 release notes, release history and errors page read today (third-party provider pages were not re-fetched); no support level changed; updated 7 notes (F15.generic_constraints twice: self-reference and comparable) for Go 1.26/1.27 changes (F15.generic_functions, F15.type_inference, F15.generic_constraints, F12.interfaces, F11.methods, F23.error_causes, F21.tracing_gc) from S1, D38 and D97-D99; the 4 investigated priority unknowns (F03.view_patterns, F07.once_callable, F23.conditions_restarts, F24.effect_polymorphism) stay open; no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | Assignment replaces a variable's stored value; struct fields and array/slice elements may also be addressable variables. Rebinding a slice descriptor is distinct from mutating shared backing storage. | [S1](../profiles/go.md#source-s1) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | partial | const names cannot be reassigned, but only constant boolean, numeric and string values qualify. This is not a read-only binding form for arbitrary runtime results, structs, slices or maps, nor a deep-freeze mechanism. | [S1](../profiles/go.md#source-s1) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | Blocks and source declaration position determine identifier scope; package-level function names have package scope. Calls do not change the declaration to which an ordinary name refers. | [S1](../profiles/go.md#source-s1) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | unknown | The inspected lexical-scope rules and explicit context.Context/WithValue propagation do not establish implicit lookup through active caller bindings. Bounded primary-source search found context passing, not a qualifying dynamic-name facility; no ecosystem-wide absence is claimed. Next check: a named provider with nested binding, unwinding and goroutine-isolation semantics. | [S1](../profiles/go.md#source-s1), [D17](#source-d17) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | Inner blocks may redeclare a name. Same-block declarations generally may not; := may reuse same-typed variables only with at least one new nonblank variable, and that reuse assigns the existing variable rather than introducing a shadow. | [S1](../profiles/go.md#source-s1) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | language | Declared storage without an explicit initializer is initialized recursively to its type's zero value. Thus an in-scope read is not a read of uninitialized storage; there is no need for branch-sensitive definite-assignment rejection. A branch that omits an intended assignment can still yield valid zero/nil, which is not proof of application intent. | [S1](../profiles/go.md#source-s1) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | const declarations denote compile-time boolean, numeric or string constants, typed or untyped, with constant-expression and representability rules; they are distinct from variables initialized by runtime calls. | [S1](../profiles/go.md#source-s1) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | if/else statements choose blocks from a boolean condition and may have an initializer statement; expression and type switches select among cases. These are statements, not general value-yielding conditional expressions. | [S1](../profiles/go.md#source-s1) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | && and \|\| evaluate the left operand first and evaluate the right only when required; an unneeded right-hand call or receive does not execute. | [S1](../profiles/go.md#source-s1) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | Named func declarations specify typed parameters and zero, one or multiple results; direct calls evaluate arguments before entry and obey assignability rules. A result-bearing body must end in a terminating statement. | [S1](../profiles/go.md#source-s1) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | return may terminate a function before subsequent statements and supplies the required results; deferred calls run before returning to the caller. It does not return from a surrounding caller or another goroutine. | [S1](../profiles/go.md#source-s1) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Package-scoped named functions can call themselves or one another under the ordinary name-resolution and call rules. This claim is for ordinary nongeneric calls, not arbitrarily expanding generic instantiations or bounded stack use. | [S1](../profiles/go.md#source-s1) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | absent | In the inspected language grammar, =, compound assignment, := and ++/-- are statements, not value-producing operands. Multi-assignment does not make an assignment expression. | [S1](../profiles/go.md#source-s1) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | language | Calls, method calls, receives and binary logical operations within an expression/assignment/return are ordered lexically left-to-right, subject to short circuit. This does not totally order ordinary variable reads and indexing relative to calls; the spec's []int{a,f()} can produce either stated result. Package initialization has dependency ordering. | [S1](../profiles/go.md#source-s1) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | for condition tests before each iteration and may run zero times; for with no condition repeats unconditionally until control exits. Neither depends on a keyword named while. | [S1](../profiles/go.md#source-s1) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | constructible | An unconditional for with body work followed by conditional break supplies body-before-test repetition. The inspected bufio.Reader.collectFragments source calls ReadSlice before inspecting its result and deciding to break. This is a source construction, not native do-while syntax; moving a continue before the test skips it and requires deliberate restructuring. | [S1](../profiles/go.md#source-s1), [D15](#source-d15) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | A three-clause for has explicit initializer, boolean test and post statement. Integer range (Go 1.22+) yields 0 through n-1, with no iterations for n<=0; array/slice range indices similarly stop before len. Declared iteration variables are distinct per iteration in Go 1.22+. | [S1](../profiles/go.md#source-s1) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | range covers arrays, slices, strings, maps, channels and, since Go 1.23, supported yield-function signatures. A function iterator must stop calling yield after it returns false on early loop termination. Channel range waits for close; nil channels block, and map traversal order is unspecified. | [S1](../profiles/go.md#source-s1) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | for condition tests before each iteration and may run zero times; for with no condition repeats unconditionally until control exits. Neither depends on a keyword named while. | [S1](../profiles/go.md#source-s1) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | Unlabeled break exits the innermost for, switch or select in the same function; a switch nested in a loop changes which construct it exits. | [S1](../profiles/go.md#source-s1) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | continue advances to the end of the selected enclosing for block and then its next iteration, including the post statement when present. It is not an exit from the function and cannot target another function. | [S1](../profiles/go.md#source-s1) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | language | Nested loops have block-scoped bindings; labels explicitly select an enclosing for for continue or an enclosing for/switch/select for break. Labels are function-local and cannot cross a nested function boundary. The spec supplies nested OuterLoop/RowLoop examples. | [S1](../profiles/go.md#source-s1) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | absent | Go's for is a statement and break accepts only an optional label, not a result expression. Assigning an outer variable before break is not a value carried by the exit construct. | [S1](../profiles/go.md#source-s1) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | absent | No language guarantee of bounded-stack tail calls is established for current Go: the go1.27 call/return grammar has no become construct, and the Go team's historical proposal #22624 explicitly identifies the missing tail-call semantics and stack-observation issue. This does not assert that every compiler misses every optional optimization. | [S1](../profiles/go.md#source-s1), [D6](#source-d6) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | Nested loops have block-scoped bindings; labels explicitly select an enclosing for for continue or an enclosing for/switch/select for break. Labels are function-local and cannot cross a nested function boundary. The spec supplies nested OuterLoop/RowLoop examples. | [S1](../profiles/go.md#source-s1) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | absent | The complete ForStmt grammar has no exhaustion-else clause. An explicit status variable and later if can distinguish outcomes but is not the syntactic normal-exhaustion construct asked about. | [S1](../profiles/go.md#source-s1) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | tooling | Gobra's separately installed prototype verifier accepts annotated Go-subset loops with invariant and decreases clauses. Its tutorial distinguishes partial correctness from termination and checks loop preservation/progress through Viper backends. This is not ordinary Go compiler checking, a runtime assertion facility, or a proof of arbitrary Go/library code; no verifier release or run is qualified here. | [D7](#source-d7) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | language | goto transfers to a label in the same function. It may not introduce variables into scope by skipping their creation, and a jump from outside a block may not enter it. Labels do not cross nested function boundaries. | [S1](../profiles/go.md#source-s1) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | struct declares an ordered sequence of named, typed fields, including optional embedding and tags. Value fields form products, while pointer/slice/map fields retain their own reference semantics; this is not a portable packed-memory ABI claim. | [S1](../profiles/go.md#source-s1) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | third_party | github.com/samber/lo v1.53.0 supplies heterogeneous Tuple2[A,B] products, a positional T2(a,b) constructor and Unpack() (A,B) for binding components with multiple assignment; higher arities are separate types. Go multiple results alone are not first-class tuples, and neither this provider nor ordinary multi-assignment supplies native nested struct/array patterns. Separate external module, not Go stdlib. | [D11](#source-d11), [S1](../profiles/go.md#source-s1) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | partial | Interface values hold typed dynamic payloads and a type switch can discriminate them, as the Go FAQ's error/AST discussion explains. This is an open interface/type-discrimination mechanism, not a language declaration of a closed sum containing only selected alternatives; the FAQ explicitly distinguishes those variant types. | [S1](../profiles/go.md#source-s1), [D5](#source-d5) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | constructible | The specification's named TimeZone integer type with typed const/iota members is a documented enum-like construction. The names are finite, but the type still admits other representable integer values; it is not a closed enumeration or automatic exhaustiveness check. | [S1](../profiles/go.md#source-s1), [D4](#source-d4) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | third_party | github.com/samber/lo v1.53.0 supplies heterogeneous Tuple2[A,B] products, a positional T2(a,b) constructor and Unpack() (A,B) for binding components with multiple assignment; higher arities are separate types. Go multiple results alone are not first-class tuples, and neither this provider nor ordinary multi-assignment supplies native nested struct/array patterns. Separate external module, not Go stdlib. | [D11](#source-d11), [S1](../profiles/go.md#source-s1) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | partial | Type switches select cases by an interface value's dynamic type and bind a value with the single case type. Expression switches select by equality. This establishes shallow type/value discrimination, not recursive product/constructor decomposition; the separately searched matcher ecosystem is not inferred from switch syntax. | [S1](../profiles/go.md#source-s1), [D5](#source-d5) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | tooling | nishanths/exhaustive v0.13.0 is a separate static analyzer for switches over its defined enum-like constant types (and optionally map literal keys). Same-package checking includes all members; external-package checking requires exported members. By default a default arm alone does not satisfy it. Not built-in checking of open interface/type switches or arbitrary structural patterns; not executed here. | [D13](#source-d13) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | constructible | Effective Go's PathError example binds a successful type assertion and then restricts it with ok && e.Err == syscall.ENOSPC. This inspected if construction supplies a guarded typed-alternative test, not a type-switch case guard or automatic fall-through to the next pattern. | [D4](#source-d4), [S1](../profiles/go.md#source-s1) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | The specification's TreeNode and generic next-pointer List examples allow recursive pointer-linked products. Direct or indirect self-containment through only struct/array components is invalid; pointer, slice and other reference-bearing routes break that size recursion. This does not choose an ownership or cycle-reclamation policy. | [S1](../profiles/go.md#source-s1) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | Struct assignment copies the stored product value, after which addressable selected fields may be assigned independently; keyed literals also reconstruct products. Embedded references are copied, not deep-cloned, so mutating a referenced slice/map can affect both records. No record-spread/update shorthand or immutable-update guarantee is claimed. | [S1](../profiles/go.md#source-s1) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | partial | One type-switch clause may list several alternative types (the spec uses case bool, string). Its declared binder then retains the guard's interface type rather than a common concrete payload type. This is combined shallow type alternatives, not arbitrary OR-composition of nested binding patterns. | [S1](../profiles/go.md#source-s1) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | unknown | The spec's type/expression switches and the inspected go-pattern-match README's Patterner/When predicates do not demonstrate matching through a representation-hiding computed view. A generic predicate hook alone does not establish that mechanism. Next inspect a concrete provider's computed-view and failure example; no ecosystem-wide absence is claimed. | [S1](../profiles/go.md#source-s1), [D19](#source-d19) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | language | [N]T has nonnegative constant extent N as part of its type and indexes 0 through N-1. Distinct array values have distinct element storage; copying an array does not deep-copy references inside its elements. | [S1](../profiles/go.md#source-s1) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | language | Slices plus append provide dynamic length. append reuses capacity when sufficient and otherwise allocates a new backing array; callers retain the returned slice. Existing aliases stay attached to their prior array, not invalid raw pointers; the growth factor and allocation cost are not language guarantees. | [S1](../profiles/go.md#source-s1) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | language | Slicing arrays or slices creates a descriptor sharing the underlying array; its length and capacity delimit indexing/reslicing. This does not copy elements or transfer ownership, and surviving aliases can observe element mutation. | [S1](../profiles/go.md#source-s1) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | language | Nested array types such as [3][5]int provide fixed rectangular dimensions and successive indexing; nested slices can instead be ragged and require initializing each inner slice. No general tensor layout, strided view or dynamic-rank API is implied. | [S1](../profiles/go.md#source-s1) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | constructible | The specification explicitly constructs type List[T any] struct { next *List[T]; value T }, a one-successor linked representation. It is programmer-defined storage, not a named standard-library singly linked container or a qualified insertion/removal implementation. | [S1](../profiles/go.md#source-s1) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | standard_library | container/list supplies doubly linked Element.Next/Prev and List.Front/Back, PushFront/PushBack and Remove, hence both-end insertion/removal. Zero-value List is usable; payloads are any. Remove requires nonnil Element. This is a linked deque mechanism, not a contiguous ring-buffer or generic payload container. | [D1](#source-d1) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | partial | The external gVisor ilist docs at revision 573d5e7127a8 explicitly describe an intrusive List and an Entry embedded in user structs; Linker exposes next/previous links. Transfer operations empty the source list. Membership, copying-while-linked and lifetime misuse enforcement were not established from the inspected API and the pinned source fetch failed, so this does not claim a safe ownership contract or drop-in portable dependency qualification. | [D10](#source-d10) |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | third_party | benbjohnson/immutable v0.4.3 List.Append/Prepend/Set return new collection snapshots and leave the old list available; mutation builders are a different API and become invalid after List(). This is persistent collection state, not deep immutability of pointer-valued elements. The docs warn of CPU/memory overhead; tree layout, sharing granularity and measured costs remain unqualified. | [D9](#source-d9) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | language | map[K]V supplies associative lookup with comparable keys; missing entries yield the value zero plus an optional found boolean, nil-map writes panic, and order is unspecified. The official Go 1.24 implementation account documents Swiss hash tables, separately from the language contract, which does not mandate that layout or a worst-case constant-time bound. | [S1](../profiles/go.md#source-s1), [D18](#source-d18) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | third_party | benbjohnson/immutable v0.4.3 SortedMap is a B+tree with traversal sorted by its Comparer, not insertion order. Keys comparing equal address one entry. This is a separate external dependency; built-in Go maps do not gain ordering. Custom comparison laws and referent mutation remain caller obligations. | [D9](#source-d9) |
| [F04.set](../detail-features/f04.md#f04set) Sets | constructible | Effective Go constructs a set using map[string]bool: true denotes membership, indexing an absent key is false, and delete removes it. Uniqueness follows Go key equality/comparability, not an arbitrary user equality function. This is a documented map construction, not a supplied generic Set type. | [D4](#source-d4), [S1](../profiles/go.md#source-s1) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | standard_library | container/list supplies doubly linked Element.Next/Prev and List.Front/Back, PushFront/PushBack and Remove, hence both-end insertion/removal. Zero-value List is usable; payloads are any. Remove requires nonnil Element. This is a linked deque mechanism, not a contiguous ring-buffer or generic payload container. | [D1](#source-d1) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | standard_library | container/heap supplies heap operations over caller-implemented heap.Interface and documents a priority-queue example using Less for priority. Pop removes the minimum under Less; reversing priority yields a max-priority queue. Push/Pop/Fix are documented O(log n), Init O(n); storage, tie order and allocation depend on the supplied implementation. | [D8](#source-d8) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | language | Array/slice/string index bounds are checked statically where required for constants and otherwise invalid indexing panics; slice-expression bounds have distinct length/capacity rules. A missing map key instead yields zero/found=false. This ordinary-language claim does not qualify unsafe pointer constructions as checked indexing. | [S1](../profiles/go.md#source-s1) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | language | range evaluates its source before iteration except specified constant-length cases. For maps, deleting an unreached entry suppresses it and newly added entries may or may not appear; there is no snapshot/order promise. Slice append can detach the returned descriptor while prior aliases remain valid. These rules are not borrow-checker exclusion of mutation or permission for unsynchronized concurrent access; custom iterators have separate contracts. | [S1](../profiles/go.md#source-s1) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | slices.Repeat (Go 1.23+) builds a new slice from repeated copies of an input slice, including a one-element seed. It does not rerun the seed expression per output element or deep-copy references. Length and capacity are len(input)*count; the seed argument is evaluated even for zero count, which yields nonnil empty output, and negative count or product overflow panics. No fixed-array repetition syntax is implied. | [D2](#source-d2), [S1](../profiles/go.md#source-s1) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | slices.Sort/SortFunc reorder the supplied slice, so aliases see mutations. The inspected API does not promise transactional rollback if a comparison panics or zero auxiliary allocation; callback allocation/side effects are additional concerns. | [D2](#source-d2) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | slices.Sorted(slices.Values(input)) collects into a new slice and sorts that result; empty input yields nil. For custom elements use SortedFunc with a comparator. Stored element values are copied, not their referenced data, and an effectful custom iterator/comparator can still mutate external state. | [D2](#source-d2) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | slices.SortStableFunc preserves the original relative order of elements comparing equal. This ordering guarantee is separate from deep copying, allocation and callback-failure rollback. | [D2](#source-d2) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | standard_library | slices.SortFunc and sort.Sort may reorder equal elements. sort.Sort documents O(n log n) Less/Swap calls and one Len call; that bound is not a measured runtime claim for expensive callbacks, nor an allocation bound transferred to slices.SortFunc. Auxiliary memory and panic rollback are not newly qualified. | [D2](#source-d2), [D14](#source-d14) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | constructible | The slices.SortFunc CaseInsensitive/MultiField examples compute strings.ToLower or selected fields inside the comparison callback. That documented construction supplies key-derived sorting but may recompute keys per comparison; it does not promise once-per-element extraction or key caching. | [D2](#source-d2) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | slices.SortFunc accepts a comparison returning negative/zero/positive and requires a strict weak ordering, with zero for incomparable elements. slices.Sort places NaNs before other floats; a custom comparator must supply its own consistent NaN policy. No diagnosed error or meaningful sorted result is promised for violated ordering laws. | [D2](#source-d2), [D14](#source-d14) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | slices.Index returns the first equal-element index and IndexFunc the first predicate-satisfying index; both return -1 when absent. Equality follows the element comparison, so NaN is not equal to itself; predicate effects are caller-controlled. | [D2](#source-d2), [S1](../profiles/go.md#source-s1) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | standard_library | slices.BinarySearch requires increasing input and returns the earliest matching index or insertion position plus found. BinarySearchFunc must agree with that ordering. sort.Search documents a binary-search first-true boundary over a monotone predicate; this supports logarithmic probing, not a total-time guarantee for arbitrary-cost comparisons. | [D2](#source-d2), [D14](#source-d14) |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | standard_library | sort.Search returns the first index in [0,n) satisfying a false-then-true predicate or n; the documented >= target construction gives the lower insertion bound and does not establish presence. Using a monotone > target predicate gives the upper bound (an application of that contract); slices.BinarySearch returns the earliest duplicate match. | [D2](#source-d2), [D14](#source-d14) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | third_party | samber/lo v1.53.0 FilterReject returns kept and rejected slices. The inspected slice.go implementation allocates each with input-length capacity, traverses in order and appends to the selected output, preserving relative order in each partition and not reordering the input itself. Predicate side effects/panics and referenced payload mutation are not isolated or rolled back. | [D11](#source-d11), [D12](#source-d12) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | third_party | wangjohn/quickselect revision 6fa78e8 mutates an indexed collection so its first k positions contain the k smallest items, not necessarily sorted; Reverse selects largest items. README states expected O(n), which is not a worst-case guarantee (the API prose abbreviates it to O(n)). Docs require 0<=k<len and return an error outside the domain. Failure mutation, equal-key survivors, NaN policy and source-level complexity audit remain unqualified. | [D16](#source-d16) |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | standard_library | slices.Compact removes adjacent equal runs in place, not globally separated duplicates; CompactFunc retains the first member under its equality callback. The returned shorter slice must be used and the discarded tail is zeroed. Global uniqueness needs an additional ordering/set strategy or a separate provider. | [D2](#source-d2) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | language | Strings are immutable byte sequences and may contain arbitrary bytes; []byte is mutable binary storage. A Go string is not a distinct validated Unicode-text type. | [S1](../profiles/go.md#source-s1), [D20](#source-d20) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | partial | String storage has no well-formed UTF-8 invariant. Literal source text and many APIs use UTF-8, but escaped arbitrary bytes and byte slicing can produce invalid sequences. | [S1](../profiles/go.md#source-s1), [D20](#source-d20) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | language | range over a string decodes UTF-8 scalar values with byte indices; an invalid encoding yields U+FFFD and advances one byte. The rune alias alone does not validate arbitrary int32 values. | [S1](../profiles/go.md#source-s1), [D20](#source-d20) |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | third_party | rivo/uniseg v0.4.7 supplies Unicode 15.0.0 UAX #29 grapheme iteration through NewGraphemes/Next/Str with byte positions; rune iteration alone is not segmentation. | [D31](#source-d31) |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | partial | Go-author golang.org/x/text/unicode/norm v0.42.0 supplies explicit NFC/NFD/NFKC/NFKD with Unicode 17.0.0 data, separately installed from std. Stream-safe processing may insert CGJ; normalization is not a string invariant. | [D32](#source-d32) |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | standard_library | text/template parses embedded actions and evaluates its expression/pipeline language into output via Execute. It is not arbitrary Go-expression interpolation; parse/execution can fail and execution may leave partial output. Template authors must be trusted. | [D23](#source-d23) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | standard_library | fmt provides verbs, width and precision at runtime; formatting mistakes can emit %! diagnostics. Formatter/Stringer callbacks can run user code. No named-locale formatting contract or static language format check is implied. | [D22](#source-d22) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | standard_library | regexp uses RE2-style syntax without backreferences/lookaround and documents linear-input-time matching. Indices are bytes; invalid UTF-8 bytes become RuneError. Compile returns errors; MustCompile panics. RuneReader may read beyond the match, and output/compilation costs remain separate. | [D25](#source-d25) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | standard_library | encoding/binary combines explicit ByteOrder with fixed-size field encoding, not raw struct memory. Encode/Decode report insufficient buffers; direct ByteOrder integer reads can panic if short. Varints use separate length/overflow conventions. | [D26](#source-d26) |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | language | String slicing uses byte indices with bounds checks, not UTF-8/grapheme boundaries; an in-bounds slice can be invalid UTF-8. Constant invalid indices are rejected; invalid runtime bounds panic. | [S1](../profiles/go.md#source-s1), [D20](#source-d20) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | strings.Index returns a byte index or -1 for a literal substring. Comparison uses supplied bytes without implicit normalization or locale equivalence. | [D21](#source-d21) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | standard_library | strings.Split preserves empty fields; empty separators split after UTF-8 sequences, with empty string plus empty separator yielding no elements. Fields discards whitespace runs. Join returns combined text; no universal allocation count or independent backing-copy guarantee is assumed. | [D21](#source-d21) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | standard_library | strconv exposes radix and bit size: ParseInt syntax errors return zero, range errors return an endpoint plus error. ParseFloat rounds to the selected IEEE size and accepts NaN/Inf. FormatFloat precision -1 supports value round trips, not spelling/NaN payloads; conversion is locale-independent. | [D24](#source-d24) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | partial | Go-author x/text/collate v0.42.0 accepts language tags and options, using documented CLDR 23/Unicode 6.2.0 data. It is separately distributed; do not substitute norm's Unicode version. Buffer-backed collation keys require care across buffer reuse. | [D33](#source-d33) |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | partial | Go-author x/text/encoding v0.42.0 supplies named encodings. Decoders replace malformed bytes with U+FFFD; encoders error on unsupported runes. UTF8Validator and replacement/HTML-escape wrappers select stricter or lossy policies. This module is not bundled std. | [D34](#source-d34) |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | standard_library | encoding/base64 offers standard/URL alphabets and padded/raw variants. Malformed input can return partial bytes plus CorruptInputError. Strict checks unused padding bits but still ignores CR/LF, so canonical whole-input validation needs additional policy. | [D27](#source-d27) |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | int8/int16/int32/int64 are two's-complement; int is 32 or 64 bits. Signed overflow is defined and does not panic. | [S1](../profiles/go.md#source-s1) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | language | uint8/16/32/64, uint (32 or 64 bits) and uintptr provide arithmetic/bitwise operations. uintptr is pointer-holding sized, not an ownership or GC reference. | [S1](../profiles/go.md#source-s1) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | standard_library | math/bits Add64/Sub64/Mul64 expose carry, borrow or high words to detect unsigned overflow. Inputs such as carry must meet the documented 0/1 precondition. This is not a checked signed-operator mode. | [D28](#source-d28) |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | language | Unsigned +,-,* and left shifts are modular at the type width; signed overflow is legally defined rather than trapped. Division by zero still panics, while signed MIN/-1 yields MIN. | [S1](../profiles/go.md#source-s1) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | third_party | tphakala/simd/i8 v1.9.0 AddSaturate/AddScalarSaturate clamp to [-128,127]. Operations cover minimum slice length; exact aliasing is allowed but shifted overlap is forbidden. Pure-Go fallback is documented; other widths and measured costs are not qualified. | [D39](#source-d39) |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | standard_library | math/big.Int supplies arbitrary-precision signed integers with receiver-oriented operations, limited by memory/time. Arbitrary-precision language constants are a separate compile-time mechanism, not a runtime fixed-integer overflow remedy. | [D29](#source-d29), [S1](../profiles/go.md#source-s1) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | float32/64 are IEEE binary32/64 with exceptional values; the spec leaves floating/complex division-by-zero panic behavior implementation-specific. Fused arithmetic may alter intermediate rounding unless an explicit conversion forces it; no portable NaN-payload identity is inferred. | [S1](../profiles/go.md#source-s1) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | third_party | shopspring/decimal v1.4.0 uses arbitrary-precision coefficients and an int32 decimal exponent. NewFromString avoids prior binary-float loss; inexact division defaults to DivisionPrecision 16, and RoundBank supplies ties-even rounding. Resource growth and global precision policy remain explicit concerns. | [D35](#source-d35) |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | standard_library | math/big.Rat preserves exact rational values with arbitrary-precision components, subject to resources; reduction need not preserve the original numerator/denominator pair. SetFrac panics for zero denominator; receiver mutation must be accounted for. | [D29](#source-d29) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | language | complex64/128 pair float32/64 real and imaginary components, with arithmetic and complex/real/imag builtins. Component rounding and the specification's division-by-zero latitude still apply. | [S1](../profiles/go.md#source-s1) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | partial | Go 1.27's simd is experimental under GOEXPERIMENT=simd: portable vector widths are unspecified and unsupported hardware is emulated. archsimd is separately target-specific. Neither stable API compatibility nor measured acceleration follows. | [D38](#source-d38) |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | language | Negative constant counts are rejected and negative runtime counts panic; there is no upper count limit. Signed right shift is arithmetic, unsigned right shift logical; left shift discards high bits at the operand's width. | [S1](../profiles/go.md#source-s1) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | standard_library | math supplies roots, powers, logs and trigonometry with per-function NaN/infinity/domain cases. Results are not guaranteed bit-identical across architectures; IEEE representation alone establishes no universal transcendental error bound. | [D30](#source-d30) |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | third_party | Gonum stat v0.17.0 supplies weighted mean and sample/population variance using sum(weights)-1 versus sum(weights). Inspected variance code uses corrected two-pass accumulation; empty 0/0 yields NaN. Length mismatches panic. No universal forward-error bound or benchmark is established. | [D36](#source-d36), [D37](#source-d37) |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Go function values can be stored, supplied to typed parameters and returned. Their function types describe inputs/results; calling a nil function value panics. | [S1](../profiles/go.md#source-s1) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Function literals define anonymous functions and can be assigned or invoked directly. They cannot declare their own type parameters. | [S1](../profiles/go.md#source-s1) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Function literals share referenced surrounding variables, rather than snapshotting each variable's value. The variables remain accessible to both environments. | [S1](../profiles/go.md#source-s1) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | A closure can update shared captured variables. Concurrent unsynchronized reads/writes still race; closure capture is not an exclusive borrow or automatic locking mechanism. | [S1](../profiles/go.md#source-s1), [S2](../profiles/go.md#source-s2) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | Captured variables survive as long as accessible to the closure or surrounding code. Escape therefore preserves the shared environment, without a specification promise that every closure allocates a heap object. | [S1](../profiles/go.md#source-s1) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Function-typed parameters and results express checked higher-order APIs; iter.Seq and Pull are concrete examples returning and consuming typed functions. A function value need not be a closure. | [S1](../profiles/go.md#source-s1), [D40](#source-d40) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | language | A method value x.M evaluates and saves its receiver now, producing a function of the remaining method arguments; T.M is the contrasting explicit-receiver function. This is concrete receiver binding, not syntax for arbitrary argument holes; pointer receivers retain their pointed-to state. | [S1](../profiles/go.md#source-s1) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | The inspected function-type/call rules do not consume a function value. sync.OnceFunc/OnceValue suppress repeated execution at runtime but their returned function may be called repeatedly or concurrently. These routes do not establish a callable type rejecting a second invocation; a qualified affine-type/provider witness remains unresolved, not proven absent. | [S1](../profiles/go.md#source-s1), [D42](#source-d42) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | partial | iter.Pull provides a delimited suspended iterator resumption: the inspected implementation switches to a coroutine at yield and back on next/stop. This advances one iterator state, not an exported arbitrary-stack or multi-shot continuation API. Simultaneous next/stop calls are invalid; completion is permanent and iterator panics propagate to the caller. | [D40](#source-d40), [D41](#source-d41) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | standard_library | iter.Seq/Seq2 are reusable push-iterator types; Pull adapts them to next() (value, ok) plus stop(). After exhaustion or stop, next returns zero and false permanently. Whether a Seq can restart is provider-specific: single-use sources must document that restriction. | [D40](#source-d40) |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | standard_library | Pull converts a yielding Seq into suspended next-step execution; its implementation preserves the running sequence across coroutine switches. The Seq must respect yield's false result and return. This is a generator mechanism through functions/library support, not a standalone yield keyword. | [D40](#source-d40), [D41](#source-d41) |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | standard_library | An iter.Seq runs traversal when invoked by its consumer; the documented maps.Keys construction yields incrementally rather than collecting keys first. Pull permits demand one value at a time. This is not memoization and does not guarantee a repeatable ordering for map sources. | [D40](#source-d40) |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | unknown | The inspected Go range/Filter/Collect construction and lo.FilterMap provide iteration, selection and result construction as loops/callback APIs, not a demonstrated comprehension form. The alternative Go+/XGo route is a separate source language. A qualifying Go comprehension provider remains unverified; no ecosystem-wide absence is inferred. | [S1](../profiles/go.md#source-s1), [D43](#source-d43), [D12](#source-d12), [D46](#source-d46) |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | constructible | The official pipeline gen/sq construction produces channel values from goroutines; a consumer's receive/range can suspend its goroutine waiting for the next element, and channel closure ends traversal after buffered values drain. This is channel-based asynchronous traversal, not an awaitable iterator interface; cancellation needs the documented done/select protocol. | [S1](../profiles/go.md#source-s1), [S4](../profiles/go.md#source-s4) |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | partial | Seq consumers signal early exit by yield returning false, allowing a conforming producer to return and run its defers. Pull users must call stop when abandoning before exhaustion, conventionally defer stop(); panics can propagate through stop. Breaking a channel range alone does not cancel producers: the inspected pipeline explicitly closes done to avoid blocked goroutine/resource leaks. | [D40](#source-d40), [S4](../profiles/go.md#source-s4) |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | partial | The Go blog's Seq Filter forwards items without an intermediate slice, and lo v1.53.0 FilterMap combines selection/transformation in one loop and one result buffer. These are inspected manual/library fused constructions, not a compiler promise to rewrite arbitrary eager Map/Filter chains or eliminate all closure/goroutine allocations. | [D43](#source-d43), [D12](#source-d12) |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | third_party | samber/lo v1.53.0 Map eagerly visits a slice in increasing index order and calls transform(item,index), filling a newly made result slice of input length. It is not lazy, and callback side effects/panics are not rolled back; MapErr separately stops and returns the first error. | [D12](#source-d12) |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | third_party | samber/lo v1.53.0 Filter eagerly tests slice elements in increasing index order and appends accepted elements to an output slice preallocated to input capacity. The Go blog separately shows a lazy Seq Filter that tests in source order and forwards yield's early-stop signal. | [D12](#source-d12), [D43](#source-d43) |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | third_party | samber/lo v1.53.0 Reduce visits a slice left-to-right with an explicit initial accumulator and returns it unchanged on empty input. ReduceRight visits right-to-left. These sequential loops do not reassociate callbacks in parallel; ReduceErr stops on error and returns its documented zero/error pair. | [D12](#source-d12) |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | absent | Current ordinary Go calls match argument positions, not parameter names; historical named-argument proposal #12296 is not an adopted call form. A keyed options struct names fields inside one argument, not individual function parameters. | [S1](../profiles/go.md#source-s1), [D45](#source-d45) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | absent | Ordinary Go calls do not supply declaration defaults: the official design account explicitly rejects default arguments, consistent with the current positional call rules. A missing variadic tail supplies nil, not a declaration-selected default; wrapper/options APIs are distinct constructions. | [S1](../profiles/go.md#source-s1), [D44](#source-d44) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | language | A final ...T parameter accepts zero or more values assignable to T and is received as []T; no values means nil, otherwise ordinary variadic arguments form a new backing array. ...any admits heterogeneous interface values, not unchecked C varargs. | [S1](../profiles/go.md#source-s1) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | language | A final []T argument followed by ... supplies a ...T tail unchanged, sharing its backing array rather than making a new slice. Separately f(g()) may pass all of g's results when it is the sole argument expression and matches f's parameters; arbitrary arrays/tuples are not general positional spread syntax. | [S1](../profiles/go.md#source-s1) |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | absent | Ordinary Go parameters use positional call matching; parameter names do not require a name at the call site, and the unadopted named-argument proposal supplies no keyword-only category. Options structs can require a typed argument but do not turn its fields into keyword-only parameters. | [S1](../profiles/go.md#source-s1), [D45](#source-d45) |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | language | Functions may declare and return several separately typed results, assigned to several destinations or used by the special sole-call argument rule. This is a multiple-result call convention, not a first-class tuple value; named results are function-local result variables. | [S1](../profiles/go.md#source-s1) |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | partial | Go uses defined struct types with separately declared receiver methods rather than a class construct. Effective Go's File/Job examples combine state, constructors and behavior; embedding supports reuse but the FAQ expressly distinguishes it from class/type inheritance. | [S1](../profiles/go.md#source-s1), [D4](#source-d4), [D47](#source-d47) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | Zero values and composite literals initialize fields; ordinary functions implement additional validation. Effective Go's NewFile rejects an invalid descriptor with nil before constructing a File. These are conventions and explicit results, not mandatory constructors or automatic rollback of external resources on construction failure. | [S1](../profiles/go.md#source-s1), [D4](#source-d4) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | Uppercase identifiers export fields/methods; unexported fields remain package-private, not individually class-private. Public structs can hide representation fields from other packages, while code in the defining package can still access them. | [S1](../profiles/go.md#source-s1), [D4](#source-d4) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | constructible | Effective Go explicitly returns an interface from constructors while keeping the implementation type unexported, illustrated by hash implementations behind hash.Hash32. Clients call the interface operations without constructing its hidden struct; an interface hides representation without guaranteeing deep immutability. | [D4](#source-d4) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | language | Arrays and structs are self-contained values and assignment copies their contents. Pointer, slice, map, channel and function values can contain references to shared data; copying a struct containing such fields does not deep-copy their referents. Interface copying depends on the stored dynamic value. | [S1](../profiles/go.md#source-s1) |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | language | Pointer equality compares whether pointers designate the same variable or both are nil, distinct from fieldwise equality of comparable structs. Pointers to distinct zero-size variables may compare equal. Interface equality can panic when the dynamic value is not comparable, so it is not an unrestricted identity test. | [S1](../profiles/go.md#source-s1) |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | language | Struct fields contain or embed other components. Effective Go's ReadWriter embeds a Reader and Writer and promotes their methods, while a named field supports explicit forwarding. Embedded pointers remain pointers and must be initialized before operations that dereference them. | [S1](../profiles/go.md#source-s1), [D4](#source-d4) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Method declarations have an explicit receiver; T and *T method sets differ. A receiver's base type must be defined in the same package and cannot be a pointer or interface type. Method calls through interfaces use the dynamic implementation, subject to method-set compatibility. Since Go 1.27 a method may also declare its own type parameters (generic method); interface methods may not. | [S1](../profiles/go.md#source-s1), [D38](#source-d38) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | absent | Effective Go explicitly uses ordinary Owner()/SetOwner() methods rather than automatic getters/setters. Specification selectors resolve fields or methods; a field read/write does not invoke a user getter/setter hook. Embedding can promote names but does not create computed properties. | [D4](#source-d4), [S1](../profiles/go.md#source-s1) |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | language | Methods are declared separately from the original type declaration, including in another file of its defining package. The receiver-base-type rule forbids adding methods to a foreign package's type; a new local defined/wrapper type is a different type, not an external mutation of the original method set. | [S1](../profiles/go.md#source-s1) |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | absent | The FAQ explicitly rejects user-defined operator overloading. Defined numeric/container types use the specification's built-in operator rules where applicable; naming a method Add does not change + dispatch. This is a core-language boundary, not a claim about alternate Go-derived languages. | [D47](#source-d47), [S1](../profiles/go.md#source-s1) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | absent | Go does not select same-named methods/functions by alternative call signatures; the FAQ's interface rationale and unique method-name rules require an unambiguous name. Generic instantiation shares one declaration and constraints, rather than selecting among user overload bodies. | [D47](#source-d47), [S1](../profiles/go.md#source-s1) |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | The inspected language routes provide receiver/interface dispatch and type assertions, not a documented multiple-runtime-argument dispatch protocol. Targeted provider searches found unrelated routers and a Clojure interpreter, not a qualified ordinary-Go mechanism. B3 must not assume multimethod support until a concrete provider's pair selection and ambiguity behavior are inspected. | [S1](../profiles/go.md#source-s1), [D47](#source-d47) |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | absent | The specification restricts index expressions to its built-in array, array-pointer, slice, string and map cases (and their permitted type-parameter sets); otherwise indexing is illegal. Defined container types retain those underlying operations, but cannot install custom read/write index callbacks. Bounds and nil-map writes keep their built-in panic rules. | [S1](../profiles/go.md#source-s1) |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Interfaces declare required method signatures separately from implementation types. A type's method set determines satisfaction; general interfaces can additionally specify type sets for constraints, but non-basic interfaces are not usable as ordinary runtime value types. Interface methods cannot declare type parameters (Go 1.27), so a generic concrete method never satisfies an interface method. | [S1](../profiles/go.md#source-s1), [D38](#source-d38), [D99](#source-d99) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | language | Matching method sets satisfy interfaces implicitly, without an implements declaration. Pointer/value receiver differences matter, and unexported method identifiers from different packages are distinct. Merely matching visible spelling without the required signature/package identity is insufficient. | [S1](../profiles/go.md#source-s1), [D4](#source-d4) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | partial | Interface declarations supply signatures/type elements, not executable default bodies. Effective Go's concrete embedding and forwarding constructions reuse implementation behind a type that satisfies an interface; the interface itself still has no default implementation and embedded-pointer initialization remains the caller's responsibility. | [S1](../profiles/go.md#source-s1), [D4](#source-d4) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | language | A preexisting type already satisfies a preexisting interface whenever its method set matches; no registration or orphan impl is needed. Missing methods cannot be added to a foreign receiver type, so an adapter/locally defined wrapper may be required and is a distinct type. | [S1](../profiles/go.md#source-s1), [D47](#source-d47), [D4](#source-d4) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | partial | Interface constraints provide checked method/type-set evidence for generic operations; the generics tutorial's SumIntsOrFloats selects permitted numeric instantiations. This covers constrained generic behavior, not user-declared overlapping instance dictionaries, an exposed dictionary ABI or law checking. Runtime interface dispatch is a separate mechanism. | [S1](../profiles/go.md#source-s1), [D51](#source-d51) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | language | Method names in a method set are unique; embedded interface duplicates must have identical signatures. Struct selectors choose the shallowest unique member and reject ambiguity. Implicit interface satisfaction needs no global impl registry; separate types may implement the same interface without a winner-selection conflict. | [S1](../profiles/go.md#source-s1), [D4](#source-d4) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | tooling | Gobra's tutorial checks behavioral subtyping using interface pre/postconditions and abstract predicates. Its counter/stream example supplies implementation proofs; required interface preconditions must entail implementation requirements, and implementation results must establish interface guarantees. This is a prototype annotated-Go verifier, not Go compiler law checking or verified coverage of all Go 1.27. | [D7](#source-d7) |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | A value of a basic interface holds a dynamic type/value, and calling its required method selects that type's implementation. Method-set checking precedes assignment; calling through a nil interface panics, and a typed nil pointer inside a non-nil interface retains the pointer receiver's behavior. | [S1](../profiles/go.md#source-s1) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | language | A basic interface can hold different concrete implementors behind one usable method surface; Effective Go's interface-return constructors hide implementation choices. Dynamic type information remains available for assertions, so this is concrete-type hiding rather than erasure of all runtime type identity. | [S1](../profiles/go.md#source-s1), [D4](#source-d4) |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | standard_library | The go1.27.1 plugin package loads separately built -buildmode=plugin code with Open, initializes newly introduced packages and exposes symbols with Lookup. Only Linux, FreeBSD and macOS are supported; plugins cannot be closed, repeated paths are cached, and package initialization/loaded code runs with process authority. | [D48](#source-d48) |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | partial | The standard plugin package requires matching toolchain, build settings and common dependencies; mismatches can crash, so it is not a stable cross-version native ABI. HashiCorp go-plugin instead supplies a version-checked subprocess RPC/gRPC protocol with typed adapters: a concrete versioned plugin boundary, but a wire protocol rather than an in-process binary-layout guarantee. | [D48](#source-d48), [D49](#source-d49) |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | language | Type assertions test a dynamic interface value against a concrete type or another implemented interface. The two-result form returns a zero value and false on failure; the single-result form panics. This is checked runtime conversion, not unchecked pointer reinterpretation. | [S1](../profiles/go.md#source-s1) |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | partial | edwingeng/hotswap documents load/init/free hooks and explicit live-data conversion across reloads. Plugins/types from successive builds remain distinct and old plugin code cannot be unloaded; long-running plugin goroutines are discouraged. This provider does not establish automatic migration of existing stack frames or arbitrary live values, and requires its platform/build constraints. | [D50](#source-d50), [D48](#source-d48) |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | partial | The FAQ says Go has no type inheritance. Embedding one concrete component promotes its methods as a documented reuse alternative, but the embedded receiver remains the inner component, not a base-class subobject dynamically rebound to an outer subclass. | [D47](#source-d47), [D4](#source-d4) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | partial | ReadWriter embeds Reader and Writer to reuse implementations without base-class inheritance. Selectors prefer a shallower member and reject equal-depth ambiguous names when selected; explicit field paths/forwarding resolve the choice. There is no class linearization or shared virtual-base storage rule. | [D4](#source-d4), [S1](../profiles/go.md#source-s1) |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | partial | Effective Go's Job.Printf shadows the promoted Logger.Printf and explicitly forwards to job.Logger.Printf. This is replacement at the outer selector surface, not virtual overriding inside the embedded receiver; satisfying an interface still requires the exact relevant method signatures. | [D4](#source-d4), [S1](../profiles/go.md#source-s1) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | partial | Concrete embedding composes reusable method sets: Job embeds Logger and ReadWriter combines two components. This is mixin-like promotion, not copy-in source inheritance; embedded storage is explicit and same-depth name conflicts may require qualification or forwarding. | [D4](#source-d4), [S1](../profiles/go.md#source-s1) |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | constructible | Effective Go shows ReadWriter.Read forwarding to its reader and Job.Printf forwarding to the embedded logger; HandlerFunc similarly adapts a function to ServeHTTP. These are inspected checked forwarding constructions, not a promise of automatic forwarding of every interface operation. | [D4](#source-d4) |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | partial | A non-basic constraint interface can restrict generic admission to an exact finite union of named types, whereas ~T intentionally admits an underlying-type family. Such constraints cannot themselves be ordinary interface values; this is a bounded type-set alternative, not a sealed runtime class hierarchy or exhaustive dynamic type-switch guarantee. | [S1](../profiles/go.md#source-s1), [D51](#source-d51) |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Defined types and aliases can declare interface-constrained type parameters. Generic types must be instantiated, with all type arguments explicit; constraints are substituted and checked before the resulting non-generic type is usable. | [S1](../profiles/go.md#source-s1) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Functions declare type parameters and are instantiated before calling or using them as values. Go 1.27 adds generic methods: a concrete method may declare its own type parameters and must likewise be instantiated; interface methods may not declare type parameters and cannot be implemented by generic methods. Rechecked 2026-10-12 against the go1.27 Method declarations section and release notes. | [S1](../profiles/go.md#source-s1), [D38](#source-d38), [D99](#source-d99) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | Generic function/method type arguments can be inferred in calls, typed assignments, argument and result contexts through specified type equations. Failed unification or unresolved cyclic arguments makes inference fail; generic type arguments remain explicit. Inference instantiates an existing contract rather than weakening it. Go 1.27 generalizes function type inference to every context where a generic function is assigned or converted to a matching function type. | [S1](../profiles/go.md#source-s1), [D38](#source-d38) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | absent | Core function declarations have explicit parameter/result signatures and declared type parameters; the specification's inference solves omitted arguments of existing generic declarations. It does not synthesize globally generalized principal function signatures; an uncontextualized x:=sum generic function reference is explicitly illegal. | [S1](../profiles/go.md#source-s1) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Interface constraints specify permissible type sets and available operations; they may express method requirements, ~underlying-type terms and relationships such as S~[]E. Instantiation fails when arguments do not satisfy the substituted constraints. Since Go 1.26 a generic type may refer to itself in its own type parameter list, so constraints such as Adder[A Adder[A]] are valid. The predeclared comparable constraint denotes the strictly comparable non-interface types; interface types satisfy but do not implement it (Go 1.20 exception), so == on such type arguments can still panic at run time. | [S1](../profiles/go.md#source-s1), [D98](#source-d98) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | absent | The accepted generics design explicitly omits non-type constant parameters, and current Go 1.27 TypeParameters still declares type placeholders constrained by interfaces. A constant array length in a concrete type is not a generic value parameter; no ecosystem-wide prohibition is inferred. | [D52](#source-d52), [S1](../profiles/go.md#source-s1) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | language | Instantiated defined types are identical only when their generic definition and all type arguments are identical; function parameter/result types likewise require identity. Interface satisfaction provides its own assignability relation, not declaration-site covariance allowing arbitrary Container<Subtype> substitution. | [S1](../profiles/go.md#source-s1), [D52](#source-d52) |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | partial | The language specifies type substitution and constraint checking, not a separate machine-code body for every argument. The inspected Go 1.18 implementation uses gcshape-shared stencils and dictionaries, while the original design omits user specialization. That historical backend account is not a Go 1.27 optimization, speed or binary-layout guarantee. | [S1](../profiles/go.md#source-s1), [D52](#source-d52), [D53](#source-d53) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | language | Each defined type creates a distinct named type even with the same underlying structure; aliases instead denote the aliased type. The specification explicitly distinguishes separate B0/B1 declarations and instantiated defined types from identical-looking type literals. | [S1](../profiles/go.md#source-s1) |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | language | Unnamed type literals have structural identity under exact component rules, and interfaces are satisfied by matching method sets. Struct field names, types, tags and embedding status matter; unexported names from different packages differ. Identical underlying representation alone does not identify two named types. | [S1](../profiles/go.md#source-s1) |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | partial | General interface type sets can union alternatives such as int\|string without defining an enum tag. Non-basic interfaces containing such type terms are usable as constraints, not ordinary value types; they do not supply a runtime tagged-union value or exhaustiveness guarantee. | [S1](../profiles/go.md#source-s1) |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | language | An interface's type set intersects its method requirements and embedded type elements; combining requirements restricts the permitted implementors. Non-basic combinations remain constraint-only, and an empty intersection admits no type arguments. | [S1](../profiles/go.md#source-s1) |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | partial | Pointers, functions, interfaces, slices, channels and maps have nil zero values, while other value types are not nullable. Nil checks and type-switch nil cases are explicit runtime controls; a typed nil pointer in an interface is not a nil interface, and this is not a static non-null-reference type system. | [S1](../profiles/go.md#source-s1) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | language | A type-switch declaration gives its clause-local variable the listed type when exactly one type is in that case; multi-type/default cases retain the interface type. Comma-ok type assertions provide an explicitly checked narrower value. These rules apply to interface values, not arbitrary type parameters. | [S1](../profiles/go.md#source-s1) |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | partial | any/basic interfaces hold dynamic concrete values within otherwise static Go; assertions perform runtime checks, returning false in the comma-ok form or panicking in the single-result form. This is a bounded dynamic-value interface, not erased checks or unrestricted untyped member operations. | [S1](../profiles/go.md#source-s1) |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | unknown | The structural type-identity/interface routes and Gobra's predicate/type declarations were inspected, but no concrete open-row construction preserving a statically typed remainder was qualified. Interfaces forget unlisted operations rather than expose a row remainder. Reopen for a pinned field/variant-row provider before B3 depends on it. | [S1](../profiles/go.md#source-s1), [D7](#source-d7) |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | unknown | Current interfaces/type sets and generic aliases were checked, along with the design's discussion of missing relations between floating and complex types. An extra explicit type parameter is not an implementation-selected type member; no inspected provider supplied that exact mechanism. | [S1](../profiles/go.md#source-s1), [D52](#source-d52) |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | unknown | Generic declarations/type switches and Gobra's interface proof/typeOf example were inspected. Runtime assertions and predicate proofs do not establish constructor-result refinement of datatype parameters. Reopen on a typed constructor/eliminator example with rejected impossible branches, not merely a generic interface name. | [S1](../profiles/go.md#source-s1), [D7](#source-d7) |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | absent | The core design explicitly excludes using a generic type except by instantiating it; Go 1.27 still requires generic types to be instantiated before use. Type parameters range over types, not uninstantiated constructors. This scoped core absence does not rule out generator or wrapper encodings not qualified here. | [D52](#source-d52), [S1](../profiles/go.md#source-s1) |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | absent | A generic function or method must be instantiated before it is used as a value, and instantiation yields a non-generic function/method. Passing a generic name with inferred arguments therefore does not pass a rank-polymorphic function value. This is the core specification's boundary, not an ecosystem encoding survey. | [S1](../profiles/go.md#source-s1) |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | unknown | Type-parameter/constant-array rules and Gobra value-dependent pre/postconditions were examined. The latter check predicates over ordinary values but do not establish a type depending on an ordinary program value. No dependent-type provider was qualified; B3/B6 needs a concrete indexed constructor/eliminator witness. | [S1](../profiles/go.md#source-s1), [D7](#source-d7) |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | partial | Gobra's annotated-Go sum example checks requires 0<=n and a result predicate, with call obligations and loop invariants. This is a concrete value-refinement contract at function boundaries, not native Go refinement-type syntax or arbitrary predicate-carrying type aliases. Trusted/bodyless specifications are assumed. | [D7](#source-d7) |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | partial | Generic aliases perform constrained type substitution: the current specification's set[P comparable]=map[P]bool maps an argument type to a composite type. This limited type-level construction is not arbitrary conditional/recursive type computation; directly aliasing its own type parameter is explicitly illegal. | [S1](../profiles/go.md#source-s1) |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | Ordinary value/reference rules, Gobra's nonduplicable permissions and the Scribble-Go framework route were checked without an inspected exactly-once static-use contract. Permission protocols or generated API names alone do not prove that dropping or duplicating a handle is rejected. Reopen with concrete accepted/rejected clients. | [S1](../profiles/go.md#source-s1), [D7](#source-d7), [D55](#source-d55) |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | tooling | Gobra supports annotated ghost reasoning, assert/fold/unfold steps and interface implementation proofs, translated to Viper and an SMT-based verifier. Bodyless or trusted functions assume their specifications. These are checked proof annotations in a separate Go subset/toolchain, not proof objects checked by the Go compiler or an audited minimal kernel. | [D7](#source-d7) |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | tooling | Gobra defaults to partial correctness; decreases supplies well-founded measures for total correctness of loops/recursion. Pure and ghost functions require termination, while impure totality is optional. Trusted or bodyless declarations remain assumptions and no ordinary Go-wide termination guarantee follows. | [D7](#source-d7) |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | Scribble-Go's primary repository identifies generated protocol APIs and examples, while Gobra documents channel permission transfer. The inspected material did not qualify how legal protocol-state sequences and reused endpoints are enforced in current Go. No support or absence is inferred from the framework name; inspect a pinned generated API/runtime contract next. | [D55](#source-d55), [D7](#source-d7) |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | Source files belong to named packages and import packages by import paths; exported declarations become available through the importing package name. Go modules are separate dependency/version tooling units, not a replacement for package-level source organization. | [S1](../profiles/go.md#source-s1) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Uppercase initial letters export eligible package/field/method names; unexported identifiers remain package-scoped. An import makes only exported identifiers available to another package. This is naming visibility, not a capability or runtime confidentiality boundary. | [S1](../profiles/go.md#source-s1) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | Qualified identifiers select exported names from imported packages; import aliases resolve local package-name collisions. Dot imports instead introduce names into the file block and must obey uniqueness rules, so qualification is not automatic conflict resolution. | [S1](../profiles/go.md#source-s1) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | tooling | go1.27.1 cmd/compile compiles all specified files of one package to an object/archive with exported type information. A client needs compiled output rather than reading dependency sources; this is package-level compilation, not a compiler-version-independent export format or one independent unit per source file. | [D54](#source-d54) |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | Core package/import rules and Gobra imported-package headers were inspected; neither provided a module constructor accepting module/interface implementations and producing a checked module. Ordinary generic functions or injected object interfaces are not promoted to module functors without a concrete construction. | [S1](../profiles/go.md#source-s1), [D7](#source-d7) |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | absent | The specification forbids direct or indirect package self-imports. Within a package, unresolved variable-initialization dependency cycles also invalidate the program; permitted initialization follows the documented dependency/order rules. This does not prohibit mutually recursive functions inside one package. | [S1](../profiles/go.md#source-s1) |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | tooling | Gobra explicitly uses matching .gobra files as headers for imported packages and allows bodyless function declarations with specifications. Those declarations can separate an assumed interface from its implementation; this is verifier tooling, not a native Go .mli mechanism or proof that a missing implementation satisfies the header. | [D7](#source-d7) |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | partial | Gobra's permission logic disallows duplicating full access permission and checks its transfer at calls. This is a concrete nonduplicable ownership capability in verified programs, not affine Go value bindings: ordinary Go references remain copyable and unverified code is outside the proof. | [D7](#source-d7), [S1](../profiles/go.md#source-s1) |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | partial | Gobra call contracts transfer access permissions to the callee; the caller cannot use those permissions until explicitly returned by postconditions. This invalidates verified access, not the underlying Go binding: copying a reference is still permitted by the language and unchecked aliases bypass the proof. | [D7](#source-d7), [S1](../profiles/go.md#source-s1) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | tooling | Gobra demonstrates fractional permissions for temporary read access: any positive fraction allows reading, while writing needs the full permission. Preconditions transfer fractions and postconditions must return them. This constrains verified shared access without changing ordinary Go reference representation or enforcing contracts on unchecked code. | [D7](#source-d7) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | tooling | Gobra's documented pair.incr contract requires full permissions to the mutated fields, excluding simultaneous conflicting accesses in verified code; ensures explicitly returns permissions. This is proof-level exclusive access under the tool's assumptions, not a Go borrow type or protection against unverified aliases. | [D7](#source-d7) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | tooling | The documented Go implementation uses escape analysis to place escaping storage on the heap and tracing to retain reachable allocations. This prevents ordinary managed references dangling through function return, rather than proving lexical borrow lifetimes. unsafe uintptr and experimental arena Free require separate discipline and can defeat that safety. | [S3](../profiles/go.md#source-s3), [D58](#source-d58), [D62](#source-d62), [D57](#source-d57) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | partial | The opt-in goexperiment.arenas package allocates groups and frees them together through Arena.Free. Its comments forbid subsequent use but explicitly do not guarantee detecting every use-after-free; arena references can outlive the discipline. Arena reachability and nonconcurrent use also matter. This is experimental, not ordinary checked region typing. | [D57](#source-d57) |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | language | Assignment and argument passing copy values. Arrays/structs contain their own data, while pointers, slices, maps, channels and functions may share underlying data. Thus copying a slice does not copy its backing array; no ownership transfer or deep-copy guarantee follows from assignment. | [S1](../profiles/go.md#source-s1) |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | language | Parameters are assigned argument values into fresh parameter storage. Passing a pointer allows direct mutation of the caller's object, as in Gobra's ordinary Go pair.incr body; changing the pointer parameter itself does not copy back a new pointer to the caller. No implicit copyback convention is involved. | [S1](../profiles/go.md#source-s1), [D7](#source-d7) |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | partial | Gobra qualifies field access through permissions: full permission permits writing and nonzero fractions permit reading. This excludes conflicting verified accesses rather than prohibiting the existence of alias values. The restriction belongs to the verification tool and its supported/modelled code, not ordinary Go types. | [D7](#source-d7), [S1](../profiles/go.md#source-s1) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | partial | defer supplies deterministic function-exit actions, including panic unwinding, but does not attach destruction to every object's last use. Runtime finalizers are an alternative object-reachability callback with nondeterministic timing and resurrection caveats. Neither mechanism qualifies as universal object-lifetime destruction. | [S1](../profiles/go.md#source-s1), [D59](#source-d59) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | language | defer evaluates its callable and arguments when registered, then invokes deferred calls in reverse order when that function returns or unwinds from panic. It is function-scoped, not arbitrary-block scoped; a nil callable panics when invoked and returned results are discarded. | [S1](../profiles/go.md#source-s1) |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | language | Registering a deferred call schedules cleanup for ordinary return and panic unwinding of that function. Registration must have executed, and recover has same-goroutine/direct-deferred-call restrictions. This is function-exit cleanup, not an object-lifetime callback or guarantee against every form of process termination. | [S1](../profiles/go.md#source-s1) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | constructible | The specification's lock/defer-unlock example concretely pairs acquisition with function-exit release. Acquisition must succeed before registering the corresponding release, and deferred error results otherwise disappear. The pairing is an explicit program pattern, not a linear resource type preventing aliases or forgotten registration. | [S1](../profiles/go.md#source-s1) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | language | Deferred return values are discarded unless cleanup explicitly records them. A panic invokes stack defers in the same goroutine; direct deferred recover may stop that panic if the recovering function finishes normally without a new panic. Unrecovered panic terminates the program; automatic aggregation of cleanup errors is not supplied by defer. | [S1](../profiles/go.md#source-s1) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | partial | context.AfterFunc starts a callback in its own goroutine on cancellation; the documented Connection example explicitly joins it through a channel when stop cannot prevent it. Cleanup may block/suspend there, but neither CancelFunc nor stop waits automatically. This is a concrete callback-and-join protocol, not an automatic asynchronous destructor. | [D56](#source-d56) |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | partial | Context cancellation requests cooperative work abandonment; it does not force return or wait for deferred cleanup. AfterFunc callbacks require explicit completion coordination. WithoutCancel masks the parent signal by providing no Done/deadline/error, but does not guarantee the detached cleanup finishes or survives process failure. | [D56](#source-d56), [S1](../profiles/go.md#source-s1) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | tooling | Current runtime/mgc.go describes concurrent, precise, non-generational, non-compacting mark-and-sweep with barriers, mutator assists and stop-the-world phases. This is an implementation mechanism, not a language requirement for a particular collector and not a no-pause guarantee. Go 1.26 made the Green Tea collector the default (GOEXPERIMENT=nogreenteagc opt-out); the GC guide still describes Go 1.19-era behavior. | [D58](#source-d58), [S3](../profiles/go.md#source-s3), [D98](#source-d98) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | third_party | Arrow Go v18.8.0 memory.Buffer documents explicit Retain/Release and allocator-backed buffers whose memory is freed when the count reaches zero. This is a concrete provider-managed buffer lifetime, not Go's general object memory mechanism; callers must balance references and prevent buffer aliases outliving released storage. | [D61](#source-d61) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | tooling | The documented runtime marks from roots and sweeps unreachable allocations, so reclamation does not require reference counts to reach zero. However runtime.SetFinalizer explicitly warns that a cycle containing an object with a finalizer is not guaranteed to be collected or finalized. No immediate-collection guarantee follows. | [D58](#source-d58), [D59](#source-d59) |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | standard_library | weak.Pointer does not keep its target reachable, and Value may become nil after reclamation or when finalization is queued. Tiny-object batching means eventual nil is not guaranteed; resurrection creates a distinct weak identity. A weak pointer is not a keep-alive or safe-use ownership substitute. | [D60](#source-d60) |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | standard_library | runtime.SetFinalizer schedules a callback after its object becomes unreachable and temporarily makes it reachable again; resurrection is possible. Timing is arbitrary, execution before process exit is not guaranteed, and cycles/zero-size or batched small allocations have limitations. Finalization is not deterministic resource release. | [D59](#source-d59) |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | tooling | GOGC tunes collection frequency and GOMEMLIMIT/SetMemoryLimit set a soft runtime-memory target, not a process cap or latency guarantee. The inspected guide describes Go1.19 and permits exceeding the limit to avoid thrashing; memory unknown to the runtime, including foreign allocations, needs separate headroom. | [S3](../profiles/go.md#source-s3) |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | standard_library | runtime.Pinner prevents pinned objects moving or being freed until unpinned; C retention additionally follows cgo rules. KeepAlive merely preserves reachability, not pinning or synchronization. The inspected go1.27.1 API automatically unpins after the Pinner itself becomes unreachable, so its lifetime must cover foreign retention. | [D59](#source-d59), [S6](../profiles/go.md#source-s6) |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | standard_library | unsafe.Pointer permits restricted conversions between pointers and integer addresses outside ordinary type safety. uintptr is not a reference, does not keep storage alive, and is not adjusted as pointers move. Pointer arithmetic must satisfy the documented within-allocation and same-expression patterns; vet silence is not validity proof. | [D62](#source-d62) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | partial | cgo exposes C-declared structs/types at the foreign boundary, letting the C declaration/compiler determine layout; this is the concrete route instead of assuming a Go struct matches C. Go unsafe permits representation operations under restrictions, but these sources do not establish portable Go field-packing/alignment annotations. | [S6](../profiles/go.md#source-s6), [D62](#source-d62) |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | tooling | cgo calls C with generated type bridges and documented pointer rules: pointer arguments are implicitly pinned for the call, while retained Go pointers require explicit pinning of the relevant objects. Strings/slices cannot simply be retained as C-owned values. Default cgocheck is partial checking and can be disabled; ABI bridging is not proof of lifetime validity. | [S6](../profiles/go.md#source-s6), [D59](#source-d59) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | tooling | cgo //export functions permit C callbacks, and runtime/cgo.Handle provides the documented retained-state token pattern. The handle stays valid until Delete, which must wait until C no longer keeps a copy; invalid use panics. An address passed instead of an integer handle still has pointer/pinning obligations. | [S6](../profiles/go.md#source-s6), [D63](#source-d63) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | partial | TinyGo documents unstable Asm/AsmFull intrinsics with named integer operands, plus a CGo route to C extended assembly with input/output/clobber constraints. These are compiler/provider and target-specific mechanisms, not a portable Go-standard embedded-assembly contract or unrestricted operand support. | [D65](#source-d65) |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | standard_library | sync/atomic supplies loads, stores, swap, compare-and-swap, addition and bitwise read-modify-write operations. All atomic operations act in one sequentially consistent order; observing an operation establishes the documented synchronizes-before relation. There is no selectable relaxed/acquire/release ordering parameter on these APIs. | [D64](#source-d64) |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | tooling | TinyGo v0.41.1 runtime/volatile provides compiler-recognized loads/stores and hardware register wrappers. Volatile operations are ordered relative to each other, but ordinary operations may cross them; the docs explicitly say they are not atomic and to use atomic synchronization separately. These guarantees do not transfer to the main Go compiler. | [D66](#source-d66) |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | tooling | TinyGo's documented Blinky program runs on a supported microcontroller using machine.LED and time without a hosted OS. This is a concrete compiler/board route with TinyGo runtime facilities, not a promise that the stock Go runtime or every Go1.27 package runs without an OS. | [D67](#source-d67) |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | partial | Importing unsafe and using its pointer operations identifies explicit escapes from Go's ordinary type safety; cgo adds documented pointer checks whose default coverage is limited and which can be disabled. These are review/tooling boundaries, not a lexical proof that unsafety cannot escape or an authority sandbox. | [D62](#source-d62), [S6](../profiles/go.md#source-s6) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | third_party | mo Option[T] provides Some/None and checked combinators; FlatMap skips its mapper when absent. It is an explicit library alternative, not a language-enforced obligation to inspect every absence. | [D69](#source-d69) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | third_party | mo Result[T] uses Ok/Err and TupleToResult to represent success versus an error. The failure channel is Go's open error interface, not a closed generic E family or checked exception declaration. | [D69](#source-d69) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | panic unwinds deferred calls in its goroutine. A directly deferred recover can intercept it; the intervening failed frames are discarded and the protected function returns to its caller. This satisfies nonlocal failure transfer, but is not resumption at the failure site or cross-goroutine recovery. | [S1](../profiles/go.md#source-s1) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | absent | Core Go documents ordinary errors as returned values and exceptional failure as panic/recover, not checked declarations of propagated exception families. Panic payloads are not enumerated in caller signatures; the statement is about the core contract, not every external verification tool. | [D47](#source-d47), [S1](../profiles/go.md#source-s1) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | third_party | mo Result.FlatMap invokes its mapper only for success; the documented Err example preserves the original failure without invoking it. This explicitly forwards the library's error alternative, not a language-level ? operator or checked panic propagation. | [D69](#source-d69) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | language | Ordinary error returns differ from panic/recover's goroutine unwinding; an unhandled panic ultimately terminates the program. os.Exit is a separate immediate process-exit API that does not run deferred functions, so panic cleanup must not be generalized to all termination. | [S1](../profiles/go.md#source-s1), [D47](#source-d47), [D75](#source-d75) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | Go recover resumes after unwinding the failed calls, not at their failure site. Kont supplies explicit effect continuations and CatchError fallbacks, but the inspected examples do not establish handler-selected failure-site retry/use-value restarts. Targeted restart and continuation-provider routes leave that stronger protocol unqualified. | [S1](../profiles/go.md#source-s1), [D70](#source-d70) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | standard_library | Errors can implement Unwrap for one cause or multiple children; %w wrapping and errors.Is/As traverse the resulting tree. Plain errors.New holds only text, so retaining structured causes is a deliberate wrapping contract rather than automatic stack capture. Go 1.26 adds the generic errors.AsType[E] (E, bool) as a type-safe form of As over the same tree. | [D68](#source-d68), [D97](#source-d97) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | tooling | Gobra checks annotated requires/ensures modularly; absent clauses default to true. Trusted or bodyless functions assume their specifications, so this is verification of supported annotated Go, not stock compiler enforcement. | [D7](#source-d7) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | tooling | Gobra's sum example declares bounds and accumulated-sum loop invariants and checks entry and preservation. These obligations describe the annotated model; they do not make arbitrary Go objects carry runtime-enforced invariants. | [D7](#source-d7) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | partial | Gobra's pure annotation constrains a verified function to deterministic side-effect-free behavior. That is a checked restricted effect signature, not a general row of observable Go effects; trusted/bodyless specifications can bypass implementation verification. | [D7](#source-d7) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | unknown | The effect-golang README describes Effect[R,E,A] and combined requirement/error channels, but linked core/composition pages failed both GitHub and raw retrieval. Kont demonstrates interpreters rather than an inspected caller-effect-set abstraction. A concrete generic forwarding signature plus implementation/example remains unqualified. | [D71](#source-d71), [D70](#source-d70) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | third_party | Kont's rolling Go 1.26+ library exposes Step/StepExpr operations to an interpreter and resumes a Suspension with a result. Each Suspension is one-shot and reuse panics; raw Shift/Reset continuations can instead be multi-shot. These explicit library handlers do not check every Go side effect. | [D70](#source-d70) |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | standard_library | The official Go 1.24 os.Root example opens a directory authority and performs relative Root.Open operations that reject traversal escapes. Ambient os access remains; the article explicitly limits mount-point protection, js race resistance and WASI guarantees. Possession controls this API, not all process authority. | [D72](#source-d72) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | tooling | Gobra pure functions are deterministic and side-effect-free, usable in specifications, with termination obligations and restricted bodies. This is verifier-subset purity; trusted/bodyless declarations are assumptions, not checked implementation evidence. | [D7](#source-d7) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | tooling | go-flow-levee analyzes configured sources, sinks and sanitizers using SSA/pointer-based taint propagation. Its README acknowledges false positives and false negatives, so diagnostics constrain selected flows without proving whole-program noninterference or side-channel security. | [D73](#source-d73) |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | tooling | Gobra translates annotated supported Go into Viper for SMT-based checks of safety and partial correctness. Specifications, translator/backend and trusted or bodyless declarations form the boundary; the loop example expressly does not prove termination. | [D7](#source-d7) |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | constructible | The official gen/sq pipeline starts goroutines, returns channels, and receives with <- or range to wait for asynchronous results. This concrete source-level construction suspends the receiving goroutine; it is not async/await function syntax or an automatic cancellation/join guarantee. | [S4](../profiles/go.md#source-s4), [S1](../profiles/go.md#source-s1) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | third_party | mo Future[T] represents eventual success/failure via NewFuture's resolve/reject callback; Then/Catch transform completion and Collect waits for it. It is a library result carrier, not a guarantee that timing out or cancelling a consumer stops producer side effects. | [D69](#source-d69) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | partial | x/sync/errgroup v0.23.0 combines Go tasks, first-error context cancellation and Wait joining; its MD5All construction waits before returning. The external first-party module does not force every caller to Wait or every task to observe cancellation; it is a concrete joined pattern, not an unconditional lexical lifetime rule. | [D74](#source-d74) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | standard_library | WithCancel propagates cancellation to derived contexts and Done lets cooperating operations select an exit path. CancelFunc releases associated references/timers but does not wait for work to stop; callers must propagate and observe the context and arrange any required join. | [D56](#source-d56) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | standard_library | WithDeadline/WithTimeout close Done when their effective deadline expires, and the documented select bounds a cooperative wait. They signal abandonment rather than forcibly stopping execution; cancel should still be called to release resources, and cancellation does not join work. | [D56](#source-d56) |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | standard_library | context.Context explicitly follows calls/goroutines with request values, deadlines and cancellation; Context methods are safe for concurrent use. Deriving a value context avoids mutating a shared context object, but a stored pointer's referent still needs its own synchronization and propagation is explicit. | [D56](#source-d56) |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | partial | iter.Pull converts a yielding iterator into next/stop functions; the current implementation uses runtime coroutine switches, retaining the suspended iterator call state. This is restricted asymmetric iteration, not a public arbitrary-continuation primitive. Stop is required on early exit; simultaneous next/stop calls from multiple goroutines are erroneous. | [D40](#source-d40), [D41](#source-d41) |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | language | A send to a full buffered channel blocks until capacity is available; an unbuffered send waits for a receiver. A closed-channel send panics and a nil-channel send blocks forever. This bounds channel slots, not arbitrary payload memory or work launched outside the protocol. | [S1](../profiles/go.md#source-s1) |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | language | A go statement starts an independent goroutine in the same address space, so concurrently executing functions can share process memory. Goroutines are runtime-scheduled execution threads, not a promise of a dedicated native OS thread per call; synchronization is required for shared mutation and main returning does not wait for other goroutines. | [S1](../profiles/go.md#source-s1), [S2](../profiles/go.md#source-s2) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | language | Go 1.27 channels communicate typed values among goroutines, with unbuffered rendezvous or a declared element capacity; select chooses among ready communications. Nil-channel operations block, sending on a closed channel panics, and a closed drained receive returns the zero value with false status. These process-local buffers are not durable queues or byte-based resource bounds. | [S1](../profiles/go.md#source-s1) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | third_party | GoAkt v3.14 actors implement lifecycle hooks and Receive, processing queued messages one at a time to evolve actor state. ReceiveContext is valid only during that call. This is a concrete mailbox model, but Go aliases can still share mutable data outside it; using the actor API is not a language-level prohibition on shared-state races. | [D76](#source-d76) |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | tooling | Gobra permissions make an exclusive write share or a nonzero read share an explicit verification obligation; its channel example transfers permissions between goroutines. That is enforced for accepted verified code under its assumptions, not a runtime fence around arbitrary Go code or a removal of filesystem/network authority. Unsafe escapes and unverified partners need a separate boundary. | [D7](#source-d7) |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | sync supplies Mutex, RWMutex and Cond with lock/unlock and waiting contracts. Cond.Wait releases and reacquires its Locker and callers must loop until their condition holds: another goroutine can change it after notification. Go's Cond documents Signal/Broadcast wakeup rather than Rust-style spurious wakeups; these primitives do not themselves enforce a global lock order or protect unguarded aliases. | [D42](#source-d42) |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | tooling | Gobra's verified subset uses exclusive write and fractional read permissions, including channel-invariant transfer, to exclude conflicting accesses when the proof obligations hold. Ordinary Go does not impose this proof discipline; its memory model requires synchronization, and dynamic race testing is not an exclusion proof. Qualification depends on the verifier's supported subset, specifications and trusted assumptions. | [D7](#source-d7), [S2](../profiles/go.md#source-s2) |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | third_party | go-stm v0.5 supplies Vars and Atomically with transactional reads/writes; Retry waits for a read variable to change, and Select composes alternatives. Retry uses a controlled panic protocol; other panics cancel logged writes and propagate. Mutation through a stored slice or pointer can escape the log, so the documented immutable-copy discipline matters; arbitrary I/O is not rolled back. | [D79](#source-d79) |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | third_party | lo/parallel v1.53 provides collection Map and ForEach operations that execute callbacks concurrently; Map returns results in input order. This is a named parallel API rather than an inference from goroutine syntax, but callback safety, worker/resource costs and whether it improves a workload remain separate questions. | [D78](#source-d78) |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | standard_library | Go 1.27 net/rpc calls exported registered methods over a network connection; Call waits and Go returns an asynchronous Call. ServerError reports a remote error and ErrShutdown reports an unavailable client/connection. The frozen API supplies a concrete cross-process failure interface, not durable retries, exactly-once effects, request cancellation or a distributed transaction. | [D77](#source-d77) |

## F27

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F27.supervision](../detail-features/f27.md#f27supervision) Supervision trees | third_party | Suture v4.0.6 supervisors run Service implementations and restart them after error or caught panic; supervisors are themselves services, permitting a failure tree. ErrDoNotRestart and ErrTerminateSupervisorTree alter that relationship, with propagation configurable. This does not recover a process-level fatal failure or force a service to honor cancellation. | [D80](#source-d80) |
| [F27.restart_policy](../detail-features/f27.md#f27restart_policy) Bounded restart policies | third_party | Suture v4.0.6 tracks exponentially decaying failure intensity and applies a configured threshold/backoff, rather than promising a fixed restart count per time window. Sentinel errors control nonrestart or supervisor-tree termination, and shutdown Timeout reports noncooperating services without being able to kill a Go goroutine. PassThroughPanics opts out of ordinary panic containment. | [D80](#source-d80) |
| [F27.durable_workflow](../detail-features/f27.md#f27durable_workflow) Durable workflows | third_party | Temporal persists Workflow Execution event history and reconstructs workflow state by replay after a worker failure; the Go SDK supplies the matching workflow APIs. This depends on the Temporal service and its retained durable history, not preservation of a Go stack. External activities have their own retry/effect semantics and are not thereby universally exactly once. | [D81](#source-d81), [D82](#source-d82) |
| [F27.deterministic_replay](../detail-features/f27.md#f27deterministic_replay) Deterministic recovery replay | third_party | Temporal Go workflows replay persisted event history using deterministic workflow APIs. SideEffect records a result that must be retrieved rather than relying on a mutated closure; native nondeterministic operations cannot be substituted freely. GetVersion records a change marker and requires compatible old branches/version ranges while relevant histories remain, otherwise replay can fail. | [D82](#source-d82), [D83](#source-d83) |
| [F27.idempotency](../detail-features/f27.md#f27idempotency) Idempotent operation support | third_party | Temporal enforces Workflow ID identity within a namespace: at most one execution with that ID may be open, with an explicit conflict policy. For closed executions, RejectDuplicate rejects reuse only within retained history; the default reuse policy allows duplicates. This is enforceable workflow-start identity, not deduplication of arbitrary activity side effects or permanent identity after retention expires. | [D84](#source-d84) |
| [F27.state_migration](../detail-features/f27.md#f27state_migration) Live state migration | partial | Hotswap's live.Data companion supplies a concrete object-version conversion: its questInfo1 value is wrapped and restored into questInfo2 while a newly added field retains its initialized value. This can bridge reloadable data despite differing plugin type identities. Unsupported type restrictions remain; arbitrary active frames, long-lived goroutines and incompatible native layouts are not automatically migrated, and old plugin code remains loaded. | [D50](#source-d50), [D96](#source-d96) |
| [F27.self_stabilization](../detail-features/f27.md#f27self_stabilization) Proved self stabilization | unknown | Investigated controller-runtime's level-based repair construction and Gobra's permission/proof tutorial, plus a targeted Go stabilization-provider search. No inspected protocol establishes both closure and convergence from an explicit corrupted-state set under stated fairness assumptions. Reconciliation or the ability to express proofs is insufficient; retain the existing recovery baseline until a pinned protocol and actual invariant/convergence argument are found. | [D85](#source-d85), [D7](#source-d7) |
| [F27.reconciliation](../detail-features/f27.md#f27reconciliation) Derived state reconciliation | third_party | controller-runtime v0.25.2 uses level-based reconcilers against authoritative resource state; its example compares a requested five Pods with one existing Pod and creates four, attaching ownership. Errors or RequeueAfter schedule another pass. A concrete desired-versus-observed repair is supplied, but handlers must remain idempotent and reconcile deletion, stale caches and API failure correctly. | [D85](#source-d85) |

## F28

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | language | Go constant expressions are evaluated with the specified operators, conversions and permitted builtin operations, with representability checked when a type is required. Untyped constants have exact language-level values subject to documented minimum implementation precision. Arbitrary user function calls are not constant evaluation, and implementation resource limits remain distinct. | [S1](../profiles/go.md#source-s1), [D89](#source-d89) |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | tooling | genny's documented generic.Type template and naming substitutions generate ordinary Go source, including its queue example, before compilation through an explicit generation command. This is a concrete external textual/type-template workflow; its historical claim that Go lacks generics is not current evidence. Generated source still requires normal parsing and type checking. | [D91](#source-d91), [D86](#source-d86) |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | unknown | Investigated genny's concrete type/name substitution and gomacro's AST/quasiquote extension, including a targeted hygiene route and an unavailable macro-document path. The inspected material does not establish a binding-preservation/capture-avoidance contract across expansions. This is not an assertion that all Go-hosted providers lack hygiene; reopen with a pinned expander's scope algorithm and a shadowing/capture witness. | [D91](#source-d91), [D92](#source-d92) |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | partial | gomacro extends its Go interpreter/compiler with macro functions that receive and return syntax trees before expression compilation, including quasiquotation. That is a concrete programmatic syntax facility in a third-party Go-like execution environment, not a feature accepted by the standard Go compiler or a promise of hygienic bindings. Host imports and provider compatibility remain explicit limits. | [D92](#source-d92) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | tooling | The external first-party x/tools stringer command generates a String method from an integer type and its constants, with a documented choice when multiple constants share a value. go generate can invoke it explicitly before a build; the compiler does not automatically derive implementations from any type declaration or check arbitrary behavioral laws. | [D90](#source-d90), [D86](#source-d86), [D87](#source-d87) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | partial | Expr's inspected v1.17.8 API compiles an expression using a typed Env into a program that is run later; static environment/type errors are reported before execution. This supplies checked staging for an embedded expression language, not typed construction of arbitrary Go ASTs. Dynamic values and registered functions retain their own runtime failure and authority contracts. | [D93](#source-d93) |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | partial | The inspected Go compiler implementation enforces constant-size checks, including 512-bit untyped integer precision and a two-billion-byte constant-string limit. These are implementation resource bounds, not configurable fuel for arbitrary go generate commands or a portable promise that compilation has bounded total time or memory. The language's minimum constant precision is a different contract. | [D89](#source-d89), [S1](../profiles/go.md#source-s1) |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | partial | A Go generate command can be run in a BuildKit RUN step configured with --network=none, which denies external network access while leaving loopback. This is an explicit external build configuration, not go generate's default: generators are ordinary commands, and the inspected setting does not remove all filesystem or subprocess authority. BuildKit sandbox/entitlement choices must be recorded separately. | [D86](#source-d86), [D87](#source-d87), [D88](#source-d88) |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | tooling | The Go command selects source files using //go:build boolean constraints and recognized GOOS/GOARCH filename suffixes before package compilation. This is documented build-tool selection, not a runtime if. Constraint names such as purego are conventions unless a particular build/library gives them a meaning; they do not by themselves prove absence of unsafe operations. | [D87](#source-d87) |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | standard_library | Go 1.27 reflect exposes runtime Type and Value information, field/method lookup and checked reflective operations. Visibility and CanSet/CanInterface restrictions matter; wrong kinds and invalid values can panic. Inspection does not grant arbitrary mutation of unexported data or source-level method bodies. | [S9](../profiles/go.md#source-s9) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | language | Go struct fields can carry string tags, and reflect.StructTag defines the conventional key/quoted-value lookup consumed by tools such as serializers. Tags are metadata rather than automatic behavior; malformed conventional tag strings have unspecified lookup results. This mechanism is field-scoped, not a universal runtime annotation facility for every declaration kind. | [S1](../profiles/go.md#source-s1), [S9](../profiles/go.md#source-s9) |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | third_party | Expr compiles and runs runtime-provided expressions with an explicit environment of values and functions; compile/run report errors and builtin exposure can be configured. Reachable host functions determine authority and may have effects or expensive work, so expression-language restrictions do not constitute an OS sandbox or a bound on native callback execution. The inspected API is v1.17.8. | [D93](#source-d93) |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | standard_library | reflect permits name-based field lookup and StructOf construction from runtime-supplied field descriptions. Missing fields return an invalid Value and wrong-kind operations can panic; StructOf rejects unexported fields and does not supply promoted methods of embedded fields. This creates a new reflected type/value rather than changing an existing compiled struct's layout. | [S9](../profiles/go.md#source-s9) |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | standard_library | encoding/json discovers exported fields through reflection and interprets json field tags, omission and embedded-field selection rules as its serialized-shape contract. Unsupported values/types return documented errors; rejecting unknown input fields requires the decoder option rather than the default. This metadata mechanism does not itself export or validate a general JSON Schema document. | [D94](#source-d94) |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | standard_library | runtime.Callers records a bounded slice of return PCs and CallersFrames resolves frames while accounting for inlining and return-address adjustment. Direct FuncForPC interpretation of raw PCs is discouraged for that reason. Available function/file/line metadata is not an API for all live locals or for reconstructing every optimization-eliminated source frame. | [D59](#source-d59) |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | partial | The first-party gopls fillreturns analyzer retains type information despite errors and offers a concrete fix for missing return operands, selecting matching identifiers or typed zero values. This is useful feedback on an incomplete program, not executable or resumable typed holes; inserting a legal zero value need not implement the intended behavior, and the inspected analyzer is an internal v0.23.0 API. | [D95](#source-d95) |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | Official packages expose these host services; crypto/rand differs from math/rand, and package availability is not certification. | [S8](../profiles/go.md#source-s8) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | standard_library | Official packages expose these host services; crypto/rand differs from math/rand, and package availability is not certification. | [S8](../profiles/go.md#source-s8) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | standard_library | Official packages expose these host services; crypto/rand differs from math/rand, and package availability is not certification. | [S8](../profiles/go.md#source-s8) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | standard_library | Official packages expose these host services; crypto/rand differs from math/rand, and package availability is not certification. | [S8](../profiles/go.md#source-s8) |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | standard_library | Official packages expose these host services; crypto/rand differs from math/rand, and package availability is not certification. | [S8](../profiles/go.md#source-s8) |
| [F30.database](../detail-features/f30.md#f30database) Database access | standard_library | database/sql supplies interfaces and pooling; a separately registered database driver is still required. | [S8](../profiles/go.md#source-s8) |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | standard_library | Official packages expose these host services; crypto/rand differs from math/rand, and package availability is not certification. | [S8](../profiles/go.md#source-s8) |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | standard_library | Official packages expose these host services; crypto/rand differs from math/rand, and package availability is not certification. | [S8](../profiles/go.md#source-s8) |
| [F30.cryptography](../detail-features/f30.md#f30cryptography) Cryptographic primitives | standard_library | Official packages expose these host services; crypto/rand differs from math/rand, and package availability is not certification. | [S8](../profiles/go.md#source-s8) |
| [F30.configuration](../detail-features/f30.md#f30configuration) Configuration and environment | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.logging](../detail-features/f30.md#f30logging) Logging and tracing | standard_library | Official packages expose these host services; crypto/rand differs from math/rand, and package availability is not certification. | [S8](../profiles/go.md#source-s8) |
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
| [F30.http_client](../detail-features/f30.md#f30http_client) HTTP requests | standard_library | net/http Client sends requests and exposes status, headers and response body. Client support alone does not qualify server behavior. | [D3](#source-d3) |
| [F30.http_server](../detail-features/f30.md#f30http_server) HTTP serving | standard_library | ListenAndServe and Handler/ServeMux provide listening and request dispatch. Deployment limits, TLS and shutdown still require application configuration and qualification. | [D3](#source-d3) |
| [F30.http_streaming](../detail-features/f30.md#f30http_streaming) HTTP body streaming | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_pooling](../detail-features/f30.md#f30http_pooling) HTTP connection reuse | standard_library | Client/Transport support concurrent reuse and configurable idle connections; reusable clients are recommended. Body lifecycle and idle policies remain caller obligations. | [D3](#source-d3) |
| [F30.http_timeouts](../detail-features/f30.md#f30http_timeouts) HTTP deadlines and cancellation | standard_library | Client.Timeout covers connection, redirects and body reading; zero means no timeout. Transport has separate header, handshake and idle controls; no universal safe default follows. | [D3](#source-d3) |
| [F30.http_redirects](../detail-features/f30.md#f30http_redirects) HTTP redirect policy | standard_library | Client.CheckRedirect supplies redirect policy; destination and credential policies still require deliberate application choices. | [D3](#source-d3) |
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
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | Go modules resolve dependencies and authenticate module content with checksum infrastructure under documented exclusions. | [S5](../profiles/go.md#source-s5) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.reproducible_build](../detail-features/f31.md#f31reproducible_build) Reproducible build support | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | tooling | Go modules resolve dependencies and authenticate module content with checksum infrastructure under documented exclusions. | [S5](../profiles/go.md#source-s5) |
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
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | tooling | gopls provides language services; this is not measured agent task success. | [S10](../profiles/go.md#source-s10) |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | tooling | cgo bridges C calls/exports with pointer-retention and pinning constraints. | [S6](../profiles/go.md#source-s6) |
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

## Source D2

[Go slices algorithms](https://pkg.go.dev/slices)

Inspected: Go 1.27.1: Sort/SortFunc/SortStableFunc examples and contracts, Sorted/SortedFunc/Values, Index/IndexFunc, BinarySearch/Func, Repeat and Compact/CompactFunc.

Limits: Selected algorithm APIs only; no benchmark or runtime execution; no uninspected allocation or complexity guarantee.

## Source D3

[Go net/http clients and servers](https://pkg.go.dev/net/http)

Inspected: Client, Transport, CheckRedirect, Timeout and ListenAndServe/Handler boundaries.

Limits: Documented API scope, not production qualification, security audit or execution.

## Source D1

[container/list](https://pkg.go.dev/container/list)

Inspected: Go 1.27.1 doubly linked List/Element, Next/Prev, Front/Back/PushFront/PushBack/Remove, zero-value initialization and any payloads.

Limits: Targeted documentary review; no new execution.

## Source D4

[Effective Go: documented constructions](https://go.dev/doc/effective_go)

Inspected: Control structures/For, Maps attended set, Constants/iota, Interface conversions/type assertions and Errors PathError+ENOSPC guard.

Limits: Rolling official guide read 2026-10-03; examples are documentation, not freshly executed tests. Not exhaustive modern-Go documentation.

## Source D5

[Go FAQ: variant types](https://go.dev/doc/faq#variant_types)

Inspected: Why does Go not have variant types? Closed alternatives contrasted with interfaces and error/AST type switches.

Limits: Rolling FAQ; no survey of generated or third-party sum types.

## Source D6

[Go tail-call proposal #22624](https://github.com/golang/go/issues/22624)

Inspected: Ian Lance Taylor's 2017 proposal explains missing tail-call semantics, runtime.Callers/backtrace interaction and proposed become. Current page is closed; checked alongside current spec call/return grammar.

Limits: Historical rationale plus current grammar, not a current compiler optimization audit or evidence every backend lacks tail transformations.

## Source D7

[Gobra tutorial and proof scope](https://github.com/viperproject/gobra/blob/master/docs/tutorial.md)

Inspected: First sum example; Partial/Total Correctness; invariant and decreases; loop preservation and termination distinctions. Repository README identifies prototype annotated-Go verifier and Java/SBT/Z3/Viper setup.

Limits: Rolling master tutorial and README inspected; no pinned verifier version, build, proof run or full-Go compatibility claim.

## Source D8

[container/heap priority queue](https://pkg.go.dev/container/heap)

Inspected: Go 1.27.1 overview, IntHeap/PriorityQueue examples, Interface, Init/Push/Pop/Fix complexity and ordering.

Limits: Requires caller-supplied storage/interface; no execution, stable tie-order, allocation or whole-program-cost qualification.

## Source D9

[benbjohnson/immutable collections](https://pkg.go.dev/github.com/benbjohnson/immutable)

Inspected: Displayed v0.4.3: README List snapshot updates/builders, List Append/Prepend/Set/Slice contracts, SortedMap B+tree/Comparer ordering. API Set example distinguishes valid index 1 from a README typo using index 2 on a two-element list.

Limits: Separate Ben Johnson external Go module, not stdlib. Source-file/raw/tag-tree fetches failed; persistence API established, exact List tree/sharing layout not inspected. Snapshot safety is not deep immutability or measured performance.

## Source D10

[gVisor intrusive ilist](https://pkg.go.dev/gvisor.dev/gvisor/pkg/ilist)

Inspected: Displayed 2026-02-24 pseudo-version ending 573d5e7; source links select 573d5e7127a8. Entry embedded-field use, Linker, intrusive List, PushBackList/PushFrontList source-emptying contract.

Limits: Separate gVisor module maintained in google/gvisor, not Go stdlib. Pinned GitHub/raw implementation fetches failed; ownership/membership misuse checks and deployment/build boundary not qualified, hence partial.

## Source D11

[samber/lo tuples and partition](https://pkg.go.dev/github.com/samber/lo)

Inspected: Displayed v1.53.0: Tuple2[A,B], T2 and Unpack; FilterReject API and example; Uniq inspected as an alternative to adjacent compaction.

Limits: Separate samber/lo external module (Go 1.18+ generic API). Selected docs only; no dependency installation or execution. Documented examples do not independently validate behavior.

## Source D12

[samber/lo FilterReject implementation](https://github.com/samber/lo/blob/v1.53.0/slice.go)

Inspected: FilterReject source: two make(Slice,0,len(collection)) outputs, ordered traversal, predicate branch and append.

Limits: Pinned tag source inspection supports allocating stable partition construction, not benchmark or callback-failure atomicity.

## Source D13

[nishanths/exhaustive analyzer](https://pkg.go.dev/github.com/nishanths/exhaustive)

Inspected: Displayed v0.13.0: enum definition, exhaustiveness, same/external package membership, default-arm behavior, type parameters and flags.

Limits: Separately installed analyzer; no Go compiler exhaustiveness guarantee, tool execution or arbitrary structural/type-switch pattern coverage.

## Source D14

[Go sort contracts](https://pkg.go.dev/sort)

Inspected: Go 1.27.1 Sort/Stable call-count contracts; Search/Find monotone first-boundary and presence examples; Float64Slice NaN ordering.

Limits: Library contracts, not benchmarks. Search logarithmic mechanism does not bound callback cost; memory and panic rollback not established.

## Source D15

[Go bufio body-before-test loop source](https://go.dev/src/bufio/bufio.go)

Inspected: Reader.collectFragments source lines 440-468: unconditional for reads a fragment before conditional exits on success or error.

Limits: Rolling official source observed 2026-10-03, not immutable release snapshot. Demonstrates a construction, not exported do-while API, compiler qualification or an automatic continue rewrite.

## Source D16

[wangjohn/quickselect selection contracts](https://pkg.go.dev/github.com/wangjohn/quickselect)

Inspected: Displayed 2024-09-03 pseudo-version ending 6fa78e8: README expected O(n), smallest-k/Reverse examples, QuickSelect mutation, k-domain, Interface.

Limits: Separate external module; untagged revision, no go.mod badge on inspected page. API prose drops README's expected qualifier; no worst-case bound or advertised speedup adopted. Pinned source link failed; invalid-input mutation/NaN/ties remain open.

## Source D17

[Go context values are explicit propagation](https://pkg.go.dev/context)

Inspected: Go 1.27.1 package guidance, Context.Value and WithValue parent/child lookup; explicit first-argument passing and request-scoped-data limits.

Limits: A bounded avenue for dynamic-scope question, not evidence of implicit dynamic name lookup. No custom goroutine-local library audited.

## Source D18

[Go map implementation account](https://go.dev/blog/swisstable)

Inspected: Official Go 1.24 built-in map redesign: Swiss open-addressed hash tables; hashing/collisions and growth sections.

Limits: Implementation account scoped to Go 1.24, not language-mandated representation, performance measurement here or every compiler/version's layout.

## Source D19

[Go pattern matcher candidate](https://github.com/PhakornKiong/go-pattern-match)

Inspected: Rolling README: Patterner Match(any) bool, When predicate, Union, and Slice HeadPattern/TailPattern examples.

Limits: Candidate inspected only for computed-view question; no tagged version, extractor binding protocol or execution qualified. When's printed match(100) comment conflicts with >100 predicate, so examples are not test proof.

## Source D20

[Go strings and UTF-8 explanation](https://go.dev/blog/strings)

Inspected: Official 2013 explanation: byte strings, rune iteration and invalid UTF-8 replacement; cross-checked with current S1 string/range/slice sections.

Limits: Historical explanatory examples are not a Unicode-data version or a new runtime test.

## Source D21

[Go strings APIs](https://pkg.go.dev/strings)

Inspected: Displayed go1.27.1: Index/LastIndex, Split/Fields, Join and empty-separator cases.

Limits: String indices are byte offsets; no implicit normalization and no universal allocation-count guarantee.

## Source D22

[Go formatting](https://pkg.go.dev/fmt)

Inspected: Displayed go1.27.1: Sprintf verbs, width/precision, Formatter/Stringer handling and formatting errors.

Limits: Format evaluation occurs at runtime; vet-style analysis is separate. Custom callbacks can have effects, panics and unbounded cost.

## Source D23

[Go text templates](https://pkg.go.dev/text/template)

Inspected: Displayed go1.27.1: actions, expressions/pipelines, Parse/Execute and security model.

Limits: Trusted template authors required; text/template does not auto-escape HTML. This is a runtime template language, not arbitrary Go source interpolation.

## Source D24

[Go numeric text conversion](https://pkg.go.dev/strconv)

Inspected: Displayed go1.27.1: ParseInt/Uint/Float, base/bitSize, ErrSyntax/ErrRange, FormatFloat precision -1 and special values.

Limits: Value round-trip guarantees are not lexical spelling or NaN-payload preservation; error return must not be ignored.

## Source D25

[Go regular expressions](https://pkg.go.dev/regexp)

Inspected: Displayed go1.27.1: RE2-style syntax, linear-input-time implementation statement, UTF-8 invalid-byte handling, byte indices, Compile/MustCompile and RuneReader read-ahead.

Limits: Documentary bound for matching is not a measured budget covering compilation, captured/output storage or arbitrary readers.

## Source D26

[Go binary encoding](https://pkg.go.dev/encoding/binary)

Inspected: Displayed go1.27.1: ByteOrder, fixed-size Encode/Decode/Read/Write, short-buffer behavior and varints.

Limits: Specified field serialization is not an in-memory struct dump; primitive ByteOrder methods and error-returning codecs have different length failure contracts.

## Source D27

[Go base64 encoding](https://pkg.go.dev/encoding/base64)

Inspected: Displayed go1.27.1: standard/URL/raw encodings, DecodeString partial output plus CorruptInputError, Strict unused-padding-bit rule.

Limits: Strict still ignores CR/LF; it is not complete canonical-wire validation.

## Source D28

[Go checked unsigned arithmetic building blocks](https://pkg.go.dev/math/bits)

Inspected: Displayed go1.27.1: Add64 carry, Sub64 borrow and Mul64 high/low words.

Limits: Carry input must be 0 or 1. These detect unsigned overflow; no general signed checked-operator mode inferred.

## Source D29

[Go arbitrary precision arithmetic](https://pkg.go.dev/math/big)

Inspected: Displayed go1.27.1: Int/Rat/Float, receiver-oriented arithmetic and Rat.SetFrac denominator-zero panic.

Limits: Float is binary, not decimal. Exact arithmetic remains memory/time-limited; no constant-time or bounded-resource guarantee.

## Source D30

[Go mathematical functions](https://pkg.go.dev/math)

Inspected: Displayed go1.27.1: functions, documented special cases and no cross-architecture bit-identical guarantee.

Limits: IEEE formats do not imply identical transcendental implementations or a universal application error bound.

## Source D31

[uniseg grapheme segmentation](https://pkg.go.dev/github.com/rivo/uniseg)

Inspected: Displayed github.com/rivo/uniseg v0.4.7: Unicode 15.0.0 UAX #29, NewGraphemes, Next, Str and byte Positions.

Limits: External rivo provider; table version is independent of Go runtime and golang.org/x/text versions.

## Source D32

[Go x/text normalization](https://pkg.go.dev/golang.org/x/text/unicode/norm)

Inspected: Displayed golang.org/x/text v0.42.0: Unicode Version 17.0.0, NFC/NFD/NFKC/NFKD String/Transform and CGJ stream-safe behavior.

Limits: Separately distributed Go-author module, classified partial under matrix distribution rule rather than bundled standard_library. Normalization is not string validation.

## Source D33

[Go x/text collation](https://pkg.go.dev/golang.org/x/text/collate)

Inspected: Displayed golang.org/x/text v0.42.0: New(language.Tag), CompareString, keys, CLDR 23 and Unicode 6.2.0 constants.

Limits: First-party external module. Its collation data version is not norm's Unicode 17.0.0; buffer-backed keys cannot outlive buffer reuse unchanged.

## Source D34

[Go x/text encoding conversion](https://pkg.go.dev/golang.org/x/text/encoding)

Inspected: Displayed golang.org/x/text v0.42.0: Encoding/Decoder/Encoder, named charmap/Japanese providers, malformed replacement, UTF8Validator and unsupported-rune policies.

Limits: First-party external module. Default replacement, strict validation and ReplaceUnsupported/HTMLEscapeUnsupported have different loss/failure semantics.

## Source D35

[shopspring decimal arithmetic](https://pkg.go.dev/github.com/shopspring/decimal)

Inspected: Displayed github.com/shopspring/decimal v1.4.0: arbitrary-precision fixed-point, NewFromString, DivisionPrecision and RoundBank.

Limits: External provider. Coefficient growth is resource-bound and exponent is int32; default division precision/global configuration is not infinite exact division.

## Source D36

[Gonum descriptive statistics](https://pkg.go.dev/gonum.org/v1/gonum/stat)

Inspected: Displayed gonum.org/v1/gonum v0.17.0: Mean, Variance, PopVariance, weight and denominator contracts.

Limits: External Gonum provider. Population/sample classification follows formulas, not the page's misleading 'unbiased' wording on PopVariance.

## Source D37

[Gonum variance implementation](https://raw.githubusercontent.com/gonum/gonum/refs/tags/v0.17.0/stat/stat.go)

Inspected: Tagged v0.17.0: MeanVariance and meanUnnormalisedVarianceSumWeights, corrected two-pass variance calculation, sample denominator and empty 0/0 path.

Limits: Source algorithm inspection is not measured accuracy or speed; IEEE NaN consequences are reasoning from inspected operations, not execution.

## Source D38

[Go 1.27 SIMD experiments](https://go.dev/doc/go1.27)

Inspected: Release notes: GOEXPERIMENT=simd portable vector package, emulation on all architectures, unspecified vector width; archsimd target-specific package.

Limits: Experimental API, not ordinary stable compatibility promise; vector syntax does not establish hardware speedup or portable lane count.

## Source D39

[Versioned saturating i8 vector API](https://pkg.go.dev/github.com/tphakala/simd/i8)

Inspected: Displayed github.com/tphakala/simd v1.9.0: AddSaturate/AddScalarSaturate clamp to [-128,127], minimum slice length, overlap and pure-Go fallback documentation.

Limits: External provider, scoped to reviewed i8 operations; documented allocation/performance assertions are not measurements here. Exact aliasing allowed but shifted overlap forbidden.

## Source D40

[Go standard iterator protocol and Pull cleanup](https://pkg.go.dev/iter)

Inspected: Displayed go1.27.1: Seq/Seq2, maps.Keys construction, single-use iterators, Pull/Pull2 next/stop exhaustion, early-stop defer, simultaneous-call and panic contracts.

Limits: Source iteration order is provider-dependent; callers must stop abandoned Pull iterators. No async-await or automatic cancellation implication.

## Source D41

[Go iterator coroutine implementation](https://go.dev/src/iter/iter.go)

Inspected: Rolling implementation inspected 2026-10-03: Pull, newcoro/coroswitch, yield/next/stop state transitions and panic propagation.

Limits: Implementation evidence for the documented go1.27.1 public protocol; internal runtime coroutine hooks are not exported general continuation APIs or stable ABI.

## Source D42

[Go once wrappers](https://pkg.go.dev/sync)

Inspected: Displayed go1.27.1: OnceFunc, OnceValue and OnceValues return repeatable/concurrently callable functions; panic value repeats after failed initialization.

Limits: Runtime suppression of body execution is not an affine function type, an obligation to call, or a transaction/rollback guarantee.

## Source D43

[Range-over-function constructions](https://go.dev/blog/range-functions)

Inspected: Official August 2024 Go 1.23 design article: channel-based Pull example, iter.Pull, concrete lazy Filter Seq adapter and LongStrings Filter/Collect composition.

Limits: Historical introduction reconciled with current iter API; sample Filter is a construction, not automatically a standard-library function or compiler-fusion promise.

## Source D44

[Go default-argument design rationale](https://go.dev/talks/2012/splash.slide)

Inspected: Official Go at Google presentation: No default arguments section explicitly rejects declaration defaults and contrasts variadic support.

Limits: Historical rationale corroborates current specification call rules, not an assertion that no external options/builder APIs exist.

## Source D45

[Historical Go named-argument proposal](https://github.com/golang/go/issues/12296)

Inspected: Closed proposal #12296, opened 2015: proposed named-argument change and recorded prior rejection context, considered alongside current Calls/function-type rules.

Limits: Proposal body/status alone is not adopted semantics; no ecosystem-wide absence is inferred and no unavailable linked proposal document was treated as read.

## Source D46

[Separate Go-derived source-language boundary](https://github.com/goplus/xgo)

Inspected: Rolling main README: XGo describes itself as a distinct language derived from Go, mixing Go/XGo source, and contrasts Go option structs with XGo keyword syntax.

Limits: Alternative route only; the inspected README did not provide a qualifying ordinary-Go comprehension witness. No claim that Go compatibility makes XGo syntax a Go language feature.

## Source D47

[Go object model and overload boundary](https://go.dev/doc/faq)

Inspected: Rolling official FAQ inspected 2026-10-03: Is Go object-oriented? no type inheritance; implicit interfaces; Why does Go not support overloading of methods and operators?

Limits: Read alongside Go 1.27 specification. This is a core-language boundary, not an ecosystem-wide absence survey.

## Source D48

[Go plugin loading and compatibility restrictions](https://pkg.go.dev/plugin)

Inspected: Displayed go1.27.1 Overview, Warnings, Open and Lookup: supported OSs, initialization once, uncloseable/cached plugins, exact toolchain/build/dependency compatibility and symbol lookup.

Limits: Documentation-only; no plugin build, race test, unloading or stable cross-version ABI guarantee.

## Source D49

[HashiCorp go-plugin process protocol](https://github.com/hashicorp/go-plugin)

Inspected: Rolling upstream README: subprocess net/rpc or gRPC adapters, protocol version rejection, crash separation, optional TLS/checksum and local reliable-network assumption.

Limits: Unpinned provider README; wire protocol not in-process binary ABI. Subprocess isolation is not an OS capability sandbox or remote-network reliability guarantee.

## Source D50

[edwingeng/hotswap state and code reload](https://github.com/edwingeng/hotswap)

Inspected: Rolling upstream README: OnLoad/OnInit/OnFree, Reloadable/Export/Import/InvokeFunc, live function/type/data conversion; global/goroutine guidance, retained old plugins, CGO/-trimpath and platform requirements.

Limits: Unpinned provider; no atomic rollback, arbitrary live-value migration, stack-frame replacement or unload qualification.

## Source D51

[Go constrained generic construction](https://go.dev/doc/tutorial/generics)

Inspected: Official tutorial: SumIntsOrFloats[K comparable,V int64|float64], constrained operations, allowed instantiation and inferred type arguments.

Limits: Concrete source-level witness, not inspection of generated backend dictionaries or a measured monomorphization claim.

## Source D52

[Go accepted generic type-parameter design](https://go.googlesource.com/proposal/+/refs/heads/master/design/43651-type-parameters.md)

Inspected: Historical accepted design: omissions including non-type parameters, user specialization, covariance and higher-kinded uninstantiated generic types; floating/complex relation discussion.

Limits: Cross-checked against Go 1.27 specification. Historical generic-method prohibition is not applied to current Go.

## Source D53

[Go 1.18 dictionary and gcshape implementation](https://go.googlesource.com/proposal/+/refs/heads/master/design/generics-implementation-dictionaries-go1.18.md)

Inspected: Explicit Go 1.18 implementation design: gcshape stencils, static dictionaries, shared instantiations and finite-instantiation restriction.

Limits: Historical backend evidence only, not a current Go 1.27 code-generation, ABI or performance guarantee.

## Source D54

[Go package compiler and exported type information](https://pkg.go.dev/cmd/compile)

Inspected: go1.27.1 command documentation, overview: package files to object/archive, exported type information and downstream compiled dependency output.

Limits: No compiler invocation; no export-format stability or one-object-per-source-file claim.

## Source D55

[Scribble-Go examples qualification route](https://github.com/nickng/scribble-go-examples)

Inspected: Rolling upstream README: named protocol/example collection and API-generation framework relationship.

Limits: Only README scope qualified. Runtime URL attempt failed; no pinned generated API or current Go protocol/linearity enforcement established.

## Source D56

[Go context cancellation and callback joining](https://pkg.go.dev/context)

Inspected: go1.27.1 displayed: CancelFunc, AfterFunc/stop, documented Connection example with completion channel, and WithoutCancel.

Limits: Cooperative signals and explicit joining; stopping callback registration or canceling context does not wait for cleanup completion.

## Source D57

[Go experimental arenas](https://go.dev/src/arena/arena.go)

Inspected: Rolling source inspected 2026-10-03: goexperiment.arenas build tag, NewArena/Free/Clone, use-after-free and lifetime comments.

Limits: Experimental opt-in implementation; use-after-free fault detection is not guaranteed and Go references can escape the arena.

## Source D58

[Go collector implementation contract](https://go.dev/src/runtime/mgc.go)

Inspected: Rolling runtime source inspected 2026-10-03, introductory algorithm comments: concurrent precise mark-and-sweep, non-generational/non-compacting, barriers, assists and stop-the-world phases.

Limits: Implementation description, not a language-mandated collector or zero-pause claim.

## Source D59

[Go finalization, keep-alive and pinning](https://pkg.go.dev/runtime)

Inspected: go1.27.1 displayed: SetFinalizer timing/resurrection/cycles, KeepAlive synchronization limits and Pinner Pin/Unpin/automatic unreachable-Pinner unpinning.

Limits: Finalizers are not guaranteed before exit; pinning and keeping the Pinner reachable remain separate obligations.

## Source D60

[Go weak pointers](https://pkg.go.dev/weak)

Inspected: go1.27.1 displayed: Pointer/Make/Value, non-retention, finalizer queue interaction, tiny-object batching and resurrection identity.

Limits: Weak Value is not guaranteed to eventually become nil; ordinary reachability can end before lexical scope.

## Source D61

[Apache Arrow Go reference-counted buffers](https://pkg.go.dev/github.com/apache/arrow-go/v18/arrow/memory)

Inspected: arrow-go/v18 v18.8.0: Buffer, NewBufferWithAllocator, Retain, Release and allocator free on zero references.

Limits: Explicit reference counting of provider buffers, not automatic reference counting of arbitrary Go values.

## Source D62

[Go unsafe pointer obligations](https://pkg.go.dev/unsafe)

Inspected: go1.27.1 displayed: Pointer conversions, uintptr non-retention, pointer-arithmetic valid patterns and vet limitations.

Limits: Unsafe bypasses ordinary type safety; vet silence is not proof and integer addresses are not GC roots.

## Source D63

[Go retained cgo handles](https://pkg.go.dev/runtime/cgo)

Inspected: go1.27.1 displayed: Handle/NewHandle/Value/Delete and exported callback examples passing handles through C.

Limits: Delete only after C no longer retains the handle; invalid handles panic and address-of-handle retention still needs pinning.

## Source D64

[Go atomic primitives and ordering](https://pkg.go.dev/sync/atomic)

Inspected: go1.27.1 displayed: Swap/CAS/Add/Load/Store and bitwise operations; observed operations synchronize-before and all atomic operations are sequentially consistent.

Limits: These primitives do not establish correctness of a surrounding synchronization protocol or arbitrary device access.

## Source D65

[TinyGo embedded inline assembly](https://tinygo.org/docs/concepts/compiler-internals/inline-assembly/)

Inspected: Rolling TinyGo implementation documentation, page dated 2022: unstable Asm/AsmFull, named integer operands and CGo C-assembly alternative with constraints.

Limits: Compiler/provider-specific and limited operand support; not a Go language-standard inline-assembly facility.

## Source D66

[TinyGo volatile hardware accesses](https://pkg.go.dev/github.com/tinygo-org/tinygo/src/runtime/volatile)

Inspected: TinyGo v0.41.1 displayed: compiler-built-in volatile loads/stores, register wrappers, ordering relative to volatile/nonvolatile operations and non-atomic warning.

Limits: Do not transfer these semantics to the main Go compiler; access widths remain target-dependent.

## Source D67

[TinyGo freestanding board example](https://tinygo.org/docs/tutorials/blinky/)

Inspected: Rolling tutorial: actual machine.LED/time example, flashing a supported microcontroller board and board-specific machine facilities.

Limits: Concrete compiler/board route, not blanket Go1.27 language/library compatibility or absence of TinyGo runtime services.

## Source D68

[Go structured causal errors](https://pkg.go.dev/errors)

Inspected: go1.27.1: Unwrap error/tree, fmt.Errorf %w, Is/As traversal and Join.

Limits: Plain New stores only text; preservation requires deliberate wrapping.

## Source D69

[mo option, result and future APIs](https://pkg.go.dev/github.com/samber/mo)

Inspected: Retrieved package page displays v1.17.0: Some/None and Option.FlatMap; Result Ok/Err/TupleToResult/FlatMap; Future NewFuture/Then/Catch/Collect.

Limits: Versioned third-party value abstractions; Result uses open error, and Future waiting does not prove cancellation of producers.

## Source D70

[Kont explicit effect resumption](https://github.com/hayabusa-cloud/kont)

Inspected: Rolling README inspected 2026-10-04, Go 1.26+ requirement: Shift/Reset, Step/StepExpr, one-shot Suspension.Resume, State/Reader/Writer/Error handlers.

Limits: Raw continuations can be multi-shot; only Suspension is one-shot. No whole-Go effect checking or inspected failure-site restart protocol.

## Source D71

[Effect-golang declared carrier model](https://github.com/mbauer83/effect-golang)

Inspected: Rolling README inspected 2026-10-04, Go 1.27+ requirement: Effect[R,E,A], Product/Either composition, cancellation/defects separate from E.

Limits: Linked core/composition documents failed both GitHub and raw retrieval. No qualified generic forwarding construction from this README alone.

## Source D72

[Go traversal-resistant authority handle](https://go.dev/blog/osroot)

Inspected: Official 2025-03-12 Go 1.24 article: OpenRoot/Root.Open concrete example and Unix, Windows, WASI, js and Plan 9 limitations.

Limits: Historical API contract, not current performance data; mount traversal and js/WASI constraints remain, ambient os APIs still exist.

## Source D73

[Go Flow Levee static taint analysis](https://github.com/google/go-flow-levee)

Inspected: Rolling README inspected 2026-10-04: configured source/sink/sanitizer analysis, SSA/pointer propagation and acknowledged false positives/negatives.

Limits: A static-analysis tool, not a noninterference proof or supported Google product.

## Source D74

[Go errgroup task joining](https://pkg.go.dev/golang.org/x/sync/errgroup)

Inspected: Retrieved v0.23.0: WithContext, Go, Wait, SetLimit and MD5All pipeline with wait-before-return.

Limits: External first-party x/sync module, not language-enforced lexical joining; cancellation requires cooperating tasks.

## Source D75

[Go immediate process exit](https://pkg.go.dev/os)

Inspected: go1.27.1: Exit causes immediate termination with status and does not run deferred functions.

Limits: Separate from panic/recover and ordinary error returns.

## Source D76

[GoAkt mailbox actors](https://pkg.go.dev/github.com/tochemey/goakt/v3/actor)

Inspected: GoAkt v3.14.0: Actor PreStart/Receive/PostStop, ReceiveContext one-at-a-time mailbox order, private fields and runtime context lifetime.

Limits: Private-field discipline does not prevent aliases shared by user code; optional actor runtime, not Go isolation typing.

## Source D77

[Go remote procedure calls](https://pkg.go.dev/net/rpc)

Inspected: Go1.27.1: registered exported methods, network Client.Call/Go, remote ServerError and ErrShutdown.

Limits: Frozen standard-library API; no distributed transaction, deduplication or cancellation guarantee inferred.

## Source D78

[Go parallel collection provider](https://pkg.go.dev/github.com/samber/lo/parallel)

Inspected: lo v1.53.0: Map/ForEach/GroupBy/PartitionBy/Times parallel callbacks and result-order contracts.

Limits: Callbacks remain responsible for synchronization; no source-backed fixed worker/memory budget asserted.

## Source D79

[Go STM transaction protocol](https://pkg.go.dev/github.com/cpaybcho/go-stm)

Inspected: go-stm v0.5.0: Var, Atomically, Retry, Select, panic rollback and pointer/slice side-effect counterexamples.

Limits: Package examples retain older signatures; use current signatures. Copying immutable values costs work; arbitrary side effects are not rolled back.

## Source D80

[Suture failure supervision](https://pkg.go.dev/github.com/thejerf/suture/v4)

Inspected: Suture v4.0.6: Service.Serve, child supervisors, error/panic restart, Spec decay/threshold/backoff/timeout, termination propagation and stop reports.

Limits: Context cancellation is cooperative; timeout can leave an uncooperative service running, not forcibly killed.

## Source D81

[Temporal durable workflow history](https://docs.temporal.io/workflow-execution)

Inspected: Rolling Temporal docs: workflow persistence, recovery/replay against event history and Go SDK replay link.

Limits: Requires Temporal server/storage and deterministic workflow protocol, not arbitrary Go process snapshots.

## Source D82

[Temporal Go deterministic workflow API](https://pkg.go.dev/go.temporal.io/sdk/workflow)

Inspected: Rolling Go SDK API inspected 2026-10-04: deterministic replacement APIs, SideEffect broken/correct examples, ContinueAsNew and history limits.

Limits: SideEffect result recording is not transactional external-effect execution; new-run version-upgrade option is experimental.

## Source D83

[Temporal Go versioned replay](https://docs.temporal.io/develop/go/workflows/versioning)

Inspected: Rolling Go guide: GetVersion change markers, min/max-supported versions, retained-history compatibility and failure of unsupported old versions.

Limits: Version branches preserve compatible histories; does not automatically transform arbitrary heap layouts.

## Source D84

[Temporal workflow identity enforcement](https://docs.temporal.io/workflow-execution/workflowid-runid)

Inspected: Rolling docs: namespace/open-workflow uniqueness, conflict policy, closed-execution reuse defaults, Reject Duplicate and retention.

Limits: Default permits reuse after closure; configured duplicate rejection is bounded by retained history and does not deduplicate arbitrary activities.

## Source D85

[Go controller reconciliation](https://pkg.go.dev/sigs.k8s.io/controller-runtime/pkg/reconcile)

Inspected: controller-runtime v0.25.2: level-based Reconciler, desired-five/actual-one replica construction, Result requeue and API/cache state.

Limits: Concrete Kubernetes state-repair pattern; permissions, stale caches and persistent failures remain, no stabilization proof.

## Source D86

[Go source generation workflow](https://go.dev/blog/generate)

Inspected: Official 2014 Go1.4 design article: explicit go generate, no automatic build integration/dependency analysis, stringer and goyacc examples.

Limits: Historical mechanism revalidated with current cmd/go and current stringer API; not language macros.

## Source D87

[Go build constraints and generator commands](https://pkg.go.dev/cmd/go)

Inspected: Go1.27.1 command docs: Generate Go files by processing source and Build constraints including go:build, target filenames and purego caveat.

Limits: go:generate executes external commands with host authority unless separately isolated.

## Source D88

[BuildKit restricted build networking](https://docs.docker.com/reference/dockerfile/)

Inspected: Rolling Dockerfile reference: RUN --network=none, process-isolated loopback, default networking and security sandbox/insecure entitlements.

Limits: Applied to a Go generator/build command as host tooling; no claim that this alone removes file access or subprocess creation.

## Source D89

[Go compiler constant resource checks](https://go.dev/src/cmd/compile/internal/types2/const.go)

Inspected: Rolling official compiler implementation: representable typed constants, untyped integer precision512 and constant-string maxLen2e9 overflow checks.

Limits: Implementation limits, not a specified general compile-time fuel budget; external generators are separate processes.

## Source D90

[Stringer type-driven derivation](https://pkg.go.dev/golang.org/x/tools/cmd/stringer)

Inspected: Current x/tools stringer API: integer type/constant input, generated String method, duplicate-value name rule and explicit go generate.

Limits: External first-party tooling; narrow derivation, not built-in arbitrary trait derivation.

## Source D91

[Genny concrete source substitution](https://github.com/cheekybits/genny)

Inspected: Historical upstream README inspected 2026-10-04: generic.Type template, type/name/comment replacement and go:generate queue example.

Limits: Pre-generics tool claim is historical, not a statement that current Go lacks generics; no hygienic-binding contract established.

## Source D92

[Gomacro syntax transformation alternative](https://github.com/cosmos72/gomacro)

Inspected: Rolling README: Go AST-input/output macros run before interpreter compilation, quasiquotation, native file/network authority and import limitations.

Limits: Go-compatible interpreter extension, not standard Go compiler syntax; inspected README does not establish hygienic binding preservation.

## Source D93

[Expr staged and dynamic expressions](https://pkg.go.dev/github.com/expr-lang/expr)

Inspected: Rendered Expr v1.17.8 API (not latest): Compile/Run example, Env typechecking, Function, DisableAllBuiltins, MaxNodes with zero disabling budget.

Limits: Embedded expression DSL, not arbitrary Go; host-exposed functions/methods are authority and effects outside pure-expression marketing claims.

## Source D94

[Go JSON metadata contract](https://pkg.go.dev/encoding/json)

Inspected: Go1.27.1: Marshal struct-field tags, exported-field selection/omission, unsupported-type errors and decoder unknown-field policy.

Limits: Reflection schema convention, not automatically emitted JSON Schema or arbitrary private-field serialization.

## Source D95

[Gopls incomplete return feedback](https://pkg.go.dev/golang.org/x/tools/gopls/internal/analysis/fillreturns)

Inspected: gopls v0.23.0: missing return operand diagnostic, typed zero-value suggested fix, RunDespiteErrors and MatchingIdents.

Limits: Internal first-party analyzer, not a stable public API or executable/resumable hole semantics.

## Source D96

[Go live object migration example](https://github.com/edwingeng/live)

Inspected: Rolling upstream README inspected 2026-10-04: Usage wraps questInfo1 then unwraps into questInfo2, preserving the new Desc field's initialized value; Unsupported Types and live tag exception.

Limits: Concrete provider conversion for hot-reload data, not automatic arbitrary heap or active-frame migration; no current toolchain compatibility or runtime qualification claimed.

## Source D97

[Go errors package (2026-10-12 view)](https://pkg.go.dev/errors)

Inspected: Displayed go1.27.2: As/Is/Unwrap (go1.13), Join (go1.20), AsType[E error]\(err error) (E, bool) added in go1.26.0, ErrUnsupported.

Limits: API index and doc openings; no execution.

## Source D98

[Go 1.26 release notes](https://go.dev/doc/go1.26)

Inspected: Language: new(expr) and lifted restriction on a generic type referring to itself in its type parameter list (Adder[A Adder[A]]); errors.AsType; Green Tea GC default.

Limits: Release summary; spec remains normative.

## Source D99

[Go generic methods proposal #77273](https://github.com/golang/go/issues/77273)

Inspected: Closed 2026-05-26 as implemented (Proposal-Accepted, Go1.27): concrete methods may declare type parameters; interface methods unchanged; a generic concrete method does not satisfy an interface method.

Limits: Design record; the go1.27 specification Method declarations section was read separately.
