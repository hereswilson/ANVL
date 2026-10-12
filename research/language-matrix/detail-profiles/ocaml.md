# OCaml detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/ocaml.md) · [Detail owner](../details/ocaml.json)

Reviewed: 2026-10-12 UTC. Scope: OCaml 5.5.1 is current (2026-09-05); 5.5 manual and standard library inspected 2026-10-12 for detail claims, earlier 5.4 sources retained; opam and Dune remain separately scoped tools.

Scoped subfeature review. S references reuse the source-owned broad record; D references add narrow primary documentation. Unlisted subfeatures remain unknown, not absent. Library membership, representation and dialect boundaries are not inferred from a broad feature-family rating. 2026-10-12 check: rechecked 16 existing priority-family claims (no contradictions; refreshed F24.effect_types and F07.continuations with 5.5 sources), split F28.derivation (third_party, ppx_deriving) from F28.procedural_macros and F04.hash_map (Hashtbl, D9) from the Map/Set claim, added F10.object_identity, filled 19 priority-family questions from D4-D22; no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | partial | Ordinary bindings do not reassign; refs and mutable record fields change stored contents. | [S1](../profiles/ocaml.md#source-s1) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | LET binds values; LET REC supports restricted recursive definitions and lexical shadowing. | [S1](../profiles/ocaml.md#source-s1) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | LET binds values; LET REC supports restricted recursive definitions and lexical shadowing. | [S1](../profiles/ocaml.md#source-s1) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | LET binds values; LET REC supports restricted recursive definitions and lexical shadowing. | [S1](../profiles/ocaml.md#source-s1) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | IF, short-circuit boolean operators and function definitions are specified. | [S1](../profiles/ocaml.md#source-s1) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | IF, short-circuit boolean operators and function definitions are specified. | [S1](../profiles/ocaml.md#source-s1) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | IF, short-circuit boolean operators and function definitions are specified. | [S1](../profiles/ocaml.md#source-s1) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | LET binds values; LET REC supports restricted recursive definitions and lexical shadowing. | [S1](../profiles/ocaml.md#source-s1) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | partial | Function expression/argument evaluation order is unspecified. | [S1](../profiles/ocaml.md#source-s1) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | WHILE and inclusive TO/DOWNTO FOR loops are expressions returning unit. | [S1](../profiles/ocaml.md#source-s1) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | WHILE and inclusive TO/DOWNTO FOR loops are expressions returning unit. | [S1](../profiles/ocaml.md#source-s1) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | standard_library | List.iter invokes a unit-returning callback in element order; this is library traversal rather than separate collection-FOR syntax. | [D2](#source-d2) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.break](../detail-features/f02.md#f02break) Loop break | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | WHILE and inclusive TO/DOWNTO FOR loops are expressions returning unit. | [S1](../profiles/ocaml.md#source-s1) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Expressions include records, constructors, ordered matches, guards and compatible alternative patterns. | [S1](../profiles/ocaml.md#source-s1) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | Expressions include records, constructors, ordered matches, guards and compatible alternative patterns. | [S1](../profiles/ocaml.md#source-s1) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | Expressions include records, constructors, ordered matches, guards and compatible alternative patterns. | [S1](../profiles/ocaml.md#source-s1) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | Expressions include records, constructors, ordered matches, guards and compatible alternative patterns. | [S1](../profiles/ocaml.md#source-s1) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Expressions include records, constructors, ordered matches, guards and compatible alternative patterns. | [S1](../profiles/ocaml.md#source-s1) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | Expressions include records, constructors, ordered matches, guards and compatible alternative patterns. | [S1](../profiles/ocaml.md#source-s1) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | partial | GADT/refutation checking diagnoses many missing cases but has documented inference limits. | [S14](../profiles/ocaml.md#source-s14) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | Expressions include records, constructors, ordered matches, guards and compatible alternative patterns. | [S1](../profiles/ocaml.md#source-s1) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | Expressions include records, constructors, ordered matches, guards and compatible alternative patterns. | [S1](../profiles/ocaml.md#source-s1) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | language | Expressions include records, constructors, ordered matches, guards and compatible alternative patterns. | [S1](../profiles/ocaml.md#source-s1) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | absent | The 5.5 core pattern grammar has no form that applies a function during matching (when guards and lazy patterns are separate). Extension chapters (effects, first-class modules, labelled tuples) were not reviewed for such a form; ppx rewriters are separate tools. | [D19](#source-d19) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | standard_library | Arrays have fixed extent; matrix construction uses nested arrays. | [D1](#source-d1) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | Dynarray supplies resizable indexed storage with its own traversal restrictions. | [D3](#source-d3) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | partial | Array.sub copies; it is not an aliasing slice view. | [D1](#source-d1) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | standard_library | Arrays have fixed extent; matrix construction uses nested arrays. | [D1](#source-d1) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | language | Immutable Nil/Cons lists preserve prior tails; list elements can themselves be mutable. | [D2](#source-d2) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | language | Immutable Nil/Cons lists preserve prior tails; list elements can themselves be mutable. | [D2](#source-d2) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | Hashtbl's generic interface uses polymorphic equality (=) and Hashtbl.hash, which is consistent with = and compare and terminates on cycles; Hashtbl.Make takes custom equal/hash. Randomized seeding is opt-in (~random or OCAMLRUNPARAM R); iteration order is unspecified, and modifying a table during iteration is unspecified. | [S12](../profiles/ocaml.md#source-s12), [D9](#source-d9) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | standard_library | Map.Make and Set.Make build purely applicative balanced binary trees over a caller-supplied total ordering; set membership and uniqueness follow that compare (Stdlib.compare is a common choice), and Map iteration/bindings are in increasing key order. Detailed operation costs remain unmeasured. 2026-10-12: hash_map split out. | [S12](../profiles/ocaml.md#source-s12), [D12](#source-d12), [D13](#source-d13) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | Map.Make and Set.Make build purely applicative balanced binary trees over a caller-supplied total ordering; set membership and uniqueness follow that compare (Stdlib.compare is a common choice), and Map iteration/bindings are in increasing key order. Detailed operation costs remain unmeasured. 2026-10-12: hash_map split out. | [S12](../profiles/ocaml.md#source-s12), [D12](#source-d12), [D13](#source-d13) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | unknown | Stdlib Queue is a mutable FIFO (add at the end, take/peek at the front) with no documented front insertion; no double-ended standard collection was found in the inspected pages. | [D14](#source-d14) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | standard_library | Checked get/set raise Invalid_argument; Array.make repeats the same value and may alias mutable elements. | [D1](#source-d1) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | standard_library | Array.to_seq observes later mutations; operations spanning multiple elements are not atomic. | [D1](#source-d1) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | Checked get/set raise Invalid_argument; Array.make repeats the same value and may alias mutable elements. | [D1](#source-d1) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | Array.sort sorts in place with heap sort in constant heap space and at most logarithmic stack space; it is not documented as stable (stable_sort is 'Same as Array.sort, but ... stable'). Behaviour when the comparator raises or is not an order is not documented. | [D11](#source-d11) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | List.sort/stable_sort return a new sorted list and leave the immutable input unchanged (current implementation: merge sort with logarithmic stack). Arrays have no copying sort; copy then sort in place. | [D10](#source-d10), [D11](#source-d11) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | List.stable_sort and Array.stable_sort keep equal elements in their original order; Array.stable_sort uses a temporary array of length n/2; Array.stable_sort_sub (5.5) sorts a subrange. | [D10](#source-d10), [D11](#source-d11) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | standard_library | Array.sort sorts in place with heap sort in constant heap space and at most logarithmic stack space; it is not documented as stable (stable_sort is 'Same as Array.sort, but ... stable'). Behaviour when the comparator raises or is not an order is not documented. | [D11](#source-d11) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | Sorts take an int-returning comparison; Array.sort states antisymmetry/transitivity requirements, and Stdlib compare is a total order that treats nan as equal to itself and below every other float. Behaviour for invalid comparators is not documented. | [D10](#source-d10), [D11](#source-d11), [D8](#source-d8) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | List.find (Not_found), find_opt, find_index and find_map return the first match; Array.find_opt/find_index likewise; mem uses structural equality and memq physical equality. | [D10](#source-d10), [D11](#source-d11) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | standard_library | Map/Set find_first and find_first_opt take a monotonically increasing predicate and return the lowest matching key (find_last for decreasing predicates) without requiring the key to be present; split separates keys below and above a key. | [D12](#source-d12) |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | standard_library | List.partition returns two new lists and preserves input order; no Array partition is documented. | [D10](#source-d10), [D11](#source-d11) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | standard_library | List.sort_uniq sorts and keeps only the first of equal elements (guaranteed since 5.4; earlier releases kept an unspecified one). Adjacent-run compaction without sorting was not found in the inspected List/Array pages. | [D10](#source-d10) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | standard_library | String is immutable bytes and Bytes mutable; indexing/substrings use byte offsets. | [S13](../profiles/ocaml.md#source-s13) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | partial | UTF-8 is recommended and decoding APIs exist; arbitrary strings need not be valid UTF-8. | [S13](../profiles/ocaml.md#source-s13) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | standard_library | String is immutable bytes and Bytes mutable; indexing/substrings use byte offsets. | [S13](../profiles/ocaml.md#source-s13) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | standard_library | Machine int is modular; Int32/Int64 and binary64/Complex have separate APIs. | [S12](../profiles/ocaml.md#source-s12) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | standard_library | Machine int is modular; Int32/Int64 and binary64/Complex have separate APIs. | [S12](../profiles/ocaml.md#source-s12) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | standard_library | Machine int is modular; Int32/Int64 and binary64/Complex have separate APIs. | [S12](../profiles/ocaml.md#source-s12) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | standard_library | Machine int is modular; Int32/Int64 and binary64/Complex have separate APIs. | [S12](../profiles/ocaml.md#source-s12) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Curried lexical functions are first-class; captured refs permit shared mutation. | [S1](../profiles/ocaml.md#source-s1) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Curried lexical functions are first-class; captured refs permit shared mutation. | [S1](../profiles/ocaml.md#source-s1) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Curried lexical functions are first-class; captured refs permit shared mutation. | [S1](../profiles/ocaml.md#source-s1) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | Closures may capture refs and mutable record fields and update them; under parallel domains, unsynchronized mutation is a data race and needs atomics or [@atomic] fields (5.4). | [S1](../profiles/ocaml.md#source-s1), [S4](../profiles/ocaml.md#source-s4), [D18](#source-d18) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | Curried lexical functions are first-class; captured refs permit shared mutation. | [S1](../profiles/ocaml.md#source-s1) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Curried lexical functions are first-class; captured refs permit shared mutation. | [S1](../profiles/ocaml.md#source-s1) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | language | Curried lexical functions are first-class; captured refs permit shared mutation. | [S1](../profiles/ocaml.md#source-s1) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | language | Effect handlers capture one-shot continuations (5.0; deep-handler match syntax since 5.3); resuming a continuation twice raises Continuation_already_resumed. | [S5](../profiles/ocaml.md#source-s5), [D6](#source-d6) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | partial | Lazy expressions and Seq defer work; replay/resource behavior depends on producer. | [S1](../profiles/ocaml.md#source-s1), [S12](../profiles/ocaml.md#source-s12) |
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
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | language | Labeled/optional parameters support defaults; call evaluation order remains unspecified. | [S1](../profiles/ocaml.md#source-s1) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | language | Labeled/optional parameters support defaults; call evaluation order remains unspecified. | [S1](../profiles/ocaml.md#source-s1) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | language | Objects/classes use inherited methods and explicit overrides with self-type restrictions. | [S3](../profiles/ocaml.md#source-s3) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | Objects/classes use inherited methods and explicit overrides with self-type restrictions. | [S3](../profiles/ocaml.md#source-s3) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | Module signatures can hide type representations. | [S2](../profiles/ocaml.md#source-s2) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | language | Module signatures can hide type representations. | [S2](../profiles/ocaml.md#source-s2) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | language | (==) is physical equality and (=) structural equality (aliases of Repr.phys_equal and Repr.equal); for mutable values physical equality means a modification of one is visible through the other, while for immutable values it is implementation-dependent but implies compare = 0. | [D7](#source-d7), [D8](#source-d8) |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Objects/classes use inherited methods and explicit overrides with self-type restrictions. | [S3](../profiles/ocaml.md#source-s3) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Signatures and parameterized module functors constrain implementations. | [S2](../profiles/ocaml.md#source-s2) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | language | A structure need not declare the signature it satisfies: it matches when it provides the required components, so existing modules can be restricted by a later signature or passed to a functor written independently (the Set functor accepts any module with an element type and compare). | [D20](#source-d20) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | language | A structure need not declare the signature it satisfies: it matches when it provides the required components, so existing modules can be restricted by a later signature or passed to a functor written independently (the Set functor accepts any module with an element type and compare). | [D20](#source-d20) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | constructible | No implicit instance resolution in the 5.5 language; dictionary-style evidence is passed explicitly as functor arguments or, since 5.5, module-dependent functions (modular explicits) that accept only statically known modules. The 5.5 changelog does not mention modular implicits. | [S2](../profiles/ocaml.md#source-s2), [D5](#source-d5) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | Object method calls select behavior dynamically. | [S3](../profiles/ocaml.md#source-s3) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | language | Objects/classes use inherited methods and explicit overrides with self-type restrictions. | [S3](../profiles/ocaml.md#source-s3) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | language | Objects/classes use inherited methods and explicit overrides with self-type restrictions. | [S3](../profiles/ocaml.md#source-s3) |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | language | Objects/classes use inherited methods and explicit overrides with self-type restrictions. | [S3](../profiles/ocaml.md#source-s3) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Polymorphic inference/generalization has value-restriction and annotation boundaries. | [S1](../profiles/ocaml.md#source-s1), [S14](../profiles/ocaml.md#source-s14) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Polymorphic inference/generalization has value-restriction and annotation boundaries. | [S1](../profiles/ocaml.md#source-s1), [S14](../profiles/ocaml.md#source-s14) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | language | Polymorphic inference/generalization has value-restriction and annotation boundaries. | [S1](../profiles/ocaml.md#source-s1), [S14](../profiles/ocaml.md#source-s14) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | language | Polymorphic inference/generalization has value-restriction and annotation boundaries. | [S1](../profiles/ocaml.md#source-s1), [S14](../profiles/ocaml.md#source-s14) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Signatures and parameterized module functors constrain implementations. | [S2](../profiles/ocaml.md#source-s2) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | language | Type parameters take +/- variance annotations, inferred for abbreviations/variants/records and required for abstract types (invariant if omitted); mutable fields are non-variant. Variance matters for object, polymorphic-variant and private-type subtyping. | [D18](#source-d18) |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | language | Object types use structural compatibility with documented coercion/self-type limits. | [S3](../profiles/ocaml.md#source-s3) |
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
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | language | Indexed/existential constructors refine local equalities; annotations can be needed. | [S14](../profiles/ocaml.md#source-s14) |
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
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | Structures/signatures and compilation units support separate abstraction. | [S2](../profiles/ocaml.md#source-s2) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Structures/signatures and compilation units support separate abstraction. | [S2](../profiles/ocaml.md#source-s2) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | language | Structures/signatures and compilation units support separate abstraction. | [S2](../profiles/ocaml.md#source-s2) |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | language | Signatures and parameterized module functors constrain implementations. | [S2](../profiles/ocaml.md#source-s2) |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | language | Signatures and parameterized module functors constrain implementations. | [S2](../profiles/ocaml.md#source-s2) |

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
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | partial | Handler discontinuation and C callback-result wrappers enable cleanup; caller must apply them. | [S5](../profiles/ocaml.md#source-s5), [S6](../profiles/ocaml.md#source-s6) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | tooling | Managed heap requires foreign roots and write-barrier discipline. | [S6](../profiles/ocaml.md#source-s6) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | language | External declarations/C stubs cross trusted ABI and domain-lock boundaries. | [S6](../profiles/ocaml.md#source-s6) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | language | External declarations/C stubs cross trusted ABI and domain-lock boundaries. | [S6](../profiles/ocaml.md#source-s6) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | language | External declarations/C stubs cross trusted ABI and domain-lock boundaries. | [S6](../profiles/ocaml.md#source-s6) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | standard_library | Domains and atomics support parallel shared memory, not implicit race freedom. | [S4](../profiles/ocaml.md#source-s4) |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | standard_library | Option and Result supply explicit alternatives. | [S12](../profiles/ocaml.md#source-s12) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | standard_library | Option and Result supply explicit alternatives. | [S12](../profiles/ocaml.md#source-s12) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | Exceptions and one-shot effect resumptions have distinct control behavior. | [S1](../profiles/ocaml.md#source-s1), [S5](../profiles/ocaml.md#source-s5) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | absent | Arrow types have no exception component in the 5.5 type grammar, so exceptions a function may raise are not part of its type. | [D17](#source-d17) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | language | Binding operators (let*, and*, since 4.08) desugar to library functions, e.g. Result.bind passes Error through unchanged; Result and Option provide Syntax submodules of binding operators in 5.5. | [D15](#source-d15), [D16](#source-d16), [D5](#source-d5) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | partial | assert e raises Assert_failure with the source location when e is false, and -noassert removes the checks (assert false always raises). The manual offers no declarative pre/postconditions; third-party specification tools were not reviewed. | [D21](#source-d21) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | absent | OCaml 5 effects are not statically tracked in ordinary function types; the 5.5 manual states the compiler does not ensure performed effects are handled (Effect.Unhandled is raised at run time), and arrow types carry no effect annotation. | [S5](../profiles/ocaml.md#source-s5), [D6](#source-d6), [D17](#source-d17) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | not_applicable | Effects are not part of OCaml function types, so there is no static effect set to preserve or abstract. Dynamically, an effect performed inside a callback passed to a higher-order function reaches the nearest enclosing handler; unhandled effects raise Effect.Unhandled. | [D6](#source-d6), [D17](#source-d17) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | language | Exceptions and one-shot effect resumptions have distinct control behavior. | [S1](../profiles/ocaml.md#source-s1), [S5](../profiles/ocaml.md#source-s5) |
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
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | constructible | Manual scheduler example builds fibers with effect handlers. | [S5](../profiles/ocaml.md#source-s5) |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | Domains and atomics support parallel shared memory, not implicit race freedom. | [S4](../profiles/ocaml.md#source-s4) |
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
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | tooling | PPX tools generate syntax from attributes/extension points; not proof-preserving automatically. 2026-10-12: F28.derivation split out because derivers are a third-party package. | [S9](../profiles/ocaml.md#source-s9) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | third_party | Deriving equality, ordering, printing and traversals from type declarations comes from the separate ppx_deriving opam package (show, eq, ord, enum, iter, map, fold, make), run as a PPX; not part of the compiler. Its eq/ord plugins use monomorphized (=) and module compare functions for builtin types. | [S9](../profiles/ocaml.md#source-s9), [D22](#source-d22) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | partial | Obj inspects/mutates representation unsafely; typed GADT witnesses cover selected types. | [S14](../profiles/ocaml.md#source-s14), [S16](../profiles/ocaml.md#source-s16) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | Unix exposes these APIs with platform-dependent availability. | [S15](../profiles/ocaml.md#source-s15) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | standard_library | Unix exposes these APIs with platform-dependent availability. | [S15](../profiles/ocaml.md#source-s15) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | standard_library | Unix exposes these APIs with platform-dependent availability. | [S15](../profiles/ocaml.md#source-s15) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.database](../detail-features/f30.md#f30database) Database access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | standard_library | Unix exposes these APIs with platform-dependent availability. | [S15](../profiles/ocaml.md#source-s15) |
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
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | opam manages packages/switches; Dune manages project/workspace builds. | [S7](../profiles/ocaml.md#source-s7), [S8](../profiles/ocaml.md#source-s8) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | tooling | opam manages packages/switches; Dune manages project/workspace builds. | [S7](../profiles/ocaml.md#source-s7), [S8](../profiles/ocaml.md#source-s8) |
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
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | tooling | Dune supplies tests and cached builds; test promotion needs independent review. | [S8](../profiles/ocaml.md#source-s8), [S10](../profiles/ocaml.md#source-s10), [S11](../profiles/ocaml.md#source-s11) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | tooling | Dune supplies tests and cached builds; test promotion needs independent review. | [S8](../profiles/ocaml.md#source-s8), [S10](../profiles/ocaml.md#source-s10), [S11](../profiles/ocaml.md#source-s11) |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | tooling | Native/bytecode runtime and C interfaces have distinct stub requirements. | [S6](../profiles/ocaml.md#source-s6) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | tooling | Native/bytecode runtime and C interfaces have distinct stub requirements. | [S6](../profiles/ocaml.md#source-s6) |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | tooling | Native/bytecode runtime and C interfaces have distinct stub requirements. | [S6](../profiles/ocaml.md#source-s6) |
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

[OCaml Array](https://ocaml.org/manual/5.4/api/Array.html)

Inspected: Bounds, repetition aliasing, multidimensional construction, copying slices and iteration under mutation.

Limits: Documentary semantics only; no comparator execution, benchmark or production qualification.

## Source D2

[OCaml List](https://ocaml.org/manual/5.4/api/List.html)

Inspected: Nil/cons definition, iteration, optional indexing and tail-recursion caveats.

Limits: Documentary semantics only; no comparator execution, benchmark or production qualification.

## Source D3

[OCaml Dynarray](https://ocaml.org/manual/5.4/api/Dynarray.html)

Inspected: Resizable indexed arrays and mutation/invalidation contract.

Limits: Documentary semantics only; no comparator execution, benchmark or production qualification.

## Source D4

[OCaml releases index](https://ocaml.org/releases)

Inspected: Release list: 5.5.1 (2026-09-05), 5.5.0 (2026-06-19), 5.4.1 (2026-02-17), 5.4.0 (2025-10-09, labelled tuples, immutable arrays), 5.3.0 (2025-01-08, deep effect handler syntax).

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D5

[OCaml 5.5.0 release changelog](https://ocaml.org/changelog/2026-06-19-ocaml-550)

Inspected: Module-dependent functions (modular explicits) with explicitly passed modules applicable only to statically known modules; polymorphic function parameters; standard-library additions such as Array.stable_sort_sub.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D6

[OCaml 5.5 manual: effect handlers](https://ocaml.org/manual/5.5/effects.html)

Inspected: Deep-handler match/try syntax (since 5.3) and Effect.Deep/Shallow, one-shot continuations raising Continuation_already_resumed on reuse, and the statement that the compiler does not statically ensure effects are handled (Effect.Unhandled at run time).

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D7

[OCaml 5.5 Stdlib comparisons](https://ocaml.org/manual/5.5/api/Stdlib.html)

Inspected: (=), compare, (==) as aliases of Repr functions; structural ordering compatible with equality, mutable structures compared by contents, Invalid_argument on functional values, possible nontermination on cycles; nan comparisons return false.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D8

[OCaml 5.5 Repr module](https://ocaml.org/manual/5.5/api/Repr.html)

Inspected: Repr (since 5.4) equal/compare/phys_equal/min/max: structural equality, Invalid_argument on functional values, cycles, compare treating nan as equal to itself and less than any other float, unspecified min/max with nan.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D9

[OCaml 5.5 Hashtbl](https://ocaml.org/manual/5.5/api/Hashtbl.html)

Inspected: Generic interface using polymorphic equality and Hashtbl.hash (consistent with (=) and compare, terminating on cycles, bounded traversal), seeded/randomized mode, functorial Make interface, unspecified iteration order and unspecified behaviour when modified during iteration.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D10

[OCaml 5.5 List](https://ocaml.org/manual/5.5/api/List.html)

Inspected: sort (merge sort, comparator contract), stable_sort, fast_sort, sort_uniq keeping the first equal element (since 5.4), find/find_opt/find_index/find_map, order-preserving partition, nth/nth_opt errors, mem/memq, non-tail-recursive functions.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D11

[OCaml 5.5 Array](https://ocaml.org/manual/5.5/api/Array.html)

Inspected: In-place heap-sort sort with comparator requirements and constant heap space, stable_sort with n/2 temporary array, stable_sort_sub (5.5), fast_sort, find_opt/find_index, structural mem, fresh-copy sub, aliasing make, init, checked get; no binary search or partition documented.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D12

[OCaml 5.5 Map.S](https://ocaml.org/manual/5.5/api/Map.S.html)

Inspected: find_first/find_first_opt with monotonically increasing predicates, find_last, increasing-key iter and bindings, split, min_binding, union/merge.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D13

[OCaml 5.5 Map and Set](https://ocaml.org/manual/5.5/api/Map.html)

Inspected: Map.Make over a totally ordered key type, balanced binary trees, purely applicative operations; the companion Set page (https://ocaml.org/manual/5.5/api/Set.html) states the same total-ordering, balanced-tree and applicative contract for sets.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D14

[OCaml 5.5 Queue](https://ocaml.org/manual/5.5/api/Queue.html)

Inspected: Mutable FIFO queue: add/push at the end, take/pop/peek at the front; unspecified behaviour when modified during to_seq iteration.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D15

[OCaml 5.5 manual: binding operators](https://ocaml.org/manual/5.5/bindingops.html)

Inspected: let<op>/and<op> binding operators (since 4.08), desugaring, option-monad short-circuit example.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D16

[OCaml 5.5 Result](https://ocaml.org/manual/5.5/api/Result.html)

Inspected: Ok/Error type, bind passing errors through unchanged, Syntax submodule of binding operators, get_ok/error_to_failure exceptions.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D17

[OCaml 5.5 manual: type expressions](https://ocaml.org/manual/5.5/types.html)

Inspected: Type-expression grammar: labelled/optional arrows with no exception or effect annotation, tuples, constructed, polymorphic-variant, object and polytype forms.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D18

[OCaml 5.5 manual: type and exception definitions](https://ocaml.org/manual/5.5/typedecl.html)

Inspected: Variance (+/-) and injectivity (!) annotations, inference versus required annotations for abstract types, mutable fields non-variant and [@atomic] mutable fields since 5.4.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D19

[OCaml 5.5 manual: patterns](https://ocaml.org/manual/5.5/patterns.html)

Inspected: Core pattern grammar (alias, or, constructor, variant, tuple, record, array, list, range, lazy, exception, local open); or-pattern sides bind the same identifiers at the same types; no pattern form applying a function.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D20

[OCaml 5.5 manual: the module system](https://ocaml.org/manual/5.5/moduleexamples.html)

Inspected: Structures restricted by signatures without declaring them in advance, functors accepting any module that provides the required components, hiding components and type equalities.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D21

[OCaml 5.5 manual: expressions](https://ocaml.org/manual/5.5/expr.html)

Inspected: assert raising Assert_failure and -noassert (except assert false), shallow record copy-with-update, unspecified evaluation order, try/with re-raising when no handler matches, Match_failure.

Limits: Documentary semantics only (fetched 2026-10-12); no compiler execution, benchmark or production qualification.

## Source D22

[ppx_deriving package page](https://ocaml.org/p/ppx_deriving/latest)

Inspected: Separate opam package (6.2.0, 2026-09-14) for type-driven code generation with show/eq/ord/enum/iter/map/fold/make plugins; eq uses monomorphized (=) for builtins and ord the module compare; abstract types need equal_/compare_ functions.

Limits: Third-party package description fetched 2026-10-12; plugin semantics for floats/functions not stated; no execution.
