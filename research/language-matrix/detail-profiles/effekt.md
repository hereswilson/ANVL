# Effekt detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/effekt.md) · [Detail owner](../details/effekt.json)

Reviewed: 2026-10-12 UTC. Scope: Rolling Effekt tour/concept docs and main-branch compiler/library sources re-read 2026-10-12 (npm latest 0.82.0); no release/runtime pin.

Subfeatures cite specific contracts; missing entries remain unknown and broad support is never copied into them. S sources reuse the broad dossier, D sources add narrow references. Research prototypes, conditional proofs and backend-specific behavior are not general production guarantees. 2026-10-12 check: rechecked 13 existing priority-family claims and version statements; corrected F03.records/tuples/destructuring (partial -> language) and F04.singly_linked_list (constructible -> standard_library), split F07.lexical_capture and F24.effect_polymorphism out of groups with sharper notes; filled 28 priority-family questions (3 recorded as sourced unknowns) (F03.pattern_guards, record_update[unknown]; F04.persistent_sequence, fixed_array, dynamic_array[unknown], slice[unknown], bounds_checking, array_repetition, ordered_map, set, sort_in_place, sort_copy, stable_sort, unstable_sort, sort_comparator, linear_search, partition; F07.mutable_capture; F12.type_classes; F15.global_inference, generic_constraints; F23.checked_exceptions, result, error_propagation, panic_abort, conditions_restarts, error_causes; F24.purity) from S18, S20-S31 and D1-D2; no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | VAR/VAL and lexical blocks distinguish reassignment from immutable local values. | [S11](../profiles/effekt.md#source-s11), [S9](../profiles/effekt.md#source-s9) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | VAR/VAL and lexical blocks distinguish reassignment from immutable local values. | [S11](../profiles/effekt.md#source-s11), [S9](../profiles/effekt.md#source-s9) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | VAR/VAL and lexical blocks distinguish reassignment from immutable local values. | [S11](../profiles/effekt.md#source-s11), [S9](../profiles/effekt.md#source-s9) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | VAR/VAL and lexical blocks distinguish reassignment from immutable local values. | [S11](../profiles/effekt.md#source-s11), [S9](../profiles/effekt.md#source-s9) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | Typed direct functions nest; mutual recursion is top-level only. | [S9](../profiles/effekt.md#source-s9) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Typed direct functions nest; mutual recursion is top-level only. | [S9](../profiles/effekt.md#source-s9) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | WHILE checks a condition before its body and is the sole native loop construct. | [S11](../profiles/effekt.md#source-s11) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | standard_library | EACH uses inclusive-start/exclusive-end; LOOP/REPEAT handle labeled Control operations. | [S11](../profiles/effekt.md#source-s11) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | standard_library | EACH uses inclusive-start/exclusive-end; LOOP/REPEAT handle labeled Control operations. | [S11](../profiles/effekt.md#source-s11) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | standard_library | EACH uses inclusive-start/exclusive-end; LOOP/REPEAT handle labeled Control operations. | [S11](../profiles/effekt.md#source-s11) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | standard_library | EACH uses inclusive-start/exclusive-end; LOOP/REPEAT handle labeled Control operations. | [S11](../profiles/effekt.md#source-s11) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | standard_library | EACH uses inclusive-start/exclusive-end; LOOP/REPEAT handle labeled Control operations. | [S11](../profiles/effekt.md#source-s11) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | WHILE checks a condition before its body and is the sole native loop construct. | [S11](../profiles/effekt.md#source-s11) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | partial | WHILE has an optional ending ELSE branch; not every library break shares that contract. | [S11](../profiles/effekt.md#source-s11) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Named records and tuples support construction, field access (records), match and irrefutable val bindings. Corrected 2026-10-12 from partial: missing update syntax belongs to F03.record_update. | [S12](../profiles/effekt.md#source-s12) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | Named records and tuples support construction, field access (records), match and irrefutable val bindings. Corrected 2026-10-12 from partial: missing update syntax belongs to F03.record_update. | [S12](../profiles/effekt.md#source-s12) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | Algebraic constructors and recursive datatypes support matching. | [S7](../profiles/effekt.md#source-s7) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | Algebraic constructors and recursive datatypes support matching. | [S7](../profiles/effekt.md#source-s7) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Named records and tuples support construction, field access (records), match and irrefutable val bindings. Corrected 2026-10-12 from partial: missing update syntax belongs to F03.record_update. | [S12](../profiles/effekt.md#source-s12) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | Algebraic constructors and recursive datatypes support matching. | [S7](../profiles/effekt.md#source-s7) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | partial | The tour states an exhaustivity check and the compiler schedules it; error-versus-warning severity and covered pattern forms are not documented; diagnostics not executed. | [S17](../profiles/effekt.md#source-s17), [S7](../profiles/effekt.md#source-s7) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | Pattern guards start with `and` and refine a case with a Bool condition. | [S7](../profiles/effekt.md#source-s7) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | Algebraic constructors and recursive datatypes support matching. | [S7](../profiles/effekt.md#source-s7) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | unknown | The records tour documents construction, access and matching but no update/copy syntax. | [S12](../profiles/effekt.md#source-s12) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | standard_library | Array is a mutable 0-indexed fixed-size array with constant-time get/set. | [S28](../profiles/effekt.md#source-s28) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | unknown | array resize returns a new array; no growable vector type was found in the inspected modules. | [S28](../profiles/effekt.md#source-s28) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | unknown | array sliced returns a new array (a copy); no non-copying view type was found in the inspected modules. | [S28](../profiles/effekt.md#source-s28) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | standard_library | The standard list module defines List[A] as Nil()/Cons(head, tail). Corrected 2026-10-12 from constructible (the earlier note cited the datatype tour only). | [S27](../profiles/effekt.md#source-s27) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | standard_library | List is an immutable Nil/Cons datatype, so operations return new lists and leave old versions intact; complexity guarantees are not documented. | [S27](../profiles/effekt.md#source-s27) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | standard_library | Map is an ordered immutable balanced binary tree using the comparison stored at construction; foreach/keys/toList traverse in key order. | [S29](../profiles/effekt.md#source-s29) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | Set is an ordered immutable balanced tree; uniqueness follows the stored comparison function (Equal), not a hash. | [D1](#source-d1) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | standard_library | Scheduler case study imports the `dequeue` module and uses Dequeue immutably (pushFront/popBack return new queues); capacity/complexity contracts unreviewed. | [S6](../profiles/effekt.md#source-s6) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | standard_library | Array get/set abort the program out of bounds (JS throws, LLVM exits); list get raises Exception[OutOfBounds]; unsafeAllocate leaves elements undefined. | [S28](../profiles/effekt.md#source-s28), [S27](../profiles/effekt.md#source-s27) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | array(size, init) fills every slot with one value; fill overwrites in place. | [S28](../profiles/effekt.md#source-s28) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | array sort reorders the array in place with a caller-supplied Ordering function. | [S28](../profiles/effekt.md#source-s28) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | list sortBy is a stable mergesort returning a new list; the source notes it is not stack-safe. | [S27](../profiles/effekt.md#source-s27) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | list sortBy is a stable mergesort returning a new list; the source notes it is not stack-safe. | [S27](../profiles/effekt.md#source-s27) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | partial | array sort is documented as unstable quicksort; no time or memory bound is stated. | [S28](../profiles/effekt.md#source-s28) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | partial | Callers supply lessOrEqual (list) or an Ordering function (array); behavior for inconsistent comparisons is not documented. | [S27](../profiles/effekt.md#source-s27), [S28](../profiles/effekt.md#source-s28) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | list find returns the first match as Option (None if absent); indexOf takes an eq block and returns Option[Int]. | [S27](../profiles/effekt.md#source-s27) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | partial | list partition returns a new pair (satisfying, rest); order preservation is not stated. | [S27](../profiles/effekt.md#source-s27) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | partial | Unicode Char/String literals and SHOW exist; encoding/normalization guarantees need separate checks. | [S10](../profiles/effekt.md#source-s10) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | partial | Unicode Char/String literals and SHOW exist; encoding/normalization guarantees need separate checks. | [S10](../profiles/effekt.md#source-s10) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | standard_library | Frontend case study uses regex and substring/split helpers; no complexity guarantee follows. | [S15](../profiles/effekt.md#source-s15) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | standard_library | Frontend case study uses regex and substring/split helpers; no complexity guarantee follows. | [S15](../profiles/effekt.md#source-s15) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | partial | Int/Double have backend-specific operations; exact cross-backend overflow/remainder agreement is unqualified. | [S18](../profiles/effekt.md#source-s18) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | partial | Int/Double have backend-specific operations; exact cross-backend overflow/remainder agreement is unqualified. | [S18](../profiles/effekt.md#source-s18) |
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
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | partial | Blocks are second-class (passed, not returned); `box` makes first-class values (returnable, storable, e.g. boxed thunks in a Dequeue) whose `at {...}` capture set must stay in scope where they are unboxed. | [S2](../profiles/effekt.md#source-s2), [S20](../profiles/effekt.md#source-s20), [S6](../profiles/effekt.md#source-s6) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Block/function arguments express callbacks with tracked required capabilities. | [S9](../profiles/effekt.md#source-s9), [S3](../profiles/effekt.md#source-s3) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Blocks and boxed functions retain their definition environment, including capabilities and mutable variables; captures are inferred. | [S2](../profiles/effekt.md#source-s2), [S20](../profiles/effekt.md#source-s20) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | Blocks may update outer var bindings; a boxed closure over a region variable carries the region in its capture set and may be unboxed only while the region is in scope; the ref module gives heap references that may escape. | [S4](../profiles/effekt.md#source-s4), [D2](#source-d2) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | partial | Blocks are second-class (passed, not returned); `box` makes first-class values (returnable, storable, e.g. boxed thunks in a Dequeue) whose `at {...}` capture set must stay in scope where they are unboxed. | [S2](../profiles/effekt.md#source-s2), [S20](../profiles/effekt.md#source-s20), [S6](../profiles/effekt.md#source-s6) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Block/function arguments express callbacks with tracked required capabilities. | [S9](../profiles/effekt.md#source-s9), [S3](../profiles/effekt.md#source-s3) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | language | Handler resumptions expose suspended computation with tracked captures/state; resume may be called zero, one or many times. | [S2](../profiles/effekt.md#source-s2), [S4](../profiles/effekt.md#source-s4), [S6](../profiles/effekt.md#source-s6), [S24](../profiles/effekt.md#source-s24) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | constructible | Handler/scheduler examples suspend resumptions; not a complete reusable generator lifetime API. | [S6](../profiles/effekt.md#source-s6) |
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
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | unknown | Reviewed typed positional/block parameters do not establish these additional call forms. | [S9](../profiles/effekt.md#source-s9) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | unknown | Reviewed typed positional/block parameters do not establish these additional call forms. | [S9](../profiles/effekt.md#source-s9) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | unknown | Reviewed typed positional/block parameters do not establish these additional call forms. | [S9](../profiles/effekt.md#source-s9) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | Interfaces/objects provide operations and implementations distinct from ordinary records. | [S8](../profiles/effekt.md#source-s8) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | language | Interfaces/objects provide operations and implementations distinct from ordinary records. | [S8](../profiles/effekt.md#source-s8) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Interfaces/objects provide operations and implementations distinct from ordinary records. | [S8](../profiles/effekt.md#source-s8) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | partial | Uniform call syntax invokes free functions; it is not subclass method installation. | [S9](../profiles/effekt.md#source-s9) |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Interfaces/objects provide operations and implementations distinct from ordinary records. | [S8](../profiles/effekt.md#source-s8) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | partial | Name-based implicit parameters (e.g. ?compare) are filled from a same-named binding at the call site and propagate; there are no class/instance declarations and ambiguity rules are not documented. | [S23](../profiles/effekt.md#source-s23) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | Interfaces/objects provide operations and implementations distinct from ordinary records. | [S8](../profiles/effekt.md#source-s8) |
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
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Generic calls can infer type arguments; value parameters/recursive result types need annotations. | [S9](../profiles/effekt.md#source-s9) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Generic calls can infer type arguments; value parameters/recursive result types need annotations. | [S9](../profiles/effekt.md#source-s9) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | Generic calls can infer type arguments; value parameters/recursive result types need annotations. | [S9](../profiles/effekt.md#source-s9) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | partial | Type arguments are inferred at call sites, but value parameters must be annotated, type parameters are declared explicitly and recursive functions need return annotations. | [S9](../profiles/effekt.md#source-s9) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | partial | No bounded type parameters are documented; required operations are passed as (implicit) block parameters such as ?compare. | [S23](../profiles/effekt.md#source-s23) |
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
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | standard_library | Option constructors represent explicit absence. | [S7](../profiles/effekt.md#source-s7), [S11](../profiles/effekt.md#source-s11), [S31](../profiles/effekt.md#source-s31) |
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
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | partial | Nested namespaces and compiler module aggregation exist; full visibility rules remain unqualified. | [S13](../profiles/effekt.md#source-s13), [S17](../profiles/effekt.md#source-s17) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | partial | Nested namespaces and compiler module aggregation exist; full visibility rules remain unqualified. | [S13](../profiles/effekt.md#source-s13), [S17](../profiles/effekt.md#source-s17) |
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
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | partial | Captures/non-escape checks and scoped regions constrain escape, not exclusive borrowing. | [S2](../profiles/effekt.md#source-s2), [S4](../profiles/effekt.md#source-s4) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | partial | Captures/non-escape checks and scoped regions constrain escape, not exclusive borrowing. | [S2](../profiles/effekt.md#source-s2), [S4](../profiles/effekt.md#source-s4) |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | partial | Captures/non-escape checks and scoped regions constrain escape, not exclusive borrowing. | [S2](../profiles/effekt.md#source-s2), [S4](../profiles/effekt.md#source-s4) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | partial | Regions scope state; external-handle finalization is a separate contract. | [S4](../profiles/effekt.md#source-s4) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | tooling | Global references use managed collection; cycle/latency behavior unqualified. | [S4](../profiles/effekt.md#source-s4) |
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
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | partial | Backend extern declarations trust author-specified captures and host semantics. | [S5](../profiles/effekt.md#source-s5) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | partial | Backend extern declarations trust author-specified captures and host semantics. | [S5](../profiles/effekt.md#source-s5) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | standard_library | Option constructors represent explicit absence. | [S7](../profiles/effekt.md#source-s7), [S11](../profiles/effekt.md#source-s11), [S31](../profiles/effekt.md#source-s31) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | standard_library | Result[A, E] (Error(exception, msg) / Success(a)) is the reification of Exception[E]. | [S31](../profiles/effekt.md#source-s31) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | Operations require handlers; purity/effect requirements are relative to supplied capabilities. | [S3](../profiles/effekt.md#source-s3) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | language | Exception effects appear in result effect sets (e.g. Double / { Exception }) and programs with unhandled effects do not type-check. | [S24](../profiles/effekt.md#source-s24), [S21](../profiles/effekt.md#source-s21) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | standard_library | Exception[E] propagates through effect typing; value(r) re-raises a Result error into the effect and result{...} reifies it. No ?-style operator. | [S31](../profiles/effekt.md#source-s31) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | standard_library | panic is 'a fatal runtime error that cannot be caught', distinct from handled Exception[E] effects. | [S18](../profiles/effekt.md#source-s18), [S30](../profiles/effekt.md#source-s30) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | constructible | A handler may resume the raising computation with a value (or not), so restart-style recovery can be encoded with ordinary effects; no condition/restart library. | [S24](../profiles/effekt.md#source-s24) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | partial | raise carries a value of user type E plus a message; the library defines no cause-chain helper. | [S30](../profiles/effekt.md#source-s30) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | language | Operations require handlers; purity/effect requirements are relative to supplied capabilities. | [S3](../profiles/effekt.md#source-s3) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | language | Contextual effect polymorphism: a block parameter typed `/ {}` imposes no requirement on the callee, while effects the block uses are handled in the lexical scope where it is written; documented signatures need no effect variables. | [S20](../profiles/effekt.md#source-s20), [S21](../profiles/effekt.md#source-s21) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | language | Operations require handlers; purity/effect requirements are relative to supplied capabilities. | [S3](../profiles/effekt.md#source-s3) |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | partial | Capture-tracked capability values constrain language access, not all ambient OS authority. | [S2](../profiles/effekt.md#source-s2), [S3](../profiles/effekt.md#source-s3), [S25](../profiles/effekt.md#source-s25) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | partial | An empty effect set is relative and does not establish purity; boxed values track captures (`at {}`), which System C uses to track degree of impurity. | [S3](../profiles/effekt.md#source-s3), [S26](../profiles/effekt.md#source-s26) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | standard_library | Promise/await composes asynchronous IO; sibling cancellation/cleanup is unqualified. | [S14](../profiles/effekt.md#source-s14) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | standard_library | Promise/await composes asynchronous IO; sibling cancellation/cleanup is unqualified. | [S14](../profiles/effekt.md#source-s14) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | constructible | Handler/scheduler examples suspend resumptions; not a complete reusable generator lifetime API. | [S6](../profiles/effekt.md#source-s6) |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | partial | Scheduler case study implements cooperative fork/yield, not a multicore shared-memory guarantee. | [S6](../profiles/effekt.md#source-s6) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | partial | Generated display/show support is documented; not an unrestricted derivation framework. | [S10](../profiles/effekt.md#source-s10), [S18](../profiles/effekt.md#source-s18) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | partial | Compiler-provided SourcePosition captures call-site metadata. | [S18](../profiles/effekt.md#source-s18) |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | Node filesystem APIs return typed errors; browser tour substitutes a stub. | [S14](../profiles/effekt.md#source-s14) |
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
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | tooling | LSP and compiler caches exist; identity-sensitive typing associations constrain reuse. | [S1](../profiles/effekt.md#source-s1), [S17](../profiles/effekt.md#source-s17) |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | tooling | LSP and compiler caches exist; identity-sensitive typing associations constrain reuse. | [S1](../profiles/effekt.md#source-s1), [S17](../profiles/effekt.md#source-s17) |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | tooling | Documented compiler workflow includes interactive evaluation. | [S1](../profiles/effekt.md#source-s1) |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | partial | Pipeline selects LLVM/JS/Chez routes; mode and host runtime differ by backend. | [S17](../profiles/effekt.md#source-s17) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | partial | Pipeline selects LLVM/JS/Chez routes; mode and host runtime differ by backend. | [S17](../profiles/effekt.md#source-s17) |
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

[Effekt set library source](https://github.com/effekt-lang/effekt/blob/main/libraries/common/set.effekt)

Inspected: 2026-10-12: ordered finite immutable Set backed by balanced binary trees; stored `?compare: (A, A) => Ordering at {}` ('a pure, first-class comparison function'); generic variants JS-only.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.

## Source D2

[Variables tour](https://effekt-lang.org/tour/variables)

Inspected: 2026-10-12: var/val, no uninitialised variables, stack-allocated mutable variables mutated inside a foreach block.

Limits: Rolling primary documentation/source re-read 2026-10-12; no compiler execution.
