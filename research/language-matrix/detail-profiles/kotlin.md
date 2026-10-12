# Kotlin detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/kotlin.md) · [Detail owner](../details/kotlin.json)

Reviewed: 2026-10-12 UTC. Scope: Rolling Kotlin 2.4-era documentation; Kotlin/Native, JVM and JS plus kotlinx.coroutines are distinct profiles. F01/F02 checkpoint005 separates formal specification 1.9-rfc+0.1, rolling handbook, core API 2.4 and kotlinx.coroutines 1.11.0 JVM. F03/F04 checkpoint006 separately identifies formal 1.9, stable 2.2 guard syntax, rolling handbook, API pages labeled 2.4, rolling master implementations, kotlinx.collections.immutable 0.4.0, and Java 21 JVM-only APIs. F05/F06 checkpoint007 distinguishes rolling handbook, API 2.4/common contracts, JDK 21 JVM-only providers, Commons Numbers Fraction API 1.3 and Complex master. F07/F08/F09 checkpoint008 separates rolling handbook, formal specification 1.9-rfc+0.1, core API labeled 2.4, rolling common implementations and separately supplied kotlinx.coroutines 1.11.0. F10-F14 checkpoint009 separates formal Kotlin 1.9-rfc+0.1 rules, rolling handbook/API 2.4 pages, Kotest 6.2 and JVM21 platform contracts. 2026-10-12 check: current stable Kotlin 2.4.21 (2026-10-08); rolling feature-status page, What is new in 2.4.0 and kotlinx.collections.immutable README (0.5.2) inspected as D241-D244.

