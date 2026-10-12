# Idris 2 detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/idris2.md) · [Detail owner](../details/idris2.json)

Reviewed: 2026-10-12 UTC. Scope: Idris 2 v0.8.0 (latest GitHub release, 2025-10-31); generated base/prelude/contrib APIs labelled 0.8.0-b6cbc25d5 (earlier claims cite 0.8.0 snapshots) and rolling tutorials, read 2026-10-12; backend snapshots need not coincide.

Subfeatures cite specific contracts; missing entries remain unknown and broad support is never copied into them. S sources reuse the broad dossier, D sources add narrow references. Research prototypes, conditional proofs and backend-specific behavior are not general production guarantees. 2026-10-12 check: rechecked 33 claims (all F03/F04/F07/F12/F15/F23/F24 claims plus negatives and versions), corrected 0, extended F04.bounds_checking with IOArray checked access (D1); filled 24 priority-family questions (plus F04.stable_sort recorded as unknown) and F28.derivation from S1/S4/S12 and D2-D12; no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | partial | Data.IORef mutates references; ordinary value definitions remain immutable. | [S14](../profiles/idris2.md#source-s14) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | Definitions/WHERE/LET use lexical scope; recursive declarations require typed dependency ordering. | [S1](../profiles/idris2.md#source-s1) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | Definitions/WHERE/LET use lexical scope; recursive declarations require typed dependency ordering. | [S1](../profiles/idris2.md#source-s1) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | Definitions/WHERE/LET use lexical scope; recursive declarations require typed dependency ordering. | [S1](../profiles/idris2.md#source-s1) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | Definitions/WHERE/LET use lexical scope; recursive declarations require typed dependency ordering. | [S1](../profiles/idris2.md#source-s1) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | Definitions/WHERE/LET use lexical scope; recursive declarations require typed dependency ordering. | [S1](../profiles/idris2.md#source-s1) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Definitions/WHERE/LET use lexical scope; recursive declarations require typed dependency ordering. | [S1](../profiles/idris2.md#source-s1) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Dependent datatypes/records and constructor patterns describe structured values. | [S1](../profiles/idris2.md#source-s1) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | Dependent datatypes/records and constructor patterns describe structured values. | [S1](../profiles/idris2.md#source-s1) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | Dependent datatypes/records and constructor patterns describe structured values. | [S1](../profiles/idris2.md#source-s1) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | Dependent datatypes/records and constructor patterns describe structured values. | [S1](../profiles/idris2.md#source-s1) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Dependent datatypes/records and constructor patterns describe structured values. | [S1](../profiles/idris2.md#source-s1) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | Dependent datatypes/records and constructor patterns describe structured values. | [S1](../profiles/idris2.md#source-s1) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | partial | Default covering checks reject missing cases; PARTIAL can opt out. | [S1](../profiles/idris2.md#source-s1) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | partial | A with clause can scrutinise a computed value (including a Bool test) and if/then/else selects on conditions; the reviewed tutorial pages show no separate inline guard clause on a pattern. | [S1](../profiles/idris2.md#source-s1), [D2](#source-d2) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | Dependent datatypes/records and constructor patterns describe structured values. | [S1](../profiles/idris2.md#source-s1) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | Record update syntax { field := value } replaces a field and $= applies a function to it, producing an updated record value. | [S1](../profiles/idris2.md#source-s1) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | language | The with rule matches an extra computed argument; a view such as Parity has a covering function whose dependent result refines how earlier arguments are matched. | [D2](#source-d2) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | standard_library | Base IOArray has fixed maxSize and mutable indexed optional elements in IO; backend physical layout remains unqualified. This differs from inductive length-indexed Vect. | [D1](#source-d1) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | partial | newArrayCopy allocates a separate array at least as large as the old one and copies entries; it does not resize the original or supply automatic vector growth/invalidation behavior. | [D1](#source-d1) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | standard_library | List uses Nil/Cons head-tail constructors; dependent Vect is also inductive, not a contiguous array. | [S1](../profiles/idris2.md#source-s1) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | standard_library | List uses Nil/Cons head-tail constructors; dependent Vect is also inductive, not a contiguous array. | [S1](../profiles/idris2.md#source-s1) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | standard_library | SortedMap provides ordered lookup/merge with caller duplicate handling. | [S18](../profiles/idris2.md#source-s18) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | SortedSet wraps SortedMap k (); uniqueness follows the Ord k ordering supplied at construction (empty/fromList), not a separate equality relation. | [D8](#source-d8) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | standard_library | contrib Data.Seq.Unsized is a finger-tree two-ended sequence with documented O(1) cons/snoc/viewl/viewr and O(log(min(i,n-i))) index. contrib ships with the compiler but is outside base/prelude. | [D9](#source-d9) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | language | Fin n indices exclude out-of-range Vect access statically when trusted typing assumptions hold. Base IOArray is dynamically checked instead: readArray returns Nothing and writeArray returns False outside 0..maxSize-1 (2026-10-12 addition). | [S1](../profiles/idris2.md#source-s1), [S16](../profiles/idris2.md#source-s16), [D1](#source-d1) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | sort (Ord a) and sortBy (a -> a -> Ordering) return a new List; the immutable input is unchanged. Docs state no allocation bound, no comparator-consistency obligation and no behavior for inconsistent comparisons. | [D7](#source-d7) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | unknown | Data.List sort/sortBy docs do not state whether equal elements keep their order. | [D7](#source-d7) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | sort (Ord a) and sortBy (a -> a -> Ordering) return a new List; the immutable input is unchanged. Docs state no allocation bound, no comparator-consistency obligation and no behavior for inconsistent comparisons. | [D7](#source-d7) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | find returns the first element satisfying the predicate as Maybe; findIndex returns Maybe (Fin (length xs)), an index carrying its bound; lookup searches association lists by Eq. | [D7](#source-d7) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | standard_library | partition : (a -> Bool) -> List a -> (List a, List a) builds two new lists (satisfying, rest); in-place partitioning is not offered for List. | [D7](#source-d7) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | standard_library | nub/nubBy remove duplicates globally and keep the first occurrence (nubBy documented O(n^2)); group/groupBy collect adjacent equal runs into List1 groups without removing them. | [D7](#source-d7) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | standard_library | File-buffer APIs handle bytes with caller size and partial-write obligations. | [S19](../profiles/idris2.md#source-s19) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | partial | FFI documents UTF-8 strings versus C encodings; full Unicode operations unqualified. | [S8](../profiles/idris2.md#source-s8) |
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
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | Int, Integer and Double are primitive numeric domains; backend details remain scoped. | [S1](../profiles/idris2.md#source-s1) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | language | Int, Integer and Double are primitive numeric domains; backend details remain scoped. | [S1](../profiles/idris2.md#source-s1) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | Int, Integer and Double are primitive numeric domains; backend details remain scoped. | [S1](../profiles/idris2.md#source-s1) |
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
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Higher-order lexical functions interact with erased/linear/unrestricted quantities. | [S1](../profiles/idris2.md#source-s1), [S2](../profiles/idris2.md#source-s2) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Higher-order lexical functions interact with erased/linear/unrestricted quantities. | [S1](../profiles/idris2.md#source-s1), [S2](../profiles/idris2.md#source-s2) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Higher-order lexical functions interact with erased/linear/unrestricted quantities. | [S1](../profiles/idris2.md#source-s1), [S2](../profiles/idris2.md#source-s2) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | Lambdas are ordinary values that can be returned and stored; environment retention is left to the backend memory system (Scheme/JavaScript managed runtimes, experimental RefC reference counting) rather than a separate closure-lifetime contract. | [S1](../profiles/idris2.md#source-s1), [S5](../profiles/idris2.md#source-s5), [S10](../profiles/idris2.md#source-s10) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Higher-order lexical functions interact with erased/linear/unrestricted quantities. | [S1](../profiles/idris2.md#source-s1), [S2](../profiles/idris2.md#source-s2) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | language | Functions are curried; operator sections such as (*2) and calls such as map (*2) bind some arguments to produce a function. | [S1](../profiles/idris2.md#source-s1), [S4](../profiles/idris2.md#source-s4) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | language | Multiplicity one restricts consumption; erased zero and unrestricted uses differ. | [S2](../profiles/idris2.md#source-s2) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | partial | Lazy/Delay/Force suspend values within otherwise eager evaluation; cleanup behavior is separate. | [S1](../profiles/idris2.md#source-s1) |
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
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | language | Implicit arguments may be supplied explicitly by name. | [S1](../profiles/idris2.md#source-s1) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | Records and module exports can hide constructors/definitions; PUBLIC EXPORT reveals more. | [S1](../profiles/idris2.md#source-s1), [S6](../profiles/idris2.md#source-s6) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | Records and module exports can hide constructors/definitions; PUBLIC EXPORT reveals more. | [S1](../profiles/idris2.md#source-s1), [S6](../profiles/idris2.md#source-s6) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | language | Records and module exports can hide constructors/definitions; PUBLIC EXPORT reveals more. | [S1](../profiles/idris2.md#source-s1), [S6](../profiles/idris2.md#source-s6) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | language | Records and module exports can hide constructors/definitions; PUBLIC EXPORT reveals more. | [S1](../profiles/idris2.md#source-s1), [S6](../profiles/idris2.md#source-s6) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Interfaces supply constrained operations/defaults and selected implementations. | [S4](../profiles/idris2.md#source-s4) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Interfaces supply constrained operations/defaults and selected implementations. | [S4](../profiles/idris2.md#source-s4) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | language | Interfaces supply constrained operations/defaults and selected implementations. | [S4](../profiles/idris2.md#source-s4) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | language | The tutorial implements Show for Prelude types (Show Nat, Show (Vect n a)) outside their defining module; only one unnamed implementation per type is allowed, and orphan/module placement rules are not stated there. | [S4](../profiles/idris2.md#source-s4) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | language | Interfaces supply constrained operations/defaults and selected implementations. | [S4](../profiles/idris2.md#source-s4) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | language | "Only one implementation of an interface can be given for a type - implementations may not overlap"; alternative named implementations ([myord] Ord Nat) are chosen explicitly with @{myord}. Determining parameters restrict resolution. | [S4](../profiles/idris2.md#source-s4) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | partial | DecEq's decEq returns Dec (x1 = x2), so an implementation must produce a proof or refutation of equality. Eq/Ord methods return Bool/Ordering and carry no law obligations; laws for other interfaces are only expressible by adding proof methods. | [D10](#source-d10), [S4](../profiles/idris2.md#source-s4) |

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
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Dependent types and inferred implicit arguments parameterize values/types. | [S1](../profiles/idris2.md#source-s1) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Dependent types and inferred implicit arguments parameterize values/types. | [S1](../profiles/idris2.md#source-s1) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | Dependent types and inferred implicit arguments parameterize values/types. | [S1](../profiles/idris2.md#source-s1) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | absent | "Idris requires type declarations for all functions", including where-clause functions; inference covers implicit arguments and expressions, not generalised types across definitions. | [S1](../profiles/idris2.md#source-s1) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Interfaces supply constrained operations/defaults and selected implementations. | [S4](../profiles/idris2.md#source-s4) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | language | Dependent types and inferred implicit arguments parameterize values/types. | [S1](../profiles/idris2.md#source-s1) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | standard_library | Maybe/Either and typed IO error alternatives require explicit handling. | [S1](../profiles/idris2.md#source-s1), [S19](../profiles/idris2.md#source-s19) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | language | Value-indexed families and equality rewriting express term-level relationships. | [S1](../profiles/idris2.md#source-s1), [S3](../profiles/idris2.md#source-s3) |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | language | Value-indexed families and equality rewriting express term-level relationships. | [S1](../profiles/idris2.md#source-s1), [S3](../profiles/idris2.md#source-s3) |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | language | Value-indexed families and equality rewriting express term-level relationships. | [S1](../profiles/idris2.md#source-s1), [S3](../profiles/idris2.md#source-s3) |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | language | Multiplicity one restricts consumption; erased zero and unrestricted uses differ. | [S2](../profiles/idris2.md#source-s2) |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | language | Value-indexed families and equality rewriting express term-level relationships. | [S1](../profiles/idris2.md#source-s1), [S3](../profiles/idris2.md#source-s3) |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | partial | Totality supports proofs under explicit assumptions; documented universe/implementation warnings limit trust. | [S3](../profiles/idris2.md#source-s3), [S16](../profiles/idris2.md#source-s16) |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | Private/export/public export, namespaces and public imports have distinct visibility. | [S6](../profiles/idris2.md#source-s6) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Private/export/public export, namespaces and public imports have distinct visibility. | [S6](../profiles/idris2.md#source-s6) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | Private/export/public export, namespaces and public imports have distinct visibility. | [S6](../profiles/idris2.md#source-s6) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | partial | Linear resource protocols constrain consumption; OS cleanup/foreign correctness is not automatic. | [S2](../profiles/idris2.md#source-s2), [S9](../profiles/idris2.md#source-s9) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | partial | Linear resource protocols constrain consumption; OS cleanup/foreign correctness is not automatic. | [S2](../profiles/idris2.md#source-s2), [S9](../profiles/idris2.md#source-s9) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | partial | Linear resource protocols constrain consumption; OS cleanup/foreign correctness is not automatic. | [S2](../profiles/idris2.md#source-s2), [S9](../profiles/idris2.md#source-s9) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | partial | Scheme/JS managed runtimes and experimental RefC use different memory systems. | [S5](../profiles/idris2.md#source-s5), [S10](../profiles/idris2.md#source-s10) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | partial | Scheme/JS managed runtimes and experimental RefC use different memory systems. | [S5](../profiles/idris2.md#source-s5), [S10](../profiles/idris2.md#source-s10) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | language | Foreign declarations trust types/effects and string ownership; callback double-free requires wrapper repair. | [S8](../profiles/idris2.md#source-s8), [S9](../profiles/idris2.md#source-s9) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | language | Foreign declarations trust types/effects and string ownership; callback double-free requires wrapper repair. | [S8](../profiles/idris2.md#source-s8), [S9](../profiles/idris2.md#source-s9) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | language | Foreign declarations trust types/effects and string ownership; callback double-free requires wrapper repair. | [S8](../profiles/idris2.md#source-s8), [S9](../profiles/idris2.md#source-s9) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | partial | IORef modify is not atomic; consistency requires coordinated lock usage. | [S14](../profiles/idris2.md#source-s14) |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | standard_library | Maybe/Either and typed IO error alternatives require explicit handling. | [S1](../profiles/idris2.md#source-s1), [S19](../profiles/idris2.md#source-s19) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | standard_library | Maybe/Either and typed IO error alternatives require explicit handling. | [S1](../profiles/idris2.md#source-s1), [S19](../profiles/idris2.md#source-s19) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | standard_library | Control.App throw/catch transfer failure to a handler for any error type in the App error list; handle discharges one error type. Core IO is separate. | [S12](../profiles/idris2.md#source-s12), [D3](#source-d3) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | standard_library | App es tracks the throwable error types; throw/catch require HasErr err es, and run accepts only App Init, whose only error type AppHasIO is empty, so top-level programs cannot throw. Library discipline over IO, not a built-in exception system. | [S12](../profiles/idris2.md#source-s12), [D3](#source-d3) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | standard_library | Control.App typed error lists/state constrain application effects, not all foreign behavior. | [S12](../profiles/idris2.md#source-s12) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | partial | idris_crash : String -> a (no totality label) and partial functions failing at runtime on uncovered cases are distinct from Maybe/Either/App errors, but no documented abort/unwind contract was found. | [D5](#source-d5), [S1](../profiles/idris2.md#source-s1) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | language | Requirements and results are stated as dependent types and proof arguments (Fin n indices, length-indexed append, equality proofs) and checked at elaboration. No separate pre/post clause syntax or runtime contract mode. | [S1](../profiles/idris2.md#source-s1), [S3](../profiles/idris2.md#source-s3) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | language | Indexed datatypes carry invariants in their types (Vect n a fixes length) and constructors can require proof arguments; checking is static, under the totality/universe caveats of the formal-verification claim. | [S1](../profiles/idris2.md#source-s1), [S3](../profiles/idris2.md#source-s3) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | standard_library | Control.App typed error lists/state constrain application effects, not all foreign behavior. | [S12](../profiles/idris2.md#source-s12) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | standard_library | App code is written generically in the error list with interface constraints (helloCount : Has [Console, State Counter Int] es => App es ()), so callers choose the concrete effect/error list. | [D3](#source-d3) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | partial | App interfaces (Console, FileIO, PrimIO) restrict available operations through constraints on the error list, not possession of a value; PrimIO's primIO can invoke any IO action, so ambient IO authority remains. | [D4](#source-d4) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | language | Expressions are side-effect free and IO values describe actions for the runtime. Escape hatches remain: unsafePerformIO : IO a -> a, believe_me ("Subvert the type checker"), assert_total, and trusted FFI declarations. | [S1](../profiles/idris2.md#source-s1), [D6](#source-d6), [D5](#source-d5), [S8](../profiles/idris2.md#source-s8) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | partial | Totality supports proofs under explicit assumptions; documented universe/implementation warnings limit trust. | [S3](../profiles/idris2.md#source-s3), [S16](../profiles/idris2.md#source-s16) |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | partial | Linear concurrency offers fork/receiver/join patterns; cancellation and deadlines remain unqualified. | [S15](../profiles/idris2.md#source-s15) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | Concurrency APIs include mutexes/conditions/channels; some operations are Chez-only. | [S13](../profiles/idris2.md#source-s13) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | standard_library | Concurrency APIs include mutexes/conditions/channels; some operations are Chez-only. | [S13](../profiles/idris2.md#source-s13) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | Concurrency APIs include mutexes/conditions/channels; some operations are Chez-only. | [S13](../profiles/idris2.md#source-s13) |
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
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | language | Type-level computation and Elab quotation/checking/declarations occur during elaboration. | [S1](../profiles/idris2.md#source-s1), [S17](../profiles/idris2.md#source-s17) |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | language | Type-level computation and Elab quotation/checking/declarations occur during elaboration. | [S1](../profiles/idris2.md#source-s1), [S17](../profiles/idris2.md#source-s17) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | standard_library | Base Deriving modules generate Show, Functor, Foldable and Traversable implementations by elaborator reflection (treeShow = %runElab derive). The base module index lists no deriver for Eq, Ord or DecEq. | [D11](#source-d11), [D12](#source-d12) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | partial | Elaborator file access exists; checked terms do not imply sandboxed compile-time authority. | [S17](../profiles/idris2.md#source-s17) |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | partial | Elab reflects compile-time goals/types; no universal runtime object reflection claim. | [S17](../profiles/idris2.md#source-s17) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | language | Holes retain expected type and local binding context. | [S1](../profiles/idris2.md#source-s1), [S2](../profiles/idris2.md#source-s2) |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | HasIO file operations expose typed errors and partial byte counts. | [S19](../profiles/idris2.md#source-s19) |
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
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | ipkg/Pack installation resolves versions with local-first lookup and executable hooks. | [S7](../profiles/idris2.md#source-s7), [S16](../profiles/idris2.md#source-s16) |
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
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | partial | IDE/Elab queries expose types/goals; full protocol/version stability unqualified. | [S16](../profiles/idris2.md#source-s16), [S17](../profiles/idris2.md#source-s17) |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | partial | IDE/Elab queries expose types/goals; full protocol/version stability unqualified. | [S16](../profiles/idris2.md#source-s16), [S17](../profiles/idris2.md#source-s17) |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | tooling | Interactive environment evaluates expressions and displays hole types/local contexts. | [S1](../profiles/idris2.md#source-s1), [S2](../profiles/idris2.md#source-s2) |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | partial | Scheme/JS and experimental RefC routes differ; RefC shared-library deployment is scoped. | [S5](../profiles/idris2.md#source-s5), [S10](../profiles/idris2.md#source-s10) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | partial | Scheme/JS and experimental RefC routes differ; RefC shared-library deployment is scoped. | [S5](../profiles/idris2.md#source-s5), [S10](../profiles/idris2.md#source-s10) |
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

[Idris 2 base IOArray implementation](https://www.idris-lang.org/Idris2/base/source/Data.IOArray.html)

Inspected: Fixed maxSize allocation, checked access and explicit newArrayCopy allocation/copy semantics.

Limits: Generated base source reviewed without execution; backend primitive layout is not independently qualified.

## Source D2

[Views and the with rule](https://idris2.readthedocs.io/en/latest/tutorial/views.html)

Inspected: with rule as an added matched argument, Parity view and covering function refining earlier patterns.

Limits: Rolling tutorial page read 2026-10-12 without compiler execution; examples are not a full language reference.

## Source D3

[Introducing App](https://idris2.readthedocs.io/en/latest/app/introapp.html)

Inspected: App type with error list, Has constraints, Init/AppHasIO and run's no-top-level-throw statement.

Limits: Rolling tutorial page read 2026-10-12 without compiler execution; examples are not a full language reference.

## Source D4

[Defining Interfaces (App)](https://idris2.readthedocs.io/en/latest/app/interfaces.html)

Inspected: Console/FileIO/PrimIO interfaces over error lists; primIO invokes arbitrary IO.

Limits: Rolling tutorial page read 2026-10-12 without compiler execution; examples are not a full language reference.

## Source D5

[Builtin (prelude) API](https://www.idris-lang.org/Idris2/prelude/docs/Builtin.html)

Inspected: idris_crash, assert_total, assert_smaller, believe_me, assert_linear signatures and totality labels.

Limits: Generated 0.8.0-b6cbc25d5 documentation read 2026-10-12 without compiler execution; rolling docs may move ahead of the release.

## Source D6

[PrimIO (prelude) API](https://www.idris-lang.org/Idris2/prelude/docs/PrimIO.html)

Inspected: IO representation, unsafePerformIO, fromPrim/toPrim.

Limits: Generated 0.8.0-b6cbc25d5 documentation read 2026-10-12 without compiler execution; rolling docs may move ahead of the release.

## Source D7

[Data.List (base) API](https://www.idris-lang.org/Idris2/base/docs/Data.List.html)

Inspected: sort/sortBy, merge/mergeBy, find/findIndex, lookup, partition, nub/nubBy, group/groupBy, splitAt/take/drop doc comments.

Limits: Generated 0.8.0-b6cbc25d5 documentation read 2026-10-12 without compiler execution; rolling docs may move ahead of the release. Docs give no sort algorithm, stability or complexity statement.

## Source D8

[Data.SortedSet (base) API](https://www.idris-lang.org/Idris2/base/docs/Data.SortedSet.html)

Inspected: SortedSet as SetWrapper over SortedMap k (); Ord k on empty/fromList; insert/delete/contains.

Limits: Generated 0.8.0-b6cbc25d5 documentation read 2026-10-12 without compiler execution; rolling docs may move ahead of the release.

## Source D9

[Data.Seq.Unsized (contrib) API](https://www.idris-lang.org/Idris2/contrib/docs/Data.Seq.Unsized.html)

Inspected: Finger-tree two-ended sequence with documented O(1) cons/snoc/viewl/viewr and logarithmic index/split.

Limits: Generated 0.8.0-b6cbc25d5 documentation read 2026-10-12 without compiler execution; rolling docs may move ahead of the release. contrib is shipped with the compiler but is not base/prelude.

## Source D10

[Decidable.Equality.Core (base) API](https://www.idris-lang.org/Idris2/base/docs/Decidable.Equality.Core.html)

Inspected: DecEq interface: decEq returns Dec (x1 = x2).

Limits: Generated 0.8.0-b6cbc25d5 documentation read 2026-10-12 without compiler execution; rolling docs may move ahead of the release.

## Source D11

[Deriving.Show (base) API](https://www.idris-lang.org/Idris2/base/docs/Deriving.Show.html)

Inspected: Reflection-based Show derivation via %runElab derive.

Limits: Generated 0.8.0-b6cbc25d5 documentation read 2026-10-12 without compiler execution; rolling docs may move ahead of the release.

## Source D12

[Idris 2 base package index](https://www.idris-lang.org/Idris2/base/)

Inspected: Module list: Deriving.Common/Foldable/Functor/Show/Traversable, Decidable.Equality, Data.SortedMap/SortedSet, Data.IOArray; no hash-map module listed.

Limits: Generated 0.8.0-b6cbc25d5 documentation read 2026-10-12 without compiler execution; rolling docs may move ahead of the release. A module list does not exclude third-party packages.

## Source D13

[Idris 2 GitHub releases](https://github.com/idris-lang/Idris2/releases)

Inspected: Latest release v0.8.0 (31 Oct 2025); previous v0.7.0 (22 Dec 2023).

Limits: Release page read 2026-10-12; release notes body not audited.
