# MoonBit detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/moonbit.md) · [Detail owner](../details/moonbit.json)

Reviewed: 2026-12-14 UTC. Scope: November 26, 2026 MoonBit 1.0 release candidate announcement; December 14 UTC documentation cefdf211, core aeb356bf and Moon d0681e47. Selected implementation and source review, not one matched distribution. Async and proof support are version-sensitive. No MoonBit execution.

Source and declaration evidence only. APIs are not available on every target by implication. A release-candidate announcement, later main-line sources and implementation-specific observations are distinguished in the linked sources. Omitted entries are not negative findings.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | let mut permits reassignment; let does not prevent changes through mutable contents. | [S2](../profiles/moonbit.md#source-s2), [S3](../profiles/moonbit.md#source-s3) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | let mut permits reassignment; let does not prevent changes through mutable contents. | [S2](../profiles/moonbit.md#source-s2), [S3](../profiles/moonbit.md#source-s3) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | const declarations are top level, separate from local immutable bindings. | [S2](../profiles/moonbit.md#source-s2) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | Functions have explicit signatures at package scope. An if expression selects branches with a common result type. | [S2](../profiles/moonbit.md#source-s2), [S3](../profiles/moonbit.md#source-s3) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | Functions have explicit signatures at package scope. An if expression selects branches with a common result type. | [S2](../profiles/moonbit.md#source-s2), [S3](../profiles/moonbit.md#source-s3) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | A failing guard returns the else result without running the remaining statements. | [S3](../profiles/moonbit.md#source-s3) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Local functions may refer to themselves; mutually recursive locals use letrec and and. | [S3](../profiles/moonbit.md#source-s3) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | A while loop can exit with break or skip the rest of an iteration with continue. | [S3](../profiles/moonbit.md#source-s3) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | State initialization, condition and update are individually optional; omitting the condition permits unbounded iteration. | [S3](../profiles/moonbit.md#source-s3) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | for-in consumes an iterable, including ranges and destructurable loop bindings. | [S3](../profiles/moonbit.md#source-s3) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | State initialization, condition and update are individually optional; omitting the condition permits unbounded iteration. | [S3](../profiles/moonbit.md#source-s3) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | A while loop can exit with break or skip the rest of an iteration with continue. | [S3](../profiles/moonbit.md#source-s3) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | A while loop can exit with break or skip the rest of an iteration with continue. | [S3](../profiles/moonbit.md#source-s3) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | language | Labelled break and continue can address an outer loop, unlike an unqualified inner exit. | [S3](../profiles/moonbit.md#source-s3) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | language | Normal exhaustion evaluates nobreak; an early break must supply a compatible value for a value-producing loop. | [S3](../profiles/moonbit.md#source-s3) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | Labelled break and continue can address an outer loop, unlike an unqualified inner exit. | [S3](../profiles/moonbit.md#source-s3) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | language | Normal exhaustion evaluates nobreak; an early break must supply a compatible value for a value-producing loop. | [S3](../profiles/moonbit.md#source-s3) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | partial | Proof mode supports preserved invariants and proof_yield in a restricted fragment, not a general runtime termination guarantee. | [S7](../profiles/moonbit.md#source-s7) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Named struct fields can be initialized and updated by a struct update expression. This does not establish deep copying. | [S3](../profiles/moonbit.md#source-s3) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | Tuple products can be decomposed in patterns, including iteration bindings. | [S3](../profiles/moonbit.md#source-s3) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | Enum cases may be nullary or carry typed fields. Open or extensible declarations need separate handling. | [S3](../profiles/moonbit.md#source-s3) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | Enum cases may be nullary or carry typed fields. Open or extensible declarations need separate handling. | [S3](../profiles/moonbit.md#source-s3) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Tuple products can be decomposed in patterns, including iteration bindings. | [S3](../profiles/moonbit.md#source-s3) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | Match supports alternatives with bindings and guard conditions; failure proceeds to other cases. | [S3](../profiles/moonbit.md#source-s3) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | language | For non-exhaustive library enums, clients must cover known cases plus Type::.. for future cases. Regex coverage has its own diagnostic. | [S3](../profiles/moonbit.md#source-s3) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | Match supports alternatives with bindings and guard conditions; failure proceeds to other cases. | [S3](../profiles/moonbit.md#source-s3) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | Named struct fields can be initialized and updated by a struct update expression. This does not establish deep copying. | [S3](../profiles/moonbit.md#source-s3) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | language | Match supports alternatives with bindings and guard conditions; failure proceeds to other cases. | [S3](../profiles/moonbit.md#source-s3) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | standard_library | FixedArray has a fixed extent; Array grows. The viewed growth helper tries doubling then falls back to the requested capacity. | [S3](../profiles/moonbit.md#source-s3), [S14](../profiles/moonbit.md#source-s14) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | FixedArray has a fixed extent; Array grows. The viewed growth helper tries doubling then falls back to the requested capacity. | [S3](../profiles/moonbit.md#source-s3), [S14](../profiles/moonbit.md#source-s14) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | standard_library | ArrayView references a half-open region. Read-only access does not freeze the original. MutArrayView permits updates. | [S3](../profiles/moonbit.md#source-s3), [S15](../profiles/moonbit.md#source-s15) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | Core Map uses hashing and preserves insertion order; this is not an ordered-key tree. | [S3](../profiles/moonbit.md#source-s3) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.set](../detail-features/f04.md#f04set) Sets | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | standard_library | ArrayView.get returns None when negative or past the end. The subsequent unsafe_get assumes bounds. | [S15](../profiles/moonbit.md#source-s15) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | MutArrayView.sort_by_key dispatches to an unstable quicksort helper. It rearranges the view, not a promised zero-allocation operation. | [S16](../profiles/moonbit.md#source-s16) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | stable_sort_by delegates to a TimSort helper; documents equal-key stability, worst-case O(n log n) and O(n) auxiliary space. | [S16](../profiles/moonbit.md#source-s16) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | standard_library | MutArrayView.sort_by_key dispatches to an unstable quicksort helper. It rearranges the view, not a promised zero-allocation operation. | [S16](../profiles/moonbit.md#source-s16) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | standard_library | MutArrayView.sort_by_key dispatches to an unstable quicksort helper. It rearranges the view, not a promised zero-allocation operation. | [S16](../profiles/moonbit.md#source-s16) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | stable_sort_by delegates to a TimSort helper; documents equal-key stability, worst-case O(n log n) and O(n) auxiliary space. | [S16](../profiles/moonbit.md#source-s16) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | ArrayView.search_by returns Some(first matching index) or None, traversing in input order until a match or error. | [S15](../profiles/moonbit.md#source-s15) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | standard_library | On sorted input the inspected half-open loop halves the interval, converging at the first equal index or insertion point. Ok versus Err distinguishes them. No claim of a public upper-bound guarantee. | [S14](../profiles/moonbit.md#source-s14), [S15](../profiles/moonbit.md#source-s15) |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | standard_library | On sorted input the inspected half-open loop halves the interval, converging at the first equal index or insertion point. Ok versus Err distinguishes them. No claim of a public upper-bound guarantee. | [S14](../profiles/moonbit.md#source-s14), [S15](../profiles/moonbit.md#source-s15) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | language | Bytes is immutable binary data; String holds UTF-16 code units. Character positions and code-unit offsets can differ. | [S3](../profiles/moonbit.md#source-s3), [S17](../profiles/moonbit.md#source-s17) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | language | Bytes is immutable binary data; String holds UTF-16 code units. Character positions and code-unit offsets can differ. | [S3](../profiles/moonbit.md#source-s3), [S17](../profiles/moonbit.md#source-s17) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | language | Byte literals can interpolate expressions; this is not a locale-sensitive formatting guarantee. | [S3](../profiles/moonbit.md#source-s3) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | language | Pattern literals, regex match and lexing forms distinguish string and byte inputs. No worst-case timing inferred. | [S3](../profiles/moonbit.md#source-s3) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | standard_library | String.find returns an optional position and view takes optional offsets. Not a grapheme search or a claim about invalid boundaries. | [S17](../profiles/moonbit.md#source-s17) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | String.find returns an optional position and view takes optional offsets. Not a grapheme search or a claim about invalid boundaries. | [S17](../profiles/moonbit.md#source-s17) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | Signed and unsigned integer widths coexist with Float and Double. Integer literals can take a contextual type. | [S3](../profiles/moonbit.md#source-s3) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | language | Signed and unsigned integer widths coexist with Float and Double. Integer literals can take a contextual type. | [S3](../profiles/moonbit.md#source-s3) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | language | BigInt literals use the N suffix. No performance or allocation bound reviewed. | [S3](../profiles/moonbit.md#source-s3) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | Signed and unsigned integer widths coexist with Float and Double. Integer literals can take a contextual type. | [S3](../profiles/moonbit.md#source-s3) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | standard_library | The builtin interface lists left and right shifts for Int32 and UInt32; invalid counts not investigated. | [S17](../profiles/moonbit.md#source-s17) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Anonymous local functions can be used as values; function types can be arguments and results. | [S3](../profiles/moonbit.md#source-s3) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Anonymous local functions can be used as values; function types can be arguments and results. | [S3](../profiles/moonbit.md#source-s3) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | The iterator example retains and updates surrounding Fibonacci state. This does not establish general escape or sharing rules. | [S3](../profiles/moonbit.md#source-s3) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | The iterator example retains and updates surrounding Fibonacci state. This does not establish general escape or sharing rules. | [S3](../profiles/moonbit.md#source-s3) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Callbacks are values; placeholders abstract selected arguments and preserve the others. | [S3](../profiles/moonbit.md#source-s3) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | language | Callbacks are values; placeholders abstract selected arguments and preserve the others. | [S3](../profiles/moonbit.md#source-s3) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | language | Iter supplies lazy or unbounded traversal in for-in and can be limited before collecting. | [S3](../profiles/moonbit.md#source-s3) |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | language | Iter supplies lazy or unbounded traversal in for-in and can be limited before collecting. | [S3](../profiles/moonbit.md#source-s3) |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | language | Collection comprehensions can materialize a result; iterator comprehensions delay iteration until consumed. | [S3](../profiles/moonbit.md#source-s3) |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | standard_library | Iter.map and Iter.filter defer transformations and tests to consumption. Traversal costs depend on demand, not a promise of fusion. | [S3](../profiles/moonbit.md#source-s3) |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | standard_library | Iter.map and Iter.filter defer transformations and tests to consumption. Traversal costs depend on demand, not a promise of fusion. | [S3](../profiles/moonbit.md#source-s3) |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | standard_library | The ArrayView forward fold starts from init and threads each result in iteration order. Empty input preserves init; rev_fold is separate. | [S15](../profiles/moonbit.md#source-s15) |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | language | Calls can label arguments. Optional arguments can supply a default or use the no-default optional form. | [S3](../profiles/moonbit.md#source-s3) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | language | Calls can label arguments. Optional arguments can supply a default or use the no-default optional form. | [S3](../profiles/moonbit.md#source-s3) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | Structs can define named custom constructors. Construction permissions depend on visibility. | [S3](../profiles/moonbit.md#source-s3), [S5](../profiles/moonbit.md#source-s5) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | Abstract types hide representation. Public read-only types can expose data but withhold mutation and construction. Fields can be private. | [S5](../profiles/moonbit.md#source-s5) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | language | Abstract types hide representation. Public read-only types can expose data but withhold mutation and construction. Fields can be private. | [S5](../profiles/moonbit.md#source-s5) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Methods resolve from receiver types and selected operators can be overloaded, including indexing forms. | [S4](../profiles/moonbit.md#source-s4) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | partial | Local methods can shadow a method with a warning; attaching selected trait methods with extend is distinct from an impl. | [S4](../profiles/moonbit.md#source-s4) |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | language | Methods resolve from receiver types and selected operators can be overloaded, including indexing forms. | [S4](../profiles/moonbit.md#source-s4) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Traits specify methods, allow supertraits and can supply overridable defaults. | [S4](../profiles/moonbit.md#source-s4) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | language | Traits specify methods, allow supertraits and can supply overridable defaults. | [S4](../profiles/moonbit.md#source-s4) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | partial | Public-open traits admit implementations from other packages, unlike sealed ones. This alone does not settle orphan rules. | [S4](../profiles/moonbit.md#source-s4), [S5](../profiles/moonbit.md#source-s5) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | A trait object hides the concrete representation and dispatches through the trait. Layout not inferred. | [S4](../profiles/moonbit.md#source-s4) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | language | A trait object hides the concrete representation and dispatches through the trait. Layout not inferred. | [S4](../profiles/moonbit.md#source-s4) |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Parameterized types such as Array and generic functions can use trait constraints. No commitment to a compilation strategy. | [S3](../profiles/moonbit.md#source-s3), [S4](../profiles/moonbit.md#source-s4) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Parameterized types such as Array and generic functions can use trait constraints. No commitment to a compilation strategy. | [S3](../profiles/moonbit.md#source-s3), [S4](../profiles/moonbit.md#source-s4) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | Local function parameters and results are often inferred, not necessarily general whole-program inference. | [S3](../profiles/moonbit.md#source-s3) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Parameterized types such as Array and generic functions can use trait constraints. No commitment to a compilation strategy. | [S3](../profiles/moonbit.md#source-s3), [S4](../profiles/moonbit.md#source-s4) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | partial | Option explicitly represents absence; the FFI and nullability of all foreign values are not established by that. | [S3](../profiles/moonbit.md#source-s3), [S9](../profiles/moonbit.md#source-s9) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | partial | is patterns and guard can bind a matched payload in succeeding code, not unrestricted flow typing. | [S3](../profiles/moonbit.md#source-s3) |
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
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | partial | Experimental proof_decrease can express descent in proof-enabled code. No totality requirement on ordinary functions. | [S7](../profiles/moonbit.md#source-s7) |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | Packages provide namespaces; a module is a publication unit. Internal packages and visibility limit access. | [S5](../profiles/moonbit.md#source-s5), [S30](../profiles/moonbit.md#source-s30) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Packages provide namespaces; a module is a publication unit. Internal packages and visibility limit access. | [S5](../profiles/moonbit.md#source-s5), [S30](../profiles/moonbit.md#source-s30) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | Packages provide namespaces; a module is a publication unit. Internal packages and visibility limit access. | [S5](../profiles/moonbit.md#source-s5), [S30](../profiles/moonbit.md#source-s30) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | partial | Experimental virtual packages use interface files for build-time replacement of plain functions. Not a general dynamic ABI. | [S5](../profiles/moonbit.md#source-s5) |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | unknown | A borrowed FFI argument changes reference-count obligations. No general static shared access guarantee follows from that convention. | [S9](../profiles/moonbit.md#source-s9) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | language | Defers run in reverse order. errdefer runs on raised error or cancellation, not ordinary return, break or continue. Its own error can replace the first. | [S3](../profiles/moonbit.md#source-s3) |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | language | Defers run in reverse order. errdefer runs on raised error or cancellation, not ordinary return, break or continue. Its own error can replace the first. | [S3](../profiles/moonbit.md#source-s3) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | partial | Async cleanup may be cancelled before completing. E0098 warns and recommends protecting only bounded work. Task-group defer accepts nocancel actions. | [S3](../profiles/moonbit.md#source-s3), [S11](../profiles/moonbit.md#source-s11), [S29](../profiles/moonbit.md#source-s29) |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | partial | Async cleanup may be cancelled before completing. E0098 warns and recommends protecting only bounded work. Task-group defer accepts nocancel actions. | [S3](../profiles/moonbit.md#source-s3), [S11](../profiles/moonbit.md#source-s11), [S29](../profiles/moonbit.md#source-s29) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | unknown | JS and WasmGC reuse host GC. The guide does not specify a tracing algorithm or collection behavior. | [S9](../profiles/moonbit.md#source-s9) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | partial | C and linear Wasm use counted managed values. Calling conventions distinguish borrowed from owned arguments. | [S9](../profiles/moonbit.md#source-s9) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | partial | C's external object helper accepts a finalizer for the payload. Do not treat this as a deterministic scope exit. | [S9](../profiles/moonbit.md#source-s9) |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | language | Target-dependent foreign calls and callbacks include a closed-function FuncRef requirement. No universal retained callback lifetime. | [S9](../profiles/moonbit.md#source-s9) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | language | Target-dependent foreign calls and callbacks include a closed-function FuncRef requirement. No universal retained callback lifetime. | [S9](../profiles/moonbit.md#source-s9) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | language | Option distinguishes presence from absence; Result carries success or failure as data. A raised error can be captured as Result. | [S3](../profiles/moonbit.md#source-s3), [S6](../profiles/moonbit.md#source-s6) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | language | Option distinguishes presence from absence; Result carries success or failure as data. A raised error can be captured as Result. | [S3](../profiles/moonbit.md#source-s3), [S6](../profiles/moonbit.md#source-s6) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | raise marks a throwing function with a specific error or a less precise Error. Try/catch can handle propagation; cancellation is distinct. | [S6](../profiles/moonbit.md#source-s6), [S10](../profiles/moonbit.md#source-s10) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | language | raise marks a throwing function with a specific error or a less precise Error. Try/catch can handle propagation; cancellation is distinct. | [S6](../profiles/moonbit.md#source-s6), [S10](../profiles/moonbit.md#source-s10) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | language | raise marks a throwing function with a specific error or a less precise Error. Try/catch can handle propagation; cancellation is distinct. | [S6](../profiles/moonbit.md#source-s6), [S10](../profiles/moonbit.md#source-s10) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | language | The manual separates panic from recovering raised errors. Platform termination and unwinding policies not generalized. | [S6](../profiles/moonbit.md#source-s6) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | partial | Proof-enabled code can express preconditions, postconditions and loop facts passed via Why3. Unbounded integers, imports and axioms limit conclusions. | [S7](../profiles/moonbit.md#source-s7), [S8](../profiles/moonbit.md#source-s8) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | partial | Proof-enabled code can express preconditions, postconditions and loop facts passed via Why3. Unbounded integers, imports and axioms limit conclusions. | [S7](../profiles/moonbit.md#source-s7), [S8](../profiles/moonbit.md#source-s8) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | language | Failure and cancellation are distinct: noraise on an async function does not by itself exclude cancellation. | [S6](../profiles/moonbit.md#source-s6), [S10](../profiles/moonbit.md#source-s10) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | language | raise? tracks the ordinary failure effect of callbacks. This is not general handler or effect-row polymorphism. | [S6](../profiles/moonbit.md#source-s6), [S15](../profiles/moonbit.md#source-s15) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | partial | Proof-enabled code can express preconditions, postconditions and loop facts passed via Why3. Unbounded integers, imports and axioms limit conclusions. | [S7](../profiles/moonbit.md#source-s7), [S8](../profiles/moonbit.md#source-s8) |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | language | Async functions suspend at asynchronous calls; the syntax need not contain an await keyword. | [S10](../profiles/moonbit.md#source-s10) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | standard_library | TaskGroup.spawn gives a Task with wait and try_wait. Background spawning need not give such a handle. | [S12](../profiles/moonbit.md#source-s12), [S29](../profiles/moonbit.md#source-s29) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | standard_library | Group exit waits for child termination. Failures normally cancel siblings, with distinct background and allowed-failure behavior. | [S10](../profiles/moonbit.md#source-s10), [S12](../profiles/moonbit.md#source-s12) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | standard_library | Group exit waits for child termination. Failures normally cancel siblings, with distinct background and allowed-failure behavior. | [S10](../profiles/moonbit.md#source-s10), [S12](../profiles/moonbit.md#source-s12) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | standard_library | with_timeout and its optional form bound operations through cancellation; cleanup can delay actual return. | [S11](../profiles/moonbit.md#source-s11), [S13](../profiles/moonbit.md#source-s13) |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | Async Mutex has acquire, try_acquire and release. Neither scheduler fairness nor inter-thread exclusion is inferred. | [S29](../profiles/moonbit.md#source-s29) |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F27

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F27.supervision](../detail-features/f27.md#f27supervision) Supervision trees | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F27.restart_policy](../detail-features/f27.md#f27restart_policy) Bounded restart policies | partial | The async group exposes spawn_loop with retry method, fatal-error predicate and retry cap; not durable process supervision. | [S13](../profiles/moonbit.md#source-s13), [S29](../profiles/moonbit.md#source-s29) |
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
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | language | Derive emits constrained implementations such as Eq and Debug. Field types still have to meet trait requirements. | [S18](../profiles/moonbit.md#source-s18) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | partial | The project describes restricting macros via Wasm. This is not a capability audit of macros or pre-build commands. | [S1](../profiles/moonbit.md#source-s1), [S23](../profiles/moonbit.md#source-s23) |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | tooling | Package configuration can choose files and conditional imports by target before execution. | [S23](../profiles/moonbit.md#source-s23) |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | language | Attributes configure derivation, including JSON representations. JSON arguments are described as unstable, not a reflection API. | [S18](../profiles/moonbit.md#source-s18), [S32](../profiles/moonbit.md#source-s32) |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | language | Attributes configure derivation, including JSON representations. JSON arguments are described as unstable, not a reflection API. | [S18](../profiles/moonbit.md#source-s18), [S32](../profiles/moonbit.md#source-s32) |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | Core async provides open modes, File.close and walk with concurrency and failure options. Filesystem containment is unverified. | [S25](../profiles/moonbit.md#source-s25) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | standard_library | Core async exposes process spawning with task groups, cancellation and environment options and pipe_between_process. Drain and failure behavior not executed. | [S26](../profiles/moonbit.md#source-s26) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | standard_library | Core async exposes TCP connection and UDP client operations. Transport security and supported host combinations require separate checks. | [S27](../profiles/moonbit.md#source-s27) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | standard_library | Core async exposes Client calls, Server.accept, streaming requests and explicit close. Authentication, connection reuse and request limits not inferred. | [S28](../profiles/moonbit.md#source-s28) |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | standard_library | JSON values and derived FromJson/ToJson support structured data. Representation choices are not a stable wire format by default. | [S3](../profiles/moonbit.md#source-s3), [S18](../profiles/moonbit.md#source-s18) |
| [F30.database](../detail-features/f30.md#f30database) Database access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.cryptography](../detail-features/f30.md#f30cryptography) Cryptographic primitives | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.configuration](../detail-features/f30.md#f30configuration) Configuration and environment | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.logging](../detail-features/f30.md#f30logging) Logging and tracing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.serialization](../detail-features/f30.md#f30serialization) Structured serialization | standard_library | JSON values and derived FromJson/ToJson support structured data. Representation choices are not a stable wire format by default. | [S3](../profiles/moonbit.md#source-s3), [S18](../profiles/moonbit.md#source-s18) |
| [F30.buffered_io](../detail-features/f30.md#f30buffered_io) Buffered stream IO | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.paths](../detail-features/f30.md#f30paths) Path manipulation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.directory_walk](../detail-features/f30.md#f30directory_walk) Directory traversal | standard_library | Core async provides open modes, File.close and walk with concurrency and failure options. Filesystem containment is unverified. | [S25](../profiles/moonbit.md#source-s25) |
| [F30.temporary_files](../detail-features/f30.md#f30temporary_files) Temporary files and directories | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.atomic_file_replace](../detail-features/f30.md#f30atomic_file_replace) Atomic file replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.file_watching](../detail-features/f30.md#f30file_watching) File change notifications | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.cli_arguments](../detail-features/f30.md#f30cli_arguments) Command line parsing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.subprocess_pipes](../detail-features/f30.md#f30subprocess_pipes) Subprocess streams and lifecycle | standard_library | Core async exposes process spawning with task groups, cancellation and environment options and pipe_between_process. Drain and failure behavior not executed. | [S26](../profiles/moonbit.md#source-s26) |
| [F30.tcp](../detail-features/f30.md#f30tcp) TCP connections and listeners | standard_library | Core async exposes TCP connection and UDP client operations. Transport security and supported host combinations require separate checks. | [S27](../profiles/moonbit.md#source-s27) |
| [F30.udp](../detail-features/f30.md#f30udp) UDP datagrams | standard_library | Core async exposes TCP connection and UDP client operations. Transport security and supported host combinations require separate checks. | [S27](../profiles/moonbit.md#source-s27) |
| [F30.dns](../detail-features/f30.md#f30dns) Name resolution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.url_processing](../detail-features/f30.md#f30url_processing) URL parsing and encoding | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.tls](../detail-features/f30.md#f30tls) TLS connections | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_client](../detail-features/f30.md#f30http_client) HTTP requests | standard_library | Core async exposes Client calls, Server.accept, streaming requests and explicit close. Authentication, connection reuse and request limits not inferred. | [S28](../profiles/moonbit.md#source-s28) |
| [F30.http_server](../detail-features/f30.md#f30http_server) HTTP serving | standard_library | Core async exposes Client calls, Server.accept, streaming requests and explicit close. Authentication, connection reuse and request limits not inferred. | [S28](../profiles/moonbit.md#source-s28) |
| [F30.http_streaming](../detail-features/f30.md#f30http_streaming) HTTP body streaming | standard_library | Core async exposes Client calls, Server.accept, streaming requests and explicit close. Authentication, connection reuse and request limits not inferred. | [S28](../profiles/moonbit.md#source-s28) |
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
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | Moon resolves and publishes modules. The module guide recommends moon.work for local dependencies, not equivalent to a reproducible artifact pin. | [S22](../profiles/moonbit.md#source-s22), [S30](../profiles/moonbit.md#source-s30) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | tooling | Moon resolves and publishes modules. The module guide recommends moon.work for local dependencies, not equivalent to a reproducible artifact pin. | [S22](../profiles/moonbit.md#source-s22), [S30](../profiles/moonbit.md#source-s30) |
| [F31.reproducible_build](../detail-features/f31.md#f31reproducible_build) Reproducible build support | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.offline_build](../detail-features/f31.md#f31offline_build) Offline builds | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.vulnerability_audit](../detail-features/f31.md#f31vulnerability_audit) Dependency vulnerability auditing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.build_sandbox](../detail-features/f31.md#f31build_sandbox) Build sandboxing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F32

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | tooling | moon fmt and moon test are distinct. Snapshot update mode writes expected data rather than verifying its independence. | [S19](../profiles/moonbit.md#source-s19), [S24](../profiles/moonbit.md#source-s24) |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | tooling | moon fmt and moon test are distinct. Snapshot update mode writes expected data rather than verifying its independence. | [S19](../profiles/moonbit.md#source-s19), [S24](../profiles/moonbit.md#source-s24) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | standard_library | Properties can generate and shrink inputs using Arbitrary and Shrink. Keep reduced cases as independent regressions. | [S19](../profiles/moonbit.md#source-s19) |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | partial | The check implementation collects JSON diagnostics and separate hidden counts. Stable codes and offsets across versions were not established. | [S21](../profiles/moonbit.md#source-s21) |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | tooling | Build targets include native, linear Wasm and WasmGC. Inspect host imports, memory representation and target features separately. | [S9](../profiles/moonbit.md#source-s9), [S24](../profiles/moonbit.md#source-s24) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | tooling | Build targets include native, linear Wasm and WasmGC. Inspect host imports, memory representation and target features separately. | [S9](../profiles/moonbit.md#source-s9), [S24](../profiles/moonbit.md#source-s24) |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | unknown | A C-facing static library can still depend on runtime support. Standalone deployment and the target dependency set were not established. | [S9](../profiles/moonbit.md#source-s9) |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | partial | Selected native static library exports have documented C-facing types and ownership conventions; not a permanent ABI. | [S9](../profiles/moonbit.md#source-s9) |
| [F33.gpu](../detail-features/f33.md#f33gpu) GPU execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.interpreter](../detail-features/f33.md#f33interpreter) Source or intermediate interpreter | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F34

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F34.semantic_edits](../detail-features/f34.md#f34semantic_edits) Checked semantic edits | partial | moon ide rename can compute or apply semantic edits. Recheck results independently; transaction and conflict handling not established. | [S20](../profiles/moonbit.md#source-s20) |
| [F34.transactional_edits](../detail-features/f34.md#f34transactional_edits) Transactional edits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.stable_identity](../detail-features/f34.md#f34stable_identity) Stable semantic identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.bounded_context](../detail-features/f34.md#f34bounded_context) Bounded semantic context | unknown | The inspected outline and reference commands focus context; no explicit completeness guarantee under a hard token budget was established. | [S20](../profiles/moonbit.md#source-s20) |
| [F34.authority_separation](../detail-features/f34.md#f34authority_separation) Agent authority separation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.replayable_evidence](../detail-features/f34.md#f34replayable_evidence) Replayable change evidence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.freshness_checks](../detail-features/f34.md#f34freshness_checks) Stale evidence rejection | partial | The proof command clears previous per-job reports before launch. This specific stale-result protection does not establish freshness of arbitrary generated edits. | [S8](../profiles/moonbit.md#source-s8) |
| [F34.provider_independence](../detail-features/f34.md#f34provider_independence) Provider independent agent interfaces | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.ai_task_evaluation](../detail-features/f34.md#f34ai_task_evaluation) Executed AI task evaluations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.recovery](../detail-features/f34.md#f34recovery) Recoverable agent tool state | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
