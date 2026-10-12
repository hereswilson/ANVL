# Haskell detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/haskell.md) · [Detail owner](../details/haskell.json)

Reviewed: 2026-10-12 UTC. Scope: Haskell 2010 Report kept distinct from GHC extensions. GHC 9.14.1 (first LTS series, 2025-12-19) and 9.12.4 (2026-03-27) are current releases (10.0.1-alpha1 is pre-release); GHC2021 remains the default edition, GHC2024 recommended. base 4.22.0.0, containers 0.8.1/readthedocs, transformers 0.6.3.0, hashable 1.5.1.0, unordered-containers 0.2.21 inspected 2026-10-12; earlier GHC 9.12.2/base 4.21/containers 0.7/async 2.2.5 sources retained.

Scoped subfeature review. S references reuse the source-owned broad record; D references add narrow primary documentation. Unlisted subfeatures remain unknown, not absent. Library membership, representation and dialect boundaries are not inferred from a broad feature-family rating. 2026-10-12 check: rechecked 15 existing claims (all F03/F04/F07/F12/F15/F23/F24 claims plus the absent F01 claim), corrected 2 (F03.pattern_guards partial -> language; F12.behavioral_laws absent -> third_party) refreshed F17.linear_types/F07.once_callable and split F28.derivation from the Template Haskell group and F04.set from F04.ordered_map, filled 27 priority-family questions from D2-D29 sources; no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | absent | Haskell 2010 value bindings are not reassigned; mutable references are distinct libraries. | [S1](../profiles/haskell.md#source-s1), [S2](../profiles/haskell.md#source-s2) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | LET/WHERE bind recursive values lexically; later scope can shadow names. | [S1](../profiles/haskell.md#source-s1), [S2](../profiles/haskell.md#source-s2) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | LET/WHERE bind recursive values lexically; later scope can shadow names. | [S1](../profiles/haskell.md#source-s1), [S2](../profiles/haskell.md#source-s2) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | LET/WHERE bind recursive values lexically; later scope can shadow names. | [S1](../profiles/haskell.md#source-s1), [S2](../profiles/haskell.md#source-s2) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | Conditional expressions and equations define typed functions. | [S1](../profiles/haskell.md#source-s1), [S2](../profiles/haskell.md#source-s2) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | Conditional expressions and equations define typed functions. | [S1](../profiles/haskell.md#source-s1), [S2](../profiles/haskell.md#source-s2) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | LET/WHERE bind recursive values lexically; later scope can shadow names. | [S1](../profiles/haskell.md#source-s1), [S2](../profiles/haskell.md#source-s2) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | partial | Non-strict demand does not supply left-to-right strict argument evaluation. | [S1](../profiles/haskell.md#source-s1), [S4](../profiles/haskell.md#source-s4) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | List comprehensions bind generators and filters; not imperative FOR syntax. | [S1](../profiles/haskell.md#source-s1) |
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
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Algebraic constructors, fields, tuples and recursive patterns define structured values. | [S1](../profiles/haskell.md#source-s1), [S2](../profiles/haskell.md#source-s2) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | Algebraic constructors, fields, tuples and recursive patterns define structured values. | [S1](../profiles/haskell.md#source-s1), [S2](../profiles/haskell.md#source-s2) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | Algebraic constructors, fields, tuples and recursive patterns define structured values. | [S1](../profiles/haskell.md#source-s1), [S2](../profiles/haskell.md#source-s2) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | Algebraic constructors, fields, tuples and recursive patterns define structured values. | [S1](../profiles/haskell.md#source-s1), [S2](../profiles/haskell.md#source-s2) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Algebraic constructors, fields, tuples and recursive patterns define structured values. | [S1](../profiles/haskell.md#source-s1), [S2](../profiles/haskell.md#source-s2) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | Algebraic constructors, fields, tuples and recursive patterns define structured values. | [S1](../profiles/haskell.md#source-s1), [S2](../profiles/haskell.md#source-s2) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | partial | Report: when no case alternative matches the result is bottom at run time (3.13), not a static error. GHC 9.14.1 -Wincomplete-patterns warns (in -W/-Wall, not on by default); uni-pattern, record-update and record-selector incompleteness warnings are -Wall only. Warnings, not rejection. | [S1](../profiles/haskell.md#source-s1), [D9](#source-d9) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | Haskell 2010 guards include boolean, pattern (pat <- e) and let guards (Report 3.13). 2026-10-12 correction: the earlier note treated pattern guards as extensions only. | [S1](../profiles/haskell.md#source-s1) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | Algebraic constructors, fields, tuples and recursive patterns define structured values. | [S1](../profiles/haskell.md#source-s1), [S2](../profiles/haskell.md#source-s2) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | Report 3.15.3 record update e { f = v } copies a value with named fields replaced; labels must belong to one datatype and an execution error occurs if the value's constructor lacks a label. GHC -Wincomplete-record-updates (in -Wall) warns. | [S1](../profiles/haskell.md#source-s1), [D9](#source-d9) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | partial | GHC OrPatterns (since 9.12.1; not in Haskell 2010, GHC2021 or GHC2024) combine alternatives in one pattern, but or-patterns may not bind variables, so alternatives with compatible bindings are not supported. | [D7](#source-d7), [D4](#source-d4) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | language | GHC ViewPatterns (expr -> pat, since 6.10.1) apply a function during matching; GHC extension outside Haskell 2010 and not in GHC2021/GHC2024. | [D8](#source-d8), [D4](#source-d4) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | standard_library | Data.Array supplies immutable indexed arrays with fixed bounds, including tuple indices. | [D1](#source-d1) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | standard_library | Data.Array supplies immutable indexed arrays with fixed bounds, including tuple indices. | [D1](#source-d1) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | language | Lists use immutable Nil/Cons head-tail structure; lazy tails can be infinite. | [S4](../profiles/haskell.md#source-s4) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | language | Lists use immutable Nil/Cons head-tail structure; lazy tails can be infinite. | [S4](../profiles/haskell.md#source-s4) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | third_party | unordered-containers provides hashing-based maps over hashable's Hashable class (both outside base). The package states it has no HashDoS defence and recommends Data.Map/Data.Set for untrusted keys; Hashable values are not stable across machines or versions. | [D26](#source-d26), [D27](#source-d27) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | third_party | containers (outside base) Data.Map is an immutable Ord-keyed balanced-tree map whose toList/toAscList return ascending key order; Data.Map.Strict forces values only to WHNF; arbitrary Ord law violations remain caller faults. 2026-10-12: F04.set split out. | [S15](../profiles/haskell.md#source-s15), [D23](#source-d23) |
| [F04.set](../detail-features/f04.md#f04set) Sets | third_party | containers Data.Set is an immutable set over Eq/Ord elements: uniqueness follows the Ord comparison, insert replaces an existing equal element, and toList/toAscList are ascending. | [S16](../profiles/haskell.md#source-s16), [D24](#source-d24) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | third_party | containers Data.Sequence (outside base) gives constant-time amortized access at both ends and logarithmic split/index on size-annotated finger trees; bounds hold persistently. index throws out of range while lookup/!? return Nothing. | [D22](#source-d22), [D25](#source-d25) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | partial | Outside-range indices fail; missing or duplicate associations have separate undefined-element rules. | [D1](#source-d1) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | Data.List.sort 'implements a stable sorting algorithm' and returns a new list; lists are immutable, so the input is unchanged. sortBy is the comparison-function version. Allocation cost is not stated. | [D3](#source-d3) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | Data.List.sort 'implements a stable sorting algorithm' and returns a new list; lists are immutable, so the input is unchanged. sortBy is the comparison-function version. Allocation cost is not stated. | [D3](#source-d3) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | standard_library | base 4.22 Data.List exports sortOn :: Ord b => (a -> b) -> [a] -> [a] and Data.Ord exports comparing for sortBy; how often sortOn evaluates the key was not verified in today's fetch (page truncated). | [D29](#source-d29), [D20](#source-d20) |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | sortBy/insertBy take an Ordering-returning function that is 'assumed to define a total ordering'; behaviour for invalid comparators is not specified, and the Report does not define NaN comparison behaviour. | [D3](#source-d3), [S4](../profiles/haskell.md#source-s4) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | find/findIndex/elemIndex return the first matching element or index, or Nothing if none; lookup searches association lists. | [D3](#source-d3) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | standard_library | partition returns the pair of lists of elements that do and do not satisfy the predicate; it builds new immutable lists (no in-place form). The inspected text does not separately state relative-order preservation. | [D3](#source-d3) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | standard_library | nub removes duplicates globally by Eq in O(n^2), keeping only the first occurrence; group splits a list into adjacent runs of equal elements; nubBy assumes an equivalence relation. | [D3](#source-d3) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | partial | Char denotes Unicode characters and String is a list; no grapheme/normalization guarantee. | [S4](../profiles/haskell.md#source-s4) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | partial | Char denotes Unicode characters and String is a list; no grapheme/normalization guarantee. | [S4](../profiles/haskell.md#source-s4) |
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
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | language | Integer, Rational and floating classes provide distinct numeric models. | [S4](../profiles/haskell.md#source-s4) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | Integer, Rational and floating classes provide distinct numeric models. | [S4](../profiles/haskell.md#source-s4) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | language | Integer, Rational and floating classes provide distinct numeric models. | [S4](../profiles/haskell.md#source-s4) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Curried functions and lexical lambdas are first-class values. | [S1](../profiles/haskell.md#source-s1) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Curried functions and lexical lambdas are first-class values. | [S1](../profiles/haskell.md#source-s1) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Curried functions and lexical lambdas are first-class values. | [S1](../profiles/haskell.md#source-s1) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | standard_library | Closures capture immutable bindings; shared mutable state is captured as an IORef whose reads/writes are IO actions. IORef operations may appear reordered to other threads; atomicModifyIORef/atomicWriteIORef act as barriers and MVar is recommended for more complex sharing. | [S1](../profiles/haskell.md#source-s1), [D17](#source-d17) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | Curried functions and lexical lambdas are first-class values. | [S1](../profiles/haskell.md#source-s1) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Curried functions and lexical lambdas are first-class values. | [S1](../profiles/haskell.md#source-s1) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | language | Curried functions and lexical lambdas are first-class values. | [S1](../profiles/haskell.md#source-s1) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | partial | Experimental linear arrows (still experimental in GHC 9.14.1) constrain consumption when results are consumed once; multiplicities are declared, never inferred; not a call-at-most-once guarantee for arbitrary callables. | [S9](../profiles/haskell.md#source-s9), [D10](#source-d10) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | third_party | transformers ContT (outside base) supplies callCC escape continuations and delimited shift/reset inside the continuation monad; not a native language construct in the inspected sources, and multiplicity limits are not stated. | [D21](#source-d21) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | language | Non-strict list tails defer work; retention and exceptions depend on demand. | [S1](../profiles/haskell.md#source-s1), [S7](../profiles/haskell.md#source-s7) |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | language | List comprehensions bind generators and filters; not imperative FOR syntax. | [S1](../profiles/haskell.md#source-s1) |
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
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | Module exports can hide constructors and representation. | [S3](../profiles/haskell.md#source-s3) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | language | Module exports can hide constructors and representation. | [S3](../profiles/haskell.md#source-s3) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | language | Typeclasses supply constrained operations/defaults; signatures do not enforce instance laws. | [S2](../profiles/haskell.md#source-s2), [S4](../profiles/haskell.md#source-s4) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Typeclasses supply constrained operations/defaults; signatures do not enforce instance laws. | [S2](../profiles/haskell.md#source-s2), [S4](../profiles/haskell.md#source-s4) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | absent | A type becomes a class instance only through an instance declaration or a deriving clause (Report 4.3.2, ch.11); having matching operations does not create an instance. | [S2](../profiles/haskell.md#source-s2), [D2](#source-d2) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | language | Typeclasses supply constrained operations/defaults; signatures do not enforce instance laws. | [S2](../profiles/haskell.md#source-s2), [S4](../profiles/haskell.md#source-s4) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | language | An instance of an existing class for an existing type may be declared in a third module (an orphan instance; GHC -Worphans warns only under -Wall). The Report allows at most one such instance per class and type in the whole program. | [S2](../profiles/haskell.md#source-s2), [D9](#source-d9) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | language | Typeclasses supply constrained operations/defaults; signatures do not enforce instance laws. | [S2](../profiles/haskell.md#source-s2), [S4](../profiles/haskell.md#source-s4) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | language | Haskell 2010 allows at most one instance of a class for a type in a program, and instance heads must be a type constructor applied to distinct type variables (not a synonym), so Report instances cannot overlap. GHC overlap/incoherence extensions were not reviewed. | [S2](../profiles/haskell.md#source-s2) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | third_party | Prelude/base class laws are documented obligations, not checked proofs (base Data.Eq: laws 'encouraged'; Data.Ord: properties 'expected'). Third-party LiquidHaskell (GHC plugin) can prove selected properties such as ++ associativity. 2026-10-12 correction: was absent, which ignored the third-party prover. | [S4](../profiles/haskell.md#source-s4), [D19](#source-d19), [D20](#source-d20), [D28](#source-d28) |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | language | GHC GADTs support existential packaging and constructor-specific refinements. | [S8](../profiles/haskell.md#source-s8) |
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
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Parametric declarations and generalization operate subject to Haskell inference restrictions. | [S2](../profiles/haskell.md#source-s2) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Parametric declarations and generalization operate subject to Haskell inference restrictions. | [S2](../profiles/haskell.md#source-s2) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | Parametric declarations and generalization operate subject to Haskell inference restrictions. | [S2](../profiles/haskell.md#source-s2) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | language | Parametric declarations and generalization operate subject to Haskell inference restrictions. | [S2](../profiles/haskell.md#source-s2) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Typeclasses supply constrained operations/defaults; signatures do not enforce instance laws. | [S2](../profiles/haskell.md#source-s2), [S4](../profiles/haskell.md#source-s4) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | language | GHC DataKinds (in GHC2024, not Haskell 2010) gives type-level Natural/Symbol/Char literals; KnownNat/natVal recover values. Type-level arithmetic reduces only on concrete arguments and knows no algebraic laws. | [D11](#source-d11), [D4](#source-d4) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | language | GHC SPECIALIZE pragmas create dictionary-free copies with rewrite rules; -O specializes overloaded functions within a module and INLINABLE lets importing modules specialize. Pragmas are GHC-specific; no guarantee for every call site is stated. | [D12](#source-d12) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | standard_library | Maybe/Either encode explicit alternatives, not implicit null pointers. | [S4](../profiles/haskell.md#source-s4) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | language | GHC GADTs support existential packaging and constructor-specific refinements. | [S8](../profiles/haskell.md#source-s8) |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | partial | Experimental linear arrows (still experimental in GHC 9.14.1) constrain consumption when results are consumed once; multiplicities are declared, never inferred; not a call-at-most-once guarantee for arbitrary callables. | [S9](../profiles/haskell.md#source-s9), [D10](#source-d10) |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | Export lists and module interfaces define abstraction boundaries. | [S3](../profiles/haskell.md#source-s3) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Export lists and module interfaces define abstraction boundaries. | [S3](../profiles/haskell.md#source-s3) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | Export lists and module interfaces define abstraction boundaries. | [S3](../profiles/haskell.md#source-s3) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | language | Export lists and module interfaces define abstraction boundaries. | [S3](../profiles/haskell.md#source-s3) |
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
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | standard_library | bracket/finally/mask protect IO cleanup; interruptible release still needs care. | [S10](../profiles/haskell.md#source-s10) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | standard_library | bracket/finally/mask protect IO cleanup; interruptible release still needs care. | [S10](../profiles/haskell.md#source-s10) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | standard_library | bracket/finally/mask protect IO cleanup; interruptible release still needs care. | [S10](../profiles/haskell.md#source-s10) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | tooling | GHC runtime/profiling exposes managed heap and retention; no measured latency claim. | [S7](../profiles/haskell.md#source-s7) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | tooling | GHC runtime/profiling exposes managed heap and retention; no measured latency claim. | [S7](../profiles/haskell.md#source-s7) |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | language | Foreign declarations/marshaling require correct safe/unsafe callback contracts. | [S6](../profiles/haskell.md#source-s6) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | language | Foreign declarations/marshaling require correct safe/unsafe callback contracts. | [S6](../profiles/haskell.md#source-s6) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | language | Foreign declarations/marshaling require correct safe/unsafe callback contracts. | [S6](../profiles/haskell.md#source-s6) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | standard_library | Maybe/Either encode explicit alternatives, not implicit null pointers. | [S4](../profiles/haskell.md#source-s4) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | standard_library | Maybe/Either encode explicit alternatives, not implicit null pointers. | [S4](../profiles/haskell.md#source-s4) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | standard_library | Control.Exception distinguishes synchronous/asynchronous exceptions and pure failure. | [S10](../profiles/haskell.md#source-s10) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | absent | Exception types appear only as Exception class constraints (throw :: Exception e => e -> a) and pure code may throw imprecise exceptions, so signatures do not declare propagated exception families. | [S10](../profiles/haskell.md#source-s10), [D18](#source-d18) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | language | do-notation (Report 3.14) desugars to >>=, and the Report's Maybe Monad instance (6.1.8) forwards Nothing; there is no dedicated ? operator. The 2010 Report lists no Monad instance for Either. | [S1](../profiles/haskell.md#source-s1), [S4](../profiles/haskell.md#source-s4) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | partial | Report 3.1: errors (bottom, error, undefined) are indistinguishable from nontermination and 'cannot be caught by the user'. GHC's Control.Exception nevertheless catches ErrorCall and assertion failures in IO, so the Report and GHC differ and no separate abort/recoverable contract exists. | [S1](../profiles/haskell.md#source-s1), [D13](#source-d13), [D18](#source-d18) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | partial | base 4.22 exports ExceptionContext, ExceptionWithContext, WhileHandling, addExceptionContext and annotateIO for attaching context and backtraces; converting to SomeException drops attached context. Full cause-chain semantics were not inspected. | [D18](#source-d18) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | partial | No declarative pre/postconditions in Haskell 2010 or GHC. Control.Exception.assert is a runtime check that GHC removes under -O or -fignore-asserts; third-party LiquidHaskell refinement types can state and statically check input/output contracts. | [D13](#source-d13), [D28](#source-d28) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | partial | IO separates external interactions; unsafe/foreign boundaries are outside this guarantee. | [S5](../profiles/haskell.md#source-s5), [S6](../profiles/haskell.md#source-s6) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | constructible | Functions constrained by the Monad class (6.3.6) run in whatever monad the caller supplies, abstracting over the monad type rather than an effect set or row; effect-row libraries were not reviewed. | [S4](../profiles/haskell.md#source-s4) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | partial | IO separates external interactions; unsafe/foreign boundaries are outside this guarantee. | [S5](../profiles/haskell.md#source-s5), [S6](../profiles/haskell.md#source-s6) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | third_party | LiquidHaskell, a third-party GHC plugin, refines types with logical predicates and checks totality, termination and functional correctness; not part of GHC or base. | [D28](#source-d28) |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | third_party | async withAsync scopes children; cancellation waits, raw async is unscoped. | [S11](../profiles/haskell.md#source-s11) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | third_party | async withAsync scopes children; cancellation waits, raw async is unscoped. | [S11](../profiles/haskell.md#source-s11) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | third_party | async withAsync scopes children; cancellation waits, raw async is unscoped. | [S11](../profiles/haskell.md#source-s11) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | Control.Concurrent provides threads, MVar/Chan and semaphores. | [S12](../profiles/haskell.md#source-s12) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | standard_library | Control.Concurrent provides threads, MVar/Chan and semaphores. | [S12](../profiles/haskell.md#source-s12) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | Control.Concurrent provides threads, MVar/Chan and semaphores. | [S12](../profiles/haskell.md#source-s12) |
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
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | language | Template Haskell quotations/splices have phase and declaration-group constraints. 2026-10-12: F28.derivation split out with Report/GHC deriving sources. | [S14](../profiles/haskell.md#source-s14) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | language | Haskell 2010 generates Eq, Ord, Enum, Bounded, Show and Read instances only when a deriving clause names them, and only if every constituent type already has the instance (so a function-typed field blocks derived Eq/Ord). Derived Eq/Ord compare constructors in declaration order, then fields left to right, strictly. GHC adds stock deriving of Functor/Foldable/Traversable/Generic/Data/Lift and newtype/anyclass/via strategies (DerivingStrategies in GHC2024; DerivingVia and DeriveAnyClass in neither edition). The Report's derivable classes include no hashing class; Hashable comes from the third-party hashable package. | [S2](../profiles/haskell.md#source-s2), [S4](../profiles/haskell.md#source-s4), [D2](#source-d2), [D4](#source-d4), [D5](#source-d5), [D6](#source-d6), [D27](#source-d27) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | language | Template Haskell quotations/splices have phase and declaration-group constraints. 2026-10-12: F28.derivation split out with Report/GHC deriving sources. | [S14](../profiles/haskell.md#source-s14) |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | partial | TH reify is compile-time introspection, not general runtime reflection. | [S14](../profiles/haskell.md#source-s14) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | Handle/file operations are IO actions with IO errors. | [S5](../profiles/haskell.md#source-s5) |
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
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | Cabal projects/freeze/index-state constrain resolution, not artifact trust. | [S13](../profiles/haskell.md#source-s13) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | tooling | Cabal projects/freeze/index-state constrain resolution, not artifact trust. | [S13](../profiles/haskell.md#source-s13) |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | tooling | Cabal projects/freeze/index-state constrain resolution, not artifact trust. | [S13](../profiles/haskell.md#source-s13) |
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
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | tooling | GHC runtime/profiling exposes managed heap and retention; no measured latency claim. | [S7](../profiles/haskell.md#source-s7) |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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

[Haskell Data.Array](https://www.haskell.org/onlinereport/haskell2010/haskellch14.html)

Inspected: Immutable arrays, index ranges, update and undefined element boundaries.

Limits: Documentary semantics only; no comparator execution, benchmark or production qualification.

## Source D2

[Haskell 2010 Report ch.11 derived instances](https://www.haskell.org/onlinereport/haskell2010/haskellch11.html)

Inspected: Derivable classes (Eq, Ord, Enum, Bounded, Show, Read), constituent-type instance requirement, generation only with a deriving clause, constructor-declaration order and left-to-right lexicographic Eq/Ord, strictness of derived Eq/Ord in both arguments.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D3

[Haskell 2010 Report ch.20 Data.List](https://www.haskell.org/onlinereport/haskell2010/haskellch20.html)

Inspected: Stable sort/sortBy, insert, partition, nub (O(n^2), first occurrence kept), group, find/findIndex/elemIndex/lookup, (!!), and the By-function equivalence/total-ordering assumptions.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D4

[GHC 9.14.1 User's Guide: controlling extensions and language editions](https://downloads.haskell.org/ghc/9.14.1/docs/users_guide/exts/control.html)

Inspected: GHC2021 used by default when no edition is requested; GHC2024 recommended for new code; extension membership lists for GHC2021 and GHC2024 (e.g. DerivingStrategies, LambdaCase, GADTs, DataKinds in GHC2024 only; DerivingVia, DeriveAnyClass, LinearTypes, ViewPatterns, OrPatterns in neither).

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D5

[GHC 9.14.1 User's Guide: deriving strategies](https://downloads.haskell.org/ghc/9.14.1/docs/users_guide/exts/deriving_strategies.html)

Inspected: stock, newtype, anyclass and via strategies; default strategy resolution for newtypes and non-stock classes; DerivingStrategies since 8.2.1 and in GHC2024.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D6

[GHC 9.14.1 User's Guide: deriving instances of extra classes](https://downloads.haskell.org/ghc/9.14.1/docs/users_guide/exts/deriving_extra.html)

Inspected: Stock deriving of Functor, Foldable, Traversable, Generic/Generic1, Data and Lift with their enabling extensions; Typeable derivations ignored.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D7

[GHC 9.14.1 User's Guide: OrPatterns](https://downloads.haskell.org/ghc/9.14.1/docs/users_guide/exts/or_patterns.html)

Inspected: Or-pattern syntax (p1; ...; pn), since 9.12.1; or-patterns may not bind variables or constraints.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D8

[GHC 9.14.1 User's Guide: ViewPatterns](https://downloads.haskell.org/ghc/9.14.1/docs/users_guide/exts/view_patterns.html)

Inspected: View pattern form (expression -> pattern), since 6.10.1, application of the view function to the scrutinee and use of earlier bound variables.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D9

[GHC 9.14.1 User's Guide: warnings](https://downloads.haskell.org/ghc/9.14.1/docs/users_guide/using-warnings.html)

Inspected: Default, -W and -Wall groups; -Wincomplete-patterns (in -W), -Wincomplete-uni-patterns, -Wincomplete-record-updates, -Wincomplete-record-selectors and -Worphans (in -Wall only); -Wmissing-methods on by default.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D10

[GHC 9.14.1 User's Guide: LinearTypes](https://downloads.haskell.org/ghc/9.14.1/docs/users_guide/exts/linear_types.html)

Inspected: Experimental status, definition of linearity (argument consumed exactly once when result consumed exactly once), multiplicities declared never inferred, let-binding and record-field limits.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D11

[GHC 9.14.1 User's Guide: type-level literals](https://downloads.haskell.org/ghc/9.14.1/docs/users_guide/exts/type_literals.html)

Inspected: Natural/Symbol/Char type-level literals under DataKinds, natVal/symbolVal, type-level arithmetic and comparison families evaluated only on concrete arguments.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D12

[GHC 9.14.1 User's Guide: pragmas (SPECIALIZE, INLINABLE)](https://downloads.haskell.org/ghc/9.14.1/docs/users_guide/exts/pragmas.html)

Inspected: SPECIALIZE copies plus rewrite rules, -O specialisation within a module, INLINABLE-enabled cross-module specialisation, SPECIALIZE instance.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D13

[GHC 9.14.1 User's Guide: assertions](https://downloads.haskell.org/ghc/9.14.1/docs/users_guide/exts/assert.html)

Inspected: Control.Exception.assert rewriting with source location, catchable assertion failures, removal under -O or -fignore-asserts.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D14

[GHC 9.14.1 release notes](https://downloads.haskell.org/ghc/9.14.1/docs/users_guide/9.14.1-notes.html)

Inspected: LinearTypes non-linear record fields, RequiredTypeArguments in constructors, SPECIALISE expression syntax, -Wincomplete-record-selectors added to -Wall.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D15

[GHC LTS releases announcement (2025-07-07)](https://blog.haskell.org/ghc-lts-releases/)

Inspected: States that GHC 9.14 is the first LTS series with at least two (target three) years of updates.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D16

[GHC download directory index](https://downloads.haskell.org/ghc/)

Inspected: Release directories: 9.14.1 (2025-12-19), 9.12.4 (2026-03-27), 9.12.5 and 9.14.2 release candidates, 10.0.1-alpha1 (2026-09-18). Directory listing only, not release notes for each version.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D17

[base 4.22.0.0 Data.IORef](https://hackage-content.haskell.org/package/base-4.22.0.0/docs/Data-IORef.html)

Inspected: IORef as mutable variable in IO, atomicModifyIORef, memory-model reordering note and barrier operations.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D18

[base 4.22.0.0 Control.Exception](https://hackage-content.haskell.org/package/base-4.22.0.0/docs/Control-Exception.html)

Inspected: throw/throwIO signatures with Exception constraints, imprecise exceptions from pure code, ExceptionContext/ExceptionWithContext/WhileHandling/annotateIO exports, SomeException context dropping, ErrorCall and assert signatures.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D19

[base 4.22.0.0 Data.Eq](https://hackage-content.haskell.org/package/base-4.22.0.0/docs/Data-Eq.html)

Inspected: Report defines no Eq laws; reflexivity/symmetry/transitivity/extensionality/negation are encouraged properties without an enforcement mechanism.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D20

[base 4.22.0.0 Data.Ord](https://hackage-content.haskell.org/package/base-4.22.0.0/docs/Data-Ord.html)

Inspected: Ord described as a total order with expected properties; comparing, Down and clamp signatures.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D21

[transformers 0.6.3.0 Control.Monad.Trans.Cont](https://hackage-content.haskell.org/package/transformers/docs/Control-Monad-Trans-Cont.html)

Inspected: Continuation monad transformer: callCC escape continuations, reset/shift delimited continuations, ContT lifting limitation.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D22

[containers documentation: Sequence](https://haskell-containers.readthedocs.io/en/latest/sequence.html)

Inspected: Fast access at both ends and concatenation; lookup/!? return Nothing out of bounds while index throws a runtime error.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D23

[containers documentation: Map](https://haskell-containers.readthedocs.io/en/latest/map.html)

Inspected: Ord/Eq key requirement, ascending-key toList/toAscList, immutable maps, strict versus lazy variants.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D24

[containers documentation: Set](https://haskell-containers.readthedocs.io/en/latest/set.html)

Inspected: Ord/Eq element requirement, ascending toList, immutability, insert replacing an existing equal element.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D25

[containers 0.8.1 Data.Sequence API](https://hackage-content.haskell.org/package/containers-0.8.1/docs/Data-Sequence.html)

Inspected: Module description: size-annotated 2-3 finger trees, constant-time ends and logarithmic split/index with amortized bounds that hold persistently, unchecked maxBound size limit; sort/unstableSort signatures only (page text truncated before their prose).

Limits: Fetched page text was truncated before per-function prose; module description only. No execution.

## Source D26

[unordered-containers 0.2.21 package description](https://hackage-content.haskell.org/package/unordered-containers)

Inspected: Hashing-based containers, declared worst-case/amortized costs, explicit lack of HashDoS defences and recommendation of Data.Map/Data.Set for untrusted keys.

Limits: Third-party package/project description fetched 2026-10-12; not a full API or soundness audit; no execution.

## Source D27

[hashable 1.5.1.0 package description](https://hackage-content.haskell.org/package/hashable)

Inspected: Hashable class for in-memory hashing-based structures; hash values not stable across machines or versions; random-initial-seed flag is not a security feature.

Limits: Third-party package/project description fetched 2026-10-12; not a full API or soundness audit; no execution.

## Source D28

[LiquidHaskell project site](https://ucsd-progsys.github.io/liquidhaskell/)

Inspected: Refinement types as a GHC plugin; totality, termination and functional-correctness checking; proving properties such as ++ associativity.

Limits: Third-party package/project description fetched 2026-10-12; not a full API or soundness audit; no execution.

## Source D29

[base 4.22.0.0 Data.List](https://hackage-content.haskell.org/package/base-4.22.0.0/docs/Data-List.html)

Inspected: Exported signatures including sortOn :: Ord b => (a -> b) -> [a] -> [a], (!?) returning Maybe, HasCallStack on (!!) and head; singly-linked list note.

Limits: Fetched page text was truncated before function prose; only signatures and the list-type note were inspected. No execution.
