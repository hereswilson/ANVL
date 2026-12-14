# Kaikai detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/kaikai.md) · [Detail owner](../details/kaikai.json)

Reviewed: 2026-12-14 UTC. Scope: Official site and rolling repository read 2026-10-05; GitHub browser pages displayed release commit f7f69c01b01c00defdc4dac1410eda0531316603 (v0.130.0). The authoring study itself is dated April 26 and May 2, 2026; not a current-version rerun. 2026-10-12 check: repository VERSION now reads 0.141.0 (Hanga Roa edition, explicitly unstable before the Orongo edition) and the main branch page shows a single commit, so the earlier pin may no longer be browsable; re-read S1, S2, S4 and S5 and read the companion book source (chapters 1-9, 11-16 and appendix D, validated against 0.139.6) as S6-S23. At that checkpoint: the repository reference docs (design.md, effects.md, structured-concurrency.md) and the kaikai-lang.org book pages could not be fetched (HTTP 429), so classifications rest on the book, which calls itself a reading book rather than a reference, plus README/homepage; S3 was not re-read. No execution. Targeted recheck 2026-12-14 UTC: 0.207.0 (daba499b6bfc8df8d7e5eca8424a5d60c9ca6247), S24-S38. These pinned sources supersede older claims only on the specified boundaries; no execution. Documentary completion (same pin and date): S39-S52 replace the earlier short-circuit, text, list, region, actor, JSON and HTTP boundaries. Other book-era statements retain their original scope.

