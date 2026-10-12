# Roc detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/roc.md) · [Detail owner](../details/roc.json)

Reviewed: 2026-10-12 UTC. Scope: roc-lang/roc main docs fetched 2026-10-12 (docs/mini-tutorial-new-compiler.md and docs/langref/*.md; docs commit not pinned by the fetch) describing the new Zig compiler; newest new-compiler nightly nightly-2026-10-11-7d256b9. Pre-0.1, no numbered release. Old Rust-compiler facts (alpha2 to alpha4-rolling releases, roc-lang.org abilities page) and langref 'not implemented yet' items are labelled in the notes.

Fresh new-compiler tutorial review. Missing implementation/platform pieces and differences from older Roc remain visible. No runtime conformance or comparison benchmark was executed. 2026-10-12 check (supersedes an earlier same-day attempt blocked by HTTP 429): rechecked all 26 existing claims; corrected 1 (F04.dynamic_array partial -> standard_library); split F03.exhaustiveness into its own claim and re-noted/re-sourced 8 (F01.conditionals group, F02.do_while, F04 doubly/intrusive group, F07.function_values group, F07.mutable_capture, F15.type_inference group, F23.result group, F24.effect_types); filled 41 priority-family questions (57 of 81 now known) and 13 others from S7-S19 and D1-D11; recorded 22 checked-but-unestablished keys as unknown; no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | $-prefixed mutable variables are reassigned only within their defining function. | [S1](../profiles/roc.md#source-s1) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | Ordinary bindings are immutable; functions use lexical names and return. | [S1](../profiles/roc.md#source-s1) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | Ordinary bindings are immutable; functions use lexical names and return. | [S1](../profiles/roc.md#source-s1) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | if and match forms select branches; match selects on the structure of tags, lists, literals and records. | [S1](../profiles/roc.md#source-s1) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | Ordinary bindings are immutable; functions use lexical names and return. | [S1](../profiles/roc.md#source-s1) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | Ordinary bindings are immutable; functions use lexical names and return. | [S1](../profiles/roc.md#source-s1) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Self and mutually recursive functions are supported. | [S8](../profiles/roc.md#source-s8) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | while cond { ... } checks the condition before each iteration. | [S10](../profiles/roc.md#source-s10) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | unknown | No body-first loop form is documented; the loops reference shows while True with a mid-body break for exits checked in the middle. Earlier group with while/tail_calls split 2026-10-12. | [S10](../profiles/roc.md#source-s10) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | The new-compiler tutorial iterates the inclusive range 1..=10 with for; counted traversal is distinct from a value-producing expression. | [S1](../profiles/roc.md#source-s1) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | for traverses collection values in the new tutorial. | [S1](../profiles/roc.md#source-s1) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | break exits the innermost loop; while True with break or return is the documented unconditional loop. | [S10](../profiles/roc.md#source-s10) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | break exits the innermost loop; while True with break or return is the documented unconditional loop. | [S10](../profiles/roc.md#source-s10) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | absent | The statements reference marks continue 'This has not been implemented yet.' (planned). | [S19](../profiles/roc.md#source-s19) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | language | A tail call reuses the caller's stack space; the reference says this is guaranteed, including calls through function values, and self tail calls become loops. Non-tail recursion can still overflow. | [S8](../profiles/roc.md#source-s8) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Structural records, tag unions and record updates are documented. | [S1](../profiles/roc.md#source-s1) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | Fixed-size heterogeneous tuples with literal .0 indexes (out-of-range index is a compile-time error) and destructuring. | [D4](#source-d4) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | Structural records, tag unions and record updates are documented. | [S1](../profiles/roc.md#source-s1) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | Payload-free tag unions such as [Red, Green, Blue] (a 1-byte discriminant), structural or nominal (Color := [Red, Green, Blue]). | [S1](../profiles/roc.md#source-s1), [D3](#source-d3) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Records, tuples and other irrefutable patterns can appear on the left of = and as function arguments; refutable patterns there are a compile-time error. | [D1](#source-d1) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | if and match forms select branches; match selects on the structure of tags, lists, literals and records. | [S1](../profiles/roc.md#source-s1) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | language | A match that omits a possible value is a compile-time error and unreachable branches warn; guarded branches count as covering nothing; numbers and strings practically need _; patterns in = and function arguments must be irrefutable. The langref says the dedicated exhaustiveness error for for-loop patterns is not implemented yet. | [S1](../profiles/roc.md#source-s1), [D1](#source-d1), [S10](../profiles/roc.md#source-s10) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | A branch pattern may be followed by an if guard. | [D1](#source-d1) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | Nominal tag unions can be recursive, each recursive reference stored in its own heap allocation; structural tag unions cannot be recursive. | [D3](#source-d3) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | Structural records, tag unions and record updates are documented. | [S1](../profiles/roc.md#source-s1) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | language | \| combines patterns in one branch; all alternatives must bind the same names with the same types. | [D1](#source-d1) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | unknown | Not documented in the langref pages, mini tutorial or FAQ read on 2026-10-12; unknown is not absence. | unreviewed |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | unknown | No builtin with these roles appears in the List/Dict/Iter index read on 2026-10-12 and the collection langref pages do not mention them; packages and user implementations were not reviewed. | [D9](#source-d9) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | Builtin List is a contiguous refcounted heap array (24-byte value with capacity); capacity grows 1.5-2x and an empty list grows to at least 64 bytes; set/append/concat/sort/map change it in place only when nothing else refers to it, otherwise copy first. 2026-10-12 correction: was partial (growth and invalidation unqualified). | [S12](../profiles/roc.md#source-s12) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | standard_library | Functions returning part of a list (drop_first, sublist, ...) share the original elements without copying; the slice keeps the whole original allocation alive. | [S12](../profiles/roc.md#source-s12) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | constructible | No builtin multidimensional type is documented; the Lists reference recommends one flat List with computed indexes for grids. | [S12](../profiles/roc.md#source-s12) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | constructible | Builtin List is an array, not a linked list; a cons list can be declared as a recursive nominal tag union, with each recursive reference heap-allocated. | [S12](../profiles/roc.md#source-s12), [D3](#source-d3) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | unknown | List is documented as an array, not a linked list; no doubly linked or intrusive representation is documented, and values are immutable without user pointers. | [S12](../profiles/roc.md#source-s12) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | List is documented as an array, not a linked list; no doubly linked or intrusive representation is documented, and values are immutable without user pointers. | [S12](../profiles/roc.md#source-s12) |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | partial | Old List values stay valid because values are immutable, but a shared list is copied before an update; no structural-sharing persistent representation is documented beyond non-copying slices. | [S12](../profiles/roc.md#source-s12) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | Dict is a hash table over an entry list; keys need is_eq and to_hash methods, and runtime-built dicts use a random hash seed per run. | [D5](#source-d5) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | partial | Dict iterates in insertion order, except that remove moves the most recently inserted key into the removed key's position; no sorted map is documented. | [D5](#source-d5) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | Set(a) is Dict(a, {}); uniqueness uses the element type's is_eq and to_hash. | [D5](#source-d5) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | unknown | No builtin with these roles appears in the List/Dict/Iter index read on 2026-10-12 and the collection langref pages do not mention them; packages and user implementations were not reviewed. | [D9](#source-d9) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | unknown | No builtin with these roles appears in the List/Dict/Iter index read on 2026-10-12 and the collection langref pages do not mention them; packages and user implementations were not reviewed. | [D9](#source-d9) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | standard_library | List.get returns Try with Err(OutOfBounds); the reference says Roc has no index-out-of-bounds crash. The [...] subscript operator is not implemented yet (call the subscript method); no unchecked indexing is documented. Tuple indexes are checked at compile time. | [S12](../profiles/roc.md#source-s12), [D7](#source-d7), [D4](#source-d4) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | not_applicable | Lists are immutable values and in-place updates happen only when nothing else refers to the list; iterators are values (next returns a new iterator), so no mutation can invalidate a traversal or reference. | [S12](../profiles/roc.md#source-s12), [D6](#source-d6) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | unknown | The builtin index lists List.sort, sort_by, sort_with, the *_reversed variants, find_first/find_last(_index), contains and repeat, but their documentation text could not be read on 2026-10-12, so stability, key extraction, comparator obligations, not-found results and repetition semantics are unverified. | [D9](#source-d9) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | sort is among the functions that reorder a list in place when nothing else refers to it; a shared list is copied first and the copy sorted, leaving the original unchanged. Auxiliary allocation and comparator-failure contracts were not read. | [S12](../profiles/roc.md#source-s12) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | sort is among the functions that reorder a list in place when nothing else refers to it; a shared list is copied first and the copy sorted, leaving the original unchanged. Auxiliary allocation and comparator-failure contracts were not read. | [S12](../profiles/roc.md#source-s12) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | unknown | The builtin index lists List.sort, sort_by, sort_with, the *_reversed variants, find_first/find_last(_index), contains and repeat, but their documentation text could not be read on 2026-10-12, so stability, key extraction, comparator obligations, not-found results and repetition semantics are unverified. | [D9](#source-d9) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | unknown | The builtin index lists List.sort, sort_by, sort_with, the *_reversed variants, find_first/find_last(_index), contains and repeat, but their documentation text could not be read on 2026-10-12, so stability, key extraction, comparator obligations, not-found results and repetition semantics are unverified. | [D9](#source-d9) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | unknown | The builtin index lists List.sort, sort_by, sort_with, the *_reversed variants, find_first/find_last(_index), contains and repeat, but their documentation text could not be read on 2026-10-12, so stability, key extraction, comparator obligations, not-found results and repetition semantics are unverified. | [D9](#source-d9) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | unknown | The builtin index lists List.sort, sort_by, sort_with, the *_reversed variants, find_first/find_last(_index), contains and repeat, but their documentation text could not be read on 2026-10-12, so stability, key extraction, comparator obligations, not-found results and repetition semantics are unverified. | [D9](#source-d9) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | unknown | The builtin index lists List.sort, sort_by, sort_with, the *_reversed variants, find_first/find_last(_index), contains and repeat, but their documentation text could not be read on 2026-10-12, so stability, key extraction, comparator obligations, not-found results and repetition semantics are unverified. | [D9](#source-d9) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | unknown | No builtin with these roles appears in the List/Dict/Iter index read on 2026-10-12 and the collection langref pages do not mention them; packages and user implementations were not reviewed. | [D9](#source-d9) |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | unknown | No builtin with these roles appears in the List/Dict/Iter index read on 2026-10-12 and the collection langref pages do not mention them; packages and user implementations were not reviewed. | [D9](#source-d9) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | unknown | No builtin with these roles appears in the List/Dict/Iter index read on 2026-10-12 and the collection langref pages do not mention them; packages and user implementations were not reviewed. | [D9](#source-d9) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | unknown | No builtin with these roles appears in the List/Dict/Iter index read on 2026-10-12 and the collection langref pages do not mention them; packages and user implementations were not reviewed. | [D9](#source-d9) |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | unknown | No builtin with these roles appears in the List/Dict/Iter index read on 2026-10-12 and the collection langref pages do not mention them; packages and user implementations were not reviewed. | [D9](#source-d9) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Functions/lambdas (\|x\| ... is the only function syntax) capture lexical values and can be passed and returned. | [S1](../profiles/roc.md#source-s1), [S8](../profiles/roc.md#source-s8) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Functions/lambdas (\|x\| ... is the only function syntax) capture lexical values and can be passed and returned. | [S1](../profiles/roc.md#source-s1), [S8](../profiles/roc.md#source-s8) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Functions/lambdas (\|x\| ... is the only function syntax) capture lexical values and can be passed and returned. | [S1](../profiles/roc.md#source-s1), [S8](../profiles/roc.md#source-s8) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | absent | An inner closure cannot reassign an outer $ var: vars can only be reassigned in the function that declared them, and closures capture the immutable value itself. | [S1](../profiles/roc.md#source-s1), [S8](../profiles/roc.md#source-s8) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | Closures can be returned (make_adder = \|amount\| \|n\| n + amount). Function values are stored like a tag union of the possible functions and their captures without heap allocation, except functions crossing the platform boundary, which are heap-allocated with their captures. | [S8](../profiles/roc.md#source-s8) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Functions/lambdas (\|x\| ... is the only function syntax) capture lexical values and can be passed and returned. | [S1](../profiles/roc.md#source-s1), [S8](../profiles/roc.md#source-s8) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | absent | The reference states there is no automatic currying or partial application; write a closure instead. The FAQ explains the uncurried design. | [S8](../profiles/roc.md#source-s8), [S4](../profiles/roc.md#source-s4) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | absent | Function types are only -> (pure) or => (effectful), and the FAQ plans never to add linear or uniqueness types, so no call-count restriction exists. | [S8](../profiles/roc.md#source-s8), [S4](../profiles/roc.md#source-s4) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | unknown | Not documented in the langref pages, mini tutorial or FAQ read on 2026-10-12; unknown is not absence. | unreviewed |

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
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Where clauses, and named where aliases such as a.Showable : where [a.to_str : a -> Str], state required methods separately from their implementations in nominal types' .{ } blocks; the reference says these are not interfaces or traits a type implements. The old compiler used declared abilities instead. | [S7](../profiles/roc.md#source-s7), [S16](../profiles/roc.md#source-s16) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | language | A type satisfies a where clause or alias just by having a method with the right name and type; no declaration is needed. | [S7](../profiles/roc.md#source-s7) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | partial | Where aliases carry signatures only and no user default-implementation mechanism is documented. The compiler writes is_eq, to_hash, parser_for, encoder_for, map and map! for records, tuples and structural tag unions when all contents support them; nominal types opt in with method : _, and an explicit implementation overrides the derived one. | [S7](../profiles/roc.md#source-s7) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | unknown | Conformance is structural, so an existing type that already has the method satisfies a new where alias, but methods are declared in the nominal type's own .{ } block and the docs read do not say whether another module can add a missing method. | [S7](../profiles/roc.md#source-s7), [D8](#source-d8) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | language | Where clauses select each type's method implementations at compile time: constrained functions are compiled separately per type and no method table is passed at runtime, so the evidence is static rather than a runtime dictionary. Dynamic dispatch is unsupported by design. | [S7](../profiles/roc.md#source-s7), [S11](../profiles/roc.md#source-s11) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | language | value.method(a) means Type.method(value, a) for the value's type, defined in that nominal type's .{ } block (structural types get only compiler-derived methods), so each type/method name has one candidate and a missing method is a compile error. No separate overlap rule is stated, and the docs do not say whether another module can add methods. | [S7](../profiles/roc.md#source-s7), [D8](#source-d8) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | absent | Laws are stated, not checked: whenever two values are equal they must feed the same data to the hasher, and violating this can make dictionaries miss keys. | [S7](../profiles/roc.md#source-s7) |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Type constructors such as List(a) and user nominal types with parameters (Tree(a) := ...). | [S1](../profiles/roc.md#source-s1), [S11](../profiles/roc.md#source-s11) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Annotations are optional: Hindley-Milner inference finds the most general type of every definition, including polymorphic function parameters. | [S1](../profiles/roc.md#source-s1), [S11](../profiles/roc.md#source-s11) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | Annotations are optional: Hindley-Milner inference finds the most general type of every definition, including polymorphic function parameters. | [S1](../profiles/roc.md#source-s1), [S11](../profiles/roc.md#source-s11) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | language | Hindley-Milner inference gives the most general type with no annotations; only functions are generalized, and a var is never generalized. | [S11](../profiles/roc.md#source-s11) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | where [a.method : type] clauses (and where aliases) require methods of type variables. | [S1](../profiles/roc.md#source-s1), [S7](../profiles/roc.md#source-s7), [S11](../profiles/roc.md#source-s11) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | unknown | Not documented in the langref pages, mini tutorial or FAQ read on 2026-10-12; unknown is not absence. | unreviewed |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | not_applicable | No type is a subtype of another, so there is no variance. | [S11](../profiles/roc.md#source-s11) |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | language | The compiler copies each generalized function for every combination of types used (monomorphization); --specialize=no is an experimental alternative. No user-written specializations are documented. | [S11](../profiles/roc.md#source-s11), [S7](../profiles/roc.md#source-s7) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | language | Nominal types declared with := (or opaque ::) differ from every other type. | [S11](../profiles/roc.md#source-s11) |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | language | Records and tag unions provide structural alternatives. | [S1](../profiles/roc.md#source-s1) |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | language | Records and tag unions provide structural alternatives. | [S1](../profiles/roc.md#source-s1) |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | language | Open record types ({ name : Str, ..others }) and open tag unions ([..]) abstract over remaining fields or tags. | [D2](#source-d2), [D3](#source-d3) |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | absent | The FAQ excludes higher-kinded/dependent-type systems from its design scope; not a statement about every future experiment. | [S4](../profiles/roc.md#source-s4) |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | absent | The FAQ plans to stay with rank-1 types indefinitely and never to add linear or refinement types. | [S4](../profiles/roc.md#source-s4) |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | absent | The FAQ excludes higher-kinded/dependent-type systems from its design scope; not a statement about every future experiment. | [S4](../profiles/roc.md#source-s4) |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | absent | The FAQ plans to stay with rank-1 types indefinitely and never to add linear or refinement types. | [S4](../profiles/roc.md#source-s4) |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | absent | The FAQ plans to stay with rank-1 types indefinitely and never to add linear or refinement types. | [S4](../profiles/roc.md#source-s4) |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | Module declarations and exposed imports organize APIs; wildcard imports are deliberately excluded. | [S3](../profiles/roc.md#source-s3), [S4](../profiles/roc.md#source-s4) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Module declarations and exposed imports organize APIs; wildcard imports are deliberately excluded. | [S3](../profiles/roc.md#source-s3), [S4](../profiles/roc.md#source-s4) |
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
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | absent | The FAQ excludes user-written ownership/lifetime annotations; this does not prove all runtime aliasing safe. | [S4](../profiles/roc.md#source-s4) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | partial | A single selected platform supplies host effects and allocation; its native implementation is trusted. | [S2](../profiles/roc.md#source-s2) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | partial | A single selected platform supplies host effects and allocation; its native implementation is trusted. | [S2](../profiles/roc.md#source-s2) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | language | No Option or null by design; absence is a Try with a descriptive error tag (List.first gives Err(ListWasEmpty)) or an explicit tag union, and optional record fields ?: are read with .? as a Try. | [S4](../profiles/roc.md#source-s4), [S9](../profiles/roc.md#source-s9), [D2](#source-d2) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | language | Try(ok, err) with Ok/Err represents ordinary failure; postfix ? returns the Err early (sugar for a match), error tag unions from several ? uses merge automatically, and expr ? Tag wraps the error. The old compiler used Result with ? from alpha2. | [S1](../profiles/roc.md#source-s1), [S9](../profiles/roc.md#source-s9), [S15](../profiles/roc.md#source-s15) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | absent | The errors reference states that Roc doesn't have exceptions. | [S9](../profiles/roc.md#source-s9) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | not_applicable | There are no exceptions; the analogous checked contract is the inferred Try error tag union in the function's type. | [S9](../profiles/roc.md#source-s9) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | language | Try(ok, err) with Ok/Err represents ordinary failure; postfix ? returns the Err early (sugar for a match), error tag unions from several ? uses merge automatically, and expr ? Tag wraps the error. The old compiler used Result with ? from alpha2. | [S1](../profiles/roc.md#source-s1), [S9](../profiles/roc.md#source-s9), [S15](../profiles/roc.md#source-s15) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | language | crash is for states impossible in a correct program and 'not for error handling', Try for expected failures; what happens after a crash is up to the platform. Integer overflow and integer division by zero crash, with _try/_wrap/_saturated alternatives. | [S1](../profiles/roc.md#source-s1), [S9](../profiles/roc.md#source-s9), [S19](../profiles/roc.md#source-s19), [D11](#source-d11) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | Not documented in the langref pages, mini tutorial or FAQ read on 2026-10-12; unknown is not absence. | unreviewed |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | partial | expr ? Tag wraps the original error as a tag payload (Err(InvalidSecond(BadNumStr))) and map_err transforms errors; no dedicated cause-chain or backtrace type is documented. | [S9](../profiles/roc.md#source-s9) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | partial | Only inline expect assertions, which are for development and omitted from optimized builds; no declarative pre/postconditions are documented. The langref says a failed inline expect does not stop the program, while the mini tutorial says block expects act like crash under roc test or a debug build. | [S19](../profiles/roc.md#source-s19), [S1](../profiles/roc.md#source-s1) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | unknown | Not documented in the langref pages, mini tutorial or FAQ read on 2026-10-12; unknown is not absence. | unreviewed |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | partial | Function types use -> (pure) or => (effectful); purity is inferred and calling an effectful function from code annotated pure is rejected (currently as a type mismatch error rather than the intended warning). The distinction is binary; which effects exist is set by the platform; no algebraic-handler parity. | [S1](../profiles/roc.md#source-s1), [S8](../profiles/roc.md#source-s8) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | absent | 'By design, Roc has no syntax for either pure or effectful'; higher-order APIs come in pairs such as Try.map_ok and Try.map_ok!. | [S8](../profiles/roc.md#source-s8) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | absent | Roc code performs side effects only by calling functions the platform provides; no in-language handler or resumption construct is documented. | [S8](../profiles/roc.md#source-s8), [S17](../profiles/roc.md#source-s17) |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | partial | The platform decides which I/O primitives exist (a browser platform can omit file I/O) and the reference says there are no escape hatches around them; inside an application, effectful code calls platform functions directly rather than through granted values, though effectful functions can be passed as arguments. | [S17](../profiles/roc.md#source-s17), [S8](../profiles/roc.md#source-s8) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | language | Purity is inferred and pure code cannot call effectful functions; effectful functions never run at compile time. Escape hatches: dbg and expect are allowed in pure functions, and pure functions may crash or loop forever. roc can still run code that has type errors (exiting nonzero), so a check gate is separate. | [S8](../profiles/roc.md#source-s8), [D10](#source-d10), [S1](../profiles/roc.md#source-s1) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | unknown | Not documented in the langref pages, mini tutorial or FAQ read on 2026-10-12; unknown is not absence. | unreviewed |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | unknown | Not documented in the langref pages, mini tutorial or FAQ read on 2026-10-12; unknown is not absence. | unreviewed |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | unknown | Platform scheduling discussion includes missing pieces; no completed concurrent/distributed execution guarantee is inferred. | unreviewed |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | unknown | Platform scheduling discussion includes missing pieces; no completed concurrent/distributed execution guarantee is inferred. | unreviewed |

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
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | language | Top-level and top-level-equivalent expressions are evaluated at compile time; effectful functions never run then. | [D10](#source-d10) |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | language | The compiler derives is_eq, to_hash, parser_for, encoder_for, map and map! from a type's shape (automatic for structural types, opt-in for nominal ones). | [S7](../profiles/roc.md#source-s7) |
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
| [F30.files](../detail-features/f30.md#f30files) File system APIs | partial | Host facilities belong to the chosen platform, not a universal built-in I/O implementation. | [S2](../profiles/roc.md#source-s2) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | partial | Host facilities belong to the chosen platform, not a universal built-in I/O implementation. | [S2](../profiles/roc.md#source-s2) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | partial | Host facilities belong to the chosen platform, not a universal built-in I/O implementation. | [S2](../profiles/roc.md#source-s2) |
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
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | partial | Platform selection can include exact version/hash identity; hashes identify bytes, not trustworthiness or reproducible builds. | [S2](../profiles/roc.md#source-s2) |
| [F31.offline_build](../detail-features/f31.md#f31offline_build) Offline builds | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.vulnerability_audit](../detail-features/f31.md#f31vulnerability_audit) Dependency vulnerability auditing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.build_sandbox](../detail-features/f31.md#f31build_sandbox) Build sandboxing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F32

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | tooling | Tutorial CLI includes formatting, tests and REPL. | [S1](../profiles/roc.md#source-s1) |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | tooling | Tutorial CLI includes formatting, tests and REPL. | [S1](../profiles/roc.md#source-s1) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | unknown | Human checker feedback alone does not establish a stable machine-readable diagnostic schema. | unreviewed |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | tooling | Tutorial CLI includes formatting, tests and REPL. | [S1](../profiles/roc.md#source-s1) |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | partial | Native compilation is a project target with platform-specific host integration; new compiler remains pre-release. | [S2](../profiles/roc.md#source-s2), [S4](../profiles/roc.md#source-s4), [S5](../profiles/roc.md#source-s5) |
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
| [F34.replayable_evidence](../detail-features/f34.md#f34replayable_evidence) Replayable change evidence | unknown | The tutorial allows running reachable code despite some type errors; use checking as a separate gate, not an assumed execution precondition. | unreviewed |
| [F34.freshness_checks](../detail-features/f34.md#f34freshness_checks) Stale evidence rejection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.provider_independence](../detail-features/f34.md#f34provider_independence) Provider independent agent interfaces | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.ai_task_evaluation](../detail-features/f34.md#f34ai_task_evaluation) Executed AI task evaluations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.recovery](../detail-features/f34.md#f34recovery) Recoverable agent tool state | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## Source D1

[Language reference: Pattern Matching (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/pattern-matching.md)

Inspected: match, exhaustiveness error and redundancy warning, if guards (not counted as covering), | alternatives with equal bindings, list patterns with one .., as patterns, irrefutable destructuring in = and function arguments, records and tuples.

Limits: WIP reference; no view or active patterns discussed.

## Source D2

[Language reference: Records (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/records.md)

Inspected: Structural records, layout sorted by alignment then name, update replacing existing fields of the same type, structural == on records, open record types with .. extension, optional ?: fields read with .? as Try, defaulted ?? fields, nominal and opaque records.

Limits: WIP reference; does not say whether records are hashable; optional/defaulted field implementation status not stated.

## Source D3

[Language reference: Tag Unions (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/tag-unions.md)

Inspected: Tags with optional payloads, payload-free enumerations, structural extensible unions, open [.., ] unions, nominal := and opaque :: unions, recursion only for nominal unions with each recursive reference heap-allocated, inline layout with 0-2 byte discriminant.

Limits: Notes that the ..[] syntax is not implemented yet; equality derivation is in S7.

## Source D4

[Language reference: Tuples (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/tuples.md)

Inspected: Heterogeneous fixed-size tuples, .0 access with literal indexes (out-of-range index is a compile-time error), destructuring, inline layout possibly reordered by alignment.

Limits: WIP reference.

## Source D5

[Language reference: Dictionaries and Sets (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/dictionaries-and-sets.md)

Inspected: Dict as hash table over an entry list in iteration order, keys need is_eq and to_hash, random hash seed at runtime, insertion-order iteration with removal moving the last-inserted key into the gap, Set(a) = Dict(a, {}).

Limits: Hash algorithm not named; no sorted map, deque or priority queue mentioned.

## Source D6

[Language reference: Iterators (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/iterators.md)

Inspected: Lazy Iter values, Iter.custom with size hints, next returns a new iterator, pure Iter versus effectful Stream consumed by for!.

Limits: Does not discuss snapshots of the source list.

## Source D7

[Language reference: Operators (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/operators.md)

Inspected: == and != desugar to is_eq; < <= > >= to is_lt/is_lte/is_gt/is_gte; ? and ??; |> pipeline; subscript [...] marked 'This has not been implemented yet.'

Limits: Does not say which types support equality or ordering.

## Source D8

[Language reference: Modules (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/modules.md)

Inspected: Type, package, app and platform modules; items hidden unless exposed as associated items of the module's type; exposing imports; alias modules not implemented yet.

Limits: No module params section; silent on adding methods to another module's type.

## Source D9

[Roc builtin docs index (main)](https://www.roc-lang.org/docs/main/)

Inspected: Navigation index of builtin modules: List (93 entries incl. sort, sort_by, sort_with, *_reversed, find_first/last(_index), contains, repeat, get, get_wrap, subscript, keep_if, drop_if), Dict (39), Iter (22), Bool, Box.

Limits: Names only: every fetched builtin page truncates inside this navigation, so no function documentation text was read; modules after Num (e.g. Str, Set, Try) not visible.

## Source D10

[Language reference: Compile-Time Evaluation (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/compile-time.md)

Inspected: Top-level and top-level-equivalent expressions evaluated at compile time; effectful functions never run at compile time; code with errors crashes when its value is used.

Limits: No macros or reflection discussed; compile-time loop hang noted in S10.

## Source D11

[Language reference: Numbers (markdown source)](https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/numbers.md)

Inspected: Integer, Dec and float types; integer overflow and integer/Dec division by zero crash, with _try, _wrap and _saturated alternatives; float division by zero gives infinities.

Limits: Float hashing and NaN equality not discussed.
