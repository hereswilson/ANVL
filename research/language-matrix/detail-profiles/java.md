# Java detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/java.md) · [Detail owner](../details/java.json)

Reviewed: 2026-10-12 UTC. Scope: Java SE/JDK 25; StructuredTaskScope is preview; Akka is a separately versioned third-party framework. 2026-10-12 check: JDK 25 remains the claim scope; JDK 26/27 release notes and JEP 506/218/401 pages inspected (D233-D237) for later preview/final status.

Language, java.base collections and selected frameworks are distinguished. Unknown cells do not mean impossibility or ecosystem absence. 2026-10-12 check: rechecked all 81 priority-family claims, every absent claim and preview/final statements against JDK 26/27 release notes and JEP 506/218/401; corrected F15.specialization (unknown to absent, D236); refreshed F25.structured_tasks, F25.async_context, F06.simd, F03.pattern_matching and F10.value_semantics notes; remaining priority unknowns (F04.intrusive_list, F07.once_callable, F23.conditions_restarts) left without a qualifying source. No execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | JLS25 4.12 and 15.26 permit reassignment of non-final locals; replacing a reference differs from changing its object. | [S1](../profiles/java.md#source-s1), [D5](#source-d5) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | JLS25 4.12.4 final permits one assignment, including a definitely-unassigned blank final. A final reference does not freeze object fields or array elements. | [S1](../profiles/java.md#source-s1), [D6](#source-d6) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | JLS25 6.3/6.5 resolve names through declaration scopes; pattern-variable scope additionally follows specified control-flow conditions. | [D3](#source-d3) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | absent | Ordinary identifiers use JLS25 6.3/6.5 scopes, not caller locals. ScopedValue supplies object-keyed dynamic bindings/restoration through library calls; it does not change identifier resolution. | [D3](#source-d3), [D8](#source-d8) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | JLS25 6.4 permits locals/parameters to shadow fields, but forbids redeclaring active local/parameter names in nested blocks or lambdas; nested class declarations have specified exceptions. | [D3](#source-d3) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | language | JLS25 chapter 16 rejects local reads lacking definite assignment on the applicable control-flow paths. This structural analysis is conservative, not arbitrary value reasoning; fields/array elements have default initialization. | [D6](#source-d6), [S1](../profiles/java.md#source-s1) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | JLS25 4.12.4/15.29 constant variables are final primitive/String variables initialized by constant expressions; runtime-computed final bindings are not constant variables. | [S1](../profiles/java.md#source-s1), [D5](#source-d5) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | JLS25 14.9/14.11 provide if/else and switch statements; 15.25/15.28 provide conditional and switch expressions. | [S3](../profiles/java.md#source-s3), [D5](#source-d5) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | JLS25 15.23-15.25 skip the unneeded RHS of &&/\|\| and unselected ?: arm; boolean &/\| instead evaluate both operands. | [D5](#source-d5) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | JLS25 8.4/15.12 supply named methods with parameters and typed/void results and direct invocations, not unrestricted nested free-function declarations. | [S2](../profiles/java.md#source-s2), [D5](#source-d5) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | JLS25 14.17 return exits a method/lambda early; intervening finally executes and can replace the pending transfer (14.20.2). | [S3](../profiles/java.md#source-s3) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Method invocations can be self/mutually recursive under ordinary resolution/access rules; JVM invocation frames and StackOverflowError preclude an arbitrary-depth promise. | [S2](../profiles/java.md#source-s2), [D5](#source-d5), [D7](#source-d7), [D4](#source-d4) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | language | JLS25 15.26 assignments produce the assigned value (not a variable), allowing nesting/chaining; targets must be assignable variables. | [D5](#source-d5) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | language | JLS25 15.7 guarantees left-to-right operands and arguments, with short-circuit/abrupt-completion limits. Assignment places precede RHS evaluation, but array simple/compound assignment have different exception-check timing (15.26). | [D5](#source-d5) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | JLS25 14.12 tests before each iteration; initially false executes no body. | [S3](../profiles/java.md#source-s3) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | language | JLS25 14.13 runs the body first; continue reaches the condition, whereas break skips it. | [S3](../profiles/java.md#source-s3) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | JLS25 14.14.1 basic for uses initialization, condition, body and update; the programmer's < or <= selects endpoint inclusion. | [S3](../profiles/java.md#source-s3) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | JLS25 14.14.2 enhanced for traverses arrays or Iterable via iterator translation; it does not specify automatic iterator closing. | [S3](../profiles/java.md#source-s3) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | JLS25 14.14.1 permits for (;;) with no condition; abrupt transfers can still stop repetition. | [S3](../profiles/java.md#source-s3) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | JLS25 14.15 unlabeled break exits the innermost loop/switch, subject to intervening finally completion. | [S3](../profiles/java.md#source-s3) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | JLS25 14.16 continue targets loop continuation: while/do condition or basic-for update then condition; finally may disrupt transfer. | [S3](../profiles/java.md#source-s3) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | language | JLS25 14.15-14.16 labeled break exits an enclosing labeled statement; labeled continue requires an enclosing labeled iteration statement. | [S3](../profiles/java.md#source-s3) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | absent | JLS25 break grammar allows only an optional label, no result expression; yield targets switch expressions, not loops (14.15/14.21). | [S3](../profiles/java.md#source-s3) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | absent | JLS25 method invocation and JVMS25 2.5.2/2.6 do not require bounded-stack tail calls: invocation creates frames and stack exhaustion is permitted. Optional implementation optimization is not that guarantee. | [D5](#source-d5), [D7](#source-d7) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | JLS25 loop bodies nest; distinct local names and labels select scopes/targets, subject to 6.4 redeclaration restrictions. | [S3](../profiles/java.md#source-s3), [D3](#source-d3) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | absent | JLS25 14.12-14.14 loop grammars contain no exhaustion/else clause; normal exit and break need separately maintained state. | [S3](../profiles/java.md#source-s3) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | tooling | OpenJML's separately supplied JML annotations specify maintaining invariants, loop_writes frames and integer decreases variants; --esc checks preservation/progress obligations. This is not javac checking or established full Java25 tool compatibility. | [D9](#source-d9) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | absent | JLS25 3.9 explicitly reserves but does not use goto. Labeled break/continue are constrained enclosing transfers, not arbitrary label jumps. | [D10](#source-d10), [S3](../profiles/java.md#source-s3) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | JLS25 8.10 record classes define nominal products with component fields/accessors and a canonical constructor. Components are shallowly final; referents need not be immutable. No packed/native layout is promised. | [S2](../profiles/java.md#source-s2), [D12](#source-d12) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | third_party | Vavr0.11.0 supplies heterogeneous immutable Tuple1-Tuple8 with positional accessors. This is an external dependency, not Java tuple syntax or a JDK-wide tuple family. | [D13](#source-d13) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | JLS25 sealed class hierarchies restrict permitted direct subclasses, whose fields/constructors can carry different payloads; record subclasses can implement a sealed interface. Non-sealed permitted branches reopen the family; these are reference objects, not an inline union layout. | [S2](../profiles/java.md#source-s2), [S3](../profiles/java.md#source-s3) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | JLS25 8.9 declares a finite set of enum constants. Plain constants require no user payload; enum classes can additionally declare fields, constructors and constant-specific bodies. | [S2](../profiles/java.md#source-s2) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | JLS25 record patterns bind recursively matched components in instanceof and switch contexts. This is pattern decomposition, not a general tuple-assignment/declaration syntax. | [S3](../profiles/java.md#source-s3) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | JLS25 type/record patterns select by runtime type and record structure; nested component patterns are supported. Null does not match an ordinary record pattern; accessor failure can produce MatchException. 2026-10-12: primitive type patterns remain preview through JDK 27 (fifth preview, JEP 532), so they are not credited here. | [S3](../profiles/java.md#source-s3), [D233](#source-d233) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | partial | JLS25 requires exhaustive switch expressions and enhanced switch statements, with enum/sealed/record coverage rules. Legacy non-enhanced statements need not be exhaustive; separate class evolution and abrupt matching can still fail at runtime. | [S3](../profiles/java.md#source-s3) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | JLS25 case patterns may have a when Boolean guard, evaluated after the pattern applies. A nonconstant guard does not establish complete type coverage; guard exceptions propagate. | [S3](../profiles/java.md#source-s3) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | Java reference fields may refer to their own class/family; record components may likewise hold recursive references. JLS25's class/reference model separates finite object storage from recursively linked graphs; null/cycles remain possible. | [S1](../profiles/java.md#source-s1), [S2](../profiles/java.md#source-s2) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | constructible | JDK25 Record documents reconstruction through the canonical constructor and existing accessors. Pass old components and selected replacement arguments to construct another record; all arguments remain explicit, constructor validation reruns, and referenced components are not deep-copied. | [D12](#source-d12), [S2](../profiles/java.md#source-s2) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | partial | JLS25 permits multiple constants or patterns in one case label, but the alternative case patterns cannot declare named pattern variables; variables declared in an associated guard are excepted. Binding-free alternatives, including unnamed record components, work; a shared payload binding across alternatives is not supplied. | [S3](../profiles/java.md#source-s3) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | partial | JLS25 record-pattern matching invokes component accessor methods, which can be explicitly implemented computations and can throw. This provides computed record views, not arbitrary user-defined extractor/active-pattern syntax for every class. | [S2](../profiles/java.md#source-s2), [S3](../profiles/java.md#source-s3) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | language | JLS25 arrays have a fixed length per allocated instance, not a length encoded in the array type. Elements remain assignable; negative dimensions/allocation failure are separate creation failures. | [D11](#source-d11) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | JDK25 ArrayList uses a resizable backing array and amortized-constant append; exact growth policy is unspecified. Structural mutation invalidates traversal on a best-effort fail-fast basis, not stable native element addresses or synchronization. | [D2](#source-d2) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | standard_library | JDK25 List.subList is a backed range view: nonstructural changes are visible both ways. Structural modification of the backing list outside the view makes view semantics undefined. Arrays.asList can back such a view with an object array; this is not an ownership transfer. | [D14](#source-d14), [D15](#source-d15) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | language | JLS25 arrays can have array components and repeated indexing. Rows may differ in length or be null; this is arrays-of-arrays, not one rectangular contiguous rank/shape object. | [D11](#source-d11) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | third_party | Vavr0.11.0 List is a concrete immutable singly linked head/tail representation ending in Nil. Nodes can be shared; prepend produces a new head instead of mutating the old chain. | [D13](#source-d13) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | standard_library | JDK25 LinkedList is explicitly doubly linked, with bidirectional list iterators. Indexed access traverses from the nearer end; it is not random-access contiguous storage. | [D1](#source-d1) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | JDK25 LinkedList and Commons Collections4.5.0 AbstractLinkedList document container-owned/wrapper nodes, not a qualified embedded-link user-element API with membership/lifetime obligations. A compatible intrusive provider remains unestablished, not absent. | [D1](#source-d1), [D24](#source-d24) |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | third_party | Vavr0.11.0 List updates preserve earlier versions through shared tails and new heads. Persistence applies to collection structure, not deep immutability of contained Java objects or a measured retention bound. | [D13](#source-d13) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | JDK25 HashMap is hash-table based, permits a null key/values and supplies no traversal-order guarantee. Equality/hash consistency and key stability matter; collisions and rehashing affect cost. | [D17](#source-d17) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | standard_library | JDK25 TreeMap traverses keys in natural/comparator order, not insertion order, using a red-black tree. Comparator-equivalent keys are treated alike; consistency with equals is needed for the general Map contract. | [D18](#source-d18) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | JDK25 HashSet supplies global uniqueness using equals/hash semantics; adding an equal element leaves existing membership unchanged. Iteration order is unspecified and mutable equality/hash state can break lookup expectations. | [D19](#source-d19) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | standard_library | JDK25 LinkedList implements Deque with insertion/removal at both ends, including throwing and sentinel-returning forms. Null elements are permitted, so a null poll result alone cannot distinguish every payload case. | [D1](#source-d1) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | standard_library | JDK25 PriorityQueue removes the least natural/comparator-ordered element; tied choices are arbitrary and iteration is not sorted. Heap insertion/removal are documented O(log n); no null elements or universal stable-priority guarantee. | [D20](#source-d20) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | language | JLS25 ordinary array access checks 0 <= index < length and throws ArrayIndexOutOfBoundsException otherwise; reference stores also have runtime type checks. This says nothing about separately authorized native/foreign unsafe access. | [D11](#source-d11) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | standard_library | ArrayList/LinkedList structural mutations other than allowed iterator operations trigger best-effort ConcurrentModificationException. Fail-fast is bug detection, not concurrency correctness; replacing an ArrayList element is not structural growth. | [D1](#source-d1), [D2](#source-d2) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | Arrays.fill repeats the supplied value/reference; setAll computes each slot from its index. Neither implies deep copies; a throwing generator can leave a partially initialized array. | [D15](#source-d15) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | Arrays.sort reorders its array. Object sorting may use up to n/2 auxiliary references (implementation note); comparator failure has no specified rollback. In-place does not mean allocation-free. | [D15](#source-d15) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | An ordered JDK25 stream can use sorted(comparator).toList() to materialize an unmodifiable ordered result without reordering its source. References are retained, not deep-copied; buffering/result allocation and callback effects remain relevant. | [D21](#source-d21) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | JDK25 Arrays.sort on object arrays and List.sort guarantee equal-comparator stability. That guarantee must not be generalized to primitive sort implementation details. | [D15](#source-d15), [D14](#source-d14) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | partial | Primitive Arrays.sort uses documented O(n log n) dual-pivot sorting without the object-sort stability promise. OpenJDK25 may allocate element-sized merge buffers; this is a primitive implementation option, not a public unstable object-sort API or constant-space guarantee. | [D15](#source-d15), [D25](#source-d25) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | standard_library | Comparator.comparing/thenComparing derive ordering keys. OpenJDK25 comparing invokes extraction on both operands of each comparison, so extraction may repeat; no once-per-element evaluation/cache contract. | [D16](#source-d16), [D26](#source-d26) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | Comparator requires consistent signs, transitivity and equal-class ordering. Arrays.sort may reject detected contract violations but need not validate every comparator. Floating sort orders -0 before +0 and NaNs after numbers. | [D16](#source-d16), [D15](#source-d15) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | List.indexOf returns the first Objects.equals match or -1. ArrayList documents linear cost for such searches; null and user equality semantics follow the collection contract. | [D14](#source-d14), [D2](#source-d2) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | standard_library | Arrays.binarySearch requires matching sorted order; duplicate hits are arbitrary. Negative result encodes -(insertionPoint)-1; unsorted input has undefined results. Use arrays for logarithmic indexed search, not LinkedList traversal cost. | [D15](#source-d15) |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | partial | Arrays.binarySearch yields the next-greater insertion point only on a miss; an equal-key hit need not be first/last. It does not directly give duplicate-aware lower/upper boundaries. | [D15](#source-d15) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | standard_library | Stream.collect(partitioningBy(predicate,toList())) allocates Boolean-keyed lists and preserves encounter order within each on an ordered stream. Both keys exist even for empty partitions; this is not in-place rearrangement or transactional predicate evaluation. | [D22](#source-d22) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | third_party | Guava33.4.8-jre Comparators.least/greatest(k,cmp) produce sorted top-k results using O(k) memory, expected O(n), worst O(n log k). Equal-key representatives/order are arbitrary; negative k rejects. This is a separate provider, not full sorting or JDK complexity. | [D23](#source-d23) |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | standard_library | JDK25 Stream.distinct performs global equals-based uniqueness. Ordered streams retain the first encountered equal representative; unordered streams need not. This is stateful/buffered, not adjacent-run in-place compaction. | [D21](#source-d21) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | standard_library | byte[]/ByteBuffer hold arbitrary eight-bit patterns independently of String encoding. JDK25 ByteBuffer.wrap aliases the supplied byte array; no text decoding or well-formedness is implied. | [D27](#source-d27), [S1](../profiles/java.md#source-s1) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | standard_library | JDK25 String is immutable UTF-16 storage, not a well-formed scalar sequence invariant: unpaired surrogates can be present. | [S10](../profiles/java.md#source-s10) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | partial | String.codePoints combines surrogate pairs but emits unpaired surrogates as integer values. Traversal is code-point-oriented, not validated scalar-only traversal without an explicit reject/replace policy. | [S10](../profiles/java.md#source-s10), [D29](#source-d29) |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | partial | JDK25 default BreakIterator.getCharacterInstance supplies UAX29 extended-grapheme boundaries. Character documents Unicode16.0, but that alone does not pin this segmentation rule/data revision; Oracle excludes BreakIterator from CLDR47 adoption. Exact grapheme-version qualification remains open. | [D28](#source-d28), [D29](#source-d29), [D39](#source-d39) |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | standard_library | Normalizer explicitly offers NFC/NFD/NFKC/NFKD via normalize/isNormalized. String storage and ordinary equality/search do not automatically impose a normalization form. | [D30](#source-d30), [S10](../profiles/java.md#source-s10) |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | partial | String concatenation and format arguments evaluate expressions into text, but are not embedded-expression template syntax. The21/22 string-template preview was withdrawn in23; it is not credited to Java25. | [S10](../profiles/java.md#source-s10), [D31](#source-d31), [D40](#source-d40) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | standard_library | JDK25 Formatter supplies argument selection, flags, width, conversion-specific precision and locale-sensitive rendering. Inapplicable precision/conversion/argument combinations throw format exceptions; formatting precision is not a new numeric arithmetic mode. | [D31](#source-d31) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | standard_library | JDK25 Pattern documents an ordered-alternation NFA with backreferences/lookaround and selected Perl5 differences. This backtracking-capable feature set is not a universal linear-time contract; no general per-match deadline is established by the inspected API. | [D32](#source-d32) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | standard_library | ByteBuffer getInt/putInt use four bytes in the selected byte order (initially BIG_ENDIAN). Relative operations check remaining limit and throw underflow/overflow; this is explicit primitive packing, not a portable arbitrary-object layout/serialization guarantee. | [D27](#source-d27) |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | standard_library | String.substring uses checked UTF-16 start/end indexes, rejecting negative, reversed or beyond-length ranges. An in-range boundary may split a surrogate pair or grapheme. | [S10](../profiles/java.md#source-s10) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | String.indexOf(String) locates the literal UTF-16 sequence and returns a UTF-16 index or -1. Canonically equivalent but differently encoded sequences need explicit normalization; empty search follows the documented start/end-index rules. | [S10](../profiles/java.md#source-s10), [D30](#source-d30) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | standard_library | String.split uses regex delimiters: positive limit caps fields, zero drops trailing empties, negative retains them; a leading zero-width match differs from a consuming match. join constructs delimited text. Results materialize strings/arrays; exact allocation counts or substring sharing are not API guarantees. | [S10](../profiles/java.md#source-s10), [D32](#source-d32) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | standard_library | Integer/Long parsing supplies radix2..36, unsigned variants and NumberFormatException for malformed/out-of-range integers. Double uses locale-independent decimal/hex syntax and rounded floating results; toString selects decimal text that rounds back, not NaN payload preservation. Locale NumberFormat parsing can stop at a valid prefix: require full consumption. BigDecimal exact text differs from first rounding through double. | [D44](#source-d44), [D45](#source-d45), [D46](#source-d46), [D47](#source-d47), [D43](#source-d43) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | partial | Collator.getInstance(Locale) supplies linguistic ordering with strength/decomposition controls, distinct from literal UTF-16 ordering. Oracle JDK25 uses CLDR47 for many services but explicitly not Collator; the inspected contracts do not pin a Collator data revision. Locale name alone is insufficient for reproducible persisted sort keys. | [D38](#source-d38), [D39](#source-d39) |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | standard_library | Named Charset decoder/encoder instances expose malformed/unmappable REPORT, REPLACE or IGNORE; fresh instances default REPORT. Convenience String charset conversions can replace instead, so the policy must be chosen explicitly. Available encodings/providers and streaming buffer boundaries remain API/runtime scoped. | [D33](#source-d33), [D34](#source-d34), [S10](../profiles/java.md#source-s10) |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | standard_library | JDK25 HexFormat validates hexadecimal byte pairs and configured separators. Base64 basic/URL decoders reject nonalphabet data; MIME ignores nonalphabet characters. Decoder accepts omitted final padding, but supplied padding must be valid or decoding fails. These binary encodings do not validate Unicode text; allocated output remains resource-limited. | [D35](#source-d35), [D36](#source-d36), [D37](#source-d37) |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | JLS25 byte/short/int/long are signed two's-complement8/16/32/64-bit types. Arithmetic promotion means a byte/short expression commonly operates as int; source storage width does not itself select an8/16-bit arithmetic operation. | [S1](../profiles/java.md#source-s1), [D5](#source-d5) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | partial | char is unsigned16-bit, but Java25 has no unsigned32/64 primitive types. Integer/Long unsigned parse/render/compare/divide/remainder interpret existing int/long bit patterns; ordinary comparisons/division remain signed unless these APIs are selected. | [S1](../profiles/java.md#source-s1), [D44](#source-d44), [D45](#source-d45) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | standard_library | Math.addExact/subtractExact/multiplyExact and related int/long exact operations detect overflow with ArithmeticException. They are opt-in library calls, not the ordinary operator default; division-by-zero and resource failure are separate contracts. | [D41](#source-d41), [D5](#source-d5) |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | language | JLS25 ordinary int/long addition, subtraction and multiplication retain low-order result bits on overflow, with no overflow exception. Narrow operands first promote; integral division by zero still throws, so wrapping does not mean all integer failure is suppressed. | [D5](#source-d5), [S1](../profiles/java.md#source-s1) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | third_party | Guava33.4.8-jre IntMath.saturatedAdd/Multiply/Pow compute int results clamped to MIN_VALUE/MAX_VALUE on overflow. This is a third-party scalar arithmetic contract, not Java's default operators or applying Math.clamp after an already-wrapped result. | [D48](#source-d48) |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | standard_library | JDK25 BigInteger provides arbitrary-precision immutable integer arithmetic, with size/cost increasing with magnitude. Its mandatory range is finite and implementations may extend it; unsupported magnitudes can throw ArithmeticException and allocation remains bounded by resources. It is not literally unlimited precision. | [D42](#source-d42) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | JLS25 float/double use IEEE754 binary32/binary64 values, including signed zero, infinities, NaNs and subnormals. NaN is unordered and unequal to itself; floating division by zero produces exceptional values rather than integer-style division exceptions. Rounding and overflow are not exact-real arithmetic. | [S1](../profiles/java.md#source-s1), [D5](#source-d5) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | standard_library | BigDecimal uses an arbitrary-precision unscaled integer and32-bit scale. MathContext selects precision and rounding mode; precision0 requests exact arithmetic, and nonterminating exact division (1/3) throws ArithmeticException. Scale/resource limits persist; constructing from double preserves its binary approximation, not an intended decimal literal. | [D43](#source-d43) |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | third_party | Apache Commons Numbers1.3 BigFraction constructs exact BigInteger numerator/nonzero-denominator values and reduces them; zero denominator fails with ArithmeticException. Finite rational value is preserved, not necessarily the original unreduced pair. BigInteger storage/operation costs apply; approximation-from-double constructors are a separate contract. | [D49](#source-d49), [D42](#source-d42) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | third_party | Apache Commons Math3.6.1 Complex provides double real/imaginary values and arithmetic, powers/roots and transcendental operations. Precision is floating, not exact rational/real; its documented NaN/infinity rules include complex division by zero producing NaN rather than an integer exception. | [D50](#source-d50) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | partial | JDK25 jdk.incubator.vector exposes typed lanes, species, masks and vector operations, with species/target choices affecting shape and acceleration. It remains an incubating module rather than a stable portable JavaSE SIMD contract; an operation's presence does not prove a native instruction or speedup. 2026-10-12: still incubating in JDK 27 (twelfth incubator, JEP 537). | [D51](#source-d51), [D233](#source-d233) |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | language | JLS25 int shifts mask the count to low5 bits and long shifts to low6, including negative/excessive counts. >> sign-extends signed operands; >>> zero-fills. Small integer operands promote before shifting; these are masked-count semantics, not count-range errors. | [D5](#source-d5) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | standard_library | Math supplies sqrt/pow/log/trig with per-method accuracy and special-value rules, not a universal correctly-rounded transcendental promise. For example log/cos have ulp bounds, log(0) is negative infinity, negative log inputs are NaN and infinite trig inputs are NaN. Consumer reproducibility needs the exact chosen method/contract. | [D41](#source-d41) |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | standard_library | DoubleSummaryStatistics supplies count, mean, sum and extrema: empty mean is0 and extrema are opposite infinities; NaNs propagate. Summation order is unspecified and compensation is permitted, not guaranteed, so rounding/overflow and input order matter. This establishes a descriptive mean, not a sample/population variance or quantile convention. | [D52](#source-d52) |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | JLS25 lambdas/method references yield functional-interface objects that can be stored, passed and returned; this is target-interface typing, not a universal function type. | [D5](#source-d5), [D53](#source-d53) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | JLS25 lambda expressions define anonymous expression/block bodies. Evaluating the lambda produces a target-interface instance; its body runs on invocation, not creation. | [D5](#source-d5) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Lambdas retain lexical local/parameter values only when final or effectively final and definitely assigned. Captured references do not freeze their objects. | [D5](#source-d5) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | partial | Captured local bindings cannot be reassigned; captured object fields/referents can change through aliases. Such sharing supplies no automatic synchronization: cross-thread access still needs the JLS happens-before discipline. | [D5](#source-d5), [S4](../profiles/java.md#source-s4) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | A returned functional-interface object can retain captured values beyond its defining call. JLS25 allows new or reused implementations, without requiring a particular environment representation or stable lambda identity. | [D5](#source-d5) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | standard_library | Function<T,R> is a typed callable; compose/andThen consume and return functions. Their documented order differs, and a failure in the first computation prevents the later computation and is relayed. | [D53](#source-d53) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | third_party | Vavr0.11.0 documents FunctionN.apply with a leftmost argument prefix producing a lower-arity function; curried() instead returns nested unary functions. Bound objects can remain shared; this is library application, not Java argument-hole syntax. | [D13](#source-d13) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | No consuming callable-type contract was established. JDK Function permits ordinary repeat invocation; inspected Javaflow single-shot continuations instead reject reuse through a runtime flag behind the same public Continuation type. A checker/provider with an explicit type-level invocation rule remains to be inspected. | [D53](#source-d53), [D58](#source-d58) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | tooling | Tascalate Javaflow's instrumented suspendable calls capture stack execution state. Its inspected source offers single-shot runtime rejection or multi-shot stack copies; shared heap is not cloned. Resume context is scoped to that resume, suspension requires an active continuation, and terminate drives finally cleanup. This is provider/tooling scope, not a JVM/JLS guarantee. | [D57](#source-d57), [D58](#source-d58) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | standard_library | Iterator<E> uses hasNext/next; exhausted next throws NoSuchElementException. forEachRemaining follows traversal order when specified and relays callback exceptions. Mutation/removal and concurrent behavior depend on the concrete iterator, not a universal snapshot contract. | [D55](#source-d55) |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | tooling | Tascalate Async/Await documents @async AsyncGenerator bodies suspended at creation and resumed incrementally at yield/next. Bytecode transformation supplies the suspension machinery; JDK Stream.generate alone repeatedly calls a supplier and is not evidence of suspended stack execution. | [D59](#source-d59), [D21](#source-d21) |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | standard_library | JDK25 streams defer intermediate work until terminal traversal, which can short-circuit. They are single-use pipelines, not memoized reusable sequences; even reuse detection is not universally guaranteed. Stateful stages may buffer. | [D21](#source-d21), [D54](#source-d54) |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | third_party | Vavr v0.11.0 For(iterables).yield(f) implements a lazy nested-iteration comprehension; filtered Iterable/Iterator inputs provide selection. This is a fluent library form, not Java syntax or an integrated where clause. Construction can inspect upstream hasNext, so not every side effect waits for next(). | [D60](#source-d60), [D61](#source-d61) |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | tooling | Tascalate AsyncGenerator.next returns CompletionStage<T>, or null at completion; advancement/await can suspend in supported async/suspendable callers. Generators are single-execution-context objects, not thread-safe by default. This instrumented provider contract does not establish language-wide cancellation or concurrent-next safety. | [D59](#source-d59) |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | partial | Enhanced-for expands to Iterator traversal without automatic close. Resource-backed streams require explicit close or try-with-resources even after short circuit/failure. BaseStream runs all registered close handlers in order, relaying the first failure and suppressing later ones. Provider generators likewise require their documented resource scope; abandonment is not cleanup. | [S3](../profiles/java.md#source-s3), [D55](#source-d55), [D21](#source-d21), [D56](#source-d56), [D59](#source-d59) |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | partial | JDK25 documents fusion of stateless pipeline stages into one traversal, unlike buffering stateful stages. This is not a guarantee that every intermediate Stream object/allocation disappears, nor that callbacks execute: optimization may elide stages when the result is unchanged. | [D54](#source-d54) |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | standard_library | Stream.map is lazy and returns a pipeline, not an eagerly allocated result collection. Ordered sources preserve result encounter order, not parallel callback timing/order. Callbacks must be non-interfering/stateless; terminal optimization may skip them. Materialization and its allocation are separate operations. | [D21](#source-d21), [D54](#source-d54) |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | standard_library | Stream.filter lazily selects elements, retaining encounter order when present. It does not impose an order on parallel predicate execution, and short circuit/elision may avoid evaluations. Stateful interference is outside the required callback contract. | [D21](#source-d21), [D54](#source-d54) |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | standard_library | Stream.reduce with identity yields that identity for empty input; unseeded reduction yields Optional.empty. The specified sequential-equivalent accumulation is not a strict left-fold execution guarantee: associative operations may be reassociated in parallel; three-argument reduction also requires a compatible combiner. | [D21](#source-d21), [D54](#source-d54) |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | absent | JLS25 invocation grammar supplies positional expressions, not parameter-name arguments. This is a language-syntax conclusion, not absence of builders or options-record APIs. | [D5](#source-d5) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | absent | JLS25 formal-parameter grammar has no default initializer/omission facility. Overloaded forwarding methods can select values when their bodies run, but are distinct calls, not declaration-bound optional arguments. | [S2](../profiles/java.md#source-s2) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | language | JLS25 permits one final T... parameter, whose declared type is T[]. Expanded calls convert trailing arguments to the element type and construct an array; a compatible existing array can use fixed-arity invocation. Argument expressions evaluate left-to-right; non-reifiable generic varargs carry heap-pollution warnings. | [S2](../profiles/java.md#source-s2), [D5](#source-d5) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | partial | A compatible array can supply the final varargs parameter directly, preserving the array reference. JLS25 does not provide general sequence/tuple-to-positional-argument unpacking; expanded calls instead build the varargs array from written arguments. | [S2](../profiles/java.md#source-s2), [D5](#source-d5) |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | absent | JLS25 declaration and invocation grammars have no parameter modifier requiring callers to name an argument. Parameters remain positional, including the final varargs array. | [S2](../profiles/java.md#source-s2), [D5](#source-d5) |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | third_party | Vavr v0.11.0 Iterator.unzip/unzip3 return tuples of two/three result iterators, providing a concrete aggregate multiple-result convention. Tuple1 through Tuple8 are immutable heterogeneous containers. These remain single returned objects, not independent return slots or Java tuple-return syntax. | [D13](#source-d13), [D61](#source-d61) |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | language | JLS25 class bodies declare instance/static fields and methods; class instances combine state with behavior. Abstract classes cannot be directly instantiated. | [S2](../profiles/java.md#source-s2) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | JLS25 constructor chaining, field/instance initializers and constructor prologue/epilogue control initialization. Abrupt completion propagates and stops later steps; construction is not transactional rollback of earlier effects. Overridden methods can run before initialization finishes. | [S2](../profiles/java.md#source-s2), [D63](#source-d63) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | private fields are inaccessible to ordinary client source outside the enclosing top-level type; package/protected/public and module accessibility add distinct boundaries. This is access control, not deep immutability. | [D3](#source-d3), [S2](../profiles/java.md#source-s2) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | language | Private representation fields/constructors and an accessible interface let clients use abstract operations without direct representation construction. ServiceLoader documents encapsulated provider modules. Reflection/open-module authority is a separate boundary. | [D3](#source-d3), [S2](../profiles/java.md#source-s2), [D70](#source-d70) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | partial | Primitive assignment/passing copies independent primitive values; copying a class/array reference preserves aliases, not an independent object. Records remain reference objects: final components do not deep-copy their referents. 2026-10-12: JEP 401 value classes (identity-free objects whose == compares fields) are a preview proposal not included in JDK 26 or 27. | [S1](../profiles/java.md#source-s1), [D12](#source-d12), [D237](#source-d237), [D233](#source-d233) |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | language | Reference == tests the same object or two nulls; equals may implement content equality. Equal contents therefore need not imply identity; primitive == is value comparison. | [S1](../profiles/java.md#source-s1), [D5](#source-d5) |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | language | Fields can contain primitive values or references to other objects/arrays, without inheriting their classes. Referenced components can be shared; containment alone imposes neither exclusive ownership nor deep copying. | [S1](../profiles/java.md#source-s1), [S2](../profiles/java.md#source-s2) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Instance methods have this and may be invoked through a receiver or unqualified in an instance context. Static methods have no instance receiver; an explicit receiver parameter is an annotation site, not an extra call argument. | [S2](../profiles/java.md#source-s2), [D5](#source-d5) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | tooling | Manifold's external javac plugin supplies @var/@val properties: field-like reads/writes call accessors, including custom computed getters/setters. Stock JLS field access is not this property rewrite; modifier/accessor rules belong to the plugin. | [D66](#source-d66), [D5](#source-d5) |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | tooling | Manifold @Extension static methods with @This receiver add call syntax outside the class. Binding is static; matching real class members win. This is compiler-plugin behavior, not JLS25 member extension. | [D65](#source-d65) |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | tooling | Manifold rewrites supported operators to named methods such as plus, with method overload selection. Stock JLS25 operator behavior is predefined; this external plugin does not establish algebraic laws. | [D65](#source-d65), [D5](#source-d5) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | language | JLS25 selects a signature at compile time through strict, loose and variable-arity applicability phases and most-specific rules; ambiguity is an error. Runtime receiver overriding does not redo overload selection. | [D5](#source-d5) |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | tooling | Historical MultiJava mjc 1.3.2 documents symmetric dispatch on multiple runtime argument types. Its author qualifies execution on JDK1.5 but not Java5 source syntax; this is not evidence of Java25 tool compatibility or stock-Java multimethods. | [D67](#source-d67), [D5](#source-d5) |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | tooling | Manifold maps a[b] and a[b]=c to get/set methods, with required compatible get/set result types; assignment yields c. Stock JLS array indexing does not grant arbitrary classes this syntax. | [D65](#source-d65), [D5](#source-d5) |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Nominal interfaces declare required methods separately from implementations; an implementing class must satisfy inherited abstract obligations or remain abstract. Matching members alone do not establish JLS interface membership. | [D62](#source-d62), [S2](../profiles/java.md#source-s2) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | tooling | Manifold @Structural interfaces accept matching members without an implements declaration, including a documented cast/adaptation route. This is a marked-interface compiler extension, not general JLS structural typing. | [D65](#source-d65), [D62](#source-d62) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | language | JLS25 default interface methods supply instance bodies inherited by implementors. More-specific overrides and class methods resolve eligible inheritance; unresolved conflicting defaults require an explicit override. | [D62](#source-d62), [S2](../profiles/java.md#source-s2) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | tooling | Manifold extension classes can attach preexisting classes to @Structural interfaces through implements on the extension. Scope is marked structural interfaces; it does not make arbitrary nominal JLS interfaces globally retroactive or prove unique extension selection. | [D65](#source-d65) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | partial | Bounded type parameters expose required operations; explicit Comparator<T> values supply dictionary-like comparison evidence, including comparators for existing types. This is nominal bounds plus caller-supplied strategies, not compiler-inferred globally coherent type-class instances. | [S1](../profiles/java.md#source-s1), [D16](#source-d16) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | language | JLS override-equivalent signatures, return compatibility and most-specific interface inheritance constrain conflicting implementations; ambiguous defaults are rejected. Multiple objects may implement the same interface, and callers can choose different Comparator witnesses: no global unique instance is implied. | [S2](../profiles/java.md#source-s2), [D62](#source-d62), [D16](#source-d16) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | tooling | OpenJML's author tutorial checks inherited JML interface postconditions and class invariants using ESC; subtype implementations inherit obligations. Proof depends on supplied specifications/checker scope, not Java signatures alone; the tutorial is not a Java25 binary qualification. | [D68](#source-d68) |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | After static signature selection, eligible instance calls select the overriding implementation using the receiver's runtime class. Static/private/super call modes have different rules; type checking does not prove the method's semantic laws. | [D5](#source-d5), [S2](../profiles/java.md#source-s2) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | language | Different implementing classes can be stored and invoked through one interface type, hiding concrete implementation details. This usable abstraction is distinct from generic erasure: most generic argument identities are unavailable to runtime checks. | [S1](../profiles/java.md#source-s1), [D62](#source-d62), [D5](#source-d5) |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | platform_api | JDK25 ClassLoader.defineClass loads binary classes; ServiceLoader locates separately deployed providers on demand at an application's choosing. Linking/initialization or provider construction can fail; discovery is neither trusted-code isolation nor guaranteed provider availability. | [D63](#source-d63), [D70](#source-d70) |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | partial | JLS25 defines binary forms and specified changes that preserve linkage of existing application binaries; ServiceLoader supplies a service boundary. This does not promise arbitrary plugin-version compatibility, behavioral compatibility, or compatibility among Java SE releases; the host must define its version/lifecycle contract. | [D64](#source-d64), [D70](#source-d70) |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | language | instanceof can test runtime compatibility; reference casts check and throw ClassCastException on incompatible non-null objects. Null casts remain null. Erasure limits checks of non-reifiable generic arguments; raw/unchecked routes do not prove them. | [D5](#source-d5), [S1](../profiles/java.md#source-s1) |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | platform_api | JDK25 Instrumentation redefinition is optional and capability/agent gated. Active frames continue old bytecode, new calls use new definitions; initializers are not rerun and existing instance/static state remains. Only supported changes are allowed: this is not arbitrary frame/state migration. | [D69](#source-d69) |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | language | Each class except Object has one direct superclass and inherits eligible implementation members; constructors and private members are not inherited. It may separately implement multiple interfaces. | [S2](../profiles/java.md#source-s2) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | partial | Multiple interfaces can contribute default behavior, with most-specific/class precedence and conflict errors. Java still permits only one class superclass: multiple independently inherited class representations are not supplied. | [S2](../profiles/java.md#source-s2), [D62](#source-d62) |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | language | Instance overrides require compatible signatures and return-type substitutability, cannot reduce access or widen checked exceptions, and cannot override final methods. Static hiding and private declarations are not virtual overriding; unchecked generic migration has warning-qualified exceptions. | [S2](../profiles/java.md#source-s2) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | partial | Default interfaces compose reusable behavior across unrelated implementing classes; conflicts need explicit resolution. Interfaces cannot contribute per-instance fields or constructors, so this is restricted behavior reuse, not arbitrary stateful class mixins. | [D62](#source-d62), [S2](../profiles/java.md#source-s2) |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | standard_library | JDK25 Proxy forwards interface invocations to a separate InvocationHandler with method and argument metadata. Duplicate signatures use the foremost interface's Method; exceptions/results obey proxy rules. Target forwarding policy remains the handler's responsibility. | [D71](#source-d71) |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | language | sealed/permits restrict direct subclasses/implementors, with same-module or unnamed-module same-package constraints. Permitted subtypes must close or explicitly reopen extension; a non-sealed branch prevents treating all descendants as a finite closed set. | [S2](../profiles/java.md#source-s2), [D62](#source-d62) |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Java25 generic classes/interfaces declare type parameters; each parameterization shares the declaration's runtime class, rather than creating a new runtime class. | [S2](../profiles/java.md#source-s2) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Methods and constructors can declare their own type parameters, independently of class parameters; method signatures retain explicit declarations. | [S2](../profiles/java.md#source-s2) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | Local var infers an initializer type, not a dynamic slot; null-only and untargeted lambda initializers fail. Invocation/diamond inference uses argument and target constraints. | [S3](../profiles/java.md#source-s3), [D72](#source-d72) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | absent | JLS25 inference instantiates declared generic signatures; it does not infer polymorphic definitions or principal types across methods. The reduction algorithm is explicitly incomplete. | [D72](#source-d72), [S2](../profiles/java.md#source-s2) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Type-variable bounds constrain available members through a class/type-variable bound and additional interfaces; these are type relations, not behavioral-law proofs. | [S1](../profiles/java.md#source-s1) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | absent | JLS25 generic arguments are reference types or wildcards, not values; array length is not a type argument. | [S1](../profiles/java.md#source-s1) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | language | Generic instantiations are invariant; extends/super wildcards provide use-site containment/subtyping, not declaration-site in/out variance. | [S1](../profiles/java.md#source-s1) |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | absent | 2026-10-12 correction (was unknown because the JEP routes were inaccessible): JLS 25 erasure shares one runtime class per generic declaration, and JEP 218 (specialization over primitive types) is still a Candidate with no release. JIT inlining or type profiling is an unguaranteed implementation optimization, not a language specialization contract. | [S1](../profiles/java.md#source-s1), [S2](../profiles/java.md#source-s2), [D236](#source-d236) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | language | Declaration/module/binary-name identity distinguishes equal-shaped classes; runtime loader identity can distinguish even identically named declarations. | [S1](../profiles/java.md#source-s1) |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | partial | Lambda/method-reference compatibility checks a target functional descriptor; existing objects do not acquire unrelated interfaces merely by matching members. This is target conversion, not general structural object subtyping. | [D5](#source-d5), [D62](#source-d62), [D78](#source-d78) |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | partial | Multi-catch accepts unrelated Throwable alternatives joined by \|; the variable's declared type is their least upper bound. This is not a general union declaration. | [S3](../profiles/java.md#source-s3) |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | language | Intersection types combine simultaneous bounds; they arise in bounds, casts, capture and inference, with erasure-distinctness/member-consistency restrictions. | [S1](../profiles/java.md#source-s1), [D78](#source-d78) |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | tooling | Checker Framework4.3.0 Nullness Checker distinguishes NonNull/Nullable. Guarantees require checked code and appropriate soundness settings; unchecked libraries, suppressions and default unsound assumptions are explicit trust boundaries. | [D74](#source-d74) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | language | Type patterns introduce a refined binding only where matching is established by flow-sensitive scope; the original variable is not globally retyped. | [D3](#source-d3), [S3](../profiles/java.md#source-s3) |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | absent | JLS25 expressions remain statically typed. Raw generic conversions may issue unchecked warnings and defer cast failure, but do not create a dynamic-language region. | [D78](#source-d78), [S1](../profiles/java.md#source-s1) |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | unknown | JLS nominal members/wildcards and HighJ constructor encodings do not establish open field/variant rows with remainder preservation. A documented row-specific extension remains unidentified. | [S1](../profiles/java.md#source-s1), [D75](#source-d75) |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | absent | JLS25 interface member types are declarations, implicitly static, not abstract type members chosen by each implementor; generic parameters are a different mechanism. | [D62](#source-d62) |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | partial | A sealed generic hierarchy can restrict a subclass to one result parameterization; JLS25 exhaustiveness excludes incompatible subclasses. This bounded nominal encoding is not general equality-evidence pattern refinement. | [S3](../profiles/java.md#source-s3) |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | third_party | HighJ encodes higher-kinded type-class abstractions for Java8. Its author marks the project experimental and cast-dependent, with allocation/stack risks; this is not native higher-kinded syntax. | [D75](#source-d75), [D82](#source-d82) |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | language | An interface value can expose a generic function type, retaining polymorphism inside the value. JLS25 permits method-reference implementation of that descriptor, but not a generic lambda. | [D62](#source-d62), [D5](#source-d5) |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | tooling | Checker Framework4.3.0 dependent qualifiers can refer to selected value expressions, such as sequence bounds. Restricted expression support, trusted external annotations and suppressions prevent treating this as unrestricted dependent typing. | [D74](#source-d74) |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | tooling | Checker Framework4.3.0 Value/Index checkers attach checked range/value predicates. Finite value sets widen after ten entries; this is specialized analysis, not arbitrary logical predicates. | [D74](#source-d74) |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | unknown | JLS substitution/capture and HighJ type-constructor encodings were inspected; neither establishes an independently specified user-defined type-function reduction system. Its checking/termination boundary remains unresolved. | [S1](../profiles/java.md#source-s1), [D75](#source-d75) |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | absent | Ordinary Java25 references permit aliases/repeated use. Scribble's linear channel discipline uses runtime guards, so that provider does not supply the requested static exactly-once contract. | [S1](../profiles/java.md#source-s1), [D76](#source-d76) |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | OpenJML checks assertion obligations with an external verifier and permits unchecked assume clauses. An explicit Java proof-term language and documented proof-checking kernel were not established. | [D79](#source-d79), [D80](#source-d80), [D81](#source-d81) |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | tooling | OpenJML loop decreases annotations require a nonnegative decreasing measure; assumptions can invalidate conclusions. This is an external, feature-limited loop-verification route, not Java25-wide totality checking. | [D9](#source-d9), [D80](#source-d80), [D81](#source-d81) |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | tooling | Scribble-Java generates state-specific communication APIs. Java typing checks permitted operations, supplemented by runtime channel-linearity guards; alias misuse is not all statically rejected. | [D76](#source-d76) |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | Java25 packages/imports organize compilation units; named modules declare requires, exports, opens, uses and provides. Imports do not themselves load or initialize classes. | [D73](#source-d73), [D63](#source-d63) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Package/member accessibility and module readability/exports jointly restrict naming; opens grants reflective access, not ordinary compile-time export. | [D73](#source-d73), [D3](#source-d3) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | Qualified package/type names disambiguate imports; named modules add readability boundaries but do not become prefixes in ordinary qualified type names. | [D73](#source-d73), [D3](#source-d3) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | tooling | JDK25 javac resolves dependencies from class files/module paths without their implementation source; binary compatibility rules still constrain later replacements. | [D77](#source-d77), [D64](#source-d64) |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | absent | JPMS declarations have dependency/service directives, not module parameters or functor application. Generic classes and supplied service objects are alternatives, not parameterized JPMS modules. | [D73](#source-d73) |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | partial | Named-module requires cycles fail resolution. Mutually referring classes/packages are different: recursive same-thread class initialization can expose default-initialized fields. | [D73](#source-d73), [D63](#source-d63) |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | partial | Interfaces can declare callable contracts independently and compile to reusable class files. module-info describes module boundaries, not an ML-style complete signature for a separate implementation. | [D62](#source-d62), [D77](#source-d77), [D73](#source-d73) |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | absent | Java25 has no native at-most-once consumption type: ordinary references can be copied and reused. Checker Framework4.3.0 uniqueness annotations constrain alias creation, not a language-wide affine consumption discipline. | [S1](../profiles/java.md#source-s1), [D74](#source-d74) |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | absent | Assignment and argument passing copy reference values; they do not invalidate the old binding. Arena.close invalidates a resource dynamically, not by a consuming move from one variable to another. | [S1](../profiles/java.md#source-s1), [S2](../profiles/java.md#source-s2), [S7](../profiles/java.md#source-s7) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | partial | JDK25 ReentrantReadWriteLock dynamically permits shared readers while excluding cooperating writers. Access is constrained only through that lock protocol; copied references and accesses bypassing it remain possible. | [D96](#source-d96), [S1](../profiles/java.md#source-s1) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | partial | A ReentrantReadWriteLock write lock excludes other cooperating readers/writers; release can be placed in finally. This is dynamic mutual exclusion, not an exclusive-reference type or protection against unguarded aliases. | [D96](#source-d96), [S3](../profiles/java.md#source-s3) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | standard_library | JDK25 Arena-backed segments check scope liveness before access; confined arenas also check thread ownership. References may escape but become unusable after close. Arbitrary native pointers and restricted reinterpretation remain outside those checks. | [S7](../profiles/java.md#source-s7), [D83](#source-d83) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | standard_library | Allocations from a confined/shared Arena share its lifetime and are released on explicit close. Automatic/global arenas have different close disciplines; this is foreign-memory management, not a region type for arbitrary Java objects. | [S7](../profiles/java.md#source-s7) |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | language | Primitive assignment copies a primitive value; reference assignment copies a reference and can alias the same mutable object. Neither operation implicitly deep-copies the object or requires a user-defined Copy capability. | [S1](../profiles/java.md#source-s1) |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | partial | Arguments initialize fresh parameter variables with argument values. A copied object reference allows mutation of that object's state, but rebinding a parameter does not rebind the caller variable; Java has no general ref/out copyback parameter. | [S1](../profiles/java.md#source-s1), [S2](../profiles/java.md#source-s2) |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | tooling | Checker Framework4.3.0 Aliasing Checker qualifies unique expressions and non-leaked parameters. @Unique is disallowed on fields, array elements and type parameters; checker annotations/trusted code do not make ordinary Java references globally exclusive. | [D74](#source-d74) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | partial | Try-with-resources closes initialized AutoCloseable resources on normal or abrupt scope exit. This is explicit lexical resource management, not automatic destruction of every object when references leave scope. | [S3](../profiles/java.md#source-s3), [D63](#source-d63) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | partial | A finally body or registered AutoCloseable resource supplies scope-exit action. Java25 has no independent defer statement; registration follows try-with-resources initialization and its reverse-order close rules. | [S3](../profiles/java.md#source-s3) |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | language | finally executes after normal or abrupt completion of its try/catch path; abrupt completion of finally replaces the pending completion. This is an unwinding rule, not a promise across process termination. | [S3](../profiles/java.md#source-s3) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | language | Try-with-resources pairs successful acquisition with reverse-order close of non-null resources. Failed acquisition still closes earlier resources; a failed close does not prevent closing later resources. | [S3](../profiles/java.md#source-s3) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | language | Try-with-resources retains the primary body/acquisition failure and adds secondary close failures as suppressed exceptions. An ordinary failing finally instead replaces the pending failure/completion. | [S3](../profiles/java.md#source-s3) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | third_party | Reactor Core3.8.7 Mono.usingWhen supplies asynchronous complete/error/cancel cleanup publishers. Normal/error signals wait for cleanup; cleanup failure can override the body result and discard its value. Cancellation uses the configured cleanup path, not general interruption masking. | [D91](#source-d91) |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | partial | Future.cancel(true) only attempts interruption; it does not join cleanup. Java unwinding runs finally when control exits through it, but cleanup may itself block/fail and interruption need not end the computation. No universal cancellation mask is established. | [D90](#source-d90), [S3](../profiles/java.md#source-s3), [D91](#source-d91) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | platform_api | HotSpot JDK25 traces reachable objects and performs generational collection. Collector choice and retained roots affect reclamation; Java does not promise collection at a lexical scope boundary or within a time budget. | [D93](#source-d93), [D94](#source-d94) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | third_party | Netty4.x reference-counted buffers use explicit retain/release; zero count deallocates the resource. Derived buffers can share the parent's counter without incrementing it. Owners must balance transfers/releases; this is not Java heap-wide ARC. | [D92](#source-d92) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | platform_api | HotSpot tracing can reclaim unreachable strongly connected object graphs; internal cycles alone are not roots. Generational collection scope, retained roots and finalization can delay reclamation; this is not a per-cycle prompt-release guarantee. | [D93](#source-d93), [D63](#source-d63) |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | standard_library | java.lang.ref distinguishes weak, soft and phantom reachability. A weak reference does not itself strongly retain its target; clients must handle clearing, and a queue registration does not itself keep the reference object alive. | [D89](#source-d89) |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | partial | JLS25 permits finalization to be disabled and otherwise leaves timing/thread/order unspecified; resurrection is possible. Cleaner instead uses phantom reachability or explicit clean, with at-most-once actions that must not capture the referent; process-exit cleanup is not guaranteed. | [D63](#source-d63), [D88](#source-d88) |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | platform_api | HotSpot offers collector/heap/pause-goal tuning with collector-specific tradeoffs. System.gc is only a best-effort suggestion: neither a reclaimed amount nor a time, or even eventual reclamation, is guaranteed. | [D94](#source-d94), [D95](#source-d95) |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | partial | JNI GetPrimitiveArrayCritical may expose original storage or a copy, valid until release. Its critical region restricts JNI calls and blocking; it does not guarantee the original managed array was pinned. A stable off-heap segment is not managed-object pinning. | [D87](#source-d87), [S7](../profiles/java.md#source-s7) |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | partial | FFM exposes native addresses through MemorySegment and restricted reinterpretation. Incorrect size/lifetime assertions can permit invalid access and memory corruption; ordinary Java references do not provide unchecked pointer arithmetic. | [D83](#source-d83) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | standard_library | MemoryLayout supplies field/group/padding layouts and alignment for foreign memory. structLayout does not silently insert required padding; linker-supported ABI layouts must be chosen explicitly. This does not specify ordinary Java object layout. | [D85](#source-d85), [D84](#source-d84) |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | partial | JDK25 FFM downcall handles describe a target ABI using FunctionDescriptor/layouts; JNI is another native boundary. Foreign symbols do not validate signatures or ownership automatically. Wrong declarations can crash the JVM; cross-target ABI stability is not implied. | [D84](#source-d84), [D87](#source-d87) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | standard_library | Linker.upcallStub exports a MethodHandle through an arena-owned stub. Foreign retained callbacks must stop before arena closure; escaping target exceptions terminate the JVM. Return-address lifetime and matching native signatures remain client obligations. | [D84](#source-d84) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | absent | Java25 has no native inline-assembly construct with operand/register/clobber constraints. A native method or FFM call delegates to separately produced native code; that external compiler's assembly contract is not Java source semantics. | [S2](../profiles/java.md#source-s2), [D84](#source-d84) |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | standard_library | VarHandle provides atomic updates/CAS plus plain, opaque, acquire/release and volatile access modes. Volatile accesses are totally ordered; weaker modes differ. Supported modes depend on handle/type, weak CAS may fail spuriously, and lock-freedom is not generally promised. | [D86](#source-d86) |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | JLS volatile and VarHandle establish inter-thread ordering, not a demonstrated device-register/MMIO contract. Inspected JLS17 plus FFM/VarHandle leave device widths, bus barriers and side effects unresolved. B7 must use a target-qualified native provider until its contract is checked. | [S4](../profiles/java.md#source-s4), [D83](#source-d83), [D86](#source-d86) |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | GraalVM Native Image still includes runtime parts and targets an OS/architecture. JNode documents a Java VM/OS kernel, but inspection did not establish Java25 subset/target qualification. Check a named JNode release/boot contract before treating B9/native consumers as freestanding. | [D97](#source-d97), [D98](#source-d98) |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | platform_api | JDK25 FFM labels restricted methods and requires native-access enablement; these identify unsafe linkage/reinterpretation boundaries. Arena checks cover managed segment access, not arbitrary native code or forged size/lifetime assertions. | [D83](#source-d83), [D84](#source-d84) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | standard_library | JDK 25 Optional<T> separates present non-null values from empty. isPresent/isEmpty, mapping and orElse-style operations handle absence; get on empty throws NoSuchElementException. The wrapper itself can still be null, so this is a library alternative, not mandatory exhaustiveness. | [D100](#source-d100) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | third_party | Vavr 0.11.0 Either<L,R> represents typed alternatives; the convention is Left failure and Right success. This is an explicit library value, not Java checked-exception syntax, and callers can still throw outside it. | [D101](#source-d101) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | JLS 25 throw/try/catch propagates Throwable to a matching enclosing handler and unwinds intervening execution. finally and try-with-resources govern cleanup; this transfer does not resume the throwing expression or roll back prior side effects. | [D99](#source-d99), [S3](../profiles/java.md#source-s3) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | language | JLS 25 checks propagated checked exception classes against catch handlers and throws declarations, including overriding restrictions. RuntimeException and Error subclasses are unchecked; declarations do not enumerate every possible failure. | [D99](#source-d99), [S2](../profiles/java.md#source-s2) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | third_party | Vavr 0.11.0 Either.flatMap forwards Left unchanged and invokes the mapper only for Right. Failure forwarding is a right-biased library combinator; unchecked exceptions from the mapper remain ordinary Java exceptions. | [D101](#source-d101) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | standard_library | JDK 25 Runtime.halt terminates the JVM without the normal shutdown sequence; termination prevents further Java execution, including finally. Throwable/Error, by contrast, use exception propagation and are not intrinsically uncatchable process-abort signals. | [D102](#source-d102), [D99](#source-d99) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | JLS throw/catch unwinds rather than resuming the failed expression. Function callbacks and Javaflow suspend/continueWith provide primitives, but the inspected material does not establish a concrete failure-site protocol offering selectable retry/use-value recovery continuations. Targeted restart-library routes identified Clojure providers, not a qualified Java construction. This is an investigated gap, not ecosystem-wide absence; inspect a named Java protocol's handler selection, continuation lifetime, repeated invocation and cleanup before relying on it. | [D53](#source-d53), [D99](#source-d99), [D58](#source-d58) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | standard_library | Throwable stores an optional cause chain and separate suppressed failures. Wrapping preserves causes only when supplied; suppression can be disabled. These structured objects do not automatically reconstruct omitted causal information. | [D103](#source-d103) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | tooling | OpenJML checks requires/ensures obligations at calls and returns through its verification model. Java assert is only an optionally enabled runtime predicate. Proof remains conditional on specifications, modeled features and trusted assumptions, not all real-world behavior. | [D104](#source-d104), [D105](#source-d105), [D80](#source-d80), [S3](../profiles/java.md#source-s3) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | tooling | OpenJML class invariants and specification inheritance constrain modeled object states at specified method boundaries; helper methods have different invariant obligations. This is an opted-in verifier contract, not an always-enforced property of every Java object. | [D68](#source-d68) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | partial | JLS 25 throws constrains checked exceptional effects, while OpenJML frame/purity specifications can constrain modeled heap modification. Neither is a general Java effect row covering all I/O, mutation, unchecked exceptions and foreign operations. | [D99](#source-d99), [D106](#source-d106) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | partial | JLS 25 permits a type variable E extends Exception in throws E; a generic forwarding method can preserve a callback's checked-exception family. This abstracts that exceptional effect only, not a general caller I/O or mutation effect set. | [S2](../profiles/java.md#source-s2), [D99](#source-d99) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | constructible | Tascalate Javaflow permits an instrumented computation to suspend with an operation value and receive a driver-supplied result on resumption. An interpreter loop can build handlers on that protocol. Single-shot versus multi-shot continuation rules are provider choices; no JLS checked effect row or automatic heap rollback follows. | [D57](#source-d57), [D58](#source-d58) |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | standard_library | JDK 25 MethodHandles.Lookup embodies creation-time member-access authority; a resulting method handle can be delegated and invoked without repeating those access checks. Possession controls that operation, but unrelated Java ambient APIs and leaked handles do not disappear. | [D107](#source-d107) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | tooling | OpenJML distinguishes pure, spec_pure, strictly_pure and no_state: allowed allocation and heap dependence differ. Verification constrains modeled calls and assignments; specification assumptions and unmodeled/trusted code remain boundaries. A pure annotation is not a language-wide prohibition on effects. | [D106](#source-d106), [D80](#source-d80) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | partial | The Jif 3.1-era Java extension adds confidentiality/integrity labels, checks allowed information flows, and translates accepted programs to Java with a runtime library. Its authority/downgrading policy and trusted compiler/runtime are boundaries; this is not ordinary JLS 25 checking. | [D108](#source-d108) |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | tooling | OpenJML translates annotated Java obligations to automated verification; requires/ensures/invariants describe the modeled property. assume clauses are accepted hypotheses, not proved facts, so inconsistent assumptions can make later obligations vacuous. A successful proof is conditional on that model and toolchain. | [D104](#source-d104), [D105](#source-d105), [D80](#source-d80) |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | tooling | Tascalate Async/Await's inspected1.5.0 dependency example supplies @async and await(CompletionStage) through bytecode/continuation transformation. These are documented Java-source library/tooling constructs, not JLS async keywords or an automatic cancellation/rollback guarantee. | [D59](#source-d59) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | standard_library | JDK 25 Future and CompletableFuture represent pending, successful, exceptional or cancelled outcomes. CompletionStage composition can arrange dependent work; a future value alone creates no parent-owned task scope or guarantee that the underlying computation stops. | [D90](#source-d90), [D109](#source-d109) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | partial | JDK 25 preview StructuredTaskScope binds forked threads to an owner scope: join is required and close waits for unfinished children. Default joining cancels siblings on failure; alternative joiners change policy. Preview enablement is required, and an uncooperative child can prevent close from finishing. 2026-10-12: StructuredTaskScope remains preview in JDK 26 (sixth) and JDK 27 (seventh preview, JEP 533). | [S5](../profiles/java.md#source-s5), [D234](#source-d234), [D233](#source-d233) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | standard_library | Future.cancel may attempt interruption; CompletableFuture.cancel instead completes exceptionally and its mayInterruptIfRunning argument has no effect. Structured scopes request child cancellation via interruption. Observation is cooperative, not forced cleanup completion or reversal of committed effects. | [D90](#source-d90), [D109](#source-d109), [S5](../profiles/java.md#source-s5) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | standard_library | JDK 25 Future timed get bounds the wait, not the computation. Preview StructuredTaskScope timeout cancels the scope and makes join fail, but subsequent close still waits for children to finish. Thus a deadline is not a hard bound on resource-scope exit. | [D90](#source-d90), [S5](../profiles/java.md#source-s5) |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | standard_library | JDK 25 ScopedValue provides dynamically scoped bindings inherited by structured child threads. Cross-thread values must be immutable or externally synchronized; binding isolation does not deep-copy a mutable referent. Arbitrary executor submissions are not thereby guaranteed structured-context inheritance. 2026-10-12: JEP 506 confirms ScopedValue was finalized in JDK 25. | [D110](#source-d110), [S5](../profiles/java.md#source-s5), [D235](#source-d235) |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | tooling | Tascalate Javaflow suspends/resumes separately represented computations and preserves instrumented stack state; single-shot and copied multi-shot forms differ. Heap objects remain shared, and uninstrumented frames are not a general capture guarantee. This is a provider continuation mechanism, not JVM language coroutines. | [D57](#source-d57), [D58](#source-d58) |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | standard_library | JDK 25 Flow.Subscription.request controls additional onNext demand; nonpositive requests signal error. A bounded BlockingQueue.put waits for space instead of accepting unlimited items. Backpressure depends on using those contracts, not merely returning a Future or choosing an unbounded queue. | [D111](#source-d111), [D113](#source-d113) |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | JDK 25 Thread exposes platform and virtual threads in one JVM address space; virtual threads are scheduled by the runtime and are not necessarily dedicated OS threads. Shared-memory visibility and synchronization obey the JLS memory model, not sequential consistency for every racy program. | [D112](#source-d112), [S4](../profiles/java.md#source-s4) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | standard_library | BlockingQueue<E> supplies thread-safe typed transfer with blocking, timed, exceptional or special-value operations. It rejects null and has no intrinsic end-of-stream/close operation. Generic typing does not transfer ownership or make a mutable message safe after publication. | [D113](#source-d113) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | third_party | Akka Typed 2.10.23 supplies actor references, queued messages and state encapsulated by behavior. Sequential actor processing is a provider discipline; leaking mutable state or sharing mutable message objects is outside its isolation model. | [D114](#source-d114), [S9](../profiles/java.md#source-s9) |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | partial | JDK 25 confined Arena segments permit access only by the owner thread and reject wrong-thread use/closure. This enforces a foreign-memory region boundary, not confinement of every reachable Java heap object; shared arenas and native access require separate synchronization discipline. | [S7](../profiles/java.md#source-s7) |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | language | JLS 25 synchronized monitors provide reentrant mutual exclusion; wait releases and then reacquires that monitor, while notify/notifyAll select waiting threads without fairness guarantees. Spurious wakeups require condition loops; waiting does not release unrelated held locks. | [S4](../profiles/java.md#source-s4) |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | tooling | Checker Framework 4.3.0 Lock Checker verifies that annotated guarded accesses hold their stated lock, including aliases. A race-free subset requires complete, correct guarding and checked/trusted boundaries; missing annotations default to unguarded, and the checker does not prove all concurrency properties. | [D74](#source-d74) |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | third_party | Multiverse exposes Java transactional references and atomic blocks. The inspected GPars 1.2.1 integration specifies optimistic conflict rollback/retry and configurable retry limits. Only participating transactional data is covered; external I/O is not undone and retry bodies must tolerate repeated evaluation. | [D116](#source-d116), [D117](#source-d117) |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | standard_library | JDK 25 parallel streams execute aggregate pipelines in parallel mode. Behavioral functions must obey non-interference and applicable statelessness/associativity rules; ordering and explicitly nondeterministic operations differ. The API promises neither speedup nor serial callback timing. | [D54](#source-d54) |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | third_party | Akka 2.10.23 supports remote actor messaging; ordinary tell/ask transport has at-most-once delivery and ordering per sender-receiver pair, not guaranteed delivery or business completion. Retry/acknowledgment protocols must address duplicate effects and node/network failure separately. | [D115](#source-d115) |

## F27

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F27.supervision](../detail-features/f27.md#f27supervision) Supervision trees | third_party | Akka Typed 2.10.23 wraps behavior with failure-specific supervision. Unsupervised failures stop the actor; restart reinstalls behavior and normally stops children, with configurable exceptions. Restart is a recovery relationship, not transaction rollback or replay of the failed message. | [S9](../profiles/java.md#source-s9) |
| [F27.restart_policy](../detail-features/f27.md#f27restart_policy) Bounded restart policies | third_party | Akka Typed 2.10.23 restart strategies can bound retries within a time window; nested supervision can route failure upward. PreRestart differs from PostStop cleanup, and child-stop policy is configurable. Rate limits and lifecycle hooks do not prove recovery will converge. | [S9](../profiles/java.md#source-s9) |
| [F27.durable_workflow](../detail-features/f27.md#f27durable_workflow) Durable workflows | third_party | Temporal's Java SDK plus service persistence reconstructs workflow progress from recorded Event History after worker failure. Durability depends on retaining the service's authoritative history and compatible workflow code, not preservation of the Java process stack or arbitrary external effects. | [D118](#source-d118), [D119](#source-d119) |
| [F27.deterministic_replay](../detail-features/f27.md#f27deterministic_replay) Deterministic recovery replay | third_party | Temporal Java replay checks generated commands against history; external I/O belongs in Activities, not replayed workflow code. getVersion records branch markers and worker versioning can retain compatible code. An incompatible command sequence fails replay rather than silently migrating live frames. | [D119](#source-d119), [D120](#source-d120) |
| [F27.idempotency](../detail-features/f27.md#f27idempotency) Idempotent operation support | partial | Temporal enforces one open Workflow ID per active Namespace; Reject Duplicate also rejects retained closed IDs within retention. This is enforced start identity, not universal exactly-once Activity side effects. Default closed-ID reuse permits duplicates, and expired history weakens deduplication. | [D121](#source-d121) |
| [F27.state_migration](../detail-features/f27.md#f27state_migration) Live state migration | third_party | Akka 2.10.23 EventAdapter converts journal representations into current event forms during replay. This enables explicit persistent-state evolution, not automatic transformation of arbitrary running Java frames; adapter correctness, serializer compatibility and retained events remain application responsibilities. | [D122](#source-d122) |
| [F27.self_stabilization](../detail-features/f27.md#f27self_stabilization) Proved self stabilization | unknown | The inspected Akka supervision and Temporal durable replay routes define restart/history recovery, but establish no closure-and-convergence proof from a stated corrupt-state set. A proved protocol with an explicit fault model and implementation refinement is still needed; retries alone cannot justify convergence. | [S9](../profiles/java.md#source-s9), [D118](#source-d118) |
| [F27.reconciliation](../detail-features/f27.md#f27reconciliation) Derived state reconciliation | partial | Akka event-sourced recovery reconstructs state from journal events and an eligible snapshot; sequence/writer replay filtering can expose specified corrupt histories. This is bounded journal-derived recovery, not general semantic detection of every stale external view or repair of a false authoritative log. | [D122](#source-d122) |

## F28

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | language | JLS25 15.29 evaluates the enumerated primitive/String constant-expression forms at compile time. Calls are not on that list, and an expression that completes abruptly is not a constant expression; a final runtime reference is not thereby a compile-time value. | [D5](#source-d5) |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | tooling | External Java Comment Preprocessor 7.3.0 expands /*$...$*/ values and comment directives such as #include before javac. Its author example substitutes a generated greeting and loop counter. This requires an added preprocessing step, not a Java25 language macro facility. | [D125](#source-d125) |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | unknown | JDK25 Processor/Filer generates named source files and JCP7.3.0 substitutes text; neither inspected contract establishes automatic capture-avoiding binding identities. A targeted Java hygienic-macro provider search did not yield an inspected guarantee. B9 must retain explicit name checks; reopen with a concrete provider and nested same-name expansion witness, not merely generated code. | [D123](#source-d123), [D124](#source-d124), [D125](#source-d125) |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | tooling | JDK25 annotation processors inspect compiler element/type models and generate source/class/resource files through Filer. Generated source is processed in later rounds; each output path can be created only once per run. This is a compiler extension pipeline, not arbitrary rewriting of existing source syntax or automatic hygiene. | [D123](#source-d123), [D124](#source-d124) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | tooling | Google AutoValue separately installs an annotation processor: its documented @AutoValue abstract Animal getters drive the generated AutoValue_Animal implementation used by the factory. The rolling Java8+ guide demonstrates this specific value-class derivation, not implementation synthesis for arbitrary interfaces or behavioral laws. | [D126](#source-d126) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | partial | JDK25 JavaCompiler documents JavaSourceFromString plus later compilation tasks with JLS checking. This provides a generated-source stage whose types/bindings are checked when that stage compiles, not typed quotation guaranteed while compiling the generator. Babylon code reflection is a separate research JDK/module, not established released Java25 staging support here. | [D127](#source-d127), [D152](#source-d152) |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | partial | javac25 -J forwards VM options such as -Xmx, imposing a compiler-process heap ceiling. That is enforceable resource exhaustion, not an expansion-step budget, termination proof, wall-clock limit or bound on total native/process memory. Annotation-processing rounds do not by themselves supply such fuel. | [D77](#source-d77), [D129](#source-d129), [D123](#source-d123) |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | partial | Host BuildKit RUN --network=none can deny external network to a compiler/plugin step. Java25 SecurityManager no longer supplies a security-policy boundary; file/process restrictions require separate host policy. | [D131](#source-d131), [D130](#source-d130) |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | tooling | JCP7.3.0 documents #if/#else/#endif and configured variables selecting emitted Java source before javac, including a conditional greeting example. This is external build-time preprocessing; an ordinary Java if over a constant is a different mechanism and does not replace arbitrary declaration selection. | [D125](#source-d125) |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | standard_library | Java25 Class exposes runtime class metadata, fields/methods/constructors and annotation queries. Looking up a member is distinct from permission to invoke/access it; hidden classes are not discoverable by Class.forName, and reflection is not recovery of erased generic runtime arguments or source bodies. | [D132](#source-d132) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | language | JLS25 9.6/9.7 defines structured annotation interfaces and annotation use on declarations/types. Retention controls availability: default CLASS is not runtime reflection retention; RUNTIME makes applicable retained annotations reflectively available. Declaration annotations on locals/lambda parameters have specific non-retention exceptions. This corrects the inherited library-only label. | [D62](#source-d62) |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | standard_library | The Java25 javax.tools JavaCompiler API compiles runtime-provided source, including its documented string-backed file object. ToolProvider can return null when no compiler is supplied (the JDK implementation needs jdk.compiler). Compilation/execution is not an untrusted-code sandbox: Java25 removed SecurityManager policy enforcement; authority remains that of the configured host process. | [D127](#source-d127), [D128](#source-d128), [D130](#source-d130) |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | standard_library | Java25 Class member lookup accepts runtime String names and returns reflective Field/Method descriptors. This establishes runtime-determined names over an existing class shape; it does not add fields to an existing object, relax member access rules, or provide an open object-property dictionary. | [D132](#source-d132) |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | standard_library | Java25 object serialization defines serializable fields by the class contract, with serialPersistentFields/transient and named/type PutField/GetField access. Custom writeObject/readObject can change representation; enums serialize names and records use component/canonical-constructor rules. This is that serialization protocol, not a universal cross-language schema or safe deserialization of untrusted bytes. | [D133](#source-d133) |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | standard_library | Java25 StackWalker walks the current thread with configurable class references and hidden/reflection-frame visibility. Throwable.getStackTrace separately permits VM-omitted frames or even an empty trace. These are documented logical stack views, not guaranteed reconstruction of every optimized physical frame or local variable. | [D134](#source-d134), [D103](#source-d103) |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | partial | JDK25 JShell keeps RECOVERABLE_DEFINED declarations with a valid signature visible while their bodies contain unresolved references, and reports dependency feedback; executing such a body throws UnresolvedReferenceException. Invalid signatures can be RECOVERABLE_NOT_DEFINED instead. This is a restricted interactive missing-body/dependency workflow, not general typed expression holes or execution through holes. | [D135](#source-d135), [D151](#source-d151) |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | Java 25 Files creates, opens, copies, moves, deletes and inspects files/directories through a filesystem provider under process/OS authority. Access prechecks can become stale; paths do not confer capabilities. | [D153](#source-d153) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | standard_library | Java 25 ProcessBuilder starts OS commands with explicit environment, directory and redirects; Process waits, observes exit and destroys. Launch can fail with IOException or unsupported-platform behavior. Destruction policy is implementation-dependent; even destroyForcibly need not complete synchronously. | [D161](#source-d161), [D160](#source-d160) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | standard_library | Java 25 java.net supplies TCP Socket/ServerSocket and DatagramSocket transports. Bind/connect permissions, addressing and I/O failures remain host-network concerns, not language-level authority or delivery guarantees. | [D162](#source-d162), [D163](#source-d163), [D164](#source-d164) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | partial | Java 25 java.net.http supplies HTTP/1.1 and HTTP/2 clients. The separately named JDK module jdk.httpserver supplies a basic server with contexts/executor; it is not a Java language facility or a claim of full production web-framework coverage. | [D168](#source-d168), [D177](#source-d177) |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | third_party | Gson 2.13.2 parses and emits JSON. Configure Strictness.STRICT for RFC8259 handling; legacy defaults accept some malformed input. Untyped Object numbers default to Double, so precision may be lost; explicit number strategies or typed targets are required. Malformed input can throw rather than yield a valid value. | [D179](#source-d179), [D180](#source-d180) |
| [F30.database](../detail-features/f30.md#f30database) Database access | standard_library | Java 25 JDBC supplies Connection/Statement and DriverManager/DataSource-oriented connection discovery. A registered or service-loaded concrete driver and reachable engine are separate deployment requirements; java.sql alone installs neither. | [D191](#source-d191), [D192](#source-d192), [D193](#source-d193) |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | standard_library | Java 25 distinguishes epoch wall time through System.currentTimeMillis, elapsed intervals through nanoTime, and civil/zone-aware values through java.time.ZonedDateTime. These clocks and calendar rules are not interchangeable. | [D95](#source-d95), [D200](#source-d200) |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | standard_library | Java 25 Random is a simulation PRNG with specified same-seed/same-call repeatability; SecureRandom is a provider-backed cryptographic source. Seeding a Random does not make it suitable for secrets or establish SecureRandom repeatability. | [D202](#source-d202), [D203](#source-d203) |
| [F30.cryptography](../detail-features/f30.md#f30cryptography) Cryptographic primitives | standard_library | JDK 25 JCA supplies engines such as MessageDigest, Cipher and Signature with installed provider selection; JSSE documents Oracle/OpenJDK SunJSSE TLS. Algorithms, provider implementation, target policy and keys must be qualified separately. API presence is not FIPS certification or proof of application security. | [D204](#source-d204), [D167](#source-d167), [D205](#source-d205) |
| [F30.configuration](../detail-features/f30.md#f30configuration) Configuration and environment | third_party | Lightbend Config's inspected author API loads HOCON/JSON/properties with documented system-property/application/reference precedence. The concrete Settings example combines checkValid against reference defaults with typed getters; validation happens at runtime and is not a universal configuration schema or compile-time guarantee. | [D181](#source-d181) |
| [F30.logging](../detail-features/f30.md#f30logging) Logging and tracing | standard_library | Java 25 java.util.logging LogRecord carries message parameters and event metadata for handlers/formatters. This is structured event input; the chosen formatter/export destination determines encoding, and this claim does not establish distributed trace-context propagation. | [D197](#source-d197) |
| [F30.serialization](../detail-features/f30.md#f30serialization) Structured serialization | standard_library | Java 25 object serialization defines a named binary format and class-evolution contract: serialVersionUID and compatible field changes matter, with added fields defaulted. Externalizable owns its external format. This is not arbitrary schema evolution, safe decoding of hostile graphs, or language-independent wire compatibility. | [D196](#source-d196) |
| [F30.buffered_io](../detail-features/f30.md#f30buffered_io) Buffered stream IO | standard_library | Java 25 BufferedReader and BufferedOutputStream buffer text/bytes. Reads may return short or EOF; output write returns normally or throws, without a partial-byte count or rollback on failure. flush forwards buffered output but OutputStream does not promise physical-disk durability. Owners must close streams and handle close failures. | [D157](#source-d157), [D158](#source-d158), [D155](#source-d155), [D156](#source-d156) |
| [F30.paths](../detail-features/f30.md#f30paths) Path manipulation | standard_library | Java 25 Path joins/resolves and inspects filesystem-specific path components. resolve accepts an absolute replacement; normalize removes lexical redundancy without consulting the filesystem and may change the referent through symlinks. Neither establishes containment or safe traversal. | [D154](#source-d154) |
| [F30.directory_walk](../detail-features/f30.md#f30directory_walk) Directory traversal | standard_library | Java 25 walkFileTree is depth-first, not sorted; it avoids symlink following by default. FOLLOW_LINKS detects ancestor cycles. Unreadable entries invoke visitFileFailed; visitor exceptions propagate, and directory resources close during traversal. | [D153](#source-d153) |
| [F30.temporary_files](../detail-features/f30.md#f30temporary_files) Temporary files and directories | standard_library | Java 25 createTempFile/Directory creates a previously nonexistent path and accepts atomic initial attributes where supported. Permissions are provider-specific, not universally private. Cleanup is explicit; DELETE_ON_CLOSE is best-effort, not guaranteed crash cleanup. | [D153](#source-d153) |
| [F30.atomic_file_replace](../detail-features/f30.md#f30atomic_file_replace) Atomic file replacement | partial | Java 25 Files.move(ATOMIC_MOVE) requires provider support or throws; an existing target may be replaced or rejected, implementation-specifically. Other move options are ignored. Cross-store moves may fail; non-atomic failure can leave incomplete state. Atomic namespace movement does not promise crash durability. | [D153](#source-d153) |
| [F30.file_watching](../detail-features/f30.md#f30file_watching) File change notifications | standard_library | Java 25 WatchService queues keys that must be processed/reset. Event ordering, timing and multiplicity are implementation-specific; overflow discards events and signals OVERFLOW, requiring application rescan/reconciliation. Polling can miss short-lived files and remote changes are provider-dependent; this is not an exact event log. | [D159](#source-d159) |
| [F30.cli_arguments](../detail-features/f30.md#f30cli_arguments) Command line parsing | third_party | picocli 4.7.7 supplies @Option, @Parameters and nested subcommands, conversion/validation, usage help and execute(args) error/exit handling. Its documented checksum application is a concrete witness; the dependency or included source is external to the JDK. | [D182](#source-d182) |
| [F30.subprocess_pipes](../detail-features/f30.md#f30subprocess_pipes) Subprocess streams and lifecycle | standard_library | Java 25 ProcessBuilder exposes redirected child stdin/stdout/stderr and pipelines. Native pipe buffers are limited; failure to drain can deadlock. Timed/interrupted wait is not termination; destruction targets the represented process and requires explicit completion/descendant policy, not automatic process-tree cleanup or bounded capture. | [D161](#source-d161), [D160](#source-d160) |
| [F30.tcp](../detail-features/f30.md#f30tcp) TCP connections and listeners | standard_library | Java 25 Socket connects and ServerSocket binds/accepts TCP. InputStream reads can be short; output failure is not transactional. Connect/read/accept timeouts are distinct, zero meaning indefinite for socket waits; a read timeout leaves the socket valid. Closing the listener wakes blocked accept with SocketException. | [D162](#source-d162), [D163](#source-d163), [D155](#source-d155), [D156](#source-d156) |
| [F30.udp](../detail-features/f30.md#f30udp) UDP datagrams | standard_library | Java 25 DatagramSocket sends/receives individual DatagramPackets with peer address, port and actual length. Oversize messages are truncated to the receiving packet capacity; datagram boundaries do not imply reliability or ordering. Interrupt/close behavior is qualified by channel/default virtual-thread implementation. | [D164](#source-d164) |
| [F30.dns](../detail-features/f30.md#f30dns) Name resolution | standard_library | Java 25 InetAddress uses the system-wide resolver and optional provider SPI; getAllByName returns candidates for caller selection. Positive cache TTL is implementation-specific, negative caching defaults to ten seconds and stale caching is separately configurable. The blocking lookup API offers no per-call cancellation parameter or end-to-end deadline guarantee. | [D165](#source-d165) |
| [F30.url_processing](../detail-features/f30.md#f30url_processing) URL parsing and encoding | standard_library | Java 25 URI separates raw/decoded components and multi-argument constructors quote illegal characters; toASCIIString encodes non-ASCII content. Component encoding is not interchangeable with arbitrary query-string concatenation. Parsing/normalization grants no authority to contact a destination or follow redirects. | [D166](#source-d166) |
| [F30.tls](../detail-features/f30.md#f30tls) TLS connections | standard_library | JDK 25 SunJSSE supplies TLS with TrustManager/KeyManager and SSLParameters policy. Raw SSLSocket/SSLEngine do not automatically verify hostnames: configure endpoint identification. Default trust lookup uses configured trustStore, then jssecacerts/cacerts; custom providers/managers and enabled algorithms vary. No universal OS-root set or certified protocol policy is implied. | [D167](#source-d167) |
| [F30.http_client](../detail-features/f30.md#f30http_client) HTTP requests | standard_library | Java 25 HttpClient sends synchronous/asynchronous HTTP/1.1 or HTTP/2 requests and exposes response status, headers and handler-selected bodies. HTTP/2 preference may fall back to HTTP/1.1; a successful response object is not a successful application status. | [D168](#source-d168), [D169](#source-d169) |
| [F30.http_server](../detail-features/f30.md#f30http_server) HTTP serving | platform_api | JDK 25 jdk.httpserver HttpServer binds a listener and routes case-sensitive literal longest-prefix contexts to handlers, with executor/backlog configuration. Backlog limits pending connections, not total body bytes or work. Applications must enforce request budgets and qualify deployment/security separately; this basic JDK component is not a complete production framework. | [D177](#source-d177) |
| [F30.http_streaming](../detail-features/f30.md#f30http_streaming) HTTP body streaming | standard_library | Java 25 BodyHandlers.ofInputStream returns after headers while body bytes may remain; the caller must obtain/close the stream. ofPublisher exposes demand-driven delivery, unlike whole-body ofString. Demand counts do not establish a total byte budget; abandoned bodies can prevent request completion/resource release. | [D171](#source-d171), [D168](#source-d168) |
| [F30.http_pooling](../detail-features/f30.md#f30http_pooling) HTTP connection reuse | standard_library | Java 25 HttpClient usually owns a reusable per-client pool; separate clients generally do not share it. Complete or close body consumption before expecting release. JDK keepalive lifetime defaults to 30 seconds; implementation properties and protocol streams are not universal concurrency or memory bounds. | [D168](#source-d168), [D171](#source-d171), [D172](#source-d172) |
| [F30.http_timeouts](../detail-features/f30.md#f30http_timeouts) HTTP deadlines and cancellation | partial | Java 25 connectTimeout bounds only a new connection; request timeout defaults to infinite and bounds waiting for the response, not necessarily later consumption of a streaming body. Body waits need separate policy. sendAsync cancellation attempts exchange cancellation, with no exact stop time; effects may already occur and release is asynchronous. | [D169](#source-d169), [D170](#source-d170), [D171](#source-d171), [D168](#source-d168) |
| [F30.http_redirects](../detail-features/f30.md#f30http_redirects) HTTP redirect policy | standard_library | Java 25 default NEVER and NORMAL/ALWAYS policies control following; NORMAL rejects HTTPS downgrade. 301/302 POST may become GET. OpenJDK 25 GA filters Authorization/Cookie/Origin/Referer/Host on changed scheme/authority, not every application secret. Same-authority and custom headers require explicit destination/credential policy. | [D169](#source-d169), [D173](#source-d173), [D174](#source-d174), [D175](#source-d175) |
| [F30.http_cookies](../detail-features/f30.md#f30http_cookies) HTTP cookie handling | standard_library | Java 25 CookieManager supplies parsing/storage/policy to HttpClient when configured. Its default store is in-memory and policy ACCEPT_ORIGINAL_SERVER; selection depends on URI/cookie attributes. A custom CookieStore is needed for chosen persistence; this is not a promise of browser policy or safe forwarding of manually supplied headers. | [D176](#source-d176), [D169](#source-d169) |
| [F30.websockets](../detail-features/f30.md#f30websockets) WebSocket messaging | standard_library | Java 25 HttpClient creates client WebSockets. Text/binary messages may arrive in fragments; request(n) grants receive invocations, not a byte quota. Accumulation limits remain caller policy. sendClose completes when the close frame is sent, not necessarily peer closure; abort closes I/O and can fail pending operations. | [D178](#source-d178) |
| [F30.csv](../detail-features/f30.md#f30csv) CSV processing | third_party | Apache Commons CSV parses/prints configurable dialects; inspected 1.14.2-SNAPSHOT API distinguishes DEFAULT, RFC4180 and EXCEL. Pinned 1.14.1 lexer throws CSVException for invalid quoted suffix/unterminated quotes unless relevant leniency is enabled. Select delimiter/quote/header/row policy explicitly; dialect names do not make arbitrary malformed rows valid. | [D183](#source-d183), [D184](#source-d184) |
| [F30.xml](../detail-features/f30.md#f30xml) XML processing | standard_library | JDK 25 JAXP supplies DOM, SAX, StAX, validation and transformation. Explicit secure-processing limits and external-access restrictions are necessary; external connections are not uniformly disabled by default. StAX does not use FEATURE_SECURE_PROCESSING, so configure its supported external-access controls. Resolvers/catalogs and entity-expansion budgets remain trust boundaries. | [D187](#source-d187) |
| [F30.toml](../detail-features/f30.md#f30toml) TOML processing | third_party | Tomlj's current author README, paired with inspected 1.3.0 API, supports TOML 1.1.0 and a 1.0 mode. Parse results expose errors and typed tables/arrays, Long/Double/Boolean/String and java.time values; toToml emits a document. This is external-library scope, not the older 1.1.1 release or a JDK format guarantee. | [D185](#source-d185), [D186](#source-d186) |
| [F30.compression](../detail-features/f30.md#f30compression) Compression streams | standard_library | Java 25 java.util.zip supplies streaming DEFLATE/zlib, GZIP and ZIP APIs. Stream availability alone does not bound decompressed output; callers must budget it. Commons Compress 1.28.0 is an external alternative with memory limits only for selected formats and statistics for application bomb detection, not a universal output quota. | [D188](#source-d188), [D189](#source-d189) |
| [F30.archives](../detail-features/f30.md#f30archives) Archive processing | third_party | Commons Compress 1.28.0 reads/writes archive streams and exposes unsupported entries and unknown sizes. ArchiveEntry.resolveIn rejects lexical escape, not symlink races; extraction needs a controlled root, link policy and byte/entry budgets. Its selected-format memory limits do not cap all extracted output. Standard ZIP streams are a narrower bundled alternative. | [D189](#source-d189), [D190](#source-d190), [D188](#source-d188) |
| [F30.database_driver_api](../detail-features/f30.md#f30database_driver_api) Database driver interfaces | standard_library | Java 25 java.sql Connection/Statement define driver-neutral connection, query and resource APIs; DriverManager discovers separately registered/service-loaded implementations. This interface is neither an installed driver nor a database engine, and optional features may be rejected by the provider. | [D191](#source-d191), [D192](#source-d192), [D193](#source-d193) |
| [F30.embedded_database](../detail-features/f30.md#f30embedded_database) Embedded database access | third_party | H2 2.5.252 (2026-09-23) is a separately deployed pure-Java engine/JAR with embedded, memory and server modes. Embedded access shares one VM/classloader per database but permits multiple connections and MVCC. Its guide warns that interrupting embedded I/O threads can corrupt storage; server mode is a distinct isolation alternative. | [D194](#source-d194), [D195](#source-d195) |
| [F30.database_transactions](../detail-features/f30.md#f30database_transactions) Database transaction APIs | standard_library | Java 25 JDBC Connection commits/rolls back and selects isolation supported by its driver; auto-commit and active-transaction closure require explicit policy, with active close implementation-defined. Statement.cancel depends on both driver and DBMS and can be unsupported. Cancellation is not rollback; H2's embedded interrupt warning is concrete counterevidence. | [D192](#source-d192), [D193](#source-d193), [D195](#source-d195) |
| [F30.monotonic_clock](../detail-features/f30.md#f30monotonic_clock) Monotonic elapsed time | standard_library | Java 25 System.nanoTime measures elapsed differences using an arbitrary origin, independent of wall-clock time. Compare subtraction within the same JVM and account for overflow; nanosecond units do not imply resolution. The contract supplies no universal suspend accounting or portable cross-process/persisted timestamp domain. | [D95](#source-d95) |
| [F30.calendar_timezones](../detail-features/f30.md#f30calendar_timezones) Calendar and time zone conversion | standard_library | Java 25 ZonedDateTime resolves a gap by shifting forward and an overlap by retaining a valid prior offset or choosing the earlier offset. ZoneRulesProvider supplies configured rules and version lookup; applications must record the actual provider/data revision, not infer a fixed TZDB release from Java 25. | [D200](#source-d200), [D201](#source-d201) |
| [F30.secure_random](../detail-features/f30.md#f30secure_random) Cryptographic random bytes | standard_library | Java 25 SecureRandom.nextBytes uses a selected cryptographic provider, distinct from Random. Algorithm/provider lookup can fail; entropy collection may block and provider-specific behavior must be qualified. Explicit seeding is not a portable deterministic test stream or proof of sufficient entropy. | [D203](#source-d203), [D204](#source-d204), [D202](#source-d202) |
| [F30.hashing](../detail-features/f30.md#f30hashing) Checksums and cryptographic digests | standard_library | Java 25 java.util.zip provides CRC32, CRC32C and Adler32 checksums; MessageDigest supplies cryptographic digests such as SHA-256 through providers. Checksums detect accidental damage, and an unkeyed digest alone authenticates neither origin nor a password-storage scheme. | [D188](#source-d188), [D205](#source-d205) |
| [F30.metrics](../detail-features/f30.md#f30metrics) Metrics instrumentation | third_party | Micrometer 1.17.1 documentation supplies counters, gauges, timers and distribution summaries with registry-specific aggregation/export. maximumAllowableMetrics/Tags can constrain registration cardinality; this is not a universal memory bound or an installed monitoring backend. Tag design and exporter lifecycle remain application responsibilities. | [D198](#source-d198), [D199](#source-d199) |

## F31

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | Maven resolves/installable repository dependencies and their transitive graph from POM declarations. Its documented mediation chooses the nearest dependency and first declaration at equal depth; dependencyManagement can constrain encountered versions. This is an external build/package tool, not Java language or java.base behavior. | [S8](../profiles/java.md#source-s8) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | tooling | Gradle9.8.0 documentation describes configuration-specific dependency lock state and strict locked versions, including transitives; strict mode requires applicable lock state. Replaying versions is not replaying changing SNAPSHOT bytes, and buildscript configurations have their own scope. Artifact verification is a separate control. | [D136](#source-d136) |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | tooling | Gradle9.8.0 multi-project builds use one settings.gradle(.kts) to include related projects and project dependencies to determine classpaths/build order. Subprojects can retain separate build logic and plugins. A shared settings context does not automatically unify all dependency versions or repository authority. | [D137](#source-d137) |
| [F31.reproducible_build](../detail-features/f31.md#f31reproducible_build) Reproducible build support | tooling | Maven documents reproducible archives using appropriate plugin versions and outputTimestamp, but also requires stable sources, dependencies, JDK/toolchain and relevant environment. Platform line endings and JDK-major changes can alter results; repeating on one machine is weaker than an independent rebuild. Pinning dependency coordinates alone is insufficient. | [D138](#source-d138) |
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | tooling | Gradle9.8.0 dependency verification checks configured checksums and/or signatures against verification metadata and trust settings. Trusted-artifact exceptions bypass checks, so the trusted baseline must be reviewed separately from downloading it. This authenticates selected artifact expectations, not source correctness or vulnerability freedom. | [D139](#source-d139) |
| [F31.offline_build](../detail-features/f31.md#f31offline_build) Offline builds | partial | Gradle --offline uses cached dependencies and fails if required entries are absent; it does not police plugin networking. A host BuildKit network-disabled step supplies that stronger restriction when all inputs/toolchains are present. | [D140](#source-d140), [D131](#source-d131) |
| [F31.vulnerability_audit](../detail-features/f31.md#f31vulnerability_audit) Dependency vulnerability auditing | tooling | Separately installed OWASP Dependency-Check matches dependency evidence to CPE identifiers and NVD CVE records. Its author contract explicitly allows false positives and false negatives with confidence-qualified identification. Results depend on advisory data and successful identification; a clean report is not proof of no exploitable dependency. | [D141](#source-d141) |
| [F31.build_sandbox](../detail-features/f31.md#f31build_sandbox) Build sandboxing | partial | BuildKit supplies host-step isolation and optional network denial, not automatically declared-input isolation for every Maven/Gradle plugin. Exposed files, mounts and insecure entitlements remain trust decisions. | [D131](#source-d131) |

## F32

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | tooling | google-java-format is a separately selected formatter; its rolling author README requires Java21+ and uses javac parsing with internal-module access when embedded. It implements its documented formatting algorithm with deliberately limited style configuration, not a language-defined canonical source spelling. | [D142](#source-d142) |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | tooling | javac25 -Xlint diagnoses selected non-error concerns such as possible switch fall-through and problematic processing/path options; keys enable chosen warning categories. These are compiler-tool diagnostics that can be configured or sometimes suppressed, not proofs that the program meets all quality or correctness properties. | [D77](#source-d77) |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | tooling | JUnit6.1.3 supplies the Platform TestEngine discovery/execution model and ConsoleLauncher; Jupiter is a selected programming model/engine. The runtime requires Java17+, and projects must add the relevant engine/tool dependencies. A JDK installation alone does not imply JUnit discovery or the success of any tests. | [D143](#source-d143) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | tooling | jqwik1.10.1 supplies @Property/@ForAll generated-input tests and integrated shrinking through its external test engine. OFF/FULL/BOUNDED policies control reduction; FULL need not terminate, while bounded shrinking does not guarantee the globally smallest counterexample. Input generators and properties remain application responsibilities. | [D144](#source-d144) |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | tooling | Jazzer provides JVM coverage-guided input search using libFuzzer and instrumentation, with a documented JUnit5.9+ route and specific supported host/architecture combinations. Harnesses must expose suitable inputs and oracles. This is separate testing/native tooling, not Java semantics or exhaustive exploration. | [D145](#source-d145) |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | tooling | JDK25 jdb uses JPDA to launch or attach, set breakpoints, step and catch exceptions. Virtual-thread tracking is qualified: not all are tracked by default, and attachment can miss already-created virtual threads. Debug information and target/transport setup bound what is observable. | [D146](#source-d146) |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | tooling | JDK25 jcmd JFR.start begins configurable flight recordings for subsequent resource/event analysis, with duration/disk and settings controls. Attach requires the same host and effective user/group, and supported commands depend on the target VM. Recorded events/samples are measurements, not exact instrumentation of every operation. | [D147](#source-d147) |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | tooling | Eclipse JDT LS exposes LSP-based diagnostics, completion and navigation with Eclipse JDT and Maven/Gradle integrations. The inspected rolling README requires Java21 to run the server and lists Java8-25 project support. It is a separately deployed service, not a Java language requirement. | [D148](#source-d148) |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | partial | JDK25 javax.tools.Diagnostic supplies kind, source and character positions (zero-based offsets; one-based lines/columns; NOPOS when unavailable). Its code is implementation-dependent and may be null, and some compiler output cannot fit a Diagnostic. Consumers must pin the compiler/code contract rather than assume portable stable diagnostic IDs. | [D149](#source-d149), [D127](#source-d127) |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | tooling | Gradle9.8.0 Java compilation reuses work using class-dependency analysis and documented annotation-processor isolation/aggregation rules. Non-incremental processors trigger broader recompilation; generated output must use Filer, and falsely declared processor dependencies can leave stale output. Incrementality requires accurate inputs, not merely unchanged file names. | [D150](#source-d150), [D124](#source-d124) |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | tooling | JDK25 JShell evaluates declarations, expressions and statements with stateful feedback and updates snippet status as dependencies change. It is an interactive JDK tool, not a guarantee of whole-application behavior or an authority sandbox for untrusted snippets. | [D151](#source-d151), [D135](#source-d135) |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | tooling | GraalVM's JDK25 Native Image compiles reachable Java bytecode to a particular OS/architecture executable containing required runtime code. Its closed-world analysis needs metadata for otherwise invisible reflection/JNI/resources; this is an optional toolchain, not all dynamic Java programs or a speed guarantee. | [D206](#source-d206) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | platform_api | HotSpot JDK25 normally uses -Xmixed: bytecode interpretation with hot methods compiled to native code during execution. -Xint disables this JIT path. This is a named VM policy, not a Java-language guarantee that every method will compile or meet a latency bound. | [D129](#source-d129) |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | platform_api | JVMS25 defines hardware/OS-independent class files, typed instructions, frames and runtime execution. Compatible JVM implementations execute that boundary; bytecode portability does not supply native libraries or qualify every host/JDK API. | [D7](#source-d7) |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | third_party | TeaVM's external bytecode toolchain supplies Wasm GC output and a companion .wasm-runtime.js loader for browser, Web Worker or Node hosts. The Gradle guide shows plugin 0.16.0 and separate generation/runtime-copy tasks. Reflection, classloading, JNI and library compatibility are constrained; this is not an unmodified Java SE25 JVM in every Wasm host. | [D210](#source-d210), [D211](#source-d211), [D212](#source-d212) |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | partial | javac25 can generate OS/hardware-independent JVM class files on one host for a compatible JVM elsewhere, with --release selecting supported Java SE language/API/class-file releases. That target is a VM/release boundary, not an arbitrary native CPU/OS cross-linker. GraalVM images instead target a specified OS/architecture and require the appropriate native toolchain; deployment still needs target qualification. | [D7](#source-d7), [D77](#source-d77), [D206](#source-d206) |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | tooling | Native Image packages its required runtime rather than requiring an installed JVM. The JDK25 Linux-x64 guide distinguishes fully static --static --libc=musl (musl/zlib toolchain) from --static-nolibc, which still needs libc and may need libstdc++/libgcc. OS services, application resources and host ABI requirements remain; standalone is not freestanding. | [D206](#source-d206), [D207](#source-d207) |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | platform_api | JNI25 Invocation API lets a native application create a JVM and call Java inside its process. Native threads attach/detach, retain correct thread-local JNIEnv usage and handle initialization errors; DestroyJavaVM has thread/lifecycle conditions. Creating multiple VMs in one process is unsupported. GraalVM C-entry shared libraries are a different embedding alternative. | [D209](#source-d209), [D208](#source-d208) |
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | tooling | GraalVM Native Image --shared exports static @CEntryPoint methods with unique C names, primitive/pointer signatures and an Isolate/IsolateThread context; generated C headers describe calls. This is a concrete Java-to-C shared-library construction, not exporting arbitrary Java object signatures or a forever-stable managed ABI. | [D208](#source-d208) |
| [F33.gpu](../detail-features/f33.md#f33gpu) GPU execution | third_party | TornadoVM documentation displayed v5.2.0-jdk21: task graphs and @Parallel/KernelContext select Java kernels for supported GPU backends. Explicit transfer/layout and backend restrictions matter. Recursion, arbitrary objects, general dynamic allocation and exception/trap handling are limited; unsupported static TaskGraphs can deadlock without a diagnostic. No Java25-wide GPU compatibility or speedup is inferred. | [D213](#source-d213), [D214](#source-d214) |
| [F33.interpreter](../detail-features/f33.md#f33interpreter) Source or intermediate interpreter | platform_api | HotSpot JDK25 -Xint runs application bytecode interpreted-only with native compilation disabled. Source still passes through javac (or another bytecode-producing compiler); JShell's interactive appearance is not the evidence for interpretation. | [D129](#source-d129) |

## F34

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F34.semantic_edits](../detail-features/f34.md#f34semantic_edits) Checked semantic edits | tooling | Eclipse JDT supplies element-targeted rename descriptors and LTK refactorings that check initial/final conditions before producing a Change; FATAL status or checking failure makes the refactoring non-executable. JDT LS exposes refactoring actions. This validates specific refactoring preconditions, not arbitrary generated patches, dynamic/string references or full behavioral intent; execution still needs the host's acceptance policy. | [D217](#source-d217), [D218](#source-d218), [D148](#source-d148) |
| [F34.transactional_edits](../detail-features/f34.md#f34transactional_edits) Transactional edits | partial | In the VS Code host, version-bearing bulk text edits validate expected model versions before application; workspace.applyEdit documents all-or-nothing for text-only edits. LSP3.17 distinguishes transactional, text-only, abort and best-effort undo capabilities. This supports the conditional editor-text case, not all JDT clients, null-version edits, resource create/delete transactions, crash-durable disk writes or external effects. | [D224](#source-d224), [D225](#source-d225), [D226](#source-d226), [D227](#source-d227) |
| [F34.stable_identity](../detail-features/f34.md#f34stable_identity) Stable semantic identity | partial | Eclipse JDT IBinding.getKey/isEqualTo distinguish binding identity across before/after AST clusters using kind, containment and signatures, not display text alone. Local/block/anonymous indices and renames can change keys; type annotations can be conflated. IJavaElement handle strings persist across workspace sessions but do not promise identity under arbitrary edits. Consumers must reject missing/ambiguous targets. | [D215](#source-d215), [D216](#source-d216) |
| [F34.bounded_context](../detail-features/f34.md#f34bounded_context) Bounded semantic context | partial | Serena's external Java LSP-backed tools select file/directory, symbol, depth and body inclusion with max_matches/max_answer_chars. Too many matches raise an explicit refinement error; oversized rendered content yields an overlength notice or marked shorter representation. Bounds concern returned source content, not token count, server work/memory or the notice itself for tiny limits; they do not certify semantic completeness beyond the server/project snapshot. | [D219](#source-d219), [D220](#source-d220), [D221](#source-d221), [D222](#source-d222) |
| [F34.authority_separation](../detail-features/f34.md#f34authority_separation) Agent authority separation | partial | VS Code agent-host Manual permissions separates proposed tool/terminal actions from configured user approval, with sandbox restrictions independent of approval. This can govern Java work but is host/configuration policy: auto-approval/Allow all bypass prompts, file edits are not universally preapproved, and terminal auto-approval is explicitly not a security boundary. No Java type rule grants model output execution or publication authority. | [D228](#source-d228) |
| [F34.replayable_evidence](../detail-features/f34.md#f34replayable_evidence) Replayable change evidence | tooling | The documented GitHub Actions Java/Maven construction attaches build/test results to push/PR runs; authorized reruns use the original commit/ref and actor privileges. It provides independently rerunnable validation rather than trusting a patch's self-report. Pin JDK/plugins/dependencies and preserve inputs: same SHA alone does not freeze mutable actions, services, secrets or runner images, and passing tests is not equivalence proof. | [D229](#source-d229), [D230](#source-d230) |
| [F34.freshness_checks](../detail-features/f34.md#f34freshness_checks) Stale evidence rejection | tooling | VS Code's bulk-text implementation rejects a supplied expected model version that differs before applying its text tasks; LSP versioned TextDocumentEdit provides the transport shape. This is host-scoped stale-edit admission, not a Java guarantee. Omitting the version removes that check, and a fresh buffer version does not validate external dependencies or prior evidence. | [D225](#source-d225), [D227](#source-d227) |
| [F34.provider_independence](../detail-features/f34.md#f34provider_independence) Provider independent agent interfaces | tooling | Serena offers Java semantic tools over MCP with stdio/HTTP clients while the chosen model orchestrates them separately; its documented clients span multiple vendors. JDT LS independently exposes LSP. These are concrete provider-neutral tool interfaces, not proof that all models work equally, every client supports identical permissions, or a language server needs no installation/dependency setup. | [D219](#source-d219), [D148](#source-d148) |
| [F34.ai_task_evaluation](../detail-features/f34.md#f34ai_task_evaluation) Executed AI task evaluations | partial | Multi-SWE-bench v1 evaluates Java issue-repair tasks with named model/agent configurations, test-based resolved rates and measured token/average-dollar cost tables. It records Java test nondeterminism and filtering. This is a historical controlled benchmark, not a human productivity trial, general semantic-correctness proof, current price estimate or causal demonstration that Java is more AI-friendly. | [D232](#source-d232) |
| [F34.recovery](../detail-features/f34.md#f34recovery) Recoverable agent tool state | unknown | VS Code documents cleaning the Java language-server workspace to rebuild dependencies; Serena implements restart/retry after a terminated language server and logs cache-save failures. These routes establish repair mechanisms, not an inspected test contract covering interrupted/corrupt derived state and preserved authoritative files. Targeted JDT LS test-route searches did not close that gap. B8 should require a pinned kill/corrupt-cache trace compared with a clean rebuild before relying on bounded recovery. | [D231](#source-d231), [D223](#source-d223) |

## Source D3

[Java25 name scopes](https://docs.oracle.com/javase/specs/jls/se25/html/jls-6.html)

Inspected: Declaration scope, simple-name resolution, shadowing and flow-sensitive pattern-variable scope.

Limits: Selected primary documentary sections; no compiler/runtime execution.

## Source D4

[Java25 stack overflow](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/StackOverflowError.html)

Inspected: Recursive application calls can exceed the runtime stack.

Limits: Selected primary documentary sections; no compiler/runtime execution.

## Source D1

[JDK LinkedList](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/LinkedList.html)

Inspected: Doubly linked List/Deque, indexed traversal and unsynchronized structural changes.

Limits: Selected documentary review; no execution or benchmark.

## Source D2

[Java25 ArrayList](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/ArrayList.html)

Inspected: Backing array, amortized append, capacity policy and best-effort fail-fast iterator behavior.

Limits: Selected documentary review; no runtime or benchmark execution.

## Source D5

[JLS25 expressions: evaluation, assignment and selection](https://docs.oracle.com/javase/specs/jls/se25/html/jls-15.html)

Inspected: 2026-10-03: sections 15.7, 15.12.4, 15.23-15.26 and 15.28-15.29; operand/argument order, short circuit, assignment values and conditional/switch expressions.

Limits: Language semantics, not timing, optimization or runtime qualification.

## Source D6

[JLS25 definite assignment](https://docs.oracle.com/javase/specs/jls/se25/html/jls-16.html)

Inspected: 2026-10-03: chapter introduction, examples 16-1/16-2 and sections 16.1-16.2; structural branch/loop analysis and definite unassignment of blank final variables.

Limits: Static flow rules, not arbitrary theorem proving or external-value validation.

## Source D7

[JVMS25 stacks and invocation frames](https://docs.oracle.com/javase/specs/jvms/se25/html/jvms-2.html)

Inspected: 2026-10-03: sections 2.5.2 and 2.6; per-invocation frames, normal/abrupt return and stack-overflow conditions.

Limits: Abstract JVM contract permits implementation choices; not a HotSpot optimization audit.

## Source D8

[JDK25 ScopedValue dynamic bindings](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/ScopedValue.html)

Inspected: 2026-10-03: class description and Rebinding; object-keyed dynamic extents, nested restoration and exceptional completion.

Limits: java.base API, not dynamic lookup of ordinary Java identifiers. No concurrency qualification.

## Source D9

[OpenJML tutorial: specifying loops](https://www.openjml.org/tutorial/Loops)

Inspected: 2026-10-03 rolling tutorial: maintaining, loop_writes, decreases; initialization/preservation/progress obligations and failing examples for for, while, foreach and do loops.

Limits: Separate JML verification tool and specifications, not javac semantics. No release installed or full Java25 compatibility established.

## Source D10

[JLS25 reserved but unused goto](https://docs.oracle.com/javase/specs/jls/se25/html/jls-3.html#jls-3.9)

Inspected: 2026-10-03: section 3.9 explicitly reserves goto and const without using them as language constructs.

Limits: Java source syntax only; JVM branch instructions are a different layer.

## Source D11

[JLS25 arrays](https://docs.oracle.com/javase/specs/jls/se25/html/jls-10.html)

Inspected: 10.1-10.7: fixed extent, component arrays/jagged shape, runtime index and store checks, initializer evaluation.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D12

[JDK25 Record copying contract](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/Record.html)

Inspected: Canonical-constructor/accessor copy invariant and component equality; reconstruction is explicit, not with syntax.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D13

[Vavr 0.11.0 user guide](https://docs.vavr.io/)

Inspected: Displayed version0.11.0, 2025-12-16; 1.4.1 persistent singly linked head/tail structure and sharing; 3.1 heterogeneous Tuple1-Tuple8.

Limits: External library, not Java syntax or bundled JDK API. No dependency lock or Java25 compatibility execution.

## Source D14

[JDK25 List views and search](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/List.html)

Inspected: subList aliasing/structural invalidation, indexOf first match/not found, sort stable default-copy strategy.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D15

[JDK25 Arrays algorithms](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/Arrays.html)

Inspected: Object and primitive sort contracts/implementation notes, floating order, optional comparator rejection, binarySearch duplicates/insertion point, fill/setAll/copy methods.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D16

[JDK25 Comparator contracts](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/Comparator.html)

Inspected: compare sign/transitivity/equivalence obligations and comparing/thenComparing key extractors.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D17

[JDK25 HashMap](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/HashMap.html)

Inspected: Hash-table representation, null support, hash quality, growth and unspecified encounter order.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D18

[JDK25 TreeMap](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/TreeMap.html)

Inspected: Red-black tree, key/comparator sorted traversal, log(n) operations and comparator consistency with equals.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D19

[JDK25 HashSet](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/HashSet.html)

Inspected: Hash-backed membership and Objects.equals; duplicate add leaves existing membership unchanged, unspecified iteration order.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D20

[JDK25 PriorityQueue](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/PriorityQueue.html)

Inspected: Least-element head, comparator/natural order, arbitrary tie selection, unsorted traversal and implementation operation costs.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D21

[JDK25 Stream ordering and distinct](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/stream/Stream.html)

Inspected: sorted stability for ordered streams, toList materialization/unmodifiable result, distinct first encounter for ordered sources versus unordered freedom.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D22

[JDK25 Collectors partitioning](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/stream/Collectors.html)

Inspected: partitioningBy including empty partitions; explicit downstream toList encounter order, allocated results and unspecified mutability/type.

Limits: Primary documentary inspection 2026-10-03; no installation, runtime execution or benchmark. Implementation notes are not portable language guarantees.

## Source D23

[Guava 33.4.8-jre top-k collectors](https://guava.dev/releases/33.4.8-jre/api/docs/com/google/common/collect/Comparators.html)

Inspected: least/greatest collectors: ordered k-result, tie freedom, O(k) space, expected O(n), worst O(n log k), negative-k rejection.

Limits: External Guava release, not JDK support or measured cost. No package installed.

## Source D24

[Commons Collections linked-node boundary](https://commons.apache.org/proper/commons-collections/apidocs/org/apache/commons/collections4/list/AbstractLinkedList.html)

Inspected: Page identifies4.5.0/deprecated AbstractLinkedList; createNode(value), separate Node wrapper and subclass extension points.

Limits: Inspected alongside JDK LinkedList for intrusive-list gap; does not establish embedded user-element linkage/lifetime contract.

## Source D25

[OpenJDK25 primitive sort implementation](https://raw.githubusercontent.com/openjdk/jdk/jdk-25-ga/src/java.base/share/classes/java/util/DualPivotQuicksort.java)

Inspected: Pinned jdk-25-ga partition swaps and tryMergeRuns allocation of element-sized workspace; primitive sort is not universally zero allocation.

Limits: Selected implementation paths, not all overload/target resource bounds or a benchmark.

## Source D26

[OpenJDK25 comparator key invocation](https://raw.githubusercontent.com/openjdk/jdk/jdk-25-ga/src/java.base/share/classes/java/util/Comparator.java)

Inspected: comparing overloads call keyExtractor on both compared operands; no once-per-element cache.

Limits: Pinned jdk-25-ga code witness, not a promised fixed invocation count for every algorithm.

## Source D27

[JDK25 byte buffers](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/nio/ByteBuffer.html)

Inspected: Byte sequences, wrap aliasing, byte order, fixed-width reads and remaining-length failures.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D28

[JDK25 character boundaries](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/text/BreakIterator.html)

Inspected: Default character iterator extended grapheme clusters/UAX29 and locale-dependent boundary APIs.

Limits: Default JDK25 implementation only; exact segmentation data revision not established here.

## Source D29

[JDK25 Unicode character data](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/Character.html)

Inspected: Unicode16.0 character data and scalar/code-point distinction.

Limits: Character data version alone is not proof of the BreakIterator rule/data version.

## Source D30

[JDK25 normalization](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/text/Normalizer.html)

Inspected: Explicit normalize/isNormalized, NFC/NFD/NFKC/NFKD.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D31

[JDK25 Formatter](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/Formatter.html)

Inspected: Argument index, width/precision/conversion, locale and illegal format failures.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D32

[JDK25 regex Pattern](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/regex/Pattern.html)

Inspected: Ordered-alternation NFA, backreferences and feature differences from Perl5.

Limits: No universal linear-time or per-match time-budget guarantee inferred.

## Source D33

[JDK25 charset decoder](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/nio/charset/CharsetDecoder.html)

Inspected: Named-charset decoding, malformed/unmappable REPORT defaults and IGNORE/REPLACE controls.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D34

[JDK25 charset encoder](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/nio/charset/CharsetEncoder.html)

Inspected: Unmappable/malformed input policies and replacement/ignore/report; buffer results.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D35

[JDK25 base64 families](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/Base64.html)

Inspected: Basic/URL alphabets versus MIME filtering.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D36

[JDK25 base64 decoder](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/Base64.Decoder.html)

Inspected: Optional absent final padding, supplied-padding validation, invalid input and allocation failure.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D37

[JDK25 HexFormat](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/HexFormat.html)

Inspected: Byte-pair hexadecimal formatting/parsing and delimiter/prefix/suffix validation.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D38

[JDK25 locale collation](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/text/Collator.html)

Inspected: Locale instance, strength and explicit decomposition modes.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D39

[Oracle JDK25 locale data scope](https://www.oracle.com/ca-en/java/technologies/javase/jdk25-suported-locales.html)

Inspected: CLDR47 provider data explicitly excludes BreakIterator and Collator.

Limits: Does not establish a uniform collation/segmentation data-version guarantee.

## Source D40

[JDK23 withdrawn string templates](https://www.oracle.com/java/technologies/javase/23-relnote-issues.html)

Inspected: Section6 withdrawn JEP: 21/22 string-template preview removed in23.

Limits: Historical counterevidence only; not a JDK25 interpolation feature.

## Source D41

[JDK25 mathematical functions](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/Math.html)

Inspected: Exact integer arithmetic failure; roots/powers/log/trig domain, special values and method-specific ulp bounds.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D42

[JDK25 BigInteger](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/math/BigInteger.html)

Inspected: Arbitrary precision, mandatory supported range, ArithmeticException outside supported range and operation costs.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D43

[JDK25 BigDecimal](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/math/BigDecimal.html)

Inspected: Unscaled integer and scale, MathContext precision/rounding, exact division and nonterminating decimal failure.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D44

[JDK25 integer conversion and unsigned operations](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/Integer.html)

Inspected: Radix2..36 signed/unsigned parsing, malformed/range failures and unsigned32 compare/divide/remainder.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D45

[JDK25 unsigned64 operations](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/Long.html)

Inspected: Unsigned64 conversion, compare/divide/remainder on signed long bit patterns.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D46

[JDK25 floating conversion](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/Double.html)

Inspected: Decimal/hex parsing, special values and decimal rendering chosen for round-trip rounding.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D47

[JDK25 locale number parsing](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/text/NumberFormat.html)

Inspected: Locale factories, parse failure and partial-prefix consumption via ParsePosition.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D48

[Guava33.4.8-jre saturating int arithmetic](https://guava.dev/releases/33.4.8-jre/api/docs/com/google/common/math/IntMath.html)

Inspected: saturatedAdd/saturatedMultiply/saturatedPow clamp to int endpoints.

Limits: Third-party Guava33.4.8-jre, not Java primitive arithmetic or Math.clamp-after-overflow.

## Source D49

[Apache Commons Numbers1.3 BigFraction](https://commons.apache.org/proper/commons-numbers/commons-numbers-fraction/apidocs/org/apache/commons/numbers/fraction/BigFraction.html)

Inspected: Exact BigInteger numerator/denominator construction, reduction and zero-denominator failure.

Limits: Third-party API docs headed1.3; approximation constructors are separate.

## Source D50

[Apache Commons Math3.6.1 Complex](https://commons.apache.org/proper/commons-math/javadocs/api-3.6.1/org/apache/commons/math3/complex/Complex.html)

Inspected: Double real/imaginary arithmetic, roots/trig and NaN/infinite/divide-by-zero handling.

Limits: Third-party3.6.1, not exact complex arithmetic.

## Source D51

[JDK25 incubating vector API](https://docs.oracle.com/en/java/javase/25/docs/api/jdk.incubator.vector/jdk/incubator/vector/package-summary.html)

Inspected: Lane element types, species, masks, target selection and incubation limits.

Limits: Incubator module; hardware acceleration and API stability are not portable guarantees.

## Source D52

[JDK25 descriptive mean accumulator](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/DoubleSummaryStatistics.html)

Inspected: Count/sum/mean/min/max, empty/NaN behavior and unspecified summation order/accuracy limits.

Limits: Selected primary documentary contract inspected 2026-10-03; no runtime execution.

## Source D53

[JDK25 Function](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/function/Function.html)

Inspected: apply, compose and andThen: typed callable parameters/results, execution order and exception relay.

Limits: Selected primary documentary inspection 2026-10-03; no runtime execution, installation or benchmark.

## Source D54

[JDK25 stream package: demand, ordering and fusion](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/stream/package-summary.html)

Inspected: Stream operations/pipelines, stateless versus stateful stages, side effects, ordering and reduction; filter-map-sum fusion example.

Limits: JDK25 library contracts and documented optimization latitude; no universal allocation, callback-count or parallel scheduling guarantee.

## Source D55

[JDK25 Iterator](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/Iterator.html)

Inspected: hasNext, next exhaustion, forEachRemaining order/exception relay; interface has no close protocol.

Limits: Selected primary documentary inspection 2026-10-03; no runtime execution, installation or benchmark.

## Source D56

[JDK25 BaseStream](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/stream/BaseStream.html)

Inspected: AutoCloseable, onClose handler order/all-handler execution and suppressed failure rules.

Limits: Selected primary documentary inspection 2026-10-03; no runtime execution, installation or benchmark.

## Source D57

[Tascalate Javaflow author README](https://github.com/vsilaev/tascalate-javaflow)

Inspected: README dependency example2.8.6, instrumented suspendable code, build-time/agent tooling and lambda restrictions.

Limits: Rolling author documentation read2026-10-03; example version is not a pinned source/binary compatibility qualification.

## Source D58

[Tascalate Javaflow Continuation source](https://raw.githubusercontent.com/vsilaev/tascalate-javaflow/master/net.tascalate.javaflow.api/src/main/java/org/apache/commons/javaflow/api/Continuation.java)

Inspected: startSuspendedWith, suspend/resume context, SingleShotContinuation guard, MultiShotContinuation StackRecorder copy, terminate EXIT/finally route.

Limits: Rolling master source read2026-10-03, not proven identical to2.8.6; stack-state copying does not clone reachable heap. No execution.

## Source D59

[Tascalate Async/Await author README](https://github.com/vsilaev/tascalate-async-await)

Inspected: README1.5.0 dependency example; async generators created suspended, next returns CompletionStage/null, @async/yield, single-context restriction and try-with-resources examples.

Limits: External library plus bytecode transformation, not JLS generators; rolling documentation and version example, no binary qualification or cancellation guarantee.

## Source D60

[Vavr v0.11.0 API For source](https://raw.githubusercontent.com/vavr-io/vavr/v0.11.0/vavr/src-gen/main/java/io/vavr/API.java)

Inspected: For-comprehension documentation and Iterable For/ForN.yield mapping to nested flatMap/map.

Limits: Pinned author tag; library fluent comprehension, not Java grammar. No dependency installation or execution.

## Source D61

[Vavr v0.11.0 Iterator source](https://raw.githubusercontent.com/vavr-io/vavr/v0.11.0/vavr/src/main/java/io/vavr/collection/Iterator.java)

Inspected: filter/flatMap/map implementation and demand boundaries; filter may inspect upstream hasNext at construction; unzip/unzip3 return tuples of result iterators.

Limits: Pinned author tag; selected source inspection, not performance/resource qualification.

## Source D62

[JLS25 interfaces](https://docs.oracle.com/javase/specs/jls/se25/html/jls-9.html)

Inspected: Sections9.1,9.3,9.4/9.4.1: nominal implementation, interface fields/default bodies and conflicting inheritance.

Limits: Java SE25 language contract; no compiler execution or law proof.

## Source D63

[JLS25 loading and instance construction](https://docs.oracle.com/javase/specs/jls/se25/html/jls-12.html)

Inspected: Sections12.2/12.3 and12.5: ClassLoader, linkage failures, constructor/initializer sequence and abrupt completion.

Limits: Java SE25; class-loader policy and host authority remain separate.

## Source D64

[JLS25 binary compatibility](https://docs.oracle.com/javase/specs/jls/se25/html/jls-13.html)

Inspected: Sections13.1/13.2 and selected method/interface changes: binary form, continued-linkage definition and source/binary distinction.

Limits: Application-release compatibility under listed changes; expressly not Java SE release compatibility or semantic compatibility.

## Source D65

[Manifold extension compiler plugin](https://github.com/manifold-systems/manifold/blob/master/manifold-deps-parent/manifold-ext/README.md)

Inspected: Extension/static binding priority; @Structural and extension interfaces; operator and index get/set rewrites.

Limits: Rolling author master inspected2026-10-03, not pinned binary or independently qualified Java25 compatibility; non-JLS tooling.

## Source D66

[Manifold property compiler plugin](https://github.com/manifold-systems/manifold/blob/master/manifold-deps-parent/manifold-props/README.md)

Inspected: @var/@val, accessor modifiers, computed properties and source reads/writes compiled to accessor calls.

Limits: Rolling author master inspected2026-10-03; external compiler plugin, no installation or execution.

## Source D67

[MultiJava author project description](https://multijava.sourceforge.net/)

Inspected: Symmetric multiple runtime-argument dispatch/open classes; mjc1.3.2 release dated2006-08-17; JDK1.5 execution/source-syntax distinction.

Limits: Historical compiler-extension evidence only; no Java25 source/compiler compatibility or present maintenance claim.

## Source D68

[OpenJML inherited behavioral specifications](https://www.openjml.org/tutorial/InheritingSpecifications)

Inspected: Interface postconditions inherited by implementations; Square invariant and ESC examples separating base-type and subtype facts.

Limits: Author tutorial inspected2026-10-03; selected specification/checker model, not universal correctness or JDK25 tool qualification.

## Source D69

[JDK25 Instrumentation redefinition](https://docs.oracle.com/en/java/javase/25/docs/api/java.instrument/java/lang/instrument/Instrumentation.html)

Inspected: isRedefineClassesSupported/redefineClasses: optional capability, active old frames/new invocation definitions, unchanged existing state and no rerun initializers.

Limits: API/agent/VM restrictions; no runtime test, arbitrary layout change or state migration qualification.

## Source D70

[JDK25 ServiceLoader](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/ServiceLoader.html)

Inspected: Service/provider abstraction, encapsulated modules, constructor/provider method discovery, lazy loading and ServiceConfigurationError.

Limits: Runtime service discovery, not guaranteed providers, sandboxing or automatic version-compatible plugin ABI.

## Source D71

[JDK25 dynamic Proxy](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/reflect/Proxy.html)

Inspected: Interface calls dispatched to InvocationHandler, generated interface implementation, duplicate signature precedence and exception constraints.

Limits: Forwarding to handler is specified; handler's target policy and semantic correctness remain user responsibility.

## Source D72

[JLS25 type inference](https://docs.oracle.com/javase/specs/jls/se25/html/jls-18.html)

Inspected: 18.1-18.5: declared inference variables, reduction incompleteness, invocation/target-type constraints.

Limits: Selected primary documentary sections inspected2026-10-03; no compiler, runtime, installation or benchmark qualification.

## Source D73

[JLS25 packages and modules](https://docs.oracle.com/javase/specs/jls/se25/html/jls-7.html)

Inspected: 7.3-7.7: imports, exports/opens, dependency resolution, module declaration grammar and service directives.

Limits: Selected primary documentary sections inspected2026-10-03; no compiler, runtime, installation or benchmark qualification.

## Source D74

[Checker Framework4.3.0 manual](https://checkerframework.org/manual/)

Inspected: Version4.3.0 dated2026-10-01;2.3,3,11,24,33.8: nullness, bounds/value qualifiers, dependent expressions and trust limitations.

Limits: Pluggable compiler tooling; defaults can be unsound, suppressions and unchecked code weaken guarantees. No Java25 compatibility replay.

## Source D75

[HighJ author README](https://github.com/highj/highj)

Inspected: Higher-kinded encoding, Java8 baseline, experimental/cast and resource warnings.

Limits: Rolling author branch; no release pin or production/performance qualification.

## Source D76

[Scribble-Java author tutorial](https://www.doc.ic.ac.uk/~rhu/scribble/tutorial/)

Inspected: Endpoint generation, typed state channels, linear usage and safety/invalid-I/O runtime guards.

Limits: Research toolchain tutorial, not Java25 binary qualification; runtime checks are not static exactly-once typing.

## Source D77

[JDK25 javac dependency compilation](https://docs.oracle.com/en/java/javase/25/docs/specs/man/javac.html)

Inspected: Class/module path, previously compiled types, module-info.class and source/class lookup.

Limits: Selected primary documentary sections inspected2026-10-03; no compiler, runtime, installation or benchmark qualification.

## Source D78

[JLS25 conversions and contexts](https://docs.oracle.com/javase/specs/jls/se25/html/jls-5.html)

Inspected: 5.1.6,5.1.9-5.1.10,5.5: checked/unchecked conversion, capture and intersection-cast boundaries.

Limits: Selected primary documentary sections inspected2026-10-03; no compiler, runtime, installation or benchmark qualification.

## Source D79

[OpenJML assertion proof obligations](https://www.openjml.org/tutorial/AssertStatement)

Inspected: JML assert/check obligations and proof failure; distinct from first-class Java proof terms.

Limits: Rolling tutorial, external verification; no exact release or complete Java25 support claim.

## Source D80

[OpenJML unchecked assumptions](https://www.openjml.org/tutorial/AssumeStatement)

Inspected: Assume clauses, contradictory assumptions and feasibility-check limits.

Limits: Assumptions can justify false conclusions; not a closed proof kernel.

## Source D81

[OpenJML feature support matrix](https://www.openjml.org/documentation/features.shtml)

Inspected: Loop decreases support and feature-specific ESC/RAC limitations.

Limits: Legacy/rolling matrix includes older Java limitations; not a current Java25 compatibility certificate.

## Source D82

[HighJ Functor implementation surface](https://raw.githubusercontent.com/highj/highj/master/src/main/java/org/highj/typeclass1/functor/Functor.java)

Inspected: Functor<F>, generic map/lift and derive4j __<F,A> constructor-witness signatures.

Limits: Rolling author source, not pinned release or law proof; cast/performance warnings remain in D75.

## Source D83

[Java SE25 MemorySegment safety and restricted reinterpretation](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/foreign/MemorySegment.html)

Inspected: Spatial/temporal/thread access checks; read-only views; reinterpret and restricted-native safety boundary.

Limits: Selected primary sections inspected 2026-10-03. Documentary scope only; no runtime, installation or target qualification.

## Source D84

[Java SE25 Linker native calls and upcalls](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/foreign/Linker.html)

Inspected: Native linker ABI/canonical layouts; downcall safety; upcallStub arena lifetime and abrupt JVM termination on escaping target exceptions.

Limits: JDK25 FFM contract; foreign signature/lifetime correctness remains caller responsibility, not universal ABI stability.

## Source D85

[Java SE25 MemoryLayout structure and padding](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/foreign/MemoryLayout.html)

Inspected: structLayout alignment constraints, explicit padding layouts and withByteAlignment.

Limits: Selected primary sections inspected 2026-10-03. Documentary scope only; no runtime, installation or target qualification.

## Source D86

[Java SE25 VarHandle access-mode ordering](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/invoke/VarHandle.html)

Inspected: Plain/opaque/acquire/release/volatile ordering, atomic updates, supported modes and weak compare-and-set.

Limits: Selected primary sections inspected 2026-10-03. Documentary scope only; no runtime, installation or target qualification.

## Source D87

[Java SE25 JNI native functions](https://docs.oracle.com/en/java/javase/25/docs/specs/jni/functions.html)

Inspected: GetPrimitiveArrayCritical/ReleasePrimitiveArrayCritical: direct or copied storage, critical-region restrictions and release obligations.

Limits: Selected primary sections inspected 2026-10-03. Documentary scope only; no runtime, installation or target qualification.

## Source D88

[Java SE25 Cleaner contract](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/ref/Cleaner.html)

Inspected: Phantom reachability; explicit clean, at-most-once action, capture hazard, ignored exceptions and exit limits.

Limits: Selected primary sections inspected 2026-10-03. Documentary scope only; no runtime, installation or target qualification.

## Source D89

[Java SE25 reference objects](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/ref/package-summary.html)

Inspected: Strong/soft/weak/phantom reachability and reference-queue registration/liveness.

Limits: Selected primary sections inspected 2026-10-03. Documentary scope only; no runtime, installation or target qualification.

## Source D90

[Java SE25 Future cancellation](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/concurrent/Future.html)

Inspected: cancel(boolean): attempt to cancel and optionally interrupt; no forced cleanup-completion contract.

Limits: Selected primary sections inspected 2026-10-03. Documentary scope only; no runtime, installation or target qualification.

## Source D91

[Reactor Core3.8.7 Mono usingWhen](https://projectreactor.io/docs/core/release/api/reactor/core/publisher/Mono.html)

Inspected: usingWhen overloads: asynchronous complete/error/cancel cleanup, deferred signals and cleanup-failure precedence.

Limits: Rolling release URL displayed3.8.7 at inspection; publisher protocol, not Java syntax or universal interruption masking.

## Source D92

[Netty reference-counted objects](https://netty.io/wiki/reference-counted-objects.html)

Inspected: ByteBuf retain/release ownership, derived buffers sharing a counter, zero-count deallocation and leak obligations.

Limits: Netty4.x author tutorial, rolling wiki; explicit library reference counting, not all Java heap objects.

## Source D93

[HotSpot JDK25 collector implementation](https://docs.oracle.com/en/java/javase/25/gctuning/garbage-collector-implementation.html)

Inspected: Reachability tracing, generational collection and old-generation boundaries.

Limits: HotSpot implementation scope; not an exact reclamation-time or all-JVM collector guarantee.

## Source D94

[HotSpot JDK25 available collectors](https://docs.oracle.com/en/java/javase/25/gctuning/available-collectors.html)

Inspected: Collector selection flags, throughput/pause tradeoffs and collector-specific controls.

Limits: Tuning goals are not hard real-time deadlines or portable language guarantees.

## Source D95

[Java SE25 System.gc contract](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/System.html)

Inspected: gc(): best-effort suggestion; no amount, timing, or eventual-reclamation guarantee.

Limits: Selected primary sections inspected 2026-10-03. Documentary scope only; no runtime, installation or target qualification.

## Source D96

[Java SE25 ReentrantReadWriteLock](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/concurrent/locks/ReentrantReadWriteLock.html)

Inspected: Read/write exclusion among cooperating users, fairness, reentrancy, downgrading and interruptible acquisition.

Limits: Dynamic lock protocol only; does not prohibit object aliases or unguarded memory access.

## Source D97

[GraalVM Native Image runtime and targets](https://www.graalvm.org/latest/reference-manual/native-image/)

Inspected: Native executable contains required runtime/library portions and targets a particular OS/architecture.

Limits: Rolling documentation; standalone deployment is not proof of freestanding Java25.

## Source D98

[JNode author repository](https://github.com/jnode/jnode)

Inspected: README identifies Java virtual machine, operating-system kernel and driver architecture.

Limits: Alternative route inspected; no current Java25 compatibility or qualified target boot contract established.

## Source D99

[JLS 25 exception checking and propagation](https://docs.oracle.com/javase/specs/jls/se25/html/jls-11.html)

Inspected: 11.1-11.3 checked families, throws obligations, unwinding and non-resumption.

Limits: Language exceptions are not a general effect system or rollback.

## Source D100

[JDK 25 Optional](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/Optional.html)

Inspected: Presence/absence, get failure, mapping and alternatives.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D101

[Vavr 0.11.0 Either source](https://raw.githubusercontent.com/vavr-io/vavr/v0.11.0/vavr/src/main/java/io/vavr/control/Either.java)

Inspected: Typed Left/Right, right-biased flatMap/map and unchanged Left forwarding.

Limits: Pinned author tag; does not capture arbitrary Java exceptions.

## Source D102

[JDK 25 Runtime termination](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/Runtime.html)

Inspected: Shutdown versus halt, termination preventing further Java execution/finally.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D103

[JDK 25 Throwable causes and suppression](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/Throwable.html)

Inspected: Constructed cause chains, getCause/initCause, addSuppressed and suppression-disabled boundary.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D104

[OpenJML requires tutorial](https://www.openjml.org/tutorial/Preconditions)

Inspected: Callable preconditions, ordering/well-definedness and example proof obligations.

Limits: Rolling author documentation; modeled Java/specifications, not a whole-platform proof.

## Source D105

[OpenJML ensures tutorial](https://www.openjml.org/tutorial/Postconditions)

Inspected: Normal-return postconditions, result and clause well-definedness.

Limits: Normal-return ensures does not prove termination or exceptional postconditions.

## Source D106

[OpenJML specification-method purity](https://www.openjml.org/tutorial/MethodsInSpecifications)

Inspected: pure/spec_pure/strictly_pure/no_state distinctions, allocation, heap dependence and assignment checks.

Limits: Rolling tutorial; purity levels and trusted assumptions differ.

## Source D107

[JDK 25 Lookup access authority](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/invoke/MethodHandles.Lookup.html)

Inspected: Lookup factory creation-time checks, private-member access, delegation via handles.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D108

[Jif 3.1-era overview](https://www.cs.cornell.edu/jif/doc/jif-3.1.1/overview.html)

Inspected: Confidentiality/integrity labels, static checking, Java translation and runtime library.

Limits: Historical Java extension; page body describes 3.1.0 despite 3.1.1 URL, not JLS 25.

## Source D109

[JDK 25 CompletableFuture](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/concurrent/CompletableFuture.html)

Inspected: Completion stages, exceptional completion and cancel's ignored mayInterruptIfRunning argument.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D110

[JDK 25 ScopedValue](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/ScopedValue.html)

Inspected: Bounded dynamic binding, structured-child inheritance, immutable-or-synchronized shared values.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D111

[JDK 25 Flow.Subscription](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/concurrent/Flow.Subscription.html)

Inspected: Positive demand accounting, nonpositive request error and eventual cancellation.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D112

[JDK 25 Thread](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/Thread.html)

Inspected: Platform/virtual thread distinction, runtime scheduling and shared execution model.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D113

[JDK 25 BlockingQueue](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/concurrent/BlockingQueue.html)

Inspected: Blocking/timed/failed transfers, capacity, null exclusion, publication ordering and no intrinsic close.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D114

[Akka 2.10.23 actor model introduction](https://doc.akka.io/libraries/akka-core/current/typed/guide/actors-intro.html)

Inspected: Mailbox, state/behavior encapsulation and message-driven execution.

Limits: Rolling current URL displayed 2.10.23; not Java-enforced deep isolation.

## Source D115

[Akka 2.10.23 delivery reliability](https://doc.akka.io/libraries/akka-core/current/general/message-delivery-reliability.html)

Inspected: General tell/ask at-most-once rule, sender-receiver ordering, delivery versus business completion.

Limits: Selected primary contract read 2026-10-03; documentary only, no installation or runtime execution.

## Source D116

[Multiverse author repository](https://github.com/pveentjer/Multiverse)

Inspected: Java transactional reference/atomic transfer example and no-instrumentation design.

Limits: Rolling historical repository; exact current binary compatibility unqualified. API source routes failed; retry detail cross-checked against provider integration D117.

## Source D117

[GPars 1.2.1 Multiverse integration contract](https://gpars.org/guide/guide/single.html)

Inspected: STM atomic methods, optimistic rollback/retry, maxRetries and participating transactional data.

Limits: Primary integration-provider documentation, not a fresh Multiverse release certification.

## Source D118

[Temporal workflow execution and replay](https://docs.temporal.io/workflow-execution)

Inspected: Durable service history, recorded-event recovery, replay command checking and workflow cache rebuild.

Limits: Rolling provider contract read 2026-10-03; durable-store availability/history integrity remain assumptions.

## Source D119

[Temporal workflow determinism constraints](https://docs.temporal.io/workflow-definition)

Inspected: Deterministic command sequences, Activities for external effects and versioning strategies.

Limits: Rolling provider documentation; not arbitrary host-language determinism.

## Source D120

[Temporal Java workflow versioning](https://docs.temporal.io/develop/java/workflows/versioning)

Inspected: getVersion marker branches, incompatible-history failures and worker versioning.

Limits: Java SDK guide; v1.30.0+ is stated for optional search-attribute upserts only, not asserted for every API.

## Source D121

[Temporal Workflow ID reuse/conflict policy](https://docs.temporal.io/workflow-execution/workflowid-runid)

Inspected: Active Namespace uniqueness, Reject Duplicate retention window, default reuse and conflict policies.

Limits: Identity enforcement is not universal exactly-once external effects.

## Source D122

[Akka 2.10.23 event sourcing recovery and adapters](https://doc.akka.io/libraries/akka-core/current/typed/persistence.html)

Inspected: Recovery/snapshot tail, sequence/writer replay filtering and EventAdapter journal conversion.

Limits: Journal-plugin and application adapter scope, not arbitrary live-stack migration or universal freshness.

## Source D123

[JDK25 annotation Processor](https://docs.oracle.com/en/java/javase/25/docs/api/java.compiler/javax/annotation/processing/Processor.html)

Inspected: Processing rounds, element/model input and generated-file rounds.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D124

[JDK25 annotation Filer](https://docs.oracle.com/en/java/javase/25/docs/api/java.compiler/javax/annotation/processing/Filer.html)

Inspected: Generated source/class/resource files, originating elements and duplicate-path rejection.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D125

[Java Comment Preprocessor author README](https://github.com/raydac/java-comment-preprocessor)

Inspected: 7.3.0 configuration, Java8+, token replacement, #include, #while and #if examples.

Limits: External preprocessor; source expansion is not Java syntax or hygiene.

## Source D126

[Google AutoValue author guide](https://github.com/google/auto/blob/main/value/userguide/index.md)

Inspected: Annotated abstract Animal declaration and generated AutoValue_Animal factory implementation.

Limits: Rolling guide, Java8+; separate annotation processor, not every type derivable.

## Source D127

[JDK25 JavaCompiler](https://docs.oracle.com/en/java/javase/25/docs/api/java.compiler/javax/tools/JavaCompiler.html)

Inspected: getTask, JLS conformance, diagnostics, JavaSourceFromString construction.

Limits: Checks generated source at its later compilation; not typed quotation at generator compilation.

## Source D128

[JDK25 ToolProvider](https://docs.oracle.com/en/java/javase/25/docs/api/java.compiler/javax/tools/ToolProvider.html)

Inspected: getSystemJavaCompiler returns null without a provided compiler; JDK implementation needs jdk.compiler.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D129

[JDK25 java launcher](https://docs.oracle.com/en/java/javase/25/docs/specs/man/java.html)

Inspected: -Xmx maximum heap configuration, not total resource or step fuel.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D130

[JDK25 SecurityManager retirement](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/SecurityManager.html)

Inspected: Class description: security-policy feature no longer exists and no replacement.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D131

[Docker BuildKit Dockerfile authority boundaries](https://docs.docker.com/reference/dockerfile/)

Inspected: RUN --network=none, default security sandbox and explicit insecure entitlements.

Limits: Rolling host-tool contract; not automatic declared-input isolation or a language sandbox.

## Source D132

[JDK25 Class reflection](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/Class.html)

Inspected: Runtime class metadata, declared member lookup by names, annotations and hidden-class discovery limits.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D133

[Java25 serialization architecture](https://docs.oracle.com/en/java/javase/25/docs/specs/serialization/serial-arch.html)

Inspected: 1.7 named/type field API, 1.10 serialPersistentFields/transient, 1.12 enum and 1.13 record restrictions.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D134

[JDK25 StackWalker](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/StackWalker.html)

Inspected: Current-thread walk, default hidden reflection frames, class-reference options.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D135

[JDK25 JShell snippet recovery states](https://docs.oracle.com/en/java/javase/25/docs/api/jdk.jshell/jdk/jshell/Snippet.Status.html)

Inspected: RECOVERABLE_DEFINED versus RECOVERABLE_NOT_DEFINED and UnresolvedReferenceException.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D136

[Gradle dependency locking](https://docs.gradle.org/current/userguide/dependency_locking.html)

Inspected: 9.8.0 displayed: locked configurations, strict mode, transitive versions and changing-module limitations.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D137

[Gradle multi-project builds](https://docs.gradle.org/current/userguide/multi_project_builds.html)

Inspected: 9.8.0 displayed: settings include, project dependencies/order and per-project build logic.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D138

[Maven reproducible-build guide](https://maven.apache.org/guides/mini/guide-reproducible-builds.html)

Inspected: Plugin/toolchain/environment pinning, outputTimestamp and cross-environment rebuild checks.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D139

[Gradle dependency verification](https://docs.gradle.org/current/userguide/dependency_verification.html)

Inspected: 9.8.0 displayed: checksum/signature verification, trusted-artifact exceptions and distinct vulnerability checking.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D140

[Gradle dependency cache and offline resolution](https://docs.gradle.org/current/userguide/dependency_caching.html)

Inspected: 9.8.0 displayed: --offline resolves only cached dependencies and fails for missing entries.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D141

[OWASP Dependency-Check identification contract](https://jeremylong.github.io/DependencyCheck/general/internals.html)

Inspected: Evidence/CPE matching against NVD CVEs; confidence, false positives and false negatives.

Limits: Rolling author documentation; advisory/identification coverage, not absence-of-vulnerability proof.

## Source D142

[google-java-format author README](https://github.com/google/google-java-format)

Inspected: Rolling README: Java21 minimum, javac parsing/internal exports, deliberate non-configurable formatting algorithm.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D143

[JUnit6.1.3 overview](https://docs.junit.org/6.1.3/overview.html)

Inspected: Platform/TestEngine, Jupiter and ConsoleLauncher; Java17+ runtime.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D144

[jqwik1.10.1 user guide](https://jqwik.net/docs/current/user-guide.html)

Inspected: @Property/@ForAll examples and OFF/FULL/BOUNDED shrinking with bounded default.

Limits: External test engine; bounded searches need not yield globally minimal counterexamples.

## Source D145

[Jazzer author README](https://github.com/CodeIntelligenceTesting/jazzer)

Inspected: JVM coverage-guided libFuzzer integration, JUnit5.9+ route and host architecture requirements.

Limits: Separate instrumentation/native tooling; no claim every execution path is covered.

## Source D146

[JDK25 jdb](https://docs.oracle.com/en/java/javase/25/docs/specs/man/jdb.html)

Inspected: JPDA launch/attach, break/step/catch and virtual-thread tracking limits.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D147

[JDK25 jcmd](https://docs.oracle.com/en/java/javase/25/docs/specs/man/jcmd.html)

Inspected: JFR.start recording, duration/disk options and same-host effective-user/group attach requirements.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D148

[Eclipse JDT Language Server author README](https://github.com/eclipse-jdtls/eclipse.jdt.ls)

Inspected: Rolling README: Java21 host, Java8-25 projects, LSP analysis/navigation and build integrations.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D149

[JDK25 structured Diagnostic API](https://docs.oracle.com/en/java/javase/25/docs/api/java.compiler/javax/tools/Diagnostic.html)

Inspected: Source/position/severity/code; zero-based character offsets, one-based line/column, NOPOS and implementation-dependent nullable code.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D150

[Gradle Java plugin incremental compilation](https://docs.gradle.org/current/userguide/java_plugin.html)

Inspected: 9.8.0 displayed: class dependency invalidation, isolating/aggregating processors, Filer constraints and full-recompile fallback.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D151

[JDK25 JShell introduction](https://docs.oracle.com/en/java/javase/25/jshell/introduction-jshell.html)

Inspected: Stateful evaluation of declarations, expressions and statements with feedback.

Limits: Selected primary documentary sections read 2026-10-03; no installation, compiler or runtime execution.

## Source D152

[OpenJDK Babylon research branch](https://github.com/openjdk/babylon)

Inspected: README code-reflection branch, jdk.incubator.code module and separate JDK build.

Limits: Alternative route only: no typed staging theorem or released Java25 facility established from this README.

## Source D153

[Java 25 Files](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/nio/file/Files.html)

Inspected: Open/create, createTempFile/Directory, walkFileTree, move and access checks.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D154

[Java 25 Path](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/nio/file/Path.html)

Inspected: normalize, resolve and filesystem-dependent paths.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D155

[Java 25 InputStream](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/io/InputStream.html)

Inspected: read/readNBytes, EOF, failure and close.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D156

[Java 25 OutputStream](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/io/OutputStream.html)

Inspected: write(byte[],off,len), IOException and flush OS-buffer limit.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D157

[Java 25 BufferedReader](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/io/BufferedReader.html)

Inspected: Buffered character reads, short reads and close.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D158

[Java 25 BufferedOutputStream](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/io/BufferedOutputStream.html)

Inspected: Buffer bypass, write and flush.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D159

[Java 25 WatchService](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/nio/file/WatchService.html)

Inspected: Indexed official primary text: queue/reset, OVERFLOW, timing, ordering, repeated/lost and remote events.

Limits: Direct opens failed; official indexed text recovered the relevant contract, not an executed filesystem test.

## Source D160

[Java 25 Process](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/Process.html)

Inspected: Limited native pipe buffers, timed waits, destruction and implementation limitations.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D161

[Java 25 ProcessBuilder](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/ProcessBuilder.html)

Inspected: start, stream redirection, environment, startPipeline failure.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D162

[Java 25 Socket](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/net/Socket.html)

Inspected: Connect/read timeouts, streams and close.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D163

[Java 25 ServerSocket](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/net/ServerSocket.html)

Inspected: bind/accept, timeout, interruption and close.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D164

[Java 25 DatagramSocket](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/net/DatagramSocket.html)

Inspected: receive packet address/length, truncation and interruption.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D165

[Java 25 InetAddress](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/net/InetAddress.html)

Inspected: System resolver/provider, positive/negative/stale cache and address arrays.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D166

[Java 25 URI](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/net/URI.html)

Inspected: Raw/decoded components, quoting, ASCII encoding.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D167

[JDK 25 JSSE guide](https://docs.oracle.com/en/java/javase/25/security/java-secure-socket-extension-jsse-reference-guide.html)

Inspected: SunJSSE, endpoint identification, TrustManagerFactory trust-store search and protocol policy.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D168

[Java 25 HttpClient](https://docs.oracle.com/en/java/javase/25/docs/api/java.net.http/java/net/http/HttpClient.html)

Inspected: HTTP/1.1 and HTTP/2, response APIs, per-client pooling, cancellation attempt and resource release.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D169

[Java 25 HttpClient.Builder](https://docs.oracle.com/en/java/javase/25/docs/api/java.net.http/java/net/http/HttpClient.Builder.html)

Inspected: Connect timeout, redirect default, version preference and cookie handler.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D170

[Java 25 HttpRequest.Builder](https://docs.oracle.com/en/java/javase/25/docs/api/java.net.http/java/net/http/HttpRequest.Builder.html)

Inspected: Request timeout default and HttpTimeoutException.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D171

[Java 25 HTTP body handlers](https://docs.oracle.com/en/java/javase/25/docs/api/java.net.http/java/net/http/HttpResponse.BodyHandlers.html)

Inspected: ofInputStream, ofString, publisher and stream cleanup.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D172

[JDK 25 HTTP implementation properties](https://docs.oracle.com/en/java/javase/25/docs/api/java.net.http/module-summary.html)

Inspected: Keep-alive lifetime; HTTP/2 maxstreams concerns push streams, not universal concurrency.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D173

[Java 25 redirect policies](https://docs.oracle.com/en/java/javase/25/docs/api/java.net.http/java/net/http/HttpClient.Redirect.html)

Inspected: NEVER, NORMAL, ALWAYS and 301/302 method conversion.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D174

[OpenJDK 25 GA redirect request construction](https://raw.githubusercontent.com/openjdk/jdk/jdk-25-ga/src/java.net.http/share/classes/jdk/internal/net/http/HttpRequestImpl.java)

Inspected: newInstanceForRedirection distinguishes same scheme/authority.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D175

[OpenJDK 25 GA redirected header filter](https://raw.githubusercontent.com/openjdk/jdk/jdk-25-ga/src/java.net.http/share/classes/jdk/internal/net/http/common/Utils.java)

Inspected: ALLOWED_REDIRECT_HEADERS excluded credential and origin-related names.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D176

[Java 25 CookieManager](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/net/CookieManager.html)

Inspected: Default in-memory store, ACCEPT_ORIGINAL_SERVER and replaceable store/policy.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D177

[JDK 25 HTTP server](https://docs.oracle.com/en/java/javase/25/docs/api/jdk.httpserver/com/sun/net/httpserver/HttpServer.html)

Inspected: Literal longest-prefix contexts, executor and connection backlog.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D178

[Java 25 WebSocket](https://docs.oracle.com/en/java/javase/25/docs/api/java.net.http/java/net/http/WebSocket.html)

Inspected: Demand by invocations, fragments, sendClose versus abort.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D179

[Gson 2.13.2 builder](https://raw.githubusercontent.com/google/gson/gson-parent-2.13.2/gson/src/main/java/com/google/gson/GsonBuilder.java)

Inspected: Strictness configuration and serialization builder.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D180

[Gson author troubleshooting](https://github.com/google/gson/blob/main/Troubleshooting.md)

Inspected: Legacy leniency, malformed JSON, default Object-to-Double and number strategies.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D181

[Lightbend Config author documentation](https://github.com/lightbend/config)

Inspected: ConfigFactory.load precedence, checkValid and typed Settings example.

Limits: Current author README inspected 2026-10-03; not a claim that arbitrary external configuration is statically typed.

## Source D182

[picocli 4.7.7 manual](https://picocli.info/)

Inspected: Executable checksum example, options/positionals, subcommands, validation and usage handling.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D183

[Commons CSV format API](https://commons.apache.org/proper/commons-csv/apidocs/org/apache/commons/csv/CSVFormat.html)

Inspected: 1.14.2-SNAPSHOT documentation: RFC4180, DEFAULT/EXCEL and dialect configuration.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D184

[Commons CSV 1.14.1 lexer](https://raw.githubusercontent.com/apache/commons-csv/rel/commons-csv-1.14.1/src/main/java/org/apache/commons/csv/Lexer.java)

Inspected: Quoted-token malformed suffix/EOF, lenientEof and trailingData.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D185

[Tomlj author documentation](https://github.com/tomlj/tomlj)

Inspected: Current README: TOML 1.1.0 and 1.0 mode, errors, typed values and toToml.

Limits: Paired with inspected latest API explicitly titled 1.3.0; not the earlier 1.1.1 release.

## Source D186

[Tomlj 1.3.0 table API](https://tomlj.org/docs/java/latest/org/tomlj/TomlTable.html)

Inspected: Typed values and dotted versus literal key paths.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D187

[JDK 25 JAXP security guide](https://docs.oracle.com/en/java/javase/25/security/java-api-xml-processing-jaxp-security-guide.html)

Inspected: DOM/SAX/StAX, processing limits, external access, resolvers and FSP scope.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D188

[Java 25 compression/checksum APIs](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/zip/package-summary.html)

Inspected: ZIP/GZIP/DEFLATE streams; CRC32, CRC32C and Adler32.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D189

[Commons Compress 1.28.0 examples](https://commons.apache.org/proper/commons-compress/examples.html)

Inspected: Archive streams, unsupported entries, limited-format memory caps and statistics for bomb detection.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D190

[Commons Compress ArchiveEntry](https://commons.apache.org/proper/commons-compress/apidocs/org/apache/commons/compress/archivers/ArchiveEntry.html)

Inspected: resolveIn lexical Zip Slip rejection, raw names and unknown sizes.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D191

[Java 25 DriverManager](https://docs.oracle.com/en/java/javase/25/docs/api/java.sql/java/sql/DriverManager.html)

Inspected: Registered/service-loaded drivers, DataSource preference and connections.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D192

[Java 25 Connection](https://docs.oracle.com/en/java/javase/25/docs/api/java.sql/java/sql/Connection.html)

Inspected: Commit/rollback, isolation, auto-commit and active transaction close.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D193

[Java 25 Statement](https://docs.oracle.com/en/java/javase/25/docs/api/java.sql/java/sql/Statement.html)

Inspected: cancel depends on both DBMS and driver; SQLFeatureNotSupportedException.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D194

[H2 2.5.252 release overview](https://h2database.com/html/main.html)

Inspected: 2026-09-23 version, pure Java JAR, embedded/server and multi-version concurrency.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D195

[H2 embedded deployment and concurrency](https://h2database.com/html/features.html)

Inspected: One VM/classloader embedded access, multiple connections and interrupt/corruption warning.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D196

[Java 25 serialization versioning](https://docs.oracle.com/en/java/javase/25/docs/specs/serialization/version.html)

Inspected: Compatible field evolution, serialVersionUID and Externalizable responsibility.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D197

[Java 25 LogRecord](https://docs.oracle.com/en/java/javase/25/docs/api/java.logging/java/util/logging/LogRecord.html)

Inspected: Log record parameters and structured event metadata.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D198

[Micrometer meters](https://docs.micrometer.io/micrometer/reference/concepts/meters.html)

Inspected: 1.17.1 documentation: counters, gauges, timers and distributions.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D199

[Micrometer meter filters](https://docs.micrometer.io/micrometer/reference/concepts/meter-filters.html)

Inspected: maximumAllowableMetrics/Tags and registration policy.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D200

[Java 25 ZonedDateTime](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/time/ZonedDateTime.html)

Inspected: Gap shift and overlap offset selection.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D201

[Java 25 ZoneRulesProvider](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/time/zone/ZoneRulesProvider.html)

Inspected: Service providers, configured/latest rules and getVersions.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D202

[Java 25 Random](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/Random.html)

Inspected: Seeded repeatability and noncryptographic role.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D203

[Java 25 SecureRandom](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/security/SecureRandom.html)

Inspected: Provider/algorithm selection, nextBytes entropy and potential blocking.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D204

[JDK 25 JCA guide](https://docs.oracle.com/en/java/javase/25/security/java-cryptography-architecture-jca-reference-guide.html)

Inspected: Engine/provider architecture, algorithms, getInstance and provider selection failures.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D205

[Java 25 MessageDigest](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/security/MessageDigest.html)

Inspected: update/digest, reset and standard algorithm requirements.

Limits: Selected primary contract, inspected 2026-10-03; no execution or deployment qualification.

## Source D206

[GraalVM JDK25 Native Image](https://www.graalvm.org/jdk25/reference-manual/native-image/)

Inspected: Native executable contents, OS/architecture specificity, closed-world reachability and dynamic-feature metadata.

Limits: JDK25 URL; page navigation also advertises 25.4 innovation. Only stated Native Image mechanisms, not performance promises.

## Source D207

[GraalVM JDK25 static executable guide](https://www.graalvm.org/jdk25/reference-manual/native-image/guides/build-static-executables/)

Inspected: Linux x64 example: --static --libc=musl versus --static-nolibc and remaining libraries.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D208

[GraalVM JDK25 native shared library](https://www.graalvm.org/jdk25/reference-manual/native-image/guides/build-native-shared-library/)

Inspected: CEntryPoint static methods, primitive/pointer signatures, isolate context, generated headers and C construction.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D209

[JNI25 Invocation API](https://docs.oracle.com/en/java/javase/25/docs/specs/jni/invocation.html)

Inspected: JNI_CreateJavaVM, attach/detach, DestroyJavaVM and unsupported multiple VMs per process.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D210

[TeaVM Wasm GC loader](https://teavm.org/docs/wasm-gc-backend/loader.html)

Inspected: Wasm GC module plus generated runtime JS, browser/Worker/Node hosts, load promise and imports.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D211

[TeaVM scope and restrictions](https://www.teavm.org/docs/intro/overview.html)

Inspected: Bytecode translation and restricted reflection/resources/classloaders/JNI; not arbitrary desktop applications.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D212

[TeaVM Gradle plugin](https://www.teavm.org/docs/tooling/gradle.html)

Inspected: 0.16.0 plugin example, wasmGC generation/runtime-copy build tasks.

Limits: Rolling guide with 0.16.0 example; not proof that every loaded page is frozen to that release.

## Source D213

[TornadoVM core programming](https://tornadovm.readthedocs.io/en/latest/programming.html)

Inspected: Displayed v5.2.0-jdk21: task graphs, parallel-loop/KernelContext APIs, off-heap arrays and backend-specific operations.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D214

[TornadoVM unsupported Java features](https://tornadovm.readthedocs.io/en/latest/unsupported.html)

Inspected: Displayed v5.2.0-jdk21: recursion, general objects/allocation/traps and static TaskGraph limitations.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D215

[Eclipse JDT binding keys](https://help.eclipse.org/latest/topic/org.eclipse.jdt.doc.isv/reference/api/org/eclipse/jdt/core/dom/IBinding.html)

Inspected: getKey/isEqualTo across AST clusters; signature/containment dependence, local block indices and type-annotation erasure.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D216

[Eclipse JDT element handles](https://help.eclipse.org/latest/topic/org.eclipse.jdt.doc.isv/reference/api/org/eclipse/jdt/core/IJavaElement.html)

Inspected: getHandleIdentifier persistence across workspace sessions, handle equality and missing-element behavior.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D217

[Eclipse LTK refactoring conditions](https://help.eclipse.org/latest/topic/org.eclipse.platform.doc.isv/reference/api/org/eclipse/ltk/core/refactoring/Refactoring.html)

Inspected: checkInitialConditions/checkFinalConditions/checkAllConditions; FATAL and exception rejection before createChange.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D218

[Eclipse JDT rename descriptor](https://help.eclipse.org/latest/topic/org.eclipse.jdt.doc.isv/reference/api/org/eclipse/jdt/core/refactoring/descriptors/RenameJavaElementDescriptor.html)

Inspected: Java element-targeted rename, updateReferences and descriptor validation; external/string references remain optional.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D219

[Serena author README](https://github.com/oraios/serena)

Inspected: Java/C# language-server support, MCP stdio/HTTP clients and model/tool separation; marketing testimonials not evaluation evidence.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D220

[Serena symbol tools](https://raw.githubusercontent.com/oraios/serena/main/src/serena/tools/symbol_tools.py)

Inspected: FindSymbol/GetSymbolsOverview path/depth/body/match/character controls; overload indices; tool delegation.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D221

[Serena LSP API implementation](https://raw.githubusercontent.com/oraios/serena/main/src/serena/repl/api/lsp_api.py)

Inspected: find_symbol match overflow errors, collection rendering, restart_language_server and bounded query selectors.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D222

[Serena text output limits](https://raw.githubusercontent.com/oraios/serena/main/src/serena/util/text_utils.py)

Inspected: TextOutputUtils.limit_length rejects nonpositive caps, emits explicit overlength notice and optionally shorter representation.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D223

[Serena tool dispatch and recovery boundary](https://raw.githubusercontent.com/oraios/serena/main/src/serena/tools/tools_base.py)

Inspected: Terminated language-server restart/retry, cache-save failure logging and disabled per-edit diagnostics; not tested fault convergence.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D224

[VS Code workspace edit API](https://code.visualstudio.com/api/references/vscode-api)

Inspected: workspace.applyEdit text-only all-or-nothing versus resource-edit abort; public API is editor state, not durable transaction.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D225

[VS Code bulk text edit implementation](https://raw.githubusercontent.com/microsoft/vscode/main/src/vs/workbench/contrib/bulkEdit/browser/bulkTextEdits.ts)

Inspected: ModelEditTask expected version validation; all tasks checked before synchronous text application and grouped undo.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D226

[LSP3.17 workspace edit failure modes](https://raw.githubusercontent.com/microsoft/language-server-protocol/gh-pages/_specifications/lsp/3.17/types/workspaceEdit.md)

Inspected: Negotiated transactional/textOnlyTransactional/abort/undo distinctions; not a universal client guarantee.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D227

[LSP3.17 versioned document edits](https://raw.githubusercontent.com/microsoft/language-server-protocol/gh-pages/_specifications/lsp/3.17/types/textDocumentEdit.md)

Inspected: Document-state S_i to S_i+1 edits with OptionalVersionedTextDocumentIdentifier; no overlapping edits.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D228

[VS Code agent approval policy](https://code.visualstudio.com/docs/agents/run/approvals)

Inspected: Manual versus Allow all; tool/URL approval versus independent sandbox; terminal auto-approval is not a security boundary.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D229

[GitHub Actions Java Maven construction](https://docs.github.com/en/actions/tutorials/build-and-test-code/java-with-maven)

Inspected: Push/PR workflow, setup-java, Maven verify and test/artifact evidence.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D230

[GitHub Actions rerun contract](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/re-run-workflows-and-jobs)

Inspected: Same GITHUB_SHA/GITHUB_REF and original actor privileges; 30-day/50-rerun limits.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D231

[VS Code Java workspace reset](https://code.visualstudio.com/docs/java/java-project)

Inspected: Clean Java Language Server Workspace rebuilds dependencies; no specified fault-injection recovery guarantee.

Limits: Primary selected sections inspected 2026-10-03; rolling documentation/source unless a version is named. No installation, runtime execution, fault injection or target qualification.

## Source D232

[Multi-SWE-bench v1 task study](https://arxiv.org/html/2504.02605v1)

Inspected: Sections5.1/5.2,6.1/6.4/6.5: pinned model configurations, Java resolved rates, token/cost tables and nondeterministic-test exclusions.

Limits: Historical v1 reported study, no local reproduction, human-productivity inference or proof of language causality.

## Source D233

[JDK 27 release notes](https://www.oracle.com/java/technologies/javase/27-relnote-issues.html)

Inspected: 2026-09-15 notes: JEP 532 primitive patterns fifth preview, 531 lazy constants third preview, 533 structured concurrency seventh preview, 537 Vector API twelfth incubator; no JEP 401 entry.

Limits: Release notes list; claims remain scoped to JDK 25 unless stated.

## Source D234

[JDK 26 release notes](https://www.oracle.com/java/technologies/javase/26-relnote-issues.html)

Inspected: 2026-03-17 notes: JEP 530 primitive patterns fourth preview, 526 lazy constants second preview, 525 structured concurrency sixth preview, 529 Vector API eleventh incubator.

Limits: Release notes list only.

## Source D235

[JEP 506 Scoped Values](https://openjdk.org/jeps/506)

Inspected: Status Closed/Delivered, Release 25: finalizes the scoped-values API after four previews.

Limits: JEP page; API details in the JDK 25 documentation.

## Source D236

[JEP 218 Generics over Primitive Types](https://openjdk.org/jeps/218)

Inspected: Status Candidate (created 2014, updated 2017), no release; proposes specializing generic classes/interfaces over primitive types; full reification a non-goal; design details open.

Limits: Candidate proposal, not delivered behaviour.

## Source D237

[JEP 401 Value Classes and Objects](https://openjdk.org/jeps/401)

Inspected: Page as fetched: Status Submitted, no release, preview feature behind --enable-preview; value-object == compares field values, equals remains domain equality.

Limits: Fetched page showed an update date of 2025-09-08 and may lag later targeting; it is not in the JDK 26 or 27 release notes (D233, D234).