Scoped documentary review. Omitted questions remain unreviewed unknowns. Author-reported implementation or experiments are not locally executed or independently qualified; no ANVL support changes. 2026-10-12 check: rechecked all 10 existing claims against re-read S1, S2, S4, S5 and the companion book (S3 not re-read, HTTP 429); corrected 7 keys: 6 partial->language (F21.reference_counting, F24.effect_types/effect_handlers, F25.structured_tasks/cancellation, F26.isolation) and F33.aot_native partial->tooling; added 138 questions (44 in F03/F04/F07/F12/F15/F23/F24) from book sources S6-S22; no execution. 2026-12-14: S24-S38 recheck selected questions at 0.207.0; added F12.default_methods, F20.destructors, F31.workspace and F31.artifact_integrity. Corrected callback, purity, effect variable and wrapping support. Historical sources remain dated, not refreshed wholesale. Same-pin completion: S39-S52 correct mixed-era slicing, derivation, list stability, region accounting and capability boundaries. General cycles and restart policy remain explicitly unresolved.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | var cells are declared and written with := and read by bare name; local var is sugar over the State effect and adds no signature effect. | [S8](../profiles/kaikai.md#source-s8), [S9](../profiles/kaikai.md#source-s9), [S17](../profiles/kaikai.md#source-s17), [S35](../profiles/kaikai.md#source-s35) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | let binds a name that cannot be reassigned later. | [S8](../profiles/kaikai.md#source-s8), [S9](../profiles/kaikai.md#source-s9) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | Rebinding in the same scope is an error ('name already defined in this scope'); an inner-scope binding may shadow and ends with its scope. | [S9](../profiles/kaikai.md#source-s9) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | if is an expression with else if chains; both branches must share a type and if without else has type Unit. | [S9](../profiles/kaikai.md#source-s9) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | Compiler rewrites preserve skipping the RHS of and/or, including releasing the payload on the skipped edge. C regression fixture inspected, not run. | [S37](../profiles/kaikai.md#source-s37), [S39](../profiles/kaikai.md#source-s39), [S40](../profiles/kaikai.md#source-s40), [S41](../profiles/kaikai.md#source-s41) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | fn declarations with mandatory parameter types, return types and a body after =. | [S12](../profiles/kaikai.md#source-s12) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | partial | There is no return keyword (the block value is the result), but postfix ! returns early from the function on None/Err. | [S8](../profiles/kaikai.md#source-s8), [S9](../profiles/kaikai.md#source-s9) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Self and mutual recursion; tail calls compile to loops, with mutual recursion limited to cycles sharing one signature. | [S12](../profiles/kaikai.md#source-s12) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | partial | while is a stdlib function that reads like a keyword, not a statement. | [S7](../profiles/kaikai.md#source-s7) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | absent | The tour states there is no for statement; numeric iteration uses recursion, ranges and pipelines. | [S7](../profiles/kaikai.md#source-s7) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | partial | No for form; list.foreach and pipelines traverse lists. | [S7](../profiles/kaikai.md#source-s7), [S12](../profiles/kaikai.md#source-s12) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.break](../detail-features/f02.md#f02break) Loop break | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | language | Every recursive call in tail position compiles to a loop; a tail call that closes no cycle keeps its frame and non-tail recursion is not warned about. | [S7](../profiles/kaikai.md#source-s7), [S12](../profiles/kaikai.md#source-s12) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | type declarations with braces define immutable nominal records with . field access; fields are public unless marked priv. | [S10](../profiles/kaikai.md#source-s10) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | Tuples of arity 2-4 (sugar for Pair/Triple/Quad); no 1-tuples and a fifth element is a parse error. | [S10](../profiles/kaikai.md#source-s10) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | type T = A \| B(...) sums whose constructors may carry positional payloads, omit parentheses when payload-free, and mention the type itself recursively. | [S11](../profiles/kaikai.md#source-s11) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | type T = A \| B(...) sums whose constructors may carry positional payloads, omit parentheses when payload-free, and mention the type itself recursively. | [S11](../profiles/kaikai.md#source-s11) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | match arms use literal, constructor, record, list ([h, ...t]), wildcard, variable, constant and nested patterns. | [S10](../profiles/kaikai.md#source-s10), [S11](../profiles/kaikai.md#source-s11) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | match arms use literal, constructor, record, list ([h, ...t]), wildcard, variable, constant and nested patterns. | [S10](../profiles/kaikai.md#source-s10), [S11](../profiles/kaikai.md#source-s11) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | language | Non-exhaustive matches and unreachable arms after a catch-all are compile errors; guards are excluded from the check. | [S8](../profiles/kaikai.md#source-s8), [S11](../profiles/kaikai.md#source-s11) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | language | match arms take if guards and multi-clause functions take when guards. | [S11](../profiles/kaikai.md#source-s11), [S12](../profiles/kaikai.md#source-s12) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | type T = A \| B(...) sums whose constructors may carry positional payloads, omit parentheses when payload-free, and mention the type itself recursively. | [S11](../profiles/kaikai.md#source-s11) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | Spread construction ...p copies a record and the following named initializers replace fields. | [S10](../profiles/kaikai.md#source-s10) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | Vec[T] is a contiguous value whose push/set return new vectors, mutating in place when uniquely owned; v[2..4] slices share the buffer without copying elements. | [S10](../profiles/kaikai.md#source-s10) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | standard_library | Vec[T] is a contiguous value whose push/set return new vectors, mutating in place when uniquely owned; v[2..4] slices share the buffer without copying elements. | [S10](../profiles/kaikai.md#source-s10) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | language | A list is an immutable linked sequence; [h, ...t] patterns and construction emit cons cells and indexing is O(n). | [S10](../profiles/kaikai.md#source-s10) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | HashMap[k, v] and HashSet[a] mutate in place under the Mutable effect, m[key] returns Option and traversal order is not promised. | [S10](../profiles/kaikai.md#source-s10) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | standard_library | Map is an AVL-tree ordered structure with content-based equality. | [S10](../profiles/kaikai.md#source-s10) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | HashMap[k, v] and HashSet[a] mutate in place under the Mutable effect, m[key] returns Option and traversal order is not promised. | [S10](../profiles/kaikai.md#source-s10) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | partial | list.nth returns Option; Vec get/set runtime helpers call kai_vec_bounds, trapping negative or >= length indices. kai_fixed_vec_idx checks dynamic indices against fixed lengths. Fused paths unaudited. | [S10](../profiles/kaikai.md#source-s10), [S38](../profiles/kaikai.md#source-s38) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | Immutable list.sort and list.sort_by return sorted lists using stable merge sort. The comparator returns an integer whose sign determines ordering; malformed comparators unassessed. | [S5](../profiles/kaikai.md#source-s5), [S10](../profiles/kaikai.md#source-s10), [S15](../profiles/kaikai.md#source-s15), [S44](../profiles/kaikai.md#source-s44) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | The list merge takes the left element on ties so list.sort_by preserves equal-key input order. | [S44](../profiles/kaikai.md#source-s44) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | Immutable list.sort and list.sort_by return sorted lists using stable merge sort. The comparator returns an integer whose sign determines ordering; malformed comparators unassessed. | [S5](../profiles/kaikai.md#source-s5), [S10](../profiles/kaikai.md#source-s10), [S15](../profiles/kaikai.md#source-s15), [S44](../profiles/kaikai.md#source-s44) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | index_of_loop scans until the first predicate match and returns Some(index), otherwise None. | [S44](../profiles/kaikai.md#source-s44) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | standard_library | list.partition calls the predicate once per item and returns two lists in input order, not an in-place rearrangement. | [S44](../profiles/kaikai.md#source-s44) |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | partial | String is Unicode text with a closed escape set and \u{...} escapes encoded as UTF-8; Char is a distinct Unicode character type. | [S9](../profiles/kaikai.md#source-s9) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | standard_library | chars and char_indices traverse codepoints into lists. Repeating char_slice by index instead restarts a prefix walk on each call. | [S43](../profiles/kaikai.md#source-s43) |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | language | #{...} embeds any expression, converted to String automatically. | [S9](../profiles/kaikai.md#source-s9) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | partial | Interpolation and triple-quoted strings only; width, precision and padding specifiers are not described. | [S9](../profiles/kaikai.md#source-s9) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | standard_library | 0.207.0 slice clamps byte endpoints and panics on a split codepoint; byte_slice returns None for invalid boundaries. char_slice counts codepoints and clamps. This supersedes both October descriptions. | [S10](../profiles/kaikai.md#source-s10), [S43](../profiles/kaikai.md#source-s43) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | index_of returns a byte offset, char_index_of a codepoint position. Both use Some(0) for empty needle and None for absence. No normalization inferred. | [S43](../profiles/kaikai.md#source-s43) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | standard_library | split returns a list, preserves empty edge fields, rejects empty separators and uses non-overlapping matches. join builds one string; allocation count unmeasured. | [S43](../profiles/kaikai.md#source-s43) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | partial | to_int parses decimal; to_int_radix documents bases 2–36 with None on invalid digits, bad radix or overflow. Formatting, locale and float round trips not established. | [S9](../profiles/kaikai.md#source-s9), [S43](../profiles/kaikai.md#source-s43) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | Int is a signed 64-bit integer; Int32 and Int128 are fixed-width types. | [S9](../profiles/kaikai.md#source-s9) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | language | UInt32 and UInt64 fixed-width unsigned types (a u8 literal suffix also appears). | [S9](../profiles/kaikai.md#source-s9) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | language | Int32 wraps; the 0.207.0 runtime implements modular signed 64-bit Int +, - and * via unsigned operations. Not all overflow wraps: Int division and remainder trap on MIN and -1. Emitted paths not executed. | [S9](../profiles/kaikai.md#source-s9), [S37](../profiles/kaikai.md#source-s37) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | standard_library | Opt-in BigInt is an arbitrary-precision integer that never overflows. | [S9](../profiles/kaikai.md#source-s9) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | Real is an IEEE 754 double; / truncates toward zero for integers and % takes the dividend's sign. | [S9](../profiles/kaikai.md#source-s9) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | partial | Decimal, DecimalBig and Rational are named stdlib types; rounding and precision contracts are not described. | [S9](../profiles/kaikai.md#source-s9) |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | partial | Decimal, DecimalBig and Rational are named stdlib types; rounding and precision contracts are not described. | [S9](../profiles/kaikai.md#source-s9) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Lambdas ((x) => x * x, placeholder .) are first-class values with function types such as (a) -> a, passed to and returned from functions. | [S12](../profiles/kaikai.md#source-s12) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Lambdas ((x) => x * x, placeholder .) are first-class values with function types such as (a) -> a, passed to and returned from functions. | [S12](../profiles/kaikai.md#source-s12) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Closures capture from their creation context and returned closures keep the captured values; mutable-capture rules are not specified. | [S12](../profiles/kaikai.md#source-s12) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | Closures capture from their creation context and returned closures keep the captured values; mutable-capture rules are not specified. | [S12](../profiles/kaikai.md#source-s12) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Lambdas ((x) => x * x, placeholder .) are first-class values with function types such as (a) -> a, passed to and returned from functions. | [S12](../profiles/kaikai.md#source-s12) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | partial | Calling resume twice on one execution path is a compile error; ordinary callable types carry no use restriction. | [S17](../profiles/kaikai.md#source-s17) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | language | A handler can keep resume as a value. In 0.207.0 both the design and effect reference say at most once; do not carry the older book’s resume_multishot claim forward without testing. | [S17](../profiles/kaikai.md#source-s17), [S29](../profiles/kaikai.md#source-s29), [S35](../profiles/kaikai.md#source-s35) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | language | Effect-based generators (gen) let a producer yield values that a consumer steps through a kept resume. | [S17](../profiles/kaikai.md#source-s17) |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | standard_library | The stream module defers map/filter until a sink such as foldl, to_list, count or each forces it, in constant memory. | [S12](../profiles/kaikai.md#source-s12) |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | standard_library | xs \| f, xs \|? p and xs \|\| f desugar to eager list.map/filter/flat_map, each materializing a new list; list.foldl and reduce accumulate. | [S12](../profiles/kaikai.md#source-s12) |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | standard_library | xs \| f, xs \|? p and xs \|\| f desugar to eager list.map/filter/flat_map, each materializing a new list; list.foldl and reduce accumulate. | [S12](../profiles/kaikai.md#source-s12) |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | standard_library | xs \| f, xs \|? p and xs \|\| f desugar to eager list.map/filter/flat_map, each materializing a new list; list.foldl and reduce accumulate. | [S12](../profiles/kaikai.md#source-s12) |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | partial | Several results travel as a 2-4 element tuple; there is no separate multiple-return form. | [S10](../profiles/kaikai.md#source-s10) |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | absent | The contracts chapter states kaikai has no classes. | [S16](../profiles/kaikai.md#source-s16) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | Declarations are module-private unless pub, and priv hides an individual record field from other modules. | [S10](../profiles/kaikai.md#source-s10), [S14](../profiles/kaikai.md#source-s14) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | language | Records, lists and strings are immutable and Vec behaves like a value through copy-on-write; Array, Ref, HashMap and HashSet are the mutable exceptions under Mutable. | [S10](../profiles/kaikai.md#source-s10), [S17](../profiles/kaikai.md#source-s17) |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | language | Operators map to protocols (== Eq, < Ord, + Add, ++ Concat), implemented with impl ... for. | [S15](../profiles/kaikai.md#source-s15) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | A protocol declares operations over Self, implemented with impl P for T. | [S15](../profiles/kaikai.md#source-s15) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | absent | Protocol operations cannot have bodies; every implementation must supply all operations. | [S36](../profiles/kaikai.md#source-s36) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | partial | Existing types can gain impls only under the orphan rule; impl Show for Int outside its module does not compile, so builtins are wrapped. | [S15](../profiles/kaikai.md#source-s15) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | language | Protocols play the role of Rust traits: [T: P] bounds select the single impl statically per monomorphized call. Bounds do not propagate to callees and comparators are passed explicitly; conditional impls were not reviewed. Raised partial → language in the 2026-10-12 independent check, matching how this corpus rates trait bounds. | [S7](../profiles/kaikai.md#source-s7), [S15](../profiles/kaikai.md#source-s15) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | language | One impl per (protocol, type) pair, duplicates rejected; an orphan rule requires the module to declare the protocol, the type or a protocol argument type. | [S15](../profiles/kaikai.md#source-s15) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | partial | A union match arm ie : IdentityError tests and binds a value at a narrower member type. | [S11](../profiles/kaikai.md#source-s11) |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | absent | kaikai has no classes, so there is no implementation inheritance. | [S16](../profiles/kaikai.md#source-s16) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | absent | kaikai has no classes, so there is no implementation inheritance. | [S16](../profiles/kaikai.md#source-s16) |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Types and functions take bracketed type parameters (Option[a], Result[a, e], fn twice[a]). | [S8](../profiles/kaikai.md#source-s8), [S12](../profiles/kaikai.md#source-s12) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Types and functions take bracketed type parameters (Option[a], Result[a, e], fn twice[a]). | [S8](../profiles/kaikai.md#source-s8), [S12](../profiles/kaikai.md#source-s12) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | partial | let types are inferred; parameter types are mandatory and public return types required. | [S9](../profiles/kaikai.md#source-s9), [S12](../profiles/kaikai.md#source-s12) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | [T: Show + Eq] bounds per type parameter; bounds document requirements but do not pass on to called functions. | [S15](../profiles/kaikai.md#source-s15) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | language | Generic calls are monomorphized to the concrete type, which also fixes the protocol impl. | [S15](../profiles/kaikai.md#source-s15) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | language | Two records with identical fields are distinct types. | [S10](../profiles/kaikai.md#source-s10) |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | language | A type whose right-hand names are existing types forms a union, and member values fit by implicit upcast; primitive unions are not shown. | [S11](../profiles/kaikai.md#source-s11) |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | standard_library | Option[a] = None \| Some(a) replaces null. | [S8](../profiles/kaikai.md#source-s8) |
| [F16.flow_narrowing](../detail-features/f16.md#f16flow_narrowing) Flow sensitive narrowing | partial | Type-test match arms narrow a union value; flow-sensitive narrowing after conditions is not described. | [S11](../profiles/kaikai.md#source-s11) |
| [F16.gradual_typing](../detail-features/f16.md#f16gradual_typing) Gradual typing boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.row_polymorphism](../detail-features/f16.md#f16row_polymorphism) Row polymorphism | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F17

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | absent | protocol Functor[F[_]] does not parse; protocol type parameters are first-order. | [S15](../profiles/kaikai.md#source-s15) |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | language | type NonNeg = Int where self >= 0 checks literals statically and other values at run time wherever they enter the type, panicking on violation; predicates are scalar-scoped and not enforced inside generic types. | [S16](../profiles/kaikai.md#source-s16) |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | One file per module named by path; import supports selective {a, b} and aliased forms, items are used qualified, and contested bare names are errors. | [S14](../profiles/kaikai.md#source-s14) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | pub marks exports and declarations are private by default. | [S14](../profiles/kaikai.md#source-s14) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | One file per module named by path; import supports selective {a, b} and aliased forms, items are used qualified, and contested bare names are errors. | [S14](../profiles/kaikai.md#source-s14) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | absent | kaikai states it has no borrow checker and no lifetime annotations; safety rests on immutability, reference counting and per-fiber heaps. | [S5](../profiles/kaikai.md#source-s5), [S18](../profiles/kaikai.md#source-s18) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | absent | kaikai states it has no borrow checker and no lifetime annotations; safety rests on immutability, reference counting and per-fiber heaps. | [S5](../profiles/kaikai.md#source-s5), [S18](../profiles/kaikai.md#source-s18) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | absent | kaikai states it has no borrow checker and no lifetime annotations; safety rests on immutability, reference counting and per-fiber heaps. | [S5](../profiles/kaikai.md#source-s5), [S18](../profiles/kaikai.md#source-s18) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | language | Opt-in lexical arena blocks bulk-free chunks. Saturated counts bypass ordinary per-object release; teardown subtracts the arena live count. General escape safety not established. | [S5](../profiles/kaikai.md#source-s5), [S18](../profiles/kaikai.md#source-s18), [S41](../profiles/kaikai.md#source-s41), [S42](../profiles/kaikai.md#source-s42) |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | partial | Vec may reuse unique storage. S30 specifies physical cross-thread copies; S18's move description is not proof of zero-copy transfer. | [S10](../profiles/kaikai.md#source-s10), [S18](../profiles/kaikai.md#source-s18), [S30](../profiles/kaikai.md#source-s30) |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | partial | Fibers cannot hold pointers to the same object, while Array/Ref writes are observable through every alias and require Mutable. | [S10](../profiles/kaikai.md#source-s10), [S18](../profiles/kaikai.md#source-s18) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | partial | 0.207.0 opaque handles with drop sym invoke a C destructor on the last reference. Without it only the box is freed. This is not general scope destruction or an abort-cleanup guarantee. | [S25](../profiles/kaikai.md#source-s25), [S31](../profiles/kaikai.md#source-s31) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | language | A handler finally { } clause runs when the scope unwinds on normal return, abandoned resume or cooperative cancellation, but not on panic. | [S17](../profiles/kaikai.md#source-s17) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | partial | panic aborts the process without unwinding, so finally does not run; Process.exit also skips stdio flushing and Cancel handlers. | [S17](../profiles/kaikai.md#source-s17), [S22](../profiles/kaikai.md#source-s22) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | language | Cancellation delivers Cancel.raise() at a yield point; finally clauses and user Cancel handlers run before unwinding continues. | [S17](../profiles/kaikai.md#source-s17), [S18](../profiles/kaikai.md#source-s18) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | absent | kaikai states it has no garbage collector; memory uses Perceus reference counting. | [S5](../profiles/kaikai.md#source-s5), [S18](../profiles/kaikai.md#source-s18) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | language | Perceus inserts decrements at last use, frees at zero and reuses same-shaped memory in place; counting is per fiber without synchronization. No retention/cycle audit. Corrected 2026-10-12 from partial. | [S1](../profiles/kaikai.md#source-s1), [S5](../profiles/kaikai.md#source-s5), [S18](../profiles/kaikai.md#source-s18) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | unknown | Neither last-use decrements nor bulk freeing a scoped arena establish recovery of arbitrary unreachable strong cycles. | [S18](../profiles/kaikai.md#source-s18), [S39](../profiles/kaikai.md#source-s39), [S42](../profiles/kaikai.md#source-s42) |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | partial | extern "C" type records cross as C structs with fixed-width or nested extern fields; unions, bitfields and non-fixed-width fields are rejected. | [S21](../profiles/kaikai.md#source-s21) |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | language | extern "C" fn declarations (optionally renamed) with exact C widths; callers carry the Ffi effect; [native] in kai.toml declares sources and libs. | [S21](../profiles/kaikai.md#source-s21), [S22](../profiles/kaikai.md#source-s22) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | partial | 0.207.0 supports top-level extern C function exports passed to function-typed imports or called by symbol, superseding S21. Closures are excluded; retained callback lifetimes unverified. | [S21](../profiles/kaikai.md#source-s21), [S25](../profiles/kaikai.md#source-s25), [S31](../profiles/kaikai.md#source-s31) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | partial | The Ffi effect marks every caller of C code; there is no separate unsafe keyword and the compiler cannot verify C behaviour. | [S21](../profiles/kaikai.md#source-s21), [S22](../profiles/kaikai.md#source-s22) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | standard_library | Core Option[a] = None \| Some(a) and Result[a, e] = Ok(a) \| Err(e), implicitly imported. | [S8](../profiles/kaikai.md#source-s8), [S14](../profiles/kaikai.md#source-s14) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | standard_library | Core Option[a] = None \| Some(a) and Result[a, e] = Ok(a) \| Err(e), implicitly imported. | [S8](../profiles/kaikai.md#source-s8), [S14](../profiles/kaikai.md#source-s14) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | absent | The book states invisible exceptions do not exist; non-local control uses declared effects, and there is no stdlib Fail effect. | [S8](../profiles/kaikai.md#source-s8), [S22](../profiles/kaikai.md#source-s22) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | language | Postfix ! unwraps Some/Ok and returns None/Err from the current function; whether it converts error types is not stated. | [S8](../profiles/kaikai.md#source-s8) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | language | panic aborts the process (failed contracts or refinements, reached holes, todo!) separately from Result values. | [S16](../profiles/kaikai.md#source-s16), [S17](../profiles/kaikai.md#source-s17), [S20](../profiles/kaikai.md#source-s20) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | language | requires/ensures (result names the return value) are proved by a small interval evaluator where cheap and otherwise compiled as runtime asserts that stay on in --release; violations panic. | [S16](../profiles/kaikai.md#source-s16) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | language | Closed rows are checked; handlers support one-shot resume, not multi-shot per 0.207.0 (contrary to S17). Spawned children do not inherit parent handlers. No complete solver/runtime audit. | [S1](../profiles/kaikai.md#source-s1), [S3](../profiles/kaikai.md#source-s3), [S17](../profiles/kaikai.md#source-s17), [S29](../profiles/kaikai.md#source-s29), [S30](../profiles/kaikai.md#source-s30), [S35](../profiles/kaikai.md#source-s35) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | language | Explicit row variables propagate callback effects, including open rows such as Io + e. Row aliases stay closed; an effect operation cannot quantify over its own row variable. | [S17](../profiles/kaikai.md#source-s17), [S29](../profiles/kaikai.md#source-s29) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | language | Closed rows are checked; handlers support one-shot resume, not multi-shot per 0.207.0 (contrary to S17). Spawned children do not inherit parent handlers. No complete solver/runtime audit. | [S1](../profiles/kaikai.md#source-s1), [S3](../profiles/kaikai.md#source-s3), [S17](../profiles/kaikai.md#source-s17), [S29](../profiles/kaikai.md#source-s29), [S30](../profiles/kaikai.md#source-s30), [S35](../profiles/kaikai.md#source-s35) |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | partial | Named handler instances are second-class capability values that can be passed down but not stored, returned or captured past their handle; default handlers still supply stdlib effects. | [S17](../profiles/kaikai.md#source-s17) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | language | An empty row is pure. Named pure callbacks generalize at use, but bodies are still checked. Local State and nonescaping local array writes can be masked; this is not a guarantee of no internal mutation. | [S8](../profiles/kaikai.md#source-s8), [S17](../profiles/kaikai.md#source-s17), [S29](../profiles/kaikai.md#source-s29), [S35](../profiles/kaikai.md#source-s35) |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | absent | The concurrency chapter states there is no async fn, no Future and no function colouring. | [S18](../profiles/kaikai.md#source-s18) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | partial | spawn returns a Fiber[T] awaited with spawn.await, but it is not a movable value outside its nursery. | [S18](../profiles/kaikai.md#source-s18) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | language | Nurseries join every child at the closing brace; cancellation is cooperative at explicit yield points and a crashed child cancels its siblings. Brand tracking for opaque flows may only warn [S3]. Corrected 2026-10-12 from partial. | [S3](../profiles/kaikai.md#source-s3), [S18](../profiles/kaikai.md#source-s18) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | language | Nurseries join every child at the closing brace; cancellation is cooperative at explicit yield points and a crashed child cancels its siblings. Brand tracking for opaque flows may only warn [S3]. Corrected 2026-10-12 from partial. | [S3](../profiles/kaikai.md#source-s3), [S18](../profiles/kaikai.md#source-s18) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | partial | No built-in timeout: the book leaves with_timeout as an exercise over select and a sleeping fiber; actors have receive_timeout. Example wrappers carry non-typechecking caveats [S3]; cancellation is not preemption. | [S3](../profiles/kaikai.md#source-s3), [S18](../profiles/kaikai.md#source-s18), [S19](../profiles/kaikai.md#source-s19) |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | partial | Spawn starts with fresh evidence. A Clock override around a nursery does not cross; children get runtime defaults, not user handlers. Fiber-local effects rebind; Kaikai-written root defaults do not transfer. | [S3](../profiles/kaikai.md#source-s3), [S18](../profiles/kaikai.md#source-s18), [S19](../profiles/kaikai.md#source-s19), [S30](../profiles/kaikai.md#source-s30) |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | language | Fibers and effect handlers with kept resume values give independently suspended computations. | [S17](../profiles/kaikai.md#source-s17), [S18](../profiles/kaikai.md#source-s18) |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | standard_library | Bounded actor mailboxes can suspend a sender at a cancellation point, evict the oldest or drop the new message. Neither drop policy notifies the sender. | [S19](../profiles/kaikai.md#source-s19), [S46](../profiles/kaikai.md#source-s46), [S47](../profiles/kaikai.md#source-s47) |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | partial | Fibers run on OS threads under an M:N scheduler, but programs get no shared-memory threads. | [S18](../profiles/kaikai.md#source-s18) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | standard_library | Actor[Msg] effect with typed Pid mailboxes, spawn_actor/with_mailbox, send and receive. | [S19](../profiles/kaikai.md#source-s19) |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | language | The 0.207.0 reference explicitly describes physically copying a message or thunk across threads. Do not infer zero-copy transfer from the book’s move language; race freedom is not independently established. | [S3](../profiles/kaikai.md#source-s3), [S18](../profiles/kaikai.md#source-s18), [S30](../profiles/kaikai.md#source-s30) |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | language | Fibers share no memory, so races are prevented by construction according to the book; not independently verified. | [S18](../profiles/kaikai.md#source-s18) |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F27

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F27.supervision](../detail-features/f27.md#f27supervision) Supervision trees | partial | Links, monitors and trap-exit support user supervision. S45 puts configurable restart trees in ahu rather than the standard actor primitive; implementation not verified. | [S19](../profiles/kaikai.md#source-s19), [S45](../profiles/kaikai.md#source-s45), [S46](../profiles/kaikai.md#source-s46) |
| [F27.restart_policy](../detail-features/f27.md#f27restart_policy) Bounded restart policies | unknown | The design names a separate ahu layer for restart policy but does not establish its actual rate limits, escalation and shutdown behavior. | [S45](../profiles/kaikai.md#source-s45), [S46](../profiles/kaikai.md#source-s46) |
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
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | language | Record derivation includes Show/Eq/Ord/Hash/Serialize. Unlike the earlier book, 0.207.0 describes Json derivation for both records and tagged sums, with runtime helpers for variant errors. | [S7](../profiles/kaikai.md#source-s7), [S15](../profiles/kaikai.md#source-s15), [S45](../profiles/kaikai.md#source-s45), [S51](../profiles/kaikai.md#source-s51) |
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
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | language | ?name shares a type within a declaration. Expression suggestions distinguish missing effects; pattern holes report one prior-arm witness, [] for none or null if unknown/inapplicable. Warn then panic if reached unless strict mode. | [S2](../profiles/kaikai.md#source-s2), [S20](../profiles/kaikai.md#source-s20), [S26](../profiles/kaikai.md#source-s26) |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | File effect with whole-file read/write and chunked handle I/O whose capabilities are part of the handle type. | [S22](../profiles/kaikai.md#source-s22) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | standard_library | Process effect starts, waits, kills and exits, with piped I/O and process groups; kill reaches only the direct child. | [S22](../profiles/kaikai.md#source-s22) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | standard_library | NetTcp, NetUnix, NetUdp and NetDns effects for connections, listeners, datagrams and resolution over byte arrays. | [S22](../profiles/kaikai.md#source-s22) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | standard_library | net.http issues plaintext HTTP/1.1 requests over NetTcp and returns status, headers and a buffered body. It opens a fresh connection per request and rejects https. | [S48](../profiles/kaikai.md#source-s48) |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | standard_library | JSON binding supports records and sums. Extra record keys are ignored, but an unrecognized sum tag produces a located error. | [S14](../profiles/kaikai.md#source-s14), [S15](../profiles/kaikai.md#source-s15), [S45](../profiles/kaikai.md#source-s45), [S51](../profiles/kaikai.md#source-s51) |
| [F30.database](../detail-features/f30.md#f30database) Database access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | standard_library | Clock distinguishes wall_now (can jump) from monotonic_now and sleep_ns parks the fiber. | [S22](../profiles/kaikai.md#source-s22) |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | standard_library | Random is a PRNG not for cryptography; SecureRandom draws from the OS CSPRNG and is kept separate so test stubs cannot weaken it. | [S22](../profiles/kaikai.md#source-s22) |
| [F30.cryptography](../detail-features/f30.md#f30cryptography) Cryptographic primitives | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.configuration](../detail-features/f30.md#f30configuration) Configuration and environment | partial | Env effect exposes command-line arguments and environment variables; no option parser or typed validation is described. | [S22](../profiles/kaikai.md#source-s22) |
| [F30.logging](../detail-features/f30.md#f30logging) Logging and tracing | standard_library | Log effect with leveled output to stderr by default and Trace with no default handler. | [S22](../profiles/kaikai.md#source-s22) |
| [F30.serialization](../detail-features/f30.md#f30serialization) Structured serialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.buffered_io](../detail-features/f30.md#f30buffered_io) Buffered stream IO | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.paths](../detail-features/f30.md#f30paths) Path manipulation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.directory_walk](../detail-features/f30.md#f30directory_walk) Directory traversal | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.temporary_files](../detail-features/f30.md#f30temporary_files) Temporary files and directories | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.atomic_file_replace](../detail-features/f30.md#f30atomic_file_replace) Atomic file replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.file_watching](../detail-features/f30.md#f30file_watching) File change notifications | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.cli_arguments](../detail-features/f30.md#f30cli_arguments) Command line parsing | partial | Env effect exposes command-line arguments and environment variables; no option parser or typed validation is described. | [S22](../profiles/kaikai.md#source-s22) |
| [F30.subprocess_pipes](../detail-features/f30.md#f30subprocess_pipes) Subprocess streams and lifecycle | standard_library | Process effect starts, waits, kills and exits, with piped I/O and process groups; kill reaches only the direct child. | [S22](../profiles/kaikai.md#source-s22) |
| [F30.tcp](../detail-features/f30.md#f30tcp) TCP connections and listeners | standard_library | NetTcp, NetUnix, NetUdp and NetDns effects for connections, listeners, datagrams and resolution over byte arrays. | [S22](../profiles/kaikai.md#source-s22) |
| [F30.udp](../detail-features/f30.md#f30udp) UDP datagrams | standard_library | NetTcp, NetUnix, NetUdp and NetDns effects for connections, listeners, datagrams and resolution over byte arrays. | [S22](../profiles/kaikai.md#source-s22) |
| [F30.dns](../detail-features/f30.md#f30dns) Name resolution | standard_library | NetTcp, NetUnix, NetUdp and NetDns effects for connections, listeners, datagrams and resolution over byte arrays. | [S22](../profiles/kaikai.md#source-s22) |
| [F30.url_processing](../detail-features/f30.md#f30url_processing) URL parsing and encoding | standard_library | net.url handles RFC 3986 references, retaining encoded components and supporting resolution. Not WHATWG; the HTTP module has a different parser. | [S45](../profiles/kaikai.md#source-s45), [S48](../profiles/kaikai.md#source-s48), [S49](../profiles/kaikai.md#source-s49) |
| [F30.tls](../detail-features/f30.md#f30tls) TLS connections | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_client](../detail-features/f30.md#f30http_client) HTTP requests | standard_library | net.http issues plaintext HTTP/1.1 requests over NetTcp and returns status, headers and a buffered body. It opens a fresh connection per request and rejects https. | [S48](../profiles/kaikai.md#source-s48) |
| [F30.http_server](../detail-features/f30.md#f30http_server) HTTP serving | partial | read_request accepts a connection and a byte cap. These request helpers do not establish routing or a production server. | [S48](../profiles/kaikai.md#source-s48) |
| [F30.http_streaming](../detail-features/f30.md#f30http_streaming) HTTP body streaming | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_pooling](../detail-features/f30.md#f30http_pooling) HTTP connection reuse | partial | net.http request opens and closes its own connection. Pooling is assigned to ahu as policy, not established here. | [S45](../profiles/kaikai.md#source-s45), [S48](../profiles/kaikai.md#source-s48) |
| [F30.http_timeouts](../detail-features/f30.md#f30http_timeouts) HTTP deadlines and cancellation | partial | The socket API has timed receives, but http_exchange uses untimed reads. A Cancel effect cannot interrupt the documented blocking syscall; a total HTTP deadline remains unestablished. | [S48](../profiles/kaikai.md#source-s48), [S50](../profiles/kaikai.md#source-s50) |
| [F30.http_redirects](../detail-features/f30.md#f30http_redirects) HTTP redirect policy | standard_library | request is single-hop. follow caps hops, rewrites selected POSTs and filters known credentials on origin changes. Custom secret headers and destination authorization remain caller concerns. | [S48](../profiles/kaikai.md#source-s48) |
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
| [F30.monotonic_clock](../detail-features/f30.md#f30monotonic_clock) Monotonic elapsed time | standard_library | Clock distinguishes wall_now (can jump) from monotonic_now and sleep_ns parks the fiber. | [S22](../profiles/kaikai.md#source-s22) |
| [F30.calendar_timezones](../detail-features/f30.md#f30calendar_timezones) Calendar and time zone conversion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.secure_random](../detail-features/f30.md#f30secure_random) Cryptographic random bytes | standard_library | Random is a PRNG not for cryptography; SecureRandom draws from the OS CSPRNG and is kept separate so test stubs cannot weaken it. | [S22](../profiles/kaikai.md#source-s22) |
| [F30.hashing](../detail-features/f30.md#f30hashing) Checksums and cryptographic digests | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.metrics](../detail-features/f30.md#f30metrics) Metrics instrumentation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F31

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | kai add and fetch support Git or path sources. Diamond resolution uses lexical maximum ref, not semantic version ordering. No central registry. The pinned README and package reference agree. | [S14](../profiles/kaikai.md#source-s14), [S21](../profiles/kaikai.md#source-s21), [S32](../profiles/kaikai.md#source-s32), [S33](../profiles/kaikai.md#source-s33) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | tooling | kai.lock stores the resolved SHA per Git dependency, not local paths. kai update refreshes resolution. | [S14](../profiles/kaikai.md#source-s14), [S32](../profiles/kaikai.md#source-s32) |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | absent | The resolver explicitly defers shared-lock multi-package workspaces. Relative path dependencies do not provide that mode. | [S32](../profiles/kaikai.md#source-s32) |
| [F31.reproducible_build](../detail-features/f31.md#f31reproducible_build) Reproducible build support | partial | Git SHAs and editions do not pin local paths, native inputs or compiler selection. An offline compiler bootstrap is not an offline or reproducible dependency build. | [S14](../profiles/kaikai.md#source-s14), [S21](../profiles/kaikai.md#source-s21), [S32](../profiles/kaikai.md#source-s32), [S34](../profiles/kaikai.md#source-s34) |
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | partial | A Git commit identifies source in the cache, not publisher trust. The package reference defers separate SHA-256 checking of the cloned tree; no signature verification established. | [S32](../profiles/kaikai.md#source-s32) |
| [F31.offline_build](../detail-features/f31.md#f31offline_build) Offline builds | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.vulnerability_audit](../detail-features/f31.md#f31vulnerability_audit) Dependency vulnerability auditing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.build_sandbox](../detail-features/f31.md#f31build_sandbox) Build sandboxing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F32

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | tooling | kai fmt is the canonical formatter with width configurable by flag or kai.toml. | [S21](../profiles/kaikai.md#source-s21) |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | tooling | kai lint is opt-in and warning-only. | [S21](../profiles/kaikai.md#source-s21) |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | tooling | kai test runs test blocks, discovers *_test.kai files and emits NDJSON with --json; files run sequentially. | [S13](../profiles/kaikai.md#source-s13), [S21](../profiles/kaikai.md#source-s21) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | partial | check blocks run 100 generated inputs by default and print the failing value; shrinking is not described. | [S13](../profiles/kaikai.md#source-s13) |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | tooling | --debug builds at -O0 with DWARF so lldb/gdb can break on .kai lines. | [S21](../profiles/kaikai.md#source-s21) |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | tooling | kai lsp provides hover types, goto-definition, symbols, completion, signature help and live diagnostics. | [S21](../profiles/kaikai.md#source-s21) |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | tooling | --holes-json separates candidates_needing_effects, with remaining for pattern witnesses. The sample omits remaining although the validator requires it. --diags-json and --effects-json are separate; version stability unverified. | [S2](../profiles/kaikai.md#source-s2), [S21](../profiles/kaikai.md#source-s21), [S26](../profiles/kaikai.md#source-s26), [S27](../profiles/kaikai.md#source-s27) |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | tooling | In-process libLLVM when built in; C backend via cc also serves as fallback. Stage 2 can use an earlier release or frozen seed. Neither bootstrap nor backend parity tested. | [S1](../profiles/kaikai.md#source-s1), [S21](../profiles/kaikai.md#source-s21), [S33](../profiles/kaikai.md#source-s33), [S34](../profiles/kaikai.md#source-s34) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | partial | Binaries are essentially static, depending only on the system libc. | [S21](../profiles/kaikai.md#source-s21) |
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
| [F34.bounded_context](../detail-features/f34.md#f34bounded_context) Bounded semantic context | partial | Local-first scope and opt-in expansion. One application deep; excludes private foreign names and unchanged self-calls. Open rows admit any effect. No hard total token bound or authority guarantee. | [S2](../profiles/kaikai.md#source-s2), [S20](../profiles/kaikai.md#source-s20), [S26](../profiles/kaikai.md#source-s26) |
| [F34.authority_separation](../detail-features/f34.md#f34authority_separation) Agent authority separation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.replayable_evidence](../detail-features/f34.md#f34replayable_evidence) Replayable change evidence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.freshness_checks](../detail-features/f34.md#f34freshness_checks) Stale evidence rejection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.provider_independence](../detail-features/f34.md#f34provider_independence) Provider independent agent interfaces | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.ai_task_evaluation](../detail-features/f34.md#f34ai_task_evaluation) Executed AI task evaluations | partial | Pinned report retains two small null/negative April–May comparisons with confounded tool use. No 0.207.0 agent trial or general advantage established. | [S4](../profiles/kaikai.md#source-s4), [S28](../profiles/kaikai.md#source-s28) |
| [F34.recovery](../detail-features/f34.md#f34recovery) Recoverable agent tool state | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
