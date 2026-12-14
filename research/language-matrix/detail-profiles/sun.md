# Sun detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/sun.md) · [Detail owner](../details/sun.json)

Reviewed: 2026-12-14 UTC. Scope: S1-S28: rolling documentation and repository inspected 2026-10-05/12, including namo_complete's older fda0b191180f report. S29 onward: targeted 2026-12-14 source check at namo-robotics/sun e92b06ee277a87f64250d2aa8d500a4c1de399a0; where the accounts differ the pinned notes supersede October. Unrevisited cells remain dated, not validated for this commit. No Sun execution.

Initially 21 exact subfeatures screened from cited sections. All omitted questions remain unreviewed unknowns, not investigated negatives. Documentary availability is not local execution, full Sun safety qualification or ANVL support. 2026-10-12 check: rechecked all 17 existing claims against re-read S1-S6 (no support changes; notes of F19.copy_semantics, F20.destructors, F04.slice and F32.test_runner extended with S9/S14/S17/S18 conflicts and detail); added 129 questions (33 in F03/F04/F07/F12/F15/F23/F24) from record sources S9-S27; no execution. 2026-12-14: targeted source corrections on errors, captures, interfaces, arenas and cleanup. Pinned upstream tests were read, not run. No claim of parity across targets. The completed broad review also checked ABI validation, specialization scope, build inputs, editor freshness and library boundaries. Unrevisited answers retain their original dates.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | var declares reassignable variables (explicit type annotations required by the overview prose). | [S8](../profiles/sun.md#source-s8) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | const values are never assigned or changed in place but may be read, borrowed with const ref and moved. | [S8](../profiles/sun.md#source-s8) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | partial | const covers both compile-time integer constants usable as array sizes and startup-initialized values that cannot size arrays. | [S8](../profiles/sun.md#source-s8), [S9](../profiles/sun.md#source-s9) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | if/else if/else with parenthesized conditions and match as expression or statement. | [S11](../profiles/sun.md#source-s11), [S12](../profiles/sun.md#source-s12) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | function declarations with parameters and return types; no implicit returns, so return is required on every path and may occur inside branches and loops. | [S10](../profiles/sun.md#source-s10), [S11](../profiles/sun.md#source-s11) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | function declarations with parameters and return types; no implicit returns, so return is required on every path and may occur inside branches and loops. | [S10](../profiles/sun.md#source-s10), [S11](../profiles/sun.md#source-s11) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Named functions can call themselves; lambdas recurse through the variable they are assigned to. | [S10](../profiles/sun.md#source-s10) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | while, C-style for(init; cond; step) with an explicit condition, for(;;), and break/continue affecting only the innermost loop. | [S11](../profiles/sun.md#source-s11) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | while, C-style for(init; cond; step) with an explicit condition, for(;;), and break/continue affecting only the innermost loop. | [S11](../profiles/sun.md#source-s11) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | for-in over IIterator/IIterable; next returns Option<T> and the loop ends at None. | [S11](../profiles/sun.md#source-s11) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | while, C-style for(init; cond; step) with an explicit condition, for(;;), and break/continue affecting only the innermost loop. | [S11](../profiles/sun.md#source-s11) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | while, C-style for(init; cond; step) with an explicit condition, for(;;), and break/continue affecting only the innermost loop. | [S11](../profiles/sun.md#source-s11) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | while, C-style for(init; cond; step) with an explicit condition, for(;;), and break/continue affecting only the innermost loop. | [S11](../profiles/sun.md#source-s11) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | absent | The control-flow comparison table marks labeled break 'Not yet' and loop expressions unsupported. | [S11](../profiles/sun.md#source-s11) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | absent | The control-flow comparison table marks labeled break 'Not yet' and loop expressions unsupported. | [S11](../profiles/sun.md#source-s11) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Classes declare named fields and are documented as value types; struct-literal construction initializes nested class fields. | [S14](../profiles/sun.md#source-s14) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | Payload-carrying enum variants form tagged unions; payloads are accessed only by match destructuring. | [S13](../profiles/sun.md#source-s13) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | Payload-free enums are integer-backed (default i32, optional storage type) with optional explicit discriminants and ==/!=. | [S13](../profiles/sun.md#source-s13) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | partial | match destructures enum payloads into fresh immutable bindings; nested destructuring is planned and no tuple/record destructuring is documented. | [S12](../profiles/sun.md#source-s12), [S13](../profiles/sun.md#source-s13) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | match over literals, enum variants with payload bindings, typed bindings and _; first matching arm runs with no fallthrough. | [S12](../profiles/sun.md#source-s12) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | partial | Enum matches must cover every variant or use _; integer matches without a wildcard fall through silently; unreachable arms warn. | [S12](../profiles/sun.md#source-s12), [S13](../profiles/sun.md#source-s13) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | absent | Match guards are listed as planned, not supported. | [S12](../profiles/sun.md#source-s12) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | partial | Recursive payloads without indirection are rejected; payload types may include pointers. A complete recursive example is not shown. | [S13](../profiles/sun.md#source-s13) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | language | array<T, N> is inline and owned, its size is part of the type, and passing or assigning it moves it. | [S9](../profiles/sun.md#source-s9) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | Vec<T> push/pop/get/set/reserve/capacity and bracket indexing; growth and invalidation contracts are not stated. | [S19](../profiles/sun.md#source-s19) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | partial | Unsized array<T> views of sized arrays behind ref, StringView s[0:5] and MatrixView share storage; owners must stay live and MatrixView owns shape/stride metadata. Run-time bounds/boundary checks are not established. | [S5](../profiles/sun.md#source-s5), [S9](../profiles/sun.md#source-s9), [S19](../profiles/sun.md#source-s19) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | standard_library | Matrix<T> allocator/shape interface and contiguous heap elements documented. | [S5](../profiles/sun.md#source-s5) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | Map<K, V> uses open addressing with linear probing, i32/i64/String keys, and grows past 70% load. | [S19](../profiles/sun.md#source-s19) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.set](../detail-features/f04.md#f04set) Sets | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | partial | Fixed-array access has no runtime bounds check; checked SIMD load/store throws IndexOutOfBoundsError and a rejected store leaves the buffer unchanged. | [S33](../profiles/sun.md#source-s33), [S34](../profiles/sun.md#source-s34) |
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
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | partial | Byte literals are u8 and cannot mix with char; ByteSlice/MutableByteSlice and String.bytes exist, but no separate byte-string type is documented. | [S9](../profiles/sun.md#source-s9), [S19](../profiles/sun.md#source-s19) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | standard_library | String is UTF-8 and byte-indexed; invalid UTF-8 bytes decode as U+FFFD and advance one byte; char is one Unicode scalar. | [S9](../profiles/sun.md#source-s9), [S19](../profiles/sun.md#source-s19) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | standard_library | iterate_chars()/Chars traverse a String as Unicode scalar values. | [S9](../profiles/sun.md#source-s9), [S19](../profiles/sun.md#source-s19) |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | language | Backtick strings interpolate expressions with ${...}. | [S19](../profiles/sun.md#source-s19) |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | partial | Print functions format numbers in stack buffers and floats via String.append_f64; width/precision formatting is not documented; time formatting is strftime-style. | [S19](../profiles/sun.md#source-s19) |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | standard_library | Byte-order helpers to/from big- and little-endian 16/32/64-bit values; packed_class for wire layouts. | [S8](../profiles/sun.md#source-s8), [S19](../profiles/sun.md#source-s19) |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | partial | String indexing and StringView ranges use byte offsets; UTF-8 boundary checking is not stated. | [S9](../profiles/sun.md#source-s9), [S19](../profiles/sun.md#source-s19) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | standard_library | find(char) returns a byte index or None; find/rfind/contains/starts_with/ends_with on String. | [S9](../profiles/sun.md#source-s9), [S19](../profiles/sun.md#source-s19) |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | standard_library | split, split_nonempty, split_whitespace and a free join function. | [S19](../profiles/sun.md#source-s19) |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | standard_library | parse_i64/parse_f64, checked safe_convert<T> and unchecked _convert; literal suffixes never narrow. | [S9](../profiles/sun.md#source-s9), [S19](../profiles/sun.md#source-s19), [S21](../profiles/sun.md#source-s21) |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | i8, i16, i32, i64 and u8, u16, u32, u64; untyped integer literals default to i32. | [S8](../profiles/sun.md#source-s8), [S9](../profiles/sun.md#source-s9) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | language | i8, i16, i32, i64 and u8, u16, u32, u64; untyped integer literals default to i32. | [S8](../profiles/sun.md#source-s8), [S9](../profiles/sun.md#source-s9) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | partial | Integer / and % abort on zero or signed MIN/-1, including inside unsafe. std.checked_div and std.checked_rem return the promoted integer or throw ArithmeticError, not the October Result form. No general overflow checking established. | [S33](../profiles/sun.md#source-s33) |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | language | Integer +, - and * wrap at the integer width. | [S9](../profiles/sun.md#source-s9) |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | standard_library | BigUint arbitrary-precision unsigned integers with add/sub/mul/divmod_small, shifts and decimal parse/print; no signed big integer documented. | [S19](../profiles/sun.md#source-s19) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | f32 and f64; untyped float literals default to f64; NaN/exception rules are not documented. | [S8](../profiles/sun.md#source-s8), [S9](../profiles/sun.md#source-s9) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | standard_library | std.simd F32x4/F32x8 with fma/mul_add and checked load/store; LLVM chooses instructions with no runtime CPU dispatch; no f64 vectors, masks, shuffles or reductions. | [S25](../profiles/sun.md#source-s25) |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | language | Shift counts are masked with width - 1 and shifts do not abort; signed right-shift semantics are not stated. | [S9](../profiles/sun.md#source-s9) |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Non-null environment-free function pointers (function (i32) i32) can be stored, passed and returned; lambdas do not convert to them. | [S10](../profiles/sun.md#source-s10) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | (x: i32) => i32 { ... } literals assigned to a variable or used immediately. | [S10](../profiles/sun.md#source-s10) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Scalars copy implicitly; [ref x] and [const ref x] borrow. Explicit [x] can move a compound into the environment despite reference-only wording on the functions page. | [S36](../profiles/sun.md#source-s36), [S37](../profiles/sun.md#source-s37), [S49](../profiles/sun.md#source-s49) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | [ref x] mutates the original under an exclusive borrow; an explicitly owned compound may be mutated in the closure. Implicit scalar captures are read-only. | [S36](../profiles/sun.md#source-s36), [S37](../profiles/sun.md#source-s37), [S49](../profiles/sun.md#source-s49) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | partial | Environment-free lambdas differ from capture lists and bound methods that depend on a frame. Named lifetimes constrain stored callbacks; paired valid and escaping examples are present upstream. | [S38](../profiles/sun.md#source-s38), [S39](../profiles/sun.md#source-s39), [S49](../profiles/sun.md#source-s49) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Functions take and return function pointers or lambdas (apply, choose, makeAdder examples). | [S10](../profiles/sun.md#source-s10) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | language | IIterator<T, Container>.next(ref Container) returns Option<T>; IIterable connects collections to for-in; class-implemented IIterable is static-only. | [S11](../profiles/sun.md#source-s11), [S19](../profiles/sun.md#source-s19) |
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
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | partial | Generic trailing parameter packs (args...) are monomorphized per argument tuple and cannot be indexed or measured; C-style ... is allowed only on extern declarations. | [S16](../profiles/sun.md#source-s16), [S20](../profiles/sun.md#source-s20) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | language | class declarations with fields, init, methods and deinit. | [S14](../profiles/sun.md#source-s14) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | init can declare throws. Callers catch the failure or propagate it; construction no longer uses October's prefix try. | [S29](../profiles/sun.md#source-s29), [S31](../profiles/sun.md#source-s31), [S35](../profiles/sun.md#source-s35) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | Fields and methods are private by default and exported with public; privacy is module-scoped. | [S4](../profiles/sun.md#source-s4), [S14](../profiles/sun.md#source-s14) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | partial | A class has value storage, but passing an owning instance by value moves it rather than creating an independent copy. | [S35](../profiles/sun.md#source-s35), [S36](../profiles/sun.md#source-s36) |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | language | Classes contain class-typed fields initialized by nested literals. | [S14](../profiles/sun.md#source-s14) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | method declarations access this; free functions use function. | [S10](../profiles/sun.md#source-s10), [S14](../profiles/sun.md#source-s14) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | language | partial class adds methods to a class declared elsewhere but cannot add fields or init. | [S14](../profiles/sun.md#source-s14) |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | partial | __add__ and __multiply__ overload + and *; other arithmetic operators are not overloadable yet. | [S14](../profiles/sun.md#source-s14) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | language | Functions may be overloaded (e.g. print/assert_eq per primitive type); a bare overloaded name needs an expected function-pointer type. | [S10](../profiles/sun.md#source-s10), [S19](../profiles/sun.md#source-s19) |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | language | Bracket syntax calls __index__/__setindex__; classes implement them to become indexable. | [S5](../profiles/sun.md#source-s5), [S14](../profiles/sun.md#source-s14) |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Interfaces declare bodyless required methods that implementing classes supply. | [S15](../profiles/sun.md#source-s15) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | language | Interface methods may carry bodies; class methods take precedence over every default. | [S15](../profiles/sun.md#source-s15) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | partial | Conflicting defaults need an explicit implementation. Parent resolution and rejection fixtures cover multiple parents, cycles and changed lifetime obligations; not a general coherence claim. | [S41](../profiles/sun.md#source-s41), [S42](../profiles/sun.md#source-s42), [S51](../profiles/sun.md#source-s51) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | Borrowed views and explicitly allocated owners both dispatch through interfaces. Generic methods are not assumed dispatchable. | [S41](../profiles/sun.md#source-s41), [S42](../profiles/sun.md#source-s42), [S43](../profiles/sun.md#source-s43) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | partial | Borrowed interface views coexist with explicit std.mem.create_interface owners. A heterogeneous vector and an owned upcast have fixtures; implicit construction is rejected. | [S41](../profiles/sun.md#source-s41), [S43](../profiles/sun.md#source-s43) |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | absent | Parent-to-child interface conversion is explicitly unsupported. | [S41](../profiles/sun.md#source-s41) |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | partial | Classes override defaults; children can inherit or override one parent's interface methods subject to lifetime and throws checks. No class implementation inheritance inferred. | [S41](../profiles/sun.md#source-s41), [S42](../profiles/sun.md#source-s42), [S51](../profiles/sun.md#source-s51) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Generic classes (Box<T>, Pair<A, B>), interfaces, enums and functions with angle-bracket type parameters. | [S13](../profiles/sun.md#source-s13), [S16](../profiles/sun.md#source-s16) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Generic classes (Box<T>, Pair<A, B>), interfaces, enums and functions with angle-bracket type parameters. | [S13](../profiles/sun.md#source-s13), [S16](../profiles/sun.md#source-s16) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | partial | Type arguments appearing in parameter types can be omitted at calls; var bindings require annotations while const examples omit them. | [S8](../profiles/sun.md#source-s8), [S16](../profiles/sun.md#source-s16) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Parameters may be bounded by builtin traits (_Numeric, _Integer, _Float) or interfaces, checked at use sites; unconstrained member access is an error. | [S16](../profiles/sun.md#source-s16), [S63](../profiles/sun.md#source-s63) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | partial | Builtin array<T, N> carries a compile-time size, but user generic value parameters (array<T, const N>) are only planned. | [S9](../profiles/sun.md#source-s9), [S23](../profiles/sun.md#source-s23), [S45](../profiles/sun.md#source-s45) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | language | Monomorphization prepares signatures then checks queued bodies in definition scope. Recognized compiled instances and repeated requests can reuse work. | [S61](../profiles/sun.md#source-s61), [S63](../profiles/sun.md#source-s63) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | language | Classes implement interfaces by explicit declaration, and an enum with u8 storage remains a distinct type from u8. | [S13](../profiles/sun.md#source-s13), [S15](../profiles/sun.md#source-s15) |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.intersection_types](../detail-features/f16.md#f16intersection_types) Intersection types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.nullability](../detail-features/f16.md#f16nullability) Checked nullability | standard_library | Absence uses Option<T> (e.g. char_of, find, _enum_from_int); raw allocation intrinsics may return null raw pointers. | [S9](../profiles/sun.md#source-s9), [S19](../profiles/sun.md#source-s19), [S21](../profiles/sun.md#source-s21) |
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
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | Dotted declarations define nested modules. A using directive applies within its file, function or module scope; loading libraries is separate. | [S52](../profiles/sun.md#source-s52) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | public is the only modifier; private items are reachable in the declaring module and its children. | [S52](../profiles/sun.md#source-s52) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | language | Dotted declarations define nested modules. A using directive applies within its file, function or module scope; loading libraries is separate. | [S52](../profiles/sun.md#source-s52) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | tooling | Moon imports are checked against target and required capabilities. Content identity is not ABI equivalence; different revisions can be compatible and a changed experimental fingerprint alone need not reject. | [S52](../profiles/sun.md#source-s52), [S53](../profiles/sun.md#source-s53), [S54](../profiles/sun.md#source-s54), [S55](../profiles/sun.md#source-s55) |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | partial | Dependency-build cycles are compilation errors; cycles among modules inside one program are not described. | [S4](../profiles/sun.md#source-s4) |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | language | Moved compound values are statically unusable until reassigned, giving at-most-once consumption. | [S2](../profiles/sun.md#source-s2) |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | language | Compound class/payload values move ownership; use after move is documented as rejected. Not locally executed. | [S2](../profiles/sun.md#source-s2) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | partial | Scoped shared/exclusive access and named lifetime relations constrain storage and escape. Paired callback fixtures support the detailed lifetime rules, not a blanket guarantee: borrowed scalars can still be assigned. | [S36](../profiles/sun.md#source-s36), [S38](../profiles/sun.md#source-s38) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | partial | Scoped shared/exclusive access and named lifetime relations constrain storage and escape. Paired callback fixtures support the detailed lifetime rules, not a blanket guarantee: borrowed scalars can still be assigned. | [S36](../profiles/sun.md#source-s36), [S38](../profiles/sun.md#source-s38) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | partial | Scoped shared/exclusive access and named lifetime relations constrain storage and escape. Paired callback fixtures support the detailed lifetime rules, not a blanket guarantee: borrowed scalars can still be assigned. | [S36](../profiles/sun.md#source-s36), [S38](../profiles/sun.md#source-s38) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | standard_library | ArenaAllocator has fixed capacity. Destruction drops objects but does not reclaim slots. Reset requires owner and view borrows to end, including those retained through a collection. | [S43](../profiles/sun.md#source-s43), [S44](../profiles/sun.md#source-s44) |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | partial | Primitives copy; assigning a compound or passing an owning class by value moves it. Explicit cloning and all foreign boundaries are outside this check. | [S35](../profiles/sun.md#source-s35), [S36](../profiles/sun.md#source-s36) |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | language | ref T parameters let the callee mutate the caller's value; there is no inout keyword or copy-back rule. | [S2](../profiles/sun.md#source-s2), [S10](../profiles/sun.md#source-s10) |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | partial | At most one mutable borrow or several const borrows; assigning a borrowed scalar remains legal and live borrows observe the new value; borrows do not follow pointers into C. | [S2](../profiles/sun.md#source-s2), [S20](../profiles/sun.md#source-s20) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | language | Scope cleanup and native unwind paths release owned objects. Owning interface upcast tests expect one concrete destructor; integer abort skips cleanup. | [S29](../profiles/sun.md#source-s29), [S32](../profiles/sun.md#source-s32), [S33](../profiles/sun.md#source-s33), [S43](../profiles/sun.md#source-s43) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | partial | Owned values and thread/lock guards clean up on described scope exits; blocking join and unspecified external aborts remain separate. | [S2](../profiles/sun.md#source-s2), [S3](../profiles/sun.md#source-s3) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | language | A destructor can catch B during the unwind of A without replacing A. If B escapes the destructor the process terminates. | [S29](../profiles/sun.md#source-s29) |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | standard_library | std.thread Shared<T> documents an atomic live-handle count, explicit clone and last-owner reclamation; cycles unreviewed. | [S3](../profiles/sun.md#source-s3), [S19](../profiles/sun.md#source-s19) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | language | raw_ptr<T> is non-owning and needs unsafe to dereference; intrinsics provide byte offsets, address-of and raw-to-ref conversion. | [S2](../profiles/sun.md#source-s2), [S9](../profiles/sun.md#source-s9), [S21](../profiles/sun.md#source-s21) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | language | packed_class removes padding; C-facing classes follow declaration order and natural padding with alignment metadata and compile-time _assert_c_layout checks. | [S8](../profiles/sun.md#source-s8), [S14](../profiles/sun.md#source-s14), [S20](../profiles/sun.md#source-s20) |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | language | extern "C" declarations (optionally renamed with as "symbol") and extern var globals; every call needs unsafe; x86-64 SysV and AArch64 AAPCS64 only. | [S20](../profiles/sun.md#source-s20) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | partial | Named module functions can be passed as C function pointers with exact signatures; lambdas and bound methods are rejected and registration is unsafe because C may retain the pointer. | [S20](../profiles/sun.md#source-s20) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | language | Atomic intrinsics for i32/i64/u64 with acquire loads, release stores and acquire-release read-modify-write plus fences; no relaxed or sequentially consistent orderings; std AtomicBool. | [S3](../profiles/sun.md#source-s3), [S19](../profiles/sun.md#source-s19), [S21](../profiles/sun.md#source-s21) |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | language | unsafe { } blocks (expressions) and unsafe methods mark raw-pointer, intrinsic and C operations; the borrow checker still runs inside. | [S2](../profiles/sun.md#source-s2), [S8](../profiles/sun.md#source-s8), [S20](../profiles/sun.md#source-s20) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | standard_library | std.Option<T> with Some/None, returned by lookups and conversions. | [S9](../profiles/sun.md#source-s9), [S13](../profiles/sun.md#source-s13), [S19](../profiles/sun.md#source-s19) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | partial | Payload enums can encode typed success and failure alternatives. The old built-in _Result API is not established at this pin, and prefix try is explicitly rejected. | [S29](../profiles/sun.md#source-s29), [S31](../profiles/sun.md#source-s31), [S48](../profiles/sun.md#source-s48) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | Throwing calls can unwind to a typed catch or catch-all. A first matching handler wins; rethrow retains the original exception. | [S29](../profiles/sun.md#source-s29), [S32](../profiles/sun.md#source-s32) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | partial | Calls are checked for a try block or throws declaration, not a declared set of individual exception families. | [S29](../profiles/sun.md#source-s29), [S30](../profiles/sun.md#source-s30) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | language | A throws declaration permits propagation. Inside a catch, throw; rethrows the original exception; prefix try is rejected. | [S29](../profiles/sun.md#source-s29), [S30](../profiles/sun.md#source-s30), [S31](../profiles/sun.md#source-s31) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | language | Invalid integer division and remainder abort without cleanup; checked library helpers throw recoverable ArithmeticError instead. | [S29](../profiles/sun.md#source-s29), [S33](../profiles/sun.md#source-s33) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | partial | throws constrains propagation in signatures and overriding; it is not a general effect set or a capability model. | [S29](../profiles/sun.md#source-s29), [S30](../profiles/sun.md#source-s30), [S42](../profiles/sun.md#source-s42) |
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
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | partial | Join on drop and frame restrictions for captured environments, including owned captures. A capture-free worker taking moved arguments has a positive field-storage fixture. Not a general cancellation or race-safety contract. | [S39](../profiles/sun.md#source-s39), [S40](../profiles/sun.md#source-s40), [S50](../profiles/sun.md#source-s50) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | std.thread spawn/Thread and Mutex; documented OS threads with 8MiB stacks and lock blocking. No empirical scaling or race proof. | [S3](../profiles/sun.md#source-s3) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | std.thread spawn/Thread and Mutex; documented OS threads with 8MiB stacks and lock blocking. No empirical scaling or race proof. | [S3](../profiles/sun.md#source-s3) |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | partial | Mutable captures are exclusive borrows, but unsynchronized writes to a shared module-level variable are documented as a data race and raw atomics place the burden on callers; no Send/Sync-style check is described. | [S3](../profiles/sun.md#source-s3), [S18](../profiles/sun.md#source-s18), [S21](../profiles/sun.md#source-s21) |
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
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | partial | Compile-time integer const names size arrays; integer / and % are rejected in file-scope initializers; _alignof is a compile-time constant. No general compile-time function evaluation is documented. | [S9](../profiles/sun.md#source-s9), [S21](../profiles/sun.md#source-s21) |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | absent | The overview states there are no macros. | [S1](../profiles/sun.md#source-s1), [S8](../profiles/sun.md#source-s8) |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | absent | The overview states there are no macros. | [S1](../profiles/sun.md#source-s1), [S8](../profiles/sun.md#source-s8) |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | absent | The overview states there are no macros. | [S1](../profiles/sun.md#source-s1), [S8](../profiles/sun.md#source-s8) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | language | _target_is checks OS/architecture at compile time and prunes dead branches; manifest target blocks and per-target config values select by OS or triple. | [S1](../profiles/sun.md#source-s1), [S21](../profiles/sun.md#source-s21) |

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
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | std.io File open/read/write/seek/sync/truncate/metadata and free functions such as read_to_string, rename_file, make_dir and read_dir. | [S19](../profiles/sun.md#source-s19) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | standard_library | Command with arg/stdin/stdout/stderr/start/status/output and Child wait/kill/write_stdin/take_stdout/collect; raw POSIX fork/exec also exist. Pipe buffering limits are not stated; application feedback reports blocked-pipe freezes. | [S7](../profiles/sun.md#source-s7), [S19](../profiles/sun.md#source-s19) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | standard_library | TcpStream/TcpListener and UdpSocket with nonblocking and multicast options; IPv4 only and no socket-level TCP receive timeout. | [S19](../profiles/sun.md#source-s19) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | standard_library | parse_json, Json/JsonValue (Null/Bool/Int/Float/String/Array/Object), to_string/to_pretty_string; object lookup is a linear scan keeping insertion order. | [S19](../profiles/sun.md#source-s19) |
| [F30.database](../detail-features/f30.md#f30database) Database access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | standard_library | now() returns a monotonic Instant; read_unix_time reads the wall clock; durations and interruptible sleep. | [S19](../profiles/sun.md#source-s19) |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.cryptography](../detail-features/f30.md#f30cryptography) Cryptographic primitives | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.configuration](../detail-features/f30.md#f30configuration) Configuration and environment | partial | std.env get/set/remove/iter and raw args; no option parser or typed configuration validation is documented. | [S19](../profiles/sun.md#source-s19) |
| [F30.logging](../detail-features/f30.md#f30logging) Logging and tracing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.serialization](../detail-features/f30.md#f30serialization) Structured serialization | tooling | The compiler synthesizes proto3 message classes from manifest-listed .proto files with encode/decode, preserved unknown fields and byte-identical canonical output; proto2/groups/extensions unsupported. | [S27](../profiles/sun.md#source-s27) |
| [F30.buffered_io](../detail-features/f30.md#f30buffered_io) Buffered stream IO | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.paths](../detail-features/f30.md#f30paths) Path manipulation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.directory_walk](../detail-features/f30.md#f30directory_walk) Directory traversal | partial | read_dir and DirEntry list one directory with entry kinds; recursive traversal, ordering and symlink policy are not documented. | [S19](../profiles/sun.md#source-s19) |
| [F30.temporary_files](../detail-features/f30.md#f30temporary_files) Temporary files and directories | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.atomic_file_replace](../detail-features/f30.md#f30atomic_file_replace) Atomic file replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.file_watching](../detail-features/f30.md#f30file_watching) File change notifications | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.cli_arguments](../detail-features/f30.md#f30cli_arguments) Command line parsing | partial | std.env get/set/remove/iter and raw args; no option parser or typed configuration validation is documented. | [S19](../profiles/sun.md#source-s19) |
| [F30.subprocess_pipes](../detail-features/f30.md#f30subprocess_pipes) Subprocess streams and lifecycle | standard_library | Command with arg/stdin/stdout/stderr/start/status/output and Child wait/kill/write_stdin/take_stdout/collect; raw POSIX fork/exec also exist. Pipe buffering limits are not stated; application feedback reports blocked-pipe freezes. | [S7](../profiles/sun.md#source-s7), [S19](../profiles/sun.md#source-s19) |
| [F30.tcp](../detail-features/f30.md#f30tcp) TCP connections and listeners | standard_library | TcpStream/TcpListener and UdpSocket with nonblocking and multicast options; IPv4 only and no socket-level TCP receive timeout. | [S19](../profiles/sun.md#source-s19) |
| [F30.udp](../detail-features/f30.md#f30udp) UDP datagrams | standard_library | TcpStream/TcpListener and UdpSocket with nonblocking and multicast options; IPv4 only and no socket-level TCP receive timeout. | [S19](../profiles/sun.md#source-s19) |
| [F30.dns](../detail-features/f30.md#f30dns) Name resolution | partial | resolve_host_ipv4 selects the first A record in network byte order and throws on lookup failure or no IPv4 address. Cache and cancellation policy unverified. | [S44](../profiles/sun.md#source-s44) |
| [F30.url_processing](../detail-features/f30.md#f30url_processing) URL parsing and encoding | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.tls](../detail-features/f30.md#f30tls) TLS connections | partial | OpenSSL-backed tls bundle verifies chain and hostname, GET/POST decode Content-Length or chunked bodies. Trust defaults to system CA store, with environment overrides. | [S64](../profiles/sun.md#source-s64) |
| [F30.http_client](../detail-features/f30.md#f30http_client) HTTP requests | partial | OpenSSL-backed tls bundle verifies chain and hostname, GET/POST decode Content-Length or chunked bodies. Trust defaults to system CA store, with environment overrides. | [S64](../profiles/sun.md#source-s64) |
| [F30.http_server](../detail-features/f30.md#f30http_server) HTTP serving | partial | HttpServer serves HTTP/1.1 one connection at a time, parses headers but not bodies and always closes the connection. | [S19](../profiles/sun.md#source-s19), [S44](../profiles/sun.md#source-s44) |
| [F30.http_streaming](../detail-features/f30.md#f30http_streaming) HTTP body streaming | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_pooling](../detail-features/f30.md#f30http_pooling) HTTP connection reuse | absent | HttpsClient does not follow redirects (301/302 are returned) and opens one connection per request without reuse. | [S26](../profiles/sun.md#source-s26), [S64](../profiles/sun.md#source-s64) |
| [F30.http_timeouts](../detail-features/f30.md#f30http_timeouts) HTTP deadlines and cancellation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.http_redirects](../detail-features/f30.md#f30http_redirects) HTTP redirect policy | absent | HttpsClient does not follow redirects (301/302 are returned) and opens one connection per request without reuse. | [S26](../profiles/sun.md#source-s26), [S64](../profiles/sun.md#source-s64) |
| [F30.http_cookies](../detail-features/f30.md#f30http_cookies) HTTP cookie handling | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.websockets](../detail-features/f30.md#f30websockets) WebSocket messaging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.csv](../detail-features/f30.md#f30csv) CSV processing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.xml](../detail-features/f30.md#f30xml) XML processing | standard_library | UTF-8 parsing into owned trees or events over a borrowed complete string, writing and namespaces. DTDs and custom entities rejected. Not an assurance about arbitrary resource limits. | [S44](../profiles/sun.md#source-s44) |
| [F30.toml](../detail-features/f30.md#f30toml) TOML processing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.compression](../detail-features/f30.md#f30compression) Compression streams | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.archives](../detail-features/f30.md#f30archives) Archive processing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.database_driver_api](../detail-features/f30.md#f30database_driver_api) Database driver interfaces | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.embedded_database](../detail-features/f30.md#f30embedded_database) Embedded database access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.database_transactions](../detail-features/f30.md#f30database_transactions) Database transaction APIs | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.monotonic_clock](../detail-features/f30.md#f30monotonic_clock) Monotonic elapsed time | standard_library | now() returns a monotonic Instant; read_unix_time reads the wall clock; durations and interruptible sleep. | [S19](../profiles/sun.md#source-s19) |
| [F30.calendar_timezones](../detail-features/f30.md#f30calendar_timezones) Calendar and time zone conversion | partial | DateTime with utc/local conversion and strftime-style format; named time zones and ambiguous times are not documented. | [S19](../profiles/sun.md#source-s19) |
| [F30.secure_random](../detail-features/f30.md#f30secure_random) Cryptographic random bytes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.hashing](../detail-features/f30.md#f30hashing) Checksums and cryptographic digests | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.metrics](../detail-features/f30.md#f30metrics) Metrics instrumentation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F31

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | partial | Configuration selects local, Git and artifact dependencies. sun dep install supports dry-run; resolving a dependency can itself download or build it. This does not establish a registry or universal version solver. | [S56](../profiles/sun.md#source-s56) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | tooling | projects selects workspace members. A matching local provider wins over a remote dependency; local build failure does not silently switch providers. | [S56](../profiles/sun.md#source-s56) |
| [F31.reproducible_build](../detail-features/f31.md#f31reproducible_build) Reproducible build support | partial | Declared inputs, tools and outputs are hashed for preparation steps; Git can name moving branches as well as commits. Not proof of reproducible artifacts. | [S56](../profiles/sun.md#source-s56) |
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | tooling | SHA-256 for downloaded Moon and binary dependencies; validation reuse depends on bytes, compiler, runtime libraries, target and compilation settings, not timestamps. Neither mechanism establishes trust. | [S54](../profiles/sun.md#source-s54), [S56](../profiles/sun.md#source-s56) |
| [F31.offline_build](../detail-features/f31.md#f31offline_build) Offline builds | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.vulnerability_audit](../detail-features/f31.md#f31vulnerability_audit) Dependency vulnerability auditing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.build_sandbox](../detail-features/f31.md#f31build_sandbox) Build sandboxing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F32

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | tooling | sun fmt rewrites files in place or checks with --check; one style with no configuration; also via LSP Format Document. | [S22](../profiles/sun.md#source-s22) |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | tooling | sun test runs test_function tests in parallel threads (one per test) or sequentially, with filters, assertion helpers and exit code 0/1; tests share process memory. | [S1](../profiles/sun.md#source-s1), [S18](../profiles/sun.md#source-s18) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | partial | --debug writes AST, scope-tree and LLVM IR artifacts; lldb stepping with -g is a roadmap item. | [S1](../profiles/sun.md#source-s1), [S23](../profiles/sun.md#source-s23) |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | tooling | sun-lsp supplies hover, definition, references, rename and diagnostics. Autocomplete remains a roadmap item. | [S45](../profiles/sun.md#source-s45), [S57](../profiles/sun.md#source-s57), [S58](../profiles/sun.md#source-s58), [S59](../profiles/sun.md#source-s59) |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | partial | LSP publishes severity, source, message and range with document version. Fallback ranges can point to the start of the file; no stable code contract established. | [S59](../profiles/sun.md#source-s59), [S60](../profiles/sun.md#source-s60) |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | partial | Builds reuse unchanged artifacts, distinguish test-only edits and cache payload validation. Not proof of fine-grained front-end incrementality or correct invalidation. | [S56](../profiles/sun.md#source-s56) |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | tooling | sun -c emits a native executable and sun file.sun performs JIT execution according to documentation; no local run. | [S1](../profiles/sun.md#source-s1), [S62](../profiles/sun.md#source-s62) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | tooling | sun -c emits a native executable and sun file.sun performs JIT execution according to documentation; no local run. | [S1](../profiles/sun.md#source-s1), [S62](../profiles/sun.md#source-s62) |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | absent | WebAssembly is listed as a planned roadmap item, not a current target. | [S23](../profiles/sun.md#source-s23), [S45](../profiles/sun.md#source-s45) |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | partial | --target and target-specific library configuration documented; no cross-target artifacts executed here and bundles are not universal binaries. | [S1](../profiles/sun.md#source-s1), [S4](../profiles/sun.md#source-s4), [S56](../profiles/sun.md#source-s56) |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | partial | Linux static default requires musl; dynamic option exists and macOS uses dynamic system linkage. | [S1](../profiles/sun.md#source-s1) |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.gpu](../detail-features/f33.md#f33gpu) GPU execution | partial | Optional first-party cuda.moon requires NVIDIA libraries/driver and supported Linux native target; selected docs exclude static/musl/cross-compiled GPU builds. No hardware execution. | [S6](../profiles/sun.md#source-s6) |
| [F33.interpreter](../detail-features/f33.md#f33interpreter) Source or intermediate interpreter | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F34

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F34.semantic_edits](../detail-features/f34.md#f34semantic_edits) Checked semantic edits | partial | Rename resolves declarations and occurrences, refuses library or builtin interface cases and validates identifiers. Not evidence that the resulting program is rechecked. | [S57](../profiles/sun.md#source-s57), [S58](../profiles/sun.md#source-s58) |
| [F34.transactional_edits](../detail-features/f34.md#f34transactional_edits) Transactional edits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.stable_identity](../detail-features/f34.md#f34stable_identity) Stable semantic identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.bounded_context](../detail-features/f34.md#f34bounded_context) Bounded semantic context | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.authority_separation](../detail-features/f34.md#f34authority_separation) Agent authority separation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.replayable_evidence](../detail-features/f34.md#f34replayable_evidence) Replayable change evidence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.freshness_checks](../detail-features/f34.md#f34freshness_checks) Stale evidence rejection | partial | Edits and saves clear analysis caches; diagnostics publish a version. Returned rename edits use unversioned URI ranges, so stale apply rejection is not established. | [S57](../profiles/sun.md#source-s57), [S59](../profiles/sun.md#source-s59), [S60](../profiles/sun.md#source-s60) |
| [F34.provider_independence](../detail-features/f34.md#f34provider_independence) Provider independent agent interfaces | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.ai_task_evaluation](../detail-features/f34.md#f34ai_task_evaluation) Executed AI task evaluations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F34.recovery](../detail-features/f34.md#f34recovery) Recoverable agent tool state | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