Common-library collections do not establish every target representation. JVM Java LinkedList availability is not silently promoted to common Kotlin. Checkpoint005 freshly reviews all 28 F01/F02 questions, including inherited entries; unresolved proof/tail-call or compile-time contracts stay bounded. Documentary evidence only. Checkpoint006 freshly reviews all 40 F03/F04 questions per language, including inherited cells; source-backed availability is separate from cost, failure, lifetime and backend qualification. Open questions are investigated unknowns, not absence. Checkpoint007 freshly reviews all 30 F05/F06 questions; documentary classifications and investigated unknowns do not qualify runtime behavior or adopt providers. Checkpoint008 freshly reviews all 25 F07/F08/F09 questions including inherited cells; callable effects, lazy evaluation, early-exit cleanup and call construction are scoped separately. No runtime qualification or provider adoption. Checkpoint009 freshly reviews all 33 F10-F14 exact questions, including inherited claims; conformance, laws, extension dispatch, binary compatibility and live replacement remain separate obligations. Documentary proposal only. 2026-10-12 check: rechecked all 81 F03/F04/F07/F12/F15/F23/F24 claims, every absent claim and version/stability statements against Kotlin 2.4.21-era release, feature-status and What is new pages; no support value changed; refreshed 6 notes (F04.persistent_sequence 0.4.0 to current 0.5.2 README, F03.exhaustiveness, F12.type_classes, F24.capabilities, F23.result, F16.union_types) from D241-D244. Remaining priority unknowns (F04.intrusive_list, unstable_sort, selection, F07.once_callable, F15.value_parameters, F23.conditions_restarts, F24.purity) were left: no primary source today establishes them. No execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | Local var permits rebinding; property writes can call a setter. Rebinding and modifying the referenced object are distinct operations. | [D7](#source-d7), [D9](#source-d9) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | Local val cannot be reassigned; referenced objects can remain mutable. A val property may invoke a getter and need not return a stable value. | [D7](#source-d7), [D9](#source-d9), [D10](#source-d10) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | Syntactically nested/linked scopes determine bindings; local functions capture the declaring environment, not a caller's same-named locals. | [D4](#source-d4), [D7](#source-d7) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | partial | JVM ThreadLocal plus kotlinx.coroutines 1.11.0 asContextElement/withContext supplies scoped ambient values across resumption, not common-language dynamic identifier lookup. Mutations are not tracked; unbound reads are undefined. | [D4](#source-d4), [D13](#source-d13) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | A binding may reuse a name from a linked outer scope/import; duplicate same-scope value bindings are generally prohibited, with function-overload and platform rules. | [D4](#source-d4) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | language | Definite-assignment analysis rejects uninitialized reads across branches/loops. lateinit opts into checked deferred initialization: a premature read throws, rather than proving assignment statically. | [D8](#source-d8), [D9](#source-d9) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | const val is distinct from runtime val: compile-time primitive/String values, top-level or object/companion members, no custom getter; references are inlined. | [D9](#source-d9) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | if/else and when select branches and can yield values; a missing if branch restricts it to statement use, while value-producing when requires exhaustiveness. | [D6](#source-d6) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | &&, \|\| and Elvis ?: skip the unnecessary operand. Function-style operations are not automatically lazy. | [D6](#source-d6) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | fun declares typed parameters and results for direct calls; a copied object reference can still alias mutable state despite read-only parameters. | [D10](#source-d10) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | return exits the appropriate function; labeled returns distinguish lambda-local exits. Returning across a non-inlined lambda boundary is disallowed. | [D6](#source-d6), [D11](#source-d11) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Direct/local recursive functions are documented; recursive or mutually recursive expression bodies require an explicit return type. Ordinary recursion has no bounded-stack promise. | [D10](#source-d10) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | absent | The specification explicitly classifies assignments as statements, not expressions; setter/operator expansion does not make assignment return the assigned value. | [D5](#source-d5) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | language | Call receiver precedes explicit arguments in call-site order, then omitted defaults in declaration order. Operator expansion matters: a in b evaluates b before a. | [D6](#source-d6) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | while checks Boolean before each body entry, including zero entries. | [D5](#source-d5) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | language | do-while runs the body before its Boolean continuation test; continue returns to that test. | [D5](#source-d5), [D11](#source-d11) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | for consumes library progressions: .. includes and ..< excludes the upper bound; downTo descends, step adjusts progression spacing and possibly its last element. | [D5](#source-d5), [D12](#source-d12) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | for is foreach syntax, desugared through iterator(), hasNext(), next() and a fresh val iteration binding; provider calls may have effects. | [D5](#source-d5) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | while(true) is the documented unconditional-loop equivalent, still subject to explicit transfer or failure. | [D10](#source-d10) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | break exits the nearest enclosing loop; break@label can exit a named enclosing loop. | [D11](#source-d11) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | continue skips to the next iteration of its enclosing loop; continue@label selects an enclosing labeled loop. | [D11](#source-d11) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | language | loop@ with break@loop/continue@loop supports multilevel loop transfer. Function/lambda return labels are different targets, not arbitrary goto. | [D11](#source-d11) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | absent | break/continue grammar has no value operand. Jump expressions have Nothing type and produce no runtime value; return@label can yield from a lambda, not from a loop exit. | [D6](#source-d6), [D11](#source-d11) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | partial | The handbook promises loop lowering for eligible self-tailrec calls, excluding post-call work, try/catch/finally and open functions. Formal 1.9 says a platform may optimize and ineligible declarations warn: no universal/backend-independent guarantee is qualified. | [D7](#source-d7), [D10](#source-d10) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | The documented nested-loop label example separates iteration bindings and outer/inner exit targets. | [D11](#source-d11), [D4](#source-d4) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | absent | All three native loop grammars lack a completion else clause; explicitly tracked completion is a separate construction. | [D5](#source-d5) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | Formal CFG analysis and API 2.4 experimental function/lambda contracts (including HoldsIn) do not establish a loop invariant/decreases checker. | [D8](#source-d8), [D14](#source-d14) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | absent | The complete jump grammar permits only throw, return, continue and break forms; labels select structured return/loop targets, not arbitrary program locations. | [D6](#source-d6), [D11](#source-d11) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Data classes declare named constructor properties and generated product operations. Body properties are excluded from generated copy/components/equality; this is an object representation, not a flat binary-layout promise. | [D15](#source-d15) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | standard_library | Pair and Triple supply heterogeneous positional products of arity two and three. They are named standard-library types, not arbitrary-arity tuple syntax. | [D15](#source-d15) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | Sealed hierarchies can give alternatives different typed properties. Direct subclasses are restricted by package/module and platform rules; an open indirect subclass need not itself be closed. | [D17](#source-d17) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | enum class declares finite named singleton alternatives, optionally with common constructor properties or per-entry bodies; no payload is required. | [D18](#source-d18) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Positional destructuring expands to componentN calls; an underscore skips its corresponding call. This covers products, including user-defined components, but does not supply refutable recursive pattern syntax. | [D16](#source-d16) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | partial | when selects using equality, type and range tests with smart casts. It does not itself decompose arbitrary nested data-class structure into case bindings. | [D1](#source-d1), [D6](#source-d6) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | language | Value-producing when expressions require exhaustive coverage, with rules for Boolean, enums, sealed alternatives and nullable cases. Arbitrary predicates are not coverage proofs; common expect-sealed hierarchies can require else. 2026-10-12: data-flow-based exhaustiveness checking is listed as Stable since 2.3.0. | [D6](#source-d6), [D17](#source-d17), [D241](#source-d241) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | Since Kotlin 2.2, when guards are stable syntax: the guard is evaluated only after its primary condition matches. A guarded branch cannot combine comma-separated primary conditions. | [D19](#source-d19), [D1](#source-d1) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | Reference types can recursively contain their family, as the documented Node<E>(item, next: Node<E>?) construction shows. This is reference linkage, not recursively inline value storage. | [D36](#source-d36) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | Generated data-class copy accepts selected replacement constructor properties while defaulting the others. Copying is shallow; mutable referenced objects remain shared and body properties are outside the generated product. | [D15](#source-d15) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | partial | Comma-separated when conditions share one branch body, but they are alternative tests rather than structural alternatives that introduce compatible extracted bindings. Guarded conditions have additional restrictions. | [D1](#source-d1), [D6](#source-d6) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | partial | Computed when subjects/Boolean conditions and componentN abstractions can hide representation. They are separate expression/destructuring mechanisms, not a dedicated refutable view-pattern extractor. | [D6](#source-d6), [D16](#source-d16) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | language | Built-in Array<T> and specialized primitive arrays have a fixed extent with mutable indexed elements. Extent belongs to the value, not an integer type parameter; specialized arrays are not Array<T> subtypes. | [D3](#source-d3), [D20](#source-d20) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | ArrayList supplies resizable array storage with amortized append and shifting on insertion/removal. Kotlin/JVM aliases Java ArrayList; JS capacity/growth qualifications differ, and no fixed growth factor or stable element address is promised. | [D30](#source-d30) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | standard_library | List.subList supplies a backed view rather than a promised copy. Kotlin/JVM ArrayList invalidates that view's defined semantics after structural modification through another route; read-only interfaces do not isolate mutable backing storage. | [D21](#source-d21), [D39](#source-d39), [D2](#source-d2) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | partial | The documented multidimensional construction nests arrays and can be ragged. It supplies successive indexing, not a single rank/shape invariant; no named shape-aware library was qualified by the inspected array/type routes. | [D3](#source-d3), [D20](#source-d20) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | constructible | The documented Node(item,next) TreiberStack construction has concrete singly-linked nodes. It is user-written structure, not standard List storage; the example's faulty pop and corrected retry loop do not establish runtime concurrency qualification. | [D36](#source-d36) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | platform_api | On Kotlin/JVM, Java 21 LinkedList is explicitly doubly linked and supports bidirectional iterators. Indexed access walks from the nearer end; best-effort fail-fast detection is not thread safety. | [D26](#source-d26) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | The linked-node construction wraps items rather than establishing embedded user-element linkage and its lifetime obligations. The core collection overview supplies no qualifying intrusive representation; ecosystem absence is not inferred. | [D36](#source-d36), [D2](#source-d2) |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | partial | Separate JetBrains kotlinx.collections.immutable 0.4.0 supplies experimental PersistentList and persistent updates/builders that can share storage. Its documented platform/dependency scope applies; old structure preservation does not freeze mutable element referents. 2026-10-12: the current README shows 0.5.2 and still calls the library experimental with a changing API; the 0.4.0 contract above was not re-qualified for 0.5.2. | [D25](#source-d25), [D243](#source-d243) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | HashMap is a hash-table implementation requiring consistent equality/hash behavior. Mutable keys can become unreachable; collisions and rehashing matter, and iteration order is unspecified. | [D40](#source-d40) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | standard_library | LinkedHashMap guarantees insertion-order traversal. This is neither sorted-key order nor a promise that every Map implementation has the same order. | [D2](#source-d2), [D40](#source-d40) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | Set supplies equality-based uniqueness; LinkedHashSet preserves insertion order while HashSet does not promise it. A read-only interface alone does not prevent an alias mutating the backing set. | [D2](#source-d2) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | standard_library | ArrayDeque supplies resizable-array insertion/removal at both ends. removeFirst/Last throw on empty; OrNull variants return null. This is a standard-library collection, not a documented linked representation. | [D2](#source-d2), [D31](#source-d31) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | platform_api | Kotlin/JVM can use Java 21 PriorityQueue: least-priority head, arbitrary equal-priority tie choice, logarithmic offer/poll and constant-time peek. Traversal is unordered; growth policy and allocation failure remain separate. | [D27](#source-d27) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | partial | Array.get's API 2.4 contract is backend-specific: JVM/Native throw on invalid indices, JS behavior is unspecified, and Wasm normally traps unless its range-check flag requests exceptions. No portable safe unchecked alternative is established. | [D37](#source-d37) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | partial | For JVM ArrayList, structural mutation outside the iterator's allowed operations can cause best-effort ConcurrentModificationException; subList has a separate backing-mutation restriction. Other backend traversal enforcement is not qualified here. | [D39](#source-d39) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | Array(size, init) evaluates init once per index in ascending order; negative size throws RuntimeException. Returning one shared object aliases it across positions; fresh objects require fresh construction inside the callback. | [D38](#source-d38) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | sortWith reorders arrays or mutable lists stably, with range errors specified for array overloads. Neither constant auxiliary allocation nor rollback after comparator failure is established by the portable API contract. | [D28](#source-d28) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | sortedWith/By creates a sorted result container; inspected implementation uses copied array/list storage. Copies remain shallow, and callback mutation of shared referents or external state is not undone. | [D23](#source-d23), [D32](#source-d32) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | sortWith explicitly guarantees equal-element relative order for its array and mutable-list overloads; sortedWith/By also document stability. Primitive platform implementation notes are not substituted for these object/comparator contracts. | [D28](#source-d28), [D32](#source-d32) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | unknown | The inspected comparator APIs are stable. Java 21 primitive dual-pivot sort notes do not qualify a portable named unstable element/comparator API with a complete auxiliary-memory contract; no universal absence is asserted. | [D28](#source-d28), [D34](#source-d34) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | standard_library | sortedBy/compareBy derive keys through a comparator. Inspected compareValuesBy invokes selectors on both compared arguments, potentially repeatedly, with multi-key short circuit; no once-per-element key cache is promised. | [D23](#source-d23), [D32](#source-d32), [D33](#source-d33) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | sortWith accepts Comparator. The JVM contract requires sign antisymmetry, transitivity and consistent zero-equivalence; invalid-order detection/rollback is not guaranteed. Java's floating total-order policy differs from naive < with NaNs; other backend failure behavior remains unqualified. | [D28](#source-d28), [D35](#source-d35), [D34](#source-d34) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | indexOf and predicate indexOfFirst return the first matching index or -1. firstOrNull supports predicate retrieval with null for no match; callback effects and nullable-element ambiguity remain relevant. | [D21](#source-d21), [D22](#source-d22) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | standard_library | List.binarySearch requires the same sorted ordering, may return any equal duplicate, and encodes not-found as -insertionPoint-1. Binary-search structure does not promise logarithmic time for arbitrary non-random-access List implementations. | [D21](#source-d21) |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | partial | binarySearch exposes an insertion point only on a miss; on duplicate hits it may choose any occurrence. The inspected route therefore does not establish complete lower/upper equal-range APIs or a duplicate-boundary construction. | [D21](#source-d21) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | standard_library | partition returns new matching/nonmatching lists, leaving container order unchanged. Inspected implementation traverses once and appends to each group in encounter order; it allocates both lists and does not roll back external predicate effects. | [D24](#source-d24), [D32](#source-d32) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | unknown | Inspected min-family code establishes single extrema, and JVM PriorityQueue establishes heap operations. Neither route qualifies an arbitrary nth/top-k API avoiding full sort with the required complete ordering/complexity contract. | [D32](#source-d32), [D27](#source-d27) |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | standard_library | distinct creates a globally unique list, retaining the first equal occurrence in encounter order. It is not adjacent-run compaction or in-place deletion; equality and result allocation are part of the contract. | [D29](#source-d29) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | standard_library | ByteArray stores arbitrary 8-bit patterns separately from String; signed Byte interpretation does not reduce its bit patterns. UTF-8 conversion is explicit and may allocate a new array/string. UByteArray is a separate unsigned-array surface in Beta (opt-in via @ExperimentalUnsignedTypes), not required for raw bytes. | [D3](#source-d3), [D43](#source-d43), [D44](#source-d44), [D61](#source-d61) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | language | String is immutable text indexed in UTF-16 Char code units, not guaranteed scalar-only content; unpaired surrogates can exist. UTF-8 encode/decode APIs choose replacement by default or CharacterCodingException via throwOnInvalidSequence. Do not equate code-unit length with grapheme count. | [D41](#source-d41), [D42](#source-d42), [D43](#source-d43), [D44](#source-d44), [D45](#source-d45) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | partial | On Kotlin/JVM with JDK 21, String.codePoints() combines surrogate pairs but passes unpaired surrogates as integers, which are not Unicode scalar values. Validate/reject or repair malformed text for scalar-only traversal. Ordinary Kotlin iteration yields UTF-16 Char units, not scalars. | [D42](#source-d42), [D45](#source-d45) |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | partial | JDK 21's default BreakIterator character implementation provides extended grapheme clusters and locale selection, with UTF-16 boundary offsets. Character documents Unicode 15.0, but that alone does not pin a selected/custom boundary provider's data. Common Kotlin/backend-independent segmentation is not established here. | [D46](#source-d46), [D47](#source-d47) |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | platform_api | Kotlin/JVM can use Java 21 Normalizer.normalize/isNormalized with explicit NFC, NFD, NFKC or NFKD. Ordinary String storage/search does not apply these transformations automatically. This is a JVM host API, not evidence of identical common/JS/Native providers or release data. | [D48](#source-d48), [D41](#source-d41) |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | language | Regular and multiline strings embed $name or ${expression}; null renders as the text null unless handled. Expression evaluation and conversion can do work or have effects; interpolation does not imply localized formatting, normalization or pure callbacks. | [D41](#source-d41) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | platform_api | Kotlin/JVM formatting can use Java 21 Formatter/String.format: width, precision, argument types and explicit locale affect output. Invalid conversions/flags can throw; Formattable customization can execute user work. Formatters are not necessarily thread-safe, and output/allocation size must be bounded by the caller. | [D41](#source-d41), [D49](#source-d49) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | standard_library | Kotlin Regex has platform-specific syntax/options: JVM uses Pattern; JS creates RegExp with the Unicode u flag; Native/Wasm documentation warns of divergence. Compiled-pattern availability is not a common linear-time, stack or memory guarantee. Qualify dialect, engine and hostile-input limits per backend. | [D50](#source-d50) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | platform_api | Java 21 ByteBuffer on Kotlin/JVM exposes typed get/put, byte offsets, position/limit and explicit byte order (initially big-endian). Insufficient relative space throws underflow/overflow; invalid absolute bounds throw. Layout/schema remains caller-selected; direct buffers can incur off-heap allocation costs and views alias storage. | [D51](#source-d51) |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | standard_library | substring(start,end) uses half-open UTF-16 code-unit indices; invalid negative/reversed/out-of-length ranges throw IndexOutOfBoundsException. Valid code-unit boundaries may still split surrogate pairs or graphemes. A returned String is distinct semantically; portable sharing/peak-allocation behavior is not qualified. | [D52](#source-d52), [D42](#source-d42) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | indexOf(string,startIndex,ignoreCase=false) returns the first UTF-16 code-unit index or -1. It is literal/case-sensitive by default, not locale collation or normalization; normalize explicitly if required. Treat huge/negative starting indices and custom CharSequence behavior as separate boundary contracts before porting. | [D53](#source-d53), [D42](#source-d42), [D48](#source-d48) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | standard_library | split preserves interior/trailing empty fields; empty input yields one empty string, and empty delimiters split at code-unit positions. String-delimiter order resolves overlaps; limit=0 is unlimited. joinToString allocates output with separator/prefix/postfix and optional transform; callback effects and total output size remain caller costs. | [D54](#source-d54), [D55](#source-d55), [D42](#source-d42) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | partial | toIntOrNull returns null for malformed/out-of-range input and throws for invalid radix; whitespace is not accepted by decimal parsing. On JVM21, Double.parseDouble accepts its own grammar/whitespace, throws for malformed input and rounds overflow to infinity; Double.toString round-trips finite values, not NaN payloads. Locale formatting is separate. | [D56](#source-d56), [D71](#source-d71), [D49](#source-d49) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | partial | Kotlin/JVM Java 21 Collator selects named locales plus strength/decomposition, separately from String order. Keys from different collators cannot be compared. Provider/locale-data version remains unpinned, so reproducible ordering needs a selected runtime/provider profile rather than just Locale. | [D57](#source-d57), [D41](#source-d41) |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | partial | Common Kotlin UTF-8 codecs offer replace versus throw for malformed input. JVM21 CharsetDecoder adds named-charset malformed/unmappable REPORT/REPLACE/IGNORE policies (default REPORT), with incremental buffer status; decoder instances are not thread-safe. Other encoding availability and matching encoder/transcoding policies need their selected provider contract. | [D43](#source-d43), [D44](#source-d44), [D58](#source-d58) |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | standard_library | Kotlin API documents Base64 since 2.2 with Default/URL/MIME variants. Default rejects foreign alphabet characters and requires padding; MIME relaxes character acceptance. PaddingOption explicitly separates required/forbidden/optional padding, rejecting partial padding. Encoding/decoding produces storage; this is not text-character transcoding. | [D59](#source-d59), [D60](#source-d60) |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | Byte/Short/Int/Long are 8/16/32/64-bit signed families with documented ranges. Int/Long fixed arithmetic overflow wraps; representation/boxing differs by backend, so JVM object identity or machine instruction width is not a common value-semantic guarantee. | [S16](../profiles/kotlin.md#source-s16) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | language | UByte/UShort/UInt/ULong provide 8/16/32/64-bit ranges and most corresponding arithmetic/bitwise operations, implemented as inline classes over signed storage. Types/ranges are stable; unsigned arrays remain beta/opt-in. Signed and unsigned types are not subtype substitutes. | [D61](#source-d61) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | platform_api | On Kotlin/JVM, Java 21 Math.addExact/subtractExact detect Int/Long overflow and throw ArithmeticException. Ordinary Kotlin arithmetic does not become checked because this API exists; handling the exception does not roll back prior side effects. Other backends require separate providers. | [D62](#source-d62), [S16](../profiles/kotlin.md#source-s16) |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | language | Documented fixed integer arithmetic wraps on overflow: Int.MAX_VALUE+1 becomes Int.MIN_VALUE and negating the minimum stays minimum. This is finite-width arithmetic, not arbitrary precision; widening must happen before the operation when the mathematical result is required. | [S16](../profiles/kotlin.md#source-s16) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | unknown | Kotlin numeric overflow documentation and Java 21 Math exact/clamp contracts were inspected. clamp bounds an already computed value or narrows a wider value; it does not establish saturating add/multiply after overflow. A supplied common or selected-provider saturating arithmetic contract remains unqualified; inspect such a provider before relying on endpoint results. | [S16](../profiles/kotlin.md#source-s16), [D62](#source-d62) |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | platform_api | Kotlin/JVM Java 21 BigInteger supplies immutable growing-precision integer arithmetic, with conceptual two's-complement operations. Division by zero or exceeding the implementation-supported range throws ArithmeticException; the reference range is bounded by Integer.MAX_VALUE bit magnitude. Storage/time costs remain significant; this is not common Kotlin. | [D63](#source-d63) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | Float/Double have IEEE binary32/binary64 precision and exceptional values. Direct statically floating comparison uses IEEE rules; generic/Any equality/order instead makes NaN self-equal and orders signed zero distinctly. Do not transfer one context's comparison or serialization assumptions to the other. | [S16](../profiles/kotlin.md#source-s16), [D71](#source-d71) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | platform_api | Kotlin/JVM Java 21 BigDecimal combines an arbitrary-precision coefficient and bounded 32-bit scale. MathContext controls digits/rounding; exact nonterminating division throws ArithmeticException. No NaN/infinity/signed-zero model exists, and equals includes scale unlike numeric compareTo; resource growth remains bounded operationally. | [D64](#source-d64) |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | third_party | Apache Commons Numbers Fraction API 1.3 BigFraction uses exact BigInteger numerator/nonzero denominator and reduces results; zero denominator throws ArithmeticException. Exact from(double) preserves the binary approximation, not a desired decimal fraction. Separate JVM dependency; BigInteger size and computational-resource limits still apply. | [D65](#source-d65), [D63](#source-d63) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | third_party | Apache Commons Numbers Complex master supplies double real/imaginary values with Cartesian/polar construction, conjugation and arithmetic such as add. Polar invalid inputs return NaN components. This separate JVM dependency is rolling implementation evidence, not Fraction 1.3 release evidence, exact arithmetic or common Kotlin syntax. | [D66](#source-d66) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | partial | Kotlin/JVM can target JDK 21's incubating vector module: typed lanes, masks and preferred species expose vector operations. Hardware/runtime support controls acceleration; documented scalar fallback and masked/scalar tails remain necessary. This optional unstable host API is not portable Kotlin SIMD or a speed guarantee. | [D67](#source-d67) |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | standard_library | Int shift distances use the low five count bits, Long the low six; negative/excessive counts are masked rather than reversing direction. Signed shr fills with the sign bit; shl discards shifted-out bits. These library operator contracts differ from Swift smart shifts. | [D68](#source-d68), [D69](#source-d69), [S16](../profiles/kotlin.md#source-s16) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | partial | Common kotlin.math.sqrt documents NaN for negative inputs and preservation of negative zero. JVM21 Math supplies broader elementary functions: sin/log have one-ulp bounds, sqrt is correctly rounded, with operation-specific exceptional cases. These host precision bounds are not asserted for all Kotlin backends. | [D70](#source-d70), [D62](#source-d62) |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | partial | average returns Double. Inspected stdlib master Iterable implementation accumulates sequentially in Double, divides by count and returns NaN when empty; cancellation, rounding and overflow are possible. This qualifies a mean, not a dispersion/sample-denominator or quantile convention, and source master is distinct from API 2.4. | [D72](#source-d72), [D32](#source-d32) |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Function-typed values can be stored, passed and returned. Receiver, nullable and suspend function types remain distinct call contracts. | [D73](#source-d73) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Lambda expressions and anonymous fun expressions need no separate named declaration. Their return behavior differs: non-local lambda return requires an eligible inline context, not any callback. | [D73](#source-d73), [D75](#source-d75) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Lambdas, anonymous/local functions and object expressions access outer-scope variables through their closure. Captured state is not automatically copied into an immutable snapshot. | [D73](#source-d73) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | Closures can modify captured var state, so aliases can observe shared mutation. Capture adds no synchronization; the coroutine guide demonstrates unsafe shared increments and separates atomic operations, confinement and Mutex coordination. | [D73](#source-d73), [D86](#source-d86) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | Ordinary function objects carry captured environments and can be retained in fields or returned. Inline parameters have restricted uses; noinline permits storage/passing. Backend allocation and reclamation are not a deterministic scope-exit cleanup guarantee. | [D73](#source-d73), [D75](#source-d75) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | APIs accept/return statically typed functions, including receiver and suspend types. Inline/noinline/crossinline alter storage and control-flow constraints, not the number of permitted lifetime invocations. | [D73](#source-d73), [D75](#source-d75) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | partial | Bound callable references such as instance::method attach a receiver and remove it from the callable's parameter list. This is a documented restricted binding operation; it does not establish arbitrary argument-position partial application. | [S11](../profiles/kotlin.md#source-s11) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | Investigated Function types, inline/noinline escape rules and experimental callsInPlace InvocationKind. AT_MOST_ONCE constrains a parameter during one owner call, not reuse of its callable value elsewhere; EXACTLY_ONCE is different again. No general affine callable type was qualified. Next inspect a pinned compiler/ownership extension and alias tests before B3 relies on one. | [D73](#source-d73), [D75](#source-d75), [D84](#source-d84), [D85](#source-d85) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | standard_library | Core suspendCoroutine (since 1.3; API 2.4) exposes the current suspension continuation; resume may occur synchronously or later on another thread, and duplicate resume throws IllegalStateException. The spec's CPS/context model is not multi-shot stack capture; kotlinx cancellation is a separate lifecycle contract. | [D76](#source-d76), [D77](#source-d77) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | standard_library | Core Iterator<T> exposes next-step traversal; next returns T and throws NoSuchElementException at exhaustion rather than using a nullable-element sentinel. A traversal interface does not guarantee repeatability, mutation stability or automatic resource closing. | [D78](#source-d78) |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | standard_library | The sequence builder (since 1.3; API 2.4) uses a suspending SequenceScope block: yield/yieldAll hands values to the consumer and suspends until demand resumes production. Infinite delegated sequences prevent later producer code from running; stopping consumption can leave finally unexecuted. | [D74](#source-d74), [D79](#source-d79) |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | standard_library | Sequence intermediate operations defer per-element work until terminal traversal, which can stop early. Stateful operations may need storage proportional to input; some sequence implementations permit only one traversal. Laziness is neither memoization nor a universal speed or bounded-memory guarantee. | [D74](#source-d74) |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | partial | The handbook documents LINQ-style filter/map chains, while buildList supplies a builder lambda producing a new read-only List. These are library/ordinary-lambda construction forms, not dedicated comprehension syntax. The buildList mutable receiver must not escape its action; read-only does not freeze element objects. | [D73](#source-d73), [D82](#source-d82) |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | partial | Separate first-party kotlinx.coroutines 1.11.0 supplies ChannelIterator: suspend hasNext waits/prepares an element, then next retrieves it. Each iterator is not thread-safe; hasNext must precede next or next throws IllegalStateException. This channel for-loop protocol is not the core synchronous Iterator contract. | [D80](#source-d80) |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | partial | Core sequence builder abandonment may never run producer finally. Separately, kotlinx.coroutines 1.11.0 ReceiveChannel.consumeEach cancels after normal completion, early return or action failure; failures are rethrown. Ordinary channel for iteration intentionally does not consume/cancel the channel. Buffered values and other consumers require explicit lifetime policy. | [D79](#source-d79), [D81](#source-d81) |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | partial | Sequence pipelines avoid intermediate result collections and process element-by-element, but the inspected rolling master map still constructs TransformingSequence. This supports library laziness, not a promise that stream wrappers or all allocations disappear. Inline callback optimization is a separate compiler/code-size tradeoff. | [D74](#source-d74), [D83](#source-d83), [D75](#source-d75) |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | standard_library | Iterable.map eagerly creates a result List in iteration order; rolling common implementation uses ArrayList and sequential mapTo. Sequence.map is lazy and demand-ordered, retaining a transform wrapper. Callback exceptions stop the current traversal without rolling back prior effects; target allocation failure behavior is not qualified. | [D32](#source-d32), [D74](#source-d74), [D83](#source-d83) |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | standard_library | Iterable.filter eagerly builds a List by sequential predicate/append in encounter order; Sequence.filter tests per demand and can short-circuit with downstream take. Filtering may consume arbitrarily many rejected values. Callback failure stops traversal, and lazy versus eager chains observably reorder inter-stage effects. | [D32](#source-d32), [D74](#source-d74) |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | standard_library | Common Iterable.fold traverses left-to-right from an explicit initial accumulator; empty input returns it. List.foldRight traverses backward with element/accumulator argument order reversed. The inspected rolling implementation is sequential, not parallel reassociation; exceptions, accumulator growth and infinite input remain caller concerns. | [D32](#source-d32) |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | language | Kotlin calls may name/reorder declaration parameters; provided expressions still evaluate in call-site order. JVM Java-method calls cannot generally use this named-argument facility. | [S14](../profiles/kotlin.md#source-s14), [D6](#source-d6) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | language | Declaration defaults are evaluated only when omitted, on each call, after provided arguments and in parameter-declaration order. Overrides use base defaults; defaults are not evaluated once at declaration. | [S14](../profiles/kotlin.md#source-s14), [D6](#source-d6) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | language | One vararg parameter accepts varying counts; inside it is an appropriately typed array. Homogeneous type/primitive-array distinctions remain; generic vararg construction is not heterogeneous tuple packing. | [S14](../profiles/kotlin.md#source-s14) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | language | The star operator expands an existing array into a compatible vararg parameter, mixed with individual elements. A generic vararg call may require converting a primitive array to a typed array; this is not arbitrary Iterable/tuple splatting or a no-copy guarantee. | [S14](../profiles/kotlin.md#source-s14) |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | partial | Parameters following vararg must use named arguments, except a function argument may use trailing-lambda syntax. This restricted arrangement supplies name-required positions, not a general keyword-only marker for arbitrary declarations. | [S14](../profiles/kotlin.md#source-s14) |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | language | Functions return one value: the documented convention packages results in a data class, Pair or Triple. This is not a separate multi-value return channel. | [S14](../profiles/kotlin.md#source-s14) |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | language | class combines properties, functions and constructors; object expressions can provide anonymous implementations. Ordinary class values are object references, not independent deep values merely because a binding is val. | [S4](../profiles/kotlin.md#source-s4), [D100](#source-d100), [D15](#source-d15) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | Primary/secondary constructors and ordered init blocks control initialization; the documented require validation can fail construction. Base initialization precedes derived initialization, so calling open members there can observe uninitialized derived state. Prior external effects are not automatically transactional. | [S4](../profiles/kotlin.md#source-s4), [S15](../profiles/kotlin.md#source-s15) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | Private members/constructors and file-private top-level declarations hide representation; internal is module-scoped. Getter visibility follows the property and setters may be narrower. These are source access rules, not authority isolation or deep immutability. | [D92](#source-d92) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | language | A public factory can return an anonymous implementation as its declared interface, hiding additional members; private constructors/properties separately restrict construction and representation access. This is an interface/visibility construction, not an opaque typealias or a binary-layout promise. | [D100](#source-d100), [D92](#source-d92) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | partial | Inline value classes have no identity and may use an underlying or boxed representation. Data-class copy is explicitly shallow; referenced mutable components remain shared. Neither ordinary assignment nor data/val syntax provides independent recursive copies of object state. | [D90](#source-d90), [D15](#source-d15) |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | language | === tests referential identity separately from ==/equals. Data/value-class equality may be structural; inline value classes prohibit referential equality. Primitive representation and Kotlin/JS have additional qualifications, so identity rules are not portable address arithmetic. | [D93](#source-d93), [D90](#source-d90) |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | language | Properties can hold component objects, and the documented Base-by-b construction stores a delegate. Containment does not require inheritance from the component and does not clone the component's mutable state. | [S4](../profiles/kotlin.md#source-s4), [D89](#source-d89) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Class member functions have a receiver; companion functions are methods of the companion object even when called through the class name. Extensions provide different, statically selected receiver syntax rather than adding virtual members. | [S4](../profiles/kotlin.md#source-s4), [D100](#source-d100), [D88](#source-d88) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | language | Custom getters execute on reads and setters on assignment except initialization. Backing storage is separate from computed accessors; field-like access may perform effects, validation, allocation or failure. | [D9](#source-d9) |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | language | Extensions do not modify their receiver class. Extension receivers resolve statically and matching members win; a member extension's dispatch receiver may still be virtual. External extensions cannot access the receiver's private/protected members. | [D88](#source-d88) |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | language | operator functions implement a predefined set of spellings/names and precedence, as members or extensions. Missing/ambiguous applicable operators are compile-time errors; user implementations do not acquire algebraic laws merely from their operator names. | [D94](#source-d94) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | language | The formal 1.9-rfc+0.1 rules build prioritized candidate sets before selecting a most-specific applicable signature. Unresolved ambiguity is a compile-time error; defaults/varargs and lambda inference affect selection. Later compiler extensions are not silently treated as this fixed specification. | [D96](#source-d96) |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | The inspected overload rules and member-extension example separate compile-time argument/extension-receiver choice from virtual dispatch on the dispatch receiver. They do not qualify a provider's multiple-runtime-argument dispatch/ambiguity contract; targeted multimethod or visitor evidence remains a next check. | [D96](#source-d96), [D88](#source-d88) |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | language | operator get/set translate bracket access and assignment, including multiple indices, into ordinary resolved calls. Custom implementations choose validation and failure behavior; brackets alone do not imply bounds safety, purity or a storage representation. | [D94](#source-d94) |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | An interface declares operations independently of implementing classes/objects. Properties can require accessors or provide computed accessors but have no interface backing fields; matching surface signatures alone do not establish nominal implementation. | [D87](#source-d87), [D20](#source-d20) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | absent | The formal type system is nominal: subtype relationships are declared, not inferred from matching members. Extensions add callable syntax without changing the class. This is scoped to Kotlin interface conformance, not a claim about every interop adapter. | [D20](#source-d20), [D88](#source-d88) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | language | Interfaces may supply method/accessor bodies. Multiple inherited implementations require explicit resolution; on JVM, jvm-default modes change default-method/bridge generation and compatibility. Default bodies do not give interfaces instance backing storage. | [D87](#source-d87) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | absent | In the nominal core, extensions cannot add members or change an existing type's supertypes, so they cannot make that same preexisting type implement an unrelated preexisting interface. Explicit wrapper/object implementations and by delegation are alternatives, not retroactive identity-preserving conformance. | [D20](#source-d20), [D88](#source-d88), [D89](#source-d89) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | partial | The current context-parameter construction supplies interface-typed evidence from call-site scope; matching is type-based and ambiguous peers are rejected. This is scoped dictionary-like dependency passing, not global coherent type-class instances; explicit context arguments remain separately Experimental. 2026-10-12: context parameters are Stable since 2.4.0; explicit context arguments and callable references remain Experimental. | [D95](#source-d95), [D241](#source-d241), [D242](#source-d242) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | language | Nominal declarations determine conformance; conflicting inherited bodies require an override, and overload/context resolution rejects remaining ambiguity. These local rules do not require a single process-global service implementation or prove equivalent behavior of two implementations. | [D87](#source-d87), [D96](#source-d96), [D95](#source-d95) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | third_party | Any.equals documents reflexivity, symmetry and transitivity rather than proving overrides. Kotest 6.2 forAll/checkAll executes user-supplied property checks over generated inputs and finite iterations. This optional testing provider checks chosen laws, not every interface law or all possible executions. | [D101](#source-d101), [D102](#source-d102), [D103](#source-d103) |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | Calls through a checked interface/base view select the actual object's overriding implementation. Classes/members are final by default and require appropriate openness/override declarations; extension-receiver selection remains static. | [D91](#source-d91), [S15](../profiles/kotlin.md#source-s15), [D88](#source-d88) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | language | Different implementing objects can be used through the same interface type. Star projections safely hide generic arguments with restricted reads/writes. This usable abstraction is distinct from JVM runtime generic-argument erasure, which by itself does not provide an existential API. | [D91](#source-d91), [S3](../profiles/kotlin.md#source-s3) |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | platform_api | On the JVM, JDK21 URLClassLoader can load classes from a URL search path after startup. Closing releases opened files best-effort but leaves already loaded classes accessible; concurrent close/load is undefined. This does not qualify Kotlin/Native/JS loading or plugin binary compatibility. | [D97](#source-d97) |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | unknown | Kotlin's library-compatibility guide and JVM class loading were inspected: source-compatible edits can still break bytecode linkage, and ABI validation is not a host's versioned plugin contract. No cross-backend/plugin-version guarantee was established; pin a host SPI and compatibility profile next. | [D99](#source-d99), [D97](#source-d97) |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | language | is/!is and as? provide checked type tests and null-on-failed casts; as throws on an incompatible cast. Smart casts require stability, while erased generic arguments limit which runtime type checks are valid. | [D91](#source-d91), [S3](../profiles/kotlin.md#source-s3) |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | platform_api | For Kotlin/JVM classes, optional JDK21 Instrumentation redefinition replaces supported class definitions: active frames keep old bytecode, new calls use the replacement, existing instances remain and initializers are not rerun. Unsupported changes fail; this is not arbitrary schema migration or a multiplatform Kotlin guarantee. | [D98](#source-d98) |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | language | A class has one implementation superclass (Any by default), with the base constructor initialized before derived logic. Inheritable classes must be open/abstract rather than final; implementing several interfaces does not create several class bases. | [S15](../profiles/kotlin.md#source-s15), [D20](#source-d20) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | partial | There is no multiple class-base storage inheritance, but several interfaces can supply implementations. Overlapping inherited members require an explicit override, optionally choosing super<A> or super<B>. This is implementation reuse without multiple concrete base objects. | [D20](#source-d20), [D87](#source-d87), [S15](../profiles/kotlin.md#source-s15) |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | language | override is required and the inherited member must permit it; an override remains open unless final. Property types must be compatible: val may become var, not vice versa. These checks do not establish behavioral substitutability or safe constructor-time virtual calls. | [S15](../profiles/kotlin.md#source-s15) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | language | Multiple interface default bodies and explicit interface by delegation provide documented mixin-like behavior reuse. Interface bodies cannot carry backing fields; state may reside in delegates, whose internal calls still use their own implementations. | [D87](#source-d87), [D89](#source-d89) |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | language | class Derived(b: Base): Base by b stores b and generates forwarding members. Explicit overrides affect calls through Derived, but calls inside b do not redirect to Derived's overrides. This is language forwarding, not object-state merging. | [D89](#source-d89) |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | language | Sealed direct implementations are constrained to the same package/module, with source-set rules for multiplatform expect/actual declarations. An unsealed intermediate subclass can admit further descendants. Exhaustiveness must respect that boundary, not assume every descendant is final. | [D17](#source-d17) |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Classes/interfaces parameterize over types with declared bounds and projections. Runtime instances generally erase arguments; a List<String> declaration is not a promise of recoverable nested element types. | [S3](../profiles/kotlin.md#source-s3) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Functions declare type parameters and can infer arguments at calls subject to bounds. Generic declarations do not imply first-class universally quantified function values or whole-program specialization. | [S14](../profiles/kotlin.md#source-s14) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | Local constraint inference handles initializer types, generic arguments and expression-body returns. Builder inference adds scoped constraints; block-body returns generally need explicit contracts. Inference remains static and can fail without a suitable solution. | [D104](#source-d104) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | absent | The specified local algorithm processes statements in order and cannot infer a binding from later uses. Its optimal local solutions are not cross-definition principal polymorphic types or implicit generalization of ordinary function declarations. | [D104](#source-d104) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Upper bounds and where clauses require supertypes/interfaces, including multiple constraints. They authorize the bound operations but do not prove implementation laws or predicates over runtime values. | [S3](../profiles/kotlin.md#source-s3) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | unknown | The inspected parameter grammar and generic guide establish type parameters, not value-indexed compile-time parameters. const values and phantom type encodings do not demonstrate the exact feature; a concrete supported construction/provider is still needed. | [D7](#source-d7) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | language | Declaration-site in/out and use-site projections compose subtyping with consumer/producer restrictions; invariant parameters remain invariant. Star projections bound safe use of unknown arguments rather than erase all access restrictions. | [S3](../profiles/kotlin.md#source-s3) |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | partial | Inline functions can copy bodies to call sites, and reified parameters enable selected type operations. Ordinary generic arguments remain erased, including nested arguments in reified tests. This is not a guarantee of universal monomorphization or performance improvement. | [D75](#source-d75), [S3](../profiles/kotlin.md#source-s3) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | language | Classifier declarations provide nominal identity and declared subtype relations, so matching class members do not identify their types. Type aliases expand to existing types rather than introduce distinct declarations. | [D20](#source-d20), [D106](#source-d106) |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | partial | Callable compatibility follows parameter/result function types, including their variance; function references need not share a declaration name. Class/object member shape alone does not implement a nominal interface. This is a callable-type boundary, not general record duck typing. | [D20](#source-d20) |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | absent | The current guide explicitly says union types are unsupported. Disjunctive smart casts approximate alternatives by a common supertype; specification-internal union reasoning and sealed hierarchies are not source-denotable untagged unions. 2026-10-12: rich errors remain KEEP discussion, so no released union-error type changes this absence. | [D91](#source-d91), [D241](#source-d241) |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | partial | Multiple bounds and smart casts can retain simultaneous type constraints. General intersections are non-denotable; T & Any is the specific source syntax for a definitely non-null type parameter, not an arbitrary A & B alias. | [D91](#source-d91) |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | language | T? distinguishes nullable from non-null values; safe calls, Elvis and checks handle absence. !!, initialization and Java/platform interoperation can still produce runtime null failures, so this is not universal foreign-boundary safety. | [S2](../profiles/kotlin.md#source-s2) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | language | Smart casts refine stable values after type/null guards, including control-flow exits. Mutable properties, custom getters and potentially changing captures restrict availability; the checked value must remain stable between guard and use. | [D91](#source-d91) |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | partial | Flexible/platform types mediate static and foreign regions with selected dynamic assertions. Kotlin/JS dynamic instead disables type/null checks and emits JavaScript operations; it is unavailable on JVM. These mechanisms do not establish a sound gradual boundary for every foreign value. | [D20](#source-d20), [D105](#source-d105) |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | unknown | Nominal types, projections and generic aliases do not establish open field/alternative rows retaining an unknown remainder. The inspected type-system and alias routes supplied no concrete row-polymorphic provider or checked construction. | [D106](#source-d106) |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | unknown | Nested type aliases name fixed expansions, cannot capture outer parameters, and do not establish an abstract type member chosen by each interface implementation. Generic parameters offer a different encoding; a concrete associated-type construction remains unqualified. | [D106](#source-d106) |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | constructible | Bastiani's inspected Arrow 0.10 construction gives ConsoleF<A> subclasses with different result indices, such as String and Unit. Elimination uses explicit unchecked casts; the continuation alternative changes representation. This is a historical indexed-data encoding, not native cast-free GADT refinement. | [D107](#source-d107) |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | constructible | The inspected historical Arrow 0.10 construction uses Kind<F,A>, witness markers and generated fix casts to abstract over constructors. Witness correspondence relies on encoding discipline; neither native HKT syntax nor current Arrow compatibility is established. | [D107](#source-d107) |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | constructible | The inspected FunctionK<S,M> interpreter is a value passed to foldMap while invoke<A> remains generic. This concrete Arrow 0.10 method-object encoding supports that restricted rank use; it does not make ordinary lambdas universally quantified, and interpreter casts remain visible. | [D108](#source-d108) |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | unknown | Core type parameters and Arrow's value-predicate checks do not establish types depending on arbitrary ordinary program values. A dependent checker with substitution/equality rules and explicit escapes was not established by these inspected routes. | [D7](#source-d7), [D110](#source-d110) |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | third_party | Arrow Analysis checks constructor require-based predicates and pre/post/invariant conditions. Its setup example pins plugin 2.0.2 with Kotlin 1.8.10; current Kotlin compatibility is unqualified. External @Law models and unsupported mutable-class reasoning limit trust, rather than prove every library implementation. | [D109](#source-d109), [D110](#source-d110), [D111](#source-d111), [D112](#source-d112) |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | partial | Generic aliases compute type expressions by expansion, such as FileTable<K> to nested generic collections. They introduce no new identity and nested aliases cannot capture outer type parameters. This is not general recursive type-family evaluation or value-dependent reduction. | [D106](#source-d106) |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | Ordinary references and generated session-state APIs do not by themselves require exactly one use of every value. The inspected core type and SessionKotlin routes do not establish a static exact-use checker; runtime sequencing or invocation-count contracts are insufficient substitutes. | [D113](#source-d113) |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | Arrow's predicate checks and separately supplied external laws do not establish first-class proof terms with a documented trusted kernel. The inspected core type system and plugin routes leave proof construction/checking and its escape boundary unqualified. | [D109](#source-d109), [D111](#source-d111) |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | Local inference and Arrow loop invariants do not establish totality checking: the inspected loop example checks a nonnegative result, not termination, and documents incomplete loop-size reasoning. A checker, accepted recursion discipline and escape semantics remain unqualified. | [D104](#source-d104), [D112](#source-d112) |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | third_party | SessionKotlin projects a global protocol DSL into typed fluent/callback APIs, restricting message-state transitions beyond payload types. Its research repository uses JDK 11/coroutine infrastructure and optional refinement checks. Alias reuse, transport failure, cancellation and liveness require separate qualification. | [D113](#source-d113) |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | Named packages and imports organize definitions; a module is the compilation-associated set of interdependent files. Packages and modules are orthogonal, and multiplatform/build tooling determines concrete boundaries rather than making modules first-class values. | [D115](#source-d115) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | public/internal/protected/private restrict declaration naming; internal uses the compiler module boundary, with documented build/test friendship rules. This source visibility is not runtime access control or filesystem authority. | [D92](#source-d92), [D115](#source-d115) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | Qualified package names and import aliases disambiguate declarations. A package header, not filesystem placement, establishes membership; packages can span modules. | [D114](#source-d114), [D115](#source-d115) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | tooling | Kotlin/JVM consumes class/JAR interfaces through a classpath and emits independently consumable classes/JARs. Language/API/bytecode target choices remain explicit; this documents a target-specific compilation route, not a stable ABI shared with JS or Native. | [D116](#source-d116) |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | Packages, generic classes and expect/actual substitution do not establish module construction from module parameters. No concrete functor construction was established through the inspected module and multiplatform routes; dependency injection alone is not credited. | [D115](#source-d115), [D117](#source-d117) |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | unknown | Core specifies compilation-associated modules, while classifier initialization cycles can be unspecified. That does not settle which backend/build module cycles are accepted or their initialization behavior. A pinned build/target contract is needed before crediting predictable recursive modules. | [D115](#source-d115), [D7](#source-d7) |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | partial | Multiplatform common expect declarations omit implementations and are matched/merged with target actual declarations. This is a concrete independently written interface mechanism; expect/actual classes remain Beta in the inspected guide, and it is not a general ML module-signature system. | [D117](#source-d117) |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | unknown | Core function/reference behavior and Native managed-memory/foreign-handle routes were inspected without a concrete static at-most-once consumption checker. A manually disposed StableRef does not prove affine typing. Reopen for a pinned compiler/provider accepting single use and rejecting duplicated consumption, rather than asserting ecosystem-wide absence. | [S14](../profiles/kotlin.md#source-s14), [S7](../profiles/kotlin.md#source-s7), [D128](#source-d128) |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | unknown | Passing references and explicit foreign-handle disposal do not establish a transfer that statically invalidates the old binding. The function and Native foreign-API routes were checked; no current owned-move construction was qualified. Reopen with a pinned provider and a use-after-transfer rejection witness before B4 adoption. | [S14](../profiles/kotlin.md#source-s14), [D128](#source-d128) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | partial | On JVM, JDK 21 ReentrantReadWriteLock supplies concurrent read leases against cooperating writers; its documented dictionary example releases locks in finally. This is dynamic protocol discipline, not a static Kotlin borrow type, and aliases that bypass the lock remain possible. | [D126](#source-d126) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | partial | External first-party kotlinx.coroutines 1.11.0 Mutex excludes cooperating lock holders and is non-reentrant. JVM unlock happens-before subsequent successful locking; failed tryLock adds no such effect. It does not prohibit an alias from mutating the object without taking the lock. | [D125](#source-d125) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | partial | Kotlin/Native GC retains reachable managed objects. Foreign memory and StableRef disposal remain explicit lifetime obligations; opting into ExperimentalForeignApi does not prevent a raw pointer outliving storage. Managed reachability and statically checked foreign lifetime relations are separate. | [S7](../profiles/kotlin.md#source-s7), [D128](#source-d128) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | standard_library | Kotlin/Native memScoped groups native allocations and frees them when its block exits. Escaped pointers then dangle; the scope is not a static noescape proof. | [S9](../profiles/kotlin.md#source-s9) |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | language | Object arguments/assignments share references rather than implicitly clone objects. Generated data-class copy reconstructs primary-constructor properties only and is shallow, so nested mutable references remain shared. A val binding does not make the reachable object immutable. | [S14](../profiles/kotlin.md#source-s14), [D15](#source-d15), [D2](#source-d2) |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | partial | Parameters are read-only bindings, but passing a mutable object permits documented mutation visible to its caller, as the mutable-collection examples show. There is no implied copyback of a reassigned parameter or exclusive access to the caller's storage. | [S14](../profiles/kotlin.md#source-s14), [D2](#source-d2) |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | partial | Read-only collection interfaces qualify which mutations are available through that reference; mutable interfaces expose writes. Neither a read-only view nor val eliminates other writable aliases or makes the object graph deeply immutable. | [D2](#source-d2) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | partial | AutoCloseable.use defines explicit lifetime exit and closes on success or failure; ordinary managed-object scope exit is not implicit deterministic destruction. Native cleaners run later and are unsuitable for a required prompt release. | [D119](#source-d119), [D121](#source-d121) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | standard_library | Common AutoCloseable(action).use provides a concrete scoped action at exit, including exceptions. The action runs on each close, so repeated manual close needs idempotence. This is an explicit library scope, not a bare language defer statement. | [D120](#source-d120), [D119](#source-d119) |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | language | The Kotlin expression specification runs a finally block after the try or matching catch on ordinary and exceptional exits. It is cleanup control flow, not transactional rollback or protection against process termination. | [D6](#source-d6) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | standard_library | Common AutoCloseable.use pairs an acquired resource with close across block exits; Kotlin/Native memScoped independently releases scoped native allocations. Ownership and escape rules remain mechanism-specific. | [D119](#source-d119), [S9](../profiles/kotlin.md#source-s9) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | standard_library | In AutoCloseable.use, a failing body remains the primary exception and a close failure is suppressed onto it. This precedence is not universal: Native createCleaner explicitly leaves thrown cleanup behavior unspecified. | [D119](#source-d119), [D121](#source-d121) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | partial | External first-party kotlinx.coroutines documents finally with withContext(NonCancellable) for suspending cleanup that completes despite cancellation. The caller still waits for that block, so a hung release can hang completion; ordinary cancelled-context suspension alone does not supply this protection. | [S6](../profiles/kotlin.md#source-s6) |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | partial | Cooperative coroutine cancellation executes finally; suspending cleanup can use NonCancellable. That mask is not rollback or protection against process death. Using NonCancellable with launch/async severs the intended parent-child relation and is explicitly discouraged. | [S6](../profiles/kotlin.md#source-s6) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | partial | The current Kotlin/Native runtime documents a concurrent mark-and-sweep managed heap shared across threads, with reachability-based reclamation. Collector implementation and pauses are Native-specific; JVM, JS and Wasm must be qualified separately. | [S7](../profiles/kotlin.md#source-s7) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | partial | Native-managed Kotlin objects use tracing GC, but Objective-C/Swift objects crossing the documented bridge remain ARC-managed. GC timing influences foreign releases; this is reference counting at the interop layer, not a Kotlin-wide RC heap. | [D118](#source-d118) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | partial | Native GC reclaims unreachable pure-Kotlin cycles. The ARC integration guide explicitly excludes mixed cycles containing Objective-C objects, which need an ownership redesign or weak edge; tracing the Kotlin portion does not solve that foreign cycle. | [D118](#source-d118), [S7](../profiles/kotlin.md#source-s7) |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | partial | Experimental Kotlin/Native WeakReference does not retain its target, becomes null after collection, and yields a normal strong reference when retrieved successfully. This API's Native scope is not a universal multiplatform collection-timing contract. | [D122](#source-d122) |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | partial | Experimental Native createCleaner schedules cleanup sometime after the cleaner is deallocated, with unspecified thread/timing and possible parallel callbacks. Its resource must not retain the cleaner; capture cycles prevent collection. It offers no process-exit guarantee or documented resurrection protocol, and thrown cleanup behavior is unspecified. | [D121](#source-d121) |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | partial | Kotlin/Native exposes GC.collect (force and wait), allocator/collector options including markSingleThreaded, and gc=noop. Scheduling heuristics and experimental collector choices are not hard latency bounds; disabling collection permits unbounded retained heap growth. Other backends require their own runtime controls. | [S7](../profiles/kotlin.md#source-s7) |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | standard_library | Native usePinned prevents object movement for its block and unpins on exit; refTo pins during the C call. Retaining a pointer past that lease is invalid, even if the object remains reachable. | [S9](../profiles/kotlin.md#source-s9) |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | partial | Native CPointer, reinterpret and integer-address conversion expose unmanaged memory. Conversion preserves no automatic bounds, allocation or lifetime proof; ordinary Kotlin references have a different contract. | [S9](../profiles/kotlin.md#source-s9), [D128](#source-d128) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | partial | Native CStructVar represents C-layout storage, exposes byte-offset member access and size/alignment-bearing metadata. Its Type constructor is deprecated. This is target-specific foreign representation, not portable packing/offset annotations on normal Kotlin classes. | [D129](#source-d129), [S9](../profiles/kotlin.md#source-s9) |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | partial | Native C interop maps foreign types and requires explicit pointer ownership, conversion and lifetime discipline. ExperimentalForeignApi warns that mappings can be incomplete or unsound and ABI compatibility is best-effort; this is not arbitrary portable ABI safety. | [S9](../profiles/kotlin.md#source-s9), [D128](#source-d128) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | partial | Native staticCFunction requires a noncapturing callback; a separately retained StableRef can carry user state and must be disposed only after foreign use ends. A disposed context cannot safely be called again. | [S9](../profiles/kotlin.md#source-s9) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | Native C-interop and supported-target routes plus a targeted primary search did not establish a Kotlin inline-assembly operand/clobber contract. An out-of-line C/assembly shim remains an alternative, not evidence of inline syntax. Reopen for a named instruction and pinned compiler/provider witness. | [S9](../profiles/kotlin.md#source-s9), [D127](#source-d127) |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | partial | Experimental AtomicInt (API 2.4, since 2.1) offers load/store/exchange/CAS and arithmetic. JVM uses AtomicInteger semantics and Native documents volatile memory effects; JS/Wasm implementations are trivial and not thread-safe in this API contract. No caller-selectable relaxed/acquire/release ordering family is promised. | [D123](#source-d123) |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | JVM/Native Volatile documents atomic field visibility and happens-before effects, not device-register accesses; compound operations are not atomic. That API and Native C-interop routes did not establish a qualified MMIO construction. Reopen with a target C volatile wrapper plus required device barriers; thread visibility is not sufficient evidence. | [D124](#source-d124), [S9](../profiles/kotlin.md#source-s9) |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | Official Native target tiers and runtime GC controls were inspected; supported hosted targets and gc=noop do not demonstrate execution without the full runtime/OS. External bare-metal ports are not ruled out. Reopen for a pinned port with startup, allocator and runtime-symbol obligations documented. | [D127](#source-d127), [S7](../profiles/kotlin.md#source-s7) |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | tooling | ExperimentalForeignApi requires error-level opt-in around much unsafe Native interop, with documented platform-library exceptions. This marks a Beta trust boundary but neither confines all memory effects nor verifies foreign bodies, pointer lifetimes or ABI mappings. | [D128](#source-d128) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | language | Nullable T? explicitly represents absence; safe calls, null checks and Elvis selection provide checked access. !! instead throws on null. Platform types and initialization/interop boundaries remain escape routes, so this is not a blanket absence-of-NPE guarantee. | [S2](../profiles/kotlin.md#source-s2) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | standard_library | Kotlin 2.4 Result<T> (since 1.3) is success T or failure Throwable, with fold/getOrThrow/recover. Its error type is not a separate generic parameter; Arrow Either<E,A> supplies a more precise external alternative. Returning Result does not force the caller to inspect failure. 2026-10-12: rich errors (error/union types) are listed only as KEEP discussion, not a released feature. | [D131](#source-d131), [D132](#source-d132), [D241](#source-d241) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | throw and try/catch/finally transfer and handle nonlocal Throwable failures. All exception families are unchecked in Kotlin. Coroutine cancellation also uses exception paths; swallowing CancellationException can defeat cooperative cancellation, and neither catch nor finally implies rollback of prior external effects. | [D130](#source-d130), [S6](../profiles/kotlin.md#source-s6) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | absent | Kotlin's documented language exception model is unchecked: propagated Throwable families are not a checked Kotlin call contract. @Throws supplies target interop metadata rather than imposing Kotlin catch/declare checking. Explicit Result/Either failure values are a separate alternative, not checked exceptions. | [D130](#source-d130), [D131](#source-d131) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | third_party | External Arrow's inspected Either<E,A>/Raise<E> examples use bind to propagate a typed logical failure through an either/Raise computation and recover to translate it. This is concrete library control flow, not checked Kotlin exceptions, general resumption or automatic handling of cancellation/fatal failures. | [D132](#source-d132) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | partial | error() throws catchable IllegalStateException, whereas JVM/Native exitProcess terminates the process and never returns normally. These APIs distinguish recoverable exception flow from target-specific termination, not a universal Kotlin panic taxonomy; process exit has no portable finally-cleanup guarantee. | [D130](#source-d130), [D142](#source-d142) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | Flow.retry re-collects upstream and Arrow recover replaces an aborted failure; the inspected Kotlin Effects example resumes a Read operation but supplies no failure-site recovery menu/continuation protocol. These concrete routes do not establish this exact restart question. Inspect a provider's retry/use-value failure-site construction before LOG recovery credit. | [D141](#source-d141), [D132](#source-d132), [D136](#source-d136) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | standard_library | Throwable-based exceptions can retain a cause; the official guide wraps an IllegalStateException as the cause of IllegalArgumentException and demonstrates a custom cause-carrying hierarchy. Message/stack presentation and target details vary; a newly thrown wrapper need not preserve a cause unless supplied. | [D130](#source-d130) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | partial | require/check enforce predicates at runtime; experimental kotlin.contracts describes return and calls-in-place facts for compiler reasoning, not arbitrary proved contracts. Optional SnaKt adds pre/postcondition verification for selected translated functions; skipped targets, assumptions and unsupported syntax remain distinct trust boundaries. | [D130](#source-d130), [S10](../profiles/kotlin.md#source-s10), [D133](#source-d133), [D134](#source-d134) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | tooling | SnaKt specifications declare loopInvariants and check entry/preservation obligations for selected translated functions; Arrow Analysis separately demonstrates mutable-variable invariant rejection on an invalid assignment. These optional providers have different supported models. Neither establishes automatic checking of every object mutation, unchecked foreign path or current production compatibility. | [D134](#source-d134), [D112](#source-d112) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | partial | suspend function types constrain where suspension-capable functions may be called; ordinary non-suspending functions cannot directly call them, with the specified inline-lambda exception. kotlin.contracts adds selected invocation/return facts, not an exhaustive I/O, mutation, exception or capability effect set. | [D76](#source-d76), [S10](../profiles/kotlin.md#source-s10) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | partial | The specification permits non-suspending inline lambda parameters to contain suspension points when the higher-order call occurs in a suspending context. This preserves a narrow suspension effect through inline abstraction; it is not generic I/O/exception/authority effect-row polymorphism, and ordinary non-inline functions remain coloured. | [D76](#source-d76) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | partial | The external Kotlin Effects research prototype concretely defines Read: Effect<String>, performs it, handles it and resumes with Bob. Its documented semantics are deep handlers over coroutine continuations, explicitly not multishot. This is provider evidence, not core syntax, purity enforcement or demonstrated compatibility with current Kotlin releases. | [D136](#source-d136) |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | partial | The official context-parameter UserService example requires a service value for logging/user lookup; call-site resolution must find a compatible value and rejects ambiguity. Possession controls this typed access path, not all logging/network access: implementations and ambient APIs remain available. Explicit context arguments have a separate experimental opt-in. 2026-10-12: context parameters themselves are Stable since 2.4.0. | [D95](#source-d95), [D241](#source-d241) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | unknown | The inspected contract DSL records invocation/return facts, Arrow Analysis reasons about mutable-variable invariants, and SnaKt exposes selected proof obligations; none of these inspected sections establishes a checked effect-free callable contract including I/O/foreign calls. A concrete purity provider's rejection/escape rules remain needed before treating B9 code as pure. | [S10](../profiles/kotlin.md#source-s10), [D112](#source-d112), [D133](#source-d133), [D134](#source-d134) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | tooling | Optional CodeQL Java/Kotlin data and taint queries constrain configured source-to-sink flows for review gates. Kotlin extraction follows its JVM representation and may differ from source syntax; explicit models and queries determine coverage. This is not language noninterference, all implicit-flow protection or a Native/JS runtime barrier. | [D135](#source-d135) |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | tooling | JetBrains SnaKt's early K2 plugin translates selected Kotlin code/specifications to Viper and Z3; inspected pre/postcondition and loop-invariant examples define proof obligations. The README's JVM 2.3.0/0.1.0-SNAPSHOT profile needs local publication and solver setup. Unsupported syntax, skip modes and assume_unreachable prevent whole-language proof claims. | [D133](#source-d133), [D134](#source-d134) |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | language | Kotlin suspend declarations and suspending function calls provide source-level suspension without an await keyword. The specification lowers suspendable computation to continuations/state machines; kotlinx.coroutines supplies builders and scheduling separately. A suspend call need not actually suspend or start parallel work. | [D76](#source-d76) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | partial | External first-party kotlinx.coroutines 1.11.0 Deferred<T> is a cancellable future created by async or CompletableDeferred; await retrieves its result or throws. LAZY creation delays start until triggered. A Deferred handle alone does not imply lexical structure or that cancelling it stops foreign work. | [D138](#source-d138) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | partial | External first-party kotlinx.coroutines 1.11.0 coroutineScope returns only after its block and launched children complete; ordinary child failure cancels siblings, while supervisorScope changes that policy. Noncooperative children can delay joining, and acquisition/return cancellation races require cleanup. Independently launched/global jobs are not automatically covered. | [D139](#source-d139) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | partial | External first-party kotlinx.coroutines propagates parent Job cancellation to children; suspending checks or explicit isActive/ensureActive observation are cooperative. finally supports cleanup and NonCancellable permits necessary suspending cleanup, but blocked/noncooperative work can continue. Cancellation is not rollback, and a child cancelled before starting does not enter its body/finally. | [S6](../profiles/kotlin.md#source-s6) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | partial | External first-party kotlinx.coroutines 1.11.0 withTimeout cancels its scoped block and raises TimeoutCancellationException; it does not preempt blocking computation. The official Thread.sleep counterexample outlives its timeout. Cancellation can win after a result/resource is produced, so closeable acquisition needs an independent finally protocol. | [D140](#source-d140), [D139](#source-d139) |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | partial | CoroutineContext carries coroutine-local elements. In external first-party kotlinx.coroutines 1.11.0 JVM, ThreadLocal.asContextElement preserves a captured value across thread switches but does not track subsequent ThreadLocal writes. Scoped withContext rebinding is required; mutable objects in context still need synchronization or confinement. | [D76](#source-d76), [D13](#source-d13) |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | language | The specification represents suspendable computation with continuations and state machines holding local variables and a state label. It transfers control at suspension points rather than preserving an arbitrary native thread stack; ordinary blocking calls remain blocking. Scheduling and concurrent interleavings depend on the selected runtime/library. | [D76](#source-d76) |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | partial | External first-party kotlinx.coroutines 1.11.0 Channel offers rendezvous or finite capacity with SUSPEND overflow to slow senders. UNLIMITED and drop/conflation policies do not provide that bound. Prompt cancellation can throw after channel state changes; neither delivery rollback nor a bound on all producer allocations follows. | [D137](#source-d137) |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | Kotlin/JVM's standard kotlin.concurrent.thread creates a java.lang.Thread running a block in the same process. Start, daemon status, priority and context classloader are configurable; daemon-only JVMs may exit. This target-specific API is not common Kotlin/JS threading. | [D143](#source-d143) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | partial | External first-party kotlinx.coroutines 1.11.0 Channel supplies rendezvous/buffered message exchange. Capacity and overflow policy matter; unlimited buffering can grow, and prompt cancellation may throw after channel state changes. onUndeliveredElement plus recipient cleanup is required for transferred-resource safety, not delivery rollback. | [D137](#source-d137) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | partial | On Kotlin/JVM, kotlinx.coroutines 1.11.0 actor starts a mailbox-consuming coroutine; private state confined to that loop gives a concrete actor pattern. The builder is ObsoleteCoroutinesApi. Closing drains queued work, while cancellation can abandon it; shared mutable payload aliases are not statically excluded. | [D144](#source-d144) |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | partial | The inspected kotlinx.coroutines Mutex and confinement examples prevent conflicting access only when all accesses follow that protocol. Kotlin/JVM does not gain actor-style static isolation from launch or a dispatcher; leaking mutable state outside withLock/confinement defeats the boundary. | [D86](#source-d86), [D125](#source-d125) |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | partial | kotlinx.coroutines 1.11.0 Mutex is nonreentrant and suspends waiters, with a JVM unlock-to-successful-lock happens-before contract. Kotlin/JVM can also use JDK21 ReentrantLock/Condition: waits release/reacquire the lock and can throw on interruption. These are cooperative library/host mechanisms, not mandatory protection of every field. | [D125](#source-d125), [D145](#source-d145) |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | third_party | Arrow STM supplies a race-excluded transactional subset when shared state is held in TVars and accessed through atomically. This is a provider/runtime discipline, not a Kotlin-wide static race checker; ordinary escaped objects and external side effects are outside the transaction guarantee. | [D146](#source-d146), [D86](#source-d86) |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | third_party | Arrow STM composes TVar updates inside atomically with retry/orElse and conflict retry. Transactions may execute repeatedly, so arbitrary external effects are unsafe; ordinary try/catch is not STM rollback, for which the provider exposes STM.catch. This separately installed library is not Kotlin core syntax. | [D146](#source-d146) |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | third_party | Arrow's parMap executes collection work concurrently with a configurable concurrency limit; parMapUnordered trades order for completion-driven results. Failure cancellation does not undo already performed effects, and neither speedup nor a universal memory bound follows from a concurrent API. | [D147](#source-d147) |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | third_party | On Kotlin/JVM, Apache Pekko 1.7.0's Java-compatible actor/cluster APIs span nodes with explicit membership and failure detection. Unreachable is not yet down/removed; downing policy controls recovery/relocation after failure or partition. This is a deployed external JVM system, not portable coroutine semantics or reliable exactly-once messaging. | [D149](#source-d149) |

## F27

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F27.supervision](../detail-features/f27.md#f27supervision) Supervision trees | third_party | Apache Pekko 1.7.0 Java DSL, usable on Kotlin/JVM, wraps child behavior in configured exception-specific restart/resume/stop strategies. Typed actors otherwise stop on failure; recreating mutable state requires a behavior factory. Restart is not durable restoration or automatic replay of the failed operation. | [D148](#source-d148) |
| [F27.restart_policy](../detail-features/f27.md#f27restart_policy) Bounded restart policies | third_party | Pekko 1.7.0 defines restart.withLimit, child-stop behavior with an override, PreRestart versus PostStop cleanup and watched-child failure escalation. Unhandled termination can fail the parent. Those explicit strategy relationships are provider semantics, not SupervisorJob automatically restarting children. | [D148](#source-d148) |
| [F27.durable_workflow](../detail-features/f27.md#f27durable_workflow) Durable workflows | third_party | Kotlin/JVM can use Temporal's external Java SDK and temporal-kotlin module with a durable Temporal service. The inspected 1.33.0 setup records workflow progress for recovery rather than preserving a live thread. Its in-memory development-server example is not a durable production configuration. | [D150](#source-d150), [D151](#source-d151) |
| [F27.deterministic_replay](../detail-features/f27.md#f27deterministic_replay) Deterministic recovery replay | third_party | Temporal JVM workflows replay event history subject to deterministic workflow code. getVersion records history markers for compatible branches; old histories still require the corresponding branches. Worker-version pinning/cutover has separate limits and does not rewrite all running executions or allow arbitrary nondeterministic effects. | [D152](#source-d152), [D151](#source-d151) |
| [F27.idempotency](../detail-features/f27.md#f27idempotency) Idempotent operation support | third_party | Temporal enforces a namespace-scoped single open Workflow ID, with explicit conflict/reuse policies for further starts. This is repeated workflow-admission identity, not exactly-once arbitrary activity side effects; Run ID changes and permitted closed-ID reuse limit the deduplication scope. | [D153](#source-d153), [D151](#source-d151) |
| [F27.state_migration](../detail-features/f27.md#f27state_migration) Live state migration | partial | Android's external first-party Room3 migration mechanism transforms persistent schemas using versioned automatic/manual paths; the current guide uses 3.0.3. Missing paths raise an error unless destructive fallback is explicitly enabled, which deletes data. This is store migration, not live coroutine/frame conversion; schema validation alone does not verify preserved values. | [D154](#source-d154) |
| [F27.self_stabilization](../detail-features/f27.md#f27self_stabilization) Proved self stabilization | unknown | Pekko supervision and Temporal retries do not establish closure/convergence under arbitrary fault states. Collektive's inspected Kotlin field-calculus plugin/gradient route is a relevant alternative, but the inspected overview does not supply the exact algorithm theorem, initial-state set and fairness assumptions required here. | [D155](#source-d155), [D148](#source-d148) |
| [F27.reconciliation](../detail-features/f27.md#f27reconciliation) Derived state reconciliation | tooling | KSP incremental processing rebuilds generated outputs using processor-declared root source/output associations and traced type dependencies. Dirty propagation differs for aggregating and isolating outputs. Incorrect dependencies can defeat freshness; a clean build is the independent control, not evidence of a distributed consistent cut. | [D156](#source-d156) |

## F28

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | language | Kotlin const val requires a top-level/object/companion property of primitive or String type without a custom getter; uses are inlined at compilation. It is a restricted constant-expression facility, not arbitrary user-function compile-time execution, and recompilation matters when public constants change. | [D9](#source-d9) |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | tooling | External KotlinPoet substitutes formatted string code blocks into generated Kotlin source before ordinary compilation. Its method bodies are strings, not an expression AST. This is a concrete source-generation tool, not a built-in token preprocessor or automatic binding hygiene. | [D157](#source-d157) |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | unknown | KSP generates source files and KotlinPoet formats code strings, but their inspected contracts do not establish automatic capture-avoiding binding expansion. Arrow Meta's compiler/quote overview also did not establish a current compatible hygiene guarantee. Naming discipline is not proof of hygiene. | [S12](../profiles/kotlin.md#source-s12), [D157](#source-d157), [D158](#source-d158) |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | tooling | KSP 2.3.10's documented KGP 2.2.10-2.3.x setup inspects declaration/type symbols and generates source files compiled alongside originals. It does not expose expression/function bodies or rewrite existing source. Compiler extensions therefore remain tool/version-scoped, not arbitrary portable AST macros. | [S12](../profiles/kotlin.md#source-s12) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | tooling | KSP generates declarations from symbol/type inspection without function-body rewriting. A concrete first-party derivation is the Kotlin serialization compiler plugin generating serializers for @Serializable types, with separately selected runtime libraries and versions. Generated conformance does not establish behavioral laws. | [S12](../profiles/kotlin.md#source-s12), [D164](#source-d164) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | unknown | KSP output is checked when subsequently compiled, while KotlinPoet builds strings and Arrow Meta's overview mentions quotes/transformations. These inspected routes do not establish a current checked later-stage code-value or binding-preservation contract. Generic code generation is not credited as typed staging. | [S12](../profiles/kotlin.md#source-s12), [D157](#source-d157), [D158](#source-d158) |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | partial | Gradle's process-isolated Worker API exposes worker JVM heap settings, but a compatible reused daemon may have a larger heap than a new work request. This is a host resource bound for selected build work, not Kotlin evaluation fuel, a per-expansion budget or a guaranteed per-item timeout. | [D159](#source-d159) |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | unknown | Inspected KSP, Gradle Worker isolation and security guidance do not establish a built-in file/network/process-denial policy for Kotlin plugins. Separate classloaders/processes are not that policy; IDE sync itself executes build logic. A host sandbox may supply restrictions, but none was established for this scoped route. | [D159](#source-d159), [D160](#source-d160) |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | tooling | Kotlin Multiplatform Gradle targets/source sets select which declarations enter each compilation before runtime. Platform-specific source sets can use host APIs unavailable in common code. This is build-level selection, not a claim that constant Boolean branches are a textual #if preprocessor. | [D161](#source-d161) |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | partial | Kotlin/JVM reflection uses the separately configured kotlin-reflect artifact to inspect class/callable/property structure; the current guide shows 2.4.20. JS reflection is limited, so JVM member inspection is not a portable guarantee across Kotlin targets or stripped deployments. | [S11](../profiles/kotlin.md#source-s11) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | language | Kotlin annotation classes attach structured arguments to declared targets, with source, binary or runtime retention; runtime is the documented default. Retention and target determine the available tool/runtime metadata, not permission to execute annotation-provided code. | [D162](#source-d162) |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | partial | The explicitly experimental JVM custom-scripting API supplies BasicJvmScriptingHost.eval with compilation/evaluation configuration and diagnostics. Its tutorial resolves declared Maven dependencies and executes supplied Kotlin scripts. Those scripts/dependencies require host trust; configuration is not established sandboxing, and the API is documented for evaluation only. | [D163](#source-d163) |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | partial | On Kotlin/JS, dynamic permits runtime JavaScript member/property calls and disables the corresponding static type/null checks. It is not supported on JVM and can fail according to JavaScript runtime behavior; it does not make every Kotlin class structurally extensible. | [D105](#source-d105) |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | partial | The Kotlin 2.4.20 serialization plugin plus external first-party kotlinx.serialization 1.11.0 generates encode/decode shape from @Serializable backed properties and customization annotations. That explicit generated representation is not arbitrary reflective dumping; R8 can require extra keep rules, and a generated schema does not automatically guarantee cross-version compatibility. | [D164](#source-d164) |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | platform_api | On Kotlin/JVM with JDK21, StackWalker inspects current-thread frames through a bounded-lifetime stream; options govern hidden/reflection frames and retained class references. This is a host stack view, not complete suspended-coroutine history, arbitrary optimized local-variable recovery or a common Kotlin target guarantee. | [D165](#source-d165) |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | partial | Kotlin's standard TODO(): Nothing can stand in an expression while surrounding code remains type-checked, and paths not reaching it can execute. Reaching the placeholder always throws NotImplementedError, optionally with a reason; it is not an interactive hole-goal solver or resumable missing-expression value. | [D166](#source-d166) |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | platform_api | For Kotlin/JVM on JDK 21, java.nio.file.Files provides create/read/write/copy/move/delete and directory APIs through a filesystem provider. I/O and access failures are explicit; permissions/ACLs and process authority govern access. These Java-host services are not a portable Kotlin Native/JS/Wasm filesystem contract. | [D167](#source-d167) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | platform_api | Kotlin/JVM can use JDK 21 ProcessBuilder/Process to start and control child processes, obtain status and wait or request termination. OS executable/environment/permission rules still apply. Process.destroy or destroyForcibly concerns the represented process; neither implies rollback of external work nor a race-free descendant-tree cleanup policy. | [D169](#source-d169) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | platform_api | On JDK 21, Kotlin/JVM uses Socket/ServerSocket for stream connections and DatagramSocket for datagrams. These host APIs expose addresses/options, blocking I/O and explicit close; supported options and failure modes depend on the OS/provider. This is not common Kotlin transport support or destination authority. | [D173](#source-d173), [D212](#source-d212), [D174](#source-d174) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | platform_api | Kotlin/JVM can use JDK 21 java.net.http.HttpClient for HTTP/1.1 and HTTP/2 clients and jdk.httpserver.HttpServer for a lightweight server. These are different components with different policy/production boundaries; neither establishes an HTTP implementation for every Kotlin target or bundles an application router/security policy. | [D177](#source-d177), [D181](#source-d181) |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | partial | Separately installed first-party kotlinx.serialization supplies JSON plus a compiler plugin/runtime; inspected API documentation is 1.12.0-RC, not a stable-version claim. JsonBuilder controls strictness/unknown keys and special floats (normally rejected). Typed serializers constrain numeric representation and can reject malformed or out-of-range input; this is not arbitrary-precision or lossless source-text preservation. | [D192](#source-d192), [D193](#source-d193) |
| [F30.database](../detail-features/f30.md#f30database) Database access | platform_api | For Kotlin/JVM, JDK 21 JDBC supplies Connection/Statement-oriented interfaces and DriverManager discovery, not a bundled driver for every database. Concrete drivers or an embedded engine must be installed separately. Database connectivity, SQL support and transaction behavior follow the selected driver/server, not Kotlin's type system. | [D182](#source-d182), [D183](#source-d183) |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | platform_api | Kotlin/JVM on JDK 21 can distinguish wall time via System.currentTimeMillis/java.time from elapsed System.nanoTime and ZonedDateTime calendar conversion. Common Kotlin TimeSource.Monotonic is another elapsed-time interface. Epoch time, local civil time and per-clock marks are not interchangeable; zone data and host suspension semantics need separate qualification. | [D187](#source-d187), [D185](#source-d185), [D203](#source-d203) |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | standard_library | Kotlin 2.4's Random(seed) is a reproducible simulation PRNG only within the same Kotlin runtime version; future versions may change its sequence, and the JVM seeded generator is not thread-safe. For secrets, Kotlin/JVM can select JDK 21 SecureRandom instead; a deterministic seed is not a cryptographic-entropy guarantee. | [D209](#source-d209), [D202](#source-d202), [D184](#source-d184) |
| [F30.cryptography](../detail-features/f30.md#f30cryptography) Cryptographic primitives | platform_api | Kotlin/JVM uses JDK 21 JCA/JCE provider-based cryptography. Algorithms are selected by service/name and optionally provider; available implementations differ across runtimes/installations. A provider API or algorithm name is not a FIPS certificate, approved configuration or key lifecycle. Pin the actual implementation and permitted algorithms for the deployment. | [D208](#source-d208) |
| [F30.configuration](../detail-features/f30.md#f30configuration) Configuration and environment | third_party | External Hoplite supplies Kotlin/JVM configuration loading into data classes, combining file/environment/property sources and typed decoders. Missing or unconvertible values produce diagnostic failures rather than magically typed input. Source precedence, secrets handling and application cross-field/domain constraints remain explicit configuration/application policy, not Kotlin language enforcement. | [D194](#source-d194) |
| [F30.logging](../detail-features/f30.md#f30logging) Logging and tracing | platform_api | Kotlin/JVM can use JDK 21 java.util.logging.Logger, structured LogRecord fields and selected Handlers/Formatters; level filtering can avoid constructing disabled messages. This host facility is not automatic distributed trace propagation, durable export, safe redaction or a stable JSON schema. Those guarantees require an explicitly configured backend/application contract. | [D190](#source-d190) |
| [F30.serialization](../detail-features/f30.md#f30serialization) Structured serialization | partial | First-party but separately installed kotlinx.serialization uses a compiler plugin and format-specific runtime to encode/decode serializable values; JSON is a named supported format. Serializer configuration, defaults, unknown fields and numeric types affect compatibility. Generated serializers do not by themselves promise stable bytes or automatic bidirectional schema evolution. | [D193](#source-d193), [D192](#source-d192) |
| [F30.buffered_io](../detail-features/f30.md#f30buffered_io) Buffered stream IO | platform_api | For Kotlin/JVM/JDK 21, BufferedInputStream/BufferedOutputStream wrap byte streams: reads may return fewer bytes or EOF; writes buffer or bypass the buffer, and flush sends buffered bytes downstream. Close and I/O errors must be handled explicitly. A successful flush is not disk durability or an atomic all-or-nothing write after a later failure. | [D170](#source-d170), [D171](#source-d171) |
| [F30.paths](../detail-features/f30.md#f30paths) Path manipulation | platform_api | Kotlin/JVM/JDK 21 Path uses provider/target-specific components and resolve/normalize operations. normalize is lexical and can change the referenced file when symlinks are involved; toRealPath consults the filesystem and may fail. Neither a normalized string nor a prior real-path check is a race-free traversal-authorization mechanism. | [D172](#source-d172) |
| [F30.directory_walk](../detail-features/f30.md#f30directory_walk) Directory traversal | platform_api | JDK 21 Files.walkFileTree is depth-first, does not follow symbolic links by default and exposes visit-failure handling. FOLLOW_LINKS enables cycle detection with FileSystemLoopException; sibling order is not a sorted-order promise. Permission failures and concurrent changes can prevent a complete snapshot; consumers choose termination, continuation and reconciliation. | [D167](#source-d167) |
| [F30.temporary_files](../detail-features/f30.md#f30temporary_files) Temporary files and directories | platform_api | JDK 21 Files.createTempFile/createTempDirectory choose unused names and can set creation attributes atomically where supported. Default permissions are provider-dependent, not a universal mode. The creator owns close/delete; DELETE_ON_CLOSE or shutdown cleanup is conditional and does not promise cleanup after crash or abrupt OS termination. | [D167](#source-d167) |
| [F30.atomic_file_replace](../detail-features/f30.md#f30atomic_file_replace) Atomic file replacement | platform_api | JDK 21 Files.move with ATOMIC_MOVE requests a provider-supported atomic move; unsupported cross-store/provider cases throw AtomicMoveNotSupportedException. Other options are ignored, and replacing an existing target under ATOMIC_MOVE is implementation-specific. Without atomic mode a failed move may leave undefined state; atomic visibility does not establish crash durability. | [D167](#source-d167) |
| [F30.file_watching](../detail-features/f30.md#f30file_watching) File change notifications | platform_api | JDK 21 WatchService reports provider-dependent, potentially coalesced file events and OVERFLOW; consumers must rescan authoritative state on loss and reset keys to continue receiving events. Notifications do not mean writers have finished and need not expose every transient change. Watch-key lifecycle and directory re-registration are application responsibilities. | [D168](#source-d168) |
| [F30.cli_arguments](../detail-features/f30.md#f30cli_arguments) Command line parsing | third_party | External Clikt supplies Kotlin command-line option/argument parsing, subcommands and typed conversion/validation with usage/error handling. It is a separately versioned multiplatform library, not implicit behavior of main(args). Domain constraints and the selected exit-versus-exception handling route remain application choices; target support follows the package. | [D195](#source-d195) |
| [F30.subprocess_pipes](../detail-features/f30.md#f30subprocess_pipes) Subprocess streams and lifecycle | platform_api | JDK 21 Process exposes child input/output/error streams and redirection policies. Its contract warns that limited native pipe buffering can block or deadlock unless the parent promptly writes/drains. Close endpoints, consume both outputs and coordinate termination/wait explicitly; coroutine cancellation alone does not establish process-tree cleanup. | [D169](#source-d169) |
| [F30.tcp](../detail-features/f30.md#f30tcp) TCP connections and listeners | platform_api | JDK 21 Socket and ServerSocket supply Kotlin/JVM clients/listeners with stream I/O and explicit close. Reads may be partial; positive SO_TIMEOUT bounds a read/accept wait while zero means infinite, and timeout leaves the socket valid. A read/connect timeout is not a total protocol deadline or rollback of bytes already sent. | [D173](#source-d173), [D212](#source-d212), [D170](#source-d170) |
| [F30.udp](../detail-features/f30.md#f30udp) UDP datagrams | platform_api | JDK 21 DatagramSocket sends/receives addressed DatagramPackets with message boundaries; receive truncates an oversized message to the supplied packet buffer. Timeouts/close and permitted socket options are host-specific controls. UDP supplies neither delivery/order reliability nor a recoverable remainder of a truncated datagram; inspect received length/address before decoding. | [D174](#source-d174) |
| [F30.dns](../detail-features/f30.md#f30dns) Name resolution | platform_api | JDK 21 InetAddress performs host resolution through the installed resolver and returns addresses or UnknownHostException. Positive/negative/stale caching policies are configurable (negative default ten seconds; other defaults vary). Its synchronous lookup does not supply a general cancellation or application address-selection policy; DNS success is not destination authorization. | [D175](#source-d175) |
| [F30.url_processing](../detail-features/f30.md#f30url_processing) URL parsing and encoding | platform_api | JDK 21 URI parses components, resolves/normalizes references and distinguishes raw/decoded forms. Multi-component constructors quote illegal characters; the one-string form requires valid escaping and can throw URISyntaxException. Query text is not a universally parsed key-value schema, and URI validity does not establish safe schemes, hosts, redirects or filesystem destinations. | [D176](#source-d176) |
| [F30.tls](../detail-features/f30.md#f30tls) TLS connections | platform_api | Kotlin/JVM on JDK 21 uses JSSE providers, SSLContext, trust managers and SSLParameters for TLS policy. Raw SSLSocket/SSLEngine do not automatically enforce HTTPS hostname matching: set endpoint identification or verify explicitly. Trust roots, disabled algorithms and enabled protocols depend on provider/configuration; TLS availability is not compliance or safe custom-trust-manager proof. | [D200](#source-d200) |
| [F30.http_client](../detail-features/f30.md#f30http_client) HTTP requests | platform_api | JDK 21 HttpClient sends synchronous/asynchronous requests and exposes status, headers and BodyHandler-selected bodies, preferring HTTP/2 with HTTP/1.1 support. Kotlin/JVM must distinguish transport failure from an HTTP error status. The chosen handler determines buffering/streaming and ownership; platform defaults do not bound all response bodies or external effects. | [D177](#source-d177), [D205](#source-d205), [D215](#source-d215) |
| [F30.http_server](../detail-features/f30.md#f30http_server) HTTP serving | platform_api | The JDK 21 jdk.httpserver component provides a lightweight listener, executor and HttpHandler contexts matched by longest literal case-sensitive URI-path prefix. Kotlin/JVM applications must implement request-body/header budgets, routing policy and response/stream cleanup. This is not a production-hardening guarantee or a portable common-Kotlin server framework. | [D181](#source-d181) |
| [F30.http_streaming](../detail-features/f30.md#f30http_streaming) HTTP body streaming | platform_api | JDK 21 HttpClient selects streaming response handlers (for example input-stream/publisher bodies) instead of collecting a full body; publishers/subscribers control flow. Its contract requires exhausting, closing or cancelling bodies for orderly completion/shutdown. A completed response future can precede body consumption, and cancellation need not immediately end underlying network work. | [D177](#source-d177), [D215](#source-d215) |
| [F30.http_pooling](../detail-features/f30.md#f30http_pooling) HTTP connection reuse | platform_api | JDK 21 HttpClient owns reusable connections; its HTTP module documents idle keepalive defaults of thirty seconds and implementation properties. The HTTP/1 connection-pool size property bounds idle cache size, not all active requests. Drain/close/cancel streaming bodies and reuse the intended client; neither a cache limit nor reuse proves a total memory/concurrency bound. | [D179](#source-d179), [D177](#source-d177) |
| [F30.http_timeouts](../detail-features/f30.md#f30http_timeouts) HTTP deadlines and cancellation | platform_api | JDK 21 HttpClient.Builder.connectTimeout applies when establishing a connection; HttpRequest.Builder.timeout is infinite when omitted. Response/body handler choice matters: receiving headers or a response object is not necessarily consuming an entire streaming body. Explicit body/overall budgets remain needed, and cancelling the future does not guarantee immediate transport cleanup or undo server processing. | [D205](#source-d205), [D178](#source-d178), [D177](#source-d177), [D215](#source-d215) |
| [F30.http_redirects](../detail-features/f30.md#f30http_redirects) HTTP redirect policy | platform_api | JDK 21 HttpClient defaults to NEVER following redirects; ALWAYS and NORMAL are alternatives, with NORMAL forbidding HTTPS-to-HTTP downgrade. Its documented 301/302 POST handling converts to GET. These policies are not an application destination allowlist or a blanket credential-forwarding guarantee; sensitive cross-origin forwarding needs explicit policy review. | [D205](#source-d205), [D204](#source-d204) |
| [F30.http_cookies](../detail-features/f30.md#f30http_cookies) HTTP cookie handling | platform_api | JDK 21 CookieManager separates CookiePolicy from CookieStore; the default store is in-memory and default acceptance is ACCEPT_ORIGINAL_SERVER. HttpClient can be given a cookie handler; persistence requires a selected/custom store. The documented RFC2965/URI-domain mechanism is not complete modern browser cookie-policy equivalence or destination authorization. | [D206](#source-d206), [D207](#source-d207), [D205](#source-d205) |
| [F30.websockets](../detail-features/f30.md#f30websockets) WebSocket messaging | platform_api | JDK 21 HttpClient creates client WebSockets with text/binary fragments, asynchronous sends and demand-controlled receive callbacks through request(n). Demand counts callbacks, not total message bytes. Applications must bound fragmented-message assembly and queued sends; sendClose completion differs from full peer close, while abort closes input/output abruptly. | [D180](#source-d180), [D177](#source-d177) |
| [F30.csv](../detail-features/f30.md#f30csv) CSV processing | third_party | Kotlin/JVM can use external Apache Commons CSV; inspected API is 1.14.2-SNAPSHOT, so not a release qualification. CSVFormat selects delimiter, quote, escape and named dialect rules; parser/printer process records. Malformed quoting/I/O errors and configurable leniency need policy, while consistent column counts/types remain application schema checks. | [D196](#source-d196) |
| [F30.xml](../detail-features/f30.md#f30xml) XML processing | platform_api | JDK 21 JAXP supplies DOM/SAX and transformation/writing facilities to Kotlin/JVM. Explicit FEATURE_SECURE_PROCESSING and external-access/processing-limit settings matter: default secure features do not mean all outbound entity access is disabled. Configure entity, DTD, stylesheet and expansion budgets for the chosen factory/provider rather than trusting XML parser availability. | [D201](#source-d201) |
| [F30.toml](../detail-features/f30.md#f30toml) TOML processing | third_party | External TomlJ's current README (2.1.1) documents TOML 1.1.0 parsing/writing and explicit V1_0_0 mode. Values map to String/Long/Double/Boolean, arrays/tables and java.time date/time types. Check parse errors before typed reads; missing getters return null, wrong types throw. Binding errors and format-version selection remain explicit; pin the library rather than relying on changing defaults. | [D214](#source-d214), [D197](#source-d197) |
| [F30.compression](../detail-features/f30.md#f30compression) Compression streams | platform_api | JDK 21 java.util.zip provides GZIPInputStream/GZIPOutputStream and deflate-based streaming for Kotlin/JVM. Format/I/O failures are explicit; finish differs from close and syncFlush is an output option. Buffer size does not cap total expansion, ratio or time: enforce decompression budgets, including on malformed/truncated or trailing data. | [D189](#source-d189), [D213](#source-d213) |
| [F30.archives](../detail-features/f30.md#f30archives) Archive processing | platform_api | JDK 21 ZipInputStream reads ZIP local entries as a stream; it does not itself safely extract paths and does not expose all central-directory attributes, including information needed for some symlink policies. Application extraction must reject traversal, choose symlink rules and bound entries/expanded bytes. Closing streams and cleaning partial output are separate obligations. | [D188](#source-d188) |
| [F30.database_driver_api](../detail-features/f30.md#f30database_driver_api) Database driver interfaces | platform_api | JDK 21 JDBC offers Connection and DriverManager discovery for Kotlin/JVM; query/statement behavior belongs to the chosen registered driver. Service loading does not install a missing driver or guarantee an SQL dialect/engine. Deployment, authentication, pooling and unsupported-feature failures must be qualified independently of the neutral API. | [D183](#source-d183), [D182](#source-d182) |
| [F30.embedded_database](../detail-features/f30.md#f30embedded_database) Embedded database access | third_party | External H2 is a named embedded Java engine usable by Kotlin/JVM; its current feature manual distinguishes in-memory/persistent databases and embedded/server modes. Embedded access normally shares one JVM/classloader; concurrency/durability depend on configuration. The manual warns that interrupting embedded I/O can corrupt data; pin the engine release and avoid treating coroutine cancellation as safe shutdown. | [D198](#source-d198) |
| [F30.database_transactions](../detail-features/f30.md#f30database_transactions) Database transaction APIs | platform_api | JDK 21 JDBC Connection defaults auto-commit on; disabling it enables explicit commit/rollback, with supported isolation determined by the driver. Closing with an active transaction has implementation-defined results, and changing isolation mid-transaction is also implementation-defined. Cancellation or connection loss is not universally equivalent to rollback; inspect the chosen engine/driver outcome. | [D182](#source-d182), [D198](#source-d198) |
| [F30.monotonic_clock](../detail-features/f30.md#f30monotonic_clock) Monotonic elapsed time | standard_library | Kotlin TimeSource.Monotonic supplies elapsed marks using the target's available monotonic source; JDK 21 System.nanoTime is unrelated to wall time and meaningful through differences within one JVM. Nanosecond units do not guarantee nanosecond resolution. Neither API establishes cross-process/machine comparability or one universal OS-suspension policy across Kotlin targets. | [D203](#source-d203), [D187](#source-d187) |
| [F30.calendar_timezones](../detail-features/f30.md#f30calendar_timezones) Calendar and time zone conversion | platform_api | JDK 21 ZonedDateTime on Kotlin/JVM uses named-zone rules: ordinary gap resolution shifts forward; overlaps retain a valid previous offset or otherwise choose the earlier one, with explicit earlier/later alternatives. ZoneRulesProvider exposes versions. Reproducibility requires recording provider/tzdb and resolution policy, not just storing a naive local timestamp. | [D185](#source-d185), [D186](#source-d186) |
| [F30.secure_random](../detail-features/f30.md#f30secure_random) Cryptographic random bytes | platform_api | JDK 21 SecureRandom supplies provider-based cryptographically strong bytes to Kotlin/JVM, with algorithm/provider selection and self-seeding unless explicitly seeded first. Entropy acquisition may block, and unavailable algorithms/providers or provider failure must be handled. A manually supplied predictable seed defeats the intended entropy assumption; this is distinct from kotlin.random.Random(seed). | [D184](#source-d184), [D209](#source-d209) |
| [F30.hashing](../detail-features/f30.md#f30hashing) Checksums and cryptographic digests | platform_api | JDK 21 MessageDigest supplies incremental/one-shot cryptographic digests including required SHA-256; java.util.zip uses CRC32 for checksums. Algorithm/provider lookup and digest lifecycle are explicit. Neither CRC nor an unkeyed digest is authentication or a password-hardening function; select MAC/signature/KDF protocols separately rather than inferring them from hash availability. | [D191](#source-d191), [D213](#source-d213), [D208](#source-d208) |
| [F30.metrics](../detail-features/f30.md#f30metrics) Metrics instrumentation | third_party | External Micrometer gives Kotlin/JVM counters, gauges and distribution-oriented meters through registries/exporters. Gauges sample current values and lose intervening updates; aggregation/export semantics depend on backend. MeterFilter maximumAllowableMetrics/Tags can bound admission, but cardinality controls must be configured and object lifetimes retained; API calls do not establish independent measurement accuracy. | [D199](#source-d199), [D210](#source-d210), [D211](#source-d211) |

## F31

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | Kotlin integrates with Gradle to resolve dependencies, compile targets and package artifacts. The Kotlin Gradle plugin and build scripts are tooling inputs, not language module semantics; repositories, plugin versions and host authority must be configured separately. | [S8](../profiles/kotlin.md#source-s8), [D160](#source-d160) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | tooling | Gradle dependency locking records resolved versions for selected configurations; locking all project configurations does not automatically lock buildscript configurations. A fixed version is not immutable artifact content, particularly for changing modules. Replay also requires repositories/artifacts and the appropriate lock state. | [D216](#source-d216), [S13](../profiles/kotlin.md#source-s13) |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | tooling | Gradle composite builds include separate builds and substitute matching project dependencies while coordinating tasks. Included builds retain independent repositories, plugins and properties; this is not a merged configuration scope or a Kotlin package-visibility rule. | [D218](#source-d218) |
| [F31.reproducible_build](../detail-features/f31.md#f31reproducible_build) Reproducible build support | partial | Gradle 9's reproducible archive defaults normalize timestamps and ordering, but documentation also requires controlled toolchains, dependencies and generated inputs. Pinning a Java major version is weaker than pinning the precise JDK. These controls narrow variability without guaranteeing every Kotlin/native/plugin task is reproducible. | [D160](#source-d160), [D216](#source-d216), [S13](../profiles/kotlin.md#source-s13) |
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | tooling | Gradle dependency verification compares artifacts with configured checksums or trusted signatures. Bootstrap-generated metadata must be independently reviewed; recording compromised bytes merely blesses them. Ignored keys and checksum fallback affect policy, and verification does not itself audit vulnerability advisories or constrain build execution. | [S13](../profiles/kotlin.md#source-s13) |
| [F31.offline_build](../detail-features/f31.md#f31offline_build) Offline builds | partial | Gradle --offline prevents dependency-resolution network access and fails when required cached artifacts are unavailable. It does not confine arbitrary build scripts or plugins that initiate their own network operations. A build-wide no-network guarantee requires a separately enforced host boundary. | [D217](#source-d217), [D160](#source-d160) |
| [F31.vulnerability_audit](../detail-features/f31.md#f31vulnerability_audit) Dependency vulnerability auditing | tooling | External OSV-Scanner documents Java/Gradle lockfile and verification-metadata inputs, providing an advisory route for Kotlin/JVM dependencies. Resolved inputs are preferable to incomplete manifests. Coverage is database/ecosystem-dependent and does not automatically include all Kotlin/Native, npm or platform dependencies. | [D219](#source-d219) |
| [F31.build_sandbox](../detail-features/f31.md#f31build_sandbox) Build sandboxing | unknown | Gradle's security guidance treats build scripts as executable authority and recommends external isolation; the inspected dependency/cache controls do not enforce declared input access. No concrete Kotlin build-wide confinement contract was established. Next inspect a pinned container/VM policy and undeclared-read/network tests for FORGE, rather than treating process separation as a sandbox. | [D160](#source-d160), [D217](#source-d217) |

## F32

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | tooling | IntelliJ IDEA 2026.2 reformats Kotlin according to project style and applicable .editorconfig overrides, with configurable scope/exclusions. This supplies a named formatter, not one language-mandated canonical style or a guarantee that every excluded/generated file is normalized. | [D222](#source-d222) |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | tooling | IDEA's MCP lint_files exposes IDE inspections with timeout and incomplete-result indicators; these are provider checks beyond compilation, not exhaustive correctness proof. | [D223](#source-d223) |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | tooling | The current Kotlin/JVM tutorial supplies Gradle useJUnitPlatform with JUnit engine/launcher dependencies and test execution, including a failing-test example. Its Kotlin 2.4.20/JUnit 6/JDK 17 setup is target-specific; discovery and assertions still require suitable tests and dependencies. | [D229](#source-d229) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | third_party | Kotest 6.2 property testing generates values for repeated assertions and shrinks failures. Shrinking has configurable attempt bounds; custom arbitrary generators do not necessarily inherit useful inner shrinking. Common-test availability does not ensure all generators or properties are meaningful on every target. | [D102](#source-d102), [D227](#source-d227) |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | tooling | External Jazzer supports Kotlin/JVM coverage-guided fuzzing through JUnit. Ordinary execution replays seeds/regressions; JAZZER_FUZZ enables input mutation and corpus growth. Harness reachability, supported JDK/OS and sanitizer configuration delimit the tested behavior; a corpus is not a correctness specification. | [D225](#source-d225) |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | tooling | IDEA's MCP debugger supports JVM Kotlin pause, stepping and inspection; sessions can stop or become unavailable, and evaluation can execute application code. | [D223](#source-d223) |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | tooling | IntelliJ IDEA's profiler exposes CPU, allocation and thread-oriented observations and saved snapshots for supported JVM configurations. Measurements depend on profiler/host/workload settings. They are not a universal Kotlin target capability or fresh performance evidence from this documentary review. | [D224](#source-d224) |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | tooling | The official Kotlin LSP is Alpha: its documented scope includes JVM Gradle/Maven, with Android experimental and multiplatform support not equivalent. Completion, diagnostics, navigation and refactoring depend on this provider's project model; the README also identifies partially closed components. | [D221](#source-d221) |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | partial | IDEA MCP reports structured severity and source positions; compiler flags expose internal diagnostic names. Neither inspected contract promises permanent codes or edit-stable offsets. | [D223](#source-d223), [D116](#source-d116) |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | tooling | Kotlin Gradle incremental compilation reuses work for JVM/JS and tracks classpath changes using fine/member or coarse ABI snapshots. The first build is not incremental and changed inputs can invalidate caches. This documents a reuse strategy, not guaranteed minimal work or correctness for every plugin/target/cache state. | [D220](#source-d220) |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | tooling | The compiler options document -Xrepl for interactive Kotlin evaluation. This is a compiler/tooling mode with version-dependent restrictions, not a language guarantee that all target features work interactively or that evaluation avoids compilation. | [D116](#source-d116) |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | tooling | Kotlin/Native uses an LLVM backend to produce native binaries with its runtime included, rather than requiring a virtual machine installation. Supported target/toolchain and native dependencies remain deployment inputs; this is distinct from Kotlin/JVM and Kotlin/Wasm compilation. | [D230](#source-d230), [D127](#source-d127) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | platform_api | Kotlin/JVM bytecode can run on Java SE 21 HotSpot in its documented mixed mode, interpreting initially and compiling selected methods during execution. That VM policy is not required by the Kotlin language and does not describe Native or Wasm targets. | [D116](#source-d116), [D232](#source-d232) |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | tooling | Kotlin/JVM emits bytecode for a configured JVM target; execution requires a compatible JVM and Kotlin runtime dependencies. Including the Kotlin runtime in an archive does not eliminate the JVM. The bytecode boundary is JVM-specific, not a portable common Kotlin IR deployment promise. | [D116](#source-d116), [D232](#source-d232) |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | tooling | Kotlin/Wasm is documented as Beta with separate browser/JavaScript and WASI routes. Browser execution requires the named WasmGC and exception-handling support. Producing a Wasm module does not supply missing host imports, qualify all engines or erase target-specific library constraints. | [D233](#source-d233) |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | tooling | Kotlin/Native's target table distinguishes final-binary host support from klib production: Apple final targets require macOS, while Linux/Windows hosts have other restrictions. Cross-produced libraries/binaries are not proof of target execution or SDK/linker availability; consult the pinned target tier and host matrix. | [D127](#source-d127), [D230](#source-d230) |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | partial | Kotlin/Native includes its language runtime in native output, avoiding a separately installed Kotlin VM/runtime. That does not promise a fully static executable with no system libraries or native dependency requirements on every target; the documented shared-library route expressly requires host linkage/loading. | [D230](#source-d230), [D231](#source-d231) |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | tooling | Kotlin/Native's documented dynamic-library example exposes generated C headers and library entry points to a C host process. Host code must link/load the appropriate artifact and dispose exported stable pointers/strings as specified. This embeds compiled functionality, not an unrestricted in-process Kotlin compiler. | [D231](#source-d231) |
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | tooling | Kotlin/Native generates a C-facing header and exported function table for its documented shared-library route. The generated names/types and ownership helpers define that artifact's interface; it is not a blanket C ABI for arbitrary Kotlin objects or a stable ABI across every compiler change. | [D231](#source-d231) |
| [F33.gpu](../detail-features/f33.md#f33gpu) GPU execution | third_party | External Kool uses Kotlin KSL shader DSLs that translate to GLSL/WGSL for selected GPU backends. This is concrete shader construction with backend and JVM/platform requirements, not compilation of arbitrary Kotlin code on a GPU or an all-target standard-library facility. | [D234](#source-d234) |
| [F33.interpreter](../detail-features/f33.md#f33interpreter) Source or intermediate interpreter | platform_api | Kotlin/JVM bytecode can execute with HotSpot's documented -Xint mode, which disables native compilation and interprets bytecode. This satisfies an IR interpretation route, not direct interpretation of every Kotlin source dialect; the mode is a VM-specific option and still requires compiled JVM input. | [D232](#source-d232), [D116](#source-d116) |

## F34

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F34.semantic_edits](../detail-features/f34.md#f34semantic_edits) Checked semantic edits | partial | IDEA exposes semantic rename; PSI supplies structured mutation. PSI edits can still create invalid trees, so build/structure validation is separate rather than guaranteed pre-acceptance. | [D223](#source-d223), [D238](#source-d238) |
| [F34.transactional_edits](../detail-features/f34.md#f34transactional_edits) Transactional edits | unknown | Inspected MCP edits and IntelliJ commands: undo grouping does not establish expected-version atomic commit. Next inspect admission and stale/partial-write tests; FORGE cannot assume that stronger contract. | [D223](#source-d223), [D237](#source-d237) |
| [F34.stable_identity](../detail-features/f34.md#f34stable_identity) Stable semantic identity | partial | Kotlin Analysis API symbol pointers can restore a symbol across analysis sessions, unlike retaining session-bound KaSymbol objects or matching display names alone. Restoration can return null when a declaration disappears or becomes inaccessible. This is bounded identity restoration, not a universal durable ID across arbitrary semantic refactorings. | [D235](#source-d235) |
| [F34.bounded_context](../detail-features/f34.md#f34bounded_context) Bounded semantic context | tooling | IDEA MCP call analysis accepts depth/node/child limits and pagination; truncation markers and incomplete lint results expose bounded, not necessarily complete, context. | [D223](#source-d223) |
| [F34.authority_separation](../detail-features/f34.md#f34authority_separation) Agent authority separation | partial | IDEA exposes tool enablement and command confirmation; optional Brave mode bypasses confirmation. Host configuration remains trusted, not a non-bypassable language permission proof. | [D223](#source-d223) |
| [F34.replayable_evidence](../detail-features/f34.md#f34replayable_evidence) Replayable change evidence | partial | The documented Kotlin/JVM Gradle/JUnit workflow can rerun tests against preserved source, dependencies and toolchain configuration. That is a concrete bounded validation route; it does not automatically attach replayable, authenticated evidence to each agent proposal or guarantee external effects are repeatable. | [D229](#source-d229), [D216](#source-d216) |
| [F34.freshness_checks](../detail-features/f34.md#f34freshness_checks) Stale evidence rejection | partial | Analysis API lifetime tokens invalidate analysis objects when underlying project/source information changes; invalid access throws, and callers can test validity. This rejects stale analysis-object use, not necessarily a stale edit proposal across all files or a publish operation based on outdated evidence. | [D236](#source-d236), [D235](#source-d235) |
| [F34.provider_independence](../detail-features/f34.md#f34provider_independence) Provider independent agent interfaces | tooling | IDEA's MCP server offers multiple client transports and clients; model behavior and enabled host permissions remain independent experimental variables. | [D223](#source-d223) |
| [F34.ai_task_evaluation](../detail-features/f34.md#f34ai_task_evaluation) Executed AI task evaluations | unknown | Kotlin ML Pack reports controlled generated-code correctness with compilation/runtime/timeout outcomes; inspected methods do not establish measured agent-task cost alongside correctness. IDE tool documentation supplies no such study. Next run an authorized M1E comparison with matched inputs and recorded generation/tool/time costs; timeout limits alone are not cost measurements. | [D240](#source-d240) |
| [F34.recovery](../detail-features/f34.md#f34recovery) Recoverable agent tool state | unknown | Inspected IDEA cache invalidation/restart instructions and Kotlin incremental-cache behavior. Manual rebuilding does not establish recovery tested against a bounded interrupted/corrupted-derived-state model. Next inspect a named provider fault-injection test with a fresh-build oracle and recovery budget; this gap is not a claim that the ecosystem lacks recovery mechanisms. | [D239](#source-d239), [D220](#source-d220) |

## Source D1

[Kotlin conditions and loops](https://kotlinlang.org/docs/control-flow.html)

Inspected: Pre/post loops, for iterator protocol, ranges and condition forms.

Limits: Selected documentary review; no execution or benchmark.

## Source D2

[Kotlin collections overview](https://kotlinlang.org/docs/collections-overview.html)

Inspected: Read-only versus mutable interfaces, ArrayList default and LinkedHashMap/HashSet choices.

Limits: Selected documentary review; no execution or benchmark.

## Source D3

[Kotlin arrays](https://kotlinlang.org/docs/arrays.html)

Inspected: Fixed extent, mutability, primitive arrays and nested arrays.

Limits: Selected documentary review; no execution or benchmark.

## Source D4

[Kotlin lexical binding specification](https://kotlinlang.org/spec/scopes-and-identifiers.html)

Inspected: Scopes, binding order, linked-scope shadowing, declaration forward references and initialization cycles.

Limits: Kotlin formal specification 1.9-rfc+0.1 snapshot inspected 2026-10-03; later rolling handbook/API features are scoped separately.

## Source D5

[Kotlin statement and iteration specification](https://kotlinlang.org/spec/statements.html)

Inspected: Assignments are statements; while/do-while/for grammar and timing; iterator/hasNext/next desugaring; sequential blocks and synthetic Unit.

Limits: Kotlin formal specification 1.9-rfc+0.1 snapshot inspected 2026-10-03; later rolling handbook/API features are scoped separately.

## Source D6

[Kotlin expression evaluation specification](https://kotlinlang.org/spec/expressions.html)

Inspected: Conditional/when expressions; lazy Boolean and Elvis operations; function-call receiver/argument/default ordering and containment exception; jump grammar and return boundaries.

Limits: Kotlin formal specification 1.9-rfc+0.1 snapshot inspected 2026-10-03; later rolling handbook/API features are scoped separately.

## Source D7

[Kotlin declaration and tail-recursion specification](https://kotlinlang.org/spec/declarations.html)

Inspected: Local function capture; tailrec eligibility, platform-dependent optimization and warning; illustrative lowering; read-only/mutable property declarations.

Limits: Kotlin formal specification 1.9-rfc+0.1 snapshot inspected 2026-10-03; later rolling handbook/API features are scoped separately. Illustrative factorial lowering is not an execution oracle; see packet's simultaneous-update caveat.

## Source D8

[Kotlin control/data-flow analysis](https://kotlinlang.org/spec/control--and-data-flow-analysis.html)

Inspected: Variable initialization analysis including branch/loop joins; function-contract effects and compiler analysis boundaries.

Limits: Kotlin formal specification 1.9-rfc+0.1 snapshot inspected 2026-10-03; later rolling handbook/API features are scoped separately. Describes analyses, not a user-facing loop invariant/variant proof checker.

## Source D9

[Kotlin properties and const distinction](https://kotlinlang.org/docs/properties.html)

Inspected: var/val accessors; compile-time const placement/type/getter limits; lateinit restrictions, failed-read exception and isInitialized scope.

Limits: Rolling handbook dated 2026-05-18; no deep-immutability or all-initialization-safety guarantee.

## Source D10

[Kotlin direct, local and tail-recursive functions](https://kotlinlang.org/docs/functions.html)

Inspected: Declaration/call; parameter aliasing; recursive expression-body result annotations; local dfs; tailrec lowering and excluded forms; while(true) example.

Limits: Rolling handbook dated 2026-09-24; reconcile loop-lowering promise with formal specification's platform qualification, not an all-backend execution claim.

## Source D11

[Kotlin jump and label handbook](https://kotlinlang.org/docs/returns.html)

Inspected: Return/break/continue; nested loop labels; lambda/local/nonlocal return targets and inline-boundary restrictions.

Limits: Rolling 2026-10-03 snapshot; newer inline nonlocal break/continue documentation is not silently backported to formal 1.9.

## Source D12

[Kotlin numeric ranges and progressions](https://kotlinlang.org/docs/ranges.html)

Inspected: .. versus ..< endpoints; downTo/step; adjusted progression last; Iterable implementation.

Limits: Rolling 2026-10-03 snapshot; language for syntax consumes kotlin.ranges library progressions, not a C-style for header.

## Source D13

[kotlinx.coroutines JVM dynamic context adapter](https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines/as-context-element.html)

Inspected: API 1.11.0 JVM ThreadLocal.asContextElement; withContext value installation/restoration; non-tracking of mutations and undefined unbound reads.

Limits: Separately supplied first-party kotlinx.coroutines plus JVM ThreadLocal, not common-language identifier resolution or Kotlin standard library.

## Source D14

[Kotlin function-contract API](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.contracts/)

Inspected: API 2.4 package effects: callsInPlace, conditional returns, HoldsIn since 2.2, experimental markers.

Limits: Function/lambda-effect declarations, not established loop preservation/progress verification.

## Source D15

[Kotlin data classes](https://kotlinlang.org/docs/data-classes.html)

Inspected: Generated components, primary-constructor properties and shallow copy; Pair and Triple.

Limits: Rolling handbook inspected 2026-10-03; body properties and referenced objects do not acquire deep-copy semantics.

## Source D16

[Kotlin destructuring declarations](https://kotlinlang.org/docs/destructuring-declarations.html)

Inspected: Positional componentN expansion, underscore omission and lambda parameters; experimental name-based section distinguished.

Limits: Stable positional destructuring only; experimental name-based behavior is not adopted here.

## Source D17

[Kotlin sealed classes](https://kotlinlang.org/docs/sealed-classes.html)

Inspected: Direct subclass package/module limits, sealed alternatives and when; multiplatform expect/actual exhaustiveness limits.

Limits: Rolling handbook; closed direct subclasses do not imply all descendant classes are sealed.

## Source D18

[Kotlin enumeration classes](https://kotlinlang.org/docs/enum-classes.html)

Inspected: Enum constants, constructor properties, anonymous bodies and entries.

Limits: Rolling handbook; enum singleton cases differ from independently typed sealed-case payloads.

## Source D19

[Kotlin 2.2 stable when guards](https://kotlinlang.org/docs/whatsnew22.html)

Inspected: Language feature summary and guard conditions stable in 2.2.

Limits: Release-scoped feature milestone, cross-checked against current control-flow syntax.

## Source D20

[Kotlin array type specification](https://kotlinlang.org/spec/type-system.html)

Inspected: Array types and specialized primitive array types.

Limits: Formal specification 1.9-rfc+0.1; current backend access behavior comes from separate API documentation.

## Source D21

[Kotlin list operations](https://kotlinlang.org/docs/list-operations.html)

Inspected: Indexed bounds, subList, linear search, binarySearch duplicate/not-found and ordering contracts; mutation and sorting.

Limits: Rolling handbook; arbitrary List implementations do not inherit constant-time indexing.

## Source D22

[Kotlin element retrieval](https://kotlinlang.org/docs/collection-elements.html)

Inspected: First/predicate retrieval, firstOrNull and equality membership.

Limits: Rolling handbook; callback effects and collection-specific traversal costs remain separate.

## Source D23

[Kotlin collection ordering](https://kotlinlang.org/docs/collection-ordering.html)

Inspected: Comparable/Comparator ordering; compareBy, sortedBy and sortedWith; copied sorted results versus reversed views.

Limits: Rolling handbook; key evaluation frequency requires implementation inspection.

## Source D24

[Kotlin filtering and partition](https://kotlinlang.org/docs/collection-filtering.html)

Inspected: Non-mutating filtering and partition pair with matching/nonmatching groups.

Limits: Rolling handbook; external callback side effects are not transactional.

## Source D25

[Kotlin immutable collections 0.4.0](https://raw.githubusercontent.com/Kotlin/kotlinx.collections.immutable/v0.4.0/README.md)

Inspected: PersistentList, immutable versus persistent interfaces, storage sharing, builders, imports, experimental and platform requirements.

Limits: Separate JetBrains first-party package, experimental; Kotlin stdlib >=2.1.20. Structural persistence is not deep element immutability.

## Source D26

[Java 21 LinkedList](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/LinkedList.html)

Inspected: Doubly-linked List/Deque representation, bidirectional/indexed traversal and best-effort fail-fast iterator contract.

Limits: Kotlin/JVM platform API only; not portable Kotlin or a concurrent correctness guarantee.

## Source D27

[Java 21 PriorityQueue](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/PriorityQueue.html)

Inspected: Heap ordering, arbitrary equal-priority tie selection, unordered traversal, operation complexity and empty retrieval.

Limits: Kotlin/JVM platform API; growth policy unspecified and unbounded does not mean unlimited memory.

## Source D28

[Kotlin 2.4 sortWith API](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.collections/sort-with.html)

Inspected: Array and MutableList stable sorting; comparator and range overloads, invalid range exceptions.

Limits: API pages label Kotlin 2.4; documentary API snapshot, not an installed-release or zero-allocation qualification.

## Source D29

[Kotlin 2.4 distinct API](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.collections/distinct.html)

Inspected: Global equality-based uniqueness, first equal occurrence and preserved encounter order.

Limits: API 2.4 snapshot; new result, not adjacent-run in-place compaction.

## Source D30

[Kotlin 2.4 ArrayList API](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.collections/-array-list/)

Inspected: Resizable array, contiguous storage, amortized append and index shifts; JS exceptions and JVM typealias.

Limits: API 2.4 snapshot; backend capacity/growth guarantees differ and no fixed growth factor is claimed.

## Source D31

[Kotlin 2.4 ArrayDeque API](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.collections/-array-deque/)

Inspected: End operations; removeFirst/Last versus OrNull empty behavior and since-1.4 markers.

Limits: API 2.4 snapshot; allocation-failure or iterator stability not independently qualified.

## Source D32

[Kotlin collection implementation snapshot](https://raw.githubusercontent.com/JetBrains/kotlin/master/libraries/stdlib/common/src/generated/_Collections.kt)

Inspected: First retrieval; sorted/sortedBy/sortedWith construction; partition implementation; min/minOrNull family.

Limits: Rolling master inspected 2026-10-03 after tagged source routes failed; not silently treated as Kotlin 2.4 release implementation.

## Source D33

[Kotlin comparator construction implementation](https://raw.githubusercontent.com/JetBrains/kotlin/master/libraries/stdlib/src/kotlin/comparisons/Comparisons.kt)

Inspected: compareValuesBy and compareBy selector invocation on compared arguments; multi-key short circuit.

Limits: Rolling master; selectors run during comparisons, not a once-per-element key cache.

## Source D34

[Java 21 Arrays sorting](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/Arrays.html)

Inspected: Primitive dual-pivot sort notes; float/double total order; stable parallel object-sort workspace notes.

Limits: Kotlin/JVM platform comparison only; primitive algorithm notes do not establish a portable unstable object-sort API or universal memory bound.

## Source D35

[Java 21 Comparator contract](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/Comparator.html)

Inspected: compare sign antisymmetry, transitivity and zero-equivalence obligations; equals consistency recommendation.

Limits: JVM comparator contract; no cross-backend invalid-comparator detection or rollback guarantee inferred.

## Source D36

[Kotlin documented linked-node construction](https://kotlinlang.org/docs/lincheck-how-to-test-data-structures.html)

Inspected: TreiberStack Node(item,next), deliberately faulty pop and corrected retry loop.

Limits: Documentation-only construction witness; example bug is counterevidence, not successful concurrency qualification or a supplied List library.

## Source D37

[Kotlin 2.4 Array.get bounds](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin/-array/get.html)

Inspected: Common/JVM/Native/JS/Wasm out-of-bounds contracts and Wasm range-check compiler flag.

Limits: API 2.4 snapshot: JS unspecified, Wasm default trap versus flag-enabled exception. No universal unchecked-safe access contract.

## Source D38

[Kotlin 2.4 Array initializer](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin/-array/-array.html)

Inspected: Sequential per-index init invocation, fixed extent and negative-size RuntimeException.

Limits: API 2.4 snapshot; allocation failure and arbitrary initializer side effects are not rolled back or independently characterized.

## Source D39

[Java 21 ArrayList views and iteration](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/ArrayList.html)

Inspected: Best-effort fail-fast class contract; get bounds; subList backing and invalidation after external structural modification.

Limits: Kotlin/JVM only; fail-fast is not a thread-safety or guaranteed stale-state detector.

## Source D40

[Kotlin 2.4 HashMap implementation contracts](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.collections/-hash-map/)

Inspected: Hash table, equality/hash consistency, mutable-key hazard, collisions, unspecified order, capacity hints and backend variants.

Limits: API 2.4 snapshot; no worst-case constant-time or synchronized concurrent-mutation guarantee.

## Source D41

[Kotlin strings and templates](https://kotlinlang.org/docs/strings.html)

Inspected: Immutability, templates/null rendering, char indexing, substring, lexicographic comparison, formatting JVM boundary.

Limits: Rolling primary-source snapshot inspected 2026-10-03; not a released or installed toolchain qualification.

## Source D42

[Kotlin UTF-16 characters](https://kotlinlang.org/docs/characters.html)

Inspected: Char code units; surrogate pairs; UTF-16 indexing and length.

Limits: Rolling primary-source snapshot inspected 2026-10-03; not a released or installed toolchain qualification. No scalar-only invariant for arbitrary strings.

## Source D43

[Kotlin UTF-8 decoding](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.text/decode-to-string.html)

Inspected: Replacement U+FFFD versus throwOnInvalidSequence; subrange and exceptions.

Limits: API pages labeled Kotlin 2.4 inspected 2026-10-03; since markers distinguished from an installed/released toolchain.

## Source D44

[Kotlin UTF-8 encoding](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.text/encode-to-byte-array.html)

Inspected: UTF-8 replacement versus CharacterCodingException; substring boundaries and invalid ranges.

Limits: API pages labeled Kotlin 2.4 inspected 2026-10-03; since markers distinguished from an installed/released toolchain. Replacement byte sequence is not further specified here.

## Source D45

[Java 21 String code points](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/String.html)

Inspected: UTF-16 index model; codePoints combines pairs but passes unpaired surrogates; formatting locale.

Limits: Java SE/JDK 21 host contract for Kotlin/JVM only; not Kotlin common, JS, Native or Wasm support.

## Source D46

[Java 21 grapheme boundaries](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/text/BreakIterator.html)

Inspected: Default character-boundary implementation uses extended grapheme clusters; locale factory and DONE traversal.

Limits: Java SE/JDK 21 host contract for Kotlin/JVM only; not Kotlin common, JS, Native or Wasm support. Exact data revision for a selected provider not independently established.

## Source D47

[Java 21 Unicode baseline](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Character.html)

Inspected: Unicode conformance 15.0 and char versus code-point representations.

Limits: Java SE/JDK 21 host contract for Kotlin/JVM only; not Kotlin common, JS, Native or Wasm support. Character's data version is not proof that custom BreakIterator/Collator providers share it.

## Source D48

[Java 21 normalization](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/text/Normalizer.html)

Inspected: normalize/isNormalized with NFC/NFD/NFKC/NFKD and null failure.

Limits: Java SE/JDK 21 host contract for Kotlin/JVM only; not Kotlin common, JS, Native or Wasm support.

## Source D49

[Java 21 structured formatting](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/Formatter.html)

Inspected: Locale/type-sensitive format grammar, width/precision and incompatibility errors; thread-safety boundary.

Limits: Java SE/JDK 21 host contract for Kotlin/JVM only; not Kotlin common, JS, Native or Wasm support.

## Source D50

[Kotlin Regex backend boundaries](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.text/-regex/)

Inspected: Common API; JVM Pattern; JS RegExp u flag; Native/Wasm divergence warning.

Limits: API pages labeled Kotlin 2.4 inspected 2026-10-03; since markers distinguished from an installed/released toolchain. No common linear-time or uniform-pattern-dialect guarantee established.

## Source D51

[Java 21 binary buffers](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/nio/ByteBuffer.html)

Inspected: Byte order, initial big endian, typed get/put offsets and underflow/overflow/bounds failures; direct-buffer costs.

Limits: Java SE/JDK 21 host contract for Kotlin/JVM only; not Kotlin common, JS, Native or Wasm support.

## Source D52

[Kotlin substring bounds](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.text/substring.html)

Inspected: Half-open start/end indices; common and actual exceptions for invalid ranges.

Limits: API pages labeled Kotlin 2.4 inspected 2026-10-03; since markers distinguished from an installed/released toolchain.

## Source D53

[Kotlin literal index search](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.text/index-of.html)

Inspected: String and Char first-match index; startIndex; default case sensitivity and -1 miss.

Limits: API pages labeled Kotlin 2.4 inspected 2026-10-03; since markers distinguished from an installed/released toolchain.

## Source D54

[Kotlin splitting](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.text/split.html)

Inspected: String delimiters, first delimiter precedence, trailing/interior empty fields, empty input/delimiter, limit.

Limits: API pages labeled Kotlin 2.4 inspected 2026-10-03; since markers distinguished from an installed/released toolchain.

## Source D55

[Kotlin string joining](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.collections/join-to-string.html)

Inspected: New string; separators/prefix/postfix; transform and truncation limit; empty result.

Limits: API pages labeled Kotlin 2.4 inspected 2026-10-03; since markers distinguished from an installed/released toolchain. No total allocation budget or callback purity inferred.

## Source D56

[Kotlin integer parsing](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.text/to-int-or-null.html)

Inspected: Decimal sign/digits/range/malformed null; radix overload and invalid-radix exception.

Limits: API pages labeled Kotlin 2.4 inspected 2026-10-03; since markers distinguished from an installed/released toolchain.

## Source D57

[Java 21 locale collation](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/text/Collator.html)

Inspected: Named-locale factory, strength/decomposition, same-collator keys and reference-provider contention.

Limits: Java SE/JDK 21 host contract for Kotlin/JVM only; not Kotlin common, JS, Native or Wasm support. Locale-data version and deployment provider remain unpinned.

## Source D58

[Java 21 charset decoding](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/nio/charset/CharsetDecoder.html)

Inspected: Named charset decoder; malformed/unmappable REPORT/REPLACE/IGNORE; incremental underflow/overflow and mutable state.

Limits: Java SE/JDK 21 host contract for Kotlin/JVM only; not Kotlin common, JS, Native or Wasm support.

## Source D59

[Kotlin Base64](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.io.encoding/-base64/)

Inspected: Since 2.2; Default/URL/MIME alphabets, validation exception and predefined padding; result allocation.

Limits: API pages labeled Kotlin 2.4 inspected 2026-10-03; since markers distinguished from an installed/released toolchain.

## Source D60

[Kotlin Base64 padding policy](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.io.encoding/-base64/-padding-option/)

Inspected: PRESENT/ABSENT and OPTIONAL encoding/decoding policies; partial-padding rejection.

Limits: API pages labeled Kotlin 2.4 inspected 2026-10-03; since markers distinguished from an installed/released toolchain.

## Source D61

[Kotlin unsigned integers](https://kotlinlang.org/docs/unsigned-integer-types.html)

Inspected: UByte/UShort/UInt/ULong widths, inline signed storage, stable types versus beta arrays.

Limits: Rolling primary-source snapshot inspected 2026-10-03; not a released or installed toolchain qualification.

## Source D62

[Java 21 exact and elementary math](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Math.html)

Inspected: addExact/subtractExact contracts; clamp conversion, not saturating arithmetic; sin/log/sqrt exceptional values and ulp limits.

Limits: Java SE/JDK 21 host contract for Kotlin/JVM only; not Kotlin common, JS, Native or Wasm support.

## Source D63

[Java 21 arbitrary-precision integers](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/math/BigInteger.html)

Inspected: Arbitrary-precision/two's-complement abstraction; arithmetic/shift semantics; supported-range and failure limits.

Limits: Java SE/JDK 21 host contract for Kotlin/JVM only; not Kotlin common, JS, Native or Wasm support. Arbitrary precision does not mean no implementation size limit.

## Source D64

[Java 21 decimal arithmetic](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/math/BigDecimal.html)

Inspected: BigInteger coefficient/32-bit scale; MathContext precision/rounding, nonterminating exact division and exceptional-value exclusions.

Limits: Java SE/JDK 21 host contract for Kotlin/JVM only; not Kotlin common, JS, Native or Wasm support.

## Source D65

[Apache Commons Numbers BigFraction 1.3 API](https://commons.apache.org/proper/commons-numbers/commons-numbers-fraction/apidocs/org/apache/commons/numbers/fraction/BigFraction.html)

Inspected: BigInteger numerator/denominator; reduced exact construction and zero-denominator failure; exact versus approximate double conversions.

Limits: API labeled 1.3; separate Apache third-party JVM dependency. BigInteger limits and resource growth still apply.

## Source D66

[Apache Commons Numbers complex implementation](https://raw.githubusercontent.com/apache/commons-numbers/master/commons-numbers-complex/src/main/java/org/apache/commons/numbers/complex/Complex.java)

Inspected: Cartesian/polar double components; polar-domain NaN; conjugate and add arithmetic implementation.

Limits: Rolling master source after hosted class documentation failed; separate Apache third-party Kotlin/JVM dependency, not silently pinned to Fraction API 1.3.

## Source D67

[JDK 21 incubating vectors](https://docs.oracle.com/en/java/javase/21/docs/api/jdk.incubator.vector/jdk/incubator/vector/package-summary.html)

Inspected: Lane types/masks/species, tail bounds and default scalar fallback; hardware/runtime conditions.

Limits: Java SE/JDK 21 host contract for Kotlin/JVM only; not Kotlin common, JS, Native or Wasm support. Incubating optional module, not a stable common Kotlin SIMD or speed guarantee.

## Source D68

[Kotlin Int shift counts](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin/-int/shl.html)

Inspected: Low-five-bit count mask, distance 0..31.

Limits: API pages labeled Kotlin 2.4 inspected 2026-10-03; since markers distinguished from an installed/released toolchain.

## Source D69

[Kotlin Long signed right shift](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin/-long/shr.html)

Inspected: Sign fill and low-six-bit count mask, distance 0..63.

Limits: API pages labeled Kotlin 2.4 inspected 2026-10-03; since markers distinguished from an installed/released toolchain.

## Source D70

[Kotlin square-root domains](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.math/sqrt.html)

Inspected: Common Float/Double square root, NaN, negative inputs and signed zero.

Limits: API pages labeled Kotlin 2.4 inspected 2026-10-03; since markers distinguished from an installed/released toolchain. Other math/accuracy evidence comes from the selected JVM Math contract.

## Source D71

[Java 21 floating text conversion](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Double.html)

Inspected: toString finite-round-trip decimal selection; valueOf/parseDouble grammar, whitespace, errors, rounding, over/underflow.

Limits: Java SE/JDK 21 host contract for Kotlin/JVM only; not Kotlin common, JS, Native or Wasm support. Canonical NaN spelling does not preserve NaN payloads; formatting locale is separate.

## Source D72

[Kotlin mean API](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.collections/average.html)

Inspected: Numeric array/Iterable average signatures; paired with D32 master accumulation implementation.

Limits: API pages labeled Kotlin 2.4 inspected 2026-10-03; since markers distinguished from an installed/released toolchain. Empty-input and accumulation evidence is explicitly rolling master, not an independent release source match.

## Source D73

[Kotlin higher-order functions and lambdas](https://kotlinlang.org/docs/lambdas.html)

Inspected: Rolling handbook: first-class/function/receiver/suspend types, anonymous forms, lexical mutable capture and invoke.

Limits: No backend-wide allocation, synchronization or affine-invocation guarantee.

## Source D74

[Kotlin sequences](https://kotlinlang.org/docs/sequences.html)

Inspected: Rolling handbook: lazy versus eager chains, per-element callback order, yield/yieldAll suspension, finite/infinite generation, stateful operations and one-shot implementations.

Limits: Avoided intermediate result collections does not prove wrapper-free machine code.

## Source D75

[Kotlin inline functions](https://kotlinlang.org/docs/inline-functions.html)

Inspected: Rolling handbook: function objects/captured environments, inline/noinline storage rules, crossinline and non-local return restrictions.

Limits: Inlining can increase code size; escape behavior is not a once-callable type.

## Source D76

[Kotlin coroutine specification](https://kotlinlang.org/spec/asynchronous-programming-with-coroutines.html)

Inspected: Specification 1.9-rfc+0.1: suspension points, platform-dependent implementation, Continuation context/resumeWith and CPS basis.

Limits: Core continuation machinery is distinct from kotlinx Job cancellation and multi-shot control operators.

## Source D77

[Kotlin suspendCoroutine](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.coroutines/suspend-coroutine.html)

Inspected: Core API labeled 2.4, since 1.3: current continuation, synchronous or later cross-thread resume, duplicate-resume IllegalStateException.

Limits: Safe continuation helper contract, not arbitrary Continuation implementations or automatic cancellation.

## Source D78

[Kotlin Iterator.next](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.collections/-iterator/next.html)

Inspected: Core API labeled 2.4: common/platform next contracts, NoSuchElementException at exhaustion; common since 1.0.

Limits: No cleanup/close promise; receiver collection and iterator implementation still determine invalidation.

## Source D79

[Kotlin sequence builder](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.sequences/sequence.html)

Inspected: Core API labeled 2.4, since 1.3: suspend SequenceScope builder, lazy yielding; explicit early-stop example leaves finally unexecuted.

Limits: Producer remainder need not run; not an automatic resource-safety abstraction.

## Source D80

[kotlinx.coroutines ChannelIterator](https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines.channels/-channel-iterator/)

Inspected: Separate first-party kotlinx.coroutines API 1.11.0: suspend hasNext, required before next; non-thread-safe iterator and ordinary channel for-loop.

Limits: Library asynchronous traversal, not core Iterator.next becoming suspend.

## Source D81

[kotlinx.coroutines consumeEach](https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines.channels/consume-each.html)

Inspected: Separate first-party API 1.11.0: terminal ReceiveChannel consumption, cancellation after processing/early return, exception rethrow and regular-for alternative.

Limits: Exclusive-consumer lifetime contract; buffered values can be lost; obsolete BroadcastChannel overload excluded.

## Source D82

[Kotlin buildList](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.collections/build-list.html)

Inspected: Core API labeled 2.4, since 1.6: builder creates read-only List, receiver valid only within action; capacity hint/negative check.

Limits: Library construction with ordinary statements, not dedicated comprehension syntax or deep immutability.

## Source D83

[Kotlin rolling sequence algorithms](https://raw.githubusercontent.com/JetBrains/kotlin/master/libraries/stdlib/common/src/generated/_Sequences.kt)

Inspected: Rolling master: map returns TransformingSequence and is intermediate/stateless; mapTo terminal sequential traversal.

Limits: Implementation witness is not a pinned Kotlin 2.4 backend artifact; no wrapper-elimination guarantee.

## Source D84

[Kotlin callsInPlace](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.contracts/-contract-builder/calls-in-place.html)

Inspected: Core API labeled 2.4, since 1.3: invocation confined to owning call, optional InvocationKind count.

Limits: Call-site effect contract does not consume the callable value across distinct owner calls.

## Source D85

[Kotlin InvocationKind](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.contracts/-invocation-kind/)

Inspected: Core API labeled 2.4, experimental contracts since 1.3: AT_MOST_ONCE, AT_LEAST_ONCE, EXACTLY_ONCE, UNKNOWN.

Limits: In-place parameter invocation bounds, not a generally affine callable type.

## Source D86

[Kotlin shared mutable state](https://kotlinlang.org/docs/shared-mutable-state-and-concurrency.html)

Inspected: Rolling coroutine guide: unsynchronized shared increments, volatile compound-action limit, explicit atomic/thread-confinement/Mutex alternatives.

Limits: Examples/providers are platform-scoped; no measurements or race tests executed here.

## Source D87

[Kotlin interfaces and implementation conflicts](https://kotlinlang.org/docs/interfaces.html)

Inspected: Interface requirements/default bodies, no backing fields; inherited conflicts and explicit super selection; JVM default generation modes.

Limits: Rolling handbook dated 2025-06-23; -jvm-default backend modes are not a source-level behavioral law or universal binary guarantee.

## Source D88

[Kotlin extensions and receiver dispatch](https://kotlinlang.org/docs/extensions.html)

Inspected: Extensions do not modify classes; static extension-receiver choice, member priority; virtual dispatch receiver and visibility restrictions.

Limits: Rolling handbook snapshot inspected 2026-10-03; member-extension two-receiver example is not multiple runtime dispatch.

## Source D89

[Kotlin interface delegation](https://kotlinlang.org/docs/delegation.html)

Inspected: Base by b stores delegate and generates forwarding; overrides are not called from delegate internals.

Limits: Rolling handbook dated 2026-09-10; no merged object state or general inheritance linearization.

## Source D90

[Kotlin inline value classes](https://kotlinlang.org/docs/inline-classes.html)

Inspected: Single underlying property; identity prohibition, wrappers/unboxed representation, class-hierarchy restrictions and interface boxing.

Limits: Rolling handbook snapshot; JVM requires @JvmInline. Value wrapper does not recursively copy referents.

## Source D91

[Kotlin type checks, casts and dynamic calls](https://kotlinlang.org/docs/typecasts.html)

Inspected: is/!is, as/as? failure; smart-cast stability; Animal/Dog checked-base call with runtime method selection.

Limits: Rolling handbook dated 2026-07-09; erased generic checks remain separately scoped in S3.

## Source D92

[Kotlin visibility](https://kotlinlang.org/docs/visibility-modifiers.html)

Inspected: Top-level/private/internal scope, class members, accessor visibility and private constructor syntax.

Limits: Rolling handbook dated 2025-11-13; module boundaries include build/source-set qualifications and do not imply sandboxing.

## Source D93

[Kotlin equality and identity](https://kotlinlang.org/docs/equality.html)

Inspected: == expansion/equals versus ===; data/value classes, primitives and Kotlin/JS qualification.

Limits: Rolling handbook dated 2026-08-12; not raw-address portability or equality-law enforcement.

## Source D94

[Kotlin operator and index conventions](https://kotlinlang.org/docs/operator-overloading.html)

Inspected: Fixed operator spellings/precedence, member/extension applicability, ambiguous operator error, arithmetic and indexed get/set translations.

Limits: Rolling handbook snapshot; names/conventions do not guarantee semantic laws or bounds behavior.

## Source D95

[Kotlin context parameters](https://kotlinlang.org/docs/context-parameters.html)

Inspected: Interface-typed contextual dependency example; type-based resolution, ambiguity at same scope; constructor/property limits and explicit arguments opt-in.

Limits: Rolling handbook dated 2026-07-29; explicit context arguments specifically Experimental with -Xexplicit-context-arguments. Not merged into formal specification 1.9 or a global instance system.

## Source D96

[Kotlin overload resolution specification](https://kotlinlang.org/spec/overload-resolution.html)

Inspected: Candidate-set priority, applicability constraints, most-specific choice and ambiguity; defaults, varargs and lambda-return refinement.

Limits: Formal specification 1.9-rfc+0.1; allows implementation extensions, not a qualification of every newer compiler.

## Source D97

[JDK21 URLClassLoader](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/URLClassLoader.html)

Inspected: URL search path/findClass; close preserves loaded classes, best-effort file closure, concurrent close/load limitation.

Limits: Java SE21 platform API for Kotlin/JVM only. No checked plugin negotiation, Native/JS loader or unloading proof.

## Source D98

[JDK21 class redefinition](https://docs.oracle.com/en/java/javase/21/docs/api/java.instrument/java/lang/instrument/Instrumentation.html)

Inspected: Optional agent/JVM capability; redefineClasses existing frames, new invokes, static variables, existing instances, unsupported changes and all-or-none failure.

Limits: Java SE21 platform instrumentation, not arbitrary schema migration or Kotlin multiplatform hot reload. Supported changes refer onward to JVM TI; not independently expanded here.

## Source D99

[Kotlin library compatibility guidelines](https://kotlinlang.org/docs/api-guidelines-backward-compatibility.html)

Inspected: Binary/source/behavioral distinction; validator and Kotlin Gradle 2.2.0 support; adding defaults/changing return types/data classes can break binary linkage.

Limits: Rolling guide; ABI checks and recommended APIs are not a versioned host-plugin contract or cross-backend ABI guarantee.

## Source D100

[Kotlin object factories and hidden implementations](https://kotlinlang.org/docs/object-declarations.html)

Inspected: Companion instances/factory interface; anonymous object supertype and externally visible return type restrictions.

Limits: Rolling handbook dated 2025-02-23; anonymous-object hiding is an interface construction, not opaque typealias syntax.

## Source D101

[Kotlin Any.equals laws](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin/-any/equals.html)

Inspected: API labeled 2.4, since 1.0; reflexivity/symmetry/transitivity/consistency/null requirements.

Limits: Documented override obligations, not compile-time proof of arbitrary equals bodies.

## Source D102

[Kotest property test scope](https://kotest.io/docs/proptest/property-based-testing.html)

Inspected: Version 6.2 page: independent property-testing subproject, finite generated inputs, invariant/law use and target claim.

Limits: Third-party documentation, not dependency adoption or installed target qualification.

## Source D103

[Kotest property test functions](https://kotest.io/docs/proptest/property-test-functions.html)

Inspected: Version 6.2 forAll Boolean predicates, checkAll assertions, configurable finite iteration count and generator selection.

Limits: Test outcomes require execution elsewhere; finite generated coverage is not universal proof.

## Source D104

[Kotlin local and builder inference](https://kotlinlang.org/spec/type-inference.html)

Inspected: Local statement-order constraint inference, optimal solutions, expression-body return inference, builder inference.

Limits: Kotlin/Core specification 1.9-rfc+0.1, cross-checked with current guide where noted; not all Kotlin 2.x targets/features.

## Source D105

[Kotlin/JS dynamic checking boundary](https://kotlinlang.org/docs/dynamic-type.html)

Inspected: Dynamic disables type/null checking, lowers operations to JavaScript, and is not supported on JVM.

Limits: Official 2024-09-25 page, scoped to documented JavaScript mechanism rather than all backends.

## Source D106

[Kotlin alias expansion and nested alias restrictions](https://kotlinlang.org/docs/type-aliases.html)

Inspected: Generic FileTable/Predicate aliases, unchanged identity, nested aliases cannot capture outer parameters, no expect/actual nested aliases.

Limits: Kotlin rolling official documentation inspected 2026-10-03; target/language versions must be pinned before execution.

## Source D107

[Author's Arrow 0.10 indexed-data and HKT construction](https://gist.github.com/PhBastiani/a68dadf73da3050f9e4e46fbe981f6da)

Inspected: Philippe Bastiani's ConsoleF indexed subclasses, Kind/witness encoding, explicit casts in interpreter and continuation alternative.

Limits: 2020 author's concrete construction explicitly using deprecated Arrow 0.10; not current Arrow availability or cast-free native GADTs.

## Source D108

[Author's polymorphic FunctionK interpreter construction](https://gist.github.com/PhBastiani/26d8734ff33001cb0304df337ea936a1)

Inspected: FunctionK<S,M> with generic invoke<A>, foldMap receiving the object and concrete KVStore interpreter with casts.

Limits: Historical Arrow 0.10 construction; rank-polymorphic method object, not universal polymorphic lambda support.

## Source D109

[Arrow Analysis compiler-plugin setup](https://arrow-kt.io/ecosystem/analysis/quickstart/)

Inspected: Plugin 2.0.2 example with Kotlin 1.8.10, separate compiler configuration and stdlib law dependency.

Limits: External historical configuration; current Kotlin 2.x compatibility not established or installed.

## Source D110

[Arrow Analysis type predicates](https://arrow-kt.io/ecosystem/analysis/types/)

Inspected: Constructor require-based positive-value invariant and checked construction/use rules.

Limits: External plugin documentation, not built-in Kotlin dependent types or proof terms.

## Source D111

[Arrow Analysis external-law trust boundary](https://arrow-kt.io/ecosystem/analysis/laws/)

Inspected: Separate @Law pre/post models attach assumptions to uninstrumented third-party functions.

Limits: Model assertions are not independent verification of each external implementation.

## Source D112

[Arrow Analysis loop invariant limits](https://arrow-kt.io/ecosystem/analysis/mutability/)

Inspected: Local mutation requires explicit invariants; class mutability unsupported, loop example proves nonnegative count and documents missing size information.

Limits: Invariant checking does not establish totality, divergence rejection or a documented proof kernel.

## Source D113

[SessionKotlin generated protocol states](https://github.com/sessionkotlin/sessionkotlin)

Inspected: Author global protocol DSL, projected fluent/callback APIs, coroutine/socket endpoints, refinement example and JDK 11 prerequisites.

Limits: Rolling research-library repository; generated state typing is distinct from static alias linearity, delivery guarantees and liveness.

## Source D114

[Kotlin package names and imports](https://kotlinlang.org/docs/packages.html)

Inspected: Qualified package names and import aliases resolving collisions; directory layout independent of package.

Limits: Kotlin rolling official documentation inspected 2026-10-03; target/language versions must be pinned before execution.

## Source D115

[Kotlin module/package distinction](https://kotlinlang.org/spec/packages-and-imports.html)

Inspected: Modules as interdependent files handled together in compilation, examples Maven/Gradle, packages orthogonal.

Limits: Kotlin/Core specification 1.9-rfc+0.1, cross-checked with current guide where noted; not all Kotlin 2.x targets/features.

## Source D116

[Kotlin target-specific independent compilation](https://kotlinlang.org/docs/compiler-reference.html)

Inspected: JVM classpath input and -d class/JAR output, module name, language/API version options; target-specific JS/native sections.

Limits: Rolling compiler reference includes evolving flags; selected JVM contract, not portable binary ABI or execution qualification.

## Source D117

[Kotlin separate expect/actual declarations](https://kotlinlang.org/docs/multiplatform/multiplatform-expect-actual.html)

Inspected: Common expect without implementation, target actual matching/merging and current Beta expect/actual class caveat.

Limits: Multiplatform mechanism; not arbitrary ML signatures/functors or independent binary compatibility.

## Source D118

[Kotlin Native ARC integration](https://kotlinlang.org/docs/native-arc-integration.html)

Inspected: Foreign ARC disposal timing, main/GC-thread rules, autorelease pools and mixed-cycle limitation.

Limits: Rolling official Native guide; JVM/JS memory behavior is not inferred.

## Source D119

[Kotlin AutoCloseable use](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin/use.html)

Inspected: Resource close on normal/exceptional exit and suppressed close exception when body already failed.

Limits: API 2.4, common overload since 2.0; explicit lexical use, not arbitrary object destruction.

## Source D120

[Kotlin AutoCloseable action factory](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin/-auto-closeable.html)

Inspected: Action-backed closeable and concrete use example; every close invokes action, idempotence is caller responsibility.

Limits: API 2.4 common since 2.0; not an implicit defer attached to every surrounding block.

## Source D121

[Kotlin Native createCleaner](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.native.ref/create-cleaner.html)

Inspected: Post-deallocation callback, arbitrary/parallel thread, capture cycles, shutdown and thrown-cleanup limitations.

Limits: API 2.4, ExperimentalNativeApi since 1.9; nondeterministic reclamation, cleanup exception behavior unspecified.

## Source D122

[Kotlin Native weak reference](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.native.ref/-weak-reference/)

Inspected: Weak target retention, null after collection, get yielding a strong reference.

Limits: API 2.4, experimental Native surface since 1.3.

## Source D123

[Kotlin AtomicInt platform contracts](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.concurrent.atomics/-atomic-int/)

Inspected: Load/store/exchange/CAS/arithmetic, JVM/Native memory behavior and trivial JS/Wasm implementation.

Limits: API 2.4, ExperimentalAtomicApi since 2.1; no selectable C++-style ordering enum promised.

## Source D124

[Kotlin concurrent Volatile annotation](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.concurrent/-volatile/)

Inspected: Atomic visible backing-field access and preceding-side-effect visibility; compound operations excluded.

Limits: API 2.4, JVM/Native since 1.9; thread visibility is not an inspected device-register/MMIO guarantee.

## Source D125

[Kotlin coroutines Mutex](https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines.sync/-mutex/)

Inspected: Non-reentrant lock and JVM unlock-to-lock happens-before contract; failed tryLock has no memory effect.

Limits: First-party external kotlinx.coroutines 1.11.0; all protected accesses must cooperate.

## Source D126

[JDK 21 read/write lock contract](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/concurrent/locks/ReentrantReadWriteLock.html)

Inspected: Concurrent readers/exclusive writer; RWDictionary example uses finally-unlock and discusses starvation/fairness.

Limits: JVM platform library usable from Kotlin; not a language borrow checker or cross-target primitive.

## Source D127

[Kotlin Native supported target tiers](https://kotlinlang.org/docs/native-target-support.html)

Inspected: Official hosted target triples and support tiers; examined for freestanding alternative.

Limits: Guide updated 19 August 2026; target list is not proof that external bare-metal ports cannot exist.

## Source D128

[Kotlin ExperimentalForeignApi boundary](https://kotlinlang.org/api/core/kotlin-stdlib/kotlinx.cinterop/-experimental-foreign-api/)

Inspected: Error-level opt-in and Beta unsafe mapping, pointers/StableRef/Pinned and platform exceptions.

Limits: API 2.4; acknowledges incomplete/unsound mappings and best-effort ABI, not a sandbox or lifetime proof.

## Source D129

[Kotlin Native CStructVar layout access](https://kotlinlang.org/api/core/kotlin-stdlib/kotlinx.cinterop/-c-struct-var/)

Inspected: Imported C storage, explicit byte member offsets and size/alignment-bearing Type surface.

Limits: API 2.4 Native; Type constructor deprecated. Not packing annotations on ordinary Kotlin classes.

## Source D130

[Kotlin exception semantics and causes](https://kotlinlang.org/docs/exceptions.html)

Inspected: Rolling guide: unchecked Throwable propagation, causes, require/check/error, interop @Throws distinction.

Limits: No checked Kotlin exception-family contract or automatic rollback; target interop differs.

## Source D131

[Kotlin Result API](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin/-result/)

Inspected: API 2.4, since 1.3: Result<T> success or arbitrary Throwable failure, getOrThrow, fold and recover.

Limits: Failure type is not a second generic parameter; wrapping values does not force callers to inspect them.

## Source D132

[Arrow typed-error working examples](https://arrow-kt.io/learn/typed-errors/working-with-typed-errors/)

Inspected: Rolling primary provider guide: Either<E,A>, Raise<E>, bind, raise and recover examples.

Limits: External Arrow dependency; abortive typed failure recovery is not resumption at a failure site or checking all side effects.

## Source D133

[SnaKt verification provider and trust configuration](https://github.com/JetBrains/SnaKt)

Inspected: Primary README: K2 plugin translates Kotlin to Viper; example Kotlin/JVM 2.3.0 and plugin 0.1.0-SNAPSHOT, Z3 4.8.7 requirement, unsupported-feature modes.

Limits: Early development, unsupported syntax, local publication and external solver; assume_unreachable/skip options weaken claims. Nothing installed or executed.

## Source D134

[SnaKt specifications](https://raw.githubusercontent.com/JetBrains/SnaKt/main/SPECIFICATIONS.md)

Inspected: Pre/postconditions, verification target selection, loop invariant obligations and quantifier triggers.

Limits: Proof relative to translation, selected functions, specifications and Viper/solver model; examples are not fresh proofs or overflow-safe whole-program guarantees.

## Source D135

[CodeQL Java and Kotlin flow models](https://codeql.github.com/docs/codeql-language-guides/analyzing-data-flow-in-java/)

Inspected: Modular API since CodeQL 2.13.0: data/taint sources/sinks and Kotlin JVM-bytecode extraction caveats.

Limits: Optional tool; model/extraction coverage and explicit flows do not imply noninterference, implicit-flow coverage or Native/JS support.

## Source D136

[Kotlin Effects prototype](https://github.com/gabryon99/kotlin-effects)

Inspected: Primary provider README: Read Effect example with perform/handle/resume, deep handlers over coroutine linear continuations.

Limits: Research prototype, explicitly no multishot support; raw README/build-file retrieval failed, so no current Kotlin release compatibility claim.

## Source D137

[kotlinx.coroutines Channel contract](https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines.channels/-channel/)

Inspected: API 1.11.0: rendezvous/bounded/unlimited capacity, overflow strategies and prompt cancellation after possible state change.

Limits: Separately supplied JetBrains/Kotlin first-party library; individual channel capacity does not bound all producer tasks or guarantee cancellation rollback.

## Source D138

[kotlinx.coroutines Deferred contract](https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines/-deferred/)

Inspected: API 1.11.0: cancellable future, async/CompletableDeferred, lazy activation and await failure.

Limits: Separate first-party library; future handle alone does not establish a lexical parent scope.

## Source D139

[kotlinx.coroutines coroutineScope contract](https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines/coroutine-scope.html)

Inspected: API 1.11.0: block/child completion joining, sibling cancellation, supervisorScope contrast and acquired-resource return race.

Limits: Separate first-party library; cooperative children can delay scope exit and cancellation is not resource rollback.

## Source D140

[kotlinx.coroutines timeout contract](https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines/with-timeout.html)

Inspected: API 1.11.0: TimeoutCancellationException, concurrent cancellation, dispatcher timing and Thread.sleep counterexample.

Limits: Separate first-party library; no hard execution deadline, and acquisition/return requires independent cleanup.

## Source D141

[kotlinx.coroutines Flow retry](https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines.flow/retry.html)

Inspected: API 1.11.0: retry upstream collection subject to predicate/count, excludes downstream failure and cancellation.

Limits: Concrete retry operator is not a handler-selected failure-site continuation; duplicate prior side effects remain possible.

## Source D142

[Kotlin exitProcess contract](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.system/exit-process.html)

Inspected: API 2.4 JVM/Native: process termination and non-returning status result, since 1.0/1.3 respectively.

Limits: Target-scoped termination distinct from catchable error(); no portable guarantee that finally runs on process exit.

## Source D143

[Kotlin JVM thread factory](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.concurrent/thread.html)

Inspected: Core API 2.4, since 1.0: JVM thread factory, start/daemon/classloader parameters.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D144

[kotlinx.coroutines actor builder](https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines.channels/actor.html)

Inspected: 1.11.0 JVM ObsoleteCoroutinesApi: mailbox coroutine, close/drain versus cancellation; confined actor-state example.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D145

[Java 21 ReentrantLock for Kotlin/JVM](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/concurrent/locks/ReentrantLock.html)

Inspected: JDK 21: lock ownership, condition wait releases/reacquires, interruption and signalling/reacquisition ordering.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D146

[Arrow STM transactions](https://arrow-kt.io/learn/coroutines/stm/)

Inspected: Rolling Arrow documentation: TVar, atomically, retry/orElse, composition and STM.catch; repeated effects warning.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D147

[Arrow parallel collection operators](https://arrow-kt.io/learn/coroutines/parallel/)

Inspected: Rolling Arrow documentation: parMap concurrency bound, parMapUnordered and fail/cancel behavior.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D148

[Apache Pekko 1.7.0 typed supervision](https://pekko.apache.org/docs/pekko/current/typed/fault-tolerance.html)

Inspected: Page identifies 1.7.0: Java DSL restart/resume/stop, withLimit, child shutdown, PreRestart/PostStop and watch/ChildFailed escalation.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D149

[Apache Pekko 1.7.0 cluster usage](https://pekko.apache.org/docs/pekko/current/typed/cluster.html)

Inspected: Cluster membership/failure detection: unreachable versus down/removed, explicit downing and relocation boundary.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D150

[Temporal Java SDK setup](https://docs.temporal.io/develop/java/set-up-your-local-java)

Inspected: SDK 1.33.0 example: workflow/activity/worker and external Temporal server; in-memory development server is not durable deployment.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D151

[Temporal JVM and Kotlin SDK repository](https://github.com/temporalio/sdk-java)

Inspected: Current repository: Java 1.8+ runtime, temporal-kotlin module and external SDK/server boundary.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D152

[Temporal Java workflow versioning](https://docs.temporal.io/develop/java/workflows/versioning)

Inspected: getVersion history markers, keeping branches for replay, worker deployment pinning and cutover limits.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D153

[Temporal Workflow ID and Run ID](https://docs.temporal.io/workflow-execution/workflowid-runid)

Inspected: One open workflow per namespace/ID, reuse/conflict policies and Run ID changes; not exactly-once external effects.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D154

[Android Room database migrations](https://developer.android.com/training/data-storage/room/migrating-db-versions)

Inspected: 2026-09-09 guide, Room3 3.0.3 example: automatic/manual migration, schema export, missing path and destructive fallback.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D155

[Collektive aggregate programming provider](https://github.com/Collektive/collektive)

Inspected: Current README: field-calculus/exchange compiler plugin, alignment and branch projection.

Limits: README and provider gradient example inspected, not an algorithm-specific closure/convergence theorem or arbitrary-state guarantee.

## Source D156

[KSP incremental processing](https://kotlinlang.org/docs/ksp-incremental.html)

Inspected: 2026-07-21: declared source-output dependencies, aggregating/isolating outputs, dirty propagation and clean-build diagnostic control.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D157

[KotlinPoet code and control flow](https://square.github.io/kotlinpoet/code-control-flow/)

Inspected: Rolling provider docs: string code blocks and format specifiers; no expression/statement AST for method bodies.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D158

[Arrow Meta compiler-plugin provider](https://github.com/arrow-kt/arrow-meta)

Inspected: Current README with historical JDK8 build context: compiler phases, transformations and quote testing.

Limits: No current K2-compatible binding-hygiene or typed-stage guarantee established from this overview.

## Source D159

[Gradle worker execution and limits](https://docs.gradle.org/current/userguide/worker_api.html)

Inspected: Current 9.x documentation: process/classloader isolation, configurable worker JVM heap, larger compatible-daemon reuse, interruption/timeout boundary.

Limits: Heap limit is not per-expression fuel nor security policy. Cached page text differs on daemon lifetime; no cross-build daemon-lifetime claim made.

## Source D160

[Gradle build-logic security](https://docs.gradle.org/current/userguide/best_practices_security.html)

Inspected: Official indexed guidance: IDE sync executes build logic and secure isolated build recommendation.

Limits: Security guidance and Worker API do not establish a built-in denied-file/network/process policy; no sandbox claimed.

## Source D161

[Kotlin Multiplatform target/source-set selection](https://kotlinlang.org/docs/multiplatform/multiplatform-discover-project.html)

Inspected: Current target/source-set guide: common versus platform source sets and target-dependent allowed APIs.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D162

[Kotlin annotation declarations](https://kotlinlang.org/docs/annotations.html)

Inspected: Structured constructor parameters, targets and SOURCE/BINARY/RUNTIME retention; runtime default.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D163

[Kotlin custom scripting tutorial](https://kotlinlang.org/docs/custom-script-deps-tutorial.html)

Inspected: Experimental JVM scripting host BasicJvmScriptingHost.eval, compilation/evaluation config and dependency resolution.

Limits: Explicitly evaluation-only experimental API; arbitrary code/dependencies execute with host authority, not a sandbox.

## Source D164

[Kotlin serialization generated contracts](https://kotlinlang.org/docs/serialization-get-started.html)

Inspected: Kotlin plugin 2.4.20 / kotlinx.serialization 1.11.0 tutorial: @Serializable, backed properties, generated encode/decode and R8 exceptions.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D165

[Java 21 StackWalker for Kotlin/JVM](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/StackWalker.html)

Inspected: Current-thread frame traversal, default hidden frames, options, stream lifetime and stable anchored walk.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D166

[Kotlin TODO typed placeholder](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin/-t-o-d-o.html)

Inspected: Core API 2.4, since 1.0: Nothing result, optional reason, always throws NotImplementedError.

Limits: Selected primary sections inspected on 2026-10-03; no runtime execution or whole-provider audit.

## Source D167

[JDK21 filesystem operations](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/nio/file/Files.html)

Inspected: create/copy/delete, walkFileTree, temporary creation, ATOMIC_MOVE provider restrictions and failure semantics.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D168

[JDK21 WatchService](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/nio/file/WatchService.html)

Inspected: event accumulation/OVERFLOW, coalescing/timing/provider dependencies, reset and reconciliation.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D169

[JDK21 Process](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Process.html)

Inspected: ProcessBuilder start route, pipe buffer deadlock warning, destroy/waitFor and descendants.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D170

[JDK21 buffered input](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/io/BufferedInputStream.html)

Inspected: read return counts/EOF, buffer, mark/reset and close.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D171

[JDK21 buffered output](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/io/BufferedOutputStream.html)

Inspected: write buffer bypass, flush delegation and IOException; not stable-storage durability.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D172

[JDK21 Path](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/nio/file/Path.html)

Inspected: resolve/normalize/toRealPath; lexical normalization and symlink distinction.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D173

[JDK21 TCP sockets](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/Socket.html)

Inspected: connect timeout, stream/close semantics and SO_TIMEOUT zero/infinite, timeout leaves socket valid.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D174

[JDK21 datagrams](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/DatagramSocket.html)

Inspected: send/receive address and packet length, truncation, interrupt qualifications and close.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D175

[JDK21 InetAddress](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/InetAddress.html)

Inspected: resolver service provider, positive/negative/stale caching, getAllByName failure and selection.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D176

[JDK21 URI](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/URI.html)

Inspected: syntax parsing, component quoting, resolve/normalize and no destination authorization.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D177

[JDK21 HTTP client](https://docs.oracle.com/en/java/javase/21/docs/api/java.net.http/java/net/http/HttpClient.html)

Inspected: HTTP1.1/2 send/sendAsync, body cleanup/shutdown, cancellation timing and connection reuse.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D178

[JDK21 request timeout](https://docs.oracle.com/en/java/javase/21/docs/api/java.net.http/java/net/http/HttpRequest.Builder.html)

Inspected: timeout response bound/default infinite; request headers, methods and publishers.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D179

[JDK21 HTTP implementation properties](https://docs.oracle.com/en/java/javase/21/docs/api/java.net.http/module-summary.html)

Inspected: connectionPoolSize, keepalive and HTTP2 configuration are implementation properties.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D180

[JDK21 WebSocket](https://docs.oracle.com/en/java/javase/21/docs/api/java.net.http/java/net/http/WebSocket.html)

Inspected: request(n) receive demand, asynchronous sends, fragmentation, close and abort.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D181

[JDK21 lightweight HTTP server](https://docs.oracle.com/en/java/javase/21/docs/api/jdk.httpserver/com/sun/net/httpserver/HttpServer.html)

Inspected: bind/backlog, context prefix routing, executor and stop; no complete application framework.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D182

[JDK21 JDBC connection](https://docs.oracle.com/en/java/javase/21/docs/api/java.sql/java/sql/Connection.html)

Inspected: autoCommit, commit/rollback, isolation constants and driver-dependent transaction/close/timeout support.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D183

[JDK21 JDBC driver loading](https://docs.oracle.com/en/java/javase/21/docs/api/java.sql/java/sql/DriverManager.html)

Inspected: driver discovery/service loading and getConnection; no driver or engine bundled by interface.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D184

[JDK21 SecureRandom](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/security/SecureRandom.html)

Inspected: provider selection, unpredictable seeds, nextBytes failures/provider-dependent blocking; not a certification statement.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D185

[JDK21 zoned calendar](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/time/ZonedDateTime.html)

Inspected: gap shift and overlap previous/earlier offset, explicit later/earlier controls.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D186

[JDK21 time-zone rule providers](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/time/zone/ZoneRulesProvider.html)

Inspected: TZDB/default provider and getVersions; data version separate from language version.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D187

[JDK21 elapsed versus wall time](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/System.html)

Inspected: currentTimeMillis and nanoTime independent arbitrary origin/elapsed measurement.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D188

[JDK21 ZIP streams](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/zip/ZipInputStream.html)

Inspected: entry bytes/close, LOC versus CEN metadata and allocation behavior; not an extraction sandbox.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D189

[JDK21 GZIP streams](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/zip/GZIPInputStream.html)

Inspected: buffered decompression, read count/EOF/ZipException and close.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D190

[JDK21 java.util.logging](https://docs.oracle.com/en/java/javase/21/docs/api/java.logging/java/util/logging/Logger.html)

Inspected: levels, structured LogRecord parameters, filters and handlers; backend policy separate.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D191

[JDK21 digest API](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/security/MessageDigest.html)

Inspected: getInstance provider selection, incremental update/digest, required algorithms and errors.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D192

[Kotlin serialization JSON options](https://kotlinlang.org/api/kotlinx.serialization/kotlinx-serialization-json/kotlinx.serialization.json/-json-builder/)

Inspected: Current kotlinx.serialization API: default strict parsing, unknown keys, special floats and format options.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D193

[Kotlin serialization package boundary](https://kotlinlang.org/docs/serialization.html)

Inspected: Compiler plugin versus separately selected kotlinx.serialization format runtime; compatibility and supported targets.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D194

[Hoplite configuration decoding](https://raw.githubusercontent.com/sksamuel/hoplite/master/README.md)

Inspected: Rolling Kotlin/JVM provider: external file/property sources, cascading and failing missing/unconvertible values.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D195

[Clikt command-line parsing](https://ajalt.github.io/clikt/)

Inspected: Current external Kotlin package: options/arguments/subcommands, validation and help/usage handling.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D196

[Apache Commons CSV format contracts](https://commons.apache.org/proper/commons-csv/apidocs/org/apache/commons/csv/CSVFormat.html)

Inspected: API labelled1.14.2-SNAPSHOT: predefined dialects, delimiter/quote/header configuration and parse/print.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D197

[Tomlj parser and binding](https://github.com/tomlj/tomlj)

Inspected: Rolling maintainer README: TOML format support, typed access/binding, hasErrors/parse errors and writing.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D198

[H2 embedded engine deployment](https://www.h2database.com/html/features.html)

Inspected: Current H2 manual: embedded/in-memory versus server modes, JVM/classloader exclusivity and thread-interruption I/O corruption warning.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D199

[Micrometer metrics contracts](https://docs.micrometer.io/micrometer/reference/concepts.html)

Inspected: Current reference: meter registries, counters/gauges/distributions, dimensional backends; follow-on gauge and filter docs.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D200

[JDK21 JSSE security guide](https://docs.oracle.com/en/java/javase/21/security/java-secure-socket-extension-jsse-reference-guide.html)

Inspected: JSSE/SunJSSE trust-manager/store/default policies; endpoint identification must be distinguished from raw SSL sockets.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D201

[JDK21 JAXP security guide](https://docs.oracle.com/en/java/javase/21/security/java-api-xml-processing-jaxp-security-guide.html)

Inspected: DOM/SAX/StAX/transformer processing; explicit secure-processing, external-access and expansion-limit controls.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D202

[Kotlin core Random](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.random/-random/)

Inspected: Core API2.4: seeded generators versus default pseudorandom source; not cryptographic.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D203

[Kotlin monotonic time source](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.time/-time-source/-monotonic/)

Inspected: Core API2.4 monotonic source since1.9, target-dependent system clock; elapsed mark comparisons.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D204

[JDK 21 HTTP redirects](https://docs.oracle.com/en/java/javase/21/docs/api/java.net.http/java/net/http/HttpClient.Redirect.html)

Inspected: NEVER/ALWAYS/NORMAL; POST 301/302 changes to GET, downgrade policy distinct from destination allowlist.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D205

[JDK 21 HTTP builder policies](https://docs.oracle.com/en/java/javase/21/docs/api/java.net.http/java/net/http/HttpClient.Builder.html)

Inspected: Connect timeout, cookie handler, default NEVER redirection and HTTP/2 preference.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D206

[JDK 21 CookieManager](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/CookieManager.html)

Inspected: Fresh indexed official page after open failures: in-memory default store, acceptance policy and RFC2965 scope.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D207

[JDK 21 CookieStore](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/CookieStore.html)

Inspected: Domain/URI matching, expiration, replacement and extension boundary for persistence.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D208

[JDK 21 JCA provider architecture](https://docs.oracle.com/en/java/javase/21/security/java-cryptography-architecture-jca-reference-guide.html)

Inspected: Provider algorithm lookup, optional explicit provider, built-in/third-party distinctions and deployment dependence.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D209

[Kotlin 2.4 seeded Random factories](https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.random/-random.html)

Inspected: Same seed sequence only within same runtime version; JVM generator not thread safe.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D210

[Micrometer cardinality filters](https://docs.micrometer.io/micrometer/reference/concepts/meter-filters.html)

Inspected: maximumAllowableMetrics/maximumAllowableTags and deny policies.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D211

[Micrometer gauge sampling](https://docs.micrometer.io/micrometer/reference/concepts/gauges.html)

Inspected: Intermediate updates lost; weak reference lifetime, not a counter.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D212

[JDK 21 ServerSocket lifecycle](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/ServerSocket.html)

Inspected: accept/bind/close and zero/infinite versus positive SO_TIMEOUT.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D213

[JDK 21 GZIPOutputStream](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/zip/GZIPOutputStream.html)

Inspected: finish without closing, syncFlush mode and IOException.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D214

[TomlJ 2.1.1 maintainer README](https://raw.githubusercontent.com/tomlj/tomlj/main/README.md)

Inspected: Mutable/typed parsing and writing, error list; explicit TomlVersion.V1_0_0 versus newest-supported default; Maven installation.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D215

[JDK 21 HTTP body handlers](https://docs.oracle.com/en/java/javase/21/docs/api/java.net.http/java/net/http/HttpResponse.BodyHandlers.html)

Inspected: Input-stream/publisher handlers, buffering wrapper and response/body completion distinction.

Limits: Selected primary sections inspected 2026-10-04. Rolling sources are dated snapshots, not installed-version or runtime qualification.

## Source D216

[Gradle 9.8 - dependency locking](https://docs.gradle.org/current/userguide/dependency_locking.html)

Inspected: 2026-10-04: per-configuration lock state, buildscript exception, changing modules and failure on divergent resolution.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D217

[Gradle 9.8 - dependency caching](https://docs.gradle.org/current/userguide/dependency_caching.html)

Inspected: 2026-10-04: offline dependency resolution uses cache and fails for missing modules, not a sandbox for arbitrary build logic.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D218

[Gradle 9.8 - composite builds](https://docs.gradle.org/current/userguide/composite_builds.html)

Inspected: 2026-10-04: includeBuild substitutions and task coordination, independent configuration of included builds.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D219

[OSV-Scanner - supported languages and lockfiles](https://google.github.io/osv-scanner/supported-languages-and-lockfiles/)

Inspected: 2026-10-04: Java ecosystem gradle.lockfile/buildscript lockfile and verification metadata; resolved-versus-manifest coverage limits.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D220

[Kotlin Gradle plugin - compilation and caches](https://kotlinlang.org/docs/gradle-compilation-and-caches.html)

Inspected: 2026-10-04: JVM/JS incremental defaults, classpath ABI/member snapshots, non-incremental first build and reports; not Native blanket support.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D221

[Kotlin LSP main README](https://raw.githubusercontent.com/Kotlin/kotlin-lsp/main/README.md)

Inspected: 2026-10-04: Alpha, JVM Gradle/Maven, experimental Android, KMP future; completion/diagnostics/rename/format, partially closed implementation.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D222

[IntelliJ IDEA 2026.2 - reformat code](https://www.jetbrains.com/help/idea/reformat-and-rearrange-code.html)

Inspected: 2026-10-04: scheme/EditorConfig precedence, fragment/file/project formatting and exclusion.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D223

[IntelliJ IDEA 2026.2 - MCP server](https://www.jetbrains.com/help/idea/mcp-server.html)

Inspected: 2026-10-04: enable/exposed-tool controls, confirmation bypass, analysis limits, read_file/search/call hierarchy, rename, build and debugger APIs; no execution.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D224

[IntelliJ IDEA 2026.2 - profiling](https://www.jetbrains.com/help/idea/profiler-intro.html)

Inspected: 2026-10-04: CPU/allocation profiling, live charts, snapshots and thread dumps.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D225

[Jazzer main - JVM coverage-guided fuzzing](https://github.com/CodeIntelligenceTesting/jazzer)

Inspected: 2026-10-04: Kotlin/JVM coverage, JUnit >=5.9, regression default versus JAZZER_FUZZ, corpus/failure persistence and platform table.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D227

[Kotest 6.2 - shrinking](https://kotest.io/docs/proptest/property-test-shrinking.html)

Inspected: 2026-10-04: bounded/default shrinking, custom Shrinker and arbitrary builder without automatic shrinking.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D229

[Kotlin - JUnit tutorial](https://kotlinlang.org/docs/jvm-test-using-junit.html)

Inspected: 2026-10-04, example Kotlin 2.4.20/JUnit 6.0.3/JDK17: Jupiter engine/launcher and Gradle useJUnitPlatform, deliberate failing assertion.

Limits: Primary selected sections inspected 2026-10-04; rolling provider documents unless a version is named. No local installation or execution qualification.

## Source D230

[Kotlin/Native overview](https://kotlinlang.org/docs/native-overview.html)

Inspected: 2026-10-04: LLVM native backend, self-contained programs without additional runtime/VM and C/Objective-C library interop; system/native dependencies remain distinct.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D231

[Kotlin/Native - dynamic-library tutorial](https://kotlinlang.org/docs/native-dynamic-libraries.html)

Inspected: Example Kotlin2.4.20: sharedLib, generated C symbols/header, C caller, DisposeString/DisposeStablePointer, OS loader/linker requirements.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D232

[Java SE21 HotSpot launcher](https://docs.oracle.com/en/java/javase/21/docs/specs/man/java.html)

Inspected: -Xint interpreted-only bytecode, -Xmixed default JIT of hot methods, implementation-specific -X flags.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D233

[Kotlin/Wasm overview](https://kotlinlang.org/docs/wasm-overview.html)

Inspected: 2026-09-01 rolling: Beta, Wasm VM boundary, browser GC/legacy exception handling, wasm-js versus WASI platform imports.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D234

[Kool main - shader DSL](https://github.com/kool-engine/kool)

Inspected: KslShader concrete vertex/fragment builder, GLSL/WGSL generation and graphics backend/platform table. Kotlin host DSL, not arbitrary Kotlin functions compiled for GPU.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D235

[Kotlin Analysis API - symbols](https://kotlin.github.io/analysis-api/symbols.html)

Inspected: KaSymbol semantic versus PSI, session lifetime, createPointer/restoreSymbol, null for removed/inaccessible declarations.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D236

[Kotlin Analysis API main - lifetime token](https://raw.githubusercontent.com/JetBrains/kotlin/master/analysis/analysis-api/src/org/jetbrains/kotlin/analysis/api/lifetime/KaLifetimeToken.kt)

Inspected: Invalidation after source/project changes, stable invalidity, assertIsValid/Accessible exceptions; not a workspace edit CAS.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D237

[IntelliJ Platform - Documents](https://plugins.jetbrains.com/docs/intellij/documents.html)

Inspected: Commands/write actions, grouped undo, read-only failures, listeners and text normalization; undo grouping is not atomic expected-state commit.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D238

[IntelliJ Platform - modifying PSI](https://plugins.jetbrains.com/docs/intellij/modifying-psi.html)

Inspected: Add/replace/delete, write command rules, possible malformed tree and PsiTestUtil.checkFileStructure; no inherent semantic preservation.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D239

[IntelliJ IDEA - invalidate caches](https://www.jetbrains.com/help/idea/invalidate-caches.html)

Inspected: Manual cache invalidation/restart and optional removal of Local History; recovery instructions, not tested bounded fault-model proof.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D240

[Kotlin ML Pack 2024 v1](https://arxiv.org/html/2405.19250v1)

Inspected: Section IV: manually reviewed Kotlin HumanEval, generation/token limits, compilation/pass/runtime/15-second timeout rates. Timeout threshold is not measured generation cost.

Limits: Selected primary sections inspected 2026-10-04; documentary evidence only, no installed-tool or target execution qualification.

## Source D241

[Kotlin language features and proposals](https://kotlinlang.org/docs/kotlin-language-features-and-proposals.html)

Inspected: Status table inspected 2026-10-12: context parameters Stable since 2.4.0, context receivers Revoked, rich errors KEEP discussion, guard conditions Stable since 2.2.0, data-flow-based exhaustiveness Stable since 2.3.0, name-based destructuring and collection literals Experimental.

Limits: Rolling status page; KEEP discussion is not a released feature.

## Source D242

[What is new in Kotlin 2.4.0](https://kotlinlang.org/docs/whatsnew24.html)

Inspected: Language feature stability: context parameters stable except context arguments and callable references; explicit context arguments, collection literals and returnsResultOf contract Experimental.

Limits: Release-scoped page; 2.4.21 bug-fix status from the releases page.

## Source D243

[kotlinx.collections.immutable README](https://github.com/Kotlin/kotlinx.collections.immutable)

Inspected: Current README dependency coordinates 0.5.2 and statement that the library is experimental with an API subject to change; Alpha badge.

Limits: Only version and stability statements re-read 2026-10-12; 0.5.2 API contract not re-qualified.

## Source D244

[Kotlin releases](https://kotlinlang.org/docs/releases.html)

Inspected: Release table: 2.4.21 (2026-10-08) latest stable; 2.4.0 language release 2026-06-03.

Limits: Release dates only.
