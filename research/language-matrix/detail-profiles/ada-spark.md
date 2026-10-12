# Ada/SPARK detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/ada-spark.md) · [Detail owner](../details/ada-spark.json)

Reviewed: 2026-10-12 UTC. Scope: Ada 2022 ARM (AdaCore-hosted) and AdaCore tutorials read 2026-10-12; SPARK User's Guide 28.0w; SPARK verification is an explicitly smaller analyzable subset.

Targeted granular documentary review. Omitted cells remain unknown, not inherited from broad features. No new execution; ecosystem APIs do not become core-language guarantees. 2026-10-12 check: rechecked 8 priority-family claims plus negatives and versions; corrected 2 (F24.contracts and F24.invariants: tooling → language, from RM 6.1.1/7.3.2, D27/D28); filled 25 priority-family questions (plus F04.unstable_sort recorded as unknown), F19 ownership and F28.derivation from S2/S6 and D2, D22-D37; no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | Ada 2022 variable objects can be reassigned with := through a nonlimited variable view; assignment is distinct from modifying an object reached through an access value. Subtype conversion/checks can fail; limited objects are not generally assignable. | [D5](#source-d5), [D12](#source-d12) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | language | A constant declaration supplies a constant view and prohibits ordinary assignment to it. Initialization can execute at run time; constancy is not transitive through access values, and RM 3.3 identifies controlled/immutably-limited component exceptions to simple never-changes reasoning. | [D5](#source-d5), [D6](#source-d6) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | Ada 2022 names are resolved through declarative regions, scope and visibility; a nested declaration is visible in its lexical region, subject to declaration order, privacy and hiding, not the current caller's local environment. | [D7](#source-d7), [D8](#source-d8) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | absent | Ada 2022 RM 8.2/8.3 define declaration scope and visibility by source regions. Ordinary identifier lookup has no dynamically scoped caller-local binding form; dispatching calls and explicitly passed access values are different mechanisms. | [D7](#source-d7), [D8](#source-d8) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | An inner homograph can hide an outer declaration from direct visibility. Overloadable declarations are distinguished by profiles; two nonoverridable homographs are not generally permitted immediately within one declarative region. This is not unrestricted same-block redeclaration. | [D8](#source-d8) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | tooling | GNATprove's SPARK Bronze flow analysis checks initialization across analyzed control flow; this is not an Ada-wide definite-assignment rule. Ada objects can have defaults, but ordinary scalar objects need not receive a defined initial value. Skip_Flow_And_Proof excludes analysis; exceptional/error-ending paths and Relaxed_Initialization require the documented stronger proof treatment. | [S1](../profiles/ada-spark.md#source-s1), [D5](#source-d5) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | Ada distinguishes named numbers (numeric values determined at compile time) from constant objects, whose initialization may execute at elaboration. Both differ from a reassignable variable; neither category alone guarantees deep immutability of referenced objects. | [D6](#source-d6), [D5](#source-d5) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | Ada 2022 has if/elsif/else and discrete case statements, plus parenthesized if/case expressions. Conditions choose only the selected branch; expression alternatives must satisfy type and coverage rules, and evaluation/conversion may raise exceptions. | [D21](#source-d21), [D20](#source-d20) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | Boolean and then/or else evaluate the left operand first and skip an unneeded right operand. Ordinary and/or are different operators, not a portable short-circuit guard; use the explicit short-circuit forms when the right side has effects or requires a safety precondition. | [D21](#source-d21) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | Named functions accept parameters and return a typed result through direct calls; procedures have no function result. Calls evaluate actuals/defaults before executing the body, but argument ordering is arbitrary. Result conversion and parameter checks can fail. | [D11](#source-d11), [D4](#source-d4) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | language | A simple or extended return completes the innermost applicable callable construct; it can precede later statements, and a function return supplies a result. The result is evaluated/converted (and extended-return statements completed) before successful return, so return is not an infallible raw jump. | [D4](#source-d4) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | Ada supports self/mutually recursive subprogram calls; mutually dependent declarations can use forward specifications. This is general Ada capability, not a claim that every restriction profile or SPARK proof admits arbitrary recursion, proves termination or bounds stack use. | [S3](../profiles/ada-spark.md#source-s3), [D11](#source-d11) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | absent | Ada 2022 := is an assignment statement requiring a variable target, not an expression production. Conditional/declare expressions do not turn assignment into a value-producing operator; a function with effects is a call, not an assignment expression. | [D9](#source-d9), [D12](#source-d12) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | language | RM 4.5 and 6.4 allow arbitrary evaluation order for ordinary operator operands and the called name/actual parameters; syntactic left association does not imply left-to-right effects. Short-circuit forms and conditional branch selection provide specific ordering/skip guarantees. Split effectful operands into statements when order matters. | [D10](#source-d10), [D11](#source-d11), [D21](#source-d21), [D20](#source-d20) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | while tests its Boolean condition before each iteration, so the body can run zero times. The test and body can raise exceptions or transfer control; no termination or cost bound follows merely from the syntax. | [D13](#source-d13) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | constructible | RM 5.5's documented bare-loop example executes Get before exit when. Placing the exit test after the intended body gives body-before-test behavior without a distinct do/while keyword. Earlier exceptions or transfers can still prevent reaching that test. | [D13](#source-d13), [D15](#source-d15) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | Sequential for iterates every value of an elaborated discrete subtype/range, including its bounds; a null range runs zero times and reverse changes direction. The loop parameter is a constant local to the body. Ada 2022 parallel iteration must not be mistaken for sequential visitation order. | [D13](#source-d13) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | language | Ada 2022 for ... of traverses arrays or iterable containers, while generalized iterators use cursor operations. Reverse requires the reversible protocol; array/container element views can be variable or constant. SPARK 28.0w replaces Ada.Iterator_Interfaces with its restricted Iterable aspect and side-effect-free iterator functions; it is not all Ada iterator support. | [D14](#source-d14), [D17](#source-d17) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | language | A bare loop has no iteration condition and repeats its statement sequence until a transfer such as exit/return or an exception leaves it. This is unconditional repetition, not a guarantee that execution never fails or consumes bounded resources. | [D13](#source-d13), [D15](#source-d15) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | language | exit, optionally with when, leaves an enclosing loop early; without a name it targets the innermost loop. The condition is evaluated at the exit statement, and the transfer completes intervening compound statements rather than supplying a loop result. | [D15](#source-d15) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | constructible | AdaCore documents goto Continue to a label at the end of the loop body as a skip-to-next-iteration construction; there is no dedicated continue keyword in this mechanism. Normal subsequent loop stepping/testing still occurs. SPARK's forward-goto restriction must also hold. | [D19](#source-d19), [D16](#source-d16), [D17](#source-d17) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | language | A loop statement identifier can be named by exit, optionally with when, to leave that particular enclosing loop. It must enclose the exit; it cannot jump out across a nested callable body to a caller's loop. | [D13](#source-d13), [D15](#source-d15) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | absent | The Ada 2022 exit grammar permits only an optional enclosing-loop name and Boolean when condition, not a returned value. Updating an accumulator or returning from the surrounding function is distinct from a value-yielding loop exit. | [D15](#source-d15) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | unknown | Investigated RM 6.4/6.5 call/return semantics and GNAT 28.0w optimization-level guidance; neither inspected route establishes bounded stack for a specified tail-call class. Optimization varies by release/target. Do not rely on tail recursion for resource bounds; next obtain a pinned backend tail-call contract including finalization/exception cases. | [D11](#source-d11), [D4](#source-d4), [D18](#source-d18) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | Loop bodies contain statement sequences and can nest. Each range loop declares its own constant parameter; ordinary hiding rules apply. Unnamed exit targets the innermost loop and named exit selects an enclosing loop, so binding and exit targets are independently scoped. | [D13](#source-d13), [D15](#source-d15), [D8](#source-d8) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | absent | Ada 2022 loop syntax has no exhaustion-only else/completion clause. Code after end loop runs after normal completion and a local exit alike; distinguishing them requires explicit state or another construction, not native loop-else syntax. | [D13](#source-d13), [D15](#source-d15) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | tooling | SPARK 28.0w Loop_Invariant and numeric/structural Loop_Variant pragmas express preservation/progress obligations for GNATprove. Invariants are proof cut points; runtime checks depend on assertion policy and can raise Assertion_Error, while structural variants have proof-specific restrictions. Syntax or a Bronze flow result alone is not completed termination proof. | [D17](#source-d17), [S1](../profiles/ada-spark.md#source-s1) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | language | Ada goto names a reachable statement label: the target's innermost statement sequence must enclose the goto, excluding jumps into nested/sibling sequences or across callable boundaries. Leaving compounds completes them. SPARK 28.0w further requires a forward jump in that sequence; Ada's more general goto is not automatically SPARK-valid. | [D16](#source-d16), [D17](#source-d17) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | Record types declare named typed components with optional defaults; values are built with positional or named aggregates. | [D32](#source-d32) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | language | Discriminated records with variant parts carry different component sets per discriminant value; reading a component absent from the current variant raises Constraint_Error at run time. | [D33](#source-d33) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | language | Enumeration types declare named literals; they are distinct discrete types, not integers, and work as case selectors and loop ranges. | [D34](#source-d34) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | partial | case selects on a discrete value and variant parts select components by discriminant; there is no structural pattern matching that binds parts of composite values. | [D23](#source-d23), [D33](#source-d33) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | language | Case statements must cover every value of the selector's subtype (or base range) exactly once, explicitly or by a final others; integer-like formal selectors require others. An uncovered run-time value raises Constraint_Error. | [D23](#source-d23) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | language | Ada 2022 delta aggregates (Base with delta Field => Value) copy a base value and assign selected record or array components, with discriminant and index checks. | [D24](#source-d24) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | language | A discrete_choice_list combines several static choices for one alternative (when 3 \| 4 =>); no bindings are involved. | [D23](#source-d23) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | language | Constrained arrays have fixed discrete bounds and contiguous elements; unconstrained array types acquire bounds for each object. | [D3](#source-d3) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | standard_library | Generic container families include vectors and hashed/ordered maps and sets; each has its own cursor rules. | [S12](../profiles/ada-spark.md#source-s12) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | language | A slice denotes consecutive components of a one-dimensional array; a slice of a variable is a variable (assignable view), of a constant a constant. Non-null slices outside the prefix's index range raise Constraint_Error. | [D36](#source-d36) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | standard_library | Ada.Containers.Doubly_Linked_Lists provides bidirectional cursors and front/back operations; not automatically SPARK-admissible. | [D2](#source-d2) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | Generic container families include vectors and hashed/ordered maps and sets; each has its own cursor rules. | [S12](../profiles/ada-spark.md#source-s12) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | standard_library | Generic container families include vectors and hashed/ordered maps and sets; each has its own cursor rules. | [S12](../profiles/ada-spark.md#source-s12) |
| [F04.set](../detail-features/f04.md#f04set) Sets | standard_library | Generic container families include vectors and hashed/ordered maps and sets; each has its own cursor rules. | [S12](../profiles/ada-spark.md#source-s12) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | standard_library | Ada.Containers.Doubly_Linked_Lists provides bidirectional cursors and front/back operations; not automatically SPARK-admissible. | [D2](#source-d2) |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | standard_library | Containers.Unbounded_Priority_Queues provides a task-safe protected queue ordered by Get_Priority/Before; equivalent priorities stay FIFO, and Dequeue_Only_High_Priority removes conditionally. | [D37](#source-d37) |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | standard_library | Tampering prohibitions protect active cursors/references; forbidden mutations can raise Program_Error. | [D2](#source-d2) |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | Containers.Vectors.To_Vector (New_Item, Length) fills a new vector with copies of New_Item; To_Vector (Length) uses empty elements. | [D26](#source-d26) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | Generic_Array_Sort, Generic_Constrained_Array_Sort, Generic_Sort (index-based Before/Swap) and Vectors.Generic_Sorting.Sort reorder in place; Implementation Advice asks for worst case O(N**2) or better and minimal copying/Swap calls. Allocation is not specified. | [D25](#source-d25), [D26](#source-d26) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | Doubly_Linked_Lists.Generic_Sorting.Sort: "The sort is stable", and sorting a list never copies elements (nodes are relinked). | [D2](#source-d2) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | unknown | Array sorts (A.18.26) and Vectors.Generic_Sorting.Sort state no stability property either way; only the list sort is declared stable. | [D25](#source-d25), [D26](#source-d26) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | The "<" actual should define a strict weak ordering; otherwise Generic_Array_Sort's behavior is unspecified. The number of calls is unspecified and exceptions raised by "<" propagate to the caller. | [D25](#source-d25), [D26](#source-d26) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | Vectors.Find/Find_Index and List Find/Reverse_Find return the first equal element in search order, or No_Element/No_Index when none is found. | [D26](#source-d26), [D2](#source-d2) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.unicode_text](../detail-features/f05.md#f05unicode_text) Unicode text | partial | String, Wide_String and Wide_Wide_String have distinct element types; Unicode normalization is not implied. | [S13](../profiles/ada-spark.md#source-s13) |
| [F05.scalar_iteration](../detail-features/f05.md#f05scalar_iteration) Unicode scalar iteration | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.graphemes](../detail-features/f05.md#f05graphemes) Grapheme segmentation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.normalization](../detail-features/f05.md#f05normalization) Unicode normalization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.interpolation](../detail-features/f05.md#f05interpolation) String interpolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.formatting](../detail-features/f05.md#f05formatting) Structured formatting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.regex](../detail-features/f05.md#f05regex) Regular expressions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.binary_packing](../detail-features/f05.md#f05binary_packing) Binary packing and unpacking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F05.text_slicing](../detail-features/f05.md#f05text_slicing) Text slicing | language | String slices use index ranges; they are not automatically borrowed zero-copy views. | [S13](../profiles/ada-spark.md#source-s13) |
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
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Access-to-subprogram types designate subprograms via P'Access and can be stored or passed as parameters; generic formal subprograms are a second route. SPARK allows access-to-subprogram types but their designated subprograms cannot have global inputs or outputs. | [D31](#source-d31), [D22](#source-d22) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Nested subprograms see enclosing declarations and can be passed as anonymous access-to-subprogram parameters (downward closures), e.g. for iterators or numerical integration. | [D31](#source-d31) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | absent | "The accessibility level of P shall not be statically deeper than that of S": access values to nested subprograms cannot outlive their enclosing scope, so only downward closures exist. Implementation-defined attributes were not reviewed. | [D31](#source-d31) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Access-to-subprogram types designate subprograms via P'Access and can be stored or passed as parameters; generic formal subprograms are a second route. SPARK allows access-to-subprogram types but their designated subprograms cannot have global inputs or outputs. | [D31](#source-d31), [D22](#source-d22) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F09.named_arguments](../detail-features/f09.md#f09named_arguments) Named arguments | language | Subprogram calls support named association and declared defaults. | [S3](../profiles/ada-spark.md#source-s3) |
| [F09.default_arguments](../detail-features/f09.md#f09default_arguments) Default arguments | language | Subprogram calls support named association and declared defaults. | [S3](../profiles/ada-spark.md#source-s3) |
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F10

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F10.classes](../detail-features/f10.md#f10classes) Classes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.constructors](../detail-features/f10.md#f10constructors) Construction protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.field_visibility](../detail-features/f10.md#f10field_visibility) Field visibility | language | Package specifications expose interfaces while private parts/bodies hide representation and implementation. | [S4](../profiles/ada-spark.md#source-s4) |
| [F10.opaque_types](../detail-features/f10.md#f10opaque_types) Opaque abstract types | language | Package specifications expose interfaces while private parts/bodies hide representation and implementation. | [S4](../profiles/ada-spark.md#source-s4) |
| [F10.value_semantics](../detail-features/f10.md#f10value_semantics) Value semantics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.object_identity](../detail-features/f10.md#f10object_identity) Reference identity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F10.composition](../detail-features/f10.md#f10composition) Component composition | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F11

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | language | Tagged types support extension and dispatch; interface inheritance differs from multiple concrete parent extension. | [S5](../profiles/ada-spark.md#source-s5) |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | language | Tagged types support extension and dispatch; interface inheritance differs from multiple concrete parent extension. | [S5](../profiles/ada-spark.md#source-s5) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | partial | Generic formal subprograms (with function "<" ...) supply operations as explicit evidence at instantiation (new); there is no implicit instance resolution. | [S6](../profiles/ada-spark.md#source-s6) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F13

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F13.dynamic_dispatch](../detail-features/f13.md#f13dynamic_dispatch) Runtime dispatch | language | Tagged types support extension and dispatch; interface inheritance differs from multiple concrete parent extension. | [S5](../profiles/ada-spark.md#source-s5) |
| [F13.type_erasure](../detail-features/f13.md#f13type_erasure) Existential or erased packages | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.dynamic_loading](../detail-features/f13.md#f13dynamic_loading) Dynamic code loading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.plugin_abi](../detail-features/f13.md#f13plugin_abi) Stable plugin ABI | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.checked_downcast](../detail-features/f13.md#f13checked_downcast) Checked runtime casts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F13.hot_reload](../detail-features/f13.md#f13hot_reload) Live code replacement | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F14

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F14.single_inheritance](../detail-features/f14.md#f14single_inheritance) Single implementation inheritance | language | Tagged types support extension and dispatch; interface inheritance differs from multiple concrete parent extension. | [S5](../profiles/ada-spark.md#source-s5) |
| [F14.multiple_inheritance](../detail-features/f14.md#f14multiple_inheritance) Multiple implementation inheritance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.overriding](../detail-features/f14.md#f14overriding) Method overriding | language | Tagged types support extension and dispatch; interface inheritance differs from multiple concrete parent extension. | [S5](../profiles/ada-spark.md#source-s5) |
| [F14.mixins](../detail-features/f14.md#f14mixins) Mixins | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.delegation](../detail-features/f14.md#f14delegation) Behavior delegation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F14.sealed_hierarchy](../detail-features/f14.md#f14sealed_hierarchy) Sealed hierarchies | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F15

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | language | Generic packages/subprograms instantiate formal types and operations under matching rules. | [S6](../profiles/ada-spark.md#source-s6) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | language | Generic packages/subprograms instantiate formal types and operations under matching rules. | [S6](../profiles/ada-spark.md#source-s6) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | language | Generic packages/subprograms instantiate formal types and operations under matching rules. | [S6](../profiles/ada-spark.md#source-s6) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | language | Generic formal objects (in or in out) parameterize generic units over values, alongside formal types and subprograms; instantiation is explicit. | [S6](../profiles/ada-spark.md#source-s6) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F16

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F16.nominal_typing](../detail-features/f16.md#f16nominal_typing) Nominal type identity | partial | Derived types and constrained subtypes differ; subtype range checks are not unrestricted dependent proofs. | [S9](../profiles/ada-spark.md#source-s9) |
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
| [F17.refinement_types](../detail-features/f17.md#f17refinement_types) Refinement types | partial | Derived types and constrained subtypes differ; subtype range checks are not unrestricted dependent proofs. | [S9](../profiles/ada-spark.md#source-s9) |
| [F17.type_level_functions](../detail-features/f17.md#f17type_level_functions) Type level computation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.linear_types](../detail-features/f17.md#f17linear_types) Linear use checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.proof_terms](../detail-features/f17.md#f17proof_terms) Program proof terms | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.termination_checking](../detail-features/f17.md#f17termination_checking) Termination checking | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F17.session_types](../detail-features/f17.md#f17session_types) Session and protocol types | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F18

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | Package specifications expose interfaces while private parts/bodies hide representation and implementation. | [S4](../profiles/ada-spark.md#source-s4) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Package specifications expose interfaces while private parts/bodies hide representation and implementation. | [S4](../profiles/ada-spark.md#source-s4) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.separate_compilation](../detail-features/f18.md#f18separate_compilation) Separate compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.functors](../detail-features/f18.md#f18functors) Parameterized modules | language | Generic packages/subprograms instantiate formal types and operations under matching rules. | [S6](../profiles/ada-spark.md#source-s6) |
| [F18.cyclic_modules](../detail-features/f18.md#f18cyclic_modules) Recursive modules | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F18.signature_files](../detail-features/f18.md#f18signature_files) Separate interface declarations | language | Package specifications expose interfaces while private parts/bodies hide representation and implementation. | [S4](../profiles/ada-spark.md#source-s4) |

## F19

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F19.affine_ownership](../detail-features/f19.md#f19affine_ownership) Affine ownership | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.moves](../detail-features/f19.md#f19moves) Ownership moves | tooling | SPARK's ownership policy ("As in Rust"): assigning a named access-to-variable moves ownership and the source loses read/write access until reassigned; anonymous access-to-variable borrows exclusively; access-to-constant observers share read-only access; the owner is unusable while borrowers or observers are in scope. GNATprove also checks leaks. Full Ada is not restricted this way. | [D22](#source-d22) |
| [F19.shared_borrow](../detail-features/f19.md#f19shared_borrow) Shared read borrows | tooling | SPARK's ownership policy ("As in Rust"): assigning a named access-to-variable moves ownership and the source loses read/write access until reassigned; anonymous access-to-variable borrows exclusively; access-to-constant observers share read-only access; the owner is unusable while borrowers or observers are in scope. GNATprove also checks leaks. Full Ada is not restricted this way. | [D22](#source-d22) |
| [F19.exclusive_borrow](../detail-features/f19.md#f19exclusive_borrow) Exclusive mutable borrows | tooling | SPARK's ownership policy ("As in Rust"): assigning a named access-to-variable moves ownership and the source loses read/write access until reassigned; anonymous access-to-variable borrows exclusively; access-to-constant observers share read-only access; the owner is unusable while borrowers or observers are in scope. GNATprove also checks leaks. Full Ada is not restricted this way. | [D22](#source-d22) |
| [F19.lifetimes](../detail-features/f19.md#f19lifetimes) Lifetime relations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.regions](../detail-features/f19.md#f19regions) Region based allocation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.copy_semantics](../detail-features/f19.md#f19copy_semantics) Implicit copy contracts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F19.inout](../detail-features/f19.md#f19inout) Inout parameters | language | Parameter modes distinguish in, out and in out; this alone is not a general borrow checker. | [S3](../profiles/ada-spark.md#source-s3) |
| [F19.alias_control](../detail-features/f19.md#f19alias_control) Alias restrictions | tooling | SPARK's ownership policy ("As in Rust"): assigning a named access-to-variable moves ownership and the source loses read/write access until reassigned; anonymous access-to-variable borrows exclusively; access-to-constant observers share read-only access; the owner is unusable while borrowers or observers are in scope. GNATprove also checks leaks. Full Ada is not restricted this way. | [D22](#source-d22) |

## F20

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F20.destructors](../detail-features/f20.md#f20destructors) Deterministic destruction | language | Controlled types provide Initialize/Adjust/Finalize under Ada finalization rules, including scoped cleanup. | [S11](../profiles/ada-spark.md#source-s11) |
| [F20.defer](../detail-features/f20.md#f20defer) Deferred scope actions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | language | Controlled types provide Initialize/Adjust/Finalize under Ada finalization rules, including scoped cleanup. | [S11](../profiles/ada-spark.md#source-s11) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | language | Controlled types provide Initialize/Adjust/Finalize under Ada finalization rules, including scoped cleanup. | [S11](../profiles/ada-spark.md#source-s11) |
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
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | language | Convention/import/export facilities bridge C with explicit representation and lifetime duties. | [S8](../profiles/ada-spark.md#source-s8) |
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
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | Exceptions are declared objects, raised with optional messages and handled in exception parts of any block; unhandled ones propagate to callers. Predefined: Constraint_Error, Program_Error, Storage_Error, Tasking_Error. | [D30](#source-d30) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | partial | "Ada does not require that a subprogram declare every exception it can potentially raise." SPARK assumes subprograms propagate no exceptions unless Exceptional_Cases names them, and GNATprove checks that. | [D30](#source-d30), [S2](../profiles/ada-spark.md#source-s2) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | partial | Propagation is implicit; inside a handler raise; or Ada.Exceptions.Reraise_Occurrence re-raises explicitly. No standard typed result type or forwarding operator was found. | [D30](#source-d30), [D29](#source-d29) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | partial | Exception_Occurrence keeps the identity, a message and implementation-defined information and can be saved or re-raised; the RM does not document cause chaining. | [D29](#source-d29) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | language | 2026-10-12 correction (was grouped as SPARK tooling): Ada 2022 itself defines Pre/Post (and Pre'Class/Post'Class) with 'Old and 'Result; enabled checks run at the call and on return and raise Assertion_Error, subject to the assertion policy. SPARK/GNATprove can additionally prove them for its subset. | [D27](#source-d27), [S1](../profiles/ada-spark.md#source-s1), [S2](../profiles/ada-spark.md#source-s2) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | language | 2026-10-12 correction (was grouped as SPARK tooling): Type_Invariant/Type_Invariant'Class on private types are checked after default initialization, conversion and return from boundary subprograms when the policy enables them; documented gaps include function in parameters. SPARK can prove them for its subset. | [D28](#source-d28), [S1](../profiles/ada-spark.md#source-s1), [S2](../profiles/ada-spark.md#source-s2) |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | tooling | SPARK checks Global/Depends flow specifications (and proves contracts) for its supported subset; assumptions remain explicit. (2026-10-12: contracts and invariants split out as language claims.) | [S1](../profiles/ada-spark.md#source-s1), [S2](../profiles/ada-spark.md#source-s2) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.information_flow](../detail-features/f24.md#f24information_flow) Information flow controls | tooling | SPARK Depends contracts state which outputs depend on which inputs; GNATprove generates missing ones conservatively (all outputs depend on all inputs) and checks the code against them. | [S2](../profiles/ada-spark.md#source-s2) |
| [F24.formal_verification](../detail-features/f24.md#f24formal_verification) Specification based verification | tooling | SPARK checks Global/Depends flow specifications (and proves contracts) for its supported subset; assumptions remain explicit. (2026-10-12: contracts and invariants split out as language claims.) | [S1](../profiles/ada-spark.md#source-s1), [S2](../profiles/ada-spark.md#source-s2) |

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
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | language | Ada tasks, rendezvous and protected objects support concurrency; SPARK support is restricted rather than identical. | [S7](../profiles/ada-spark.md#source-s7), [S1](../profiles/ada-spark.md#source-s1) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | language | Ada tasks, rendezvous and protected objects support concurrency; SPARK support is restricted rather than identical. | [S7](../profiles/ada-spark.md#source-s7), [S1](../profiles/ada-spark.md#source-s1) |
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
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | language | = and /= are predefined for every nonlimited type and compose from components and primitive (possibly user-defined) equality of record components; ordering operators are predefined only for scalar and discrete array types (lexicographic). No user-extensible derivation. | [D35](#source-d35) |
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
| [F31.package_manager](../detail-features/f31.md#f31package_manager) Package management | tooling | Alire resolves crates and records dependency resolution; pins and lockfile policy are tool-specific. | [S14](../profiles/ada-spark.md#source-s14) |
| [F31.lockfile](../detail-features/f31.md#f31lockfile) Dependency lockfiles | tooling | Alire resolves crates and records dependency resolution; pins and lockfile policy are tool-specific. | [S14](../profiles/ada-spark.md#source-s14) |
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
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | language | Convention/import/export facilities bridge C with explicit representation and lifetime duties. | [S8](../profiles/ada-spark.md#source-s8) |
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

## Source D3

[AdaCore: arrays](https://learn.adacore.com/courses/intro-to-ada/chapters/arrays.html)

Inspected: Constrained and unconstrained array types, contiguous elements and discrete bounds.

Limits: Targeted documentary review; no new execution.

## Source D4

[Ada 2022 ARM: return statements](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-6-5.html)

Inspected: Simple/extended returns and applicability to the innermost callable construct.

Limits: Targeted documentary review; no new execution.

## Source D1

[Ada imperative language](https://learn.adacore.com/courses/intro-to-ada/chapters/imperative_language.html)

Inspected: Variable/constant declarations, blocks, if/case, simple/while/range loops and exit.

Limits: Targeted documentary review; no new execution.

## Source D2

[Ada.Containers.Doubly_Linked_Lists](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-A-18-3.html)

Inspected: Generic linked-list cursors, iteration, tampering rules and controlled reference lifetime.

Limits: Targeted documentary review; no new execution.

## Source D5

[Ada 2022 ARM: object declarations](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-3-3-1.html)

Inspected: 3.3.1 declaration syntax, variable/constant views, initialization/defaults, elaboration and checks.

Limits: Ada 2022 normative text, freshly read 2026-10-03; not a compiler/profile conformance run.

## Source D6

[Ada 2022 ARM: objects and named numbers](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-3-3.html)

Inspected: 3.3 definitions of objects, constant/variable views and named numbers; controlled/immutably-limited caveats.

Limits: Ada 2022 normative text, freshly read 2026-10-03; not a compiler/profile conformance run.

## Source D7

[Ada 2022 ARM: scope of declarations](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-8-2.html)

Inspected: 8.2 textual declarative-region scope and visibility boundaries.

Limits: Ada 2022 normative text, freshly read 2026-10-03; not a compiler/profile conformance run.

## Source D8

[Ada 2022 ARM: visibility and hiding](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-8-3.html)

Inspected: 8.3 direct visibility, inner homographs, overloadability and same-region collision restrictions.

Limits: Ada 2022 normative text, freshly read 2026-10-03; not a compiler/profile conformance run.

## Source D9

[Ada 2022 ARM: expressions](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-4-4.html)

Inspected: 4.4 complete expression alternatives; assignment is not an expression production.

Limits: Ada 2022 normative text, freshly read 2026-10-03; not a compiler/profile conformance run.

## Source D10

[Ada 2022 ARM: operators and expression evaluation](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-4-5.html)

Inspected: 4.5 operator association, equivalent function calls and arbitrary operand evaluation order.

Limits: Ada 2022 normative text, freshly read 2026-10-03; not a compiler/profile conformance run.

## Source D11

[Ada 2022 ARM: subprogram calls](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-6-4.html)

Inspected: 6.4 syntax, positional/named/default actuals, arbitrary evaluation order, body execution and return checks.

Limits: Ada 2022 normative text, freshly read 2026-10-03; not a compiler/profile conformance run.

## Source D12

[Ada 2022 ARM: assignment statements](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-5-2.html)

Inspected: 5.2 assignment syntax, nonlimited variable target, subtype conversion/check and statement distinction.

Limits: Ada 2022 normative text, freshly read 2026-10-03; not a compiler/profile conformance run.

## Source D13

[Ada 2022 ARM: loop statements](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-5-5.html)

Inspected: 5.5 grammar, while pretest, discrete range elaboration, constant loop parameter, null/reverse ranges, parallel caveat and documented Get/exit post-test construction.

Limits: Ada 2022 normative text, freshly read 2026-10-03; not a compiler/profile conformance run.

## Source D14

[Ada 2022 ARM: generalized loop iteration](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-5-5-2.html)

Inspected: 5.5.2 iterator forms, reverse/parallel requirements, constant/variable element views; sequential First/Has_Element/Next and exit behavior.

Limits: Ada 2022 normative text, freshly read 2026-10-03; not a compiler/profile conformance run.

## Source D15

[Ada 2022 ARM: exit statements](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-5-7.html)

Inspected: 5.7 exit syntax, enclosing-loop/name restrictions, when condition and completion transfer.

Limits: Ada 2022 normative text, freshly read 2026-10-03; not a compiler/profile conformance run.

## Source D16

[Ada 2022 ARM: goto statements](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-5-8.html)

Inspected: 5.8 enclosing statement-sequence target legality and transfer semantics.

Limits: Ada 2022 normative text, freshly read 2026-10-03; not a compiler/profile conformance run.

## Source D17

[SPARK Reference Manual 28.0w: statements](https://docs.adacore.com/spark2014-docs/html/lrm/statements.html)

Inspected: 5.1-5.8: excluded statement kinds; replacement Iterable protocol and restrictions; Loop_Invariant/Loop_Variant checks, proof cut points and forward-only goto.

Limits: Rolling 28.0w documentation observed 2026-10-03, not a pinned release or proof run; SPARK is not all Ada.

## Source D18

[GNAT User's Guide 28.0w: program execution](https://docs.adacore.com/gnat_ugn-docs/html/gnat_ugn/gnat_ugn/gnat_and_program_execution.html)

Inspected: 6.3.1.3 optimization levels and 6.3.1.4 optimized debugging: optional transformations vary by release/target. Investigated tail-call guarantee route, not established.

Limits: Rolling 28.0w page observed 2026-10-03; no code-generation, stack or backend qualification.

## Source D19

[AdaCore advanced statements: Continue construction](https://learn.adacore.com/courses/advanced-ada/parts/control_flow/statements.html)

Inspected: Use-case Continue: conditional-body alternative, goto to end-of-loop label, and Ada 2012 implicit null at terminal label.

Limits: Documented user-written construction, not native continue syntax; tutorial observed 2026-10-03, not executed.

## Source D20

[Ada 2022 ARM: conditional expressions](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-4-5-7.html)

Inspected: 4.5.7 if/case expression syntax, type/coverage rules and selected-branch dynamic semantics.

Limits: Ada 2022 normative text, freshly read 2026-10-03; not a compiler/profile conformance run.

## Source D21

[AdaCore: statements, declarations and control structures](https://learn.adacore.com/courses/Ada_For_The_CPP_Java_Developer/chapters/04_Statements_Declarations_and_Control_Structures.html)

Inspected: Conditions and Loops sections: if/case, no case fallthrough, explicit short-circuit forms versus and/or, inclusive/null/reverse ranges and array for-of.

Limits: Current primary tutorial observed 2026-10-03; Ada 2022 ARM entries own normative scope, not a cross-toolchain run.

## Source D22

[SPARK User's Guide 28.0w: pointers and ownership](https://docs.adacore.com/spark2014-docs/html/ug/en/source/access.html)

Inspected: Ownership policy: moves on named access-to-variable assignment, borrowing via anonymous access-to-variable, observing via access-to-constant, leak checks, access-to-subprogram restrictions.

Limits: SPARK User's Guide 28.0w page read 2026-10-12; rolling documentation, not a pinned release or proof run; SPARK is not all Ada.

## Source D23

[Ada 2022 RM 5.4 case statements](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-5-4.html)

Inspected: Coverage and no-overlap legality rules, others placement, | choice lists, Constraint_Error for uncovered values.

Limits: Ada 2022 normative text read 2026-10-12; not a compiler/profile conformance run.

## Source D24

[Ada 2022 RM 4.3.4 delta aggregates](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-4-3-4.html)

Inspected: Record/array delta aggregates copy a base value then assign selected components; discriminant and index checks.

Limits: Ada 2022 normative text read 2026-10-12; not a compiler/profile conformance run.

## Source D25

[Ada 2022 RM A.18.26 array sorting](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-A-18-26.html)

Inspected: Generic_Array_Sort, Generic_Constrained_Array_Sort, Generic_Sort; strict weak ordering requirement, unspecified behaviour otherwise, exception propagation, complexity advice.

Limits: Ada 2022 normative text read 2026-10-12; not a compiler/profile conformance run. Implementation Advice is not a requirement.

## Source D26

[Ada 2022 RM A.18.2 Containers.Vectors](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-A-18-2.html)

Inspected: Generic_Sorting.Sort, Find/Find_Index, To_Vector repetition, Reserve_Capacity growth on insert, tampering checks and ambiguous cursors.

Limits: Ada 2022 normative text read 2026-10-12; not a compiler/profile conformance run.

## Source D27

[Ada 2022 RM 6.1.1 preconditions and postconditions](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-6-1-1.html)

Inspected: Pre/Post and class-wide forms, 'Old/'Result, call-site Assertion_Error, assertion-policy enablement.

Limits: Ada 2022 normative text read 2026-10-12; not a compiler/profile conformance run.

## Source D28

[Ada 2022 RM 7.3.2 type invariants](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-7-3-2.html)

Inspected: Type_Invariant/Type_Invariant'Class on private types, check points at initialization, conversion and boundary-subprogram return, documented unchecked cases.

Limits: Ada 2022 normative text read 2026-10-12; not a compiler/profile conformance run.

## Source D29

[Ada 2022 RM 11.4.1 Ada.Exceptions](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-11-4-1.html)

Inspected: Exception_Occurrence, message and implementation-defined information, Save_Occurrence, Reraise_Occurrence, Raise_Exception.

Limits: Ada 2022 normative text read 2026-10-12; not a compiler/profile conformance run. Says nothing about cause chaining.

## Source D30

[Ada exceptions (AdaCore)](https://learn.adacore.com/courses/intro-to-ada/chapters/exceptions.html)

Inspected: Declaring/raising/handling exceptions, propagation, predefined exceptions, no requirement to declare raised exceptions.

Limits: Current AdaCore tutorial read 2026-10-12; the Ada 2022 RM owns normative scope; no execution.

## Source D31

[Ada 2022 RM 3.10.2 accessibility](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-3-10-2.html)

Inspected: P'Access accessibility rule for subprograms; downward closures through anonymous access-to-subprogram parameters; generic formal subprograms as alternative.

Limits: Ada 2022 normative text read 2026-10-12; not a compiler/profile conformance run.

## Source D32

[Ada records (AdaCore)](https://learn.adacore.com/courses/intro-to-ada/chapters/records.html)

Inspected: Record declarations, default component values, positional/named aggregates.

Limits: Current AdaCore tutorial read 2026-10-12; the Ada 2022 RM owns normative scope; no execution.

## Source D33

[More about records (AdaCore)](https://learn.adacore.com/courses/intro-to-ada/chapters/more_about_records.html)

Inspected: Discriminants, variant records, Constraint_Error on absent variant components, constant simple discriminants.

Limits: Current AdaCore tutorial read 2026-10-12; the Ada 2022 RM owns normative scope; no execution.

## Source D34

[Strongly typed language (AdaCore)](https://learn.adacore.com/courses/intro-to-ada/chapters/strongly_typed_language.html)

Inspected: Enumeration types as distinct non-integer discrete types usable in case and for.

Limits: Current AdaCore tutorial read 2026-10-12; the Ada 2022 RM owns normative scope; no execution.

## Source D35

[Ada 2022 RM 4.5.2 relational operators](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-4-5-2.html)

Inspected: Predefined equality for nonlimited types, component/primitive-equality composition, ordering for scalar and discrete array types (lexicographic).

Limits: Ada 2022 normative text read 2026-10-12; not a compiler/profile conformance run.

## Source D36

[Ada 2022 RM 4.1.2 slices](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-4-1-2.html)

Inspected: Slice of consecutive components, variable/constant view preservation, null slices, Constraint_Error bounds check.

Limits: Ada 2022 normative text read 2026-10-12; not a compiler/profile conformance run.

## Source D37

[Ada 2022 RM A.18.30 unbounded priority queues](https://docs.adacore.com/live/wave/arm22/html/arm22/arm22-A-18-30.html)

Inspected: Protected task-safe priority queue with Get_Priority/Before, FIFO among equivalent priorities, Dequeue_Only_High_Priority.

Limits: Ada 2022 normative text read 2026-10-12; not a compiler/profile conformance run.
