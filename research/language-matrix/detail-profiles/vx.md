# Vx detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/vx.md) · [Detail owner](../details/vx.json)

Reviewed: 2026-12-14 UTC. Scope: Oct 5 and Oct 12 rolling S1-S18 findings retained where not superseded. Dec 14 UTC documentary review: Nov 13 report (v0.0.4), v0.0.6 release notes and Vx source b6742579c91d394e434c0f532d1858e8ae7bce90 (README v0.0.7; not a tag or binary check). No execution.

Scoped documentary review; exact-question coverage is selective. Omitted questions remain unreviewed unknowns. Author-reported implementation or experiments are not locally executed or independently qualified; no ANVL support changes. 2026-10-12 check: rechecked all 7 existing claims against re-read S1-S4 and new book pages; corrected 3 (F02.for_counted, F04.multidimensional_array, F19.moves partial->language) and split F33.aot_native/jit (partial->tooling) from F33.cross_compile/gpu; added 81 questions (32 in F03/F04/F07/F12/F15/F23/F24) from record sources S5-S17; README/book conflicts kept explicit; no execution. 2026-12-14: updated selected control flow, cleanup, proofs, tasks, authority, I/O and tooling questions from pinned sources; other claims keep their earlier dates. S37-S47 refine patterns, callables, operators, derivation, deployment and tool failure boundaries at the same pin. Unestablished mechanisms remain unknown.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | let bindings are immutable unless declared let mut. | [S5](../profiles/vx.md#source-s5) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | let bindings are immutable unless declared let mut. | [S5](../profiles/vx.md#source-s5) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | Top-level const needs an explicit type and is substituted at each use; it may hold numbers, bool or read-only tables. | [S5](../profiles/vx.md#source-s5) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | if/else if/else with mandatory braces; if in value position must produce a value on every path. | [S5](../profiles/vx.md#source-s5), [S6](../profiles/vx.md#source-s6) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | fn with mandatory parameter and return types; return exits early and a bare final expression is the result; -> ! marks non-returning functions. | [S5](../profiles/vx.md#source-s5) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | fn with mandatory parameter and return types; return exits early and a bare final expression is the result; -> ! marks non-returning functions. | [S5](../profiles/vx.md#source-s5) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | Pre-test while is now listed as supported and used in semaphore acquisition. | [S6](../profiles/vx.md#source-s6), [S19](../profiles/vx.md#source-s19), [S21](../profiles/vx.md#source-s21) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | for i in 0..n iterates a half-open range excluding n; core::iter::Range is i64-only. Overflow contract not stated. Corrected 2026-10-12 from partial. | [S5](../profiles/vx.md#source-s5), [S6](../profiles/vx.md#source-s6), [S13](../profiles/vx.md#source-s13) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | for walks a range or anything implementing Iterator. | [S6](../profiles/vx.md#source-s6), [S13](../profiles/vx.md#source-s13) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | loop repeats until break; continue skips to the next turn. | [S5](../profiles/vx.md#source-s5), [S6](../profiles/vx.md#source-s6) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | loop repeats until break; continue skips to the next turn. | [S5](../profiles/vx.md#source-s5), [S6](../profiles/vx.md#source-s6) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | language | loop repeats until break; continue skips to the next turn. | [S5](../profiles/vx.md#source-s5), [S6](../profiles/vx.md#source-s6) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | language | Check invariants at entry and before the next pass. A break can invalidate post-loop facts; retain only facts that hold at every exit. | [S26](../profiles/vx.md#source-s26) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | struct declarations with named fields, literal construction and p.x access. | [S5](../profiles/vx.md#source-s5) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | language | Tuples of two to six elements accessed by position or destructuring. | [S5](../profiles/vx.md#source-s5) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | enum variants may carry data or be unit variants; data-carrying enums are a tag plus payload. | [S5](../profiles/vx.md#source-s5) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | enum variants may carry data or be unit variants; data-carrying enums are a tag plus payload. | [S5](../profiles/vx.md#source-s5) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | language | let and match destructure tuples and enum variants with nested patterns and _; match arms run in order and can produce values. | [S5](../profiles/vx.md#source-s5), [S6](../profiles/vx.md#source-s6) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | language | let and match destructure tuples and enum variants with nested patterns and _; match arms run in order and can produce values. | [S5](../profiles/vx.md#source-s5), [S6](../profiles/vx.md#source-s6) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | language | E3020 requires all enum variants or a wildcard, including for statement matches. Non-enum scrutinees require a fallback in value position, including a trailing match. | [S6](../profiles/vx.md#source-s6), [S39](../profiles/vx.md#source-s39) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | partial | Recursive types must use Box so the compiler can size nominal types without cross-module fixpoints. | [S7](../profiles/vx.md#source-s7), [S8](../profiles/vx.md#source-s8) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | language | An array literal is a fixed-shape Tensor such as Tensor<f32, [4]> indexed with a[0]. | [S5](../profiles/vx.md#source-s5) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | std::vec Vec<T> with new, push and get; growth and invalidation contracts are not documented. | [S5](../profiles/vx.md#source-s5), [S13](../profiles/vx.md#source-s13) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | partial | Tensor views share the Tensor type with owners and reshape does not copy; a separate view type (#400) may replace this and E4011 rejects invalid view use. | [S5](../profiles/vx.md#source-s5), [S7](../profiles/vx.md#source-s7) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | language | Tensor<T, [d1, d2]> carries rank and shape in its type, ? marks run-time dimensions, and reshape/pad/extent are provided; static shape mismatches are compile errors. Corrected 2026-10-12 from partial. | [S1](../profiles/vx.md#source-s1), [S5](../profiles/vx.md#source-s5) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | std::hash_map HashMap<K, V> and std::hash_set HashSet<T>; core::hash provides Hash with FxHasher and SipHasher13. | [S13](../profiles/vx.md#source-s13) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | std::hash_map HashMap<K, V> and std::hash_set HashSet<T>; core::hash provides Hash with FxHasher and SipHasher13. | [S13](../profiles/vx.md#source-s13) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | partial | core::fmt FormatSpec supports width, fill, alignment, sign, # and 0 for integers; precision and float formatting are not described. | [S13](../profiles/vx.md#source-s13) |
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
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | language | i8 through i64 and u8 through u64; no implicit widening or mixing of types. | [S5](../profiles/vx.md#source-s5) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | language | i8 through i64 and u8 through u64; no implicit widening or mixing of types. | [S5](../profiles/vx.md#source-s5) |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | f16, f32 and f64 (bf16 helpers in libm); exceptional-value rules are not documented. | [S5](../profiles/vx.md#source-s5), [S13](../profiles/vx.md#source-s13) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | standard_library | core::libm provides correctly rounded f64/f32 log, exp, trig, hyperbolic, pow, hypot and atan2 with f16/bf16 variants, some widened through f32. | [S13](../profiles/vx.md#source-s13) |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | partial | Named functions can be stored in fields and passed as fn values. Calling a field needs a temporary; unsafe fn is not interchangeable with safe fn. Returning named functions was not verified. | [S37](../profiles/vx.md#source-s37) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Expression and typed block closures have closure types distinct from named function pointers. A spawn in a closure is rejected. | [S37](../profiles/vx.md#source-s37), [S38](../profiles/vx.md#source-s38) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | A closure reading an outer number or bool keeps a copy; reading a struct or tensor borrows it until last use. Moving a struct consumes it. | [S37](../profiles/vx.md#source-s37), [S38](../profiles/vx.md#source-s38) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | Updating a local captures an exclusive borrow until last use. The book example calls the same closure twice and then reads the updated total. | [S37](../profiles/vx.md#source-s37), [S38](../profiles/vx.md#source-s38) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | partial | A capture-free closure can be returned. A closure using a local cannot be returned or stored through an incoming reference (E4005). | [S37](../profiles/vx.md#source-s37) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | standard_library | Iterator adaptors such as map and filter are ordinary generic functions taking closures. | [S8](../profiles/vx.md#source-s8), [S13](../profiles/vx.md#source-s13) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | partial | A struct-consuming closure rejects a repeated or loop call (E4001); copying, passing or returning it is restricted (E4017). This is not a general first-class once-callable interface. | [S37](../profiles/vx.md#source-s37) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | standard_library | core::iter Iterator with IntoIterator, DoubleEndedIterator and ExactSizeIterator traits. | [S13](../profiles/vx.md#source-s13) |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.comprehension](../detail-features/f08.md#f08comprehension) Collection comprehensions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.async_iterator](../detail-features/f08.md#f08async_iterator) Asynchronous iteration | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.iterator_cleanup](../detail-features/f08.md#f08iterator_cleanup) Early iteration cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.stream_fusion](../detail-features/f08.md#f08stream_fusion) Stream fusion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.map](../detail-features/f08.md#f08map) Sequence mapping | standard_library | Iterator map, filter, fold/try_fold/reduce adaptors and consumers; evaluation strategy and allocation are not stated. | [S13](../profiles/vx.md#source-s13) |
| [F08.filter](../detail-features/f08.md#f08filter) Sequence filtering | standard_library | Iterator map, filter, fold/try_fold/reduce adaptors and consumers; evaluation strategy and allocation are not stated. | [S13](../profiles/vx.md#source-s13) |
| [F08.fold](../detail-features/f08.md#f08fold) Folds and reductions | standard_library | Iterator map, filter, fold/try_fold/reduce adaptors and consumers; evaluation strategy and allocation are not stated. | [S13](../profiles/vx.md#source-s13) |

## F09

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | partial | Functions return tuples for multiple results (let (q, r) = divmod(17, 5)). | [S5](../profiles/vx.md#source-s5) |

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
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | impl blocks declare methods with explicit self receivers; methods without self are associated functions called with ::. | [S5](../profiles/vx.md#source-s5) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | language | A user-defined type implements the corresponding trait: Add for +, Neg for unary minus and PartialEq for ==. | [S40](../profiles/vx.md#source-s40) |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | trait declarations with method signatures; a method body is inherited by impls that do not override it. | [S8](../profiles/vx.md#source-s8) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | language | trait declarations with method signatures; a method body is inherited by impls that do not override it. | [S8](../profiles/vx.md#source-s8) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | partial | When several impls could apply the most specific one wins; orphan and overlap rules are not documented. | [S8](../profiles/vx.md#source-s8) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | unknown | Function pointers allow indirect calls. No syntax or implementation for opt-in dynamic trait dispatch was established by the generic chapter or design. | [S8](../profiles/vx.md#source-s8), [S36](../profiles/vx.md#source-s36), [S37](../profiles/vx.md#source-s37) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | unknown | The inspected parser and Program represent traits and copied default bodies; these do not establish classes with base classes. | [S41](../profiles/vx.md#source-s41), [S42](../profiles/vx.md#source-s42) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Angle-bracket type parameters on structs, enums, impls and functions, instantiated by naming the argument. | [S8](../profiles/vx.md#source-s8) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Angle-bracket type parameters on structs, enums, impls and functions, instantiated by naming the argument. | [S8](../profiles/vx.md#source-s8) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | partial | let bindings may omit types, but parameter and return types are never inferred. | [S5](../profiles/vx.md#source-s5) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Inline bounds such as T : Doubles + Tags are checked at call sites, and bodies are checked after monomorphization. | [S8](../profiles/vx.md#source-s8), [S17](../profiles/vx.md#source-s17) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | language | const N : i32 parameters appear in types and mismatched lengths are compile errors. | [S5](../profiles/vx.md#source-s5), [S8](../profiles/vx.md#source-s8) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | language | Each instantiation is monomorphized, and a specific impl (impl Pair<i32>) wins over a generic one. | [S8](../profiles/vx.md#source-s8) |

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
| [F17.associated_types](../detail-features/f17.md#f17associated_types) Associated types | language | Associated types are bound as Iterator<Item = i64> and projected as I::Item. | [S8](../profiles/vx.md#source-s8) |
| [F17.gadts](../detail-features/f17.md#f17gadts) Generalized algebraic data types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.higher_kinded](../detail-features/f17.md#f17higher_kinded) Higher kinded types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.rank_polymorphism](../detail-features/f17.md#f17rank_polymorphism) Higher rank polymorphism | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.dependent_types](../detail-features/f17.md#f17dependent_types) Dependent types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | language | Linear values must be consumed exactly once and cannot be silently dropped; the declaration syntax is not shown. | [S7](../profiles/vx.md#source-s7), [S16](../profiles/vx.md#source-s16) |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | One file is one module; import brings modules in, std:: resolves to the toolchain library, others via the search path then the current directory. | [S5](../profiles/vx.md#source-s5) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Functions default to file-private; pkg makes them package-visible, pub public. | [S31](../profiles/vx.md#source-s31) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | partial | A module's own declarations take precedence over imports, and two imports of the same name are an error only when used; qualified-name rules are not detailed. | [S5](../profiles/vx.md#source-s5) |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | tooling | --emit-interface writes .vxlib interfaces that --link-interface consumes without source; files are tied to the compiler version. | [S14](../profiles/vx.md#source-s14) |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | language | Moved values are unusable until reassigned, and moves inside loops are refused unless reassigned. | [S7](../profiles/vx.md#source-s7) |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | language | Passing by value moves non-Copy values; use after move is E4001 and reassignment makes the variable usable again. Not executed. Corrected 2026-10-12 from partial. | [S1](../profiles/vx.md#source-s1), [S7](../profiles/vx.md#source-s7) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | language | Any number of &T or exactly one &mut T at a time (E4002-E4004); a borrow ends at its last use. | [S7](../profiles/vx.md#source-s7) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | language | Any number of &T or exactly one &mut T at a time (E4002-E4004); a borrow ends at its last use. | [S7](../profiles/vx.md#source-s7) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | language | The checker tracks variance and regions so a borrow cannot outlive its referent (E4005); there is no explicit lifetime syntax. | [S7](../profiles/vx.md#source-s7) |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | partial | Numbers are Copy and a Copy marker trait was added in v0.0.2; which other types copy, and derivation, are not documented. | [S7](../profiles/vx.md#source-s7), [S17](../profiles/vx.md#source-s17) |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | language | Drop implementors run hooks in reverse local declaration order before their fields drop in field order. Permit returns capacity via Drop; memory-only values can drop earlier. | [S20](../profiles/vx.md#source-s20), [S21](../profiles/vx.md#source-s21) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | standard_library | A Mutex guard unlocks at drop and a Semaphore permit releases capacity at drop. | [S21](../profiles/vx.md#source-s21), [S22](../profiles/vx.md#source-s22) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | partial | Drop masks cancellation but limits waits on send/recv; not a bound on arbitrary cleanup. | [S22](../profiles/vx.md#source-s22) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | absent | The ownership chapter states Vx has no garbage collector. | [S7](../profiles/vx.md#source-s7) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | standard_library | Cloning an Arc shares ownership. The last drop destroys the value. Moving Arc across tasks requires Send and Sync on T. | [S22](../profiles/vx.md#source-s22) |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | language | *const T and *mut T bypass borrow checking; dereference, indexing and field reads through them, and calls to unsafe fn, require unsafe; unsafe fn is part of the function type. | [S7](../profiles/vx.md#source-s7), [S11](../profiles/vx.md#source-s11) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | language | extern "C" blocks declare foreign functions, unsafe to call unless marked safe; C interop has no marshalling layer. | [S5](../profiles/vx.md#source-s5), [S11](../profiles/vx.md#source-s11) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | standard_library | Atomic load, compare_exchange and fetch_add/sub with explicit ordering; semaphore uses SeqCst to avoid missed wakes. | [S20](../profiles/vx.md#source-s20), [S21](../profiles/vx.md#source-s21), [S22](../profiles/vx.md#source-s22) |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | language | *const T and *mut T bypass borrow checking; dereference, indexing and field reads through them, and calls to unsafe fn, require unsafe; unsafe fn is part of the function type. | [S7](../profiles/vx.md#source-s7), [S11](../profiles/vx.md#source-s11) |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | standard_library | core::option Option<T> and core::result Result<T, E>, with expect stopping the program on failure. | [S5](../profiles/vx.md#source-s5), [S13](../profiles/vx.md#source-s13) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | standard_library | core::option Option<T> and core::result Result<T, E>, with expect stopping the program on failure. | [S5](../profiles/vx.md#source-s5), [S13](../profiles/vx.md#source-s13) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | language | ? propagates Result with matching error types, not Option (E3063). The book flags a false E3063 after map_err. | [S25](../profiles/vx.md#source-s25) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | language | panic(msg) and abort() stop the program, todo/unreachable/unimplemented come from core::panic, and -> ! marks non-returning functions, separately from Result values. | [S5](../profiles/vx.md#source-s5), [S16](../profiles/vx.md#source-s16) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | language | requires and ensures express compile-time obligations; assert is a runtime check. Solver selection is separate. | [S26](../profiles/vx.md#source-s26), [S28](../profiles/vx.md#source-s28) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | partial | Struct invariants restrict field changes outside the declaring module (E8014); the module must preserve them, not yet proved by the compiler. | [S26](../profiles/vx.md#source-s26) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | partial | Safe file, process and network operations require rights supplied through Root. Unsafe open_c_str bypasses Files; no process sandbox implied. | [S31](../profiles/vx.md#source-s31), [S32](../profiles/vx.md#source-s32), [S33](../profiles/vx.md#source-s33) |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | partial | The Vx solver path checks answers, but the source-to-query translation remains trusted. Separately Lean models memory orders; DRF-SC requires restriction to SC atomics and no fences. | [S27](../profiles/vx.md#source-s27), [S28](../profiles/vx.md#source-s28), [S29](../profiles/vx.md#source-s29), [S30](../profiles/vx.md#source-s30) |

## F25

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F25.async_await](../detail-features/f25.md#f25async_await) Async and await | absent | Ordinary calls can wait without async or await. Device spawn on does not expose a Future; internal IDs do not imply user-level futures. | [S22](../profiles/vx.md#source-s22), [S24](../profiles/vx.md#source-s24) |
| [F25.futures](../detail-features/f25.md#f25futures) Futures or promises | partial | CPU spawn handles carry a later result through join but cannot be stored, returned or passed on. Device spawn on exposes no future. | [S22](../profiles/vx.md#source-s22), [S24](../profiles/vx.md#source-s24) |
| [F25.structured_tasks](../detail-features/f25.md#f25structured_tasks) Structured task lifetimes | language | tasks scopes bound children and wait for completion. Handles cannot escape; fallible joins must be handled (E3060). | [S22](../profiles/vx.md#source-s22) |
| [F25.cancellation](../detail-features/f25.md#f25cancellation) Task cancellation | language | Failing a task cancels siblings. Channel waits and sleep observe cancellation, unlike join and lock. | [S22](../profiles/vx.md#source-s22) |
| [F25.deadlines](../detail-features/f25.md#f25deadlines) Timeouts and deadlines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.async_context](../detail-features/f25.md#f25async_context) Task local context | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.coroutines](../detail-features/f25.md#f25coroutines) General coroutines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F25.backpressure](../detail-features/f25.md#f25backpressure) Asynchronous backpressure | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F26

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | standard_library | Channel send returns the value on cancellation, recv reports Cancelled; select2 through select6 combine different source types. | [S22](../profiles/vx.md#source-s22) |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | lock returns a guard without poisoning; lock waits are not cancellable. | [S22](../profiles/vx.md#source-s22) |
| [F26.data_race_checking](../detail-features/f26.md#f26data_race_checking) Data race prevention | partial | Safe task captures are checked for sharing conflicts (E3055). Runtime detection covers only exercised paths and cannot qualify unsafe code. | [S20](../profiles/vx.md#source-s20), [S22](../profiles/vx.md#source-s22), [S23](../profiles/vx.md#source-s23) |
| [F26.stm](../detail-features/f26.md#f26stm) Software transactional memory | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.parallel_collections](../detail-features/f26.md#f26parallel_collections) Parallel collection operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.distributed_execution](../detail-features/f26.md#f26distributed_execution) Distributed execution primitives | partial | A host dispatches work to remote workers; a lost connection may be detected while a live hung worker can still stall the host. | [S23](../profiles/vx.md#source-s23) |

## F27

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F27.supervision](../detail-features/f27.md#f27supervision) Supervision trees | unknown | Task cancellation and host termination on detected worker loss do not establish configured restart relationships. | [S22](../profiles/vx.md#source-s22), [S23](../profiles/vx.md#source-s23) |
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
| [F28.const_evaluation](../detail-features/f28.md#f28const_evaluation) Compile time evaluation | language | comptime blocks evaluate at compile time without run-time values, C calls or device access; failure to evaluate is an error, and compile-time arrays are scalar-only. | [S9](../profiles/vx.md#source-s9) |
| [F28.text_macros](../detail-features/f28.md#f28text_macros) Textual preprocessing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | partial | The compiler derives Send and Sync from fields, with unsafe overrides. Item-level #[derive(Clone)] and #[derive(Copy)] are explicitly rejected. | [S39](../profiles/vx.md#source-s39), [S41](../profiles/vx.md#source-s41) |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | language | if comptime prunes the untaken branch before semantic analysis, and Topology::Current selects per-target code. | [S5](../profiles/vx.md#source-s5), [S9](../profiles/vx.md#source-s9) |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | unknown | The pinned parser rejects #[...] attributes. Alternative declaration metadata mechanisms were not established. | [S41](../profiles/vx.md#source-s41) |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | Safe opening needs Files; raw C-string and byte operations exist separately under unsafe. | [S32](../profiles/vx.md#source-s32) |
| [F30.processes](../detail-features/f30.md#f30processes) Process APIs | partial | Processes.run starts a program, waits and returns a Result distinguishing an exit code from failure to start. | [S32](../profiles/vx.md#source-s32) |
| [F30.sockets](../detail-features/f30.md#f30sockets) Socket networking | standard_library | TcpListener, TcpStream and UdpSocket use the network right for bind/connect. | [S32](../profiles/vx.md#source-s32) |
| [F30.http](../detail-features/f30.md#f30http) HTTP clients and servers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.json](../detail-features/f30.md#f30json) JSON processing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.database](../detail-features/f30.md#f30database) Database access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.time](../detail-features/f30.md#f30time) Time and clocks | partial | Monotonic time is documented; a wall/calendar distinction was not established. | [S32](../profiles/vx.md#source-s32) |
| [F30.randomness](../detail-features/f30.md#f30randomness) Randomness | partial | Seeded streams per Rng listed; security properties not established. | [S13](../profiles/vx.md#source-s13) |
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
| [F30.cli_arguments](../detail-features/f30.md#f30cli_arguments) Command line parsing | unknown | main can receive Vec<String> of command-line words separately from Root rights; no option parser implied. | [S32](../profiles/vx.md#source-s32) |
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
| [F30.monotonic_clock](../detail-features/f30.md#f30monotonic_clock) Monotonic elapsed time | standard_library | Instant::now reads a monotonic clock; elapsed measures a duration. | [S32](../profiles/vx.md#source-s32) |
| [F30.calendar_timezones](../detail-features/f30.md#f30calendar_timezones) Calendar and time zone conversion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.secure_random](../detail-features/f30.md#f30secure_random) Cryptographic random bytes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.hashing](../detail-features/f30.md#f30hashing) Checksums and cryptographic digests | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F30.metrics](../detail-features/f30.md#f30metrics) Metrics instrumentation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F31

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | absent | README explicitly says not built. --package name=dir supplies a source path. | [S19](../profiles/vx.md#source-s19), [S33](../profiles/vx.md#source-s33) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.workspace](../detail-features/f31.md#f31workspace) Multi package workspaces | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.reproducible_build](../detail-features/f31.md#f31reproducible_build) Reproducible build support | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.artifact_integrity](../detail-features/f31.md#f31artifact_integrity) Artifact integrity verification | unknown | The interface decoder checks the format magic and version. Neither establishes whether distribution artifacts are checked against trusted signatures or hashes. | [S33](../profiles/vx.md#source-s33), [S44](../profiles/vx.md#source-s44) |
| [F31.offline_build](../detail-features/f31.md#f31offline_build) Offline builds | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.vulnerability_audit](../detail-features/f31.md#f31vulnerability_audit) Dependency vulnerability auditing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F31.build_sandbox](../detail-features/f31.md#f31build_sandbox) Build sandboxing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F32

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F32.formatter](../detail-features/f32.md#f32formatter) Source formatting | tooling | vx-format applies one canonical style with no configuration. | [S14](../profiles/vx.md#source-s14), [S15](../profiles/vx.md#source-s15) |
| [F32.linter](../detail-features/f32.md#f32linter) Static linting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | partial | Tests can be ordinary programs using std::googletest assertions and nonzero failure exits; a discovery runner is not established. | [S33](../profiles/vx.md#source-s33) |
| [F32.property_testing](../detail-features/f32.md#f32property_testing) Property based testing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.fuzzing](../detail-features/f32.md#f32fuzzing) Coverage guided fuzzing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | partial | vx-analyzer speaks LSP. Analysis has hover, definition and diagnostic operations. Scratch-file failure can produce an empty list; completion and end-to-end protocol behavior remain unverified. | [S15](../profiles/vx.md#source-s15), [S46](../profiles/vx.md#source-s46) |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | tooling | vx-diagnostics-v1 carries a verdict and counts. Diagnostic codes may be null; file and line/column can be omitted. Warnings need not block admission. | [S33](../profiles/vx.md#source-s33), [S45](../profiles/vx.md#source-s45) |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | tooling | vxc defaults to run-jit; -c compiles to an object file through MLIR and LLVM IR. Split from the 2026-10-05 group. | [S2](../profiles/vx.md#source-s2), [S14](../profiles/vx.md#source-s14) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | tooling | vxc defaults to run-jit; -c compiles to an object file through MLIR and LLVM IR. Split from the 2026-10-05 group. | [S2](../profiles/vx.md#source-s2), [S14](../profiles/vx.md#source-s14) |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | partial | Host compilation for NVIDIA PTX and Apple CoreML plugin targets is described with a README table of what has run; no --target cross-compilation flag is documented and no local execution or portability qualification was done. | [S1](../profiles/vx.md#source-s1), [S2](../profiles/vx.md#source-s2), [S12](../profiles/vx.md#source-s12), [S14](../profiles/vx.md#source-s14) |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.gpu](../detail-features/f33.md#f33gpu) GPU execution | partial | Host compilation for NVIDIA PTX and Apple CoreML plugin targets is described with a README table of what has run; no --target cross-compilation flag is documented and no local execution or portability qualification was done. | [S1](../profiles/vx.md#source-s1), [S2](../profiles/vx.md#source-s2), [S12](../profiles/vx.md#source-s12), [S14](../profiles/vx.md#source-s14) |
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
