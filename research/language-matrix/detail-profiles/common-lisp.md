# Common Lisp detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/common-lisp.md) · [Detail owner](../details/common-lisp.json)

Reviewed: 2026-10-03 UTC. Scope: ANSI Common Lisp HyperSpec with SBCL 2.6.9 extensions explicitly identified.

Scoped subfeature review. S references reuse the source-owned broad record; D references add narrow primary documentation. Unlisted subfeatures remain unknown, not absent. Library membership, representation and dialect boundaries are not inferred from a broad feature-family rating.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | SETQ reassigns a lexical LET variable or a dynamic variable; it changes the variable's value, not the identity or contents of the old referent. Constant variables are excluded. Assignment through a symbol macro instead follows SETF. | [D6](#source-d6) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | partial | DEFCONSTANT reserves a global constant variable: assignment by other operators or lexical/dynamic rebinding has undefined consequences, not a mandatory rejection. This is not an immutable-local LET mode or a deep-freeze operation on the referenced object. | [D5](#source-d5), [D9](#source-d9) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | LET bindings are lexical unless declared SPECIAL. LET initializers use the surrounding environment; LET* exposes earlier bindings to later initializers. Function names have their own lexical bindings under FLET/LABELS. | [S23](../profiles/common-lisp.md#source-s23), [D3](#source-d3) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | language | SPECIAL makes affected bindings dynamic and affected references use the current dynamic binding, including called functions that reference it as special. A local declaration is shadowed by an inner ordinary binding; a global proclamation affects all bindings/references of that variable. | [D7](#source-d7) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | Nested LET bindings can reuse ordinary variable names; LET* later initializers see prior bindings. FLET locally shadows function names but its definitions see the outer function environment. Constant-variable rebinding is undefined; SPECIAL proclamations change the binding kind. | [S23](../profiles/common-lisp.md#source-s23), [D3](#source-d3), [D5](#source-d5), [D7](#source-d7) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | partial | LET/LET* without an initializer bind NIL, so a branch that omits later assignment leaves NIL rather than an uninitialized lexical slot. A conflicting type declaration is already violated at entry. SYMBOL-VALUE should signal UNBOUND-VARIABLE on an unbound dynamic/global read; this is not branch-sensitive definite-assignment analysis. | [S23](../profiles/common-lisp.md#source-s23), [D8](#source-d8) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | DEFCONSTANT and reserved constant variables provide named constants distinct from ordinary runtime LET bindings. A top-level definition must be recognized by the compiler; its initializer may run at compile time, load time, or both and must yield a compatible value. This does not promise general constant evaluation of arbitrary code. | [D5](#source-d5), [D9](#source-d9) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | IF evaluates its test and only the selected branch, returning that branch's values. NIL is false; other objects are true. An omitted else branch yields NIL. COND is the documented multi-branch equivalent; effects in an unselected branch do not run. | [S22](../profiles/common-lisp.md#source-s22) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | AND and OR evaluate forms left-to-right and stop at the first false or true primary value respectively. Skipped forms do not execute. Only the final form can pass through multiple values; empty AND is T and empty OR is NIL. | [D10](#source-d10), [D11](#source-d11) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | DEFUN creates a named global function with a lambda list; direct function forms evaluate arguments then invoke it. Body forms run sequentially and the last supplies returned values. The operator-definition lookup can occur before, during, or after argument evaluation. | [D2](#source-d2), [D12](#source-d12) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | RETURN-FROM exits the implicit block named for a DEFUN (or a lexical explicit BLOCK), carrying multiple values. The target must still have dynamic extent; invoking an escaped closure after the block ended is invalid. Cleanup can itself transfer control and supersede a pending return. | [D2](#source-d2), [D13](#source-d13), [D14](#source-d14) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | DEFUN documents self recursion; LABELS places local function definitions in their own and each other's scope, enabling mutual recursion. FLET does not provide recursive reference to its own new definitions. Ordinary recursion alone gives no implementation-independent stack bound. | [D2](#source-d2), [D3](#source-d3) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | language | SETQ is a value-producing form: it returns the primary value of its last right-hand form, or NIL for no pairs, and can be nested in another form. Pairs assign sequentially; this is not a tuple of all assigned results. | [D6](#source-d6) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | language | Ordinary function argument forms evaluate left-to-right, but lookup of the named function's definition is unspecified relative to those evaluations. LET initializers run left-to-right before parallel binding; LET* interleaves evaluation/binding. Special operators and macros follow their own documented rules, not universal eager evaluation. | [D12](#source-d12), [S23](../profiles/common-lisp.md#source-s23) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | DO/DO* check the termination test before every body, including before the first, so zero iterations are possible. Extended LOOP WHILE placed before DO is the documented pre-test form; a true termination test or false WHILE condition ends iteration. | [S21](../profiles/common-lisp.md#source-s21), [D20](#source-d20) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | language | Extended LOOP evaluates WHILE/UNTIL at their source position; placing the test after DO or accumulation executes that earlier work before testing. The inspected example collects the terminal value before WHILE stops. Independent iteration clauses can still exhaust before that body; this is not a separate DO-WHILE keyword. | [D19](#source-d19), [D20](#source-d20) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | DOTIMES evaluates an integer count once and visits 0 through count-1; a nonpositive count gives zero iterations. Its result form sees the number of body executions. Whether each iteration establishes a fresh variable binding is implementation-dependent, affecting captured variables. | [D17](#source-d17) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | DOLIST evaluates its list source and visits elements in order, with NIL bound for its normal result form. RETURN exits early with values. Fresh versus reused iteration bindings are implementation-dependent; this list-specific macro is not a universal iterator protocol. | [D4](#source-d4) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | Simple LOOP repeats its compound forms without a termination test. DO with NIL as its end test is also explicitly documented as the forever idiom. RETURN, an outer GO, THROW or failure can terminate execution; no progress or resource bound follows. | [D18](#source-d18), [S21](../profiles/common-lisp.md#source-s21) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | RETURN exits the implicit NIL block of DO/DOTIMES/DOLIST. An extended LOOP RETURN clause also exits immediately and skips FINALLY. Target naming matters: a named LOOP is exited by its named block or its RETURN clause, not an assumed inner NIL block. | [S21](../profiles/common-lisp.md#source-s21), [D17](#source-d17), [D21](#source-d21) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | partial | DO-family bodies are implicit TAGBODY forms. GO to a programmer-placed trailing body tag skips the remaining statements, then normal body completion performs stepping and the next end test. This uses the documented GO/body-end semantics, not a dedicated CONTINUE loop keyword; CONTINUE as a restart is a different facility. | [S21](../profiles/common-lisp.md#source-s21), [D15](#source-d15), [D16](#source-d16), [D23](#source-d23) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | language | LOOP NAMED establishes an enclosing named BLOCK; RETURN-FROM can target that specific outer loop. It must be the first LOOP clause, with one name. Equal inner block names shadow outer ones, and the target's dynamic extent must remain active. | [D21](#source-d21), [D13](#source-d13), [D14](#source-d14) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | language | RETURN/RETURN-FROM or a LOOP RETURN clause can deliver zero or more values from an early exit. DO's normal result forms supply its normal values instead. A cleanup transfer can replace the pending exit; epilogue values are not automatically combined with an early return. | [S21](../profiles/common-lisp.md#source-s21), [D14](#source-d14), [D21](#source-d21) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | partial | The SBCL 2.6.9 manual documents deallocation of the caller frame for tail-position calls, but DEBUG greater than 2 disables this optimization. This is a named compiler-policy contract, not a guarantee for arbitrary ANSI Common Lisp implementations or all recursion, cleanup contexts, heap usage or debugging modes. | [S6](../profiles/common-lisp.md#source-s6) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | DO documents nested iterations with distinct local bindings and RETURN-FROM escaping a surrounding function. BLOCK and TAGBODY targets are lexical: an inner same-name target shadows the outer one, while differently named outer targets remain addressable during their dynamic extent. | [S21](../profiles/common-lisp.md#source-s21), [D13](#source-d13), [D15](#source-d15) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | language | LOOP FINALLY is an explicit normal-completion epilogue. RETURN/RETURN-FROM, GO, THROW and certain value-test exits bypass it. WHILE/UNTIL exhaustion and LOOP-FINISH reach it, so FINALLY distinguishes normal from those abrupt exits but is neither universal cleanup nor exclusively natural exhaustion. | [D19](#source-d19), [D21](#source-d21), [D22](#source-d22) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | Inspected LOOP's complete clause grammar/termination rules and ASSERT's runtime correction/retest mechanism. They establish tests and assertions, not a documented checker for both invariant preservation and progress obligations. A provider/subset proof route remains unqualified; B1/B4 must retain explicit obligations until a pinned checker documents loop translation, decrease checks and escape coverage. | [D18](#source-d18), [D19](#source-d19), [D23](#source-d23) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | language | GO jumps to an EQL tag in a lexically enclosing TAGBODY; the innermost matching tag wins. Tags have dynamic extent: an absent or already-exited target is invalid. It cannot jump into an arbitrary lexical binding scope; DO permits body tags but excludes GO there from its variable specifiers, end test and result forms. | [D15](#source-d15), [D16](#source-d16), [S21](../profiles/common-lisp.md#source-s21) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | standard_library | MAKE-ARRAY supports dimensions, adjustment and displaced shared storage; eligibility restrictions apply. | [S8](../profiles/common-lisp.md#source-s8) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | MAKE-ARRAY supports dimensions, adjustment and displaced shared storage; eligibility restrictions apply. | [S8](../profiles/common-lisp.md#source-s8) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | standard_library | MAKE-ARRAY supports dimensions, adjustment and displaced shared storage; eligibility restrictions apply. | [S8](../profiles/common-lisp.md#source-s8) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | standard_library | MAKE-ARRAY supports dimensions, adjustment and displaced shared storage; eligibility restrictions apply. | [S8](../profiles/common-lisp.md#source-s8) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | language | Lists are cons chains; dotted and circular chains are also represented. | [D1](#source-d1) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | Hash-table equality tests and growth hints are specified separately. | [S9](../profiles/common-lisp.md#source-s9) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.set](../detail-features/f04.md#f04set) Sets | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | Initial-element repeats one value; initial-contents instead supplies matching dimensions. | [S8](../profiles/common-lisp.md#source-s8) |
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
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | partial | Binary stream READ-BYTE uses declared stream element types; text remains distinct. | [S11](../profiles/common-lisp.md#source-s11) |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | partial | Strings are character vectors; this alone does not specify Unicode grapheme slicing. | [S10](../profiles/common-lisp.md#source-s10) |
| [F05.substring_search](../detail-features/f05.md#f05substring_search) Substring searching | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.split_join](../detail-features/f05.md#f05split_join) Text splitting and joining | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.numeric_conversion](../detail-features/f05.md#f05numeric_conversion) Number parsing and formatting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.locale_collation](../detail-features/f05.md#f05locale_collation) Locale aware text ordering | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.encoding_conversion](../detail-features/f05.md#f05encoding_conversion) Text encoding conversion | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.base_encoding](../detail-features/f05.md#f05base_encoding) Base encoding of binary data | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F06

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F06.signed_integer](../detail-features/f06.md#f06signed_integer) Signed fixed width integers | partial | Integer includes unbounded bignums and implementation-dependent fixnums, not one universal machine width. | [S12](../profiles/common-lisp.md#source-s12) |
| [F06.unsigned_integer](../detail-features/f06.md#f06unsigned_integer) Unsigned fixed width integers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.checked_arithmetic](../detail-features/f06.md#f06checked_arithmetic) Checked integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.wrapping_arithmetic](../detail-features/f06.md#f06wrapping_arithmetic) Wrapping integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.saturating_arithmetic](../detail-features/f06.md#f06saturating_arithmetic) Saturating integer arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | partial | Integer includes unbounded bignums and implementation-dependent fixnums, not one universal machine width. | [S12](../profiles/common-lisp.md#source-s12) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | language | Numeric tower distinguishes exact ratios, floats and complex values. | [S13](../profiles/common-lisp.md#source-s13) |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | language | Numeric tower distinguishes exact ratios, floats and complex values. | [S13](../profiles/common-lisp.md#source-s13) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | language | Numeric tower distinguishes exact ratios, floats and complex values. | [S13](../profiles/common-lisp.md#source-s13) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Lambda/function values and lexical callbacks are supported. | [S1](../profiles/common-lisp.md#source-s1), [S4](../profiles/common-lisp.md#source-s4) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Lambda/function values and lexical callbacks are supported. | [S1](../profiles/common-lisp.md#source-s1), [S4](../profiles/common-lisp.md#source-s4) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Lambda/function values and lexical callbacks are supported. | [S1](../profiles/common-lisp.md#source-s1), [S4](../profiles/common-lisp.md#source-s4) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Lambda/function values and lexical callbacks are supported. | [S1](../profiles/common-lisp.md#source-s1), [S4](../profiles/common-lisp.md#source-s4) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | partial | MAP traverses sequences in order to the shortest input; not a resumable generator protocol. | [S14](../profiles/common-lisp.md#source-s14) |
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
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | language | Ordinary lambda lists offer optional, rest and keyword arguments with defaults. | [S1](../profiles/common-lisp.md#source-s1) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | language | Ordinary lambda lists offer optional, rest and keyword arguments with defaults. | [S1](../profiles/common-lisp.md#source-s1) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | language | Ordinary lambda lists offer optional, rest and keyword arguments with defaults. | [S1](../profiles/common-lisp.md#source-s1) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | language | CLOS provides instance slots and generic initialization protocols. | [S2](../profiles/common-lisp.md#source-s2) |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | language | CLOS provides instance slots and generic initialization protocols. | [S2](../profiles/common-lisp.md#source-s2) |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | language | CLOS provides instance slots and generic initialization protocols. | [S2](../profiles/common-lisp.md#source-s2) |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Generic methods dispatch on specialized arguments; method combination orders applicable methods. | [S7](../profiles/common-lisp.md#source-s7), [S15](../profiles/common-lisp.md#source-s15) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | language | Generic methods dispatch on specialized arguments; method combination orders applicable methods. | [S7](../profiles/common-lisp.md#source-s7), [S15](../profiles/common-lisp.md#source-s15) |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | partial | Generic method protocols supply reusable behavior; no static interface conformance claim. | [S7](../profiles/common-lisp.md#source-s7) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | Generic methods dispatch on specialized arguments; method combination orders applicable methods. | [S7](../profiles/common-lisp.md#source-s7), [S15](../profiles/common-lisp.md#source-s15) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | language | Class precedence and next-method ordering govern inherited specialized behavior. | [S7](../profiles/common-lisp.md#source-s7), [S15](../profiles/common-lisp.md#source-s15) |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | language | Class precedence and next-method ordering govern inherited specialized behavior. | [S7](../profiles/common-lisp.md#source-s7), [S15](../profiles/common-lisp.md#source-s15) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | partial | SBCL compiler inference/optimization depends on policies, not static parametric generics. | [S6](../profiles/common-lisp.md#source-s6) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | partial | SBCL compiler inference/optimization depends on policies, not static parametric generics. | [S6](../profiles/common-lisp.md#source-s6) |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.structural_typing](../detail-features/f16.md#f16structural_typing) Structural typing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F16.union_types](../detail-features/f16.md#f16union_types) Union types | partial | DEFTYPE computes derived type specifiers; not dependent proof checking. | [S24](../profiles/common-lisp.md#source-s24) |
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
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | partial | DEFTYPE computes derived type specifiers; not dependent proof checking. | [S24](../profiles/common-lisp.md#source-s24) |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | partial | Packages import/export/shadow symbols; package visibility is not an access-security boundary. | [S16](../profiles/common-lisp.md#source-s16) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | partial | Packages import/export/shadow symbols; package visibility is not an access-security boundary. | [S16](../profiles/common-lisp.md#source-s16) |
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
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | language | UNWIND-PROTECT runs cleanup on nonlocal exit; acquisition must be protected correctly. | [S5](../profiles/common-lisp.md#source-s5) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | language | UNWIND-PROTECT runs cleanup on nonlocal exit; acquisition must be protected correctly. | [S5](../profiles/common-lisp.md#source-s5) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | partial | SBCL asynchronous termination and interruptible cleanup need extra discipline. | [S6](../profiles/common-lisp.md#source-s6) |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | tooling | SBCL provides managed collection and implementation-specific allocation/collection controls. | [S6](../profiles/common-lisp.md#source-s6) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | tooling | SBCL provides managed collection and implementation-specific allocation/collection controls. | [S6](../profiles/common-lisp.md#source-s6) |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | tooling | SBCL foreign interfaces expose implementation-specific unsafe lifetime boundaries. | [S6](../profiles/common-lisp.md#source-s6) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | tooling | SBCL foreign interfaces expose implementation-specific unsafe lifetime boundaries. | [S6](../profiles/common-lisp.md#source-s6) |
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
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | Condition handlers may decline or choose dynamically available recovery restarts. | [S3](../profiles/common-lisp.md#source-s3), [S4](../profiles/common-lisp.md#source-s4) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | language | Condition handlers may decline or choose dynamically available recovery restarts. | [S3](../profiles/common-lisp.md#source-s3), [S4](../profiles/common-lisp.md#source-s4) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | partial | Runtime type declarations and conditions are not mechanically proved application contracts. | [S6](../profiles/common-lisp.md#source-s6) |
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
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | SBCL thread/synchronization extensions are implementation facilities, not ANSI-wide guarantees. | [S6](../profiles/common-lisp.md#source-s6) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | SBCL thread/synchronization extensions are implementation facilities, not ANSI-wide guarantees. | [S6](../profiles/common-lisp.md#source-s6) |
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
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | partial | GENSYM supplies fresh symbols; ordinary macros are not automatically hygienic. | [S17](../profiles/common-lisp.md#source-s17), [S18](../profiles/common-lisp.md#source-s18) |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | language | DEFMACRO expands forms at compile time; expansion must terminate. | [S17](../profiles/common-lisp.md#source-s17) |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | tooling | Selected SBCL introspection/debugger facilities inspect runtime state. | [S6](../profiles/common-lisp.md#source-s6) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | tooling | Selected SBCL introspection/debugger facilities inspect runtime state. | [S6](../profiles/common-lisp.md#source-s6) |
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
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | partial | ASDF builds/loads systems; dependency installation belongs to separate tools. | [S19](../profiles/common-lisp.md#source-s19), [S20](../profiles/common-lisp.md#source-s20) |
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
| [F32.test_runner](../detail-features/f32.md#f32test_runner) Test execution | tooling | ASDF test operations execute system-declared tests, not implicit coverage guarantees. | [S19](../profiles/common-lisp.md#source-s19), [S20](../profiles/common-lisp.md#source-s20) |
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
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | tooling | SBCL native compilation and runtime foreign integration are implementation-specific. | [S6](../profiles/common-lisp.md#source-s6) |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | tooling | SBCL native compilation and runtime foreign integration are implementation-specific. | [S6](../profiles/common-lisp.md#source-s6) |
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

[Common Lisp lists](https://www.lispworks.com/documentation/HyperSpec/Body/t_list.htm)

Inspected: Cons chains, proper/dotted/circular lists and representation.

Limits: Documentary semantics only; no comparator execution, benchmark or production qualification.

## Source D2

[Common Lisp DEFUN](https://www.lispworks.com/documentation/HyperSpec/Body/m_defun.htm)

Inspected: Global named functions, parameter/result forms and recursive example.

Limits: Primary documentation inspected, not executed; this is not a portability, performance or complete-library claim.

## Source D3

[Common Lisp FLET and LABELS](https://www.lispworks.com/documentation/HyperSpec/Body/s_flet_.htm)

Inspected: FLET excludes own definition scope; LABELS includes definitions and supports mutual recursion.

Limits: Primary documentation inspected, not executed; this is not a portability, performance or complete-library claim.

## Source D4

[Common Lisp DOLIST](https://www.lispworks.com/documentation/HyperSpec/Body/m_dolist.htm)

Inspected: Ordered list traversal, result and RETURN behavior, implementation-dependent iteration bindings.

Limits: Primary documentation inspected, not executed; this is not a portability, performance or complete-library claim.

## Source D5

[Common Lisp DEFCONSTANT](https://www.lispworks.com/documentation/HyperSpec/Body/m_defcon.htm)

Inspected: Global constant variable assignment/rebinding restrictions and undefined-consequence boundaries.

Limits: Primary documentation inspected, not executed; this is not a portability, performance or complete-library claim.

## Source D6

[ANSI CL SETQ](https://www.lispworks.com/documentation/HyperSpec/Body/s_setq.htm)

Inspected: Assignment to lexical/dynamic variables, sequential pairs, primary value of last form; symbol-macro exception.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D7

[ANSI CL SPECIAL declaration](https://www.lispworks.com/documentation/HyperSpec/Body/d_specia.htm)

Inspected: Dynamic binding and references, local shadowing versus global proclamation, cross-function examples.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D8

[ANSI CL SYMBOL-VALUE](https://www.lispworks.com/documentation/HyperSpec/Body/f_symb_5.htm)

Inspected: Value-cell access, cannot see lexical variables; unbound-variable read diagnostic wording.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D9

[ANSI CL constant variables](https://www.lispworks.com/documentation/HyperSpec/Body/03_abaac.htm)

Inspected: Section 3.1.2.1.1.3: named constants, keywords, and undefined assignment/rebinding.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D10

[ANSI CL AND](https://www.lispworks.com/documentation/HyperSpec/Body/m_and.htm)

Inspected: Left-to-right short circuit, skipped ELT example, final multiple values and empty identity.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D11

[ANSI CL OR](https://www.lispworks.com/documentation/HyperSpec/Body/m_or.htm)

Inspected: First true primary value, skipped forms, final multiple values and empty NIL.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D12

[ANSI CL function forms](https://www.lispworks.com/documentation/HyperSpec/Body/03_ababc.htm)

Inspected: Section 3.1.2.1.2.3: left-to-right argument evaluation versus unspecified operator-definition lookup timing.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D13

[ANSI CL BLOCK](https://www.lispworks.com/documentation/HyperSpec/Body/s_block.htm)

Inspected: Lexical named exits, shadowing, dynamic extent and one exit; nested-block examples.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D14

[ANSI CL RETURN-FROM](https://www.lispworks.com/documentation/HyperSpec/Body/s_ret_fr.htm)

Inspected: Control and multiple values; expired-block invalid example; UNWIND-PROTECT can replace pending return.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D15

[ANSI CL TAGBODY](https://www.lispworks.com/documentation/HyperSpec/Body/s_tagbod.htm)

Inspected: Labels, sequential statements, lexical scope/dynamic extent, outer target shadowing, implicit loop tagbodies.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D16

[ANSI CL GO](https://www.lispworks.com/documentation/HyperSpec/Body/s_go.htm)

Inspected: Innermost visible tag target, invalid missing or expired target, transfer through enclosing tagbodies.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D17

[ANSI CL DOTIMES](https://www.lispworks.com/documentation/HyperSpec/Body/m_dotime.htm)

Inspected: Count evaluated once, integers 0 through count-1, nonpositive zero trips, result form, GO tags and per-iteration binding uncertainty.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D18

[ANSI CL LOOP syntax](https://www.lispworks.com/documentation/HyperSpec/Body/m_loop.htm)

Inspected: Simple unconditional and extended forms; named, arithmetic, collection, termination and conditional clauses; examples.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D19

[ANSI CL LOOP termination clauses](https://www.lispworks.com/documentation/HyperSpec/Body/06_ad.htm)

Inspected: Section 6.1.4: WHILE/UNTIL source position, epilogue, early predicates, LOOP-FINISH and distinction from RETURN.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D20

[ANSI CL pre/post-positioned loop tests](https://www.lispworks.com/documentation/HyperSpec/Body/06_adc.htm)

Inspected: Section 6.1.4.3: WHILE before body and after collection, including final qualifying iteration.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D21

[ANSI CL LOOP control transfer](https://www.lispworks.com/documentation/HyperSpec/Body/06_aga.htm)

Inspected: Section 6.1.7.1: NAMED first clause, implicit named block, RETURN values and skipped FINALLY.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D22

[ANSI CL LOOP initial/final execution](https://www.lispworks.com/documentation/HyperSpec/Body/06_agb.htm)

Inspected: Section 6.1.7.2: normal epilogue versus RETURN/GO/THROW and predicate exits; FINALLY is not unconditional cleanup.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.

## Source D23

[ANSI CL ASSERT](https://www.lispworks.com/documentation/HyperSpec/Body/m_assert.htm)

Inspected: Runtime test, correctable error, CONTINUE restart and repeated evaluation of test/places; not a loop proof system.

Limits: ANSI Common Lisp semantics through the HyperSpec; documentary review only, not execution or implementation qualification.
