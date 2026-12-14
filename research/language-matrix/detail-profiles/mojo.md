# Mojo detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/mojo.md) · [Detail owner](../details/mojo.json)

Reviewed: 2026-12-14 UTC. Scope: Mojo 1.1.0 manual/std pages reviewed 2026-10-12 (compiler open source since 2026-08-18). F03 matching and destructuring rechecked against 1.2.0 on 2026-12-14; older let/fn-era assumptions are not imported.

Targeted granular documentary review, not measured execution. Missing cells are unknown; representation, semantic guarantees and delivery are never inherited from family ratings. 2026-10-12 check: rechecked F03.pattern_matching (absent, explicit manual statement) and the F19 conventions group against 1.1.0 pages (no corrections; history added from v24.6 notes); filled 6 priority-family questions (F07.function_values partial; F07.lambdas, F07.lexical_capture, F07.mutable_capture, F07.higher_order, F23.checked_exceptions language) and recorded F07.escaping_closure as an investigated unknown, from record S9/S13/S14/S15/S17. The errors, traits, structs, generics and collections pages could not be re-read today (fetch rate limits), so F04/F12/F15/F23 claims citing D1-D4/S5/S10 were not re-verified. No execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | Variables are mutable by default; lexical blocks permit shadowing. | [D5](#source-d5) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | partial | Immutable arguments and compile-time constants exist; do not resurrect removed ordinary let bindings. | [D5](#source-d5) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | Variables are mutable by default; lexical blocks permit shadowing. | [D5](#source-d5) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | Variables are mutable by default; lexical blocks permit shadowing. | [D5](#source-d5) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | language | Compile-time constants differ from runtime variables; a transferred source is invalid until reinitialized. | [D5](#source-d5) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | Compile-time constants differ from runtime variables; a transferred source is invalid until reinitialized. | [D5](#source-d5) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | if/elif/else and conditional expressions use short-circuit boolean evaluation. | [D6](#source-d6) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | if/elif/else and conditional expressions use short-circuit boolean evaluation. | [D6](#source-d6) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | Named functions and return use current calling conventions; no global termination guarantee. | [S9](../profiles/mojo.md#source-s9) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | Named functions and return use current calling conventions; no global termination guarantee. | [S9](../profiles/mojo.md#source-s9) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Named functions and return use current calling conventions; no global termination guarantee. | [S9](../profiles/mojo.md#source-s9) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | while/for use condition or iterator exhaustion; else runs on normal completion, including zero iterations, not break/return. | [D6](#source-d6) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | while/for use condition or iterator exhaustion; else runs on normal completion, including zero iterations, not break/return. | [D6](#source-d6) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | while/for use condition or iterator exhaustion; else runs on normal completion, including zero iterations, not break/return. | [D6](#source-d6) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | while/for use condition or iterator exhaustion; else runs on normal completion, including zero iterations, not break/return. | [D6](#source-d6) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | while/for use condition or iterator exhaustion; else runs on normal completion, including zero iterations, not break/return. | [D6](#source-d6) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | while/for use condition or iterator exhaustion; else runs on normal completion, including zero iterations, not break/return. | [D6](#source-d6) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | language | while/for use condition or iterator exhaustion; else runs on normal completion, including zero iterations, not break/return. | [D6](#source-d6) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Structs combine typed fields, initialization and methods. | [S11](../profiles/mojo.md#source-s11) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | List patterns can bind a middle segment of a sized, subscriptable collection. This is not a general iterator claim. | [S18](../profiles/mojo.md#source-s18) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | Mojo 1.2.0 adds match/case, alternatives separated by \| and guarded arms. The first successful case wins. The older 1.1.0 absence no longer applies. | [S18](../profiles/mojo.md#source-s18), [S19](../profiles/mojo.md#source-s19) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | Mojo 1.2.0 adds match/case, alternatives separated by \| and guarded arms. The first successful case wins. The older 1.1.0 absence no longer applies. | [S18](../profiles/mojo.md#source-s18), [S19](../profiles/mojo.md#source-s19) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | language | Mojo 1.2.0 adds match/case, alternatives separated by \| and guarded arms. The first successful case wins. The older 1.1.0 absence no longer applies. | [S18](../profiles/mojo.md#source-s18), [S19](../profiles/mojo.md#source-s19) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | standard_library | Array has compile-time extent. | [D3](#source-d3) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | List is a dynamic array; Dict, Set, Deque and BinaryHeap provide distinct collection contracts. | [D1](#source-d1) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | standard_library | Span is a nonowning contiguous view governed by origins; it does not transfer allocation ownership. | [D4](#source-d4) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | standard_library | linked_list supplies a doubly linked representation, separate from array-backed List. | [D2](#source-d2) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | List is a dynamic array; Dict, Set, Deque and BinaryHeap provide distinct collection contracts. | [D1](#source-d1) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | List is a dynamic array; Dict, Set, Deque and BinaryHeap provide distinct collection contracts. | [D1](#source-d1) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | standard_library | List is a dynamic array; Dict, Set, Deque and BinaryHeap provide distinct collection contracts. | [D1](#source-d1) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | standard_library | List is a dynamic array; Dict, Set, Deque and BinaryHeap provide distinct collection contracts. | [D1](#source-d1) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | partial | Standard collection check policy differs across CPU/GPU contexts; availability does not imply universal enabled checks. | [D1](#source-d1) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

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
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | partial | Named functions, thin lambdas and closures can be passed as runtime arguments (greet_all(names, greeter)). A closure can be assigned to a new variable or passed by value only when built with {var^} over Copyable captures; returning or storing closures in data structures is not described in the inspected pages. | [S13](../profiles/mojo.md#source-s13), [S14](../profiles/mojo.md#source-s14) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | lambda (x: Int) -> Int: x + 1 defines an anonymous single-expression function; nested def declarations with capture lists define named closures. A thin lambda carries no state; a lambda that captures is a closure. | [S14](../profiles/mojo.md#source-s14), [S13](../profiles/mojo.md#source-s13) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Captures are explicit in a capture list: imm (immutable reference, default for a bare name), mut (mutable reference), var (copy at definition), var name^ (move, consuming the outer binding) and ref (shares the captured name's origin and mutability). An empty list forbids referring to outer values; imm captures observe later changes to the original. | [S13](../profiles/mojo.md#source-s13) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | A mut capture is a mutable reference, so calls such as accumulate(10) update the outer variable directly; var captures instead mutate the closure's own copy. Exclusivity of a live mut capture against other accesses is not stated on these pages, so no synchronization or alias guarantee is claimed. | [S13](../profiles/mojo.md#source-s13), [S14](../profiles/mojo.md#source-s14) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | unknown | Investigated 2026-10-12: the closures and lambda pages define capture conventions and {var^} copyability but do not state whether a closure with reference captures can outlive its defining scope, or how a returned closure retains its environment. Leave unqualified until an origin-based escape rule is documented. | [S13](../profiles/mojo.md#source-s13), [S14](../profiles/mojo.md#source-s14) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | A function can take a callable through a statically typed parameter bound such as def greet_all[G: def(String) -> None]\(names: List[String], greet: G). Runtime arguments accept thin lambdas and closures; closures cannot be used where a compile-time function-pointer parameter is required. | [S13](../profiles/mojo.md#source-s13), [S14](../profiles/mojo.md#source-s14) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | language | for invokes __iter__/__next__/__len__; default elements are immutable references, while for ref permits mutation. | [D6](#source-d6) |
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
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | language | Current function declarations support named/default and variadic parameters under static type rules. | [S9](../profiles/mojo.md#source-s9) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | language | Current function declarations support named/default and variadic parameters under static type rules. | [S9](../profiles/mojo.md#source-s9) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | language | Current function declarations support named/default and variadic parameters under static type rules. | [S9](../profiles/mojo.md#source-s9) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | absent | Current structs do not provide class inheritance or built-in dynamic method dispatch; Python interop is separate. | [S11](../profiles/mojo.md#source-s11) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | Structs combine typed fields, initialization and methods. | [S11](../profiles/mojo.md#source-s11) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Structs combine typed fields, initialization and methods. | [S11](../profiles/mojo.md#source-s11) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Traits constrain required behavior and support declared reusable implementations. | [S5](../profiles/mojo.md#source-s5) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | language | Traits constrain required behavior and support declared reusable implementations. | [S5](../profiles/mojo.md#source-s5) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | absent | Current structs do not provide class inheritance or built-in dynamic method dispatch; Python interop is separate. | [S11](../profiles/mojo.md#source-s11) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | absent | Current structs do not provide class inheritance or built-in dynamic method dispatch; Python interop is separate. | [S11](../profiles/mojo.md#source-s11) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Traits constrain required behavior and support declared reusable implementations. | [S5](../profiles/mojo.md#source-s5) |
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
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | language | Read/mutate/transfer conventions and origins constrain access and ownership transfer. 2026-10-12 recheck (1.1.0): default immutable reference, mut, var (ownership; transfer with ^), ref (parametric mutability), out and deinit conventions; argument exclusivity rejects a mut reference coexisting with another reference, except for trivial register-passable types. v24.6 renamed borrowed/inout to read/mut and Lifetime to Origin. | [S2](../profiles/mojo.md#source-s2), [S3](../profiles/mojo.md#source-s3), [S17](../profiles/mojo.md#source-s17) |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | language | Read/mutate/transfer conventions and origins constrain access and ownership transfer. 2026-10-12 recheck (1.1.0): default immutable reference, mut, var (ownership; transfer with ^), ref (parametric mutability), out and deinit conventions; argument exclusivity rejects a mut reference coexisting with another reference, except for trivial register-passable types. v24.6 renamed borrowed/inout to read/mut and Lifetime to Origin. | [S2](../profiles/mojo.md#source-s2), [S3](../profiles/mojo.md#source-s3), [S17](../profiles/mojo.md#source-s17) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | language | Read/mutate/transfer conventions and origins constrain access and ownership transfer. 2026-10-12 recheck (1.1.0): default immutable reference, mut, var (ownership; transfer with ^), ref (parametric mutability), out and deinit conventions; argument exclusivity rejects a mut reference coexisting with another reference, except for trivial register-passable types. v24.6 renamed borrowed/inout to read/mut and Lifetime to Origin. | [S2](../profiles/mojo.md#source-s2), [S3](../profiles/mojo.md#source-s3), [S17](../profiles/mojo.md#source-s17) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | language | Read/mutate/transfer conventions and origins constrain access and ownership transfer. 2026-10-12 recheck (1.1.0): default immutable reference, mut, var (ownership; transfer with ^), ref (parametric mutability), out and deinit conventions; argument exclusivity rejects a mut reference coexisting with another reference, except for trivial register-passable types. v24.6 renamed borrowed/inout to read/mut and Lifetime to Origin. | [S2](../profiles/mojo.md#source-s2), [S3](../profiles/mojo.md#source-s3), [S17](../profiles/mojo.md#source-s17) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | language | Origins track borrowed lifetimes; unsafe erasure moves obligations to the programmer. | [S3](../profiles/mojo.md#source-s3) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | language | Read/mutate/transfer conventions and origins constrain access and ownership transfer. 2026-10-12 recheck (1.1.0): default immutable reference, mut, var (ownership; transfer with ^), ref (parametric mutability), out and deinit conventions; argument exclusivity rejects a mut reference coexisting with another reference, except for trivial register-passable types. v24.6 renamed borrowed/inout to read/mut and Lifetime to Origin. | [S2](../profiles/mojo.md#source-s2), [S3](../profiles/mojo.md#source-s3), [S17](../profiles/mojo.md#source-s17) |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | language | ASAP destruction can occur at last use, earlier than lexical scope; keepalive matters for resources such as locks. | [S4](../profiles/mojo.md#source-s4) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | language | ASAP destruction can occur at last use, earlier than lexical scope; keepalive matters for resources such as locks. | [S4](../profiles/mojo.md#source-s4) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | language | try/except and context management handle errors; destructor ordering still follows ownership rules. | [S10](../profiles/mojo.md#source-s10) |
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
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | partial | Python/C interoperation is documented; supported types and lifetime conventions bound the interface. | [S7](../profiles/mojo.md#source-s7) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | try/except and context management handle errors; destructor ordering still follows ownership rules. | [S10](../profiles/mojo.md#source-s10) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | language | Functions are non-raising by default; raises marks a function that can fail, and a non-raising function calling a raising function must handle the possible errors. Typed errors let the declaration name the custom error type the function can raise. This checks whether and what a function may raise, not aborts or foreign failures. | [S9](../profiles/mojo.md#source-s9) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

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
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | partial | Compile-time introspection and parameter evaluation exist; not evidence of unrestricted runtime member reflection. | [S12](../profiles/mojo.md#source-s12) |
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
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | partial | Compile-time introspection and parameter evaluation exist; not evidence of unrestricted runtime member reflection. | [S12](../profiles/mojo.md#source-s12) |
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
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | Packaging/version workflow is documented separately from core-language guarantees. | [S8](../profiles/mojo.md#source-s8) |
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
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | partial | Python/C interoperation is documented; supported types and lifetime conventions bound the interface. | [S7](../profiles/mojo.md#source-s7) |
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
| [F34.ai_task_evaluation](../detail-features/f34.md#f34ai_task_evaluation) Executed AI task evaluations | unknown | AI-facing skills/docs/MCP claims are not a controlled cross-model task evaluation. | [S6](../profiles/mojo.md#source-s6) |
| [F34.recovery](../detail-features/f34.md#f34recovery) Recoverable agent tool state | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## Source D1

[Collections](https://mojolang.org/docs/std/collections/)

Inspected: Array/List/Dict/Set/Deque/BinaryHeap/Span catalog and bounds-check policy.

Limits: Targeted documentary review; no new execution.

## Source D2

[Linked list module](https://mojolang.org/docs/std/collections/linked_list/)

Inspected: Doubly linked standard collection.

Limits: Targeted documentary review; no new execution.

## Source D3

[Array module](https://mojolang.org/docs/std/collections/array/)

Inspected: Compile-time fixed extent.

Limits: Targeted documentary review; no new execution.

## Source D4

[Span module](https://mojolang.org/docs/std/collections/span/)

Inspected: Nonowning contiguous span and origin/lifetime constraints.

Limits: Targeted documentary review; no new execution.

## Source D5

[Variables](https://mojolang.org/docs/manual/variables/)

Inspected: var, mutability defaults, scope/shadowing, copying versus transfer and reference bindings.

Limits: Targeted documentary review; no new execution.

## Source D6

[Control flow](https://mojolang.org/docs/manual/control-flow/)

Inspected: 1.1.0: if/elif/else; while/for; loop else; iterator protocol; ref iteration; lack of match/switch superseded by S18-S19.

Limits: Targeted documentary review; no new execution.
