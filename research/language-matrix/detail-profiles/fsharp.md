# F# detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/fsharp.md) · [Detail owner](../details/fsharp.json)

Reviewed: 2026-10-12 UTC. Scope: Rolling F#/.NET guides; current language F# 10 shipping with .NET 10 (what's-new page 2025-11-11), FSharp.Core reference docs and net-10.0 .NET API views inspected 2026-10-12; documentary only, not executed.

Pure/value-oriented and mutable/CLR features are itemized separately. Advanced unselected libraries remain unknown. 2026-10-12 check: rechecked 9 existing priority-family claims (no contradictions found; the FS0025 exhaustiveness warning was not re-verified), filled F28.derivation from unknown, added 28 subfeature answers (27 priority-family plus F16.nullability) from D6-D27 and the re-inspected tour (S13); no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | let is immutable unless mutable is explicit; functions/conditionals and rec declarations form the expression core. | [S13](../profiles/fsharp.md#source-s13) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | let is immutable unless mutable is explicit; functions/conditionals and rec declarations form the expression core. | [S13](../profiles/fsharp.md#source-s13) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | let names are usable after their declaration in the containing lexical scope; class let bindings are private, while module bindings have separate accessibility. | [D3](#source-d3) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | let is immutable unless mutable is explicit; functions/conditionals and rec declarations form the expression core. | [S13](../profiles/fsharp.md#source-s13) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | let is immutable unless mutable is explicit; functions/conditionals and rec declarations form the expression core. | [S13](../profiles/fsharp.md#source-s13) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | let is immutable unless mutable is explicit; functions/conditionals and rec declarations form the expression core. | [S13](../profiles/fsharp.md#source-s13) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | while and numeric/collection for coexist with functional recursion. | [S1](../profiles/fsharp.md#source-s1), [S13](../profiles/fsharp.md#source-s13) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | while and numeric/collection for coexist with functional recursion. | [S1](../profiles/fsharp.md#source-s1), [S13](../profiles/fsharp.md#source-s13) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | while and numeric/collection for coexist with functional recursion. | [S1](../profiles/fsharp.md#source-s1), [S13](../profiles/fsharp.md#source-s13) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.break](../detail-features/f02.md#f02break) Loop break | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Records, tuples and discriminated unions combine typed data with patterns. | [S13](../profiles/fsharp.md#source-s13) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | Records, tuples and discriminated unions combine typed data with patterns. | [S13](../profiles/fsharp.md#source-s13) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | Records, tuples and discriminated unions combine typed data with patterns. | [S13](../profiles/fsharp.md#source-s13) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Records, tuples and discriminated unions combine typed data with patterns. | [S13](../profiles/fsharp.md#source-s13) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | Records, tuples and discriminated unions combine typed data with patterns. | [S13](../profiles/fsharp.md#source-s13) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | tooling | Compiler checks pattern coverage; warning policy and partial-function behavior are not equated to proof. | [S1](../profiles/fsharp.md#source-s1), [S13](../profiles/fsharp.md#source-s13) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | A when guard is evaluated only after its pattern matches; after an or-pattern the guard applies to all alternatives. | [D7](#source-d7) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | Discriminated unions support recursive definitions such as trees. | [S13](../profiles/fsharp.md#source-s13) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | Copy-and-update record expressions build a new record copying all fields except those named (tour re-inspected 2026-10-12). | [S13](../profiles/fsharp.md#source-s13) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | language | OR patterns combine alternatives whose sides have compatible types; the documented A a \| B a example binds the same identifier in both alternatives. | [D6](#source-d6), [D7](#source-d7) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | language | Active patterns define named partitions used in matching: complete (up to seven cases), partial (option or, since F# 9, bool result) and parameterized single-case forms, without exposing representation. | [D8](#source-d8) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | language | Arrays are mutable fixed-length values, unlike immutable lists. | [S13](../profiles/fsharp.md#source-s13) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | System.Collections.Generic.List<'T> is a resizable backing-array collection available to F#; growth may reallocate, and mutation invalidates enumerators. | [D4](#source-d4), [D5](#source-d5) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | partial | Array slice notation creates a new copy; non-copying views (for example .NET Span/ArraySegment) were not reviewed. | [D15](#source-d15) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | language | Rectangular array types ('T[,], 'T[,,]) with array2D and the Array2D/Array3D/Array4D modules; higher ranks via System.Array; no multidimensional literal syntax. | [D15](#source-d15) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | language | F# list is immutable singly linked storage; cons shares the tail, indexed access traverses. | [D1](#source-d1) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | standard_library | CLR LinkedList<T> supplies a separate doubly linked representation; it is not F# list. | [D2](#source-d2) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | language | F# list is immutable singly linked storage; cons shares the tail, indexed access traverses. | [D1](#source-d1) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | platform_api | .NET Dictionary<'K,'V> is a hash table with near O(1) lookup depending on hash quality, uses EqualityComparer.Default unless a comparer is supplied, requires key hashes not to change and leaves enumeration order undefined. | [D26](#source-d26) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | standard_library | FSharp.Core Map and Set are immutable binary trees ordered by F# generic (structural) comparison or IComparable; keys/elements require comparison and Map enumerates in key order. | [D24](#source-d24), [D25](#source-d25) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | FSharp.Core Map and Set are immutable binary trees ordered by F# generic (structural) comparison or IComparable; keys/elements require comparison and Map enumerates in key order. | [D24](#source-d24), [D25](#source-d25) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | Array.create sets every element to the provided value, Array.init calls a function per index and Array.zeroCreate uses the zero value; aliasing of a shared reference value is not stated on the page. | [D15](#source-d15) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | Array.sortInPlace, sortInPlaceBy and sortInPlaceWith modify the existing array; stability and auxiliary allocation are not stated in the inspected pages. | [D15](#source-d15) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | Array.sort/sortBy/sortWith return a new sorted array; list sorts return new lists because lists are immutable. | [D14](#source-d14), [D15](#source-d15) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | standard_library | List.sortBy/Array.sortBy take a function returning the sort key; how often the key function runs is not stated. | [D14](#source-d14), [D15](#source-d15) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | Default sorts use F# generic comparison (IComparable where implemented, culture-independent strings); sortWith takes a comparison function. Ordering obligations and NaN behaviour are not stated in the inspected pages. | [D14](#source-d14), [D11](#source-d11) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | List.find returns the first match or raises KeyNotFoundException; tryFind/tryFindIndex return option; findIndex raises ArgumentException when nothing matches. | [D13](#source-d13), [D14](#source-d14) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | standard_library | List.distinct/distinctBy remove duplicates by generic hash and equality across the whole list, discarding later occurrences so the first survives. | [D13](#source-d13) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | standard_library | Typed printf-style formats check argument relationships; Unicode segmentation remains separate. | [S13](../profiles/fsharp.md#source-s13) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Curried functions/lambdas and partial application support higher-order composition. | [S13](../profiles/fsharp.md#source-s13), [S11](../profiles/fsharp.md#source-s11) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Curried functions/lambdas and partial application support higher-order composition. | [S13](../profiles/fsharp.md#source-s13), [S11](../profiles/fsharp.md#source-s11) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Closures capture let-bound values; a captured let mutable local may be promoted automatically to an 'a ref cell (opt-in warning 3180), so updates are shared through the heap cell. Synchronization is not provided. | [D18](#source-d18) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | Closures capture let-bound values; a captured let mutable local may be promoted automatically to an 'a ref cell (opt-in warning 3180), so updates are shared through the heap cell. Synchronization is not provided. | [D18](#source-d18) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Curried functions/lambdas and partial application support higher-order composition. | [S13](../profiles/fsharp.md#source-s13), [S11](../profiles/fsharp.md#source-s11) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | language | Curried functions/lambdas and partial application support higher-order composition. | [S13](../profiles/fsharp.md#source-s13), [S11](../profiles/fsharp.md#source-s11) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | language | Sequence expressions defer element production; computation builders determine other sequencing behavior. | [S13](../profiles/fsharp.md#source-s13), [S2](../profiles/fsharp.md#source-s2) |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | language | Sequence expressions defer element production; computation builders determine other sequencing behavior. | [S13](../profiles/fsharp.md#source-s13), [S2](../profiles/fsharp.md#source-s2) |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | language | Sequence expressions defer element production; computation builders determine other sequencing behavior. | [S13](../profiles/fsharp.md#source-s13), [S2](../profiles/fsharp.md#source-s2) |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | partial | Named/optional/ParamArray facilities apply to methods; ordinary curried module functions differ. | [S11](../profiles/fsharp.md#source-s11) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | partial | Named/optional/ParamArray facilities apply to methods; ordinary curried module functions differ. | [S11](../profiles/fsharp.md#source-s11) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | partial | Named/optional/ParamArray facilities apply to methods; ordinary curried module functions differ. | [S11](../profiles/fsharp.md#source-s11) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | language | Classes combine private let/do initialization with exposed members/properties and constructor chaining. | [S12](../profiles/fsharp.md#source-s12) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | Classes combine private let/do initialization with exposed members/properties and constructor chaining. | [S12](../profiles/fsharp.md#source-s12) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | Classes combine private let/do initialization with exposed members/properties and constructor chaining. | [S12](../profiles/fsharp.md#source-s12) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Classes combine private let/do initialization with exposed members/properties and constructor chaining. | [S12](../profiles/fsharp.md#source-s12) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | language | Classes combine private let/do initialization with exposed members/properties and constructor chaining. | [S12](../profiles/fsharp.md#source-s12) |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | CLR interfaces, abstract members and inherit compose checked nominal object APIs. | [S12](../profiles/fsharp.md#source-s12) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | language | Inline functions with statically resolved type parameters accept any type that has a member matching an explicit member constraint, without an interface declaration; only intrinsic members count and ordinary generics cannot use member constraints. | [D12](#source-d12), [D23](#source-d23) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | partial | F# cannot define default implementations on its interfaces; it can consume and override C# default interface methods, and abstract base classes can supply default members. | [D21](#source-d21) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | partial | Optional type extensions add members to existing types (F#-only, in scope when opened) but cannot add virtual, abstract or override members and do not satisfy SRTP member constraints; adding an interface implementation to an existing type is not documented. | [D20](#source-d20), [D12](#source-d12) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | CLR interfaces, abstract members and inherit compose checked nominal object APIs. | [S12](../profiles/fsharp.md#source-s12) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | language | CLR interfaces, abstract members and inherit compose checked nominal object APIs. | [S12](../profiles/fsharp.md#source-s12) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | language | CLR interfaces, abstract members and inherit compose checked nominal object APIs. | [S12](../profiles/fsharp.md#source-s12) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Generic inference includes measure variables; not every annotation can be omitted. | [S1](../profiles/fsharp.md#source-s1), [S6](../profiles/fsharp.md#source-s6) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Generic inference includes measure variables; not every annotation can be omitted. | [S1](../profiles/fsharp.md#source-s1), [S6](../profiles/fsharp.md#source-s6) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | Generic inference includes measure variables; not every annotation can be omitted. | [S1](../profiles/fsharp.md#source-s1), [S6](../profiles/fsharp.md#source-s6) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | language | Automatic generalization infers generic types for complete function definitions with explicit arguments and simple immutable values; other values hit the value restriction and need annotations or rewriting. | [D22](#source-d22) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Generic parameters can require equality, comparison, interfaces, explicit members (SRTP only), struct/not struct, null/not null or unmanaged types; NoEquality/NoComparison types fail the corresponding constraint. | [D12](#source-d12) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | language | Statically resolved type parameters in inline code produce one instantiation per needed type at compile time; ordinary generics compile to a single .NET generic definition instantiated at run time. | [D23](#source-d23) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | partial | F# 9 adds nullable reference types written T \| null with nullability warnings (not errors in the examples) and a not null constraint; option types remain the F#-native absence form. | [D16](#source-d16), [D12](#source-d12) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | partial | Units of measure check selected dimensional relations and erase; they are not arbitrary predicate refinement types. | [S6](../profiles/fsharp.md#source-s6) |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | Modules/namespaces and access modifiers organize declarations. | [S1](../profiles/fsharp.md#source-s1) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Modules/namespaces and access modifiers organize declarations. | [S1](../profiles/fsharp.md#source-s1) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | Modules/namespaces and access modifiers organize declarations. | [S1](../profiles/fsharp.md#source-s1) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | partial | byref/inref have escape/noncapture restrictions; a read-only alias does not prevent another writer. | [S7](../profiles/fsharp.md#source-s7) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | partial | byref/inref have escape/noncapture restrictions; a read-only alias does not prevent another writer. | [S7](../profiles/fsharp.md#source-s7) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | partial | byref/inref have escape/noncapture restrictions; a read-only alias does not prevent another writer. | [S7](../profiles/fsharp.md#source-s7) |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | language | use scopes IDisposable cleanup, independent of eventual garbage collection. | [S5](../profiles/fsharp.md#source-s5) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | The reviewed async guide uses synchronous finally handlers; builder-specific suspending disposal needs separate qualification. | unreviewed |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | language | extern/DllImport specifies native calling conventions and marshalling; native lifetime hazards remain. | [S8](../profiles/fsharp.md#source-s8) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | language | Option/Result variants coexist with exception handling and async failure. | [S1](../profiles/fsharp.md#source-s1), [S4](../profiles/fsharp.md#source-s4) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | language | Option/Result variants coexist with exception handling and async failure. | [S1](../profiles/fsharp.md#source-s1), [S4](../profiles/fsharp.md#source-s4) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | Option/Result variants coexist with exception handling and async failure. | [S1](../profiles/fsharp.md#source-s1), [S4](../profiles/fsharp.md#source-s4) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | standard_library | Result.bind chains steps and passes Error through; no FSharp.Core result builder is documented on the Result page, but user-defined computation-expression builders can supply let!-style propagation. | [D19](#source-d19), [S2](../profiles/fsharp.md#source-s2) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | platform_api | .NET Exception.InnerException records the exception that caused the current one when passed to the Exception(String, Exception) constructor. | [D27](#source-d27) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | standard_library | Async values are cold computations; explicit start and let! combine them. | [S4](../profiles/fsharp.md#source-s4) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | standard_library | Async values are cold computations; explicit start and let! combine them. | [S4](../profiles/fsharp.md#source-s4) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | standard_library | MailboxProcessor posts typed messages and supports async replies/timeouts; Error is not a supervisor. | [S9](../profiles/fsharp.md#source-s9) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | standard_library | MailboxProcessor posts typed messages and supports async replies/timeouts; Error is not a supervisor. | [S9](../profiles/fsharp.md#source-s9) |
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
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | language | Records, unions and structs receive compiler-generated Equals/GetHashCode overrides (StructuralEqualityAttribute 'confirms' this; Result carries StructuralEquality/StructuralComparison); CustomEquality marks user-defined equality. Type providers separately generate types from external data; no user-extensible deriving mechanism was found. 2026-10-12: filled from unknown. | [D9](#source-d9), [D10](#source-d10), [D19](#source-d19), [S13](../profiles/fsharp.md#source-s13) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | tooling | Fantomas and dotnet test/xUnit provide selected formatting and test workflows. | [S14](../profiles/fsharp.md#source-s14), [S15](../profiles/fsharp.md#source-s15) |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | tooling | Fantomas and dotnet test/xUnit provide selected formatting and test workflows. | [S14](../profiles/fsharp.md#source-s14), [S15](../profiles/fsharp.md#source-s15) |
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
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | partial | Native AOT includes a CLR runtime closure with trimming/dynamic-code restrictions; F# library compatibility must be qualified. | [S16](../profiles/fsharp.md#source-s16) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | partial | Native AOT includes a CLR runtime closure with trimming/dynamic-code restrictions; F# library compatibility must be qualified. | [S16](../profiles/fsharp.md#source-s16) |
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

## Source D3

[F# let bindings](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/functions/let-bindings)

Inspected: Scope after definition, module/class/local distinctions and nested function examples.

Limits: Selected primary documentary sections; no compiler/runtime execution.

## Source D4

[.NET List constructors with F# signatures](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.list-1.-ctor?view=net-10.0)

Inspected: F# callable constructors and resizable backing-array/capacity rules.

Limits: Selected primary documentary sections; no compiler/runtime execution.

## Source D5

[.NET List enumeration](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.list-1.getenumerator?view=net-10.0)

Inspected: Enumerator invalidation after collection mutation.

Limits: Selected primary documentary sections; no compiler/runtime execution.

## Source D1

[F# lists](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/lists)

Inspected: Immutable singly linked lists, cons, head/tail and indexing traversal.

Limits: Selected documentary review; no execution or benchmark.

## Source D2

[.NET LinkedList<T>](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.linkedlist-1?view=net-10.0)

Inspected: Doubly linked CLR collection; separate from F# list.

Limits: Selected documentary review; no execution or benchmark.

## Source D6

[F# pattern matching](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/pattern-matching)

Inspected: Pattern kinds table (OR, AND, cons, list, array, tuple, record, type test, null, nameof), OR-pattern type compatibility, active-pattern pointer, F# 9 Null/NonNull patterns; page footer 2025-10-17.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D7

[F# match expressions](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/match-expressions)

Inspected: Patterns should cover all inputs; when guards evaluated only after the pattern matches; a guard after an or-pattern applies to all alternatives (A a | B a binds a in both).

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D8

[F# active patterns](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/active-patterns)

Inspected: Complete active patterns (up to seven partitions), partial patterns returning option or (F# 9) bool, parameterized single-case patterns, struct partial patterns.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D9

[FSharp.Core StructuralEqualityAttribute](https://fsharp.github.io/fsharp-core-docs/reference/fsharp-core-structuralequalityattribute.html)

Inspected: Attribute on a record, union or struct type confirms automatic generation of Equals(obj) and GetHashCode() overrides.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D10

[FSharp.Core CustomEqualityAttribute](https://fsharp.github.io/fsharp-core-docs/reference/fsharp-core-customequalityattribute.html)

Inspected: Attribute marking a type with a user-defined equality implementation.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D11

[FSharp.Core Operators](https://fsharp.github.io/fsharp-core-docs/reference/fsharp-core-operators.html)

Inspected: hash returns equal hashes for values equal by =; generic compare; structural (=) and (<); failwith and invalidArg.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D12

[F# constraints](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/generics/constraints)

Inspected: equality and comparison constraints (NoEquality/NoComparison exclusions, IComparable/array rules), explicit member constraints satisfied only by intrinsic members, struct/not struct, null/not null, unmanaged.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D13

[FSharp.Core List module](https://fsharp.github.io/fsharp-core-docs/reference/fsharp-collections-listmodule.html)

Inspected: distinct/distinctBy by generic hash and equality discarding later occurrences, find raising KeyNotFoundException, findIndex raising ArgumentException, contains.

Limits: Fetched page text was truncated alphabetically before the sort/partition entries; only the listed functions were inspected. No execution.

## Source D14

[F# lists](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/lists)

Inspected: Sort operations using generic comparison (IComparable, culture-independent strings), sortBy/sortWith, find/tryFind/tryFindIndex, immutability and O(n) element access.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D15

[F# arrays](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/arrays)

Inspected: Array.create/init/zeroCreate, slices creating new copies, sort/sortBy/sortWith returning new arrays versus sortInPlace variants, array2D and Array2D/3D/4D modules.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D16

[What's new in F# 9](https://learn.microsoft.com/en-us/dotnet/fsharp/whats-new/fsharp-9)

Inspected: Nullable reference types (string | null) with nullability warnings, .Is* union properties, bool-returning partial active patterns, empty-bodied computation expressions.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D17

[What's new in F# 10](https://learn.microsoft.com/en-us/dotnet/fsharp/whats-new/fsharp-10)

Inspected: F# 10 ships with .NET 10 and Visual Studio 2026; scoped #nowarn/#warnon, optional ReturnFromFinal/YieldFromFinal tail calls in computation expressions, and! in task expressions.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D18

[F# values](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/values/)

Inspected: Immutable let by default; mutable values captured by closures may be promoted to 'a ref, with opt-in warning 3180.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D19

[F# Result type](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/results)

Inspected: Result<'T,'TError> struct union carrying StructuralEquality and StructuralComparison attributes; Result.bind railway-style chaining; no builder documented on the page.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D20

[F# type extensions](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/type-extensions)

Inspected: Intrinsic versus optional extensions, F#-only optional extension scope, no virtual/abstract/override members, SRTP and constructor limitations, extension-method resolution.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D21

[F# interfaces](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/interfaces)

Inspected: Abstract-only F# interfaces, class and object-expression implementations, no F#-defined default interface methods, consumption/override of C# default interface methods, upcast to call, interface inheritance.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D22

[F# automatic generalization](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/generics/automatic-generalization)

Inspected: Generalization of complete function definitions and simple immutable values, value restriction and four workarounds.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D23

[F# statically resolved type parameters](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/generics/statically-resolved-type-parameters)

Inspected: Compile-time resolution restricted to inline functions/members, member constraints, one instantiation per needed type versus a single run-time generic.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D24

[FSharp.Core Map](https://fsharp.github.io/fsharp-core-docs/reference/fsharp-collections-fsharpmap-2.html)

Inspected: Immutable binary-tree maps ordered by F# generic comparison or IComparable; key-ordered Keys/Values; comparison requirement on keys.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D25

[FSharp.Core Set](https://fsharp.github.io/fsharp-core-docs/reference/fsharp-collections-fsharpset-1.html)

Inspected: Immutable binary-tree sets ordered by F# generic comparison or IComparable; comparison requirement on elements.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler/runtime execution or benchmark.

## Source D26

[.NET Dictionary<TKey,TValue>](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.dictionary-2?view=net-10.0)

Inspected: Hash-table implementation, near O(1) retrieval depending on hash quality, equality comparer and key-hash stability requirements, undefined enumeration order.

Limits: .NET platform API documentation (net-10.0 view) usable from F#; not an F#-specific guarantee; no execution.

## Source D27

[.NET Exception.InnerException](https://learn.microsoft.com/en-us/dotnet/api/system.exception.innerexception?view=net-10.0)

Inspected: InnerException holds the exception that caused the current one, set through the Exception(String, Exception) constructor; F# property signature.

Limits: .NET platform API documentation (net-10.0 view) usable from F#; not an F#-specific guarantee; no execution.
