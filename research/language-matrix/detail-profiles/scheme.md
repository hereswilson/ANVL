# Scheme detailed features

[Detailed inventory](../SUBFEATURES.md) · [Broad research and inherited sources](../profiles/scheme.md) · [Detail owner](../details/scheme.json)

Reviewed: 2026-10-12 UTC. Scope: R7RS-small (completed 2013; official PDF dated 2021-02-13), read through the official PDF/HTML for chapters 1-5 and an unofficial rendering for chapter 6; R6RS libraries and final SRFIs cited only where labelled; Chez Scheme 10.0 extensions distinguished (current Chez 10.4.1). R7RS-large is unfinished.

Scoped subfeature review. S references reuse the source-owned broad record; D references add narrow primary documentation. Unlisted subfeatures remain unknown, not absent. Library membership, representation and dialect boundaries are not inferred from a broad feature-family rating. 2026-10-12 check: rechecked version statements, F07.continuations and F23 claims; split F23.exceptions (partial -> language) from F23.conditions_restarts (stays partial, note corrected); filled 56 priority-family questions from S1, D6-D20 (R6RS/SRFI facts labelled as such). Chapter 6 was read through an unofficial rendering (D7-D13) because the official text could not be extracted; no execution.

No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns.

## F01

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F01.mutable_binding](../detail-features/f01.md#f01mutable_binding) Mutable variables | language | R7RS-small SET! stores a new value in an existing variable location, including a lexical local. This changes the binding's contents, not the old referent. Referent mutation is separate; an unbound target or assignment to an imported program/library binding is an error. | [S1](../profiles/scheme.md#source-s1) |
| [F01.immutable_binding](../detail-features/f01.md#f01immutable_binding) Immutable bindings | partial | R7RS-small forbids redefining or SET!-mutating imported program/library bindings, while REPLs should permit it. Ordinary LET bindings remain assignable. The restriction does not freeze a mutable imported referent, and 'an error' does not require detection; it is not a general immutable-local declaration. | [S1](../profiles/scheme.md#source-s1) |
| [F01.lexical_scope](../detail-features/f01.md#f01lexical_scope) Lexical scope | language | R7RS-small resolves an identifier to the innermost source region containing its use. A lambda remembers its definition environment. LET initializers run outside its new bindings; LET* exposes preceding bindings; caller-local variables do not replace these lexical resolutions. | [S1](../profiles/scheme.md#source-s1) |
| [F01.dynamic_scope](../detail-features/f01.md#f01dynamic_scope) Dynamic scope | partial | R7RS-small MAKE-PARAMETER/PARAMETERIZE supplies dynamic parameter values across calls and continuation re-entry, with restoration on exit. The name referring to the parameter object is still lexical; this is not dynamic lookup of arbitrary variable identifiers. Converter effects and unspecified parameter/value evaluation order remain observable. | [S1](../profiles/scheme.md#source-s1) |
| [F01.shadowing](../detail-features/f01.md#f01shadowing) Name shadowing | language | R7RS-small nested regions can shadow outer identifiers. LET requires distinct variables within one binding list; LET* permits repeated names with sequential scope. Internal definitions must not define the same identifier twice in one body, and imported program/library bindings cannot be redefined there. | [S1](../profiles/scheme.md#source-s1) |
| [F01.definite_initialization](../detail-features/f01.md#f01definite_initialization) Definite initialization | partial | R7RS-small LETREC/LETREC* restrict initializer access to not-yet-initialized values, but 'an error' need not be detected. Distinct R6RS 2007 requires detection of the specified premature references in the actual initialization evaluation and an &assertion exception. Neither statement establishes a static all-branches definite-assignment analysis. | [S1](../profiles/scheme.md#source-s1), [D1](#source-d1) |
| [F01.constants](../detail-features/f01.md#f01constants) Named constants | language | R7RS-small literal expressions (quoted data and self-evaluating literals) provide constant values distinct from runtime variable bindings. Literal objects are immutable: attempting to mutate them is an error, not necessarily a mandatory diagnostic. Binding such a literal to a LET variable does not prohibit SET! of that variable. | [S1](../profiles/scheme.md#source-s1) |
| [F01.conditionals](../detail-features/f01.md#f01conditionals) Conditional branches | language | R7RS-small IF evaluates the test then only its selected branch and returns that branch's values; only #f is false, including an empty list being true. COND/CASE select clauses; WHEN/UNLESS conditionally run a sequence. A false one-armed IF has an unspecified result. | [S1](../profiles/scheme.md#source-s1) |
| [F01.short_circuit](../detail-features/f01.md#f01short_circuit) Short circuit boolean evaluation | language | R7RS-small AND/OR test left-to-right and do not evaluate remaining tests after a decisive false/true result. AND can return the last expression's values; OR returns the first true value. Empty AND is #t, empty OR #f. Ordinary procedure arguments are not short-circuited. | [S1](../profiles/scheme.md#source-s1) |
| [F01.direct_functions](../detail-features/f01.md#f01direct_functions) Named direct functions | language | R7RS-small procedure-call expressions apply the evaluated operator to evaluated operands. DEFINE/LAMBDA give named/direct calls with parameters and one or more returned values from the final body expression. Operator and operand evaluation order is unspecified, but must be consistent with a sequential ordering. | [S1](../profiles/scheme.md#source-s1) |
| [F01.early_return](../detail-features/f01.md#f01early_return) Early function return | constructible | R7RS-small's LIST-LENGTH example captures a continuation named RETURN and invokes it to leave the procedure body early. This is explicit CALL/CC construction, not a RETURN keyword. It invokes applicable DYNAMIC-WIND hooks and its continuation has unlimited, reusable extent rather than Common Lisp BLOCK's dynamic-only lifetime. | [S1](../profiles/scheme.md#source-s1) |
| [F01.recursion](../detail-features/f01.md#f01recursion) Recursion | language | R7RS-small LETREC/LETREC*, named LET and procedure definitions support self and mutual recursion. Lambda initializers avoid forbidden premature value reads in LETREC; arbitrary initializer dependencies do not. Only calls in specified tail contexts receive the proper-tail guarantee; non-tail recursive arithmetic can still accumulate pending work. | [S1](../profiles/scheme.md#source-s1) |
| [F01.assignment_expression](../detail-features/f01.md#f01assignment_expression) Assignment expressions | partial | R7RS-small SET! is an expression and may occur inside another expression, but its result is unspecified, not the assigned value. The report's BEGIN example sequences SET! then an explicit value expression when a meaningful result is needed; this differs from Common Lisp SETQ. | [S1](../profiles/scheme.md#source-s1) |
| [F01.evaluation_order](../detail-features/f01.md#f01evaluation_order) Specified evaluation order | partial | R7RS-small procedure operator/operands, LET initializers and DO step expressions have unspecified order (calls must be consistent with some sequential order). BEGIN, procedure bodies, LET* initialization and AND/OR tests are ordered. Hoisting a side effect across these boundaries is not justified by a single implementation's observed order. | [S1](../profiles/scheme.md#source-s1) |

## F02

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F02.while](../detail-features/f02.md#f02while) While loops | language | R7RS-small DO evaluates its termination test before each body, including the first. A true test exits, so an initially true test runs the body zero times; the body runs while that termination test is false. Steps use the previous iteration's bindings and establish fresh locations for the next iteration. | [S1](../profiles/scheme.md#source-s1) |
| [F02.do_while](../detail-features/f02.md#f02do_while) Postcondition loops | third_party | Optional SRFI 42 (final 2003-07-07) supplies a :DO generator with separate pre- and post-payload tests; its documented named-LET skeleton runs payload before the second test. :UNTIL processes the terminating binding before stopping. This is a supplied comprehension extension, not R7RS DO, and an empty underlying generator can still yield zero bodies. | [D4](#source-d4) |
| [F02.for_counted](../detail-features/f02.md#f02for_counted) Counted or range for loops | language | R7RS-small DO expresses counted iteration via an initial index, step and explicit termination predicate. Its vector example visits indices 0 through 4 and stops when i equals 5. There is no implicit inclusive/exclusive numeric range default: the programmer's test defines endpoints, and a wrong step/test may not terminate. | [S1](../profiles/scheme.md#source-s1) |
| [F02.for_each](../detail-features/f02.md#f02for_each) Collection for loops | standard_library | R7RS-small FOR-EACH calls a procedure on lists left-to-right for effects, stops at the shortest list, and returns an unspecified value. Callback mutation of input lists is an error; all-circular inputs are an error. STRING-FOR-EACH and VECTOR-FOR-EACH are analogous collection procedures, not a native FOR statement. | [S1](../profiles/scheme.md#source-s1) |
| [F02.infinite_loop](../detail-features/f02.md#f02infinite_loop) Unconditional loops | constructible | TSPL fourth edition documents named-LET procedures that unconditionally call themselves after each unit of work in its light-weight-process example. R7RS proper tail calls support the repetition without accumulating call-return frames; effects, retained data and continuation captures still consume resources and may fail or escape. | [D5](#source-d5), [S1](../profiles/scheme.md#source-s1) |
| [F02.break](../detail-features/f02.md#f02break) Loop break | constructible | R7RS-small shows CALL/CC around FOR-EACH with a named EXIT continuation that stops traversal immediately and supplies the enclosing result. TSPL's MEMBER example similarly escapes a DO using BREAK. These are explicit user constructions; ordinary FOR-EACH callback return alone only completes that callback. | [S1](../profiles/scheme.md#source-s1), [D2](#source-d2) |
| [F02.continue](../detail-features/f02.md#f02continue) Loop continue | partial | SRFI 42 IF qualifiers skip the subsequent qualifiers/payload for the current generated binding when the filter fails, then enumeration proceeds. Its BEGIN qualifiers can perform preceding effects. This provides a documented comprehension-level skip, not a general R7RS mid-body CONTINUE statement or an arbitrary nested-loop jump. | [D4](#source-d4), [S1](../profiles/scheme.md#source-s1) |
| [F02.labeled_exit](../detail-features/f02.md#f02labeled_exit) Labeled or multilevel loop exits | constructible | In the documented CALL/CC escape construction, EXIT/BREAK is a lexically bound procedure denoting the chosen enclosing continuation. Code nested under that binding can target it rather than an inner escape; shadowing changes the target. This is a named continuation value, not loop-label syntax, and DYNAMIC-WIND exit hooks run. | [S1](../profiles/scheme.md#source-s1), [D2](#source-d2) |
| [F02.loop_value](../detail-features/f02.md#f02loop_value) Value yielding loop exits | constructible | The R7RS-small CALL/CC traversal example returns the value passed to EXIT instead of the normal result. DO also has normal-termination result expressions. Escape values must match the continuation's expected value count; continuation invocation abandons the current computation rather than returning to the invoking callback. | [S1](../profiles/scheme.md#source-s1), [D2](#source-d2) |
| [F02.tail_calls](../detail-features/f02.md#f02tail_calls) Guaranteed tail calls | language | R7RS-small section 3.5 requires support for an unbounded number of active tail calls, including calls returnable through captured continuations. It defines tail contexts and required tail invocations by APPLY/CALL/CC/CALL-WITH-VALUES/EVAL. This is not optional self-recursion optimization, nor a bound on retained heap data, arbitrary non-tail calls or total computation resources. | [S1](../profiles/scheme.md#source-s1) |
| [F02.nested_loops](../detail-features/f02.md#f02nested_loops) Nested loops | language | R7RS-small DO and named LET are expressions with lexical binding regions and can nest; inner distinct bindings are independent, while same names shadow. Explicit escape continuations select nonlocal exit targets instead of an implicit BREAK depth. DO creates fresh step bindings, unlike a guaranteed single mutable loop variable. | [S1](../profiles/scheme.md#source-s1), [D2](#source-d2) |
| [F02.loop_else](../detail-features/f02.md#f02loop_else) Loop completion clauses | constructible | DO's result expressions execute when its termination test succeeds. TSPL's MEMBER construction places a normal #f result there and invokes an enclosing BREAK continuation for a found value, bypassing that result clause. Thus normal completion and early escape have distinct syntax, but there is no dedicated LOOP-ELSE keyword or unconditional cleanup implication. | [D2](#source-d2), [S1](../profiles/scheme.md#source-s1) |
| [F02.loop_contracts](../detail-features/f02.md#f02loop_contracts) Loop invariants and variants | unknown | Inspected R7RS DO/named-LET control rules and the distinct R6RS ASSERT runtime mechanism, with Chez 10.0 control extensions as an alternative route. These do not establish a provider checking both invariant preservation and progress across loops/continuation exits. B1/B4 need a pinned macro/checker with documented decrease obligations and re-entry policy before using this as loop-contract evidence. | [S1](../profiles/scheme.md#source-s1), [D1](#source-d1), [D3](#source-d3) |
| [F02.goto](../detail-features/f02.md#f02goto) Unstructured jumps | absent | In the R7RS-small expression/control grammar, there is no statement-label/GOTO construct; datum labels denote shared data, not code targets. CALL/CC and named-LET tail calls are explicit alternatives with different value, scope and continuation semantics. This absence is confined to the report's syntax, not all Scheme macros or implementations. | [S1](../profiles/scheme.md#source-s1), [D5](#source-d5) |

## F03

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F03.records](../detail-features/f03.md#f03records) Record product types | language | DEFINE-RECORD-TYPE and recursive pair structures are provided. | [S1](../profiles/scheme.md#source-s1) |
| [F03.tuples](../detail-features/f03.md#f03tuples) Tuples | standard_library | Vectors are heterogeneous structures whose length is fixed at creation and pairs hold two arbitrary objects; VALUES returns several values. These are representations, not a distinct tuple type or tuple syntax. | [D8](#source-d8), [D12](#source-d12), [S1](../profiles/scheme.md#source-s1) |
| [F03.variants](../detail-features/f03.md#f03variants) Payload carrying variants | constructible | Each define-record-type use creates a new disjoint record type with its own predicate, so a family of alternatives can be built from several record types dispatched by predicates. The report has no closed sum declaration, so payload typing and the set of alternatives are not checked. | [D6](#source-d6) |
| [F03.enums](../detail-features/f03.md#f03enums) Enumerations | partial | R7RS-small has no enumeration declaration (symbols are the usual idiom). The distinct R6RS define-enumeration names an ordered finite symbol universe with a set constructor that rejects non-member symbols as syntax violations; members are symbols, not a separate nominal type. | [D16](#source-d16), [D7](#source-d7) |
| [F03.destructuring](../detail-features/f03.md#f03destructuring) Destructuring bindings | partial | LET-VALUES, DEFINE-VALUES and CALL-WITH-VALUES bind multiple returned values to formals with lambda-list matching. The report has no list, vector or record destructuring binding form. | [S1](../profiles/scheme.md#source-s1), [D6](#source-d6) |
| [F03.pattern_matching](../detail-features/f03.md#f03pattern_matching) Pattern matching | absent | The report's derived expressions (4.2: COND, CASE, AND/OR, WHEN/UNLESS, COND-EXPAND, binding and iteration forms, DELAY, PARAMETERIZE, GUARD, QUASIQUOTE, CASE-LAMBDA) include no structural pattern-matching form, hence no pattern guards, views or exhaustiveness diagnostics. CASE dispatches on datum equivalence only. Implementation or SRFI match forms are outside this claim (SRFI 241 could not be read: fetch rate-limited). | [S1](../profiles/scheme.md#source-s1), [D7](#source-d7) |
| [F03.exhaustiveness](../detail-features/f03.md#f03exhaustiveness) Exhaustiveness checking | absent | The report's derived expressions (4.2: COND, CASE, AND/OR, WHEN/UNLESS, COND-EXPAND, binding and iteration forms, DELAY, PARAMETERIZE, GUARD, QUASIQUOTE, CASE-LAMBDA) include no structural pattern-matching form, hence no pattern guards, views or exhaustiveness diagnostics. CASE dispatches on datum equivalence only. Implementation or SRFI match forms are outside this claim (SRFI 241 could not be read: fetch rate-limited). | [S1](../profiles/scheme.md#source-s1), [D7](#source-d7) |
| [F03.pattern_guards](../detail-features/f03.md#f03pattern_guards) Pattern guards | absent | The report's derived expressions (4.2: COND, CASE, AND/OR, WHEN/UNLESS, COND-EXPAND, binding and iteration forms, DELAY, PARAMETERIZE, GUARD, QUASIQUOTE, CASE-LAMBDA) include no structural pattern-matching form, hence no pattern guards, views or exhaustiveness diagnostics. CASE dispatches on datum equivalence only. Implementation or SRFI match forms are outside this claim (SRFI 241 could not be read: fetch rate-limited). | [S1](../profiles/scheme.md#source-s1), [D7](#source-d7) |
| [F03.recursive_data](../detail-features/f03.md#f03recursive_data) Recursive data types | language | DEFINE-RECORD-TYPE and recursive pair structures are provided. | [S1](../profiles/scheme.md#source-s1) |
| [F03.record_update](../detail-features/f03.md#f03record_update) Record update expressions | absent | Section 5.5 defines only a constructor, predicate, accessors and optional modifiers. Modifiers mutate in place; there is no copy or functional-update form, so a changed copy means calling the constructor with every field. | [D6](#source-d6) |
| [F03.or_patterns](../detail-features/f03.md#f03or_patterns) Alternative patterns | partial | A CASE clause lists several datums for one arm, combining alternatives compared by eqv?, but it binds nothing; there are no patterns with bindings in the report. | [S1](../profiles/scheme.md#source-s1) |
| [F03.view_patterns](../detail-features/f03.md#f03view_patterns) Views or active patterns | absent | The report's derived expressions (4.2: COND, CASE, AND/OR, WHEN/UNLESS, COND-EXPAND, binding and iteration forms, DELAY, PARAMETERIZE, GUARD, QUASIQUOTE, CASE-LAMBDA) include no structural pattern-matching form, hence no pattern guards, views or exhaustiveness diagnostics. CASE dispatches on datum equivalence only. Implementation or SRFI match forms are outside this claim (SRFI 241 could not be read: fetch rate-limited). | [S1](../profiles/scheme.md#source-s1), [D7](#source-d7) |

## F04

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F04.fixed_array](../detail-features/f04.md#f04fixed_array) Fixed length arrays | language | Pairs form lists; vectors have fixed length and mutable elements. | [S1](../profiles/scheme.md#source-s1) |
| [F04.dynamic_array](../detail-features/f04.md#f04dynamic_array) Growable contiguous sequences | absent | Vector length is fixed when the vector is created and no report procedure changes an existing vector's length; VECTOR-APPEND and VECTOR-COPY return newly allocated vectors. | [D8](#source-d8) |
| [F04.slice](../detail-features/f04.md#f04slice) Slices and array views | partial | Optional start/end arguments let VECTOR-FILL!, VECTOR-COPY! and conversions such as VECTOR->LIST act on part of an existing vector without a copy, and VECTOR-COPY! defines overlap as if through a temporary. VECTOR-COPY of a range allocates; there is no view object. | [D8](#source-d8) |
| [F04.multidimensional_array](../detail-features/f04.md#f04multidimensional_array) Multidimensional arrays | constructible | The report supplies one-dimensional vectors only; rank/shape indexing must be built (for example vectors of vectors or computed offsets). No shape API or bounds contract beyond each vector. | [D8](#source-d8), [D7](#source-d7) |
| [F04.singly_linked_list](../detail-features/f04.md#f04singly_linked_list) Singly linked lists | language | Pairs form lists; vectors have fixed length and mutable elements. | [S1](../profiles/scheme.md#source-s1) |
| [F04.doubly_linked_list](../detail-features/f04.md#f04doubly_linked_list) Doubly linked lists | absent | The report supplies pairs and lists (6.4) and no other linked representation; a two-way list must be built from mutable records or pairs by the programmer. | [D7](#source-d7), [D12](#source-d12) |
| [F04.intrusive_list](../detail-features/f04.md#f04intrusive_list) Intrusive linked lists | constructible | Mutable record fields (define-record-type modifiers) can hold next/previous links inside user elements; the collector manages lifetime and the report supplies no unlink or ownership protocol. | [D6](#source-d6) |
| [F04.persistent_sequence](../detail-features/f04.md#f04persistent_sequence) Persistent sequences | partial | CONS shares the existing list as its tail and APPEND shares its last argument, so earlier list versions survive prepending. Pairs stay mutable (SET-CAR!/SET-CDR!), so persistence is a programming discipline, not an enforced representation. | [D12](#source-d12) |
| [F04.hash_map](../detail-features/f04.md#f04hash_map) Hash maps | standard_library | Not in R7RS-small (no section or library). The distinct R6RS (rnrs hashtables) library supplies eq/eqv/custom tables; the hash function must agree with the equivalence, key order is unspecified and content-hashed keys must not be mutated. Final SRFI 125 offers comparator-based tables for R7RS implementations. | [D15](#source-d15), [D19](#source-d19), [D7](#source-d7) |
| [F04.ordered_map](../detail-features/f04.md#f04ordered_map) Ordered maps | third_party | Final SRFI 146 mappings are ordered by a comparator and return keys in increasing order; procedures are functional with linear-update variants. Not part of R7RS-small or R6RS; the specification states no complexity bound. | [D20](#source-d20) |
| [F04.set](../detail-features/f04.md#f04set) Sets | partial | R7RS-small has no set type. R6RS enum-sets give uniqueness-based subsets of a finite symbol universe with union/complement/membership; general element sets need SRFIs (not inspected) or lists with MEMBER. | [D16](#source-d16), [D12](#source-d12) |
| [F04.deque](../detail-features/f04.md#f04deque) Double ended queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.priority_queue](../detail-features/f04.md#f04priority_queue) Priority queues | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.bounds_checking](../detail-features/f04.md#f04bounds_checking) Checked indexing | partial | VECTOR-REF with an invalid index is an error, and section 1.3.2 says "it is an error" does not require implementations to detect or report it; detection is encouraged, so unchecked behavior is permitted by the report. | [D8](#source-d8), [S1](../profiles/scheme.md#source-s1) |
| [F04.iterator_invalidation](../detail-features/f04.md#f04iterator_invalidation) Iterator invalidation contract | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.array_repetition](../detail-features/f04.md#f04array_repetition) Array repetition construction | standard_library | MAKE-VECTOR with a fill argument initializes each element to fill; the report describes no per-element copying or reevaluation. Without fill the contents are unspecified. | [D8](#source-d8) |
| [F04.sort_in_place](../detail-features/f04.md#f04sort_in_place) In place sorting | standard_library | Not in R7RS-small. R6RS VECTOR-SORT! destructively sorts a vector in ascending order and may be unstable; it returns unspecified values and states no rollback if proc fails. | [D14](#source-d14), [D7](#source-d7) |
| [F04.sort_copy](../detail-features/f04.md#f04sort_copy) Sorted copies | standard_library | R6RS LIST-SORT and VECTOR-SORT return sorted results without changing the input; a result may be eq? to an already sorted argument, so a fresh copy is not guaranteed. They make O(n lg n) calls to proc. | [D14](#source-d14) |
| [F04.stable_sort](../detail-features/f04.md#f04stable_sort) Stable sorting | standard_library | R6RS LIST-SORT and VECTOR-SORT are stable. Final SRFI 132 also names stable variants (list-stable-sort, vector-stable-sort) and notes stable vector sorting may allocate storage proportional to input size. | [D14](#source-d14), [D18](#source-d18) |
| [F04.unstable_sort](../detail-features/f04.md#f04unstable_sort) Unstable sorting option | partial | R6RS VECTOR-SORT! is a named sort that may reorder equal elements; its inspected memory contract is unstated and its complexity bound was not reliably readable, so the full time/memory contract is not established. | [D14](#source-d14) |
| [F04.sort_key](../detail-features/f04.md#f04sort_key) Sorting by extracted keys | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.sort_comparator](../detail-features/f04.md#f04sort_comparator) Custom sort comparisons | standard_library | R6RS sort procedures take proc returning true when its first argument is strictly less than its second and require it to have no side effects; implementations check proc only as far as applying it, and no result is defined for an inconsistent proc. | [D14](#source-d14) |
| [F04.linear_search](../detail-features/f04.md#f04linear_search) Linear collection search | standard_library | MEMQ/MEMV/MEMBER return the first sublist whose car matches, ASSQ/ASSV/ASSOC the first matching pair, and both return #f (not the empty list) when absent; MEMBER and ASSOC accept a compare procedure. | [D12](#source-d12) |
| [F04.binary_search](../detail-features/f04.md#f04binary_search) Binary search | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.search_boundaries](../detail-features/f04.md#f04search_boundaries) Sorted insertion boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.partition](../detail-features/f04.md#f04partition) Predicate partitioning | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F04.selection](../detail-features/f04.md#f04selection) Partial ordering and selection | third_party | Final SRFI 132 vector-select! returns the k-th smallest element of a range in O(n) time, reordering only that range; vector-find-median is O(n). Optional SRFI, not R7RS-small. | [D18](#source-d18) |
| [F04.deduplication](../detail-features/f04.md#f04deduplication) Duplicate elimination | third_party | Final SRFI 132 list/vector-delete-neighbor-dups remove adjacent runs of equal elements in linear time, keeping the leftmost of each run. This is adjacent-run compaction; global deduplication was not inspected. | [D18](#source-d18) |

## F05

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F05.byte_string](../detail-features/f05.md#f05byte_string) Byte sequences | standard_library | Bytevectors and binary ports are distinct from character strings. | [S1](../profiles/scheme.md#source-s1) |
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
| [F06.big_integer](../detail-features/f06.md#f06big_integer) Arbitrary precision integers | partial | Numeric tower support and exact range have implementation requirements and extensions. | [S1](../profiles/scheme.md#source-s1) |
| [F06.binary_float](../detail-features/f06.md#f06binary_float) Binary floating point | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.decimal](../detail-features/f06.md#f06decimal) Decimal arithmetic | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.rational](../detail-features/f06.md#f06rational) Exact rational numbers | partial | Numeric tower support and exact range have implementation requirements and extensions. | [S1](../profiles/scheme.md#source-s1) |
| [F06.complex](../detail-features/f06.md#f06complex) Complex numbers | partial | Numeric tower support and exact range have implementation requirements and extensions. | [S1](../profiles/scheme.md#source-s1) |
| [F06.simd](../detail-features/f06.md#f06simd) SIMD vector operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.shifts](../detail-features/f06.md#f06shifts) Bitwise operations and shifts | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.math_functions](../detail-features/f06.md#f06math_functions) Mathematical functions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F06.statistics](../detail-features/f06.md#f06statistics) Descriptive statistics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F07

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F07.function_values](../detail-features/f07.md#f07function_values) First class function values | language | Lexical procedures have unlimited extent and may retain mutable locations. | [S1](../profiles/scheme.md#source-s1) |
| [F07.lambdas](../detail-features/f07.md#f07lambdas) Anonymous functions | language | Lexical procedures have unlimited extent and may retain mutable locations. | [S1](../profiles/scheme.md#source-s1) |
| [F07.lexical_capture](../detail-features/f07.md#f07lexical_capture) Lexical closure capture | language | Lexical procedures have unlimited extent and may retain mutable locations. | [S1](../profiles/scheme.md#source-s1) |
| [F07.mutable_capture](../detail-features/f07.md#f07mutable_capture) Mutable captured state | language | Lexical procedures have unlimited extent and may retain mutable locations. | [S1](../profiles/scheme.md#source-s1) |
| [F07.escaping_closure](../detail-features/f07.md#f07escaping_closure) Escaping closures | language | Lexical procedures have unlimited extent and may retain mutable locations. | [S1](../profiles/scheme.md#source-s1) |
| [F07.higher_order](../detail-features/f07.md#f07higher_order) Higher order APIs | language | Lexical procedures have unlimited extent and may retain mutable locations. | [S1](../profiles/scheme.md#source-s1) |
| [F07.partial_application](../detail-features/f07.md#f07partial_application) Partial application | constructible | The report has no curry or cut operator; a LAMBDA closure can fix some arguments of another procedure. SRFI 26 was not inspected. | [S1](../profiles/scheme.md#source-s1) |
| [F07.once_callable](../detail-features/f07.md#f07once_callable) Consumption constrained callables | absent | Procedures are untyped values (types attach to values, 1.1) and nothing in the report restricts how many times one may be invoked. | [S1](../profiles/scheme.md#source-s1) |
| [F07.continuations](../detail-features/f07.md#f07continuations) First class or delimited continuations | language | CALL/CC captures escape procedures with unlimited extent that can be called as many times as desired; invoking one runs DYNAMIC-WIND after/before thunks and never returns to its caller. R7RS-small has no delimited or one-shot continuations (Chez CALL/1CC is an extension, D3). | [S1](../profiles/scheme.md#source-s1), [D9](#source-d9) |

## F08

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F08.iterator_protocol](../detail-features/f08.md#f08iterator_protocol) Iterator protocols | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.generators](../detail-features/f08.md#f08generators) Yield based generators | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F08.lazy_sequence](../detail-features/f08.md#f08lazy_sequence) Lazy sequences | standard_library | Promises use DELAY/FORCE; this does not define abandoned-resource cleanup. | [S1](../profiles/scheme.md#source-s1) |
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
| [F09.variadic_arguments](../detail-features/f09.md#f09variadic_arguments) Variadic arguments | language | Rest formals, APPLY and VALUES/CALL-WITH-VALUES are provided. | [S1](../profiles/scheme.md#source-s1) |
| [F09.argument_spread](../detail-features/f09.md#f09argument_spread) Argument spreading | language | Rest formals, APPLY and VALUES/CALL-WITH-VALUES are provided. | [S1](../profiles/scheme.md#source-s1) |
| [F09.keyword_only](../detail-features/f09.md#f09keyword_only) Keyword only parameters | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F09.multiple_returns](../detail-features/f09.md#f09multiple_returns) Multiple return values | language | Rest formals, APPLY and VALUES/CALL-WITH-VALUES are provided. | [S1](../profiles/scheme.md#source-s1) |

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
| [F11.methods](../detail-features/f11.md#f11methods) Receiver methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.properties](../detail-features/f11.md#f11properties) Computed properties | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.extension_methods](../detail-features/f11.md#f11extension_methods) Extension methods | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.operator_overloading](../detail-features/f11.md#f11operator_overloading) Operator overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.overload_resolution](../detail-features/f11.md#f11overload_resolution) Function overloading | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.multiple_dispatch](../detail-features/f11.md#f11multiple_dispatch) Multiple dispatch | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F11.indexer](../detail-features/f11.md#f11indexer) Custom indexing | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F12

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F12.interfaces](../detail-features/f12.md#f12interfaces) Interfaces traits or protocols | absent | R7RS-small attaches types to values (1.1) and its chapters and Appendix A libraries define no interface, protocol, trait or generic-function declaration; polymorphism is by runtime predicates. There is therefore no conformance, default, retroactive adoption, dictionary, coherence or law-checking rule. Implementation object systems are outside this claim. | [S1](../profiles/scheme.md#source-s1), [D7](#source-d7) |
| [F12.structural_conformance](../detail-features/f12.md#f12structural_conformance) Structural conformance | absent | R7RS-small attaches types to values (1.1) and its chapters and Appendix A libraries define no interface, protocol, trait or generic-function declaration; polymorphism is by runtime predicates. There is therefore no conformance, default, retroactive adoption, dictionary, coherence or law-checking rule. Implementation object systems are outside this claim. | [S1](../profiles/scheme.md#source-s1), [D7](#source-d7) |
| [F12.default_methods](../detail-features/f12.md#f12default_methods) Default interface methods | absent | R7RS-small attaches types to values (1.1) and its chapters and Appendix A libraries define no interface, protocol, trait or generic-function declaration; polymorphism is by runtime predicates. There is therefore no conformance, default, retroactive adoption, dictionary, coherence or law-checking rule. Implementation object systems are outside this claim. | [S1](../profiles/scheme.md#source-s1), [D7](#source-d7) |
| [F12.retroactive_conformance](../detail-features/f12.md#f12retroactive_conformance) Retroactive conformance | absent | R7RS-small attaches types to values (1.1) and its chapters and Appendix A libraries define no interface, protocol, trait or generic-function declaration; polymorphism is by runtime predicates. There is therefore no conformance, default, retroactive adoption, dictionary, coherence or law-checking rule. Implementation object systems are outside this claim. | [S1](../profiles/scheme.md#source-s1), [D7](#source-d7) |
| [F12.type_classes](../detail-features/f12.md#f12type_classes) Type classes or implicit dictionaries | absent | R7RS-small attaches types to values (1.1) and its chapters and Appendix A libraries define no interface, protocol, trait or generic-function declaration; polymorphism is by runtime predicates. There is therefore no conformance, default, retroactive adoption, dictionary, coherence or law-checking rule. Implementation object systems are outside this claim. | [S1](../profiles/scheme.md#source-s1), [D7](#source-d7) |
| [F12.coherence](../detail-features/f12.md#f12coherence) Coherence and overlap rules | absent | R7RS-small attaches types to values (1.1) and its chapters and Appendix A libraries define no interface, protocol, trait or generic-function declaration; polymorphism is by runtime predicates. There is therefore no conformance, default, retroactive adoption, dictionary, coherence or law-checking rule. Implementation object systems are outside this claim. | [S1](../profiles/scheme.md#source-s1), [D7](#source-d7) |
| [F12.behavioral_laws](../detail-features/f12.md#f12behavioral_laws) Enforced interface laws | absent | R7RS-small attaches types to values (1.1) and its chapters and Appendix A libraries define no interface, protocol, trait or generic-function declaration; polymorphism is by runtime predicates. There is therefore no conformance, default, retroactive adoption, dictionary, coherence or law-checking rule. Implementation object systems are outside this claim. | [S1](../profiles/scheme.md#source-s1), [D7](#source-d7) |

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
| [F15.generic_types](../detail-features/f15.md#f15generic_types) Generic types | absent | R7RS-small associates types with values rather than variables (1.1) and has no type annotations or type parameters; procedures accept any values and type errors arise at run time. No static generic, inference, constraint, variance or specialization contract exists in the report; compiler optimizations are not covered. | [S1](../profiles/scheme.md#source-s1) |
| [F15.generic_functions](../detail-features/f15.md#f15generic_functions) Generic functions | absent | R7RS-small associates types with values rather than variables (1.1) and has no type annotations or type parameters; procedures accept any values and type errors arise at run time. No static generic, inference, constraint, variance or specialization contract exists in the report; compiler optimizations are not covered. | [S1](../profiles/scheme.md#source-s1) |
| [F15.type_inference](../detail-features/f15.md#f15type_inference) Local type inference | absent | R7RS-small associates types with values rather than variables (1.1) and has no type annotations or type parameters; procedures accept any values and type errors arise at run time. No static generic, inference, constraint, variance or specialization contract exists in the report; compiler optimizations are not covered. | [S1](../profiles/scheme.md#source-s1) |
| [F15.global_inference](../detail-features/f15.md#f15global_inference) Generalized type inference | absent | R7RS-small associates types with values rather than variables (1.1) and has no type annotations or type parameters; procedures accept any values and type errors arise at run time. No static generic, inference, constraint, variance or specialization contract exists in the report; compiler optimizations are not covered. | [S1](../profiles/scheme.md#source-s1) |
| [F15.generic_constraints](../detail-features/f15.md#f15generic_constraints) Generic constraints | absent | R7RS-small associates types with values rather than variables (1.1) and has no type annotations or type parameters; procedures accept any values and type errors arise at run time. No static generic, inference, constraint, variance or specialization contract exists in the report; compiler optimizations are not covered. | [S1](../profiles/scheme.md#source-s1) |
| [F15.value_parameters](../detail-features/f15.md#f15value_parameters) Value or constant parameters | absent | R7RS-small associates types with values rather than variables (1.1) and has no type annotations or type parameters; procedures accept any values and type errors arise at run time. No static generic, inference, constraint, variance or specialization contract exists in the report; compiler optimizations are not covered. | [S1](../profiles/scheme.md#source-s1) |
| [F15.variance](../detail-features/f15.md#f15variance) Variance | absent | R7RS-small associates types with values rather than variables (1.1) and has no type annotations or type parameters; procedures accept any values and type errors arise at run time. No static generic, inference, constraint, variance or specialization contract exists in the report; compiler optimizations are not covered. | [S1](../profiles/scheme.md#source-s1) |
| [F15.specialization](../detail-features/f15.md#f15specialization) Generic specialization | absent | R7RS-small associates types with values rather than variables (1.1) and has no type annotations or type parameters; procedures accept any values and type errors arise at run time. No static generic, inference, constraint, variance or specialization contract exists in the report; compiler optimizations are not covered. | [S1](../profiles/scheme.md#source-s1) |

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
| [F18.modules](../detail-features/f18.md#f18modules) Modules and imports | language | Libraries declare imports and exports. | [S1](../profiles/scheme.md#source-s1) |
| [F18.visibility](../detail-features/f18.md#f18visibility) Module visibility | language | Libraries declare imports and exports. | [S1](../profiles/scheme.md#source-s1) |
| [F18.namespaces](../detail-features/f18.md#f18namespaces) Namespaces and qualified names | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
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
| [F20.finally](../detail-features/f20.md#f20finally) Finally blocks | partial | DYNAMIC-WIND reruns transition thunks on continuation exit and reentry. | [S1](../profiles/scheme.md#source-s1) |
| [F20.resource_scope](../detail-features/f20.md#f20resource_scope) Scoped resource managers | partial | DYNAMIC-WIND reruns transition thunks on continuation exit and reentry. | [S1](../profiles/scheme.md#source-s1) |
| [F20.failure_cleanup](../detail-features/f20.md#f20failure_cleanup) Cleanup failure precedence | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.async_cleanup](../detail-features/f20.md#f20async_cleanup) Asynchronous cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F20.cancellation_cleanup](../detail-features/f20.md#f20cancellation_cleanup) Cancellation safe cleanup | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F21

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F21.tracing_gc](../detail-features/f21.md#f21tracing_gc) Tracing garbage collection | tooling | Chez supports generational collection requests and backreference inspection. | [S2](../profiles/scheme.md#source-s2) |
| [F21.reference_counting](../detail-features/f21.md#f21reference_counting) Reference counting | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.cycle_collection](../detail-features/f21.md#f21cycle_collection) Cycle reclamation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.weak_references](../detail-features/f21.md#f21weak_references) Weak references | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.finalizers](../detail-features/f21.md#f21finalizers) Nondeterministic finalizers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F21.gc_controls](../detail-features/f21.md#f21gc_controls) Collector controls | tooling | Chez supports generational collection requests and backreference inspection. | [S2](../profiles/scheme.md#source-s2) |
| [F21.pinning](../detail-features/f21.md#f21pinning) Pinning and stable addresses | tooling | Chez object locking protects foreign-held addresses; lifetime remains separate. | [S3](../profiles/scheme.md#source-s3) |

## F22

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F22.raw_pointers](../detail-features/f22.md#f22raw_pointers) Raw pointers | tooling | Chez foreign calls require correct declarations and thread activation. | [S3](../profiles/scheme.md#source-s3) |
| [F22.explicit_layout](../detail-features/f22.md#f22explicit_layout) Explicit data layout | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.ffi](../detail-features/f22.md#f22ffi) Foreign function calls | tooling | Chez foreign calls require correct declarations and thread activation. | [S3](../profiles/scheme.md#source-s3) |
| [F22.ffi_callbacks](../detail-features/f22.md#f22ffi_callbacks) Foreign callbacks | tooling | Chez foreign calls require correct declarations and thread activation. | [S3](../profiles/scheme.md#source-s3) |
| [F22.inline_assembly](../detail-features/f22.md#f22inline_assembly) Inline assembly | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.atomics](../detail-features/f22.md#f22atomics) Atomic memory operations | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.volatile](../detail-features/f22.md#f22volatile) Volatile or device accesses | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.freestanding](../detail-features/f22.md#f22freestanding) Freestanding execution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F22.unsafe_boundary](../detail-features/f22.md#f22unsafe_boundary) Explicit unsafe boundaries | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F23

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F23.option](../detail-features/f23.md#f23option) Typed absence | partial | Report search procedures signal absence with #f (MEMBER/ASSOC: "#f (not the empty list)"), which collides with #f as a stored value; no checked option type exists, though record types can encode one. | [D12](#source-d12) |
| [F23.result](../detail-features/f23.md#f23result) Typed recoverable errors | constructible | No result type in the report; distinct record types with predicates can carry success and failure payloads, checked only by explicit predicate tests. | [D6](#source-d6) |
| [F23.exceptions](../detail-features/f23.md#f23exceptions) Exceptions | language | RAISE invokes the current handler installed by WITH-EXCEPTION-HANDLER (a secondary exception follows if that handler returns); GUARD catches raised objects with COND-like clauses. Any object may be raised; ERROR raises an error object with message and irritants. | [S1](../profiles/scheme.md#source-s1), [D10](#source-d10) |
| [F23.checked_exceptions](../detail-features/f23.md#f23checked_exceptions) Checked exception declarations | absent | Procedure definitions declare no raised objects and any object may be raised; with types attached to values, the report has no checked exception contract. | [S1](../profiles/scheme.md#source-s1), [D10](#source-d10) |
| [F23.error_propagation](../detail-features/f23.md#f23error_propagation) Error propagation shorthand | partial | Raised objects propagate to outer handlers automatically; GUARD with no matching clause re-raises via RAISE-CONTINUABLE in the original dynamic environment. There is no Result-forwarding shorthand. | [S1](../profiles/scheme.md#source-s1) |
| [F23.panic_abort](../detail-features/f23.md#f23panic_abort) Unrecoverable failure distinction | partial | EXIT runs outstanding DYNAMIC-WIND after procedures before terminating, while EMERGENCY-EXIT terminates without them. Signaled errors are ordinary non-continuable raises, and "it is an error" cases need not be detected, so there is no panic class distinct from recoverable errors. | [D11](#source-d11), [S1](../profiles/scheme.md#source-s1) |
| [F23.conditions_restarts](../detail-features/f23.md#f23conditions_restarts) Conditions and restarts | partial | RAISE-CONTINUABLE lets a handler return a value that becomes the value of the RAISE-CONTINUABLE call (the report example yields 65). This resumes at the raise point but there is no named restart protocol or handler-selected recovery menu. | [D10](#source-d10) |
| [F23.error_causes](../detail-features/f23.md#f23error_causes) Error cause chains | partial | Error objects carry a message and an irritants list of arbitrary objects, so a prior condition can be attached as an irritant; there is no standard cause field or chain traversal. | [D10](#source-d10) |

## F24

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F24.contracts](../detail-features/f24.md#f24contracts) Preconditions and postconditions | partial | The distinct R6RS report requires ASSERT to raise an &assertion exception when its expression is false; R7RS-small has no assertion or pre/postcondition form. Runtime checks only, not proofs. | [D1](#source-d1) |
| [F24.invariants](../detail-features/f24.md#f24invariants) State invariants | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.effect_types](../detail-features/f24.md#f24effect_types) Checked effect signatures | absent | With types attached to values and no type annotations (1.1), the report has no effect signatures, effect polymorphism or checked purity. | [S1](../profiles/scheme.md#source-s1) |
| [F24.effect_polymorphism](../detail-features/f24.md#f24effect_polymorphism) Effect polymorphism | absent | With types attached to values and no type annotations (1.1), the report has no effect signatures, effect polymorphism or checked purity. | [S1](../profiles/scheme.md#source-s1) |
| [F24.effect_handlers](../detail-features/f24.md#f24effect_handlers) Algebraic effect handlers | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.capabilities](../detail-features/f24.md#f24capabilities) Capability based authority | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F24.purity](../detail-features/f24.md#f24purity) Checked purity | absent | With types attached to values and no type annotations (1.1), the report has no effect signatures, effect polymorphism or checked purity. | [S1](../profiles/scheme.md#source-s1) |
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
| [F26.threads](../detail-features/f26.md#f26threads) Shared memory threads | standard_library | Chez supplies native threads, mutexes and conditions; not R7RS-small core. | [S4](../profiles/scheme.md#source-s4) |
| [F26.channels](../detail-features/f26.md#f26channels) Typed or checked channels | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.actors](../detail-features/f26.md#f26actors) Actors and mailboxes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.isolation](../detail-features/f26.md#f26isolation) Enforced concurrent isolation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F26.mutex](../detail-features/f26.md#f26mutex) Locks and condition variables | standard_library | Chez supplies native threads, mutexes and conditions; not R7RS-small core. | [S4](../profiles/scheme.md#source-s4) |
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
| [F28.hygienic_macros](../detail-features/f28.md#f28hygienic_macros) Hygienic macros | language | SYNTAX-RULES expansion preserves lexical binding distinctions. | [S1](../profiles/scheme.md#source-s1) |
| [F28.procedural_macros](../detail-features/f28.md#f28procedural_macros) Programmatic syntax transformation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.derivation](../detail-features/f28.md#f28derivation) Automatic derivation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.staging](../detail-features/f28.md#f28staging) Typed staging | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.compile_time_limits](../detail-features/f28.md#f28compile_time_limits) Compile time resource limits | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.build_authority](../detail-features/f28.md#f28build_authority) Compile time authority restrictions | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F28.conditional_compilation](../detail-features/f28.md#f28conditional_compilation) Conditional compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F29

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F29.runtime_reflection](../detail-features/f29.md#f29runtime_reflection) Runtime reflection | tooling | Chez debugger inspects objects, conditions and continuations. | [S5](../profiles/scheme.md#source-s5) |
| [F29.annotations](../detail-features/f29.md#f29annotations) Annotations and attributes | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_eval](../detail-features/f29.md#f29dynamic_eval) Dynamic evaluation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.dynamic_members](../detail-features/f29.md#f29dynamic_members) Dynamic member access | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.serialization_metadata](../detail-features/f29.md#f29serialization_metadata) Serialization metadata | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F29.stack_inspection](../detail-features/f29.md#f29stack_inspection) Programmatic stack inspection | tooling | Chez debugger inspects objects, conditions and continuations. | [S5](../profiles/scheme.md#source-s5) |
| [F29.typed_holes](../detail-features/f29.md#f29typed_holes) Typed incomplete programs | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |

## F30

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F30.files](../detail-features/f30.md#f30files) File system APIs | standard_library | Text/binary ports and file procedures are supplied. | [S1](../profiles/scheme.md#source-s1) |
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
| [F32.debugger](../detail-features/f32.md#f32debugger) Debugging | tooling | Chez debugger inspects objects, conditions and continuations. | [S5](../profiles/scheme.md#source-s5) |
| [F32.profiler](../detail-features/f32.md#f32profiler) Profiling | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.language_server](../detail-features/f32.md#f32language_server) Editor language services | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.structured_diagnostics](../detail-features/f32.md#f32structured_diagnostics) Machine readable diagnostics | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.incremental_compilation](../detail-features/f32.md#f32incremental_compilation) Incremental compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F32.repl](../detail-features/f32.md#f32repl) Interactive evaluation | tooling | R7RS describes interactive top-level evaluation separately from libraries. | [S1](../profiles/scheme.md#source-s1) |

## F33

| Subfeature | Availability | Exact mechanism and limits | Evidence |
| --- | --- | --- | --- |
| [F33.aot_native](../detail-features/f33.md#f33aot_native) Ahead of time native compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.jit](../detail-features/f33.md#f33jit) Just in time compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.bytecode_vm](../detail-features/f33.md#f33bytecode_vm) Bytecode virtual machines | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.wasm](../detail-features/f33.md#f33wasm) WebAssembly targets | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.cross_compile](../detail-features/f33.md#f33cross_compile) Cross compilation | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.static_binary](../detail-features/f33.md#f33static_binary) Standalone or static distribution | unknown | No subfeature claim reviewed; unknown is not absence. | unreviewed |
| [F33.embedding](../detail-features/f33.md#f33embedding) In process embedding | tooling | Chez foreign entry points permit host/runtime integration. | [S3](../profiles/scheme.md#source-s3) |
| [F33.c_abi](../detail-features/f33.md#f33c_abi) C ABI exports | tooling | Chez foreign entry points permit host/runtime integration. | [S3](../profiles/scheme.md#source-s3) |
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

[R6RS 2007 base library](https://r6rs.org/final/html/r6rs/r6rs-Z-H-14.html)

Inspected: Sections 11.4.4, 11.4.6 and 11.14: immutable-binding assignment syntax violation; LETREC/LETREC* initialization-reference detection and &assertion; ASSERT runtime exception.

Limits: R6RS is a distinct report, not an R7RS-small guarantee. Selected sections only; no dialect execution.

## Source D2

[The Scheme Programming Language, fourth edition: control](https://www.scheme.com/tspl4/control.html)

Inspected: Sections 5.4 and 5.6: named LET iterative versus recursive calls; DO; MEMBER example uses named BREAK continuation and distinct normal result.

Limits: Implementer-authored R6RS-era documented constructions; not a new standard keyword or measured cost.

## Source D3

[Chez Scheme 10.0 control extensions](https://cisco.github.io/ChezScheme/csug10.0/control.html)

Inspected: Chapter 6 introduction and 6.3: extensions versus report; CALL/1CC one-shot restriction and promotion to multishot; inspected as alternative control route.

Limits: Versioned implementation extension; no portable one-shot assumption and no loop proof contract established.

## Source D4

[SRFI 42 final eager comprehensions](https://srfi.schemers.org/srfi-42/srfi-42.html)

Inspected: Final 2003-07-07: DO-EC, IF/BEGIN qualifiers, :INTEGERS, :DO pre/post-test skeleton, :UNTIL, reference implementation scope and historical hosts.

Limits: Optional SRFI/reference package, not R7RS core or guaranteed installed library. Historical performance anecdotes are not adopted; no runtime check.

## Source D5

[The Scheme Programming Language, fourth edition: further control](https://www.scheme.com/tspl4/further.html)

Inspected: Section 3.3 RETRY continuation and light-weight-process examples with unconditional named-LET repetition.

Limits: Documented R6RS-era construction, not arbitrary source-label GOTO or a portable scheduling guarantee.

## Source D6

[R7RS-small errata-corrected edition, chapter 5](https://standards.scheme.org/corrected-r7rs/r7rs-Z-H-7.html)

Inspected: 5.3 define-values; 5.5 define-record-type: generative distinct types, constructor field list (other fields unspecified), predicate, accessors, optional modifiers and their error cases; 5.6 library export/import.

Limits: Unofficial errata-corrected edition hosted by standards.scheme.org (dated December 19, 2022); chapter 5 only.

## Source D7

[R7RS-small table of contents (reading copy)](https://macon.codeberg.page/)

Inspected: Complete chapter 6 section list and Appendix A standard library list; no hash table, sorting, pattern-matching or delimited-continuation section.

Limits: Unofficial texi2any HTML rendering of the R7RS-small text used as a reading copy because the official PDF/HTML chapter 6 text could not be extracted by the fetch tool on 2026-10-12; section numbering matches the official report.

## Source D8

[R7RS-small 6.8 Vectors (reading copy)](https://macon.codeberg.page/Vectors.html)

Inspected: Heterogeneous vectors with length fixed at creation; make-vector fill; vector-ref valid-index error; vector-copy (newly allocated), vector-copy! overlap as-if temporary, vector-fill!, vector-append; no resizing.

Limits: Unofficial texi2any HTML rendering of the R7RS-small text used as a reading copy because the official PDF/HTML chapter 6 text could not be extracted by the fetch tool on 2026-10-12; section numbering matches the official report.

## Source D9

[R7RS-small 6.10 Control features (reading copy)](https://macon.codeberg.page/Control-features.html)

Inspected: map/vector-map unspecified application order and shortest input; for-each order; call/cc escape procedures with unlimited extent callable many times; values; dynamic-wind before/after.

Limits: Unofficial texi2any HTML rendering of the R7RS-small text used as a reading copy because the official PDF/HTML chapter 6 text could not be extracted by the fetch tool on 2026-10-12; section numbering matches the official report.

## Source D10

[R7RS-small 6.11 Exceptions (reading copy)](https://macon.codeberg.page/Exceptions.html)

Inspected: with-exception-handler, raise (handler return raises a secondary exception), raise-continuable example returning 42 to give 65, error with message and irritants, error-object accessors, file-error?/read-error?.

Limits: Unofficial texi2any HTML rendering of the R7RS-small text used as a reading copy because the official PDF/HTML chapter 6 text could not be extracted by the fetch tool on 2026-10-12; section numbering matches the official report.

## Source D11

[R7RS-small 6.14 System interface (reading copy)](https://macon.codeberg.page/System-interface.html)

Inspected: exit runs outstanding dynamic-wind after procedures; emergency-exit terminates without running them; #t/#f/other exit values.

Limits: Unofficial texi2any HTML rendering of the R7RS-small text used as a reading copy because the official PDF/HTML chapter 6 text could not be extracted by the fetch tool on 2026-10-12; section numbering matches the official report.

## Source D12

[R7RS-small 6.4 Pairs and lists (reading copy)](https://macon.codeberg.page/Pairs-and-lists.html)

Inspected: Recursive list definition; memq/memv/member and assq/assv/assoc first-match results and #f (not empty list) when absent; optional compare; list-copy copies pairs only; append shares its last argument.

Limits: Unofficial texi2any HTML rendering of the R7RS-small text used as a reading copy because the official PDF/HTML chapter 6 text could not be extracted by the fetch tool on 2026-10-12; section numbering matches the official report.

## Source D13

[R7RS-small 6.1 Equivalence predicates (reading copy)](https://macon.codeberg.page/Equivalence-predicates.html)

Inspected: equal? recursively compares pairs, vectors, strings and bytevectors, otherwise behaves like eqv? (records compared by store location); must terminate on circular data; no hashing interface.

Limits: Unofficial texi2any HTML rendering of the R7RS-small text used as a reading copy because the official PDF/HTML chapter 6 text could not be extracted by the fetch tool on 2026-10-12; section numbering matches the official report.

## Source D14

[R6RS standard libraries chapter 4: Sorting](https://r6rs.org/final/html/r6rs-lib/r6rs-lib-Z-H-5.html)

Inspected: list-sort/vector-sort stable, non-mutating, O(n lg n) calls, result may be eq? to an already sorted argument; vector-sort! destructive and may be unstable; strict, side-effect-free proc; implementations check proc only as far as applying it.

Limits: R6RS (2007) is a distinct report, not R7RS-small; the vector-sort! complexity bound rendered ambiguously in the HTML and is not relied on.

## Source D15

[R6RS standard libraries chapter 13: Hashtables](https://r6rs.org/final/html/r6rs-lib/r6rs-lib-Z-H-14.html)

Inspected: eq/eqv/custom hashtables, hash-function consistency with equiv, possible caching of hash results, hashtable-copy immutable by default, equal-hash on structure/contents, unspecified key order, keys must not be mutated while hashed by contents.

Limits: Distinct R6RS report; not R7RS-small.

## Source D16

[R6RS standard libraries chapter 14: Enumerations](https://r6rs.org/final/html/r6rs-lib/r6rs-lib-Z-H-15.html)

Inspected: define-enumeration type name and set constructor over an ordered finite symbol universe, syntax violations for non-members, enum-set union/complement/membership/subset.

Limits: Distinct R6RS report; not R7RS-small.

## Source D17

[R6RS standard libraries chapter 6: Records](https://r6rs.org/final/html/r6rs-lib/r6rs-lib-Z-H-7.html)

Inspected: Parent single inheritance, sealed, opaque, nongenerative uid, fields immutable by default, protocols; no copy/update operation.

Limits: Distinct R6RS report; not R7RS-small.

## Source D18

[SRFI 132 Sort Libraries](https://srfi.schemers.org/srfi-132/srfi-132.html)

Inspected: Final 2016-04-20: stable sort naming, in-place vector sorts, temporary storage for stable vector sort, vector-select! and vector-find-median O(n), neighbor-duplicate deletion keeping the leftmost element in linear time.

Limits: Optional SRFI, not R7RS-small or a guaranteed installed library; comparator obligations deferred to SRFI 128 (not read).

## Source D19

[SRFI 125 Intermediate hash tables](https://srfi.schemers.org/srfi-125/srfi-125.html)

Inspected: Final 2016-05-28 (revised 2017-09-12): comparator-based constructors, mutating a key after insertion is an error, unspecified whole-table order, optional immutable tables.

Limits: Optional SRFI; hash/equality consistency rules are delegated to SRFI 128 (not read).

## Source D20

[SRFI 146 Mappings](https://srfi.schemers.org/srfi-146/srfi-146.html)

Inspected: Final 2018-05-24: comparator-ordered mappings returning keys in increasing order, functional procedures plus linear-update variants, separate hashmap library with arbitrary order.

Limits: Optional SRFI; no complexity bound stated in the specification.

## Source D21

[R7RS-large public drafts](https://r7rs.org/large/)

Inspected: Large Edition volumes: Foundations (fascicles I Macrological, II Procedural, III-VII planned), Batteries, Environments.

Limits: Status page; Macrological Fascicle Public Draft #1 dated 2024-10-02 and Procedural Fascicle Draft #1 announced 2026-05-20 (r7rs.org/feed.xml); none ratified.
