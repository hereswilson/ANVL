# Hazel detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/hazel.md) · [Detail owner](../details/hazel.json)

Reviewed: 2026-10-12 UTC. Scope: 2024/2025 calculi and rolling reference; implementation-only claims pinned to 9b3f18323a4cdd4b07d9d63f77c0df166d2b215b. 2026-10-12: OOPSLA 2026 Hazel Lab paper, dev basic reference/modules doc and pinned TermBase/Transition/Builtins* sources added.

Subfeatures cite specific contracts; missing entries remain unknown and broad support is never copied into them. S sources reuse the broad dossier, D sources add narrow references. Research prototypes, conditional proofs and backend-specific behavior are not general production guarantees. 2026-10-12 check: rechecked the 30 existing claims against re-read S3, S5-S7, S9-S11 and S14 (S4, S12, S13 not re-read); corrected 12 keys (F02.while/for_counted/for_each unknown->absent, F03.records partial->language, F04.fixed_array/dynamic_array unknown->absent, F15.generic_types language->partial, F20.resource_scope/F22.ffi/F25.structured_tasks unknown->absent, F23.exceptions partial->absent, F32.structured_diagnostics tooling->partial); added 120 questions (41 in F03/F04/F07/F12/F15/F23/F24) from record sources S15-S23, mostly grammar-bounded absences at the pinned commit; F24.contracts left as previously classified and flagged; no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | absent | Pinned grammar has Let but no assignment, reference or return constructor; a function result is its body expression. | [S16](../profiles/hazel.md#source-s16) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | LET/functions support lexical recursion; recursive functions require arrow annotations. | [S7](../profiles/hazel.md#source-s7) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | LET/functions support lexical recursion; recursive functions require arrow annotations. | [S7](../profiles/hazel.md#source-s7) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | Later let bindings may reuse names; module expansion keeps only non-shadowed bindings (last binding wins). | [S6](../profiles/hazel.md#source-s6) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | LET/functions support lexical recursion; recursive functions require arrow annotations. | [S7](../profiles/hazel.md#source-s7) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | && evaluates its right operand only when the left is true; \|\| only when the left is false. | [S17](../profiles/hazel.md#source-s17) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | LET/functions support lexical recursion; recursive functions require arrow annotations. | [S7](../profiles/hazel.md#source-s7) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | absent | Pinned grammar has Let but no assignment, reference or return constructor; a function result is its body expression. | [S16](../profiles/hazel.md#source-s16) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | LET/functions support lexical recursion; recursive functions require arrow annotations. | [S7](../profiles/hazel.md#source-s7) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | absent | Pinned grammar has Let but no assignment, reference or return constructor; a function result is its body expression. | [S16](../profiles/hazel.md#source-s16) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | partial | Call-by-value: the function is evaluated before the argument and Seq forces its first expression first; tuple-component order is not stated. | [S17](../profiles/hazel.md#source-s17) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | absent | Pinned expression grammar has no loop, exit or jump constructor; repetition is recursion or builtin list functions. Corrected 2026-10-12 from unknown. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | absent | Pinned expression grammar has no loop, exit or jump constructor; repetition is recursion or builtin list functions. Corrected 2026-10-12 from unknown. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | absent | Pinned expression grammar has no loop, exit or jump constructor; repetition is recursion or builtin list functions. Corrected 2026-10-12 from unknown. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | absent | Pinned expression grammar has no loop, exit or jump constructor; repetition is recursion or builtin list functions. Corrected 2026-10-12 from unknown. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | absent | Pinned expression grammar has no loop, exit or jump constructor; repetition is recursion or builtin list functions. Corrected 2026-10-12 from unknown. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | absent | Pinned expression grammar has no loop, exit or jump constructor; repetition is recursion or builtin list functions. Corrected 2026-10-12 from unknown. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | absent | Pinned expression grammar has no loop, exit or jump constructor; repetition is recursion or builtin list functions. Corrected 2026-10-12 from unknown. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | absent | Pinned expression grammar has no loop, exit or jump constructor; repetition is recursion or builtin list functions. Corrected 2026-10-12 from unknown. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | absent | Pinned expression grammar has no loop, exit or jump constructor; repetition is recursion or builtin list functions. Corrected 2026-10-12 from unknown. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | unknown | The trampoline avoids the OCaml stack for represented continuations, but no source-level tail-call guarantee is documented. | [S13](../profiles/hazel.md#source-s13) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | absent | Pinned expression grammar has no loop, exit or jump constructor; repetition is recursion or builtin list functions. Corrected 2026-10-12 from unknown. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | absent | Pinned expression grammar has no loop, exit or jump constructor; repetition is recursion or builtin list functions. Corrected 2026-10-12 from unknown. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | absent | Pinned expression grammar has no loop, exit or jump constructor; repetition is recursion or builtin list functions. Corrected 2026-10-12 from unknown. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | absent | Pinned expression grammar has no loop, exit or jump constructor; repetition is recursion or builtin list functions. Corrected 2026-10-12 from unknown. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Labeled tuples are ordered heterogeneous products with optional labels and t.label projection; modules lower to them. Opaque ML-style abstraction is a separate, unestablished question. Corrected 2026-10-12 from partial. | [S6](../profiles/hazel.md#source-s6), [S15](../profiles/hazel.md#source-s15), [S16](../profiles/hazel.md#source-s16) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | Tuple/ADT constructors and CASE patterns handle recursive structured values. | [S7](../profiles/hazel.md#source-s7) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | Tuple/ADT constructors and CASE patterns handle recursive structured values. | [S7](../profiles/hazel.md#source-s7) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | Tuple/ADT constructors and CASE patterns handle recursive structured values. | [S7](../profiles/hazel.md#source-s7) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | Tuple/ADT constructors and CASE patterns handle recursive structured values. | [S7](../profiles/hazel.md#source-s7) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | Tuple/ADT constructors and CASE patterns handle recursive structured values. | [S7](../profiles/hazel.md#source-s7) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | language | Exhaustiveness and redundancy checking with pattern holes is formalized and stated as implemented in Hazel; current dev diagnostic severity not re-verified. | [S22](../profiles/hazel.md#source-s22) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | absent | Pinned pattern grammar has no alternative, view or active pattern, and match rules are (pattern, expression) pairs with no guard. | [S16](../profiles/hazel.md#source-s16) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | Tuple/ADT constructors and CASE patterns handle recursive structured values. | [S7](../profiles/hazel.md#source-s7) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | Tuple extension t1 ... t2 rebuilds a labeled tuple with right-hand labels overriding left-hand ones. | [S15](../profiles/hazel.md#source-s15), [S16](../profiles/hazel.md#source-s16) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | absent | Pinned pattern grammar has no alternative, view or active pattern, and match rules are (pattern, expression) pairs with no guard. | [S16](../profiles/hazel.md#source-s16) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | absent | Pinned pattern grammar has no alternative, view or active pattern, and match rules are (pattern, expression) pairs with no guard. | [S16](../profiles/hazel.md#source-s16) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | absent | The pinned type grammar has List as its only collection constructor and the builtin registry declares no array type. Corrected 2026-10-12 from unknown. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16), [S19](../profiles/hazel.md#source-s19) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | absent | The pinned type grammar has List as its only collection constructor and the builtin registry declares no array type. Corrected 2026-10-12 from unknown. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16), [S19](../profiles/hazel.md#source-s19) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | language | Reference list constructors use [] and head::tail; exact physical layout remains implementation-scoped. | [S7](../profiles/hazel.md#source-s7) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | unknown | The reference's lists and builtin list library do not establish a doubly linked representation. | [S7](../profiles/hazel.md#source-s7), [S18](../profiles/hazel.md#source-s18) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | language | Lists are immutable values in a pure language; cons and builtins return new lists without changing old ones. | [S7](../profiles/hazel.md#source-s7), [S15](../profiles/hazel.md#source-s15), [S18](../profiles/hazel.md#source-s18) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | absent | No map, set, deque or priority-queue type appears in the pinned type grammar or builtin ADT/list registries; association lists (assoc, remove_assoc) are the only keyed lookup. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16), [S18](../profiles/hazel.md#source-s18), [S19](../profiles/hazel.md#source-s19) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | absent | No map, set, deque or priority-queue type appears in the pinned type grammar or builtin ADT/list registries; association lists (assoc, remove_assoc) are the only keyed lookup. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16), [S18](../profiles/hazel.md#source-s18), [S19](../profiles/hazel.md#source-s19) |
| [F04.set](../detail-features/f04.md#f04set) Sets | absent | No map, set, deque or priority-queue type appears in the pinned type grammar or builtin ADT/list registries; association lists (assoc, remove_assoc) are the only keyed lookup. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16), [S18](../profiles/hazel.md#source-s18), [S19](../profiles/hazel.md#source-s19) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | absent | No map, set, deque or priority-queue type appears in the pinned type grammar or builtin ADT/list registries; association lists (assoc, remove_assoc) are the only keyed lookup. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16), [S18](../profiles/hazel.md#source-s18), [S19](../profiles/hazel.md#source-s19) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | absent | No map, set, deque or priority-queue type appears in the pinned type grammar or builtin ADT/list registries; association lists (assoc, remove_assoc) are the only keyed lookup. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16), [S18](../profiles/hazel.md#source-s18), [S19](../profiles/hazel.md#source-s19) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | standard_library | nth/head/tail return holes on out-of-range or empty input; nth_opt/hd_opt/tl_opt return Option. | [S18](../profiles/hazel.md#source-s18) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | init(n, f) builds [f(0), ..., f(n-1)] by calling f per index. | [S18](../profiles/hazel.md#source-s18) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | not_applicable | Lists are immutable in the pure language, so there is no in-place reordering. | [S15](../profiles/hazel.md#source-s15), [S18](../profiles/hazel.md#source-s18) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | sort(cmp, list) returns a new list using a comparator that returns Ord (Lt/Eq/Gt); invalid-comparator behaviour is not documented. | [S18](../profiles/hazel.md#source-s18), [S19](../profiles/hazel.md#source-s19) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | unknown | sort is a merge sort but stability is not stated as a contract. | [S18](../profiles/hazel.md#source-s18) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | sort(cmp, list) returns a new list using a comparator that returns Ord (Lt/Eq/Gt); invalid-comparator behaviour is not documented. | [S18](../profiles/hazel.md#source-s18), [S19](../profiles/hazel.md#source-s19) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | find (hole if none), find_opt, find_index, mem and any search a list front to back. | [S18](../profiles/hazel.md#source-s18) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | standard_library | partition and partition_map split a list into two new lists by predicate or Either result. | [S18](../profiles/hazel.md#source-s18) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | standard_library | unique removes duplicates by structural equality, keeping first occurrences. | [S18](../profiles/hazel.md#source-s18) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | absent | Atom kinds are Int, SInt, Nat, Float, Bool and String only; no byte-sequence type. | [S21](../profiles/hazel.md#source-s21) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | partial | Pinned helpers use Unicode case operations and code-point regexes, converting match offsets. | [S11](../profiles/hazel.md#source-s11) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | partial | Pinned HazelString uses grapheme-indexed length/slices; Unicode-version interoperability is unqualified. | [S11](../profiles/hazel.md#source-s11) |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | unknown | Pinned string helpers mention no NFC/NFD normalization API. | [S11](../profiles/hazel.md#source-s11) |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | partial | Pinned helpers use Unicode case operations and code-point regexes, converting match offsets. | [S11](../profiles/hazel.md#source-s11) |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | partial | Pinned HazelString uses grapheme-indexed length/slices; Unicode-version interoperability is unqualified. | [S11](../profiles/hazel.md#source-s11) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | string_search(regex, s, start) returns a grapheme index or -1; string_match tests for a match. | [S10](../profiles/hazel.md#source-s10), [S11](../profiles/hazel.md#source-s11) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | standard_library | string_split uses a literal separator (empty separator splits graphemes); string_join joins a list with a separator. | [S10](../profiles/hazel.md#source-s10), [S11](../profiles/hazel.md#source-s11) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | standard_library | Generated converters such as int_of_string/float_of_string report InvalidOfString, IntegerTooBig or NegativeNat failures. | [S21](../profiles/hazel.md#source-s21) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | partial | SInt follows host width; zero divisors create dynamic error holes, not universal checked overflow. | [S10](../profiles/hazel.md#source-s10) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | partial | Nat is a non-negative arbitrary-precision type, not a fixed-width unsigned integer; subtraction is undefined (use monus). | [S7](../profiles/hazel.md#source-s7), [S10](../profiles/hazel.md#source-s10), [S20](../profiles/hazel.md#source-s20) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | partial | SInt follows host width; zero divisors create dynamic error holes, not universal checked overflow. | [S10](../profiles/hazel.md#source-s10) |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | language | Int/Nat use big integers; Float uses host floating operations. | [S7](../profiles/hazel.md#source-s7), [S10](../profiles/hazel.md#source-s10) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | Int/Nat use big integers; Float uses host floating operations. | [S7](../profiles/hazel.md#source-s7), [S10](../profiles/hazel.md#source-s10) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | absent | Pinned operator set has no bitwise or shift operators, and atom kinds/builtins provide no decimal, rational, complex or SIMD values. | [S9](../profiles/hazel.md#source-s9), [S20](../profiles/hazel.md#source-s20), [S21](../profiles/hazel.md#source-s21) |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | absent | Pinned operator set has no bitwise or shift operators, and atom kinds/builtins provide no decimal, rational, complex or SIMD values. | [S9](../profiles/hazel.md#source-s9), [S20](../profiles/hazel.md#source-s20), [S21](../profiles/hazel.md#source-s21) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | absent | Pinned operator set has no bitwise or shift operators, and atom kinds/builtins provide no decimal, rational, complex or SIMD values. | [S9](../profiles/hazel.md#source-s9), [S20](../profiles/hazel.md#source-s20), [S21](../profiles/hazel.md#source-s21) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | absent | Pinned operator set has no bitwise or shift operators, and atom kinds/builtins provide no decimal, rational, complex or SIMD values. | [S9](../profiles/hazel.md#source-s9), [S20](../profiles/hazel.md#source-s20), [S21](../profiles/hazel.md#source-s21) |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | absent | Pinned operator set has no bitwise or shift operators, and atom kinds/builtins provide no decimal, rational, complex or SIMD values. | [S9](../profiles/hazel.md#source-s9), [S20](../profiles/hazel.md#source-s20), [S21](../profiles/hazel.md#source-s21) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | standard_library | sqrt, exp, log, log10, trigonometric and inverse trigonometric, floor/ceil/round and float min/max/clamp builtins; precision not documented. | [S10](../profiles/hazel.md#source-s10) |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Lexical closures and explicit polymorphic higher-order functions are provided. | [S3](../profiles/hazel.md#source-s3), [S5](../profiles/hazel.md#source-s5), [S7](../profiles/hazel.md#source-s7) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Lexical closures and explicit polymorphic higher-order functions are provided. | [S3](../profiles/hazel.md#source-s3), [S5](../profiles/hazel.md#source-s5), [S7](../profiles/hazel.md#source-s7) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Lexical closures and explicit polymorphic higher-order functions are provided. | [S3](../profiles/hazel.md#source-s3), [S5](../profiles/hazel.md#source-s5), [S7](../profiles/hazel.md#source-s7) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | not_applicable | Hazel is pure with no assignment form, so captured bindings cannot be updated. | [S15](../profiles/hazel.md#source-s15), [S16](../profiles/hazel.md#source-s16) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | Lexical closures and explicit polymorphic higher-order functions are provided. | [S3](../profiles/hazel.md#source-s3), [S5](../profiles/hazel.md#source-s5), [S7](../profiles/hazel.md#source-s7) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Lexical closures and explicit polymorphic higher-order functions are provided. | [S3](../profiles/hazel.md#source-s3), [S5](../profiles/hazel.md#source-s5), [S7](../profiles/hazel.md#source-s7) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | language | Deferred application f(_, x) produces a callable; applying it fills the deferral slots. | [S16](../profiles/hazel.md#source-s16), [S17](../profiles/hazel.md#source-s17) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | absent | No continuation-capture form in the pinned grammar; the trampoline's continuations are internal to the evaluator. | [S13](../profiles/hazel.md#source-s13), [S16](../profiles/hazel.md#source-s16) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | absent | Pinned grammar has no yield, comprehension or asynchronous form. | [S16](../profiles/hazel.md#source-s16) |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | absent | Pinned grammar has no yield, comprehension or asynchronous form. | [S16](../profiles/hazel.md#source-s16) |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | absent | Pinned grammar has no yield, comprehension or asynchronous form. | [S16](../profiles/hazel.md#source-s16) |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | standard_library | Eager builtin map, filter, fold_left (f(acc, x)) and fold_right (f(x, acc)) return new values. | [S18](../profiles/hazel.md#source-s18) |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | standard_library | Eager builtin map, filter, fold_left (f(acc, x)) and fold_right (f(x, acc)) return new values. | [S18](../profiles/hazel.md#source-s18) |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | standard_library | Eager builtin map, filter, fold_left (f(acc, x)) and fold_right (f(x, acc)) return new values. | [S18](../profiles/hazel.md#source-s18) |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | absent | Functions take one argument (possibly a tuple); the pinned grammar has no default, variadic or keyword-only parameter form. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | absent | Functions take one argument (possibly a tuple); the pinned grammar has no default, variadic or keyword-only parameter form. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | absent | Functions take one argument (possibly a tuple); the pinned grammar has no default, variadic or keyword-only parameter form. | [S7](../profiles/hazel.md#source-s7), [S16](../profiles/hazel.md#source-s16) |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | partial | A function takes/returns one value, which may be a tuple. | [S7](../profiles/hazel.md#source-s7) |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | absent | No class construct in the pinned grammar. | [S16](../profiles/hazel.md#source-s16) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | language | All values are immutable in the pure language, so passing or binding never exposes mutation through another name. | [S15](../profiles/hazel.md#source-s15) |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | partial | Module signatures reduce to precise tuple shapes; no trait search or opaque module seal follows. | [S6](../profiles/hazel.md#source-s6) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | absent | Operators are a fixed implementation-defined set over atoms plus polymorphic equality; no user definition form. | [S16](../profiles/hazel.md#source-s16), [S20](../profiles/hazel.md#source-s20) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | partial | Module signatures reduce to precise tuple shapes; no trait search or opaque module seal follows. | [S6](../profiles/hazel.md#source-s6) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | partial | A module matches a signature by exact labeled-tuple structure without a declaration; no width subtyping. | [S6](../profiles/hazel.md#source-s6) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | absent | The pinned type grammar has universal (Poly) types but no constraint, interface-with-defaults or value-parameter form; polymorphism is explicit System F style. | [S3](../profiles/hazel.md#source-s3), [S16](../profiles/hazel.md#source-s16) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | absent | The pinned type grammar has universal (Poly) types but no constraint, interface-with-defaults or value-parameter form; polymorphism is explicit System F style. | [S3](../profiles/hazel.md#source-s3), [S16](../profiles/hazel.md#source-s16) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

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
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | partial | Universal types and builtin list types exist, but the pinned type grammar has no type-application constructor, so user-declared parameterized types are not established; builtin Option/Either use unknown-typed payloads. Corrected 2026-10-12 from language. | [S3](../profiles/hazel.md#source-s3), [S16](../profiles/hazel.md#source-s16), [S19](../profiles/hazel.md#source-s19) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Explicit System-F-style type abstractions (typfun) and applications (@<T>) permit higher-rank examples. | [S3](../profiles/hazel.md#source-s3), [S7](../profiles/hazel.md#source-s7) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | partial | Type holes and checking provide local assistance; proposed implicit insertion is not assumed delivered. | [S3](../profiles/hazel.md#source-s3) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | absent | Implicit polymorphism is stated as not yet supported; polymorphic code needs explicit typfun and type application. | [S15](../profiles/hazel.md#source-s15) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | absent | The pinned type grammar has universal (Poly) types but no constraint, interface-with-defaults or value-parameter form; polymorphism is explicit System F style. | [S3](../profiles/hazel.md#source-s3), [S16](../profiles/hazel.md#source-s16) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | absent | The pinned type grammar has universal (Poly) types but no constraint, interface-with-defaults or value-parameter form; polymorphism is explicit System F style. | [S3](../profiles/hazel.md#source-s3), [S16](../profiles/hazel.md#source-s16) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | partial | Structural signatures and type holes retain dynamic obligations rather than erase to unchecked ANY. | [S3](../profiles/hazel.md#source-s3), [S6](../profiles/hazel.md#source-s6) |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | standard_library | No null value; absence uses the builtin Option sum and *_opt helpers. | [S16](../profiles/hazel.md#source-s16), [S18](../profiles/hazel.md#source-s18), [S19](../profiles/hazel.md#source-s19) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | partial | Structural signatures and type holes retain dynamic obligations rather than erase to unchecked ANY. | [S3](../profiles/hazel.md#source-s3), [S6](../profiles/hazel.md#source-s6) |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | absent | The OOPSLA 2026 paper lists row polymorphism among unsupported features. | [S15](../profiles/hazel.md#source-s15) |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | absent | The pinned type grammar has no type application, constructor-result refinement or type-level function form. | [S16](../profiles/hazel.md#source-s16) |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | absent | The pinned type grammar has no type application, constructor-result refinement or type-level function form. | [S16](../profiles/hazel.md#source-s16) |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | language | Explicit System-F-style type abstractions (typfun) and applications (@<T>) permit higher-rank examples. | [S3](../profiles/hazel.md#source-s3), [S7](../profiles/hazel.md#source-s7) |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | absent | The OOPSLA 2026 paper states Hazel has no dependent types. | [S15](../profiles/hazel.md#source-s15) |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | absent | The pinned type grammar has no type application, constructor-result refinement or type-level function form. | [S16](../profiles/hazel.md#source-s16) |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | partial | Qualified aliases/module expansion exist; signature type declarations currently have limitations. | [S6](../profiles/hazel.md#source-s6) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | partial | Qualified aliases/module expansion exist; signature type declarations currently have limitations. | [S6](../profiles/hazel.md#source-s6) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | partial | Modules are labeled-tuple values that functions can take, but qualified types do not yet resolve for module-typed parameters or results. | [S6](../profiles/hazel.md#source-s6) |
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
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | partial | Pure semantic core shares values; this is not ownership checking for arbitrary host extensions. | [S5](../profiles/hazel.md#source-s5), [S9](../profiles/hazel.md#source-s9) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | absent | Pure language with no program-facing resources; the pinned grammar has no destructor, defer, finally or resource-scope form. Corrected 2026-10-12 from unknown. | [S15](../profiles/hazel.md#source-s15), [S16](../profiles/hazel.md#source-s16) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | absent | Pure language with no program-facing resources; the pinned grammar has no destructor, defer, finally or resource-scope form. Corrected 2026-10-12 from unknown. | [S15](../profiles/hazel.md#source-s15), [S16](../profiles/hazel.md#source-s16) |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | absent | Pure language with no program-facing resources; the pinned grammar has no destructor, defer, finally or resource-scope form. Corrected 2026-10-12 from unknown. | [S15](../profiles/hazel.md#source-s15), [S16](../profiles/hazel.md#source-s16) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | absent | Pure language with no program-facing resources; the pinned grammar has no destructor, defer, finally or resource-scope form. Corrected 2026-10-12 from unknown. | [S15](../profiles/hazel.md#source-s15), [S16](../profiles/hazel.md#source-s16) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | tooling | CLI runs js_of_ocaml under Node; large analyses can exhaust the managed heap. | [S14](../profiles/hazel.md#source-s14) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | absent | No pointer, layout, foreign-declaration, assembly or unsafe form in the pinned grammar; builtins are host-implemented, not a user FFI. Corrected 2026-10-12 from unknown for F22.ffi. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | absent | No pointer, layout, foreign-declaration, assembly or unsafe form in the pinned grammar; builtins are host-implemented, not a user FFI. Corrected 2026-10-12 from unknown for F22.ffi. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16) |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | absent | No pointer, layout, foreign-declaration, assembly or unsafe form in the pinned grammar; builtins are host-implemented, not a user FFI. Corrected 2026-10-12 from unknown for F22.ffi. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | absent | No pointer, layout, foreign-declaration, assembly or unsafe form in the pinned grammar; builtins are host-implemented, not a user FFI. Corrected 2026-10-12 from unknown for F22.ffi. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | absent | No pointer, layout, foreign-declaration, assembly or unsafe form in the pinned grammar; builtins are host-implemented, not a user FFI. Corrected 2026-10-12 from unknown for F22.ffi. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16) |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | absent | No pointer, layout, foreign-declaration, assembly or unsafe form in the pinned grammar; builtins are host-implemented, not a user FFI. Corrected 2026-10-12 from unknown for F22.ffi. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | standard_library | Builtin Option (None/Some) with option_map/option_bind/option_to_list and *_opt list helpers. | [S18](../profiles/hazel.md#source-s18), [S19](../profiles/hazel.md#source-s19) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | partial | Builtin Either (Left/Right) can carry a failure alternative; there is no dedicated Result type. | [S19](../profiles/hazel.md#source-s19) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | absent | Pinned grammar has no raise/try/handler form; failures become error holes or indeterminate values that remain in the result rather than transferring control to a handler. Corrected 2026-10-12 from partial. | [S10](../profiles/hazel.md#source-s10), [S11](../profiles/hazel.md#source-s11), [S16](../profiles/hazel.md#source-s16), [S17](../profiles/hazel.md#source-s17) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | absent | Pinned grammar has no raise/try/handler form; failures become error holes or indeterminate values that remain in the result rather than transferring control to a handler. Corrected 2026-10-12 from partial. | [S10](../profiles/hazel.md#source-s10), [S11](../profiles/hazel.md#source-s11), [S16](../profiles/hazel.md#source-s16), [S17](../profiles/hazel.md#source-s17) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | partial | option_bind forwards None through a callback; there is no propagation syntax. | [S19](../profiles/hazel.md#source-s19) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | partial | No panic/abort form; dynamic faults become DynamicErrorHole or indeterminate values while evaluation continues around them. | [S10](../profiles/hazel.md#source-s10), [S16](../profiles/hazel.md#source-s16), [S17](../profiles/hazel.md#source-s17) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | absent | Pinned grammar has no raise/try/handler form; failures become error holes or indeterminate values that remain in the result rather than transferring control to a handler. Corrected 2026-10-12 from partial. | [S10](../profiles/hazel.md#source-s10), [S11](../profiles/hazel.md#source-s11), [S16](../profiles/hazel.md#source-s16), [S17](../profiles/hazel.md#source-s17) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | absent | The pinned term grammar has no pre/postcondition or requirement form. Typed holes keep type obligations for incomplete code, which is not checking a callable's requirements or results; executable test blocks are separate. Corrected partial → absent in the 2026-10-12 independent check. | [S16](../profiles/hazel.md#source-s16), [S15](../profiles/hazel.md#source-s15) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | absent | No effect, handler, capability or information-flow annotation form in the pinned grammar. | [S16](../profiles/hazel.md#source-s16) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | absent | No effect, handler, capability or information-flow annotation form in the pinned grammar. | [S16](../profiles/hazel.md#source-s16) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | absent | No effect, handler, capability or information-flow annotation form in the pinned grammar. | [S16](../profiles/hazel.md#source-s16) |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | absent | No effect, handler, capability or information-flow annotation form in the pinned grammar. | [S16](../profiles/hazel.md#source-s16) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | language | Hazel is described as a pure language and the grammar has no assignment or effectful forms; the print builtin is a no-op probe stub. | [S10](../profiles/hazel.md#source-s10), [S15](../profiles/hazel.md#source-s15), [S16](../profiles/hazel.md#source-s16) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | absent | No effect, handler, capability or information-flow annotation form in the pinned grammar. | [S16](../profiles/hazel.md#source-s16) |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | absent | No asynchronous, task, cancellation or timeout form for programs in the pinned grammar/registry; evaluator step limits and yields are host tooling. Corrected 2026-10-12 from unknown for F25.structured_tasks. | [S9](../profiles/hazel.md#source-s9), [S12](../profiles/hazel.md#source-s12), [S16](../profiles/hazel.md#source-s16) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | absent | No asynchronous, task, cancellation or timeout form for programs in the pinned grammar/registry; evaluator step limits and yields are host tooling. Corrected 2026-10-12 from unknown for F25.structured_tasks. | [S9](../profiles/hazel.md#source-s9), [S12](../profiles/hazel.md#source-s12), [S16](../profiles/hazel.md#source-s16) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | absent | No asynchronous, task, cancellation or timeout form for programs in the pinned grammar/registry; evaluator step limits and yields are host tooling. Corrected 2026-10-12 from unknown for F25.structured_tasks. | [S9](../profiles/hazel.md#source-s9), [S12](../profiles/hazel.md#source-s12), [S16](../profiles/hazel.md#source-s16) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | absent | No asynchronous, task, cancellation or timeout form for programs in the pinned grammar/registry; evaluator step limits and yields are host tooling. Corrected 2026-10-12 from unknown for F25.structured_tasks. | [S9](../profiles/hazel.md#source-s9), [S12](../profiles/hazel.md#source-s12), [S16](../profiles/hazel.md#source-s16) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | absent | No asynchronous, task, cancellation or timeout form for programs in the pinned grammar/registry; evaluator step limits and yields are host tooling. Corrected 2026-10-12 from unknown for F25.structured_tasks. | [S9](../profiles/hazel.md#source-s9), [S12](../profiles/hazel.md#source-s12), [S16](../profiles/hazel.md#source-s16) |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | partial | Trampoline has internal yield/resume slices; not a source-language coroutine capability. | [S12](../profiles/hazel.md#source-s12), [S13](../profiles/hazel.md#source-s13) |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | absent | No concurrency or synchronization form in the pinned grammar or builtin registry. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | absent | No concurrency or synchronization form in the pinned grammar or builtin registry. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | absent | No concurrency or synchronization form in the pinned grammar or builtin registry. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16) |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | absent | No concurrency or synchronization form in the pinned grammar or builtin registry. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16) |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | absent | No concurrency or synchronization form in the pinned grammar or builtin registry. | [S9](../profiles/hazel.md#source-s9), [S16](../profiles/hazel.md#source-s16) |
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
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | absent | No macro or derivation form in the pinned grammar; livelits/projectors are editor GUIs that generate expressions, not source macros. | [S1](../profiles/hazel.md#source-s1), [S16](../profiles/hazel.md#source-s16) |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | absent | No macro or derivation form in the pinned grammar; livelits/projectors are editor GUIs that generate expressions, not source macros. | [S1](../profiles/hazel.md#source-s1), [S16](../profiles/hazel.md#source-s16) |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | absent | No macro or derivation form in the pinned grammar; livelits/projectors are editor GUIs that generate expressions, not source macros. | [S1](../profiles/hazel.md#source-s1), [S16](../profiles/hazel.md#source-s16) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | absent | No macro or derivation form in the pinned grammar; livelits/projectors are editor GUIs that generate expressions, not source macros. | [S1](../profiles/hazel.md#source-s1), [S16](../profiles/hazel.md#source-s16) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | partial | Evaluator slices/step budgets do not imply bounded total memory or general compilation limits. | [S12](../profiles/hazel.md#source-s12), [S13](../profiles/hazel.md#source-s13) |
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
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | language | Empty/nonempty holes retain typed context and partial execution behavior. | [S1](../profiles/hazel.md#source-s1), [S3](../profiles/hazel.md#source-s3), [S7](../profiles/hazel.md#source-s7) |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | absent | Pinned builtin registry provides no file, process, network, database, clock, randomness or cryptography operation; the language is described as pure. | [S9](../profiles/hazel.md#source-s9), [S10](../profiles/hazel.md#source-s10), [S15](../profiles/hazel.md#source-s15) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | absent | Pinned builtin registry provides no file, process, network, database, clock, randomness or cryptography operation; the language is described as pure. | [S9](../profiles/hazel.md#source-s9), [S10](../profiles/hazel.md#source-s10), [S15](../profiles/hazel.md#source-s15) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | absent | Pinned builtin registry provides no file, process, network, database, clock, randomness or cryptography operation; the language is described as pure. | [S9](../profiles/hazel.md#source-s9), [S10](../profiles/hazel.md#source-s10), [S15](../profiles/hazel.md#source-s15) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | absent | Pinned builtin registry provides no file, process, network, database, clock, randomness or cryptography operation; the language is described as pure. | [S9](../profiles/hazel.md#source-s9), [S10](../profiles/hazel.md#source-s10), [S15](../profiles/hazel.md#source-s15) |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | partial | A recursive JSON sum type is builtin, but no parse or emit builtin was found in the pinned registry. | [S9](../profiles/hazel.md#source-s9), [S19](../profiles/hazel.md#source-s19) |
| [F30.database](../detail-features/f30.md#f30database) Database access | absent | Pinned builtin registry provides no file, process, network, database, clock, randomness or cryptography operation; the language is described as pure. | [S9](../profiles/hazel.md#source-s9), [S10](../profiles/hazel.md#source-s10), [S15](../profiles/hazel.md#source-s15) |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | absent | Pinned builtin registry provides no file, process, network, database, clock, randomness or cryptography operation; the language is described as pure. | [S9](../profiles/hazel.md#source-s9), [S10](../profiles/hazel.md#source-s10), [S15](../profiles/hazel.md#source-s15) |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | absent | Pinned builtin registry provides no file, process, network, database, clock, randomness or cryptography operation; the language is described as pure. | [S9](../profiles/hazel.md#source-s9), [S10](../profiles/hazel.md#source-s10), [S15](../profiles/hazel.md#source-s15) |
| [F30.cryptography](../detail-features/f30.md#f30cryptography) Cryptographic primitives | absent | Pinned builtin registry provides no file, process, network, database, clock, randomness or cryptography operation; the language is described as pure. | [S9](../profiles/hazel.md#source-s9), [S10](../profiles/hazel.md#source-s10), [S15](../profiles/hazel.md#source-s15) |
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
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | tooling | Pinned CLI exposes format and JSON grading; the reference has explicit test ... end forms evaluated with the program. | [S7](../profiles/hazel.md#source-s7), [S14](../profiles/hazel.md#source-s14) |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | tooling | Pinned CLI exposes format and JSON grading; the reference has explicit test ... end forms evaluated with the program. | [S7](../profiles/hazel.md#source-s7), [S14](../profiles/hazel.md#source-s14) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | partial | CLI analyze prints static errors with Rust-style source locations as text; JSON output is documented only for grading data. Corrected 2026-10-12 from tooling. | [S14](../profiles/hazel.md#source-s14) |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | tooling | The live environment re-runs an interpreter after every program modification and shows (possibly incomplete) results. | [S1](../profiles/hazel.md#source-s1), [S15](../profiles/hazel.md#source-s15) |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | partial | Internal evaluator/trampoline and compiled JS host differ from a specified portable bytecode VM. | [S5](../profiles/hazel.md#source-s5), [S13](../profiles/hazel.md#source-s13), [S14](../profiles/hazel.md#source-s14) |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.gpu](../detail-features/f33.md#f33gpu) GPU execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.interpreter](../detail-features/f33.md#f33interpreter) Source or intermediate interpreter | tooling | Pinned dynamics evaluate internal terms through an explicit trampoline. | [S5](../profiles/hazel.md#source-s5), [S12](../profiles/hazel.md#source-s12), [S13](../profiles/hazel.md#source-s13) |

## F34

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F34.semantic_edits](../detail-features/f34.md#f34semantic_edits) Checked semantic edits | partial | Hazel research exposes visible repair obligations; general authorized transactional agent edits remain unproven. | [S4](../profiles/hazel.md#source-s4) |
| [F34.transactional_edits](../detail-features/f34.md#f34transactional_edits) Transactional edits | partial | Hazel research exposes visible repair obligations; general authorized transactional agent edits remain unproven. | [S4](../profiles/hazel.md#source-s4) |
| [F34.stable_identity](../detail-features/f34.md#f34stable_identity) Stable semantic identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.bounded_context](../detail-features/f34.md#f34bounded_context) Bounded semantic context | partial | Published typed-context completion studies have bounded experimental scope; conflicting counts block quantitative reuse. | [S2](../profiles/hazel.md#source-s2), [S4](../profiles/hazel.md#source-s4) |
| [F34.authority_separation](../detail-features/f34.md#f34authority_separation) Agent authority separation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.replayable_evidence](../detail-features/f34.md#f34replayable_evidence) Replayable change evidence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.freshness_checks](../detail-features/f34.md#f34freshness_checks) Stale evidence rejection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.provider_independence](../detail-features/f34.md#f34provider_independence) Provider independent agent interfaces | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.ai_task_evaluation](../detail-features/f34.md#f34ai_task_evaluation) Executed AI task evaluations | partial | Published typed-context completion studies have bounded experimental scope; conflicting counts block quantitative reuse. | [S2](../profiles/hazel.md#source-s2), [S4](../profiles/hazel.md#source-s4) |
| [F34.recovery](../detail-features/f34.md#f34recovery) Recoverable agent tool state | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
