# Clojure detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/clojure.md) · [Detail owner](../details/clojure.json)

Reviewed: 2026-10-12 UTC. Scope: Clojure 1.12 rolling reference and 1.12.4 implementation files for existing claims; current stable is 1.12.6 (2026-09-02) and 1.13.0-alpha9 is in development; JVM host facilities retain separate contracts.

Core special forms, core-library macros and Java interop are distinguished. Lists are qualified from representation code, not the name List. 2026-10-12 check: confirmed stable 1.12.6 and 1.13.0-alpha9 (D165-D167); 1.12.4-sourced claims stay scoped to that version; spot-checked F12 protocol claims against S5 and F04 comparator/key claims against D14 (consistent; the special-forms page could not be refetched because of a rate limit); the 10 remaining priority unknowns were left open; 1.13 alpha changes (checked destructuring keys, array-map threshold 64) are not yet stable and were not claimed; no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | absent | In Clojure/JVM, ordinary let locals and function parameters cannot be assigned with set!; mutable reference objects and thread-bound/global Vars are different identities, not reassignment of a named local binding. | [S3](../profiles/clojure.md#source-s3), [D3](#source-d3) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | A let local keeps its bound value; a referenced Java object or reference identity may still change. recur supplies new iteration bindings rather than general-purpose assignment to an existing local. | [S3](../profiles/clojure.md#source-s3) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | Unqualified symbols resolve against local lexical bindings before namespace mappings; closures retain enclosing bindings, not a caller's same-named local. Unresolvable symbols are errors. | [D4](#source-d4), [D7](#source-d7) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | language | A JVM Var marked ^:dynamic can receive a thread-local binding visible through called functions; selected concurrency APIs convey bindings. Ordinary locals remain lexical. CLJS has similar binding syntax but no reified runtime Vars or JVM thread-binding contract. | [D3](#source-d3), [D8](#source-d8) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | Inner lexical locals may shadow outer locals or namespace Vars; let initializers are sequential and see earlier bindings. The old outer binding remains unchanged; qualified Var access is distinct from lookup of an unqualified local. | [S3](../profiles/clojure.md#source-s3), [D4](#source-d4) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | partial | Each let binding requires an initializer, and unresolved local symbols are rejected; a branch supplies its expression value (possibly nil). This is not a general definite-assignment proof: def may create an unbound Var, whose dereference yields the documented Unbound object rather than a universal initialization error. | [S3](../profiles/clojure.md#source-s3), [D3](#source-d3), [D4](#source-d4) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | A ^:const Var naming a number/string can be read at compile time and inlined, unlike an ordinary immutable let value. Previously compiled clients can retain the old value after redefinition or dynamic binding; this is not universal deep immutability. CLJS :const has a separately documented EDN-valued scope. | [D3](#source-d3), [D8](#source-d8) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | if evaluates and returns only the selected branch; nil and the singular false value are false, and omitted else yields nil. cond/when-style core macros build on these expression semantics. | [S3](../profiles/clojure.md#source-s3), [D6](#source-d6) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | standard_library | Core and/or macros evaluate left-to-right, stop once nil/false or a truthy result determines the answer, and return that operand value. Empty and is true; empty or is nil. Unevaluated branches contribute no effects. | [D5](#source-d5) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | fn binds parameters and returns the last body expression through implicit do; direct calls invoke the resulting function. Distinct fixed arities and at most one rest overload are supported; defn is a macro, not a separate function calling mechanism. | [S3](../profiles/clojure.md#source-s3), [D4](#source-d4) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | absent | The inspected core fn/do model has no dedicated normal return from the middle of a body: its result is the final expression's value. Branching can select that result; throw exits exceptionally and runs surrounding finally, which must not be described as ordinary early return. This absence is scoped to core forms, not all macros. | [S3](../profiles/clojure.md#source-s3), [D6](#source-d6) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | A named fn may call itself; core letfn makes all function names visible across their definitions for mutual recursion. Ordinary calls consume JVM stack; recur only targets the nearest recursion point, while trampoline provides a separate thunk-return protocol. | [S3](../profiles/clojure.md#source-s3), [D5](#source-d5), [D7](#source-d7) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | language | JVM set! on a valid thread-bound Var sets its current thread binding and returns the supplied value inside an expression; setting its root that way is an error. This does not make immutable locals assignable, and CLJS runtime Var rules differ. | [D3](#source-d3), [D8](#source-d8) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | language | Ordinary call operator and operands and vector elements evaluate left-to-right; map/set entries and metadata maps have undefined evaluation order. let initializers are sequential; special forms and macros control their own evaluation. CLJS documents the same evaluation model, not identical host effects. | [D4](#source-d4), [S3](../profiles/clojure.md#source-s3), [D8](#source-d8) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | standard_library | The core while macro tests before each iteration, performs its body only when truthy, and expands through loop/when/recur; it allows zero iterations and returns nil. Exceptions propagate rather than becoming loop results. | [D5](#source-d5) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | partial | Core trampoline invokes its function before inspecting the returned value: a returned function is called again, otherwise that value ends iteration. This is a documented post-call continuation protocol, not a Boolean do-while form; returning a function as final data requires wrapping it. | [D5](#source-d5) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | standard_library | Core dotimes evaluates its bound once, coerces it with long, and visits 0 through bound-1; a nonpositive resulting bound runs no body. The fixed JVM implementation is not an arbitrary-precision range promise, and conversion failures/large iteration costs remain relevant. | [D5](#source-d5) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | standard_library | Core for is a lazy sequence comprehension and doseq is eager side-effect traversal returning nil; multiple bindings nest. The 1.12.4 for implementation can evaluate a chunk of body results before a consumer requests all of them, so one consumed result does not imply one effect. | [D5](#source-d5), [D6](#source-d6) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | standard_library | while with a constantly true test repeats through the documented macro's loop/recur expansion without a natural exhaustion point; termination needs an exceptional escape or a changed condition. Bounded recur stack does not bound heap use or effects. | [D5](#source-d5) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | The documented loop/recur example stops by selecting a non-recur result branch; there is no separate break keyword. In core for/doseq, :while can stop the current binding traversal, not necessarily an outer generator; an exception is a different exit with finally obligations. | [D6](#source-d6), [S3](../profiles/clojure.md#source-s3), [D5](#source-d5) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | A tail-position recur transfers to the nearest recursion point with new binding values, omitting other branch work. It must have matching arity and cannot have following work in the same tail path; for/doseq :when instead filters candidates. | [S3](../profiles/clojure.md#source-s3), [D5](#source-d5), [D7](#source-d7) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | absent | Core recur can target only the nearest loop/function recursion point, not a specifically named outer loop, and the inspected core loop/comprehension syntax supplies no labeled break. Explicit result propagation or exceptional unwinding is a distinct construction, not a native outer-label exit. | [D7](#source-d7), [S3](../profiles/clojure.md#source-s3), [D5](#source-d5) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | language | loop yields the value of its terminating non-recur branch, as in the documented accumulator example. There is no break-with-value keyword; while and doseq return nil and for returns a lazy sequence, so their result contracts must not be conflated. | [S3](../profiles/clojure.md#source-s3), [D6](#source-d6), [D5](#source-d5) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | partial | The compiler checks tail-position recur and implements it without stack growth; ordinary self/mutual calls have no general tail-call guarantee on the JVM. Core trampoline dispatches returned thunks through recur, a different API with allocation/retention costs rather than general call-site TCO. | [S3](../profiles/clojure.md#source-s3), [D5](#source-d5), [D7](#source-d7) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | standard_library | for/doseq support multiple nested generator bindings with inner collections dependent on outer values; explicit loop forms can also nest. recur selects the nearest point and :while belongs to its current generator, so independent lexical bindings do not imply arbitrary named outer exits. | [D5](#source-d5), [D6](#source-d6), [D7](#source-d7) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | absent | The inspected core loop/while/for/doseq forms provide no exhaustion-only else clause; comprehension modifiers are :let, :when and :while. A program can explicitly return a status and branch, while try/finally runs on normal and exceptional exit and is not a loop-else substitute. | [D5](#source-d5), [S3](../profiles/clojure.md#source-s3) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | Core function pre/post assertions and clojure.spec.alpha instrumentation/generated testing were both inspected. Neither establishes a supplied mechanism checking loop invariants plus progress: assertions can be elided, instrumentation checks arguments, and generated cases are not induction. Before B4/B6 use, inspect a named versioned loop checker with variant and false-proof controls. | [S3](../profiles/clojure.md#source-s3), [D5](#source-d5), [D9](#source-d9) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | absent | Core loop/recur transfers only to a fixed nearest recursion point with arity and tail-position checks; the inspected special-form inventory supplies no arbitrary source-label goto. Macro/host extensions are outside this negative scope; this is not a claim about every JVM bytecode facility. | [S3](../profiles/clojure.md#source-s3), [D7](#source-d7) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | defrecord declares a JVM record with named immutable fields, constructors and persistent map operations. Fields can hold mutable objects; assoc preserves record behavior while supporting extension keys. deftype has different map and mutable-field rules. | [D10](#source-d10) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | standard_library | Persistent vectors provide heterogeneous positional products; clojure.spec.alpha/tuple can validate an exact-length vector with per-position predicates. This is library/runtime validation, not a built-in statically typed tuple declaration. | [S2](../profiles/clojure.md#source-s2), [D9](#source-d9) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | partial | clojure.spec.alpha s/or conforms alternatives with separately checked payloads into tagged results; multi-spec validates open tagged maps. These are runtime library specifications, not closed native ADTs with statically checked payload types or exhaustive dispatch. | [D9](#source-d9) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | partial | A named spec can use a finite set of keyword alternatives as its predicate. This declares and checks an allowed value set at runtime, not a new nominal enum type, implicit validation on assignment or a static exhaustive match universe. | [D9](#source-d9) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Binding vectors/maps support nested destructuring and rest bindings. Sequential missing positions bind nil and extras can be ignored; decomposition is not structural validation or case selection. | [D11](#source-d11) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | partial | The separately depended-on first-party core.match contribution supplies ordered structural vector/sequence/map matching. It is not clojure.core syntax; inspected wiki behavior is bounded separately from the README's 1.1.1 artifact and is not a release-tested claim. | [D12](#source-d12), [D13](#source-d13) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | unknown | core.match's structural-pattern documentation and spec's runtime alternative checking were inspected; no inspected contract establishes static missing-case checking for a closed alternative family. A diagnostics route was unavailable. Inspect versioned compiler diagnostics with an omitted case before treating either as a static coverage gate. | [D12](#source-d12), [D13](#source-d13), [D9](#source-d9) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | partial | core.match :guard restricts a matched pattern by predicates. It is a contributed matching facility, not a guard of ordinary destructuring; predicate effects and evaluation counts are not qualified by this wiki-level evidence. | [D12](#source-d12), [D13](#source-d13) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | standard_library | PersistentList has final first/rest/count fields and a rest link of its own family. cons constructs a new head pointing at the prior list; recursive representation is established by 1.12.4 source, not the List name alone. | [D2](#source-d2) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | standard_library | assoc on a defrecord reconstructs persistent record/map content with selected keys changed, preserving the previous value. It is shallow: unchanged object references remain shared. Record fields are not writable through this operation. | [D10](#source-d10), [S2](../profiles/clojure.md#source-s2) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | partial | core.match :or combines alternatives; the inspected red-black-tree example binds corresponding names across alternatives for one body. This is a concrete contributed-library pattern, not a promise that arbitrary inconsistent bindings or every backend version are accepted. | [D12](#source-d12), [D13](#source-d13) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | constructible | The core.match overview implements IMatchLookup for java.util.Date so map patterns compute year/month/day through val-at*. This inspected extension is a JVM computed-view construction. The separate historical function-application proposal is not treated as an implemented language feature. | [D12](#source-d12), [S8](../profiles/clojure.md#source-s8) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | standard_library | make-array and primitive-array helpers expose fixed-extent JVM arrays, with aget/aset/alength operations. Indexing and element conversion obey host rules; these mutable arrays are not persistent vectors and the claim does not transfer to ClojureScript. | [D1](#source-d1), [S8](../profiles/clojure.md#source-s8) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | partial | Core persistent vectors are indexed trees with log32(N) access and append producing new versions, not mutable contiguous growable buffers. Transients support scoped updates with alias invalidation after persistent!; they still do not supply a contiguous-array growth/invalidation contract. | [S2](../profiles/clojure.md#source-s2), [D15](#source-d15) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | standard_library | subvec is an O(1) shared view without trimming the backing vector. Old persistent values remain valid, but a small view can retain a large parent; shared element objects are not copied. | [D1](#source-d1) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | platform_api | On the JVM, make-array accepts multiple dimensions and aget/aset can follow nested arrays. This supplies per-axis extent/indexing through Java arrays, not a rectangular tensor type with enforced global shape; nested arrays can be replaced independently. | [D1](#source-d1), [S8](../profiles/clojure.md#source-s8) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | standard_library | PersistentList 1.12.4 stores a first element, rest PersistentList link and cached count. cons allocates a new head sharing the prior tail; next/pop return tail structure rather than mutating it. | [D2](#source-d2) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | platform_api | Java SE 21 LinkedList is explicitly doubly linked and available through JVM interop. Iterators traverse in both directions; indexed lookup walks from the nearer end. Its mutability and fail-fast rules are not those of Clojure persistent lists. | [D16](#source-d16), [S8](../profiles/clojure.md#source-s8) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | deftype mutable fields and Java LinkedList's internal linked representation were inspected, but neither establishes an inspected user-embedded hook implementation with unlink/ownership/lifetime obligations. A package search produced no sufficient witness. Inspect a concrete intrusive provider and deletion protocol before accepting this capability. | [D10](#source-d10), [D16](#source-d16) |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | standard_library | PersistentList cons preserves old tail nodes; core vectors/maps also document structural sharing. Persistence protects collection structure, not mutable referents. Transient operations must capture their returned value, remain single-threaded and stop after persistent!. | [D2](#source-d2), [S2](../profiles/clojure.md#source-s2), [D15](#source-d15) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | Core hash maps provide persistent associative lookup with documented log32(N) trie-style operation costs. Equality and hash behavior must agree; mutable host keys can undermine assumptions. An array-map can change representation as it grows, so its small-map iteration order is not a general hash-map contract. | [S2](../profiles/clojure.md#source-s2) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | standard_library | sorted-map/sorted-map-by supply persistent key-ordered maps with logarithmic lookup and comparator-defined equality. A comparator returning zero can collapse distinct keys; heterogeneous incomparable keys or inconsistent/NaN ordering are not repaired automatically. | [S2](../profiles/clojure.md#source-s2), [D14](#source-d14) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | Core persistent hash sets use equality/hashing; sorted sets use ordering and comparator zero for key equivalence. They are not bags: a comparator equating distinct values can discard the distinction. Iteration of an ordinary hash set is not insertion order. | [S2](../profiles/clojure.md#source-s2), [D14](#source-d14) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | platform_api | JDK 21 ArrayDeque supports insertion/removal at both ends of a mutable resizable array. Most operations are amortized O(1), with documented linear exceptions; nulls are prohibited, growth is resource-limited and the class is not synchronized. JVM interop is not native persistent deque syntax. | [D17](#source-d17), [S8](../profiles/clojure.md#source-s8) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | platform_api | JDK 21 PriorityQueue is a mutable heap: offer/poll are logarithmic, peek constant, arbitrary tied minima allowed. Nulls are rejected; incompatible comparison can fail. Iteration is not priority order, capacity growth policy is unspecified and concurrency requires external coordination. | [D18](#source-d18), [S8](../profiles/clojure.md#source-s8) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | standard_library | Core nth throws out of bounds unless a not-found result is supplied; get returns nil/default instead. JVM array helpers preserve host checks. These contracts differ from treating every sequence access as unchecked or from using nil to prove an element existed. | [D5](#source-d5), [S8](../profiles/clojure.md#source-s8) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | standard_library | Persistent updates preserve old versions; transient use after persistent! is invalid. Host LinkedList/ArrayDeque iterators instead attempt fail-fast detection of structural changes, expressly without a guarantee under unsynchronized concurrency. No single invalidation rule covers all Clojure-accessible collections. | [D15](#source-d15), [D16](#source-d16), [D17](#source-d17), [S2](../profiles/clojure.md#source-s2) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | repeat reuses one value; repeatedly lazily invokes a function. Neither clones mutable referents, and realization determines when repeated computations occur. | [D5](#source-d5) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | platform_api | JDK Arrays.sort mutates JVM array input. Object sorting is stable and may allocate up to N/2 temporary references; comparator/type errors can occur and the contract promises no rollback. Primitive overloads use different algorithms. | [D19](#source-d19), [S8](../profiles/clojure.md#source-s8) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | Core sort is stable and materializes an array; persistent input is not changed, but Java-array input may be mutated. Callback effects remain external. | [D5](#source-d5) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | Core sort is documented stable. Its JVM object-array implementation preserves equal elements' order under a valid comparator; primitive Arrays.sort overloads are a separate contract. | [D5](#source-d5), [D19](#source-d19) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | unknown | Core sort is stable; JDK primitive Arrays.sort documents Dual-Pivot Quicksort and time behavior. Those inspected routes do not establish one usable API's equal-key reordering and workspace contract for distinguishable records. A named fixed-version unstable implementation is needed before asserting that tradeoff. | [D19](#source-d19), [D14](#source-d14) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | standard_library | sort-by computes keys inside comparisons, not once per item. The comparator guide's decorate-sort-undecorate alternative caches extraction with extra storage. | [D5](#source-d5), [D14](#source-d14) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | Comparison must consistently order the admitted domain. Clojure can adapt boolean comparators by checking the reverse order too. The official NaN counterexample can misorder or throw; <= is not a valid strict boolean comparator. Stateful comparison has no fixed invocation count. | [D14](#source-d14) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | some scans to the first truthy predicate result, else nil; it does not return a false/nil matching value without wrapping it. | [D5](#source-d5) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | platform_api | JDK Arrays.binarySearch on sorted arrays uses the same ordering as sorting. Unsorted input has undefined results; duplicates may yield any matching index. Absence encodes -(insertion point + 1), and invalid ranges fail. This logarithmic-search host API is distinct from scanning a seq. | [D19](#source-d19), [S8](../profiles/clojure.md#source-s8) |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | standard_library | subseq/rsubseq accept strict/inclusive bounds on sorted collections, including missing keys. Results are key ranges, not duplicate-array insertion indexes; comparator equivalence merges keys. | [D5](#source-d5), [S2](../profiles/clojure.md#source-s2) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | standard_library | group-by with a predicate produces truth-value buckets whose vectors retain encounter order. It allocates, does not rearrange input, and invokes the classifier per input. | [D5](#source-d5) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | third_party | Apache Commons Numbers Arrays 1.3 Selection selects array indexes without fully sorting the remainder. Single-index adaptive quickselect has a documented linear worst-case bound; multiple indexes use different fallback rules. It mutates input and may mutate supplied index arrays; Double.compare defines NaN/signed-zero order. JVM-only interop, not core syntax. | [D20](#source-d20), [S8](../profiles/clojure.md#source-s8) |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | standard_library | distinct lazily retains first global representatives using a growing seen set; dedupe removes adjacent equal runs. Equality policy determines survival. | [D5](#source-d5) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | standard_library | On Clojure/JVM, byte-array supplies mutable signed-byte storage, separate from immutable Java String text. All 256 bit patterns are representable; signed element interpretation is not a character encoding. This is not a persistent byte-string type. | [D1](#source-d1), [D34](#source-d34) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | partial | Clojure/JVM strings are immutable Java UTF-16 sequences; they can contain unpaired surrogates, so well-formed Unicode scalar text is not guaranteed. ClojureScript uses host JavaScript strings and is a distinct backend scope. | [S2](../profiles/clojure.md#source-s2), [D21](#source-d21), [D8](#source-d8) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | partial | String.codePoints() combines valid surrogate pairs and traverses supplementary characters, unlike seq/char unit traversal. It also passes unpaired surrogates through as integers. Thus scalar-only traversal requires validated/repaired input; code-point iteration alone does not establish that invariant. | [D21](#source-d21), [D30](#source-d30) |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | platform_api | Java 21 Pattern supplies \X and \b{g} extended-grapheme matching, with JDK Character data version 15.0. Match offsets remain UTF-16 indices. This host-engine scope is not a universal Clojure/CLJS or later-JDK segmentation guarantee. | [D23](#source-d23), [D22](#source-d22), [D21](#source-d21) |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | platform_api | JDK 21 Normalizer.normalize/isNormalized explicitly select NFC, NFD, NFKC or NFKD. Java String storage and ordinary comparison do not imply normalization; normalization is a separate host operation with allocation/resource costs. | [D24](#source-d24), [D21](#source-d21) |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | partial | The separately supplied core.incubator clojure.core.strint/<< macro expands embedded ~{} values and ~() calls into str. Its documentation is labelled 0.1.5 in development: this is a documented contrib mechanism, not adoption into Clojure core or a verified CLJS facility. Embedded expressions retain effects/failures. | [D25](#source-d25) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | standard_library | clojure.core/format delegates to String.format/Formatter: width, type-specific precision and conversions are explicit; invalid flags/types/ranges throw IllegalFormatException subclasses. Core format uses host default locale, while Java's locale overload can pin it. Formatting is not locale-neutral serialization; huge legal widths can exhaust memory. | [D5](#source-d5), [D27](#source-d27), [D21](#source-d21) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | standard_library | Clojure/JVM regex values use Java Pattern. Java 21 specifies NFA matching with ordered alternation, backreferences and Unicode options, but excludes Perl embedded code and conditionals. No universal linear-time or timeout contract is established; pattern/input resource limits require separate qualification. | [D1](#source-d1), [D23](#source-d23) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | platform_api | Java 21 ByteBuffer exposes byte-indexed primitive get/put, explicit order (initially BIG_ENDIAN), and position/limit capacity checks. Insufficient relative input/output throws BufferUnderflowException/BufferOverflowException; typed views such as asIntBuffer/asCharBuffer alias storage and retain the original order at creation. In contrast, ByteBuffer.slice(), duplicate() and asReadOnlyBuffer() initialize BIG_ENDIAN. Direct buffers may have off-heap allocation costs. Layout is not inferred from Clojure values. | [D28](#source-d28) |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | standard_library | Clojure/JVM subs follows Java substring: UTF-16-unit start inclusive/end exclusive, with invalid bounds/order rejected. A boundary may split a surrogate pair or grapheme. The String API does not promise zero-copy slicing or storage independence. | [D1](#source-d1), [D21](#source-d21) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | clojure.string/index-of returns the first literal UTF-16-unit index or nil, adapting Java's -1. It does not normalize or collate. Optional from-index inherits host search behavior rather than substring's strict bounds contract. | [D26](#source-d26), [D21](#source-d21) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | standard_library | clojure.string/split eagerly returns a vector using a regex separator; default limit 0 drops trailing empties, negative limit preserves them, positive limit caps pieces. join constructs a String with the selected separator and stringifies elements. Delimiters are not retained; result allocation and regex work remain costs. | [D26](#source-d26) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | standard_library | parse-long is decimal and returns nil for malformed/out-of-range strings; nonstrings throw. Long.parseLong adds explicit radix 2..36. parse-double uses Java grammar, permits NaN/infinity and can round overflow to infinity, underflow to zero. These are locale-neutral; Double.toString/valueOf preserve representable numeric value, not original spelling/NaN payload or arbitrary format precision. | [D5](#source-d5), [D37](#source-d37), [D38](#source-d38) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | partial | JDK 21 Collator.getInstance(Locale.US), for example, orders by named locale with configurable strength/decomposition; CollationKeys from different collators cannot be compared. This establishes host collation, not a pinned locale-data version. Reproducible replay needs a selected provider/data release and comparator configuration; CLJS is unqualified. | [D29](#source-d29) |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | platform_api | Named JDK Charset decoders/encoders distinguish malformed input from unmappable characters and expose REPORT, REPLACE or IGNORE; default is REPORT. Stateful buffer APIs return progress/error status and require finalization. Encoder malformed UTF-16 includes unpaired surrogates. Replacement-based convenience conversion must not be treated as validation; instances are not thread safe. | [D30](#source-d30), [D31](#source-d31) |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | platform_api | Java 21 Base64 offers Basic/URL variants rejecting nonalphabet data and MIME decoding that skips it. Decoder accepts omitted final padding for two/three-character units but rejects incorrect present padding. Array decode allocates bytes; malformed input throws IllegalArgumentException (stream reads use IOException), and allocation can fail. | [D32](#source-d32), [D33](#source-d33) |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | Clojure/JVM ordinary integral values use 64-bit long semantics, with explicit host byte/short/int/long representations of signed 8/16/32/64-bit two's-complement values. Literal/type and arithmetic promotion rules differ from Java source; this is not a ClojureScript fixed-width guarantee. | [S2](../profiles/clojure.md#source-s2), [D34](#source-d34), [D8](#source-d8) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | platform_api | Java 21 Long interprets a 64-bit long bit pattern as unsigned for compareUnsigned, divideUnsigned, remainderUnsigned and radix parsing/printing. This is a host API rather than a distinct unsigned Clojure scalar type; ordinary Clojure arithmetic/comparison remains its own signed/checked domain. | [D37](#source-d37) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | language | Clojure/JVM ordinary primitive integer arithmetic detects overflow with ArithmeticException; promoting +', -', *', inc' and dec' are separate choices. BigInt, floating and decimal dispatch are not the same fixed-width overflow policy, and explicit unchecked operations opt out. | [S2](../profiles/clojure.md#source-s2), [D5](#source-d5) |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | standard_library | Explicit unchecked-add/subtract/multiply on primitive long and their -int variants use low 64/32-bit Java results, respectively. The fixed source delegates to Numbers primitive operators. This is scoped to these operand/mode choices, not a claim that all boxed numeric dispatch or default arithmetic wraps. | [D5](#source-d5), [D36](#source-d36), [D34](#source-d34) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | third_party | Guava 33.4.8-jre LongMath.saturatedAdd/Subtract/Multiply and saturatedPow return Long.MIN_VALUE/MAX_VALUE when the exact result under/overflows. This is explicit signed-64-bit host-library saturation, not core arithmetic or a CLJS provider. | [D41](#source-d41) |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | language | Clojure/JVM BigInt and promoting operators extend beyond long width, with allocation and magnitude-dependent cost. Java BigInteger provides the backing large-integer domain but is not literally unbounded: Java 21 specifies a supported magnitude range and ArithmeticException beyond it, in addition to memory limits. CLJS lacks these numeric literals. | [S2](../profiles/clojure.md#source-s2), [D39](#source-d39), [D8](#source-d8) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | Clojure/JVM has Java binary64 Double and binary32 Float values; floating arithmetic generally promotes to double. Java 21 includes subnormals, signed zeros, infinities and NaNs. Floating exceptional values differ from checked integer/decimal failures; ClojureScript's JavaScript numeric representation is separately scoped. | [S2](../profiles/clojure.md#source-s2), [D34](#source-d34), [D8](#source-d8) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | language | M literals/BigDecimal provide arbitrary integer coefficient with signed-32-bit decimal scale. with-precision sets significant precision and rounding (default HALF_UP); unlimited/exact division of a nonterminating decimal throws ArithmeticException. Scale overflow may also fail; there are no BigDecimal NaN/infinity values. Storage/cost still grow, and CLJS does not support these literals. | [S2](../profiles/clojure.md#source-s2), [D5](#source-d5), [D40](#source-d40), [D8](#source-d8) |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | language | Clojure/JVM Ratio preserves exact BigInteger numerator/denominator for nonintegral division, reduced by gcd and normalized denominator sign in Numbers.divide. Zero denominator throws ArithmeticException; results with denominator +/-1 become integers. Precision is resource/provider bounded; mixing with floating values can lose exactness, and CLJS has no ratio literals. | [S2](../profiles/clojure.md#source-s2), [D36](#source-d36), [D39](#source-d39), [D8](#source-d8) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | third_party | Apache Commons Numbers Complex 1.3 exposes immutable Cartesian double components with add/multiply/divide, roots and transcendental operations. Results allocate values; documented C99 principal-branch/special-value rules return NaN/infinity rather than floating exception notifications. This host provider is not automatic integration into Clojure's exact numeric operators. | [D42](#source-d42) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | partial | JDK 21 incubator Vector API exposes byte/short/int/long/float/double lanes, masks, shuffles and species. Documented array multiplication handles partial tails explicitly. Acceleration requires suitable runtime/hardware and species shape is target dependent; an incubator module is not stable portable Clojure or CLJS SIMD, nor a speed guarantee. | [D43](#source-d43) |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | standard_library | Clojure 1.12.4 JVM bit-shift-left/right and unsigned-bit-shift-right lower to long shifts: negative/excessive counts use the low six bits, signed right extends sign and unsigned right fills zero. Numbers.bitOpsCast accepts primitive integer wrappers, rejecting BigInt/decimal values; BigInteger.shiftLeft is a different API with different count semantics. | [D36](#source-d36), [D35](#source-d35), [D39](#source-d39) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | standard_library | clojure.math (since 1.11) supplies Java-backed roots, powers, logarithms and trig. For example sqrt of a negative input and sin of infinity yield NaN. Java 21 Math specifies function-specific ulp/monotonicity limits, not uniform correctly-rounded or bit-identical cross-platform results. This is inexact floating computation, not exact Ratio arithmetic. | [D44](#source-d44), [D45](#source-d45) |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | third_party | Apache Commons Statistics Mean/Variance (APIs since 1.1; inspected rolling documentation) provide explicit empty NaN behavior. Variance defaults n-1 correction; setBiased(true) uses n, singleton finite variance is zero. Streaming and corrected array algorithms can differ in accuracy; count must stay below 2^63 without overflow checks. Not core Clojure, exact arithmetic or a resolved installed release. | [D46](#source-d46), [D47](#source-d47) |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | JVM Clojure fn expressions yield ordinary IFn objects that may be stored, passed and returned. invoke has arity-specific entry points; runtime invocation is not a static callable-effect or result-type proof. Other values can also implement IFn, so callable does not imply a closure. | [S3](../profiles/clojure.md#source-s3), [D4](#source-d4) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | fn can omit its name and can declare one or several distinct arities, with at most one variadic overload. Its body is compiled in the lexical parameter environment. The optional internal function name permits self-reference without a separate global declaration. | [S3](../profiles/clojure.md#source-s3) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | fn closes over lexical bindings; immutable locals retain their bound values, which may themselves reference mutable objects. Capturing a local value is distinct from ordinary Var lookup or thread-bound dynamic Vars. No automatic deep-copy or cross-thread safety guarantee follows. | [D7](#source-d7), [S3](../profiles/clojure.md#source-s3) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | standard_library | An immutable captured local can refer to an atom, as the official memoize construction demonstrates. swap! atomically replaces that atom's state but may retry the supplied function, which must be side-effect-free. Aliases share the same atom; independent atoms are not a multi-object transaction and mutable referents are not made deeply immutable. | [D50](#source-d50), [S3](../profiles/clojure.md#source-s3) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | The documented memoize returns a fn retaining its private atom after the enclosing call returns. JVM closures therefore can escape with captured references; collection of an unreachable environment is not deterministic closing of its resources. Retaining the closure can retain its cache, and concurrent memoized calls are not an exactly-once computation guarantee. | [D50](#source-d50), [D7](#source-d7) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | First-class IFn values support APIs such as map and partial that consume or return callables. The JVM evaluator invokes the supplied IFn with evaluated arguments; accepted arities and callback behavior are runtime matters. No static purity, consumption or totality guarantee is implied. | [S3](../profiles/clojure.md#source-s3), [D4](#source-d4), [D5](#source-d5) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | standard_library | clojure.core/partial returns a function prepending captured arguments to later arguments; its fixed 1.12.4 implementation supplies specialized small arities and an apply path. It does not execute the target until the resulting function is called; partial with just f returns f. Target arity/type failure is not removed. | [D5](#source-d5) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | No consumption-constrained callable type was established for the inspected JVM scope. The official 1.11.4 note explicitly calls ^:once a compiler hint permitting closed-over-field clearing, not an invocation guard; 1.12.4 lazy-seq uses that hint inside its wrapper. Ordinary fn/IFn and this optimization do not prove linear or exactly-once invocation. A concrete enforcing provider remains to be qualified. | [S3](../profiles/clojure.md#source-s3), [D5](#source-d5), [D57](#source-d57) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | constructible | cloroutine's complete shift/reset guide reifies a delimited continuation as a function and clones its captured coroutine per invocation, permitting repeated calls. Its lexical macro transformation cannot shift across arbitrary stack frames outside the reset block. This is an unpinned third-party construction, not native JVM stack capture; cloned frames do not establish deep copying of referenced mutable state. | [D52](#source-d52), [D54](#source-d54) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | standard_library | seq/first/rest expose ISeq traversal: first of nil is nil, and an exhausted rest has seq=nil; next can distinguish the end from an empty sequence. Seqs are persistent interfaces rather than mutable cursors, but seq on a Java Iterable is a possibly lazy single pass and arrays/iterators can expose backing mutation or ConcurrentModificationException. | [D48](#source-d48) |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | constructible | cloroutine's documented generator macro wraps cr, suspends at yield, and builds a lazy seq via gen-seq and a dynamically bound tail; an appended nil ends finite generation. The witness includes finite and infinite yields. Bare coroutines are unsynchronized mutable objects; this package construction is not native yield syntax or automatic abandoned-generator cleanup. | [D52](#source-d52), [D53](#source-d53) |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | standard_library | lazy-seq defers its body until seq is demanded and caches the resulting sequence. Composed map/filter/for may process chunks, so requesting one output need not run just one callback. Keeping an earlier head can retain realized data; lazy references to external readers or mutable iterators do not extend a safely managed resource scope. | [D5](#source-d5), [D48](#source-d48) |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | standard_library | for returns a lazy sequence with nested bindings, rightmost fastest, and :let/:when/:while modifiers. Its 1.12.4 implementation has a chunked inner path; effects can occur ahead of consumer demand. doseq is the effect-oriented alternative, not a result-producing lazy comprehension. Infinite sources still require an explicit consumer bound. | [D5](#source-d5) |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | constructible | The official core.async walkthrough constructs repeated suspended traversal with go/while and alts!: each step parks until a channel operation is ready, then resumes. This separately acquired first-party package is not an ISeq async-next extension. Closed drained channels yield nil, which the consumer must handle; the shown endless loop does not itself terminate on closure or cancel producers. | [D55](#source-d55), [D56](#source-d56) |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | partial | ISeq exhaustion/abandonment supplies no close protocol. with-open expands to nested try/finally closing acquired resources in reverse order, so consume a reader-backed lazy seq inside that scope rather than return it unrealized. core.async closing preserves queued data and can leave pending puts parked; stopping a consumer is not cancellation, and an abandoned go block need not resume to run cleanup. | [D5](#source-d5), [D48](#source-d48), [D55](#source-d55) |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | standard_library | Transducers compose transformations without intermediate aggregates; the documented filter/map transduce witness immediately reduces through one composed stack. sequence instead exposes incremental output and may realize chunks; eduction reruns transformations per reduction/iterator. Stateful reducing functions are process-local and unsafe to share indiscriminately. This is a library contract, not arbitrary lazy-pipeline JVM optimizer fusion. | [D49](#source-d49), [D5](#source-d5) |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | standard_library | Core map lazily transforms ordered corresponding elements, stopping at the shortest input; 1.12.4's single-collection path computes an entire available chunk into a buffer. Thus output order is specified but callback timing can run ahead. mapv eagerly builds a vector; transducer arity has a separate process-driven realization contract. No fixed allocation or callback rollback guarantee follows. | [D5](#source-d5), [D49](#source-d49) |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | standard_library | Core filter returns a lazy sequence in input order and requires a side-effect-free predicate. The fixed 1.12.4 chunk path visits an entire chunk and accumulates accepted elements, so first demand may test many inputs; a prefix without matches can require unbounded work. Its no-collection arity is a transducer with process-controlled demand. | [D5](#source-d5), [D49](#source-d49) |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | standard_library | Core reduce processes accumulated result then successive input elements; explicit init is returned unchanged on empty input, while no-init empty input calls f with zero arguments and a singleton bypasses f. reducers/fold may partition and combine in parallel, preserving element order but requiring suitable associative combination/identity; that is not left-associated floating-point equivalence. | [D5](#source-d5), [D51](#source-d51) |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | partial | The documented & map-destructuring convention accepts keyword/value options in any order, not arbitrary positional-parameter names. Since 1.11, an options map or trailing map can also supply them. Unknown keys are not automatically rejected and missing ordinary :keys bindings become nil; this is associative binding over rest data, not a distinct JVM calling convention. | [D11](#source-d11), [S3](../profiles/clojure.md#source-s3) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | partial | Associative :or defaults provide omitted-key values in the keyword/map convention. In fixed 1.12.4 destructure expands them as get's default argument, so the default expression is evaluated in the invocation's lexical binding context even when the key exists; a present nil is retained. Multiple arities are separate overloads, not automatic positional-default declarations. | [D5](#source-d5), [D4](#source-d4), [D11](#source-d11) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | language | One fn overload may use & rest-binding; extra arguments form a seq, or nil if none remain, and can be destructured. Ordinary values are dynamically checked by the function body/host operations, not a homogeneous rest element type. recur to that arity passes one rest-sequence argument rather than repacking extras. | [S3](../profiles/clojure.md#source-s3) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | standard_library | Core apply prepends explicit leading arguments to an existing final argument sequence and invokes f through IFn.applyTo. It does not recursively flatten nested values or bypass target arity checks. Supplying a lazy source may realize it while forming the call; unbounded sources do not acquire a finite-call or resource guarantee. | [D5](#source-d5) |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | partial | The scoped 1.12.4 fn grammar has positional/rest binding forms; ordinary keyword-map destructuring does not require key presence. The rolling guide separately documents checked :keys!/:strs!/:syms! binding directives since 1.13 that throw for missing named keys. This is a version-qualified associative-binding alternative, not a verified 1.12.4 keyword-only callable or a release/installation claim for 1.13. | [S3](../profiles/clojure.md#source-s3), [D11](#source-d11), [D5](#source-d5) |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | standard_library | A documented convention is one composite return: split-at returns a vector containing take/drop sequences, which callers can destructure into two bindings. These are two components of one value, not Scheme-style multiple result values. The component sequences remain lazy, may share input, and carry its realization/resource limits. | [D5](#source-d5), [D11](#source-d11) |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | language | On Clojure/JVM, deftype and defrecord generate named classes with declared fields and protocol/interface method bodies; reify creates an anonymous implementation capturing lexical values. These are not ordinary concrete-superclass inheritance forms, and no ClojureScript classfile claim follows. | [D10](#source-d10) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | standard_library | Generated type/record factories initialize declared fields and enforce positional arity; nonprimitive type hints do not validate field values. For AOT gen-class, :init returns superclass arguments plus state and :post-init runs afterward. Constructor/body exceptions propagate; no automatic rollback of earlier effects is promised. | [D10](#source-d10), [D61](#source-d61), [D1](#source-d1) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | partial | Ordinary deftype/defrecord fields are intentionally public, not a general private-field facility. Fixed JVM compiler code emits mutable deftype fields with package access and captured reify environment fields non-public; reify can hide lexical state from its public interface. This is bounded implementation encapsulation, not protection from JVM reflection. | [D10](#source-d10), [D59](#source-d59), [S5](../profiles/clojure.md#source-s5) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | partial | The protocol Guide's reify witness captures a lexical value while exposing only its protocol behavior to ordinary callers. Named records instead expose representation fields and constructors. Anonymous-interface abstraction therefore hides implementation operationally, without a general nominal opaque-type declaration or security boundary against reflective JVM access. | [S5](../profiles/clojure.md#source-s5), [D10](#source-d10), [D59](#source-d59) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | language | Persistent collections and records provide immutable value updates, so assignment/passing can share their immutable structure without changing old values. Mutable host objects or references stored inside remain shared, and deftype may explicitly declare mutable fields; this is not universal deep copying or immutable object identity. | [S1](../profiles/clojure.md#source-s1), [D10](#source-d10), [D61](#source-d61) |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | standard_library | identical? asks whether two references denote the same object, separately from = and a record's value-based equality/hash behavior. Equality of contained mutable objects depends on their host contracts; equal values need not imply identical references. | [D1](#source-d1), [D10](#source-d10) |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | language | Declared fields and captured lexical values hold component values/objects independently of inheritance; gen-class also exposes a final state reference that may contain a ref/agent. Composition does not make the referenced component immutable or transfer exclusive ownership. | [D10](#source-d10), [D1](#source-d1) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Protocol functions dispatch on their first receiver argument; reify/deftype implementations receive it explicitly. Java interop invokes instance members with dot syntax. Protocol receiver dispatch and reflective/compiled Java member resolution are distinct mechanisms with different failure points. | [S5](../profiles/clojure.md#source-s5), [S8](../profiles/clojure.md#source-s8) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | partial | core/bean gives field-like keyword/map reads of JavaBean getter properties. The fixed implementation invokes the underlying getter on lookup; assoc builds a snapshot map rather than calling a setter. Thus this is a read adapter with possible getter effects/failure, not general computed dot-field assignment syntax. | [D1](#source-d1), [D60](#source-d60) |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | language | extend/extend-type supplies protocol functions outside an existing type declaration without modifying its Java class. A protocol call sees the extension, but Java method syntax does not acquire a new physical member. Extension of unrelated interfaces can be ambiguous and global extensions require coordination. | [S5](../profiles/clojure.md#source-s5) |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | partial | The separate org.clojure algo.generic library defines +,-,*,/ as multimethods with runtime type-vector dispatch and documented minimal operations; defmethod* handles external division definitions. Its API is 0.1.4-SNAPSHOT/in development. This qualifies a provider alternative, not overloading clojure.core arithmetic or current-release compatibility. | [D62](#source-d62) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | language | Clojure fn selects positional arities, not static parameter types. Java interop separately resolves host overloads; hints can remove reflective ambiguity, and 1.12 :param-tags on method values must identify one method. Protocol names are not a general same-arity static-overload system. | [S3](../profiles/clojure.md#source-s3), [S8](../profiles/clojure.md#source-s8), [D1](#source-d1) |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | language | defmulti's dispatch function can return a vector of argument classes; isa? compares vector components and defmethod selects an applicable method. Hierarchy and prefer-method govern specificity; unresolved incomparable matches raise an ambiguity error. This is distinct from protocol first-argument dispatch. | [D58](#source-d58) |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | partial | User-defined records have generated ILookup.valAt lookup and persistent assoc/without update behavior, as the fixed emit-defrecord implementation shows. assoc returns a new record (or dissoc of a base field yields a map); Java Map put/remove throw. This witnesses functional custom-type indexing, not arbitrary bracket-assignment hooks. | [D10](#source-d10), [D61](#source-d61) |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | defprotocol declares named receiver operations/signatures and generates a JVM interface, separate from implementations in types, reify or extension maps. Required names alone do not check behavioral laws; the declaration itself supplies no implementation body. | [S5](../profiles/clojure.md#source-s5) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | partial | Protocols ordinarily require direct or external extension, not merely matching member names. The rolling JVM interop reference documents a narrower adapter: a matching-arity function can convert to a required Java functional interface. This is single-method host adaptation, not unrestricted structural protocol conformance or a CLJS guarantee. | [S5](../profiles/clojure.md#source-s5), [S8](../profiles/clojure.md#source-s8) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | partial | defprotocol itself has no implementation bodies. Extending Object supplies an external fallback for object values (nil requires its own extension), and implementation maps can be reused. This is runtime default dispatch outside the interface declaration, not Java-style default methods embedded in every generated interface. | [S5](../profiles/clojure.md#source-s5) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | language | extend can attach an existing protocol to a preexisting type without a wrapper or class edit. Direct definitions take precedence; metadata extension is opt-in, followed by external extensions. More-derived interface extensions win, but unrelated matching interfaces have unspecified selection, so ownership/coherence is a coordination obligation. | [S5](../profiles/clojure.md#source-s5) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | unknown | Protocols supply runtime extension maps; Cats 2.2.0 documents explicit/dynamic Context values, not statically constrained dictionary inference. These two routes do not establish constraint-selected implementations for the exact question. A constrained resolver witness and overlapping-instance rules remain required before classifying that capability. | [S5](../profiles/clojure.md#source-s5), [D63](#source-d63) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | language | Protocol dispatch prioritizes direct implementation, opted-in metadata and external extension; more-specific interface extensions beat ancestors. For unrelated matching interfaces selection is unspecified, not a compiler ambiguity rejection. The documented ownership guidance restricts responsible extension by convention, not a global uniqueness proof. | [S5](../profiles/clojure.md#source-s5) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | tooling | clojure.spec.alpha fdef :fn can express input/output laws, and spec.test.alpha/check generates calls checking args, result and the relation. instrument checks arguments only, not :ret/:fn. test.check is a separate testing dependency; sampled user-specified properties are checked, not universal protocol laws proved. | [D9](#source-d9) |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | Protocol calls select receiver implementations at runtime through the declared operation; multimethods instead compute arbitrary dispatch values with specificity/ambiguity rules. Interface identity/signatures do not establish behavior, totality or absence of exceptions. | [S5](../profiles/clojure.md#source-s5), [D58](#source-d58) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | language | Different deftype/defrecord/reify implementations can be used through one protocol or JVM interface without the client naming their concrete class. This is usable runtime abstraction; reflection/identity remain observable and there is no inferred claim of static existential-package checking. | [S5](../profiles/clojure.md#source-s5), [D10](#source-d10) |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | standard_library | require/load can load namespace code after startup; AOT loader classes execute namespace initialization and loading chooses compiled/source forms by the documented freshness rule. Classpath/module availability and initialization errors remain host constraints; loading executable code is not isolation. | [D1](#source-d1), [S9](../profiles/clojure.md#source-s9) |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | unknown | Inspected Clojure AOT/gen-class and JDK 21 ServiceLoader's interface/factory/JAR contracts. They establish class loading and provider discovery, not a version-negotiated Clojure plugin ABI with representation/lifetime compatibility. Keep that guarantee open until a named provider's binary-evolution contract is reviewed. | [S9](../profiles/clojure.md#source-s9), [D64](#source-d64) |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | standard_library | instance? tests JVM class membership; cast returns the object when assignable and otherwise throws ClassCastException. A cast does not rebuild an object or validate a protocol's behavioral laws. The capability is scoped to Clojure/JVM host types. | [S8](../profiles/clojure.md#source-s8), [D1](#source-d1) |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | partial | require :reload/:reload-all reloads namespaces; Var indirection can observe changed roots, but direct-linked calls bypass redefinitions unless excluded via dynamic/redef rules. Captured function objects and old type instances are not thereby migrated. No inspected API rewrites active frames or reconciles an incompatible live class layout. | [D1](#source-d1), [S9](../profiles/clojure.md#source-s9), [D10](#source-d10) |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | standard_library | JVM gen-class :extends and proxy's first class entry choose one concrete superclass (Object by default). deftype/defrecord/reify instead implement interfaces without concrete implementation inheritance. Constructors and accessible/final host-member restrictions remain JVM obligations. | [D1](#source-d1), [D10](#source-d10) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | partial | Clojure/JVM protocols permit incidental inheritance of implementations through multiple host interfaces extended to a protocol: a more-derived interface wins, but selection between unrelated matching interfaces is unspecified. This is a documented partial implementation-inheritance mechanism, not multiple concrete class-state inheritance; gen-class/proxy select one concrete superclass. Java default-method behavior across deftype/reify/gen-class remains unqualified. | [D1](#source-d1), [D10](#source-d10), [D60](#source-d60), [S5](../profiles/clojure.md#source-s5) |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | standard_library | proxy/gen-class supplies implementations for overridable host methods; missing proxy class-method bodies fall back to the superclass, while missing interface bodies can throw UnsupportedOperationException. Fixed proxy generation checks incompatible return signatures. Final/private JVM members are not made overridable by these adapters. | [D1](#source-d1), [D60](#source-d60) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | standard_library | extend accepts maps of method names to functions and the protocol reference explicitly permits composing/reusing those maps to reuse implementations. These are shared function-map implementations, not multiple class-state inheritance or automatic collision-proof composition; dispatch keeps the protocol's coherence limits. | [S5](../profiles/clojure.md#source-s5) |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | standard_library | core/bean is a concrete forwarding adapter: its proxy map retains an object and delegates valAt reads to that object's JavaBean getter via reflection. It is read-only with respect to bean setters; updates materialize a map snapshot and getter effects/errors remain observable. | [D60](#source-d60) |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | partial | Fixed Clojure/JVM 1.12.4 generated ObjExpr classes are emitted final, closing those concrete leaves to subclassing. This does not seal an open protocol to a finite implementation set: external types and extensions remain possible. No equivalent CLJS hierarchy guarantee is inferred. | [D59](#source-d59), [S5](../profiles/clojure.md#source-s5) |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | tooling | Typed Clojure ann-datatype/ann-record supplies polymorphic binders. This is optional external checking of JVM Clojure, not native generic class enforcement. | [D67](#source-d67), [D66](#source-d66) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | tooling | Typed Clojure fn/defn :forall parameterizes one function over types. Unannotated parameters can default to Any; checking is optional. | [D67](#source-d67), [D65](#source-d65) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | tooling | Typed Clojure infers local results and selected definitions; cf checks an individual form. Type hints alone target host interop, not this static contract. | [D65](#source-d65), [D67](#source-d67), [S8](../profiles/clojure.md#source-s8) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | unknown | Investigated Typed Clojure's local-inference design and check-ns configuration. Root-binding inference is documented, but cross-definition principal/generalized polymorphic inference was not established; unchecked inference is explicitly unsound. B4/B8 needs a pinned mutual-polymorphic example with negative controls, not inferred observations alone. | [D65](#source-d65), [D67](#source-d67) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | tooling | Typed Clojure polymorphic datatype binders admit upper/lower type bounds. This establishes type relations, not automatic satisfaction of arbitrary behavioral laws. | [D67](#source-d67) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | partial | Historical core.typed 0.3.25 documents Val constants and ExactCount integer parameters. These restricted constant-indexed types are not a general staged const-generic binder; current-provider compatibility is unqualified. | [D68](#source-d68) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | tooling | Typed Clojure datatype binders declare covariance, contravariance or invariance. The claim concerns checker annotations, not JVM generic erasure or automatic validation of foreign implementations. | [D67](#source-d67), [S8](../profiles/clojure.md#source-s8) |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | partial | Clojure/JVM primitive function hints can generate specialized long/double invocation paths, with the documented primitive-arity limits. This explicit representation specialization is narrower than automatic cloning of every generic instantiation; reflection fallback and boxed paths remain relevant. | [S8](../profiles/clojure.md#source-s8) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | language | deftype/defrecord creates a distinct named JVM class, even for equal field layouts. Nonprimitive field hints do not by themselves constrain constructor arguments. This is runtime nominal identity, not whole-program static typing or a ClojureScript claim. | [D10](#source-d10) |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | tooling | Typed Clojure's documented heterogeneous-map example checks keyword field structure without a named record class. This optional static layer does not turn all Java objects or ordinary unchecked maps into structurally checked values. | [D65](#source-d65), [D68](#source-d68) |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | tooling | Historical core.typed U denotes alternatives directly, including nil, without requiring a new tagged declaration. This is provider type syntax, not a new Clojure runtime representation; current-version portability is unqualified. | [D68](#source-d68) |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | tooling | Historical core.typed I combines types; IFn combines callable arities. This qualifies a checker-level intersection, not automatic proof of all behaviors sharing that type. | [D68](#source-d68) |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | tooling | Historical core.typed Nilable/Option distinguishes nil in type unions. Java nullability overrides in the current API are supplied annotations, not validation of host implementations. | [D68](#source-d68), [D67](#source-d67) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | tooling | The Typed Clojure author's 2013 construction narrows a guarded immutable local, but not a mutable Var; copying a nullable Atom Var into a local supplies the witness. This is historical optional-checker evidence, not ordinary JVM compilation or universal current-version soundness. | [D75](#source-d75), [D65](#source-d65) |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | partial | Typed Clojure permits checked and unchecked code, with explicit cast/untyped-var boundary checks. tc-ignore/no-check and unsound inference options weaken guarantees; do not assume automatic protection at every mixed boundary. | [D67](#source-d67), [D65](#source-d65) |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | unknown | Inspected historical HMap optional/open keys and current polymorphic datatype bounds. Open map acceptance is not a witness of quantifying and returning an unchanged unknown row. B4/B8 needs a pinned row-preserving update function and lost-field rejection before using this property. | [D68](#source-d68), [D67](#source-d67) |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | unknown | Inspected Typed Clojure protocol/datatype annotations and Clojure's nominal datatype/interface model. Type parameters or Java return hints do not establish implementation-selected associated members. B4 needs a concrete provider projection with two incompatible implementations and a checked client. | [D67](#source-d67), [D10](#source-d10) |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | unknown | Inspected Typed Clojure parameterized datatype APIs and historical All/union grammar. Constructor-result index refinement and elimination were not established; a tagged map alone is not a GADT. B4/B8 should inspect a pinned indexed constructor plus impossible-branch rejection. | [D67](#source-d67), [D68](#source-d68) |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | unknown | Historical core.typed TFn defines type functions, while current API binders and migration routes were investigated; the historical wiki/source paths failed. Quantification over constructor arguments was not established for a pinned current checker. B4 needs a checked constructor-polymorphic witness and kind-error control. | [D68](#source-d68), [D67](#source-d67), [D66](#source-d66) |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | unknown | Inspected historical All and current :forall/function annotation APIs. No source-checked nested polymorphic argument/container witness was obtained; historical wiki routes were unavailable. B3/B4 must qualify rank, inference and interop boundaries with a pinned example before treating ordinary higher-order functions as sufficient. | [D68](#source-d68), [D67](#source-d67) |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | unknown | Typed Clojure constant/count types and LaTTe's quantified proof terms were investigated. Neither inspected route establishes types depending on arbitrary ordinary Clojure program values with a checked bridge. B4/B6 needs an explicit value-indexed program construction and effect/normalization restrictions. | [D68](#source-d68), [D72](#source-d72) |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | partial | Historical core.typed CountRange/ExactCount adds checked collection-size restrictions and can combine them with element types. This is a restricted refinement family, not arbitrary predicate solving; current-provider coverage remains unqualified. | [D68](#source-d68), [D75](#source-d75) |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | partial | Historical core.typed documents TFn and type-level Difference/Assoc/Get; the Difference example reduces a union. This is provider type computation, not arbitrary Clojure execution during checking or a current-release termination guarantee. | [D68](#source-d68) |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | Investigated Typed Clojure annotations/checker escapes and LaTTe proof binders. No exactly-once consumption contract with both duplication and discard rejection was established. B3/B6 requires a versioned linear provider; immutable data, affine conventions and proof-term variables alone are insufficient. | [D67](#source-d67), [D72](#source-d72) |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | partial | LaTTe's embedded proof DSL supplies definition/defthm/proof/qed and a concrete implication-reflexivity term. Its experimental lambdaD kernel and admitted axioms are trusted; this is not proof of arbitrary Clojure effects, reflection, host code or all executions. | [D71](#source-d71), [D72](#source-d72) |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | Investigated Typed Clojure checking controls and LaTTe term/proof APIs. Checking a type or proof term does not establish whole-program Clojure termination, and parser recursion is explicitly delicate. B4/B6 needs a program-translation/totality theorem and documented escapes before qualification. | [D67](#source-d67), [D72](#source-d72) |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | partial | Discourje's FM2024 construction supplies behavioral session types and monitor/link instrumentation, checking each monitored channel transition and throwing on violations. This is dynamic run checking, not static exclusion; liveness extension assumes counted participating threads and coordinated mock-channel state, with additional runtime work. | [D73](#source-d73), [D74](#source-d74) |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | standard_library | Clojure/JVM libraries are named classpath units, conventionally introducing namespaces and loaded with require. Source/class precedence and load-time effects matter; classpath dependency packaging is not a type signature or security boundary. | [D70](#source-d70), [D5](#source-d5) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Var :private metadata controls normal referral/enumeration and states implementation-detail intent; defn- applies it. Private Vars remain globally accessible, so this is naming discipline rather than capability isolation. | [D3](#source-d3), [D5](#source-d5) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | Namespaces map symbols to Vars/classes; qualified names and aliases disambiguate references, while refer can select/rename/exclude names. Namespace mutation and loading are dynamic JVM mechanisms, not dependency-version isolation. | [D69](#source-d69) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | partial | Clojure/JVM AOT compile targets namespaces and emits classes/loaders for later use. It still loads dependencies and has initialization effects; the documented path does not establish signature-only independent checking of arbitrary bodies or binary compatibility of changing dependencies. | [S9](../profiles/clojure.md#source-s9), [D70](#source-d70) |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | Investigated named namespace/library loading and Typed Clojure interface annotations. Neither inspected mechanism constructs a module from typed module parameters; dynamic functions or protocol dictionaries alone would be a different claim. B4/B9 needs a named functor/provider witness with matching and initialization rules. | [D69](#source-d69), [D70](#source-d70), [D67](#source-d67) |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | absent | In fixed Clojure/JVM 1.12.4 ordinary require/load, check-cyclic-dependency rejects nontrivial cyclic load chains. The self-load exception serves generated-class implementation loading; it does not supply general mutually recursive module initialization. This absence is scoped to that loader path, not all user loaders. | [D5](#source-d5) |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | partial | Typed Clojure ann may annotate a fully qualified Var from another namespace. This supplies separate per-Var interface declarations, not a complete ML-style module signature system or automatic checking of every implementation. | [D67](#source-d67), [D70](#source-d70) |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | unknown | Transient isolation is a runtime/protocol discipline, while Typed Clojure's inspected annotations/checking API supplies no established at-most-once consumption witness. Static affine ownership remains unqualified, not absent; next inspect a concrete checker rule and rejection of a duplicated owned value. | [D15](#source-d15), [D67](#source-d67) |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | partial | persistent! invalidates the transient and later attempts to use its transient aliases fail. This is a dynamic transient-to-persistent handoff, not general static move semantics; the original persistent collection remains usable and callers must use returned transient values. | [D15](#source-d15) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | partial | On JVM, ReentrantReadWriteLock's documented readLock/try/finally/unlock construction bounds cooperating readers' access while excluding its writer. Clojure can call it through Java interop. Escaped references and code bypassing the protocol remain unrestricted; this is not a borrow checker. | [D85](#source-d85), [S8](../profiles/clojure.md#source-s8) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | partial | JVM ReentrantReadWriteLock's write lock excludes cooperating readers/writers; the documented wrapper releases in finally. Read-to-write upgrade is unsupported, and ordinary aliases are not invalidated. Clojure locking also supplies a monitor-scoped protocol, not type-enforced unique mutable access. | [D85](#source-d85), [S8](../profiles/clojure.md#source-s8), [D5](#source-d5) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | platform_api | JVM reachability retains managed referents. JDK22 FFM additionally checks segment scope/thread/bounds and rejects accesses after arena close; native addresses reinterpreted with false bounds or lifetimes can escape those guarantees. No static lifetime parameters or CLJS qualification is implied. | [D84](#source-d84), [D77](#source-d77), [S8](../profiles/clojure.md#source-s8) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | platform_api | JDK22 Arena groups native allocations under a common lifetime; confined/shared arenas are explicitly closed, automatic ones rely on reachability, and global ones persist. The manual's slicing-arena construction shares backing allocation. Close can fail during concurrent native use; this is JVM interop, not a Clojure heap region type. | [D76](#source-d76), [S8](../profiles/clojure.md#source-s8) |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | language | Persistent collections share structure; creating a transient is an O(1) conversion with structural sharing and leaves its persistent source unchanged. Ordinary access does not implicitly deep-copy reachable mutable Java objects. Runtime representation/copy costs are not an ownership-transfer guarantee. | [D15](#source-d15), [S8](../profiles/clojure.md#source-s8) |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | standard_library | aset explicitly mutates a supplied Java array, so a callee can update storage also held by its caller; typed array operations retain host element checks. This is shared-object mutation through JVM interop, not assignment/copyback to an immutable caller-local binding. | [S8](../profiles/clojure.md#source-s8) |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | unknown | Persistent sharing and transient thread isolation are documented, but transients permit aliases until persistent! invalidates their edit session. Typed Clojure annotations were also inspected; no concrete type-level alias prohibition was established. Next require an alias-rejection witness, not type hints or a convention. | [D15](#source-d15), [D67](#source-d67) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | partial | with-open emits nested try/finally close calls for explicit resources, including body failure, in reverse binding order. It does not attach deterministic destruction to arbitrary JVM value lifetimes. A close failure can replace the active exception rather than being automatically suppressed. | [D5](#source-d5), [D59](#source-d59) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | language | A try form can designate a finally body as its exit action across normal/exceptional completion. This explicit lexical construction is not a separate dynamically extensible defer stack or a guarantee after process termination. | [S3](../profiles/clojure.md#source-s3) |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | language | try/catch/finally schedules finally forms for normal and exceptional completion; their results are ignored. Cleanup may itself fail, and this control-flow construct does not promise execution after JVM termination or force blocked code to finish. | [S3](../profiles/clojure.md#source-s3), [D59](#source-d59) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | standard_library | with-open pairs each acquired binding with .close in nested finally blocks, closing in reverse order. The Clojure 1.12.4 macro shows no lazy-lifetime extension: consumers must realize resource-dependent work before leaving, and an escaped handle may already be closed. | [D5](#source-d5) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | language | In Clojure 1.12.4 TryExpr emission, finally runs before the pending throwable is rethrown. Therefore a throwable escaping finally replaces that pending failure; with-open does not insert Java try-with-resources addSuppressed logic. This precedence is an implementation-derived JVM claim. | [D59](#source-d59), [D5](#source-d5) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | partial | Missionary's author construction uses sp with finally cancelling a child then parking on (? child), supported by current ?/sp suspension contracts. This is a historical concrete supervised-cleanup construction, not a release-qualified universal resource manager; blocking or nonterminating cleanup can delay completion indefinitely. | [D90](#source-d90), [D89](#source-d89) |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | partial | Missionary's tutorial join cancels the sibling, runs its try/finally, then propagates failure; compel supplies a no-op cancellation wrapper. These cooperative provider contracts do not force arbitrary blocking code or detached futures to terminate. JVM/CLJS top-level waiting differs, and masking can retain resources indefinitely. | [D88](#source-d88), [D89](#source-d89), [D90](#source-d90) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | platform_api | On the selected JVM baseline, G1 traces reachability and evacuates live objects; this is host-runtime memory management, not a Clojure reference-counting rule. Other JVM collectors and ClojureScript hosts require their own qualification. | [D84](#source-d84) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | third_party | Netty4-family reference-counted buffers expose retain/release; zero triggers deallocation and later access can fail. Derived slices/duplicates share the parent's count without automatically retaining it. This explicit JVM provider protocol is not automatic counting for ordinary Clojure values. | [D81](#source-d81), [S8](../profiles/clojure.md#source-s8) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | platform_api | G1's root traversal and whole-heap reachability marking can reclaim unreachable strong cycles; cycles alone do not keep an object live. SATB can conservatively retain newly dead objects until another marking, so eligibility is not prompt reclamation or resource finalization. | [D84](#source-d84) |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | platform_api | JDK21 WeakReference does not keep its target alive; the collector atomically clears related weak references when weak reachability is established, with queue enqueueing at that time or later. Applications must handle a missing target and cannot assume a notification deadline. | [D83](#source-d83), [S8](../profiles/clojure.md#source-s8) |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | platform_api | JDK21 Cleaner supplies phantom-reachability callbacks or explicit clean, at most once. Actions must not retain their target; automatic scheduling is nondeterministic, action exceptions are ignored and exit execution is not guaranteed. This mechanism cannot resurrect the target through a referent argument. | [D82](#source-d82), [S8](../profiles/clojure.md#source-s8) |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | platform_api | Selected JDK21 G1 controls include initial/maximum heap sizing and periodic-collection conditions. Pause targets guide heuristics rather than impose real-time bounds; SATB and evacuation failures affect retained memory and pauses. These host launch/runtime controls do not bound total native process memory. | [D84](#source-d84) |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | unknown | JDK22 critical downcalls permit heap addresses only for the call's duration, while native arenas allocate separate stable storage; G1 ordinarily moves managed objects. These routes do not establish a reusable managed-object pinning/lease guarantee. Next inspect a concrete JVM pin API and copying/movement contract before retaining addresses. | [D80](#source-d80), [D76](#source-d76), [D84](#source-d84) |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | platform_api | JDK22 MemorySegment.ofAddress constructs a zero-length global native-address segment; restricted reinterpret can assign usable bounds/lifetime. Incorrect declarations can corrupt memory or crash the JVM. This explicit host escape hatch is distinct from checked managed references and is not available merely from CLJS syntax. | [D77](#source-d77), [S8](../profiles/clojure.md#source-s8) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | platform_api | JDK22 MemoryLayout supplies struct/union/sequence/value layouts, explicit padding and alignment. Its examples include padding before an int; unaligned layouts restrict atomic access modes. Callers must match the actual native ABI, byte order and allocation bounds rather than infer Java object layout. | [D79](#source-d79), [S8](../profiles/clojure.md#source-s8) |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | platform_api | JDK22 Linker creates downcall handles from symbols and FunctionDescriptor layouts; Clojure's Java interop supplies access to the host API. Correct ABI/signatures and native lifetimes remain caller obligations. Downcalls retain argument arena scopes during invocation, not indefinitely for native-retained pointers. | [D78](#source-d78), [S8](../profiles/clojure.md#source-s8) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | platform_api | JDK22 upcallStub adapts a MethodHandle with a descriptor and arena-scoped lifetime. Retained callbacks require the arena to remain open until native calls are quiescent; an uncaught target exception can terminate the JVM. No automatic registry ownership or ClojureScript callback ABI is inferred. | [D78](#source-d78), [S8](../profiles/clojure.md#source-s8) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | Java interop and fixed Clojure JVM compiler emission were inspected, alongside Native Image's AOT route. Bytecode/native compilation does not establish inline target assembly with operand/clobber constraints. Reopen for a concrete compiler/provider intrinsic; FFI alone is not the requested mechanism. | [S8](../profiles/clojure.md#source-s8), [D59](#source-d59), [D92](#source-d92) |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | standard_library | Atoms supply atomic compare-and-set!/swap! of one reference; swap!'s function may retry and must avoid side effects. JVM AtomicReference separately supplies plain/opaque/acquire/release/volatile access modes. Neither one-location atomicity nor those modes makes arbitrary reachable mutable state transactional. | [D50](#source-d50), [D86](#source-d86) |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | JDK21 VarHandle documents synchronization order, and JDK22 foreign segments describe memory access, but neither inspected route establishes device/MMIO transaction observability for Clojure. Do not equate Java volatile with a hardware-device accessor; next qualify a native provider's access width, barriers and mapping lifetime. | [D87](#source-d87), [D77](#source-d77) |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | partial | The clj-easy guide demonstrates Clojure Native Image construction without a full JVM, subject to closed-world/reflection configuration. GraalVM's binary still includes required language/runtime code and targets a specific hosted OS/architecture. This is reduced-runtime deployment, not bare-metal or unrestricted dynamic Clojure. | [D91](#source-d91), [D92](#source-d92) |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | platform_api | JDK22 FFM marks reinterpret/linker entry points restricted and gates native access. This visible host boundary identifies unsafe obligations; enabling access does not verify signatures, allocation extents or retained callbacks, and incorrect native operations can corrupt or terminate the JVM. | [D77](#source-d77), [D78](#source-d78), [S8](../profiles/clojure.md#source-s8) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | third_party | Cats 2.2.0 Just/Nothing are explicit runtime types with predicates and from-maybe fallback; a wrapped nil remains distinct from Nothing until extracted. This historical Clojure/CLJS provider does not impose static exhaustive handling or qualify current platform compatibility. | [D93](#source-d93) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | third_party | Cats 2.2.0 Left/Right encode failure/success as runtime variants; branch selects an arm and try-either wraps a thrown exception as Left. Payload typing is dynamic, with no compiler obligation to inspect every result or automatic conversion of every callback exception. | [D94](#source-d94) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | JVM throw requires a Throwable; try tests catch classes in order, propagates an unmatched exception and evaluates finally on ordinary/exceptional exit. Successful process termination is outside this unwinding contract. This is the JVM language scope, not ClojureScript's exception representation. | [S3](../profiles/clojure.md#source-s3), [D99](#source-d99) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | absent | Ordinary JVM Clojure does not enforce javac-style checked exception declarations at calls. The creator's implemented interop decision explicitly rejects that obligation; current fn/try forms retain dynamic propagation. This absence is scoped to the native language, not optional analyzers or Java interfaces compiled by javac. | [D100](#source-d100), [S3](../profiles/clojure.md#source-s3) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | third_party | Cats Either branch-right (a bind synonym) applies its callback only to Right and returns Left unchanged; this explicitly forwards the failure alternative. It is a dynamic library protocol, not built-in question-mark syntax, and a callback that throws still needs an explicit conversion policy. | [D94](#source-d94) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | platform_api | Through JVM interop, Runtime.halt terminates immediately after a successful exit-permission check, without initiating shutdown hooks; ordinary throw transfers to handlers. A denied halt throws SecurityException. This is JDK21 process termination, not a Clojure panic type, and finally is not guaranteed on successful halt. | [D99](#source-d99), [S8](../profiles/clojure.md#source-s8) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | third_party | Farolero's restart-case publishes named recovery choices; handler-bind can select cerror's continue restart, while invoke-restart unwinds to the selected restart-case. The default debugger throws unhandled conditions. Restarts have dynamic extent: delayed/lazy work may run after handlers are gone. README advertises 1.5.1, with CLJS debugger limitations. | [D95](#source-d95) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | standard_library | ex-info accepts message, data map and an optional cause; ex-cause retrieves a Throwable cause and ex-data retrieves ExceptionInfo data. This preserves structured diagnostics when callers pass the cause; merely replacing a message does not automatically retain causality. | [S11](../profiles/clojure.md#source-s11) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | partial | Function :pre/:post conditions inspect arguments and %, throwing AssertionError when enabled. Their assertion dependency remains explicit: disabled assertions do not prove or enforce the contract. This is an ordinary runtime checking facility, not static verification. | [S3](../profiles/clojure.md#source-s3) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | standard_library | set-validator! checks intended new var/ref/agent/atom state and rejects false/throwing validation; replacing a validator also checks current state. Validators must be side-effect-free. Ref validation precedes commit, but reachable host mutation and cross-reference relationships need explicit transactional coordination. | [S11](../profiles/clojure.md#source-s11), [S4](../profiles/clojure.md#source-s4) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | unknown | Beichte provides AST effect inference and target budgets, while optional Typed Clojure exposes function annotations; neither inspected route establishes effect families in checked call signatures. An analyzer's Boolean compilability decision is not that signature. Next inspect a concrete annotated-call rejection witness before claiming checked effects. | [D96](#source-d96), [D97](#source-d97), [D67](#source-d67) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | unknown | Beichte joins higher-order expression effects and Cats abstracts over monadic contexts, but no inspected quantified caller-effect-set contract was established. Reuse is not checked effect polymorphism. Next inspect an effect-variable signature and instantiation/rejection example for the intended checker. | [D96](#source-d96), [D94](#source-d94) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | unknown | Farolero establishes conditions/restarts and cloroutine establishes lexical continuations, not an inspected algebraic operation-handler protocol. Darkleaf/effect's repository exposed only inventory/minimal README and its raw README failed. Obtain the actual perform/handler/resume implementation before assigning support or concluding absence. | [D95](#source-d95), [D54](#source-d54), [D101](#source-d101) |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | partial | SCI's concrete eval-string configuration injects selected host function values through :namespaces and limits symbols/classes with allow/deny policies. Access follows the supplied operations and reachable objects, but unrestricted settings expand it. This external interpreter is a confined guest construction, not removal of ambient authority in normal Clojure/JVM. | [D98](#source-d98) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | partial | Beichte can flag expressions outside a pure target budget using AST inference, registry annotations and separate throw/random flags. This optional static gate is not enforced by ordinary calls; custom registries and selected local/interop cases are trust boundaries. Its :pure label alone even permits flagged randomness, so no universal referential-transparency theorem is claimed. | [D96](#source-d96), [D97](#source-d97) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | unknown | SCI controls exposed operations and Beichte classifies side effects, but neither inspected witness tracks sensitive values through explicit and implicit flows. Search did not yield a qualified IFC construction. For a secrecy consumer, inspect label joins/declassification and secret-dependent branching rather than treating sandbox access control as noninterference. | [D98](#source-d98), [D96](#source-d96) |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | tooling | LaTTe checks proof terms in an embedded type-theory DSL; the documented implication-reflexivity proof has a precise modeled statement. The experimental kernel and admitted axioms are trusted. This is mathematical/specification verification, not automatic proof of arbitrary host Clojure/JVM execution. | [D71](#source-d71) |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | partial | Separately acquired first-party core.async go rewrites visible <!/>!/alts! operations into parking/resumption; it returns a result channel. Indefinitely blocking calls can exhaust the go pool, and an unreachable parked block may never resume. Missionary sp/? is a separate third-party asynchronous task construct, not core language syntax. | [D55](#source-d55), [D88](#source-d88) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | standard_library | JVM future runs a body on another thread and caches its result; deref blocks until available or returns a timeout fallback. promise is delivered once and need not launch computation. No automatic child-task joining, producer cancellation on timeout, or ClojureScript equivalence follows. | [S11](../profiles/clojure.md#source-s11) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | third_party | Missionary join runs tasks concurrently, cancels siblings on failure and waits for their graceful shutdown before propagating the error in the documented example. Cancellation propagates to child tasks. This scope covers participating tasks, not detached futures or blocking code that ignores interruption. | [D88](#source-d88), [D89](#source-d89) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | third_party | Missionary ? propagates interruption to its parked task; ! checks cancellation, sleep fails on cancellation, and join propagates it to children. JVM via interrupts its worker, while CLJS has no via executor. Cooperative task completion is not forced termination of arbitrary host code. | [D89](#source-d89) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | third_party | Missionary timeout cancels its input after the delay and supplies a fallback; completion still depends on participating cancellation/cleanup. In contrast, core timed deref bounds only the wait. Neither contract promises hard real-time stopping of arbitrary blocking I/O. | [D89](#source-d89), [S11](../profiles/clojure.md#source-s11) |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | standard_library | Dynamic Var bindings are conveyed by future/send/send-off/pmap, with a documented future example; bindings are thread-local rather than shared root rebinding. Bound mutable objects can still alias. This guarantee does not automatically extend to arbitrary executors, every go transformation or CLJS host context. | [D3](#source-d3) |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | third_party | cloroutine is a macro-based stackless builder for Clojure/CLJS; its shift/reset witness clones and resumes lexical coroutine state. It cannot capture arbitrary host stack frames or shift outside the reset's synchronous boundaries. Cloning control state does not deep-copy mutable references. | [D52](#source-d52), [D54](#source-d54) |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | partial | First-party external core.async fixed buffers block/park puts when full; dropping buffers instead discard values and sliding buffers retain newer ones. A successful put is channel transfer/enqueue, not application processing or durable commit. Closing does not release already parked puts without takers; bounded channel capacity is not bounded total memory. | [D55](#source-d55) |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | Clojure/JVM futures run work on another thread sharing host memory; dereferencing waits for the result, and timeout does not itself cancel work. Mutable Java aliases remain shared. This does not establish equivalent ClojureScript worker semantics. | [S11](../profiles/clojure.md#source-s11) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | partial | Separately acquired first-party core.async supplies buffered/unbuffered channels and blocking/parking operations. Buffer choice, transducer failures, close/draining and pending puts have separate contracts. The layer label records its external distribution boundary, not absence of channel APIs or portable JVM/CLJS scheduling equivalence. | [D55](#source-d55) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | partial | Agents queue state-transforming actions and apply one action at a time; STM dispatch waits for commit. Their state is publicly readable and they are reactive rather than autonomous mailbox processes. This provides serialized actor-like updates, not isolated private mutable heaps or general supervision. | [D102](#source-d102) |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | partial | Persistent immutable value graphs and enforced Ref update protocols isolate changes to managed identities. The boundary requires immutable referenced values; embedding mutable Java objects or bypassing the protocol defeats it. This is not a general capability/isolation type system. | [S1](../profiles/clojure.md#source-s1), [S4](../profiles/clojure.md#source-s4) |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | locking uses a JVM monitor for mutual exclusion and releases it when the body exits. Java lock/condition APIs are separate host alternatives. Protection requires consistent locking for all conflicting accesses; monitor acquisition does not validate application invariants. | [S11](../profiles/clojure.md#source-s11), [D85](#source-d85) |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | partial | Transitively immutable values have no conflicting writes, and Ref mutation is constrained to coordinated transactions. That stated subset avoids races by construction rather than execution sampling. Mutable Java referents, unsynchronized fields and effects outside those protocols are excluded; no whole-program static race guarantee follows. | [S1](../profiles/clojure.md#source-s1), [S4](../profiles/clojure.md#source-s4) |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | standard_library | dosync composes multi-Ref updates through MVCC; alter, ensure and commute have different conflict/order contracts. Bodies may retry, so external effects are not rolled back. Immutable Ref contents and the documented transaction protocol are essential, not optional performance hints. | [S4](../profiles/clojure.md#source-s4) |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | standard_library | clojure.core.reducers/fold partitions supported persistent vectors/maps and uses fork/join reduction; other reducibles can fall back to sequential execution. Identity may be requested repeatedly, and grouping differs from a serial fold. Pure associative combination is needed for equivalent results; no automatic speedup or bounded allocation follows. | [D51](#source-d51) |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | third_party | Manetu temporal-sdk workers on different JVM hosts consume server task queues and report activity results/failures; activities can retry. This requires the named Temporal server/Java SDK deployment, not native Clojure distribution or exactly-once external side effects. | [D105](#source-d105), [D104](#source-d104) |

## F27

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F27.supervision](../detail-features/f27.md#f27supervision) Supervision trees | partial | Temporal child workflows expose retry options and parent-close policy when invoked from a parent. The 2.3.0 indexed provider chapter establishes that restricted relationship, not a general worker-process supervision tree; direct chapter retrieval was unavailable. | [D106](#source-d106) |
| [F27.restart_policy](../detail-features/f27.md#f27restart_policy) Bounded restart policies | partial | Temporal retry-options names attempt limits, intervals/backoff and non-retryable errors; parent-close policy controls child lifecycle on parent closure. These 2.3.0 indexed contracts are narrower than generic process restart-rate/escalation/shutdown guarantees. | [D106](#source-d106), [D107](#source-d107) |
| [F27.durable_workflow](../detail-features/f27.md#f27durable_workflow) Durable workflows | third_party | Manetu Temporal workflows recover execution from server event history, reusing recorded activity results. Durability depends on the Temporal deployment; activity retries still require application treatment of external effects. This is an external JVM workflow provider, not core language persistence. | [D103](#source-d103), [D104](#source-d104) |
| [F27.deterministic_replay](../detail-features/f27.md#f27deterministic_replay) Deterministic recovery replay | third_party | Temporal rebuilds workflow execution from recorded history; workflow wall-clock/random/I/O and threading must follow its deterministic APIs/activity boundary. Code changes require compatible history handling such as get-version. Rolling provider documentation does not qualify every SDK/server release. | [D103](#source-d103) |
| [F27.idempotency](../detail-features/f27.md#f27idempotency) Idempotent operation support | partial | Temporal workflow-ID conflict policies enforce identity for an already-running workflow, separately from completed-ID reuse policy. This is narrower than deduplication of arbitrary retried activity effects; the claim must not be generalized to exactly-once application operations. | [D103](#source-d103) |
| [F27.state_migration](../detail-features/f27.md#f27state_migration) Live state migration | partial | Temporal get-version and continue-as-new support compatible code branching and carrying transformed arguments/summarized state into a new history. This is workflow-specific evolution, not automatic migration of arbitrary persisted JVM objects or live stack frames. | [D103](#source-d103) |
| [F27.self_stabilization](../detail-features/f27.md#f27self_stabilization) Proved self stabilization | unknown | Temporal replay/retry and Clojure Ref transactions were inspected, but neither provides closure/convergence from a stated corrupted-state set. Next require an actual recovery algorithm and proof/model with that fault boundary. Neither durable history nor transactional consistency establishes self-stabilization. | [D103](#source-d103), [S4](../profiles/clojure.md#source-s4) |
| [F27.reconciliation](../detail-features/f27.md#f27reconciliation) Derived state reconciliation | partial | First-party tools.namespace tracks source/dependency changes, removes obsolete namespace definitions and reloads in dependency order. This is narrow development-time reconciliation: AOT classes, captured old values, existing instances and application state require separate treatment. | [D113](#source-d113) |

## F28

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | language | Macros execute while compiling forms. Separately, ^:const Var inlining is for reader constants, not arbitrary compile-time expression evaluation; previously compiled uses do not track redefinition. Neither mechanism implies purity or termination. | [S6](../profiles/clojure.md#source-s6), [D3](#source-d3) |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | partial | The reader rewrites fixed dispatch syntax such as dereference; tagged readers transform an already-read form. Its readtable is not user-extensible. These are bounded reader mechanisms, not an established arbitrary textual/token preprocessor. | [D108](#source-d108) |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | partial | Syntax-quote resolves symbols to namespaces and supports automatic gensyms; unquoted/generated symbols can still capture intentionally or accidentally. This is a concrete anti-capture mechanism, not Racket-style lexical binding-identity hygiene. | [D108](#source-d108), [S6](../profiles/clojure.md#source-s6) |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | language | defmacro receives forms, including &form and lexical &env information, and returns compiler input. User code runs during expansion; trust, effects and resource costs are not removed by using ordinary data as syntax. | [S6](../profiles/clojure.md#source-s6) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | language | defrecord generates constructors and map/equality/hash/metadata behavior from declared fields. It does not derive every protocol implementation or verify behavioral laws; mutable Java objects stored as fields retain their own semantics. | [D10](#source-d10) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | partial | Syntax-quote builds later compiler input while resolving namespace-qualified names; macros and eval cross explicit form/compilation stages. That limited binding treatment is not a typed-code-value guarantee: inserted forms and lexical names still require compilation/checking. Optional Typed Clojure checks forms separately. | [D108](#source-d108), [S6](../profiles/clojure.md#source-s6), [D67](#source-d67) |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | partial | Typed Clojure check-form-info exposes :beta-limit for type-system beta reductions per top-level form. This is an enforceable named checker budget, not a wall-time/memory/ordinary-macro expansion ceiling for the JVM compiler. Core compiler options and SCI controls do not establish that broader limit here. | [D67](#source-d67), [S9](../profiles/clojure.md#source-s9), [D98](#source-d98) |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | unknown | Ordinary compiler macros run user code. SCI has guest allow/class controls, but injected host functions/macros retain authority; neither inspected path establishes denial of file/network/process authority for ordinary JVM build hooks. Next inspect a concrete isolated-build capability policy and escape boundary. | [S6](../profiles/clojure.md#source-s6), [S9](../profiles/clojure.md#source-s9), [D98](#source-d98) |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | language | Reader conditionals select .cljc forms by features before compilation; :clj identifies Clojure, unmatched branches can disappear, and skipped branches are still read. This is reader-stage selection, not runtime conditional execution or permission to put arbitrary unreadable syntax in skipped branches. | [D108](#source-d108) |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | standard_library | clojure.reflect reflect/type-reflect returns data describing bases, flags and members, with ancestor and reflector options. The 1.12.4-labelled API is marked alpha. Reflecting metadata is distinct from invoking a member or bypassing host access controls. | [D109](#source-d109) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | language | Forms and Vars can carry structured metadata used by compiler/tools/runtime. Metadata is not a static type system, and compiler elision can remove selected Var metadata. Consumers must not assume every annotation survives every build. | [D108](#source-d108), [S9](../profiles/clojure.md#source-s9) |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | standard_library | eval and load-string compile/evaluate supplied forms in the JVM host environment. Disabling reader evaluation is not a general eval sandbox. External SCI provides a separately restricted interpreter whose injected functions/classes define authority; it is not ordinary Clojure eval. | [S11](../profiles/clojure.md#source-s11), [D98](#source-d98) |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | platform_api | Clojure/JVM can call Java 21 Class.getMethod using a runtime name and parameter classes. Lookup is for public methods and may fail through missing-member/security checks. This does not add members dynamically to an existing JVM class. | [D110](#source-d110) |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | third_party | Malli explicitly describes serialization shape with schemas and transformation properties. The inspected dependent-string :multi/:tuple witness compiles distinct decoder, encoder and validator functions. Decoding alone is not validation, and custom callbacks remain ordinary effectful code; arbitrary records are not automatically inferred schemas. | [D114](#source-d114) |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | platform_api | Java 21 StackWalker supplies a current-thread frame stream valid inside walk; reflection/implementation-hidden frames are filtered by default. It exposes JVM method frames, not every Clojure expression or arbitrary local values. Source mapping and optimized execution must not be treated as a complete semantic trace. | [D111](#source-d111) |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | tooling | Optional Typed Clojure noisy-hole has Object/Any type and provokes feedback when context expects something narrower. Its implementation contract throws when executed. It supports typed incomplete-program feedback, not successful execution through a missing expression or a core Clojure feature. | [D112](#source-d112) |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | platform_api | On the JVM, java.nio.file.Files supplies file/directory creation, copy, move, deletion and traversal; clojure.java.io wraps buffered streams/readers. Access depends on host/provider permissions and can fail; neither Clojure data immutability nor a path value confers filesystem authority. | [D115](#source-d115), [D120](#source-d120) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | platform_api | JDK21 ProcessBuilder starts configured commands with environment, directory and redirects; Process exposes status/wait/destruction. Invalid commands/directories and OS limits can fail. A Process becoming unreachable does not kill the child, and direct-child control is not whole-tree cleanup. | [D118](#source-d118), [D119](#source-d119) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | platform_api | Clojure/JVM can use JDK21 Socket/ServerSocket and DatagramSocket for stream connections/listeners and datagrams. OS permissions, addressing and failures apply; these APIs are not a ClojureScript portability claim. | [D121](#source-d121), [D122](#source-d122), [D161](#source-d161) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | platform_api | JDK21 java.net.http supplies an HTTP/1.1/2 client; jdk.httpserver supplies a separate lightweight server. Protocols and deployment limits differ. | [D125](#source-d125), [D128](#source-d128), [D132](#source-d132) |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | partial | Separately installed first-party data.json supports read/write, Double decimals or :bigdec, configurable EOF/trailing-data handling and failure for unsupported output types. Full malformed-number/surrogate behavior needs release-specific qualification; the inspected 2.5.2-SNAPSHOT API is not a pinned release or schema/resource validator. | [D135](#source-d135) |
| [F30.database](../detail-features/f30.md#f30database) Database access | platform_api | JVM JDBC supplies connection, statement and driver discovery interfaces. DriverManager chooses an available suitable driver through class-loader/service-provider mechanisms; neither a Clojure import nor JDBC itself installs that driver or the target database. | [D143](#source-d143), [D144](#source-d144), [D145](#source-d145) |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | platform_api | JDK21 distinguishes epoch wall time (System.currentTimeMillis), elapsed time (nanoTime) and civil time (java.time with ZoneId rules). None is interchangeable with the others; actual clock resolution and deployed time-zone data remain host properties. | [D148](#source-d148), [D149](#source-d149), [D150](#source-d150) |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | platform_api | JDK21 Random is a seedable simulation PRNG explicitly unsuitable for cryptographic use. SecureRandom instead uses a provider-defined entropy/PRNG implementation. This host-level distinction does not claim every Clojure random function has identical algorithm or seed semantics. | [D152](#source-d152), [D151](#source-d151) |
| [F30.cryptography](../detail-features/f30.md#f30cryptography) Cryptographic primitives | platform_api | Oracle JDK21 documents SUN/SunJCE/SunJSSE and other providers for digests, ciphers, MACs and key derivation. Availability/policy vary by JVM build/provider; algorithm names or defaults are not security certification. Specify mode, padding, keys and trust policy deliberately. | [D154](#source-d154) |
| [F30.configuration](../detail-features/f30.md#f30configuration) Configuration and environment | third_party | Aero loads EDN resources with environment/profile conversions, without establishing a general schema. On the JVM, the inspected rolling TomlJ construction additionally loads configuration and checks typed bindings/unknown fields, with explicit application range checks. Parse success alone is not business validation. | [D156](#source-d156), [D139](#source-d139) |
| [F30.logging](../detail-features/f30.md#f30logging) Logging and tracing | platform_api | JDK21 Logger routes level-filtered LogRecords to configured handlers; records carry message, parameters and source metadata. Serialized parameters become strings and inferred source locations may be approximate/spoofed. Structured fields, exporter schema and durable audit delivery therefore require deliberate policy. | [D162](#source-d162), [D163](#source-d163) |
| [F30.serialization](../detail-features/f30.md#f30serialization) Structured serialization | standard_library | Clojure EDN read/read-string decode one supported data value with controlled tag readers; EDN assigns tag semantics to their owner. Printing compatible data and reading it is not arbitrary-object serialization or automatic schema migration; unknown tags and user callbacks require explicit policy. | [D158](#source-d158), [D157](#source-d157), [S11](../profiles/clojure.md#source-s11) |
| [F30.buffered_io](../detail-features/f30.md#f30buffered_io) Buffered stream IO | standard_library | clojure.java.io constructs JVM buffered byte/text streams. InputStream reads can be short; OutputStream failures can follow partial writes, while flush only passes buffered data toward the OS. Close explicitly and handle exceptions; cancellation and physical durability are stream/provider-specific. | [D120](#source-d120), [D159](#source-d159), [D160](#source-d160) |
| [F30.paths](../detail-features/f30.md#f30paths) Path manipulation | platform_api | JDK21 Path resolve/normalize use the filesystem provider. normalize is lexical and can change meaning around symlinks; toRealPath performs filesystem access but still is not a race-free authorization boundary. Destination confinement needs independent policy. | [D116](#source-d116) |
| [F30.directory_walk](../detail-features/f30.md#f30directory_walk) Directory traversal | platform_api | Files.walkFileTree is depth-first with unspecified sibling order, no link following by default and visitor-controlled failure/termination. FOLLOW_LINKS checks ancestor cycles and reports FileSystemLoopException. Permission/provider errors and concurrent changes require handling, not a snapshot assumption. | [D115](#source-d115) |
| [F30.temporary_files](../detail-features/f30.md#f30temporary_files) Temporary files and directories | platform_api | Files.createTempFile/createTempDirectory create unique resources and can set attributes atomically; unsupported attributes or IO fail. Default permissions may be stricter than legacy temp creation, not uniformly specified. Delete/DELETE_ON_CLOSE or another explicit lifetime policy is still required. | [D115](#source-d115) |
| [F30.atomic_file_replace](../detail-features/f30.md#f30atomic_file_replace) Atomic file replacement | platform_api | Files.move with ATOMIC_MOVE is atomic only if the provider supports it; other options are ignored and existing-target replacement is implementation-specific. Unsupported/cross-store moves can fail. It does not promise crash durability or safe fallback from failed non-atomic moves. | [D115](#source-d115) |
| [F30.file_watching](../detail-features/f30.md#f30file_watching) File change notifications | platform_api | WatchService may coalesce or lose events and signals OVERFLOW; consumers must rescan and reset keys. Detection/order are platform-dependent, and a modify event does not mean writing has finished. Closing the service wakes blocked consumers but is not reconciliation. | [D117](#source-d117) |
| [F30.cli_arguments](../detail-features/f30.md#f30cli_arguments) Command line parsing | partial | Separately installed first-party tools.cli parse-opts returns options, positional arguments, usage summary and errors, with parse/validate callbacks. Callers must inspect errors; defaults computed by :default-fn are not validated. Subcommand routing is an application-level construction, not inferred from option parsing. | [D155](#source-d155) |
| [F30.subprocess_pipes](../detail-features/f30.md#f30subprocess_pipes) Subprocess streams and lifecycle | platform_api | ProcessBuilder offers PIPE, inherited/redirected streams and merged stderr. JDK Process warns that finite native buffers can block/deadlock unless streams are serviced. Waiting or timing out does not automatically drain, close, cancel or reap every descendant. | [D118](#source-d118), [D119](#source-d119) |
| [F30.tcp](../detail-features/f30.md#f30tcp) TCP connections and listeners | platform_api | JDK21 Socket/ServerSocket provide connect/listen/accept and byte streams. Reads can be short; connect/read/accept timeouts use zero for indefinite waits, and read/accept timeout leaves the socket/listener valid. Explicit close and accepted-connection ownership remain necessary. | [D121](#source-d121), [D161](#source-d161), [D159](#source-d159) |
| [F30.udp](../detail-features/f30.md#f30udp) UDP datagrams | platform_api | DatagramSocket receive returns a packet with source address/port and received length; oversized datagrams truncate to the supplied capacity. Timeout and interrupt behavior are documented separately and do not confer delivery reliability or a stream abstraction. | [D122](#source-d122) |
| [F30.dns](../detail-features/f30.md#f30dns) Name resolution | partial | JDK21 InetAddress resolves through host/provider facilities and caches successful/failed lookups according to security policy. The inspected synchronous API does not establish an application-cancellable deadline or universal result-selection order; qualify resolver settings and retry/address strategy per deployment. | [D123](#source-d123) |
| [F30.url_processing](../detail-features/f30.md#f30url_processing) URL parsing and encoding | platform_api | JDK21 URI parses/constructs and resolves URI components; component constructors quote characters and syntax failures are explicit. This is not HTTP form encoding or destination safety: scheme, credentials, redirects and resolved-network-address policy remain separate. | [D124](#source-d124) |
| [F30.tls](../detail-features/f30.md#f30tls) TLS connections | platform_api | JVM JSSE supplies TLS through SSLContext/trust managers and configurable protocols. Raw SSLSocket/SSLEngine require explicit endpoint identification; certificate-chain checking alone is not hostname verification. SunJSSE truststore lookup and disabled algorithms are provider configuration, not universal CLJS/OS policy. | [D133](#source-d133), [D154](#source-d154) |
| [F30.http_client](../detail-features/f30.md#f30http_client) HTTP requests | platform_api | JDK21 HttpClient sends synchronous/asynchronous requests and returns status, headers and chosen body handling. It prefers HTTP/2 but can use HTTP/1.1. Built-in body handlers do not reject status codes automatically; application policy must inspect them. | [D125](#source-d125), [D126](#source-d126), [D130](#source-d130) |
| [F30.http_server](../detail-features/f30.md#f30http_server) HTTP serving | platform_api | JDK21 HttpServer uses literal case-sensitive longest-prefix contexts and an executor. The built-in server has configurable header, connection and request/response limits, several unlimited by default; it is a lightweight platform server, not evidence of production hardening. | [D128](#source-d128), [D132](#source-d132) |
| [F30.http_streaming](../detail-features/f30.md#f30http_streaming) HTTP body streaming | platform_api | JDK21 body handlers expose InputStream/publisher bodies. Consume, close or cancel explicitly: unfinished bodies can stall shutdown. Streaming does not establish universal size or cleanup-time bounds. | [D125](#source-d125), [D130](#source-d130) |
| [F30.http_pooling](../detail-features/f30.md#f30http_pooling) HTTP connection reuse | partial | HttpClient instances normally own reusable, unshared connection pools. Consumption/cancellation affects reuse. Portable pool concurrency and idle-lifetime bounds remain unqualified by the inspected public API. | [D125](#source-d125) |
| [F30.http_timeouts](../detail-features/f30.md#f30http_timeouts) HTTP deadlines and cancellation | platform_api | Client connectTimeout applies only to new connections; request timeout is indefinite when unset. Streaming body waits require separate handling. Interrupt/future cancellation attempts exchange cancellation, but requests may already have been sent and resource release can be asynchronous. | [D126](#source-d126), [D127](#source-d127), [D125](#source-d125) |
| [F30.http_redirects](../detail-features/f30.md#f30http_redirects) HTTP redirect policy | partial | HttpClient defaults to NEVER; NORMAL disallows HTTPS-to-HTTP downgrade, while 301/302 can rewrite POST to GET. These policies do not establish an application destination allowlist or comprehensive credential-forwarding policy; use manual redirect decisions when those guarantees are required. | [D126](#source-d126), [D131](#source-d131) |
| [F30.http_cookies](../detail-features/f30.md#f30http_cookies) HTTP cookie handling | platform_api | HttpClient accepts a CookieHandler; JDK21 CookieManager separates store and acceptance policy, defaulting to an in-memory store and ACCEPT_ORIGINAL_SERVER. Indexed official documentation establishes this mechanism, not persistent storage, modern-browser SameSite parity or a universal security policy. | [D126](#source-d126), [D134](#source-d134) |
| [F30.websockets](../detail-features/f30.md#f30websockets) WebSocket messaging | platform_api | JDK21 WebSocket supplies asynchronous sends and demand-controlled receive callbacks; messages may span callbacks distinguished by the last flag. Applications own accumulation/size limits and close sequencing; abort closes input/output and can fail pending sends, not deliver a graceful peer acknowledgement. | [D129](#source-d129) |
| [F30.csv](../detail-features/f30.md#f30csv) CSV processing | partial | Separately installed first-party data.csv lazily reads vectors and writes configurable separator/quote/newline dialects. Inspected rolling source doubles quotes and throws for unterminated or invalid quoted fields; it does not enforce equal row widths. Keep readers alive through realization and bound table/field size. | [D136](#source-d136), [D137](#source-d137) |
| [F30.xml](../detail-features/f30.md#f30xml) XML processing | partial | Separately installed first-party data.xml provides lazy StAX events/trees and XML emission. Documented defaults disable external entities but enable DTD support and entity replacement, with validation false. Provider expansion limits, resolver authority and total input/output budgets need separate configuration. | [D138](#source-d138) |
| [F30.toml](../detail-features/f30.md#f30toml) TOML processing | third_party | Rolling TomlJ on the JVM parses/emits TOML 1.1.0 with an explicit 1.0.0 mode; typed getters map numbers and java.time values. Check hasErrors before using recovered results; wrong-type getters fail. These current README contracts are not attributed to the unavailable fixed 1.1.1 API. | [D139](#source-d139) |
| [F30.compression](../detail-features/f30.md#f30compression) Compression streams | platform_api | JDK21 GZIPInputStream/OutputStream provide streaming gzip with corruption/IO errors and explicit finish/close behavior. Buffer size is not a decompression quota; writes can block, and finish does not close the underlying stream. Enforce total output/work limits separately. | [D140](#source-d140), [D141](#source-d141) |
| [F30.archives](../detail-features/f30.md#f30archives) Archive processing | platform_api | JDK21 ZipInputStream enumerates entry names and streams inflated bytes with ZIP/IO failures; it does not itself create destination files. Any extractor must validate paths/symlinks and count total entries/bytes. readAllBytes can exhaust memory; close after partial-error states. | [D142](#source-d142) |
| [F30.database_driver_api](../detail-features/f30.md#f30database_driver_api) Database driver interfaces | platform_api | JDBC DriverManager, Connection and Statement form a driver-neutral JVM interface, with explicit driver discovery and query/resource operations. Class-loader visibility and driver/DBMS support matter; this interface does not supply an installed JDBC driver or a server engine. | [D143](#source-d143), [D144](#source-d144), [D145](#source-d145) |
| [F30.embedded_database](../detail-features/f30.md#f30embedded_database) Embedded database access | third_party | Xerial sqlite-jdbc supplies an embedded SQLite JDBC binding with native deployment/classifier and extraction requirements. Record its actual engine/build version separately. SQLite allows one writer; WAL permits snapshot readers, while shared-cache/read_uncommitted changes isolation. This is not every JDBC backend. | [D146](#source-d146), [D147](#source-d147) |
| [F30.database_transactions](../detail-features/f30.md#f30database_transactions) Database transaction APIs | platform_api | JDBC connections default to auto-commit; explicit transactions use commit/rollback and supported isolation levels. Closing an active transaction or changing isolation mid-transaction is implementation-defined. Statement.cancel depends on driver/DBMS support and does not establish rollback or server quiescence. | [D144](#source-d144), [D145](#source-d145) |
| [F30.monotonic_clock](../detail-features/f30.md#f30monotonic_clock) Monotonic elapsed time | platform_api | System.nanoTime is an elapsed-time source with a common arbitrary origin only within one JVM. Nanosecond units do not promise nanosecond resolution; use differences and account for overflow. Cross-process comparison and portable suspension accounting are not qualified. | [D148](#source-d148) |
| [F30.calendar_timezones](../detail-features/f30.md#f30calendar_timezones) Calendar and time zone conversion | platform_api | ZonedDateTime resolves gaps by shifting forward and overlaps by retaining a valid previous offset or choosing the earlier one; explicit overlap selection is available. ZoneRulesProvider exposes provider-specific versions, but actual TZDB revision/history depends on the deployed JVM/provider. | [D149](#source-d149), [D150](#source-d150) |
| [F30.secure_random](../detail-features/f30.md#f30secure_random) Cryptographic random bytes | platform_api | JDK21 SecureRandom supplies provider-backed nextBytes; initial self-seeding, explicit seeds and reseed differ. Entropy gathering may block; unsupported reseed or unavailable strong algorithms can fail. Record algorithm/provider and operational failure handling rather than substituting Random or assuming caller seeds are secure. | [D151](#source-d151) |
| [F30.hashing](../detail-features/f30.md#f30hashing) Checksums and cryptographic digests | platform_api | JDK21 MessageDigest exposes incremental update/digest/reset, including required SHA-256. Oracle providers separately supply MAC and password-derivation services. A digest/checksum is not keyed authentication or password hashing, and algorithm availability is not a security-strength endorsement. | [D153](#source-d153), [D154](#source-d154) |
| [F30.metrics](../detail-features/f30.md#f30metrics) Metrics instrumentation | third_party | Iapetos registers counters, gauges and bucketed histograms and exports text or pushes to a gateway. Label values are retained indefinitely and must be bounded to avoid memory exhaustion. Registry aggregation, exposition transport and downstream Prometheus retention are distinct responsibilities. | [D164](#source-d164) |

## F31

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | deps.edn describes Maven/git/local coordinates; exact git commit identity is not trust. | [S7](../profiles/clojure.md#source-s7) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | standard_library | clojure.test supplies deftest and fixtures; test-loading configuration matters. | [S10](../profiles/clojure.md#source-s10) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | tooling | Namespace AOT emits JVM classfiles; Clojure/JVM runtime closure is still required. | [S9](../profiles/clojure.md#source-s9) |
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

[Clojure core loop/comprehension API](https://clojure.github.io/clojure/clojure.core-api.html)

Inspected: while macro, for lazy comprehension, doseq and with-open forms.

Limits: Selected documentary review; no execution or benchmark.

## Source D2

[PersistentList 1.12.4 implementation](https://raw.githubusercontent.com/clojure/clojure/clojure-1.12.4/src/jvm/clojure/lang/PersistentList.java)

Inspected: Final first/rest/count fields, cons linking old tail and next/pop.

Limits: Selected documentary review; no execution or benchmark.

## Source D3

[Clojure Vars reference](https://clojure.org/reference/vars)

Inspected: Var roots/unbound state, dynamic thread bindings and conveyance, set! restrictions/result, compile-time :const inlining.

Limits: Rolling JVM reference interpreted with Clojure 1.12.4; :const, thread-bound Vars and host objects are not ordinary local reassignment or portable CLJS runtime rules.

## Source D4

[Clojure evaluation reference](https://clojure.org/reference/evaluation)

Inspected: Symbol resolution and errors, lexical lookup, vector order, undefined map/set/metadata-map order, ordinary call operator/operand order.

Limits: Rolling reference; scoped to established 1.12 semantics; special forms/macros may differ.

## Source D5

[Clojure 1.12.4 core implementation](https://raw.githubusercontent.com/clojure/clojure/clojure-1.12.4/src/clj/clojure/core.clj)

Inspected: Full selected definitions: and/or (787-808), doseq (3013-3069), dotimes (3106-3122), for (4361-4445), trampoline (5942-5958), while (5974-5982), letfn (6176-6186), and *assert* documentation.

Limits: Fixed clojure-1.12.4 tag, JVM implementation. Selected function/macro inspection only, not full compiler/runtime audit or execution; chunk paths and long coercion matter.

## Source D6

[Clojure learn: flow control](https://clojure.org/guides/learn/flow)

Inspected: Expression results, branching, doseq/for nesting, loop/recur value example and try/catch/finally/with-open construction.

Limits: Rolling official guide; examples read as documented constructions, never executed; lazy traversal is not resource lifetime management.

## Source D7

[Clojure functional programming rationale](https://clojure.org/about/functional_programming)

Inspected: Lexical closures and immutable locals; recur targets nearest enclosing loop/function; general JVM tail-call limitation.

Limits: JVM-specific rationale; nearest-target rule separates recur from arbitrary labeled exits and mutual tail-call guarantees.

## Source D8

[ClojureScript differences](https://clojurescript.org/about/differences)

Inspected: JavaScript platform, no reified Vars, dynamic binding distinction, same core special forms/evaluation, :const and assertion/arity differences.

Limits: Rolling CLJS comparison, no pinned compiler release or backend audit. Used only to prevent transferring JVM-specific thread/Var/Throwable/long claims to CLJS.

## Source D9

[Clojure spec guide](https://clojure.org/guides/spec)

Inspected: Spec predicates and clojure.spec.alpha scope; instrumentation checks :args but not :ret/:fn, test check generates cases and checks results; overhead and disabling instrumentation.

Limits: Official rolling guide with 1.12.0 setup example; library/testing contracts, not inductive loop preservation or total-correctness proof.

## Source D10

[Clojure datatypes](https://clojure.org/reference/datatypes)

Inspected: defrecord named immutable fields, persistent map behavior/constructors and deftype mutable field distinction.

Limits: Rolling official reference paired with Clojure 1.12.4 JVM; immutable field is not deep referent immutability.

## Source D11

[Clojure destructuring guide](https://clojure.org/guides/destructuring)

Inspected: Nested sequential binding examples, rest, missing values as nil and extra values ignored; associative destructuring.

Limits: Rolling official guide; binding convenience, not structural case selection or exhaustive validation.

## Source D12

[core.match pattern overview](https://github.com/clojure/core.match/wiki/Overview)

Inspected: Vector/sequence/map patterns, :only, :or red-black-tree example, :guard/:as; computed Java Date IMatchLookup extension example.

Limits: Unversioned contribution wiki; documented constructions, not proof of release-specific exhaustive diagnostics or callback evaluation counts.

## Source D13

[core.match provider README](https://github.com/clojure/core.match)

Inspected: Artifact 1.1.1, separate dependency and Clojure/ClojureScript support statement.

Limits: First-party contributed library, not automatically clojure.core/standard distribution; wiki/API snapshot not release-verified source.

## Source D14

[Clojure comparator guide](https://clojure.org/guides/comparators)

Inspected: Total-order obligations, numeric/noncomparable types, boolean comparator adaptation, NaN counterexample and decorate-sort key caching.

Limits: Official rolling guide; invalid comparators can throw or misorder; no deterministic callback count or universal NaN-safe order.

## Source D15

[Clojure transients](https://clojure.org/reference/transients)

Inspected: Structural sharing, original persistent preservation, capture returned values, persistent! invalidation and single-threaded use.

Limits: Rolling official reference; removal of thread check since 1.7 is not removal of single-thread-use obligation. Performance examples not executed.

## Source D16

[JDK 21 LinkedList](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/LinkedList.html)

Inspected: Doubly linked List/Deque, nearest-end indexed traversal, structural modification and best-effort fail-fast iterators.

Limits: Java SE 21 host API reached through JVM interop, not persistent Clojure or ClojureScript collection semantics.

## Source D17

[JDK 21 ArrayDeque](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/ArrayDeque.html)

Inspected: Resizable array deque, both-end operations, null exclusion, amortized bounds and fail-fast caveats.

Limits: Java SE 21 host API; not synchronized and no fixed maximum capacity/resource guarantee.

## Source D18

[JDK 21 PriorityQueue](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/PriorityQueue.html)

Inspected: Heap priority ordering, arbitrary tied minimum, no nulls, growth and operation costs; iterator not priority-ordered.

Limits: Java SE 21 host API; not synchronized and backing growth policy unspecified.

## Source D19

[JDK 21 Arrays sorting and search](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/Arrays.html)

Inspected: Object comparator sort stability, adaptive merge strategy and temporary reference storage; int binarySearch duplicate/result/range contracts; primitive Dual-Pivot Quicksort note.

Limits: Java SE 21; object and primitive algorithms differ. No comparator-failure rollback or primitive-sort workspace guarantee established.

## Source D20

[Apache Commons Numbers Arrays Selection 1.3](https://commons.apache.org/proper/commons-numbers/commons-numbers-arrays/apidocs/org/apache/commons/numbers/arrays/Selection.html)

Inspected: Single-index adaptive quickselect linear worst-case; multiple-index fallback, partially ordered array, selected-index interactions, Double.compare order and bounds.

Limits: Separately acquired JVM library; double/int APIs since 1.2, long since 1.3. Mutation and key-index-array mutation matter; no execution or portability to CLJS.

## Source D21

[JDK 21 String representation and indexing](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/String.html)

Inspected: UTF-16 codePoint traversal and unpaired surrogates; indexOf, substring bounds and API behavior.

Limits: Java SE 21 host scope; not ClojureScript or an all-scalar string invariant.

## Source D22

[JDK 21 Character Unicode version](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Character.html)

Inspected: Unicode Conformance (15.0) and UTF-16 character representations.

Limits: Character property version; no qualification of every provider's locale tables.

## Source D23

[JDK 21 Pattern](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/regex/Pattern.html)

Inspected: Unicode \X/b{g}, properties, canonical equivalence, NFA ordered alternation and unsupported Perl constructs.

Limits: Java SE 21 engine; no universal linear-time or timeout guarantee.

## Source D24

[JDK 21 normalization](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/text/Normalizer.html)

Inspected: normalize/isNormalized and four named Unicode forms.

Limits: Explicit Java host transformation; no automatic storage normalization.

## Source D25

[Clojure contrib interpolation](https://clojure.github.io/core.incubator/clojure.core.strint-api.html)

Inspected: << macro, ~{} value/~() expression evaluation and str expansion.

Limits: Documentation labelled 0.1.5 in development; not core-language or CLJS qualification.

## Source D26

[Clojure string library 1.12.4](https://clojure.github.io/clojure/clojure.string-api.html)

Inspected: Host/eager library model, index-of, join, regex replacement and split limit/trailing empty fields.

Limits: JVM strings; eager result allocation and host regex rules, not uniform CLJS behavior.

## Source D27

[JDK 21 Formatter](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/Formatter.html)

Inspected: Flags, Width, Precision, argument conversions and IllegalFormat exception conditions.

Limits: Locale-sensitive host formatting; legal huge widths still consume resources.

## Source D28

[JDK 21 byte buffers](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/nio/ByteBuffer.html)

Inspected: Binary data, byte order, primitive get/put, aliasing views and direct-buffer allocation costs.

Limits: Host binary layout, not Clojure persistent collections or a portable wire protocol.

## Source D29

[JDK 21 collation](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/text/Collator.html)

Inspected: Named-locale getInstance witness, strengths, decomposition and CollationKey restrictions.

Limits: Provider/data release not pinned by these API contracts; named locale alone is insufficient for replay.

## Source D30

[JDK 21 character decoding](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/nio/charset/CharsetDecoder.html)

Inspected: Malformed/unmappable distinctions, report/replace/ignore, default REPORT and stateful buffers.

Limits: Host charsets; error policy must be chosen independently from convenience String conversion.

## Source D31

[JDK 21 character encoding](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/nio/charset/CharsetEncoder.html)

Inspected: Malformed UTF-16 versus unmappable character; report/replace/ignore defaults and partial progress.

Limits: Host encoders are stateful and not thread safe.

## Source D32

[JDK 21 Base64 variants](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/Base64.html)

Inspected: Basic and URL alphabet rejection versus MIME skipping and line rules.

Limits: Base64 variant is protocol policy; MIME acceptance is not strict validation.

## Source D33

[JDK 21 Base64 decoder](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/Base64.Decoder.html)

Inspected: Optional omitted padding, required correct present padding, exception and allocation behavior.

Limits: Whole-array versus streaming errors differ; no installed-runtime testing.

## Source D34

[JLS 21 numeric formats](https://docs.oracle.com/javase/specs/jls/se21/html/jls-4.html)

Inspected: 4.2 signed widths, binary32/64, special values and Java integer overflow semantics.

Limits: JVM host primitives, not proof that every Clojure arithmetic operation uses Java's unchecked mode.

## Source D35

[JLS 21 shifts](https://docs.oracle.com/javase/specs/jls/se21/html/jls-15.html)

Inspected: 15.19 low-five/low-six shift masks, left shift and sign/zero-extending right shift.

Limits: Applied only to the inspected Clojure JVM primitive lowering.

## Source D36

[Clojure 1.12.4 Numbers implementation](https://raw.githubusercontent.com/clojure/clojure/clojure-1.12.4/src/jvm/clojure/lang/Numbers.java)

Inspected: BigInteger divide reduction/sign handling; long/int shift operators, bitOpsCast rejection and unchecked primitive addition.

Limits: Fixed tag source; boxed dispatch must not be generalized from a primitive overload.

## Source D37

[JDK 21 unsigned and radix long APIs](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Long.html)

Inspected: Unsigned divide/remainder/parse/format and signed parseLong radix and failure conditions.

Limits: Unsigned interpretation of signed long bits, not an unsigned Clojure type.

## Source D38

[JDK 21 double conversion](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Double.html)

Inspected: valueOf grammar, whitespace, NaN/infinity, nearest rounding and under/overflow; toString decimal selection.

Limits: Locale-neutral Java conversion; does not preserve arbitrary original spelling or NaN payload.

## Source D39

[JDK 21 arbitrary-precision integer](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/math/BigInteger.html)

Inspected: Arithmetic, virtual sign bits, divide errors, required/supported magnitude range.

Limits: Reference implementation also bounds magnitude by Integer.MAX_VALUE bits; memory is not infinite.

## Source D40

[JDK 21 decimal arithmetic](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/math/BigDecimal.html)

Inspected: Unscaled value/scale, MathContext precision/rounding, exact division failure, scale overflow, non-IEEE exceptional values.

Limits: Arbitrary coefficient but signed-32-bit scale; mathematical decimal is not IEEE decimal floating storage.

## Source D41

[Guava 33.4.8-jre saturating long arithmetic](https://guava.dev/releases/33.4.8-jre/api/docs/com/google/common/math/LongMath.html)

Inspected: saturatedAdd, saturatedSubtract, saturatedMultiply and saturatedPow endpoint contracts.

Limits: External JVM provider; saturation operations documented since 20.0.

## Source D42

[Apache Commons Numbers Complex 1.3](https://commons.apache.org/proper/commons-numbers/commons-numbers-docs/apidocs/org/apache/commons/numbers/complex/Complex.html)

Inspected: Immutable Cartesian values, arithmetic methods, C99 branch/special-value rules and no floating exception notification.

Limits: Separately acquired JVM provider; double components, not exact Clojure numeric-tower integration.

## Source D43

[JDK 21 incubator Vector API](https://docs.oracle.com/en/java/javase/21/docs/api/jdk.incubator.vector/jdk/incubator/vector/package-summary.html)

Inspected: Fixed lanes/types, masks/shuffles, species and witnessed array multiplication/tail handling.

Limits: Incubating host API, acceleration conditional on hardware/runtime; no benchmark or universal vectorization guarantee.

## Source D44

[Clojure math library 1.12.4](https://clojure.github.io/clojure/clojure.math-api.html)

Inspected: sin and sqrt domain/special-value contracts, Java Math delegation; APIs since 1.11.

Limits: JVM library; no exact rational transcendental result promise.

## Source D45

[JDK 21 Math precision](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Math.html)

Inspected: Accuracy/ulp/monotonicity introduction, roots/powers/log/trig operation set and implementation latitude.

Limits: Per-function bounds, not bit-identical cross-platform Math results.

## Source D46

[Apache Commons Statistics Mean](https://commons.apache.org/proper/commons-statistics/commons-statistics-descriptive/apidocs/org/apache/commons/statistics/descriptive/Mean.html)

Inspected: Empty/NaN/infinity cases, streaming update versus extended-sum/two-pass array route, count bound.

Limits: Rolling provider API (Mean since 1.1); release artifact not resolved here; no blanket exactness.

## Source D47

[Apache Commons Statistics Variance](https://commons.apache.org/proper/commons-statistics/commons-statistics-descriptive/apidocs/org/apache/commons/statistics/descriptive/Variance.html)

Inspected: Empty/singleton, n-1 default versus setBiased, West update versus corrected two-pass, unchecked count limit.

Limits: Rolling provider API (Variance since 1.1); release artifact not resolved here; order/algorithm can affect rounding.

## Source D48

[Clojure sequence contracts](https://clojure.org/reference/sequences)

Inspected: ISeq first/rest/end, persistent sequence versus stateful iterator, lazy Java Iterable pass and mutable array visibility.

Limits: Rolling reference scoped with 1.12.4 JVM; sequence persistence is not immutability of backing external objects.

## Source D49

[Clojure transducer contracts](https://clojure.org/reference/transducers)

Inspected: No intermediate aggregates, filter/map/transduce witness, order, sequence/eduction realization, reduced/completion protocol and process-local state.

Limits: Core since 1.7; rolling guide interpreted with fixed 1.12.4 implementation, not arbitrary JVM optimizer fusion.

## Source D50

[Clojure atoms and escaping closure witness](https://clojure.org/reference/atoms)

Inspected: Full memoize example returns closure retaining an atom; swap! CAS retry and side-effect-free callback requirement.

Limits: JVM reference; single-atom atomic update, not multi-reference transaction or exactly-once memoized computation.

## Source D51

[Clojure reducers and parallel fold](https://clojure.org/reference/reducers)

Inspected: Partition/reduce/combine contract, identity calls, order, unsupported collection fallback, concrete r/fold filter/map example.

Limits: JVM fork/join scope; no measured parallel speedup, and changed grouping does not certify non-associative equivalence.

## Source D52

[cloroutine provider boundary](https://github.com/leonoel/cloroutine)

Inspected: README rationale: generic macro-based stackless coroutine builder, Clojure/CLJS target claim, unsynchronized mutable objects and no execution model.

Limits: Unpinned master documentation; raw core source and GitHub code-content retrieval did not expose implementation. Constructions below are documentary witnesses, not installed compatibility.

## Source D53

[cloroutine generator construction](https://github.com/leonoel/cloroutine/blob/master/doc/01-generators.md)

Inspected: Complete gen-seq, dynamic tail, yield/no-op and generator macro construction; finite/infinite sequence examples.

Limits: Unpinned author guide; inspected code witness not executed. No abandoned-resource or cross-thread guarantee.

## Source D54

[cloroutine delimited-continuation construction](https://github.com/leonoel/cloroutine/blob/master/doc/04-delimited-continuations.md)

Inspected: Complete run/fork/shift/thunk/reset construction; per-call coroutine clone, repeated invocation and lexical stack-frame limit.

Limits: Unpinned author guide; clone does not establish deep snapshot isolation of captured references or arbitrary JVM stack capture.

## Source D55

[core.async suspended operations and lifecycle](https://clojure.github.io/core.async/clojure.core.async.html)

Inspected: <!/alts!/go/go-loop, channel close/draining and pending-put contract, go reclamation without resumption and blocking-IO warning.

Limits: Rolling separately acquired org.clojure first-party package; not core ISeq, not all JVM/CLJS implementation versions.

## Source D56

[core.async channel traversal witness](https://clojure.github.io/core.async/walkthrough.html)

Inspected: Setup names Clojure 1.12.0/core.async 1.8.741; full go/while/alts! loop, channel buffering/closure and timeout examples.

Limits: Documented construction; examples not executed and rolling API separately scoped. An endless loop must explicitly handle drained closed channels.

## Source D57

[Clojure once metadata semantics](https://clojure.org/news/2024/08/03/clojure-1-11-4)

Inspected: 1.11.4 release fixes: ^:once is a compiler hint allowing field clearing; recur cancels the hint.

Limits: Dated 2024-08-03 primary release note, compared with fixed 1.12.4 lazy-seq expansion; not a consumption type or runtime invocation guard.

## Source D58

[Clojure multimethod dispatch and hierarchy](https://clojure.org/reference/multimethods)

Inspected: Dispatch function, isa? vector dispatch, hierarchy, prefer-method and demonstrated ambiguous-method error.

Limits: Rolling Clojure reference; separate multimethod facility from first-argument protocol dispatch.

## Source D59

[Clojure JVM generated class representation](https://raw.githubusercontent.com/clojure/clojure/clojure-1.12.4/src/jvm/clojure/lang/Compiler.java)

Inspected: ObjExpr class emission uses ACC_FINAL; deftype immutable fields public final, mutable fields package access; captured environment fields and public constructor emission.

Limits: Fixed 1.12.4 JVM compiler source; not ClojureScript and not a language-wide privacy/security theorem.

## Source D60

[Clojure JVM proxy and bean implementation](https://raw.githubusercontent.com/clojure/clojure/clojure-1.12.4/src/clj/clojure/core_proxy.clj)

Inspected: Proxy method dispatch and superclass fallback; bean builds property-reader closures and delegates valAt through reflective getters; assoc snapshots.

Limits: Fixed 1.12.4 implementation; read-only bean view is live on reads, not setter syntax or a frozen snapshot; getters may have effects/fail.

## Source D61

[Clojure generated record operations](https://raw.githubusercontent.com/clojure/clojure/clojure-1.12.4/src/clj/clojure/core_deftype.clj)

Inspected: emit-defrecord ILookup valAt, IPersistentMap assoc/without and throwing Java Map mutation methods; positional factory arity guard.

Limits: Fixed 1.12.4 JVM source; generated record indexing is functional, not arbitrary bracket assignment.

## Source D62

[algo.generic arithmetic operators](https://clojure.github.io/algo.generic/clojure.algo.generic.arithmetic-api.html)

Inspected: Generic +,-,*,/ multimethod contracts, binary dispatch vectors, minimal operations and defmethod* cross-namespace division.

Limits: Separately acquired org.clojure library; API labelled 0.1.4-SNAPSHOT/in development, not core numeric operators or current-release qualification.

## Source D63

[Cats explicit and dynamic contexts](https://funcool.github.io/cats/latest/)

Inspected: 2.2.0-labelled introduction/platform list, Context/Functor protocol explanation, bind return dynamic context and with-context traversal examples.

Limits: Historical third-party provider scope; practical dynamic contexts are not demonstrated constraint-inferred dictionaries. No current JVM/CLJS compatibility claim.

## Source D64

[JDK service-provider loading boundary](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/ServiceLoader.html)

Inspected: JDK 21 provider interface/factory/constructor rules, module/JAR registration, lazy discovery/cache and ServiceConfigurationError.

Limits: Host discovery API is not by itself an application-versioned plugin ABI, Clojure protocol evolution or reload-state guarantee.

## Source D65

[Typed Clojure checker overview](https://typedclojure.org/)

Inspected: Optional checking, local inference, typed heterogeneous maps and flow-sensitive guards.

Limits: Rolling project site; optional checker is not native JVM or ClojureScript enforcement.

## Source D66

[Typed Clojure current project scope](https://github.com/typedclojure/typedclojure)

Inspected: README installation/version and compatibility scope; separate runtime/checker modules.

Limits: Rolling README advertises stable 1.3.0 with Clojure 1.12.5/JDK21+; latest API is not pinned to that release or the owner's 1.12.4 baseline.

## Source D67

[Typed Clojure current runtime/checker API](https://api.typedclojure.org/latest/typed.clj.runtime/clojure.core.typed.html)

Inspected: ann, ann-datatype/protocol/record, bounds/variance, cf/check-ns options, cast, defalias, :forall, loop, Java nullability overrides and tc-ignore.

Limits: Rolling latest API; selected JVM-oriented contracts, not all-language soundness. Default check-ns can require namespaces before checking.

## Source D68

[Historical core.typed type grammar](https://clojure.github.io/core.typed/)

Inspected: 0.3.25 in-development reference: All, I, U, HMap, TFn, Val, CountRange/ExactCount, Difference/Assoc/Get.

Limits: Historical provider evidence only; no current 1.3.0/1.4.0 or Clojure 1.12 compatibility inferred.

## Source D69

[Clojure namespace reference](https://clojure.org/reference/namespaces)

Inspected: Namespace maps, qualification, aliases, refer and namespace switching.

Limits: Rolling official JVM reference paired with unchanged 1.12.4 owner scope.

## Source D70

[Clojure library loading reference](https://clojure.org/reference/libs)

Inspected: Named classpath libraries, require and root-resource/class/source loading precedence.

Limits: Library loading is not signature-only type checking or guaranteed side-effect-free initialization.

## Source D71

[LaTTe proof-language construction](https://github.com/latte-central/LaTTe)

Inspected: README lambdaD embedded language, implication-reflexivity proof and experimental kernel/axiom boundary.

Limits: Research proof DSL inside Clojure, not a verifier of arbitrary Clojure/JVM operations.

## Source D72

[LaTTe proof API](https://latte-central.github.io/LaTTe/latte.core.html)

Inspected: 1.0b10-SNAPSHOT definition, defaxiom, forall, have, proof, qed and parser recursion warning.

Limits: Snapshot proof-term interface; axioms require no proof, term checking is not whole-program totality.

## Source D73

[Discourje dynamic session verification construction](https://sungshik.github.io/papers/fm2024.pdf)

Inspected: FM2024 paper sections 1-3, figures 1-3 and algorithm caveats: defsession, monitor/link, transitions, mock channels and counted threads.

Limits: Author-hosted 2024 paper text read through p6; p3/p4/p6 screenshot attempts failed. Dynamic monitored-run guarantees, not static all-run proof or current artifact execution.

## Source D74

[Discourje provider scope](https://github.com/discourje/development)

Inspected: README project scope and 2024/2022/2020 research references.

Limits: Rolling development repository; src route failed; paper construction supports only its documented release-era mechanism.

## Source D75

[Typed Clojure author occurrence-typing construction](https://blog.ambrosebs.com/typed/clojure,/core.typed,/clojure/2013/08/16/first-steps-with-core-typed.html)

Inspected: Local collection count guard and dynamic nullable Atom copied into an immutable local; annotated inc-dynamic and failing Var refinement.

Limits: Primary author tutorial dated 2013-08-16; historical witness, not a current release soundness theorem.

## Source D76

[Java 22 foreign-memory arenas](https://docs.oracle.com/en/java/javase/22/docs/api/java.base/java/lang/foreign/Arena.html)

Inspected: Confined/shared/automatic/global lifetimes, custom slicing arena example and close concurrency/failure conditions.

Limits: Final JDK22 FFM API, an explicit JVM-host alternative to the dossier's earlier JDK21 scope; not ClojureScript.

## Source D77

[Java 22 memory segments](https://docs.oracle.com/en/java/javase/22/docs/api/java.base/java/lang/foreign/MemorySegment.html)

Inspected: Heap/native addresses, spatial/temporal/confinement checks, asReadOnly aliases, ofAddress and restricted reinterpret cleanup.

Limits: JDK22; read-only is per-view, restricted reinterpret can violate actual allocation bounds/lifetime.

## Source D78

[Java 22 native linker](https://docs.oracle.com/en/java/javase/22/docs/api/java.base/java/lang/foreign/Linker.html)

Inspected: Downcall/upcall construction, ABI descriptors, arena retention during calls and uncaught upcall exception termination.

Limits: JDK22 platform API via Java interop; native-access policy is not verification of C signatures or callback quiescence.

## Source D79

[Java 22 memory layout](https://docs.oracle.com/en/java/javase/22/docs/api/java.base/java/lang/foreign/MemoryLayout.html)

Inspected: Explicit padding/struct/union/alignment examples and aligned versus unaligned access mode restrictions.

Limits: JDK22; target ABI padding and byte order remain caller obligations.

## Source D80

[Java 22 critical downcalls](https://docs.oracle.com/en/java/javase/22/docs/api/java.base/java/lang/foreign/Linker.Option.html)

Inspected: critical allowHeapAccess temporary address validity and short-call/no-upcall obligations.

Limits: JDK22; a call-scoped heap address does not establish a reusable arbitrary managed-object pinning contract.

## Source D81

[Netty reference-counted objects](https://netty.io/wiki/reference-counted-objects.html)

Inspected: Netty4 retain/release, deallocation at zero, illegal reuse, derived buffers sharing counts and retain on transfer.

Limits: Rolling Netty4-family wiki, not a pinned release or JVM-wide memory policy; leaks and premature release remain possible.

## Source D82

[Java 21 Cleaner](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/ref/Cleaner.html)

Inspected: Phantom-reachability cleaning, explicit clean, at-most-once action, capture hazards, ignored action exceptions and exit limits.

Limits: JDK21; cleaners are not deterministic destructors or resurrection hooks.

## Source D83

[Java 21 weak references](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/ref/WeakReference.html)

Inspected: Atomic clearing of weakly reachable groups and separately timed reference-queue enqueuing.

Limits: JDK21 platform mechanism; clearing/queuing has no application deadline.

## Source D84

[Java 21 G1 collector](https://docs.oracle.com/en/java/javase/21/gctuning/garbage-first-g1-garbage-collector1.html)

Inspected: G1 reachability marking/root traversal, copying, SATB retained garbage, heap sizing and periodic collection controls.

Limits: Selected G1 sections of JDK21 guide; page also contains legacy editorial fragments not relied upon; pause goals not real-time guarantees.

## Source D85

[Java 21 read/write lock](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/concurrent/locks/ReentrantReadWriteLock.html)

Inspected: CachedData/RWDictionary examples, read/write exclusion, finally unlock, fairness and downgrade/no-upgrade limitations.

Limits: JDK21 cooperative lock protocol only; escaped aliases and accesses that bypass locks are not prevented.

## Source D86

[Java 21 atomic references](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/concurrent/atomic/AtomicReference.html)

Inspected: Compare/exchange and volatile/acquire/release/plain modes of get/set operations.

Limits: JDK21 platform alternative to Clojure Atom; no multi-location transaction or MMIO inference.

## Source D87

[Java 21 variable-handle ordering](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/invoke/VarHandle.html)

Inspected: Plain/opaque/acquire-release/volatile ordering and access-mode override of declaration-site volatile.

Limits: JDK21; synchronization order alone is not a device register access contract.

## Source D88

[Missionary task cleanup tutorial](https://github.com/leonoel/missionary/blob/master/doc/tutorials/hello_task.md)

Inspected: sp/? asynchronous composition, join cancels sibling and waits for graceful cleanup; try/finally example and blocking-executor warning.

Limits: Rolling master tutorial; JVM and CLJS differ for top-level blocking ?, no release-wide compatibility or latency qualification.

## Source D89

[Missionary task cancellation implementation/API](https://github.com/leonoel/missionary/blob/master/src/missionary/core.cljc)

Inspected: sp and ? suspension/cancellation, compel no-op cancellation wrapper, holding try/finally lock release.

Limits: Rolling source; cooperative task contracts do not force arbitrary blocking code to terminate.

## Source D90

[Missionary author async-finally construction](https://github.com/leonoel/missionary/issues/70)

Inspected: Author's future! implementation and explicit finally cancel then await child; distinction from proposed memo TODO.

Limits: Historical 2022 author construction, not a released async-resource abstraction; current API inspected separately.

## Source D91

[Clojure Graal native-image construction](https://github.com/clj-easy/graal-docs)

Inspected: Concrete Clojure 1.12.0 native-image example with reflection/type-hint repair; configuration/eval limitations.

Limits: Rolling community provider guide with historical Graal examples; not all Clojure dependencies or OS-free execution.

## Source D92

[GraalVM JDK22 Native Image](https://www.graalvm.org/jdk22/reference-manual/native-image/)

Inspected: Executable includes reachable application/library/language-runtime code; target OS/architecture and closed-world metadata requirements.

Limits: Fixed JDK22 documentation; reduced runtime is not no runtime or bare metal, and no speed claims adopted.

## Source D93

[Cats Maybe API](https://funcool.github.io/cats/latest/api/cats.monad.maybe.html)

Inspected: Just/Nothing constructors, predicates and from-maybe fallback.

Limits: Cats 2.2.0 historical API; dynamic variants, no static exhaustive matching or current JVM/CLJS qualification.

## Source D94

[Cats Either API](https://funcool.github.io/cats/latest/api/cats.monad.either.html)

Inspected: Left/Right, branch, branch-right/bind and try-either.

Limits: Cats 2.2.0; callback failures are not automatically converted by branch-right.

## Source D95

[Farolero recovery restarts](https://github.com/IGJoshua/farolero)

Inspected: restart-case/invoke-restart, handler-bind/cerror/continue, default debugger and lazy dynamic-extent failure.

Limits: README advertises 1.5.1; rolling implementation not pinned. CLJS debugger limitations explicit.

## Source D96

[Beichte effect-analysis contract](https://github.com/replikativ/beichte)

Inspected: Four-level effects, orthogonal flags, compilable? budgets, custom registries and higher-order join.

Limits: Unpinned main; JDK11+/Clojure1.12+ advertised; analyzer output is not a language-enforced effect type.

## Source D97

[Beichte inference implementation](https://raw.githubusercontent.com/replikativ/beichte/main/src/beichte/analyze.clj)

Inspected: source-var and infer-effect: registry/cache, missing source -> :io, cycles and selected AST cases.

Limits: Rolling implementation; no soundness qualification. Higher-order/local/interop handling needs adversarial validation.

## Source D98

[SCI capability injection and allow lists](https://github.com/babashka/sci)

Inspected: eval-string namespace function injection, allow/deny, classes and unrestricted mode.

Limits: External rolling interpreter, not ordinary host Clojure isolation; reachable host objects/selected functions retain authority.

## Source D99

[Java 21 process termination](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Runtime.html)

Inspected: JVM shutdown/termination and halt security-check/immediate-termination distinction.

Limits: JDK21 platform contract; does not run finally/shutdown hooks after successful halt.

## Source D100

[Clojure checked-exception design decision](https://archive.clojure.org/design-wiki/display/design/Improvements%2Bto%2Binterop%2Bfrom%2BJava.html)

Inspected: IFn.invoke discussion and Rich Hickey's implemented removal of Java checked-exception obligation.

Limits: Historical 2011 primary design record, paired with current ordinary fn/try forms; not every optional checker.

## Source D101

[Darkleaf effect source-access investigation](https://github.com/darkleaf/effect)

Inspected: Repository exposed file inventory and minimal README only; raw master/Readme.md retrieval failed.

Limits: No handler implementation or resumption contract established; do not infer capability from project name.

## Source D102

[Clojure agents and queued state transitions](https://clojure.org/reference/agents)

Inspected: Reactive agents, public state reads, one action at a time, sender ordering and transaction-delayed sends.

Limits: Rolling Clojure/JVM-oriented provider documentation; selected contracts, no ClojureScript or all-release qualification.

## Source D103

[Temporal Clojure workflow contracts](https://github.com/manetu/temporal-clojure-sdk/blob/master/doc/workflows.md)

Inspected: History-driven recovery, determinism restrictions, workflow-ID conflict/reuse, get-version and continue-as-new.

Limits: External Manetu SDK rolling master plus Temporal Java SDK/server; not a release-pinned chapter or blanket side-effect deduplication guarantee.

## Source D104

[Temporal Clojure activity boundary](https://github.com/manetu/temporal-clojure-sdk/blob/master/doc/activities.md)

Inspected: Activity input/result checkpointing, retries and name/argument/result compatibility requirements.

Limits: Rolling provider docs; server durability and external-effect idempotency remain deployment/application obligations.

## Source D105

[Temporal Clojure distributed workers](https://github.com/manetu/temporal-clojure-sdk/blob/master/doc/workers.md)

Inspected: worker/start, task queues, cross-host workers and completion/error reporting to the server.

Limits: External JVM SDK/server deployment, not a portable language primitive.

## Source D106

[Temporal child lifecycle selected indexed chapter](https://cljdoc.org/d/io.github.manetu/temporal-sdk/2.3.0/doc/child-workflows)

Inspected: Indexed primary chapter: w/invoke, retry-options, timeouts and parent-close-policy.

Limits: 2.3.0 indexed chapter inspected; direct full-page and attempted GitHub chapter retrieval failed. Partial supervision credit only, not a verified general supervision tree.

## Source D107

[Temporal retry options selected indexed API](https://cljdoc.org/d/io.github.manetu/temporal-sdk/2.3.0/api/temporal.common)

Inspected: Indexed retry-options contract: maximum attempts, backoff, maximum interval and non-retryable error types.

Limits: 2.3.0 indexed API inspected, direct page inaccessible; do not conflate workflow retry with worker-process escalation.

## Source D108

[Clojure reader transformations and binding names](https://clojure.org/reference/reader)

Inspected: Reader dispatch, syntax-quote namespace resolution/gensyms, metadata, tagged readers and reader conditionals.

Limits: Rolling reference; reader conditionals since 1.7. User readtable inaccessible; symbol qualification is not scope-identity hygiene.

## Source D109

[Clojure reflection data API](https://clojure.github.io/clojure/clojure.reflect-api.html)

Inspected: reflect/type-reflect maps of bases, flags and members, ancestor option and Java/ASM reflectors.

Limits: Clojure 1.12.4-labelled API; clojure.reflect is marked alpha. Inspection is distinct from invocation or access bypass.

## Source D110

[Java 21 runtime member lookup](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Class.html)

Inspected: Class.getMethod selects a public method by runtime name and parameter classes; lookup/security failures.

Limits: JDK 21 host API through Clojure/JVM interop; no dynamic addition of JVM class members.

## Source D111

[Java 21 bounded stack walking](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/StackWalker.html)

Inspected: walk stream lifetime, lazy frame traversal, hidden/reflection frame defaults and optional retained class references.

Limits: JVM method frames, not arbitrary Clojure expression frames or a locals debugger.

## Source D112

[Typed Clojure noisy holes](https://api.typedclojure.org/latest/typed.clj.runtime/clojure.core.typed.hole.html)

Inspected: noisy-hole is Object/Any: expected narrower context yields feedback; execution throws.

Limits: Rolling latest optional Typed Clojure tooling; not base-language executable incomplete expressions.

## Source D113

[Tools.namespace dependency refresh](https://github.com/clojure/tools.namespace)

Inspected: Dependency/timestamp tracking, removing old definitions and ordered reload; AOT and stale-value/instance limitations.

Limits: Separately acquired first-party development tool; application state and existing object migration are not automatic.

## Source D114

[Malli serialization schema witness](https://github.com/metosin/malli/blob/master/docs/tips.md)

Inspected: Dependent String Schemas: :multi/:tuple schema with separate decoder, encoder and validator, plus schema traversal.

Limits: External rolling master provider; explicit data schemas and callbacks, not automatic reflection of arbitrary records or decoding-as-validation.

## Source D115

[JDK 21 Files](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/nio/file/Files.html)

Inspected: createTempFile, move ATOMIC_MOVE, walkFileTree and buffered readers.

Limits: Clojure/JVM platform API; filesystem-provider/OS limits, not CLJS.

## Source D116

[JDK 21 Path](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/nio/file/Path.html)

Inspected: normalize, resolve and toRealPath; symbolic-link differences.

Limits: Provider-specific, not a race-free confinement protocol.

## Source D117

[JDK 21 WatchService](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/nio/file/WatchService.html)

Inspected: OVERFLOW, reset/close, native/polling and event fidelity.

Limits: JVM platform API, not lossless journaling.

## Source D118

[JDK 21 ProcessBuilder](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/ProcessBuilder.html)

Inspected: start, environment/working directory and PIPE/merged redirects/errors.

Limits: Host executable and process authority.

## Source D119

[JDK 21 Process](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Process.html)

Inspected: Pipe capacity/deadlock and lifetime independent of references.

Limits: No process-tree cleanup guarantee.

## Source D120

[Clojure Java IO](https://clojure.github.io/clojure/clojure.java.io-api.html)

Inspected: IOFactory buffered stream/reader/writer and encoding/append options.

Limits: 1.12.4 generated API, JVM only.

## Source D121

[JDK 21 Socket](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/Socket.html)

Inspected: connect timeout and setSoTimeout; streams and platform socket options.

Limits: JVM platform; zero timeout infinite, timed-out reads leave socket valid.

## Source D122

[JDK 21 DatagramSocket](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/DatagramSocket.html)

Inspected: receive sender/length/truncation, timeout and interrupt conditions.

Limits: JVM UDP; no reliable-delivery claim.

## Source D123

[JDK 21 InetAddress](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/InetAddress.html)

Inspected: Resolver and positive/negative/stale TTL policy.

Limits: JVM resolver/provider behavior, not cancellable DNS deadline.

## Source D124

[JDK 21 URI](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/URI.html)

Inspected: Constructors, component quoting and parse failures.

Limits: URI syntax only, not safe-destination policy.

## Source D125

[JDK 21 HttpClient](https://docs.oracle.com/en/java/javase/21/docs/api/java.net.http/java/net/http/HttpClient.html)

Inspected: send/sendAsync, per-client pool, body lifetime and best-effort shutdown.

Limits: JVM HTTP/1.1 and HTTP/2 implementation, not CLJS.

## Source D126

[JDK 21 HttpClient builder](https://docs.oracle.com/en/java/javase/21/docs/api/java.net.http/java/net/http/HttpClient.Builder.html)

Inspected: connectTimeout, default TLS context, redirects NEVER and preferred HTTP/2 fallback.

Limits: Default implementation parameters vary; reusable connections bypass connect timeout.

## Source D127

[JDK 21 HttpRequest builder](https://docs.oracle.com/en/java/javase/21/docs/api/java.net.http/java/net/http/HttpRequest.Builder.html)

Inspected: timeout default infinite and exceptional completion; body publisher methods.

Limits: Response receipt is not a universal streamed-body deadline.

## Source D128

[JDK 21 HttpServer](https://docs.oracle.com/en/java/javase/21/docs/api/jdk.httpserver/com/sun/net/httpserver/HttpServer.html)

Inspected: createContext longest literal prefix, executor and backlog behavior.

Limits: jdk.httpserver host component; not a complete production server policy.

## Source D129

[JDK 21 WebSocket](https://docs.oracle.com/en/java/javase/21/docs/api/java.net.http/java/net/http/WebSocket.html)

Inspected: request demand is callback count, fragmentation, sendClose and abort.

Limits: Client API; caller must bound accumulation, not arbitrary server support.

## Source D130

[JDK 21 HTTP body handlers](https://docs.oracle.com/en/java/javase/21/docs/api/java.net.http/java/net/http/HttpResponse.BodyHandlers.html)

Inspected: Status not checked; stream/publisher/buffering handlers and subscriber construction.

Limits: JVM streaming, application resource/validation policies remain.

## Source D131

[JDK 21 redirect policy](https://docs.oracle.com/en/java/javase/21/docs/api/java.net.http/java/net/http/HttpClient.Redirect.html)

Inspected: NEVER/NORMAL/ALWAYS and status-dependent method conversion.

Limits: No application destination allowlist implied.

## Source D132

[JDK 21 lightweight server configuration](https://docs.oracle.com/en/java/javase/21/docs/api/jdk.httpserver/module-summary.html)

Inspected: Module HTTP server configuration properties.

Limits: JDK built-in implementation rather than universal server contract.

## Source D133

[JSSE 21 TLS policy](https://docs.oracle.com/en/java/javase/21/security/java-secure-socket-extension-jsse-reference-guide.html)

Inspected: Endpoint identification warning for raw SSLSocket/SSLEngine; TrustManagerFactory and default truststore selection.

Limits: JDK/provider configuration, not CLJS; custom trust managers/protocol overrides change assurance.

## Source D134

[CookieManager 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/CookieManager.html)

Inspected: Indexed official class introduction/constructors: CookieStore and CookiePolicy separation, in-memory default and ACCEPT_ORIGINAL_SERVER.

Limits: Full-page retrieval failed twice; only indexed official contract inspected, no persistence/export implementation audited.

## Source D135

[data.json codec](https://clojure.github.io/data.json/)

Inspected: read/write, bigdec versus Double, EOF and extra-data-fn trailing-input policy.

Limits: First-party separately installed data.json, generated 2.5.2-SNAPSHOT API; not bundled Clojure or a released-version claim.

## Source D136

[data.csv API](https://clojure.github.io/data.csv/)

Inspected: Lazy reader, separators/quotes and writer quoting/newline options.

Limits: First-party separately installed 1.0.2-SNAPSHOT API; resource lifetime belongs to caller.

## Source D137

[data.csv implementation](https://raw.githubusercontent.com/clojure/data.csv/master/src/main/clojure/clojure/data/csv.clj)

Inspected: read-quoted-cell malformed EOF/after-quote errors, row construction and write-cell doubling.

Limits: Rolling master source inspected, not executed or equated to a released artifact.

## Source D138

[data.xml API](https://clojure.github.io/data.xml/)

Inspected: Lazy StAX event/tree parse options and emit/emit-str; external entities false, DTD true defaults.

Limits: First-party separately installed 0.2.1-SNAPSHOT API; StAX provider resource limits remain separate.

## Source D139

[TomlJ parser/writer](https://github.com/tomlj/tomlj)

Inspected: README parse errors/result checks, TOML 1.1.0 versus V1_0_0, typed getters, java.time mapping and toToml.

Limits: Rolling Java provider README; fixed 1.1.1 Javadoc route failed, so current API not attributed to that release.

## Source D140

[GZIP input 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/zip/GZIPInputStream.html)

Inspected: Constructors, read blocking/count/corruption behavior and close.

Limits: Compressed input buffer size does not bound total decompressed output.

## Source D141

[GZIP output 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/zip/GZIPOutputStream.html)

Inspected: write, syncFlush and finish without closing underlying stream.

Limits: JVM host API; compression completion differs from durability.

## Source D142

[ZIP input 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/zip/ZipInputStream.html)

Inspected: getNextEntry, closeEntry, read/readNBytes/readAllBytes and transferTo failures.

Limits: Streams entry bytes, not an automatic secure filesystem extractor; caller owns path/link/size policy.

## Source D143

[JDBC DriverManager 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.sql/java/sql/DriverManager.html)

Inspected: Driver loading via service providers/class-loader and suitable-driver selection.

Limits: Driver-neutral API does not install a driver/database.

## Source D144

[JDBC Connection 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.sql/java/sql/Connection.html)

Inspected: Auto-commit default; explicit commit/rollback; close with active transaction and mid-transaction isolation changes implementation-defined.

Limits: Driver/engine isolation support and failure behavior are deployment-specific.

## Source D145

[JDBC Statement 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.sql/java/sql/Statement.html)

Inspected: execute and close; cancel requires driver plus DBMS support and may throw SQLFeatureNotSupportedException.

Limits: Cancellation request is not transaction rollback or proof of server quiescence.

## Source D146

[SQLite JDBC deployment](https://github.com/xerial/sqlite-jdbc)

Inspected: README native classifiers since 3.53.0.0 and extraction/native-image deployment requirements.

Limits: Third-party Xerial binding; actual bundled engine/build and OS library deployment must be recorded.

## Source D147

[SQLite isolation](https://www.sqlite.org/isolation.html)

Inspected: Single writer, shared-cache/read_uncommitted exception and WAL snapshot behavior.

Limits: SQLite engine semantics; not all JDBC engines or settings.

## Source D148

[System clocks 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/System.html)

Inspected: currentTimeMillis and nanoTime same-JVM arbitrary origin, resolution and subtraction/overflow.

Limits: No cross-JVM epoch or suspension-accounting guarantee inferred.

## Source D149

[ZonedDateTime 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/time/ZonedDateTime.html)

Inspected: Civil time gap-forward and overlap previous/earlier-offset rules, explicit overlap selection.

Limits: JVM civil-time API; zone rules remain provider/version dependent.

## Source D150

[ZoneRulesProvider 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/time/zone/ZoneRulesProvider.html)

Inspected: getVersions provider-specific ordered version map, TZDB convention and history optionality.

Limits: Actual deployed TZDB version not established by API version.

## Source D151

[SecureRandom 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/security/SecureRandom.html)

Inspected: Provider entropy/self-seeding, nextBytes blocking, reseed support and getInstanceStrong failure.

Limits: Provider selection and operational entropy availability must be qualified; no deterministic-seed security promise.

## Source D152

[Random 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/Random.html)

Inspected: Seeded PRNG contract and explicit non-cryptographic warning.

Limits: JVM host generator, not an assertion that every Clojure random API uses the same algorithm.

## Source D153

[MessageDigest 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/security/MessageDigest.html)

Inspected: update/digest/reset, required SHA-1/SHA-256 support and provider selection.

Limits: Digest existence does not qualify algorithm strength, authentication or password storage.

## Source D154

[JDK 21 providers](https://docs.oracle.com/en/java/javase/21/security/oracle-providers.html)

Inspected: Provider modules, SunJCE cipher/MAC/KDF inventory, mode/padding defaults and TLS disabled-algorithm policy.

Limits: Oracle JDK 21 scope, not every JVM vendor/build or a certification.

## Source D155

[tools.cli](https://github.com/clojure/tools.cli)

Inspected: parse-opts example returning options/arguments/summary/errors and parse/validate callbacks; errors require explicit handling.

Limits: First-party separately installed rolling library; subcommand dispatch remains program policy.

## Source D156

[Aero configuration](https://github.com/juxt/aero)

Inspected: read-config file/resource examples, profiles, environment and scalar tagged conversions.

Limits: Third-party rolling provider; parsing/coercion is not an application schema or authority sandbox.

## Source D157

[EDN format](https://github.com/edn-format/edn)

Inspected: Data collection/numeric format and tagged elements: steward-defined meaning and unknown-tag options.

Limits: Extensible interchange of supported data, not arbitrary JVM object or schema-version compatibility.

## Source D158

[Clojure EDN reader](https://clojure.github.io/clojure/clojure.edn-api.html)

Inspected: read/read-string one-object semantics, EOF, explicit tag readers and default handler.

Limits: 1.12.4-labelled generated API; not general eval reader, but supplied tag callbacks execute application code.

## Source D159

[InputStream 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/io/InputStream.html)

Inspected: read short counts/EOF/error; readAllBytes memory and unspecified interrupt/async-close behavior.

Limits: Actual stream subtype defines cancellation and resource behavior.

## Source D160

[OutputStream 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/io/OutputStream.html)

Inspected: write methods, exceptions, flush-to-OS not physical durability, close contract.

Limits: Write failure may follow partial effects; base implementations may do nothing for flush/close.

## Source D161

[ServerSocket 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/ServerSocket.html)

Inspected: Bind/address/backlog and setSoTimeout: zero indefinite, timeout leaves listener valid.

Limits: OS/backlog implementation scope; listener shutdown and accepted sockets are distinct resources.

## Source D162

[JVM logging records 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.logging/java/util/logging/LogRecord.html)

Inspected: Handler record transfer, parameters stringified during serialization and source inference/spoofing limits.

Limits: JVM host logging, no durable structured-schema preservation across serialization.

## Source D163

[JVM Logger 21](https://docs.oracle.com/en/java/javase/21/docs/api/java.logging/java/util/logging/Logger.html)

Inspected: log-level filtering, lazy message suppliers and registered/parent Handler routing.

Limits: Configured handlers own formatting/export; no durable audit-log guarantee.

## Source D164

[Iapetos metrics](https://github.com/clj-commons/iapetos)

Inspected: Registry counter/gauge/histogram operations; text/push export; histogram buckets/labels and permanently retained label-value warning.

Limits: Third-party rolling JVM Prometheus client; exporter and downstream aggregation are external.

## Source D165

[Clojure downloads](https://clojure.org/releases/downloads)

Inspected: Fetched 2026-10-12: stable release 1.12.6 (2026-09-02); development release 1.13.0-alpha9.

Limits: Release listing only; no execution.

## Source D166

[Clojure news](https://clojure.org/news/news)

Inspected: Fetched 2026-10-12: 1.12.5 (2026-05-12), 1.12.6 (2026-09-02), 1.13.0-alpha1 to alpha9 (2026-07-02 to 2026-10-09).

Limits: Announcement index only.

## Source D167

[Clojure 1.13.0-alpha1 announcement](https://clojure.org/news/2026/07/02/clojure-1-13-alpha1)

Inspected: Alpha changes: checked :keys!/:syms!/:strs! destructuring, req!, & reserved as a local name, keyword-only array maps kept up to 64 entries.

Limits: Development alpha, not a stable-release contract.
